//! Unit tests for POSIX-string socket-path validation (used on both native and WSL
//! targets without depending on `std::path::Path` OS separator semantics).
use nebulima_lib::docker::socket::{
    validate_posix_colima_socket_for_profile, validate_posix_colima_socket_str,
};

const HOME: &str = "/home/alice";

#[test]
fn accepts_only_colima_profile_socket_shaped_posix_paths() {
    assert_eq!(
        validate_posix_colima_socket_str("/home/alice/.colima/work/docker.sock", HOME).unwrap(),
        "work"
    );
    assert_eq!(
        validate_posix_colima_socket_str("/home/alice/.colima/default/docker.sock", HOME).unwrap(),
        "default"
    );
}

#[test]
fn rejects_traversal_and_dot_segments() {
    assert!(validate_posix_colima_socket_str("/home/alice/.colima/../etc/docker.sock", HOME).is_err());
    assert!(validate_posix_colima_socket_str("/home/alice/.colima/work/./docker.sock", HOME).is_err());
    assert!(validate_posix_colima_socket_str("/home/alice/.colima/work/../work/docker.sock", HOME).is_err());
}

#[test]
fn rejects_extra_segments_and_wrong_filename() {
    assert!(validate_posix_colima_socket_str("/home/alice/.colima/work/docker.sock/extra", HOME).is_err());
    assert!(validate_posix_colima_socket_str("/home/alice/.colima/work/not-docker.sock", HOME).is_err());
    assert!(validate_posix_colima_socket_str("/home/alice/.colima/docker.sock", HOME).is_err());
    assert!(validate_posix_colima_socket_str("/home/alice/.colima//docker.sock", HOME).is_err());
}

#[test]
fn rejects_relative_paths_backslashes_and_other_roots() {
    assert!(validate_posix_colima_socket_str("relative/.colima/work/docker.sock", HOME).is_err());
    assert!(validate_posix_colima_socket_str("/var/run/docker.sock", HOME).is_err());
    assert!(validate_posix_colima_socket_str("/tmp/evil.sock", HOME).is_err());
    assert!(validate_posix_colima_socket_str("/home/bob/.colima/work/docker.sock", HOME).is_err());
    assert!(validate_posix_colima_socket_str("/home/alice\\.colima\\work\\docker.sock", HOME).is_err());
    assert!(validate_posix_colima_socket_str("", HOME).is_err());
}

#[test]
fn for_profile_enforces_exact_match() {
    let p = "/home/alice/.colima/work/docker.sock";
    assert!(validate_posix_colima_socket_for_profile(p, HOME, "work").is_ok());
    assert!(validate_posix_colima_socket_for_profile(p, HOME, "other").is_err());
    assert!(validate_posix_colima_socket_for_profile(p, HOME, "").is_err());
}
