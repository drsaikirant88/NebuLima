//! Unit tests for `KeepAliveHold` state transitions (FR-037).
use nebulima_lib::platform::wsl::registry::KeepAliveState;

#[test]
fn acquires_on_first_running_profile_and_releases_when_empty() {
    let mut ka = KeepAliveState::default();
    assert!(!ka.is_held());

    // First profile acquires hold.
    assert!(ka.acquire("Ubuntu", "default"));
    assert!(ka.is_held());
    assert_eq!(ka.holder_count(), 1);

    // Second profile reuses existing hold (returns false = no new spawn needed).
    assert!(!ka.acquire("Ubuntu", "work"));
    assert!(ka.is_held());
    assert_eq!(ka.holder_count(), 2);

    // Releasing first keeps hold.
    assert!(!ka.release("default"));
    assert!(ka.is_held());

    // Releasing last releases hold (returns true = tear down sleep process).
    assert!(ka.release("work"));
    assert!(!ka.is_held());
}

#[test]
fn distro_switch_or_exit_clears_all_holders() {
    let mut ka = KeepAliveState::default();
    ka.acquire("Ubuntu", "default");
    ka.acquire("Ubuntu", "work");
    assert!(ka.clear());
    assert!(!ka.is_held());
    assert_eq!(ka.holder_count(), 0);
}
