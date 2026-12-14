//! Windows WSL2 keep-alive hold (`wsl.exe -d <distro> --exec sleep infinity`, FR-037).
use crate::platform::wsl::job::WslJobObject;
use crate::platform::wsl::launcher::{build_keepalive_args, wsl_exe_path};
use crate::IpcError;
use tokio::process::{Child, Command};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct KeepAliveProcess {
    child: Child,
}

impl KeepAliveProcess {
    pub fn spawn(distro: &str, job: &WslJobObject) -> Result<Self, IpcError> {
        let enumerated = vec![distro.to_string()];
        let args = build_keepalive_args(distro, &enumerated)?;
        let mut cmd = Command::new(wsl_exe_path());
        cmd.args(&args);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.stdin(std::process::Stdio::null());
        cmd.stdout(std::process::Stdio::null());
        cmd.stderr(std::process::Stdio::null());

        let child = cmd.spawn().map_err(|e| {
            IpcError::with_detail("KEEPALIVE_FAILED", "Failed to start WSL keep-alive", e.to_string())
        })?;
        let _ = job.assign_tokio_child(&child);
        Ok(Self { child })
    }

    pub async fn shutdown(mut self) {
        let _ = self.child.kill().await;
    }
}
