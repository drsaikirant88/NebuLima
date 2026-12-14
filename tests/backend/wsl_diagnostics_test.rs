//! Table-driven tests for the pure WSL2 environment diagnostics evaluator.
use nebulima_lib::platform::wsl::diagnostics::{evaluate, DiagnosticInputs, DiagnosticSeverity};
use nebulima_lib::platform::wsl::distros::{DistroState, WslDistribution};
use std::collections::HashMap;

fn healthy_distro(name: &str) -> WslDistribution {
    WslDistribution {
        name: name.to_string(),
        state: DistroState::Running,
        wsl_version: 2,
        is_default: true,
        has_colima: Some(true),
        has_docker: Some(true),
        kvm_available: Some(true),
        supported: true,
    }
}

#[test]
fn wsl_not_installed_produces_error_and_stops_evaluation() {
    let status = evaluate(&DiagnosticInputs {
        platform: "windows".to_string(),
        wsl_installed: false,
        distributions: vec![healthy_distro("Ubuntu")],
        saved_distribution: None,
        bridge_errors: HashMap::new(),
        cluster_unreachable: HashMap::new(),
    });
    assert!(!status.ready);
    assert_eq!(status.diagnostics.len(), 1);
    assert_eq!(status.diagnostics[0].code, "WSL_NOT_INSTALLED");
    assert_eq!(status.diagnostics[0].severity, DiagnosticSeverity::Error);
}

#[test]
fn no_distributions_produces_error() {
    let status = evaluate(&DiagnosticInputs {
        platform: "windows".to_string(),
        wsl_installed: true,
        distributions: Vec::new(),
        saved_distribution: None,
        bridge_errors: HashMap::new(),
        cluster_unreachable: HashMap::new(),
    });
    assert!(!status.ready);
    assert_eq!(status.diagnostics[0].code, "NO_DISTRIBUTIONS");
}

#[test]
fn only_wsl1_distros_produces_distro_wsl1_error() {
    let mut d = healthy_distro("Legacy");
    d.wsl_version = 1;
    d.supported = false;
    let status = evaluate(&DiagnosticInputs {
        platform: "windows".to_string(),
        wsl_installed: true,
        distributions: vec![d],
        saved_distribution: None,
        bridge_errors: HashMap::new(),
        cluster_unreachable: HashMap::new(),
    });
    assert!(!status.ready);
    assert_eq!(status.diagnostics[0].code, "DISTRO_WSL1");
}

#[test]
fn stopped_distro_produces_distro_stopped_and_skips_later_gates() {
    let mut d = healthy_distro("Ubuntu");
    d.state = DistroState::Stopped;
    d.has_colima = None;
    d.has_docker = None;
    d.kvm_available = None;

    let status = evaluate(&DiagnosticInputs {
        platform: "windows".to_string(),
        wsl_installed: true,
        distributions: vec![d],
        saved_distribution: None,
        bridge_errors: HashMap::new(),
        cluster_unreachable: HashMap::new(),
    });
    assert!(!status.ready);
    assert_eq!(status.diagnostics.len(), 1);
    assert_eq!(status.diagnostics[0].code, "DISTRO_STOPPED");
}

#[test]
fn missing_colima_and_docker_and_kvm_and_runtime_diagnostics_order_by_severity() {
    let mut d = healthy_distro("Ubuntu");
    d.has_colima = Some(false);
    d.has_docker = Some(false);
    d.kvm_available = Some(false);

    let mut bridge_errors = HashMap::new();
    bridge_errors.insert("default".to_string(), "pipe denied".to_string());
    let mut cluster_unreachable = HashMap::new();
    cluster_unreachable.insert("default".to_string(), "timeout".to_string());

    let status = evaluate(&DiagnosticInputs {
        platform: "windows".to_string(),
        wsl_installed: true,
        distributions: vec![d],
        saved_distribution: None,
        bridge_errors,
        cluster_unreachable,
    });
    assert!(!status.ready);
    let codes: Vec<&str> = status.diagnostics.iter().map(|d| d.code.as_str()).collect();
    assert!(codes.contains(&"COLIMA_MISSING"));
    assert!(codes.contains(&"DOCKER_CLI_MISSING"));
    assert!(codes.contains(&"KVM_UNAVAILABLE"));
    assert!(codes.contains(&"BRIDGE_FAILED"));
    assert!(codes.contains(&"CLUSTER_UNREACHABLE"));

    // All Error diagnostics appear before Warning diagnostics.
    let first_warn = status
        .diagnostics
        .iter()
        .position(|d| d.severity == DiagnosticSeverity::Warning)
        .unwrap();
    let last_err = status
        .diagnostics
        .iter()
        .rposition(|d| d.severity == DiagnosticSeverity::Error)
        .unwrap();
    assert!(last_err < first_warn);
}

#[test]
fn kvm_warning_alone_keeps_ready_true_and_clears_when_fixed() {
    let mut d = healthy_distro("Ubuntu");
    d.kvm_available = Some(false);
    let warn_status = evaluate(&DiagnosticInputs {
        platform: "windows".to_string(),
        wsl_installed: true,
        distributions: vec![d.clone()],
        saved_distribution: None,
        bridge_errors: HashMap::new(),
        cluster_unreachable: HashMap::new(),
    });
    assert!(warn_status.ready);
    assert_eq!(warn_status.diagnostics.len(), 1);
    assert_eq!(warn_status.diagnostics[0].code, "KVM_UNAVAILABLE");

    d.kvm_available = Some(true);
    let clean_status = evaluate(&DiagnosticInputs {
        platform: "windows".to_string(),
        wsl_installed: true,
        distributions: vec![d],
        saved_distribution: None,
        bridge_errors: HashMap::new(),
        cluster_unreachable: HashMap::new(),
    });
    assert!(clean_status.ready);
    assert!(clean_status.diagnostics.is_empty());
}
