//! Environment IPC commands: WSL2 discovery, selection, start, and quit resolution.
use crate::platform::wsl::diagnostics::EnvironmentStatus;
use crate::platform::wsl::distros::WslDistribution;
use crate::state::AppState;
use crate::IpcError;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, State};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuitAction {
    Keep,
    Stop,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuitDecision {
    pub action: QuitAction,
    pub remember: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseAction {
    ExitNow,
    Prompt,
    KeepRunningAndExit,
    StopProfilesAndExit,
}

pub fn decide_close_action(
    quit_behavior: crate::state::QuitBehavior,
    running_profiles: &[String],
) -> CloseAction {
    if running_profiles.is_empty() {
        return CloseAction::ExitNow;
    }
    match quit_behavior {
        crate::state::QuitBehavior::Ask => CloseAction::Prompt,
        crate::state::QuitBehavior::Keep => CloseAction::KeepRunningAndExit,
        crate::state::QuitBehavior::Stop => CloseAction::StopProfilesAndExit,
    }
}

pub fn current_platform_name() -> &'static str {
    match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "macos",
        _ => "linux",
    }
}

pub fn non_windows_environment_status(platform: &str) -> EnvironmentStatus {
    EnvironmentStatus {
        platform: platform.to_string(),
        wsl_installed: None,
        distributions: Vec::new(),
        selected_distribution: None,
        saved_distribution_missing: false,
        diagnostics: Vec::new(),
        ready: true,
    }
}

