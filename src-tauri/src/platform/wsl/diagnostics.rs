//! Pure WSL2 environment diagnostics evaluator (FR-001 to FR-011).
use crate::platform::wsl::distros::{select_distribution, DistroState, WslDistribution};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticAction {
    pub kind: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentDiagnostic {
    pub code: String,
    pub severity: DiagnosticSeverity,
    pub message_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<DiagnosticAction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentStatus {
    pub platform: String,
    pub wsl_installed: Option<bool>,
    pub distributions: Vec<WslDistribution>,
    pub selected_distribution: Option<String>,
    pub saved_distribution_missing: bool,
    pub diagnostics: Vec<EnvironmentDiagnostic>,
    pub ready: bool,
}

#[derive(Debug, Clone, Default)]
pub struct DiagnosticInputs {
    pub platform: String,
    pub wsl_installed: bool,
    pub distributions: Vec<WslDistribution>,
    pub saved_distribution: Option<String>,
    pub bridge_errors: HashMap<String, String>,
    pub cluster_unreachable: HashMap<String, String>,
}

fn diag(
    code: &str,
    severity: DiagnosticSeverity,
    message_key: &str,
    detail: Option<String>,
    action: Option<(&str, &str)>,
) -> EnvironmentDiagnostic {
    EnvironmentDiagnostic {
        code: code.to_string(),
        severity,
        message_key: message_key.to_string(),
        detail,
        action: action.map(|(kind, label)| DiagnosticAction {
            kind: kind.to_string(),
            label: label.to_string(),
        }),
    }
}

/// Evaluates environment probe inputs into `EnvironmentStatus`.
///
/// Evaluation order (stops at the first failing gate so later gates stay unknown):
/// WSL installed -> distros exist -> selection supported -> distro running ->
/// Colima/Docker present -> KVM -> runtime diagnostics (bridge / cluster).
pub fn evaluate(inputs: &DiagnosticInputs) -> EnvironmentStatus {
    if !inputs.wsl_installed {
        return EnvironmentStatus {
            platform: inputs.platform.clone(),
            wsl_installed: Some(false),
            distributions: Vec::new(),
            selected_distribution: None,
            saved_distribution_missing: inputs.saved_distribution.is_some(),
            diagnostics: vec![diag(
                "WSL_NOT_INSTALLED",
                DiagnosticSeverity::Error,
                "env.diagnostic.wslNotInstalled",
                None,
                Some(("open_instructions", "Open instructions")),
            )],
            ready: false,
        };
    }

    let selection = select_distribution(
        &inputs.distributions,
        inputs.saved_distribution.as_deref(),
    );
    let mut diagnostics = Vec::new();

    if inputs.distributions.is_empty() || selection.selected_distribution.is_none() {
        let only_wsl1 = !inputs.distributions.is_empty()
            && inputs.distributions.iter().all(|d| !d.supported);
        if only_wsl1 {
            diagnostics.push(diag(
                "DISTRO_WSL1",
                DiagnosticSeverity::Error,
                "env.diagnostic.distroWsl1",
                None,
                Some(("open_instructions", "Open instructions")),
            ));
        } else {
            diagnostics.push(diag(
                "NO_DISTRIBUTIONS",
                DiagnosticSeverity::Error,
                "env.diagnostic.noDistributions",
                None,
                Some(("open_instructions", "Open instructions")),
            ));
        }

        return EnvironmentStatus {
            platform: inputs.platform.clone(),
            wsl_installed: Some(true),
            distributions: inputs.distributions.clone(),
            selected_distribution: None,
            saved_distribution_missing: selection.saved_distribution_missing,
            diagnostics,
            ready: false,
        };
    }

    let selected_name = selection.selected_distribution.clone().unwrap();
    if let Some(selected) = inputs.distributions.iter().find(|d| d.name == selected_name) {
        if !selected.supported {
            diagnostics.push(diag(
                "DISTRO_WSL1",
                DiagnosticSeverity::Error,
                "env.diagnostic.distroWsl1",
                Some(selected.name.clone()),
                Some(("open_instructions", "Open instructions")),
            ));
        } else if selected.state != DistroState::Running {
            diagnostics.push(diag(
                "DISTRO_STOPPED",
                DiagnosticSeverity::Error,
                "env.diagnostic.distroStopped",
                Some(selected.name.clone()),
                Some(("start_distro", "Start distribution")),
            ));
        } else {
            if selected.has_colima == Some(false) {
                let has_other_colima = inputs
                    .distributions
                    .iter()
                    .any(|d| d.name != selected.name && d.supported && d.has_colima == Some(true));
                let action = if has_other_colima {
                    Some(("switch_distro", "Switch distribution"))
                } else {
                    Some(("open_instructions", "Open instructions"))
                };
                diagnostics.push(diag(
                    "COLIMA_MISSING",
                    DiagnosticSeverity::Error,
                    "env.diagnostic.colimaMissing",
                    Some(selected.name.clone()),
                    action,
                ));
            }
            if selected.has_docker == Some(false) {
                diagnostics.push(diag(
                    "DOCKER_CLI_MISSING",
                    DiagnosticSeverity::Error,
                    "env.diagnostic.dockerCliMissing",
                    Some(selected.name.clone()),
                    Some(("open_instructions", "Open instructions")),
                ));
            }
            if selected.kvm_available == Some(false) {
                diagnostics.push(diag(
                    "KVM_UNAVAILABLE",
                    DiagnosticSeverity::Warning,
                    "env.diagnostic.kvmUnavailable",
                    Some(selected.name.clone()),
                    Some(("open_instructions", "Open instructions")),
                ));
            }
        }
    }

    for (profile, detail) in &inputs.bridge_errors {
        diagnostics.push(diag(
            "BRIDGE_FAILED",
            DiagnosticSeverity::Error,
            "env.diagnostic.bridgeFailed",
            Some(format!("{profile}: {detail}")),
            Some(("retry_bridge", "Retry")),
        ));
    }

    for (profile, detail) in &inputs.cluster_unreachable {
        diagnostics.push(diag(
            "CLUSTER_UNREACHABLE",
            DiagnosticSeverity::Warning,
            "env.diagnostic.clusterUnreachable",
            Some(format!("{profile}: {detail}")),
            Some(("open_instructions", "Troubleshooting")),
        ));
    }

    // Order by severity (Error before Warning).
    diagnostics.sort_by_key(|d| match d.severity {
        DiagnosticSeverity::Error => 0,
        DiagnosticSeverity::Warning => 1,
    });

    let ready = !diagnostics
        .iter()
        .any(|d| d.severity == DiagnosticSeverity::Error);

    EnvironmentStatus {
        platform: inputs.platform.clone(),
        wsl_installed: Some(true),
        distributions: inputs.distributions.clone(),
        selected_distribution: Some(selected_name),
        saved_distribution_missing: selection.saved_distribution_missing,
        diagnostics,
        ready,
    }
}
