//! Unit tests for `wsl -l -v` output parsing (UTF-16LE, UTF-8, localized headers,
//! spaces in distro names, default `*` marker, WSL1, docker-desktop exclusions).
use nebulima_lib::platform::wsl::distros::{parse_wsl_list_verbose, DistroState};

fn to_utf16le_with_bom(s: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFE];
    for u in s.encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    bytes
}

#[test]
fn parses_utf16le_with_bom_and_excludes_docker_desktop() {
    let raw = "  NAME                   STATE           VERSION\r\n\
               * Ubuntu-24.04           Running         2\r\n\
                 docker-desktop         Running         2\r\n\
                 docker-desktop-data    Stopped         2\r\n\
                 Debian                 Stopped         2\r\n";
    let parsed = parse_wsl_list_verbose(&to_utf16le_with_bom(raw));
    assert_eq!(parsed.len(), 2);

    assert_eq!(parsed[0].name, "Ubuntu-24.04");
    assert_eq!(parsed[0].state, DistroState::Running);
    assert_eq!(parsed[0].wsl_version, 2);
    assert!(parsed[0].is_default);
    assert!(parsed[0].supported);

    assert_eq!(parsed[1].name, "Debian");
    assert_eq!(parsed[1].state, DistroState::Stopped);
    assert_eq!(parsed[1].wsl_version, 2);
    assert!(!parsed[1].is_default);
    assert!(parsed[1].supported);
}

#[test]
fn parses_utf8_with_localized_header_spaces_and_wsl1() {
    let raw = "  NOMBRE                 ESTADO          VERSIÓN\n\
                 Ubuntu with spaces     Stopped         1\n\
                 Alpine Linux           Running         2\n";
    let parsed = parse_wsl_list_verbose(raw.as_bytes());
    assert_eq!(parsed.len(), 2);

    assert_eq!(parsed[0].name, "Ubuntu with spaces");
    assert_eq!(parsed[0].state, DistroState::Stopped);
    assert_eq!(parsed[0].wsl_version, 1);
    assert!(!parsed[0].is_default);
    assert!(!parsed[0].supported);

    assert_eq!(parsed[1].name, "Alpine Linux");
    assert_eq!(parsed[1].state, DistroState::Running);
    assert_eq!(parsed[1].wsl_version, 2);
    assert!(!parsed[1].is_default);
    assert!(parsed[1].supported);
}

#[test]
fn empty_output_returns_empty_list() {
    assert!(parse_wsl_list_verbose(&[]).is_empty());
    assert!(parse_wsl_list_verbose(&to_utf16le_with_bom("  NAME   STATE   VERSION\r\n")).is_empty());
}
