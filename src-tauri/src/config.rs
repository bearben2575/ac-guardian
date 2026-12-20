use crate::models::{AppConfig, MigrateDataResult};
use std::fs;
use std::path::{Component, Path, PathBuf};

const POINTER_FILE_NAME: &str = "data_dir.txt";

/// Always points to the default bootstrap location (`%APPDATA%\ac-guardian`).
/// The optional pointer file `data_dir.txt` lives here so moving data never causes a chicken-and-egg lookup.
pub fn default_app_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ac-guardian")
}

pub fn pointer_file_path() -> PathBuf {
    default_app_data_dir().join(POINTER_FILE_NAME)
}

/// Returns the active data directory (reads `data_dir.txt` override if valid and absolute).
pub fn app_data_dir() -> PathBuf {
    resolve_app_data_dir(&default_app_data_dir(), &pointer_file_path())
}

pub fn resolve_app_data_dir(default_dir: &Path, pointer_file: &Path) -> PathBuf {
    if let Ok(raw) = fs::read_to_string(pointer_file) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let p = PathBuf::from(trimmed);
            if p.is_absolute() {
                return p;
            }
        }
    }
    default_dir.to_path_buf()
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

fn normalize_for_compare(path: &Path) -> String {
    let mut normalized = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }

    // Canonicalize the deepest existing ancestor so non-existent targets under
    // 8.3 short paths (e.g. ADMINI~1) or junctions match canonicalized sources.
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let mut probe = normalized.clone();
    let resolved = loop {
        if let Ok(canon) = fs::canonicalize(&probe) {
            let mut full = canon;
            for part in tail.into_iter().rev() {
                full.push(part);
            }
            break full;
        }
        let Some(name) = probe.file_name().map(|s| s.to_os_string()) else {
            break normalized;
        };
        tail.push(name);
        if !probe.pop() {
            break normalized;
        }
    };

    let s = resolved.to_string_lossy().replace('/', "\\");
    let stripped = s.strip_prefix(r"\\?\").unwrap_or(&s).to_string();
    let trimmed = stripped.trim_end_matches('\\').to_string();
    if cfg!(windows) {
        trimmed.to_ascii_lowercase()
    } else {
        trimmed
    }
}

fn is_same_path(a: &Path, b: &Path) -> bool {
    normalize_for_compare(a) == normalize_for_compare(b)
}

fn is_strict_subpath(candidate: &Path, base: &Path) -> bool {
    let c = normalize_for_compare(candidate);
    let b = normalize_for_compare(base);
    if c == b {
        return false;
    }
    let sep = if cfg!(windows) { "\\" } else { "/" };
    c.starts_with(&format!("{b}{sep}"))
}

fn copy_dir_entries(
    src_dir: &Path,
    dst_dir: &Path,
    dst_root: &Path,
    is_root: bool,
    copied: &mut Vec<(PathBuf, PathBuf, u64)>,
) -> Result<(), String> {
    if !src_dir.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst_dir)
        .map_err(|e| format!("Failed to create target dir {}: {e}", dst_dir.display()))?;

    let entries = fs::read_dir(src_dir)
        .map_err(|e| format!("Failed to read dir {}: {e}", src_dir.display()))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to inspect entry: {e}"))?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        // Keep the bootstrap pointer file at the default AppData dir; skip temp files.
        if is_root && name_str.eq_ignore_ascii_case(POINTER_FILE_NAME) {
            continue;
        }
        if name_str.to_ascii_lowercase().ends_with(".tmp") {
            continue;
        }

        let src_path = entry.path();
        if is_same_path(&src_path, dst_root) {
            continue;
        }
        let dst_path = dst_dir.join(&name);
        let file_type = entry
            .file_type()
            .map_err(|e| format!("Failed to get file type for {}: {e}", src_path.display()))?;

        if file_type.is_dir() {
            copy_dir_entries(&src_path, &dst_path, dst_root, false, copied)?;
        } else if file_type.is_file() {
            let expected_len = entry
                .metadata()
                .map_err(|e| format!("Failed to stat {}: {e}", src_path.display()))?
                .len();
            fs::copy(&src_path, &dst_path).map_err(|e| {
                format!(
                    "Failed to copy {} -> {}: {e}",
                    src_path.display(),
                    dst_path.display()
                )
            })?;
            copied.push((src_path, dst_path, expected_len));
        }
    }
    Ok(())
}

fn cleanup_old_entries(src_dir: &Path, is_root: bool, keep_root_dir: bool) {
    let Ok(entries) = fs::read_dir(src_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name_str = entry.file_name().to_string_lossy().to_string();
        if is_root && name_str.eq_ignore_ascii_case(POINTER_FILE_NAME) {
            continue;
        }
        let p = entry.path();
        if p.is_dir() {
            let _ = fs::remove_dir_all(&p);
        } else if p.is_file() {
            let _ = fs::remove_file(&p);
        }
    }
    if !keep_root_dir {
        let _ = fs::remove_dir(src_dir);
    }
}

