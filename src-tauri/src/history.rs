use crate::config::app_data_dir;
use crate::models::{HistoryEvent, HistoryEventKind};
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_HISTORY_ENTRIES: usize = 500;

pub fn history_path() -> PathBuf {
    app_data_dir().join("history.json")
}

pub fn load_history() -> Vec<HistoryEvent> {
    load_history_from(&history_path())
}

pub fn load_history_from(path: &Path) -> Vec<HistoryEvent> {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str::<Vec<HistoryEvent>>(&raw).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

pub fn append_event(kind: HistoryEventKind, title: impl Into<String>, detail: impl Into<String>, success: bool) -> HistoryEvent {
    let event = HistoryEvent {
        id: format!("{}", Local::now().timestamp_nanos_opt().unwrap_or(0)),
        timestamp: Local::now(),
        kind,
        title: title.into(),
        detail: detail.into(),
        success,
    };
    let _ = append_event_to(&event, &history_path());
    event
}

pub fn append_event_to(event: &HistoryEvent, path: &Path) -> Result<(), String> {
    let mut items = load_history_from(path);
    items.insert(0, event.clone());
    if items.len() > MAX_HISTORY_ENTRIES {
        items.truncate(MAX_HISTORY_ENTRIES);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create history dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(&items)
        .map_err(|e| format!("Failed to serialize history: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("Failed to write temp history: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Failed to replace history: {e}"))?;
    Ok(())
}

pub fn clear_history() -> Result<(), String> {
    let path = history_path();
    if path.exists() {
        fs::remove_file(path).map_err(|e| format!("Failed to clear history: {e}"))?;
    }
    Ok(())
}
