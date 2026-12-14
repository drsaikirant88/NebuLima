//! Per-profile Docker named-pipe bridge on Windows (FR-016..FR-020).
//!
//! Creates a user-only Windows named pipe `\\.\pipe\nebulima-<random>` and proxies each
//! incoming connection to `wsl.exe -d <distro> --exec docker -H unix://<SOCK> system dial-stdio`.
//! Every spawned helper is assigned to the app's `WslJobObject` so it cannot outlive NebuLima.
use crate::platform::wsl::job::WslJobObject;
use crate::platform::wsl::launcher::{build_dial_stdio_args, wsl_exe_path};
use crate::IpcError;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{PipeMode, ServerOptions};
use tokio::process::Command;
use tokio::sync::watch;
use tokio::task::JoinHandle;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct BridgeHandle {
    pub pipe_name: String,
    stop_tx: watch::Sender<bool>,
    task: JoinHandle<()>,
}

impl BridgeHandle {
    pub fn shutdown(self) {
        let _ = self.stop_tx.send(true);
        self.task.abort();
    }
}

pub fn new_pipe_name(profile: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!(r"\\.\pipe\nebulima-{profile}-{nanos:x}-{seq}")
}

pub async fn start_bridge(
    distro: String,
    home_posix: String,
    socket_path: String,
    profile_name: String,
    job: Arc<WslJobObject>,
) -> Result<BridgeHandle, IpcError> {
    let enumerated = vec![distro.clone()];
    let dial_args = build_dial_stdio_args(&distro, &enumerated, &socket_path, &home_posix)?;
    let pipe_name = new_pipe_name(&profile_name);

    // Create the first pipe instance eagerly so callers can connect immediately.
    let mut server = ServerOptions::new()
        .first_pipe_instance(true)
        .pipe_mode(PipeMode::Byte)
        .create(&pipe_name)
        .map_err(|e| {
            IpcError::with_detail(
                "BRIDGE_FAILED",
                format!("Failed to create named pipe for profile '{profile_name}'"),
                e.to_string(),
            )
        })?;

    let (stop_tx, mut stop_rx) = watch::channel(false);
    let pipe_for_task = pipe_name.clone();

    let task = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = stop_rx.changed() => {
                    if *stop_rx.borrow() {
                        break;
                    }
                }
                accept_res = server.connect() => {
                    if accept_res.is_err() {
                        break;
                    }
                    let connected = server;
                    server = match ServerOptions::new()
                        .pipe_mode(PipeMode::Byte)
                        .create(&pipe_for_task)
                    {
                        Ok(next) => next,
                        Err(_) => break,
                    };

                    let args_clone = dial_args.clone();
                    let job_clone = job.clone();
                    tokio::spawn(async move {
                        let _ = proxy_connection(connected, &args_clone, &job_clone).await;
                    });
                }
            }
        }
    });

    Ok(BridgeHandle {
        pipe_name,
        stop_tx,
        task,
    })
}

async fn proxy_connection(
    pipe: tokio::net::windows::named_pipe::NamedPipeServer,
    dial_args: &[String],
    job: &WslJobObject,
) -> Result<(), String> {
    let mut cmd = Command::new(wsl_exe_path());
    cmd.args(dial_args);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.stdin(std::process::Stdio::piped());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::null());

    let mut child = cmd.spawn().map_err(|e| format!("spawn dial-stdio: {e}"))?;
    let _ = job.assign_tokio_child(&child);

    let mut child_stdin = child.stdin.take().ok_or("missing child stdin")?;
    let mut child_stdout = child.stdout.take().ok_or("missing child stdout")?;

    let (mut pipe_read, mut pipe_write) = tokio::io::split(pipe);
    let mut buf_in = vec![0u8; 16 * 1024];
    let mut buf_out = vec![0u8; 16 * 1024];

    loop {
        tokio::select! {
            n = pipe_read.read(&mut buf_in) => {
                match n {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if child_stdin.write_all(&buf_in[..n]).await.is_err() {
                            break;
                        }
                    }
                }
            }
            n = child_stdout.read(&mut buf_out) => {
                match n {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if pipe_write.write_all(&buf_out[..n]).await.is_err() {
                            break;
                        }
                    }
                }
            }
        }
    }

    let _ = child.kill().await;
    Ok(())
}
