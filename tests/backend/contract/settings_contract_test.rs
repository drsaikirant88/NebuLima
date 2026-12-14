//! Contract test for the Settings & diagnostics IPC surface. The `#[tauri::command]`
//! wrappers in `commands/settings.rs` are thin pass-throughs over `state::NebuLimaSettings`;
//! this test exercises that persistence/patch logic directly, including the
//! absent-vs-null distinction `update_settings`'s `Partial<NebuLimaSettings>` input relies on.
use nebulima_lib::state::{NebuLimaSettings, QuitBehavior, SettingsPatch, ThemeMode};

#[test]
fn default_settings_match_contract_defaults() {
    let settings = NebuLimaSettings::default();
    assert_eq!(settings.theme_mode, ThemeMode::Dark);
    assert_eq!(settings.last_active_profile_name, None);
    assert_eq!(settings.wsl_distro, None);
    assert_eq!(settings.quit_behavior, QuitBehavior::Ask);
}

#[test]
fn save_then_load_round_trips() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("settings.json");

    let settings = NebuLimaSettings {
        theme_mode: ThemeMode::Light,
        last_active_profile_name: Some("work".to_string()),
        wsl_distro: Some("Ubuntu".to_string()),
        quit_behavior: QuitBehavior::Stop,
    };
    settings.save(&path).unwrap();

    let loaded = NebuLimaSettings::load(&path);
    assert_eq!(loaded.theme_mode, ThemeMode::Light);
    assert_eq!(loaded.last_active_profile_name, Some("work".to_string()));
    assert_eq!(loaded.wsl_distro, Some("Ubuntu".to_string()));
    assert_eq!(loaded.quit_behavior, QuitBehavior::Stop);
}

#[test]
fn load_falls_back_to_defaults_when_file_is_missing() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("does-not-exist.json");
    let loaded = NebuLimaSettings::load(&path);
    assert_eq!(loaded.theme_mode, ThemeMode::Dark);
}

#[test]
fn absent_patch_field_leaves_existing_value_untouched() {
    let mut settings = NebuLimaSettings {
        theme_mode: ThemeMode::Light,
        last_active_profile_name: Some("work".to_string()),
        wsl_distro: Some("Ubuntu".to_string()),
        quit_behavior: QuitBehavior::Keep,
    };
    // `{}` — field entirely absent from the JSON body.
    let patch: SettingsPatch = serde_json::from_str("{}").unwrap();
    settings.apply_patch(patch);
    assert_eq!(settings.theme_mode, ThemeMode::Light);
    assert_eq!(settings.last_active_profile_name, Some("work".to_string()));
    assert_eq!(settings.wsl_distro, Some("Ubuntu".to_string()));
    assert_eq!(settings.quit_behavior, QuitBehavior::Keep);
}

#[test]
fn null_patch_field_explicitly_clears_the_value() {
    let mut settings = NebuLimaSettings {
        theme_mode: ThemeMode::Light,
        last_active_profile_name: Some("work".to_string()),
        wsl_distro: Some("Ubuntu".to_string()),
        quit_behavior: QuitBehavior::Ask,
    };
    // `{ "lastActiveProfileName": null }` — present but explicitly null.
    let patch: SettingsPatch =
        serde_json::from_str(r#"{"lastActiveProfileName": null, "wslDistro": null}"#).unwrap();
    settings.apply_patch(patch);
    assert_eq!(settings.last_active_profile_name, None);
    assert_eq!(settings.wsl_distro, None);
}

#[test]
fn present_patch_field_overwrites_the_value() {
    let mut settings = NebuLimaSettings::default();
    let patch: SettingsPatch = serde_json::from_str(r#"{"themeMode": "light"}"#).unwrap();
    settings.apply_patch(patch);
    assert_eq!(settings.theme_mode, ThemeMode::Light);
}

#[test]
fn settings_serialize_to_camel_case_json() {
    let settings = NebuLimaSettings {
        theme_mode: ThemeMode::Dark,
        last_active_profile_name: Some("default".to_string()),
        wsl_distro: Some("Ubuntu".to_string()),
        quit_behavior: QuitBehavior::Ask,
    };
    let json = serde_json::to_value(&settings).unwrap();
    assert_eq!(json["themeMode"], "dark");
    assert_eq!(json["lastActiveProfileName"], "default");
    assert_eq!(json["wslDistro"], "Ubuntu");
    assert_eq!(json["quitBehavior"], "ask");
}

#[test]
fn legacy_settings_file_without_wsl_fields_loads_with_defaults() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("settings.json");
    std::fs::write(&path, r#"{"themeMode":"light","lastActiveProfileName":"work"}"#).unwrap();
    let loaded = NebuLimaSettings::load(&path);
    assert_eq!(loaded.theme_mode, ThemeMode::Light);
    assert_eq!(loaded.last_active_profile_name, Some("work".to_string()));
    assert_eq!(loaded.wsl_distro, None);
    assert_eq!(loaded.quit_behavior, QuitBehavior::Ask);
}
