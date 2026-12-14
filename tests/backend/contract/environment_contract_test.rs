//! Contract tests for the environment IPC surface (contracts/ipc-environment.md).
use nebulima_lib::commands::environment::{
    non_windows_environment_status, validate_distro_selection,
};
use nebulima_lib::platform::wsl::distros::{DistroState, WslDistribution};

fn sample_distros() -> Vec<WslDistribution> {
    vec![
        WslDistribution {
            name: "Ubuntu".to_string(),
            state: DistroState::Running,
            wsl_version: 2,
            is_default: true,
            has_colima: Some(true),
            has_docker: Some(true),
            kvm_available: Some(true),
            supported: true,
        },
        WslDistribution {
            name: "Legacy".to_string(),
            state: DistroState::Stopped,
            wsl_version: 1,
            is_default: false,
            has_colima: None,
            has_docker: None,
            kvm_available: None,
            supported: false,
        },
    ]
}

#[test]
fn select_wsl_distro_rejects_unknown_and_wsl1_names() {
    let distros = sample_distros();
    assert!(validate_distro_selection("Ubuntu", &distros).is_ok());

    let unknown = validate_distro_selection("DoesNotExist", &distros).unwrap_err();
    assert_eq!(unknown.message, "Unknown distribution");

    let wsl1 = validate_distro_selection("Legacy", &distros).unwrap_err();
    assert_eq!(wsl1.message, "Distribution uses WSL 1, which is not supported");
}

#[test]
fn non_windows_environment_status_matches_contract() {
    let status = non_windows_environment_status("macos");
    let json = serde_json::to_value(&status).unwrap();
    assert_eq!(json["platform"], "macos");
    assert!(json["wslInstalled"].is_null());
    assert_eq!(json["distributions"], serde_json::json!([]));
    assert!(json["selectedDistribution"].is_null());
    assert_eq!(json["savedDistributionMissing"], false);
    assert_eq!(json["diagnostics"], serde_json::json!([]));
    assert_eq!(json["ready"], true);
}

#[test]
fn diagnostic_bearing_status_serializes_with_camel_case_and_message_key() {
    use nebulima_lib::platform::wsl::diagnostics::{evaluate, DiagnosticInputs};
    use std::collections::HashMap;

    let status = evaluate(&DiagnosticInputs {
        platform: "windows".to_string(),
        wsl_installed: false,
        distributions: Vec::new(),
        saved_distribution: None,
        bridge_errors: HashMap::new(),
        cluster_unreachable: HashMap::new(),
    });
    let json = serde_json::to_value(&status).unwrap();
    assert_eq!(json["ready"], false);
    assert_eq!(json["diagnostics"][0]["code"], "WSL_NOT_INSTALLED");
    assert_eq!(json["diagnostics"][0]["severity"], "error");
    assert_eq!(json["diagnostics"][0]["messageKey"], "env.diagnostic.wslNotInstalled");
}

#[test]
fn quit_decision_policy_prompts_across_platforms_when_profiles_run_and_ask() {
    use nebulima_lib::commands::environment::{decide_close_action, CloseAction};
    use nebulima_lib::state::QuitBehavior;

    // No running profiles exits immediately.
    assert_eq!(
        decide_close_action(QuitBehavior::Ask, &[]),
        CloseAction::ExitNow
    );
    // Ask with running profiles prompts.
    assert_eq!(
        decide_close_action(QuitBehavior::Ask, &["default".to_string()]),
        CloseAction::Prompt
    );
    // Keep / Stop act without prompting.
    assert_eq!(
        decide_close_action(QuitBehavior::Keep, &["default".to_string()]),
        CloseAction::KeepRunningAndExit
    );
    assert_eq!(
        decide_close_action(QuitBehavior::Stop, &["default".to_string()]),
        CloseAction::StopProfilesAndExit
    );
}
