//! Allowlisted `wsl.exe` argument builders (contracts/wsl-launcher.md).
//!
//! Every invocation is constructed from a fixed table (L1..L11). Distro names must match
//! the latest enumeration, socket paths must pass the POSIX validator, and user-supplied
//! arguments are passed only as positional parameters after `_`.
use crate::docker::socket::validate_posix_colima_socket_str;
use crate::IpcError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WslTool {
    Colima,
    Docker,
}

impl WslTool {
    fn as_str(self) -> &'static str {
        match self {
            Self::Colima => "colima",
            Self::Docker => "docker",
        }
    }
}

pub fn validate_enumerated_distro(distro: &str, enumerated: &[String]) -> Result<(), IpcError> {
    if distro.is_empty() || !enumerated.iter().any(|d| d == distro) {
        return Err(IpcError::new(
            "UNKNOWN_DISTRIBUTION",
            "Unknown distribution",
        ));
    }
    Ok(())
}

/// L1: List distros and state (`wsl.exe --list --verbose`).
pub fn build_list_distros_args() -> Vec<String> {
    vec!["--list".to_string(), "--verbose".to_string()]
}

/// L2: Running distros cheap probe (`wsl.exe --list --running --quiet`).
pub fn build_list_running_args() -> Vec<String> {
    vec![
        "--list".to_string(),
        "--running".to_string(),
        "--quiet".to_string(),
    ]
}

/// L3: WSL present / version (`wsl.exe --status`).
pub fn build_status_args() -> Vec<String> {
    vec!["--status".to_string()]
}

/// L4: Resolve user and `$HOME` inside a running distro.
pub fn build_resolve_home_args(
    distro: &str,
    enumerated: &[String],
) -> Result<Vec<String>, IpcError> {
    validate_enumerated_distro(distro, enumerated)?;
    Ok(vec![
        "-d".to_string(),
        distro.to_string(),
        "--exec".to_string(),
        "bash".to_string(),
        "-lc".to_string(),
        "printf \"%s\\n%s\" \"$(id -un)\" \"$HOME\"".to_string(),
    ])
}

const WSL_PATH_PREFIX: &str = "for d in /home/linuxbrew/.linuxbrew/bin /home/linuxbrew/.linuxbrew/sbin \"$HOME/.linuxbrew/bin\" \"$HOME/.local/bin\"; do [ -d \"$d\" ] && PATH=\"$d:$PATH\"; done; ";

/// L5: Check whether `colima` or `docker` exists on the distro's PATH (including Linuxbrew / ~/.local/bin).
pub fn build_tool_check_args(
    distro: &str,
    enumerated: &[String],
    tool: WslTool,
) -> Result<Vec<String>, IpcError> {
    validate_enumerated_distro(distro, enumerated)?;
    Ok(vec![
        "-d".to_string(),
        distro.to_string(),
        "--exec".to_string(),
        "bash".to_string(),
        "-lc".to_string(),
        format!("{WSL_PATH_PREFIX}command -v \"$1\""),
        "_".to_string(),
        tool.as_str().to_string(),
    ])
}

/// L6: Check `/dev/kvm` existence and read/write permissions.
pub fn build_kvm_check_args(
    distro: &str,
    enumerated: &[String],
) -> Result<Vec<String>, IpcError> {
    validate_enumerated_distro(distro, enumerated)?;
    Ok(vec![
        "-d".to_string(),
        distro.to_string(),
        "--exec".to_string(),
        "sh".to_string(),
        "-c".to_string(),
        "test -c /dev/kvm && test -r /dev/kvm && test -w /dev/kvm".to_string(),
    ])
}

/// L7: Run `colima` with validated argument vector as positional parameters.
pub fn build_colima_args(
    distro: &str,
    enumerated: &[String],
    args: &[String],
) -> Result<Vec<String>, IpcError> {
    validate_enumerated_distro(distro, enumerated)?;
    let mut argv = vec![
        "-d".to_string(),
        distro.to_string(),
        "--exec".to_string(),
        "bash".to_string(),
        "-lc".to_string(),
        format!("{WSL_PATH_PREFIX}exec colima \"$@\""),
        "_".to_string(),
    ];
    argv.extend(args.iter().cloned());
    Ok(argv)
}

