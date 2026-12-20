use crate::models::AppConfig;
use std::fs;
use std::path::{Path, PathBuf};

pub fn app_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ac-guardian")
}

pub fn config_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn load_config() -> AppConfig {
    load_config_from(&config_path())
}

pub fn load_config_from(path: &Path) -> AppConfig {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str::<AppConfig>(&raw).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    save_config_to(cfg, &config_path())
}

pub fn save_config_to(cfg: &AppConfig, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed to serialize config: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("Failed to write temp config: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Failed to replace config: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AccentColor, CloseBehavior, ThemeId};
    use tempfile::tempdir;

    #[test]
    fn default_config_is_manual_mode() {
        let cfg = AppConfig::default();
        assert!(!cfg.realtime_monitoring, "must default to manual detection");
        assert!(!cfg.auto_restart_on_stuck);
        assert_eq!(cfg.theme, ThemeId::Cyber);
        assert_eq!(cfg.accent, AccentColor::Red);
        assert_eq!(cfg.close_behavior, CloseBehavior::Auto);
        assert_eq!(cfg.poll_interval_secs, 15);
    }

    #[test]
    fn save_and_reload_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.json");
        let cfg = AppConfig {
            realtime_monitoring: true,
            theme: ThemeId::MinimalLight,
            ignored_profile_ids: vec!["74269".into()],
            ..Default::default()
        };

        save_config_to(&cfg, &path).unwrap();
        let loaded = load_config_from(&path);
        assert!(loaded.realtime_monitoring);
        assert_eq!(loaded.theme, ThemeId::MinimalLight);
        assert_eq!(loaded.ignored_profile_ids, vec!["74269".to_string()]);
    }
}
