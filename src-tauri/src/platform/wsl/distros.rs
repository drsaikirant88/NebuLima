//! WSL2 distribution enumeration parsing (`wsl --list --verbose`) and FR-003 selection.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DistroState {
    Running,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WslDistribution {
    pub name: String,
    pub state: DistroState,
    pub wsl_version: u8,
    pub is_default: bool,
    pub has_colima: Option<bool>,
    pub has_docker: Option<bool>,
    pub kvm_available: Option<bool>,
    pub supported: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionResult {
    pub selected_distribution: Option<String>,
    pub saved_distribution_missing: bool,
}

fn decode_wsl_output(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    // UTF-16LE with BOM, or heuristic when every odd byte in the prefix is NUL.
    let is_utf16le = bytes.starts_with(&[0xFF, 0xFE])
        || (bytes.len() >= 4 && bytes[1] == 0 && bytes[3] == 0);

    let text = if is_utf16le {
        let slice = if bytes.starts_with(&[0xFF, 0xFE]) {
            &bytes[2..]
        } else {
            bytes
        };
        let u16s: Vec<u16> = slice
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };

    text.replace(['\u{FEFF}', '\0'], "")
}

/// Parses `wsl.exe --list --verbose` output.
/// - Skips the header row by position (works for any OS language).
/// - Reads the `*` default marker.
/// - Splits `<name> <state> <version>` from the right so distro names with spaces parse.
/// - Excludes `docker-desktop` and `docker-desktop-data`.
pub fn parse_wsl_list_verbose(bytes: &[u8]) -> Vec<WslDistribution> {
    let text = decode_wsl_output(bytes);
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());

    // Skip header row by position.
    if lines.next().is_none() {
        return Vec::new();
    }

    let mut distros = Vec::new();
    for line in lines {
        let (is_default, rest) = if let Some(stripped) = line.strip_prefix('*') {
            (true, stripped.trim_start())
        } else {
            (false, line)
        };

        let Some((before_ver, ver_str)) = rsplit_last_token(rest) else {
            continue;
        };
        let Ok(wsl_version) = ver_str.parse::<u8>() else {
            continue;
        };
        let Some((name_part, state_str)) = rsplit_last_token(before_ver) else {
            continue;
        };

        let name = name_part.trim();
        if name.is_empty() || name == "docker-desktop" || name == "docker-desktop-data" {
            continue;
        }

        let state = if state_str.eq_ignore_ascii_case("running") {
            DistroState::Running
        } else {
            DistroState::Stopped
        };

        distros.push(WslDistribution {
            name: name.to_string(),
            state,
            wsl_version,
            is_default,
            has_colima: None,
            has_docker: None,
            kvm_available: None,
            supported: wsl_version == 2,
        });
    }

    distros
}

fn rsplit_last_token(s: &str) -> Option<(&str, &str)> {
    let trimmed = s.trim_end();
    let idx = trimmed.rfind(char::is_whitespace)?;
    let (head, tail) = trimmed.split_at(idx);
    Some((head.trim_end(), tail.trim_start()))
}

/// Parses `wsl.exe --list --running --quiet` output into distro names.
pub fn parse_wsl_running_quiet(bytes: &[u8]) -> Vec<String> {
    let text = decode_wsl_output(bytes);
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && *l != "docker-desktop" && *l != "docker-desktop-data")
        .map(ToString::to_string)
        .collect()
}

/// FR-003 distribution selection order:
/// 1. Saved choice if still present and supported.
/// 2. Default supported distro if it has Colima (`has_colima == Some(true)`).
/// 3. First supported distro with Colima.
/// 4. Default supported distro.
/// 5. First supported distro.
pub fn select_distribution(
    distros: &[WslDistribution],
    saved: Option<&str>,
) -> SelectionResult {
    let saved_distribution_missing = saved
        .filter(|s| !s.is_empty())
        .is_some_and(|s| !distros.iter().any(|d| d.name == s));

    if let Some(saved_name) = saved.filter(|s| !s.is_empty()) {
        if let Some(found) = distros.iter().find(|d| d.name == saved_name && d.supported) {
            return SelectionResult {
                selected_distribution: Some(found.name.clone()),
                saved_distribution_missing: false,
            };
        }
    }

    if let Some(d) = distros
        .iter()
        .find(|d| d.supported && d.is_default && d.has_colima == Some(true))
    {
        return SelectionResult {
            selected_distribution: Some(d.name.clone()),
            saved_distribution_missing,
        };
    }

    if let Some(d) = distros
        .iter()
        .find(|d| d.supported && d.has_colima == Some(true))
    {
        return SelectionResult {
            selected_distribution: Some(d.name.clone()),
            saved_distribution_missing,
        };
    }

    if let Some(d) = distros.iter().find(|d| d.supported && d.is_default) {
        return SelectionResult {
            selected_distribution: Some(d.name.clone()),
            saved_distribution_missing,
        };
    }

    let first_supported = distros.iter().find(|d| d.supported).map(|d| d.name.clone());
    SelectionResult {
        selected_distribution: first_supported,
        saved_distribution_missing,
    }
}
