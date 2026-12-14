//! Pure path-translation helpers for WSL2 (`\\wsl.localhost\<distro>\...` and `/mnt/<drive>/...`).
use std::path::PathBuf;

/// Builds a UNC path into a WSL distribution's filesystem from a POSIX path.
pub fn unc_path(distro: &str, posix_path: &str) -> PathBuf {
    let trimmed = posix_path.trim_start_matches('/');
    let mut s = format!(r"\\wsl.localhost\{distro}");
    if !trimmed.is_empty() {
        s.push('\\');
        s.push_str(&trimmed.replace('/', "\\"));
    }
    PathBuf::from(s)
}

pub fn unc_colima_root(distro: &str, home_posix: &str) -> PathBuf {
    let home = home_posix.trim_end_matches('/');
    unc_path(distro, &format!("{home}/.colima"))
}

pub fn unc_kube_config_path(distro: &str, home_posix: &str) -> PathBuf {
    let home = home_posix.trim_end_matches('/');
    unc_path(distro, &format!("{home}/.kube/config"))
}

/// Converts a Windows drive path like `C:\Users\Alice\app` or `D:/data` to `/mnt/c/Users/Alice/app`.
pub fn windows_path_to_wsl_mnt(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    if bytes.len() < 3 || !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' {
        return None;
    }
    if bytes[2] != b'\\' && bytes[2] != b'/' {
        return None;
    }
    let drive = (bytes[0] as char).to_ascii_lowercase();
    let rest = path[3..].replace('\\', "/");
    let trimmed = rest.trim_start_matches('/');
    if trimmed.is_empty() {
        Some(format!("/mnt/{drive}"))
    } else {
        Some(format!("/mnt/{drive}/{trimmed}"))
    }
}
