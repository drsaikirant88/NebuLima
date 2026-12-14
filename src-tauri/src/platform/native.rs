//! Native (macOS/Linux) host-environment pass-through.
//! Reproduces the original `$HOME` and `tauri_plugin_shell` execution behaviour unchanged.
use crate::IpcError;
use std::path::PathBuf;
use tauri::AppHandle;
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;

pub fn home_dir() -> Result<PathBuf, IpcError> {
    crate::docker::socket::home_dir()
}

pub fn colima_root() -> Result<PathBuf, IpcError> {
    Ok(home_dir()?.join(".colima"))
}

pub fn kube_config_path() -> Result<PathBuf, IpcError> {
    Ok(home_dir()?.join(".kube").join("config"))
}

pub async fn run_tool(
    app: &AppHandle,
    program: &str,
    args: &[String],
    stdin: Option<&[u8]>,
) -> Result<String, IpcError> {
    match stdin {
        None => {
            let output = app
                .shell()
                .command(program)
                .args(args.to_vec())
                .output()
                .await
                .map_err(|e| {
                    IpcError::with_detail(
                        "COLIMA_EXEC_FAILED",
                        format!("Failed to execute the {program} CLI"),
                        e.to_string(),
                    )
                })?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
                return Err(IpcError::with_detail(
                    "COLIMA_COMMAND_FAILED",
                    format!("`{program} {}` exited with a non-zero status", args.join(" ")),
                    stderr,
                ));
            }
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        }
        Some(bytes) => {
            let (mut rx, mut child) = app
                .shell()
                .command(program)
                .args(args.to_vec())
                .spawn()
                .map_err(|e| {
                    IpcError::with_detail(
                        "COLIMA_EXEC_FAILED",
                        format!("Failed to execute the {program} CLI"),
                        e.to_string(),
                    )
                })?;

            child.write(bytes).map_err(|e| {
                IpcError::with_detail(
                    "COLIMA_COMMAND_FAILED",
                    format!("Failed to write stdin to `{program}`"),
                    e.to_string(),
                )
            })?;
            drop(child);

            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            let mut exit_code: Option<i32> = None;

            while let Some(event) = rx.recv().await {
                match event {
                    CommandEvent::Stdout(chunk) => stdout.extend_from_slice(&chunk),
                    CommandEvent::Stderr(chunk) => stderr.extend_from_slice(&chunk),
                    CommandEvent::Error(err) => {
                        return Err(IpcError::with_detail(
                            "COLIMA_COMMAND_FAILED",
                            format!("`{program} {}` failed", args.join(" ")),
                            err,
                        ));
                    }
                    CommandEvent::Terminated(payload) => {
                        exit_code = payload.code;
                        break;
                    }
                    _ => {}
                }
            }

            if exit_code != Some(0) {
                return Err(IpcError::with_detail(
                    "COLIMA_COMMAND_FAILED",
                    format!("`{program} {}` exited with a non-zero status", args.join(" ")),
                    String::from_utf8_lossy(&stderr).into_owned(),
                ));
            }

            Ok(String::from_utf8_lossy(&stdout).into_owned())
        }
    }
}