/// L8: Run `colima` with piped stdin (CA cert install). Shares the L7 argv shape.
pub fn build_ca_stdin_args(
    distro: &str,
    enumerated: &[String],
    args: &[String],
) -> Result<Vec<String>, IpcError> {
    build_colima_args(distro, enumerated, args)
}

/// L9: Docker bridge channel (`docker -H unix://<SOCK> system dial-stdio`).
pub fn build_dial_stdio_args(
    distro: &str,
    enumerated: &[String],
    socket_path: &str,
    home_posix: &str,
) -> Result<Vec<String>, IpcError> {
    validate_enumerated_distro(distro, enumerated)?;
    validate_posix_colima_socket_str(socket_path, home_posix)?;
    Ok(vec![
        "-d".to_string(),
        distro.to_string(),
        "--exec".to_string(),
        "bash".to_string(),
        "-lc".to_string(),
        format!("{WSL_PATH_PREFIX}exec docker -H \"$1\" system dial-stdio"),
        "_".to_string(),
        format!("unix://{socket_path}"),
    ])
}

/// L10: Keep-alive process (`sleep infinity`).
pub fn build_keepalive_args(
    distro: &str,
    enumerated: &[String],
) -> Result<Vec<String>, IpcError> {
    validate_enumerated_distro(distro, enumerated)?;
    Ok(vec![
        "-d".to_string(),
        distro.to_string(),
        "--exec".to_string(),
        "sleep".to_string(),
        "infinity".to_string(),
    ])
}

/// L11: Explicitly start a stopped distribution (`true`).
pub fn build_start_distro_args(
    distro: &str,
    enumerated: &[String],
) -> Result<Vec<String>, IpcError> {
    validate_enumerated_distro(distro, enumerated)?;
    Ok(vec![
        "-d".to_string(),
        distro.to_string(),
        "--exec".to_string(),
        "true".to_string(),
    ])
}

#[cfg(windows)]
mod win_spawn {
    use super::*;
    use crate::platform::wsl::diagnostics::{evaluate, DiagnosticInputs, EnvironmentStatus};
    use crate::platform::wsl::distros::{
        parse_wsl_list_verbose, parse_wsl_running_quiet, select_distribution, DistroState,
        WslDistribution,
    };
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::time::Duration;
    use tokio::process::Command;
    use windows::Win32::System::SystemInformation::GetSystemDirectoryW;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const MAX_OUTPUT_BYTES: usize = 1024 * 1024;
    const PROBE_TIMEOUT_SECS: u64 = 10;

    pub fn wsl_exe_path() -> PathBuf {
        let mut buf = [0u16; 260];
        let len = unsafe { GetSystemDirectoryW(Some(&mut buf)) } as usize;
        if len > 0 && len < buf.len() {
            let sys_dir = String::from_utf16_lossy(&buf[..len]);
            return PathBuf::from(sys_dir).join("wsl.exe");
        }
        PathBuf::from(r"C:\Windows\System32\wsl.exe")
    }

    async fn run_wsl_bytes(
        args: &[String],
        timeout_secs: u64,
        wsl_utf8: bool,
    ) -> Result<(bool, Vec<u8>, Vec<u8>), IpcError> {
        let mut cmd = Command::new(wsl_exe_path());
        cmd.args(args);
        cmd.creation_flags(CREATE_NO_WINDOW);
        if wsl_utf8 {
            cmd.env("WSL_UTF8", "1");
        }
        let output = tokio::time::timeout(Duration::from_secs(timeout_secs), cmd.output())
            .await
            .map_err(|_| IpcError::new("WSL_TIMEOUT", "wsl.exe command timed out"))?
            .map_err(|e| IpcError::with_detail("WSL_EXEC_FAILED", "Failed to run wsl.exe", e.to_string()))?;

        let mut stdout = output.stdout;
        stdout.truncate(MAX_OUTPUT_BYTES);
        let mut stderr = output.stderr;
        stderr.truncate(MAX_OUTPUT_BYTES);
        Ok((output.status.success(), stdout, stderr))
    }

