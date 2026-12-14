//! Unit tests for WSL2 path translation (`\\wsl.localhost\<distro>\...` and `/mnt/<drive>/...`).
use nebulima_lib::platform::wsl::paths::{
    unc_colima_root, unc_kube_config_path, unc_path, windows_path_to_wsl_mnt,
};
use std::path::PathBuf;

#[test]
fn builds_unc_paths_for_distro_home_colima_and_kube() {
    assert_eq!(
        unc_path("Ubuntu-24.04", "/home/alice/.colima/default/colima.yaml"),
        PathBuf::from(r"\\wsl.localhost\Ubuntu-24.04\home\alice\.colima\default\colima.yaml")
    );
    assert_eq!(
        unc_colima_root("Ubuntu", "/home/alice"),
        PathBuf::from(r"\\wsl.localhost\Ubuntu\home\alice\.colima")
    );
    assert_eq!(
        unc_kube_config_path("Ubuntu", "/home/alice"),
        PathBuf::from(r"\\wsl.localhost\Ubuntu\home\alice\.kube\config")
    );
}

#[test]
fn converts_windows_drive_paths_to_wsl_mnt() {
    assert_eq!(
        windows_path_to_wsl_mnt(r"C:\Users\Alice\Projects\app"),
        Some("/mnt/c/Users/Alice/Projects/app".to_string())
    );
    assert_eq!(
        windows_path_to_wsl_mnt("D:/data/work"),
        Some("/mnt/d/data/work".to_string())
    );
    assert_eq!(windows_path_to_wsl_mnt("/already/posix"), None);
    assert_eq!(windows_path_to_wsl_mnt("relative/path"), None);
}
