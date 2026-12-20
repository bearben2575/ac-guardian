use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub fn default_rls_log_dir() -> PathBuf {
    let program_data = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string());
    PathBuf::from(program_data)
        .join("ASUS")
        .join("ARMOURY CRATE Diagnosis")
        .join("ROG Live Service")
}

/// Finds the latest `ROGLiveService_*.log` file (prefers lexicographically latest date,
/// breaking ties by modification time so midnight rollovers work cleanly).
pub fn find_latest_rls_log(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut best: Option<(String, SystemTime, PathBuf)> = None;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = match path.file_name().and_then(|s| s.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        if !name.starts_with("ROGLiveService_") || !name.ends_with(".log") {
            continue;
        }
        let mtime = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let replace = match &best {
            None => true,
            Some((best_name, best_mtime, _)) => {
                name > *best_name || (name == *best_name && mtime > *best_mtime)
            }
        };
        if replace {
            best = Some((name, mtime, path));
        }
    }

    best.map(|(_, _, p)| p)
}

/// Reads the trailing bytes (up to `max_bytes`) of a log file safely with UTF-8/UTF-16LE lossy decoding.
pub fn read_log_tail_lines(path: &Path, max_bytes: u64) -> Result<(Vec<String>, usize), String> {
    let mut file = File::open(path).map_err(|e| format!("Failed to open log {}: {e}", path.display()))?;
    let len = file
        .metadata()
        .map_err(|e| format!("Failed to stat log: {e}"))?
        .len();

    let start = len.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))
        .map_err(|e| format!("Failed to seek log: {e}"))?;

    let mut buf = Vec::new();
    file.read_to_end(&mut buf)
        .map_err(|e| format!("Failed to read log: {e}"))?;

    let text = if buf.starts_with(&[0xFF, 0xFE]) {
        let (cow, _, _) = encoding_rs::UTF_16LE.decode(&buf[2..]);
        cow.into_owned()
    } else {
        String::from_utf8_lossy(&buf).into_owned()
    };

    let mut lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();
    // Drop possibly truncated first line when seeking mid-file.
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    let count = lines.len();
    Ok((lines, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn picks_latest_date_log_and_reads_tail() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("ROGLiveService_2026-12-19.log"), "old\n").unwrap();
        let latest = dir.path().join("ROGLiveService_2026-12-20.log");
        let content = (0..100).map(|i| format!("line-{i}\n")).collect::<String>();
        fs::write(&latest, content).unwrap();

        let found = find_latest_rls_log(dir.path()).unwrap();
        assert_eq!(found, latest);

        let (lines, count) = read_log_tail_lines(&found, 200).unwrap();
        assert!(count > 0 && count < 100);
        assert_eq!(lines.last().map(|s| s.as_str()), Some("line-99"));
    }
}