    pub async fn is_wsl_installed() -> bool {
        let exe = wsl_exe_path();
        if !exe.is_file() {
            return false;
        }
        if run_wsl_bytes(&build_status_args(), PROBE_TIMEOUT_SECS, false)
            .await
            .is_ok_and(|(ok, _, _)| ok)
        {
            return true;
        }
        run_wsl_bytes(&build_list_distros_args(), PROBE_TIMEOUT_SECS, true)
            .await
            .is_ok_and(|(ok, _, _)| ok)
    }

    pub async fn list_running_distros() -> Result<Vec<String>, IpcError> {
        let (ok, stdout, _) =
            run_wsl_bytes(&build_list_running_args(), PROBE_TIMEOUT_SECS, true).await?;
        if !ok {
            return Ok(Vec::new());
        }
        Ok(parse_wsl_running_quiet(&stdout))
    }

    pub async fn resolve_user_and_home(
        distro: &str,
        enumerated: &[String],
    ) -> Result<(String, String), IpcError> {
        let args = build_resolve_home_args(distro, enumerated)?;
        let (ok, stdout, stderr) = run_wsl_bytes(&args, PROBE_TIMEOUT_SECS, false).await?;
        if !ok {
            return Err(IpcError::with_detail(
                "WSL_HOME_FAILED",
                "Failed to resolve distro user home",
                String::from_utf8_lossy(&stderr).into_owned(),
            ));
        }
        let text = String::from_utf8_lossy(&stdout);
        let mut lines = text.lines().map(str::trim);
        let user = lines.next().unwrap_or("user").to_string();
        let home = lines.next().unwrap_or("/home/user").to_string();
        Ok((user, home))
    }

    pub async fn check_tool(distro: &str, enumerated: &[String], tool: WslTool) -> bool {
        let Ok(args) = build_tool_check_args(distro, enumerated, tool) else {
            return false;
        };
        run_wsl_bytes(&args, PROBE_TIMEOUT_SECS, false)
            .await
            .is_ok_and(|(ok, _, _)| ok)
    }

    pub async fn check_kvm(distro: &str, enumerated: &[String]) -> bool {
        let Ok(args) = build_kvm_check_args(distro, enumerated) else {
            return false;
        };
        run_wsl_bytes(&args, PROBE_TIMEOUT_SECS, false)
            .await
            .is_ok_and(|(ok, _, _)| ok)
    }

    pub async fn probe_all_distros() -> Result<Vec<WslDistribution>, IpcError> {
        let (ok, stdout, _) =
            run_wsl_bytes(&build_list_distros_args(), PROBE_TIMEOUT_SECS, true).await?;
        if !ok {
            return Ok(Vec::new());
        }
        let mut distros = parse_wsl_list_verbose(&stdout);
        let enumerated: Vec<String> = distros.iter().map(|d| d.name.clone()).collect();
        let running = list_running_distros().await.unwrap_or_default();

        for d in &mut distros {
            if running.iter().any(|r| r == &d.name) {
                d.state = DistroState::Running;
            }
            // Only probe running supported distros; stopped distros keep None ("unknown").
            if d.supported && d.state == DistroState::Running {
                d.has_colima = Some(check_tool(&d.name, &enumerated, WslTool::Colima).await);
                d.has_docker = Some(check_tool(&d.name, &enumerated, WslTool::Docker).await);
                d.kvm_available = Some(check_kvm(&d.name, &enumerated).await);
            }
        }
        Ok(distros)
    }

