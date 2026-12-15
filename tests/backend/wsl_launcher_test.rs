//! Unit tests for the WSL launcher argv allowlist (contracts/wsl-launcher.md).
use nebulima_lib::platform::wsl::launcher::{
    build_ca_stdin_args, build_colima_args, build_dial_stdio_args, build_keepalive_args,
    build_kvm_check_args, build_list_distros_args, build_list_running_args,
    build_resolve_home_args, build_start_distro_args, build_status_args, build_tool_check_args,
    WslTool,
};

fn enumerated() -> Vec<String> {
    vec!["Ubuntu".to_string(), "Debian".to_string()]
}

#[test]
fn l1_to_l3_global_probes_match_contract() {
    assert_eq!(build_list_distros_args(), vec!["--list", "--verbose"]);
    assert_eq!(
        build_list_running_args(),
        vec!["--list", "--running", "--quiet"]
    );
    assert_eq!(build_status_args(), vec!["--status"]);
}

const EXPECTED_PREFIX: &str = "for d in /home/linuxbrew/.linuxbrew/bin /home/linuxbrew/.linuxbrew/sbin \"$HOME/.linuxbrew/bin\" \"$HOME/.local/bin\"; do [ -d \"$d\" ] && PATH=\"$d:$PATH\"; done; ";

#[test]
fn l4_to_l6_and_l10_l11_distro_commands_match_contract() {
    let distros = enumerated();
    assert_eq!(
        build_resolve_home_args("Ubuntu", &distros).unwrap(),
        vec![
            "-d",
            "Ubuntu",
            "--exec",
            "bash",
            "-lc",
            "printf \"%s\\n%s\" \"$(id -un)\" \"$HOME\"",
        ]
    );
    assert_eq!(
        build_tool_check_args("Ubuntu", &distros, WslTool::Colima).unwrap(),
        vec![
            "-d",
            "Ubuntu",
            "--exec",
            "bash",
            "-lc",
            &format!("{EXPECTED_PREFIX}command -v \"$1\""),
            "_",
            "colima",
        ]
    );
    assert_eq!(
        build_tool_check_args("Ubuntu", &distros, WslTool::Docker).unwrap(),
        vec![
            "-d",
            "Ubuntu",
            "--exec",
            "bash",
            "-lc",
            &format!("{EXPECTED_PREFIX}command -v \"$1\""),
            "_",
            "docker",
        ]
    );
    assert_eq!(
        build_kvm_check_args("Ubuntu", &distros).unwrap(),
        vec![
            "-d",
            "Ubuntu",
            "--exec",
            "sh",
            "-c",
            "test -c /dev/kvm && test -r /dev/kvm && test -w /dev/kvm",
        ]
    );
    assert_eq!(
        build_keepalive_args("Ubuntu", &distros).unwrap(),
        vec!["-d", "Ubuntu", "--exec", "sleep", "infinity"]
    );
    assert_eq!(
        build_start_distro_args("Ubuntu", &distros).unwrap(),
        vec!["-d", "Ubuntu", "--exec", "true"]
    );
}

#[test]
fn l7_and_l8_colima_cli_use_exec_positional_args_and_reject_hostile_profiles() {
    let distros = enumerated();
    let args = vec!["list".to_string(), "--json".to_string()];
    assert_eq!(
        build_colima_args("Ubuntu", &distros, &args).unwrap(),
        vec![
            "-d",
            "Ubuntu",
            "--exec",
            "bash",
            "-lc",
            &format!("{EXPECTED_PREFIX}exec colima \"$@\""),
            "_",
            "list",
            "--json",
        ]
    );
    assert_eq!(
        build_ca_stdin_args("Ubuntu", &distros, &args).unwrap(),
        vec![
            "-d",
            "Ubuntu",
            "--exec",
            "bash",
            "-lc",
            &format!("{EXPECTED_PREFIX}exec colima \"$@\""),
            "_",
            "list",
            "--json",
        ]
    );

    // Hostile profile names passed in args are kept as inert single argv elements after `_`,
    // never interpolated into the script string.
    for hostile in ["; rm -rf /", "$(id)", "\"quoted\"", "a b", "../etc"] {
        let built = build_colima_args(
            "Ubuntu",
            &distros,
            &["status".to_string(), "-p".to_string(), hostile.to_string()],
        )
        .unwrap();
        assert_eq!(built[5], format!("{EXPECTED_PREFIX}exec colima \"$@\""));
        assert_eq!(built.last().unwrap(), hostile);
    }
}

#[test]
fn l9_dial_stdio_validates_socket_path_before_building() {
    let distros = enumerated();
    let ok = build_dial_stdio_args(
        "Ubuntu",
        &distros,
        "/home/alice/.colima/work/docker.sock",
        "/home/alice",
    )
    .unwrap();
    assert_eq!(
        ok,
        vec![
            "-d",
            "Ubuntu",
            "--exec",
            "bash",
            "-lc",
            &format!("{EXPECTED_PREFIX}exec docker -H \"$1\" system dial-stdio"),
            "_",
            "unix:///home/alice/.colima/work/docker.sock",
        ]
    );

    assert!(build_dial_stdio_args("Ubuntu", &distros, "/var/run/docker.sock", "/home/alice").is_err());
    assert!(build_dial_stdio_args(
        "Ubuntu",
        &distros,
        "/home/alice/.colima/../etc/docker.sock",
        "/home/alice"
    )
    .is_err());
}

#[test]
fn rejects_distro_not_in_enumeration() {
    let distros = enumerated();
    assert!(build_resolve_home_args("Arch", &distros).is_err());
    assert!(build_start_distro_args("Ubuntu; rm -rf /", &distros).is_err());
    assert!(build_colima_args("docker-desktop", &distros, &["list".to_string()]).is_err());
}
