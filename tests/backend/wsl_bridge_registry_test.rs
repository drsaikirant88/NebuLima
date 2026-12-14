//! Unit tests for the `ProfileConnection` registry, connection state transitions,
//! and the stale-helper sweep decision function (FR-016..FR-020).
use nebulima_lib::platform::wsl::registry::{
    is_stale_wsl_helper_command, should_retry_reconnect, BridgeRegistry, ConnectionState,
};

#[test]
fn registry_enforces_at_most_one_connection_per_profile_and_reuses_healthy() {
    let mut reg = BridgeRegistry::default();
    let first = reg.register("work", r"\\.\pipe\nebulima-work-1");
    assert_eq!(first.state, ConnectionState::Connecting);

    reg.set_state("work", ConnectionState::Connected);
    let reused = reg.get("work").unwrap();
    assert_eq!(reused.pipe_name, r"\\.\pipe\nebulima-work-1");
    assert_eq!(reused.state, ConnectionState::Connected);

    // Registering again does not duplicate; there is still one entry.
    reg.register("work", r"\\.\pipe\nebulima-work-2");
    assert_eq!(reg.len(), 1);
    assert_eq!(reg.get("work").unwrap().pipe_name, r"\\.\pipe\nebulima-work-2");

    reg.remove("work");
    assert!(reg.get("work").is_none());
    assert_eq!(reg.len(), 0);
}

#[test]
fn clear_all_removes_all_connections_on_distro_switch_or_exit() {
    let mut reg = BridgeRegistry::default();
    reg.register("a", r"\\.\pipe\a");
    reg.register("b", r"\\.\pipe\b");
    assert_eq!(reg.len(), 2);

    let removed = reg.clear_all();
    assert_eq!(removed.len(), 2);
    assert_eq!(reg.len(), 0);
}

#[test]
fn reconnect_backoff_retries_only_while_profile_and_distro_running() {
    assert!(should_retry_reconnect(true, true));
    assert!(!should_retry_reconnect(false, true));
    assert!(!should_retry_reconnect(true, false));
    assert!(!should_retry_reconnect(false, false));
}

#[test]
fn stale_helper_sweep_matches_only_nebulima_wsl_helpers() {
    assert!(is_stale_wsl_helper_command(
        r"C:\Windows\System32\wsl.exe -d Ubuntu --exec docker -H unix:///home/a/.colima/default/docker.sock system dial-stdio",
        1000,
        2000
    ));
    assert!(is_stale_wsl_helper_command(
        "wsl.exe -d Ubuntu --exec sleep infinity",
        1000,
        2001
    ));
    // Never kill current process or unrelated commands.
    assert!(!is_stale_wsl_helper_command(
        "wsl.exe -d Ubuntu --exec sleep infinity",
        1000,
        1000
    ));
    assert!(!is_stale_wsl_helper_command(
        "wsl.exe -d Ubuntu --exec bash",
        1000,
        2002
    ));
    assert!(!is_stale_wsl_helper_command("notepad.exe", 1000, 2003));
}
