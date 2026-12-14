//! Unit tests for the FR-003 distribution selection order:
//! saved choice (if present & supported) -> default distro with Colima
//! -> first supported distro with Colima -> default distro.
use nebulima_lib::platform::wsl::distros::{select_distribution, DistroState, WslDistribution};

fn distro(name: &str, state: DistroState, wsl_version: u8, is_default: bool, has_colima: Option<bool>) -> WslDistribution {
    WslDistribution {
        name: name.to_string(),
        state,
        wsl_version,
        is_default,
        has_colima,
        has_docker: None,
        kvm_available: None,
        supported: wsl_version == 2,
    }
}

#[test]
fn keeps_saved_choice_when_present_and_supported_even_if_stopped_with_unknown_colima() {
    let distros = vec![
        distro("Ubuntu", DistroState::Running, 2, true, Some(true)),
        distro("Debian", DistroState::Stopped, 2, false, None),
    ];
    let res = select_distribution(&distros, Some("Debian"));
    assert_eq!(res.selected_distribution.as_deref(), Some("Debian"));
    assert!(!res.saved_distribution_missing);
}

#[test]
fn falls_back_with_missing_flag_when_saved_distro_is_gone() {
    let distros = vec![
        distro("Ubuntu", DistroState::Running, 2, true, Some(false)),
        distro("Debian", DistroState::Running, 2, false, Some(true)),
    ];
    let res = select_distribution(&distros, Some("Arch"));
    assert_eq!(res.selected_distribution.as_deref(), Some("Debian"));
    assert!(res.saved_distribution_missing);
}

#[test]
fn prefers_default_with_colima_over_other_colima_distro() {
    let distros = vec![
        distro("Debian", DistroState::Running, 2, false, Some(true)),
        distro("Ubuntu", DistroState::Running, 2, true, Some(true)),
    ];
    let res = select_distribution(&distros, None);
    assert_eq!(res.selected_distribution.as_deref(), Some("Ubuntu"));
    assert!(!res.saved_distribution_missing);
}

#[test]
fn falls_back_to_default_supported_when_none_have_colima() {
    let distros = vec![
        distro("Debian", DistroState::Running, 2, false, Some(false)),
        distro("Ubuntu", DistroState::Running, 2, true, Some(false)),
    ];
    let res = select_distribution(&distros, None);
    assert_eq!(res.selected_distribution.as_deref(), Some("Ubuntu"));
}

#[test]
fn ignores_wsl1_saved_choice_and_picks_supported() {
    let distros = vec![
        distro("Legacy", DistroState::Running, 1, true, Some(true)),
        distro("Ubuntu-24.04", DistroState::Running, 2, false, Some(false)),
    ];
    let res = select_distribution(&distros, Some("Legacy"));
    assert_eq!(res.selected_distribution.as_deref(), Some("Ubuntu-24.04"));
}
