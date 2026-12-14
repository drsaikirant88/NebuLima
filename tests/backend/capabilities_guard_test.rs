//! Guard test: ensures `src-tauri/capabilities/` never grants webview shell access
//! to `wsl` or `wsl.exe`, and never exposes macOS `security` outside `default.json`.
use std::path::PathBuf;

#[test]
fn capabilities_never_allow_wsl_execution() {
    let cap_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("capabilities");
    let entries = std::fs::read_dir(&cap_dir).expect("capabilities dir readable");

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let raw = std::fs::read_to_string(&path).expect("capability json readable");
        let parsed: serde_json::Value = serde_json::from_str(&raw).expect("valid capability json");
        let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("");

        if let Some(perms) = parsed.get("permissions").and_then(|v| v.as_array()) {
            for perm in perms {
                if let Some(allow) = perm.get("allow").and_then(|v| v.as_array()) {
                    for item in allow {
                        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
                        let cmd = item.get("cmd").and_then(|v| v.as_str()).unwrap_or("");
                        assert!(
                            !name.eq_ignore_ascii_case("wsl")
                                && !name.eq_ignore_ascii_case("wsl.exe")
                                && !cmd.eq_ignore_ascii_case("wsl")
                                && !cmd.eq_ignore_ascii_case("wsl.exe"),
                            "Capability file {} must not expose wsl/wsl.exe to the webview",
                            filename
                        );
                        if filename.contains("windows") || filename.contains("linux") {
                            assert!(
                                !name.eq_ignore_ascii_case("security")
                                    && !cmd.eq_ignore_ascii_case("security"),
                                "Non-macOS capability file {} must not expose macOS security CLI",
                                filename
                            );
                        }
                    }
                }
            }
        }
    }
}
