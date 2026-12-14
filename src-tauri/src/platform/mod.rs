//! Host-environment abstraction: hides whether Colima runs natively on the same OS
//! (`Native`: macOS/Linux) or inside a WSL2 distribution on Windows (`Wsl`).
pub mod native;
pub mod wsl;

use crate::IpcError;
use std::path::PathBuf;
use tauri::AppHandle;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum HostEnv {
    #[default]
    Native,
    Wsl {
        distro: String,
        user: String,
        home: String,
    },
}

impl HostEnv {
    pub fn is_wsl(&self) -> bool {
        matches!(self, Self::Wsl { .. })
    }

    pub fn home_dir(&self) -> Result<PathBuf, IpcError> {
        match self {
            Self::Native => native::home_dir(),
            Self::Wsl { home, .. } => Ok(PathBuf::from(home)),
        }
    }

    pub fn colima_root(&self) -> Result<PathBuf, IpcError> {
        match self {
            Self::Native => native::colima_root(),
            Self::Wsl { distro, home, .. } => {
                Ok(wsl::paths::unc_colima_root(distro, home))
            }
        }
    }

    pub fn kube_config_path(&self) -> Result<PathBuf, IpcError> {
        match self {
            Self::Native => native::kube_config_path(),
            Self::Wsl { distro, home, .. } => {
                Ok(wsl::paths::unc_kube_config_path(distro, home))
            }
        }
    }

    pub async fn run_tool(
        &self,
        app: &AppHandle,
        program: &str,
        args: &[String],
        stdin: Option<&[u8]>,
    ) -> Result<String, IpcError> {
        match self {
            Self::Native => native::run_tool(app, program, args, stdin).await,
            Self::Wsl { distro, .. } => {
                #[cfg(windows)]
                {
                    let _ = program;
                    wsl::launcher::run_colima(distro, args, stdin).await
                }
                #[cfg(not(windows))]
                {
                    let _ = (distro, program, args, stdin);
                    Err(IpcError::new(
                        "WSL_NOT_READY",
                        "WSL command execution is only supported on Windows",
                    ))
                }
            }
        }
    }
}