pub fn migrate_data_dir(new_dir_str: &str) -> Result<MigrateDataResult, String> {
    let trimmed = new_dir_str.trim();
    if trimmed.is_empty() {
        return Err("Target directory path cannot be empty".to_string());
    }
    let new_dir = PathBuf::from(trimmed);
    let old_dir = app_data_dir();
    let default_dir = default_app_data_dir();
    let pointer = pointer_file_path();
    migrate_data_dir_between(&old_dir, &new_dir, &default_dir, &pointer)
}

pub fn migrate_data_dir_between(
    old_dir: &Path,
    new_dir: &Path,
    default_dir: &Path,
    pointer_file: &Path,
) -> Result<MigrateDataResult, String> {
    if !new_dir.is_absolute() {
        return Err("Target directory must be an absolute path".to_string());
    }
    if is_same_path(old_dir, new_dir) {
        return Err("Target directory is already the active data directory".to_string());
    }
    if is_strict_subpath(new_dir, old_dir) {
        return Err("Target directory cannot be inside the current data directory".to_string());
    }

    fs::create_dir_all(new_dir)
        .map_err(|e| format!("Failed to create target directory {}: {e}", new_dir.display()))?;

    let mut copied: Vec<(PathBuf, PathBuf, u64)> = Vec::new();
    copy_dir_entries(old_dir, new_dir, new_dir, true, &mut copied)?;

    // Verify every copied file before flipping the pointer or removing old data.
    let mut total_bytes = 0u64;
    for (_src, dst, expected_len) in &copied {
        let actual_len = fs::metadata(dst)
            .map_err(|e| format!("Verification failed for {}: {e}", dst.display()))?
            .len();
        if actual_len != *expected_len {
            return Err(format!(
                "Verification size mismatch for {} (expected {expected_len}, got {actual_len})",
                dst.display()
            ));
        }
        total_bytes = total_bytes.saturating_add(actual_len);
    }

    // Atomically update bootstrap pointer (or delete it when resetting back to default dir).
    if is_same_path(new_dir, default_dir) {
        if pointer_file.exists() {
            fs::remove_file(pointer_file)
                .map_err(|e| format!("Failed to reset data dir pointer: {e}"))?;
        }
    } else {
        if let Some(parent) = pointer_file.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create pointer dir: {e}"))?;
        }
        let tmp = pointer_file.with_extension("txt.tmp");
        let target_str = new_dir.to_string_lossy().to_string();
        fs::write(&tmp, target_str.as_bytes())
            .map_err(|e| format!("Failed to write temp pointer file: {e}"))?;
        fs::rename(&tmp, pointer_file)
            .map_err(|e| format!("Failed to update data dir pointer: {e}"))?;
    }

    let keep_old_root = is_same_path(old_dir, default_dir);
    cleanup_old_entries(old_dir, true, keep_old_root);

    let files_migrated = copied.len();
    Ok(MigrateDataResult {
        success: true,
        old_dir: old_dir.display().to_string(),
        new_dir: new_dir.display().to_string(),
        files_migrated,
        bytes_migrated: total_bytes,
        message: format!(
            "Migrated {files_migrated} file(s) ({total_bytes} bytes) to {}",
            new_dir.display()
        ),
    })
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

    #[test]
    fn migrates_data_dir_and_preserves_pointer() {
        let root = tempdir().unwrap();
        let default_dir = root.path().join("default_data");
        let custom_dir = root.path().join("custom_data");
        let pointer = default_dir.join(POINTER_FILE_NAME);

        fs::create_dir_all(default_dir.join("logs")).unwrap();
        fs::write(default_dir.join("config.json"), r#"{"theme":"cyber"}"#).unwrap();
        fs::write(default_dir.join("history.json"), "[]").unwrap();
        fs::write(default_dir.join("logs").join("msi_1.log"), "ok-log").unwrap();

        let res = migrate_data_dir_between(&default_dir, &custom_dir, &default_dir, &pointer).unwrap();
        assert!(res.success);
        assert_eq!(res.files_migrated, 3);
        assert!(custom_dir.join("config.json").exists());
        assert!(custom_dir.join("history.json").exists());
        assert!(custom_dir.join("logs").join("msi_1.log").exists());
        assert!(!default_dir.join("config.json").exists());
        assert!(!default_dir.join("logs").exists());
        assert!(pointer.exists(), "pointer must stay in default dir");
        assert!(!custom_dir.join(POINTER_FILE_NAME).exists());
        assert_eq!(resolve_app_data_dir(&default_dir, &pointer), custom_dir);

        // Migrate back to default clears pointer file cleanly.
        let back = migrate_data_dir_between(&custom_dir, &default_dir, &default_dir, &pointer).unwrap();
        assert!(back.success);
        assert!(!pointer.exists());
        assert!(default_dir.join("config.json").exists());
        assert_eq!(resolve_app_data_dir(&default_dir, &pointer), default_dir);
    }

    #[test]
    fn rejects_migrating_into_subdirectory_of_current_dir() {
        let root = tempdir().unwrap();
        let old_dir = root.path().join("data");
        let nested = old_dir.join("sub");
        let pointer = old_dir.join(POINTER_FILE_NAME);
        fs::create_dir_all(&old_dir).unwrap();

        let err = migrate_data_dir_between(&old_dir, &nested, &old_dir, &pointer).unwrap_err();
        assert!(err.contains("inside"));
    }
}
