//! Windows Job Object (kill-on-job-close) for all WSL helper processes (FR-018, FR-020).
//!
//! Ensures `wsl.exe` child processes (bridges, keep-alive, CLI calls) cannot outlive
//! NebuLima even after an unexpected crash.
use std::os::windows::io::AsRawHandle;
use std::sync::Mutex;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};

struct JobHandle(HANDLE);

// Safety: Windows Job Object handles are safe to send and share across threads.
unsafe impl Send for JobHandle {}
unsafe impl Sync for JobHandle {}

impl Drop for JobHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

pub struct WslJobObject {
    handle: Mutex<Option<JobHandle>>,
}

impl WslJobObject {
    pub fn new() -> Result<Self, String> {
        unsafe {
            let job = CreateJobObjectW(None, None).map_err(|e| format!("CreateJobObjectW: {e}"))?;
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const _,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
            .map_err(|e| format!("SetInformationJobObject: {e}"))?;
            Ok(Self {
                handle: Mutex::new(Some(JobHandle(job))),
            })
        }
    }

    pub fn assign_pid_handle(&self, process_handle: HANDLE) -> Result<(), String> {
        let guard = self.handle.lock().map_err(|e| e.to_string())?;
        let Some(job) = guard.as_ref() else {
            return Err("Job object already closed".to_string());
        };
        unsafe {
            AssignProcessToJobObject(job.0, process_handle)
                .map_err(|e| format!("AssignProcessToJobObject: {e}"))
        }
    }

    pub fn assign_std_child(&self, child: &std::process::Child) -> Result<(), String> {
        let raw = child.as_raw_handle();
        self.assign_pid_handle(HANDLE(raw))
    }

    pub fn assign_tokio_child(&self, child: &tokio::process::Child) -> Result<(), String> {
        let Some(raw) = child.raw_handle() else {
            return Err("Child process handle already closed".to_string());
        };
        self.assign_pid_handle(HANDLE(raw))
    }

    pub fn shutdown(&self) {
        if let Ok(mut guard) = self.handle.lock() {
            // Dropping JobHandle closes the Win32 handle, which triggers
            // JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE and terminates all assigned helpers.
            *guard = None;
        }
    }
}