pub fn validate_distro_selection(
    name: &str,
    distros: &[WslDistribution],
) -> Result<(), IpcError> {
    let Some(found) = distros.iter().find(|d| d.name == name) else {
        return Err(IpcError::new(
            "UNKNOWN_DISTRIBUTION",
            "Unknown distribution",
        ));
    };
    if !found.supported {
        return Err(IpcError::new(
            "DISTRO_WSL1",
            "Distribution uses WSL 1, which is not supported",
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn get_environment_status(
    state: State<'_, Arc<AppState>>,
) -> Result<EnvironmentStatus, IpcError> {
    #[cfg(not(windows))]
    {
        let _ = state;
        Ok(non_windows_environment_status(current_platform_name()))
    }
    #[cfg(windows)]
    {
        let saved = {
            let guard = state.0.lock().await;
            guard.settings.wsl_distro.clone()
        };
        let status = crate::platform::wsl::launcher::evaluate_windows_environment(saved).await;
        sync_wsl_host_env(state.inner(), &status).await;
        Ok(status)
    }
}

#[tauri::command]
pub async fn list_wsl_distros() -> Result<Vec<WslDistribution>, IpcError> {
    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
    #[cfg(windows)]
    {
        crate::platform::wsl::launcher::probe_all_distros().await
    }
}

#[tauri::command]
pub async fn select_wsl_distro(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    name: String,
) -> Result<EnvironmentStatus, IpcError> {
    #[cfg(not(windows))]
    {
        let _ = (app, state, name);
        Ok(non_windows_environment_status(current_platform_name()))
    }
    #[cfg(windows)]
    {
        use tauri::Emitter;
        let distros = crate::platform::wsl::launcher::probe_all_distros().await?;
        validate_distro_selection(&name, &distros)?;

        let (settings_path, settings_clone) = {
            let mut guard = state.0.lock().await;
            let profile_names: Vec<String> =
                guard.profiles.iter().map(|p| p.name.clone()).collect();
            for p_name in profile_names {
                crate::state::teardown_profile_resources(&mut guard, Some(&p_name));
            }
            guard.active_profile_name = None;
            guard.profiles.clear();
            guard.settings.wsl_distro = Some(name.clone());
            (guard.settings_path.clone(), guard.settings.clone())
        };
        let _ = settings_clone.save(&settings_path);

        let status = crate::platform::wsl::launcher::evaluate_windows_environment(Some(name.clone())).await;
        sync_wsl_host_env(state.inner(), &status).await;
        let _ = app.emit("environment-changed", &status);
        let _ = app.emit("profiles-changed", Vec::<crate::state::ColimaProfile>::new());
        Ok(status)
    }
}

#[tauri::command]
pub async fn start_wsl_distro(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    name: String,
) -> Result<EnvironmentStatus, IpcError> {
    #[cfg(not(windows))]
    {
        let _ = (app, state, name);
        Ok(non_windows_environment_status(current_platform_name()))
    }
    #[cfg(windows)]
    {
        use tauri::Emitter;
        let distros = crate::platform::wsl::launcher::probe_all_distros().await?;
        validate_distro_selection(&name, &distros)?;
        let names: Vec<String> = distros.iter().map(|d| d.name.clone()).collect();
        crate::platform::wsl::launcher::start_distro_and_wait(&name, &names).await?;
        let saved = {
            let guard = state.0.lock().await;
            guard.settings.wsl_distro.clone()
        };
        let status = crate::platform::wsl::launcher::evaluate_windows_environment(saved).await;
        sync_wsl_host_env(state.inner(), &status).await;
        let _ = app.emit("environment-changed", &status);
        Ok(status)
    }
}

#[cfg(windows)]
pub async fn sync_wsl_host_env(
    state: &Arc<AppState>,
    status: &EnvironmentStatus,
) -> Option<std::path::PathBuf> {
    use crate::platform::wsl::distros::DistroState;
    use crate::platform::HostEnv;

    let selected = status.selected_distribution.as_deref()?;
    let distro_info = status.distributions.iter().find(|d| d.name == selected)?;
    if !distro_info.supported || distro_info.state != DistroState::Running {
        return None;
    }

    let already_matches = {
        let guard = state.0.lock().await;
        matches!(&guard.host_env, HostEnv::Wsl { distro, .. } if distro == selected)
    };
    if !already_matches {
        let enumerated: Vec<String> = status
            .distributions
            .iter()
            .map(|d| d.name.clone())
            .collect();
        if let Ok((user, home)) =
            crate::platform::wsl::launcher::resolve_user_and_home(selected, &enumerated).await
        {
            let mut guard = state.0.lock().await;
            guard.host_env = HostEnv::Wsl {
                distro: selected.to_string(),
                user,
                home,
            };
        }
    }
    state.0.lock().await.host_env.colima_root().ok()
}

#[tauri::command]
pub async fn resolve_quit(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    decision: QuitDecision,
) -> Result<(), IpcError> {
    use crate::state::QuitBehavior;
    use tauri::Emitter;

    let (running_profiles, settings_path, settings_to_save) = {
        let mut guard = state.0.lock().await;
        if !guard.pending_quit {
            return Ok(());
        }
        if decision.remember {
            guard.settings.quit_behavior = match decision.action {
                QuitAction::Keep => QuitBehavior::Keep,
                QuitAction::Stop => QuitBehavior::Stop,
            };
        }
        let running: Vec<String> = guard
            .profiles
            .iter()
            .filter(|p| p.state == crate::state::ProfileState::Running)
            .map(|p| p.name.clone())
            .collect();
        (
            running,
            guard.settings_path.clone(),
            decision.remember.then(|| guard.settings.clone()),
        )
    };
    if let Some(s) = settings_to_save {
        let _ = s.save(&settings_path);
    }

    if decision.action == QuitAction::Stop && !running_profiles.is_empty() {
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(60);
        let mut still_running = Vec::new();
        for name in running_profiles {
            if tokio::time::Instant::now() >= deadline {
                still_running.push(name);
                continue;
            }
            let _ = app.emit(
                "quit-progress",
                serde_json::json!({ "profile": name, "state": "stopping" }),
            );
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            let res = tokio::time::timeout(
                remaining,
                crate::colima::cli::ColimaCli::stop(&app, &name),
            )
            .await;
            if matches!(res, Ok(Ok(()))) {
                let _ = app.emit(
                    "quit-progress",
                    serde_json::json!({ "profile": name, "state": "stopped" }),
                );
            } else {
                still_running.push(name);
            }
        }
        if !still_running.is_empty() {
            let _ = app.emit(
                "quit-incomplete",
                serde_json::json!({ "stillRunning": still_running }),
            );
            return Ok(());
        }
    }

    teardown_all_and_exit(&app, state.inner()).await;
    Ok(())
}

#[tauri::command]
pub async fn cancel_quit(state: State<'_, Arc<AppState>>) -> Result<(), IpcError> {
    let mut guard = state.0.lock().await;
    guard.pending_quit = false;
    Ok(())
}

pub async fn teardown_all_and_exit(app: &AppHandle, state: &Arc<AppState>) {
    {
        let mut guard = state.0.lock().await;
        let names: Vec<String> = guard.profiles.iter().map(|p| p.name.clone()).collect();
        for n in names {
            crate::state::teardown_profile_resources(&mut guard, Some(&n));
        }
        guard.bridge_registry.clear_all();
        guard.keepalive_state.clear();
        #[cfg(windows)]
        if let Some(ka) = guard.keepalive_process.take() {
            ka.shutdown().await;
        }
        #[cfg(windows)]
        if let Some(job) = guard.wsl_job.take() {
            job.shutdown();
        }
        guard.pending_quit = false;
    }
    app.exit(0);
}