    pub async fn evaluate_windows_environment(saved_distro: Option<String>) -> EnvironmentStatus {
        let wsl_installed = is_wsl_installed().await;
        if !wsl_installed {
            return evaluate(&DiagnosticInputs {
                platform: "windows".to_string(),
                wsl_installed: false,
                distributions: Vec::new(),
                saved_distribution: saved_distro,
                bridge_errors: HashMap::new(),
                cluster_unreachable: HashMap::new(),
            });
        }
        let distros = probe_all_distros().await.unwrap_or_default();
        let _ = select_distribution(&distros, saved_distro.as_deref());
        evaluate(&DiagnosticInputs {
            platform: "windows".to_string(),
            wsl_installed: true,
            distributions: distros,
            saved_distribution: saved_distro,
            bridge_errors: HashMap::new(),
            cluster_unreachable: HashMap::new(),
        })
    }

    pub async fn start_distro_and_wait(
        distro: &str,
        enumerated: &[String],
    ) -> Result<(), IpcError> {
        let args = build_start_distro_args(distro, enumerated)?;
        let (ok, _, stderr) = run_wsl_bytes(&args, 30, false).await?;
        if !ok {
            return Err(IpcError::with_detail(
                "DISTRO_START_FAILED",
                "Distribution did not start within 30 seconds",
                String::from_utf8_lossy(&stderr).into_owned(),
            ));
        }
        for _ in 0..30 {
            let running = list_running_distros().await.unwrap_or_default();
            if running.iter().any(|r| r == distro) {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        Err(IpcError::new(
            "DISTRO_START_FAILED",
            "Distribution did not start within 30 seconds",
        ))
    }
    pub async fn run_colima(
        distro: &str,
        args: &[String],
        stdin: Option<&[u8]>,
    ) -> Result<String, IpcError> {
        use tokio::io::AsyncWriteExt;
        let running = list_running_distros().await.unwrap_or_default();
        if !running.iter().any(|r| r == distro) {
            return Err(IpcError::new(
                "DISTRO_STOPPED",
                format!("WSL2 distribution '{distro}' is stopped"),
            ));
        }
        let enumerated = vec![distro.to_string()];
        let argv = if stdin.is_some() {
            build_ca_stdin_args(distro, &enumerated, args)?
        } else {
            build_colima_args(distro, &enumerated, args)?
        };

        let mut cmd = Command::new(wsl_exe_path());
        cmd.args(&argv);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.stdout(std::process::Stdio::piped());
        cmd.stderr(std::process::Stdio::piped());
        if stdin.is_some() {
            cmd.stdin(std::process::Stdio::piped());
        } else {
            cmd.stdin(std::process::Stdio::null());
        }

        let mut child = cmd.spawn().map_err(|e| {
            IpcError::with_detail("COLIMA_EXEC_FAILED", "Failed to run wsl.exe", e.to_string())
        })?;

        if let Some(bytes) = stdin {
            if let Some(mut child_stdin) = child.stdin.take() {
                child_stdin.write_all(bytes).await.map_err(|e| {
                    IpcError::with_detail(
                        "COLIMA_EXEC_FAILED",
                        "Failed to write stdin to wsl.exe",
                        e.to_string(),
                    )
                })?;
            }
        }

        let output = child.wait_with_output().await.map_err(|e| {
            IpcError::with_detail("COLIMA_EXEC_FAILED", "Failed waiting on wsl.exe", e.to_string())
        })?;

        if !output.status.success() {
            let mut stderr = output.stderr;
            stderr.truncate(MAX_OUTPUT_BYTES);
            return Err(IpcError::with_detail(
                "COLIMA_COMMAND_FAILED",
                format!("`colima {}` exited with a non-zero status", args.join(" ")),
                String::from_utf8_lossy(&stderr).into_owned(),
            ));
        }

        let mut stdout = output.stdout;
        stdout.truncate(MAX_OUTPUT_BYTES);
        Ok(String::from_utf8_lossy(&stdout).into_owned())
    }
}

#[cfg(windows)]
pub use win_spawn::{
    evaluate_windows_environment, is_wsl_installed, list_running_distros, probe_all_distros,
    resolve_user_and_home, run_colima, start_distro_and_wait, wsl_exe_path,
};
