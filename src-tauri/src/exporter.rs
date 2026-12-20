use crate::models::DiagnosticSnapshot;
use regex::Regex;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn sid_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"S-1-\d+(?:-\d+)+").expect("valid SID regex"))
}

fn ppid_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(PPID\s*[:=]\s*)[A-Za-z0-9\-]+").expect("valid PPID regex")
    })
}

pub fn sanitize_text(input: &str) -> String {
    let mut out = input.to_string();
    if let Ok(user) = std::env::var("USERNAME") {
        if user.len() >= 2 {
            out = replace_case_insensitive(&out, &user, "<USER>");
        }
    }
    if let Ok(host) = std::env::var("COMPUTERNAME") {
        if host.len() >= 2 {
            out = replace_case_insensitive(&out, &host, "<HOST>");
        }
    }
    out = sid_regex().replace_all(&out, "<SID>").into_owned();
    out = ppid_regex().replace_all(&out, "${1}<REDACTED>").into_owned();
    out
}

fn replace_case_insensitive(haystack: &str, needle: &str, replacement: &str) -> String {
    if let Ok(re) = Regex::new(&format!("(?i){}", regex::escape(needle))) {
        re.replace_all(haystack, replacement).into_owned()
    } else {
        haystack.to_string()
    }
}

pub fn export_diagnostic_bundle(snapshot: &DiagnosticSnapshot, dest: &Path) -> Result<String, String> {
    let mut report = String::new();
    report.push_str("# AC Guardian Diagnostic Report (Sanitized)\n\n");
    report.push_str(&format!("- Checked At: {}\n", snapshot.checked_at.to_rfc3339()));
    report.push_str(&format!("- Health State: {:?}\n", snapshot.health));
    report.push_str(&format!("- Elevated: {}\n", snapshot.is_elevated));
    report.push_str(&format!("- Realtime Active: {}\n", snapshot.realtime_active));
    report.push_str(&format!("- Safe To Restart: {}\n", snapshot.safe_to_restart));
    report.push_str(&format!(
        "- Reboot Pending: CBS={}, WU={}\n\n",
        snapshot.reboot_status.cbs_pending, snapshot.reboot_status.wu_required
    ));

    report.push_str("## Services\n");
    for s in &snapshot.services {
        report.push_str(&format!(
            "- `{}`: {} (StartType={}, PID={:?})\n",
            s.name, s.status, s.start_type, s.pid
        ));
    }

    report.push_str("\n## Safety Guard Checks\n");
    for g in &snapshot.guard_checks {
        report.push_str(&format!(
            "- [{}] `{}`: {}\n",
            if g.passed { "PASS" } else { "BLOCK" },
            g.id,
            g.detail
        ));
    }

    report.push_str("\n## RLSDownload Packages\n");
    for p in &snapshot.packages {
        report.push_str(&format!(
            "- `{}` / `{}` (ProfileID `{}`): **{:?}** | install.bat={} | uninstall.bat={} | entries={:?}\n",
            p.device_folder, p.category_folder, p.profile_id, p.issue_kind, p.has_install_bat, p.has_uninstall_bat, p.entries
        ));
    }

    report.push_str("\n## Cache Sync Drift\n");
    for c in &snapshot.cache_sync {
        report.push_str(&format!(
            "- `{}` / `{}` (`{}`): INI {}/{} | Registry {:?} | desynced={}\n",
            c.section, c.model, c.profile_id, c.ini_local_version, c.ini_server_version, c.registry_version, c.cache_desynced
        ));
    }

    report.push_str("\n## Recent Log Tail\n```text\n");
    for line in &snapshot.recent_logs {
        report.push_str(&format!("{} [{:?}] [{}] {}\n", line.timestamp, line.level, line.component, line.message));
    }
    report.push_str("```\n");

    let sanitized_report = sanitize_text(&report);
    let sanitized_json = sanitize_text(
        &serde_json::to_string_pretty(snapshot)
            .map_err(|e| format!("Failed to serialize snapshot: {e}"))?,
    );

    let file = File::create(dest).map_err(|e| format!("Failed to create export file: {e}"))?;
    let mut zw = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zw.start_file("report.md", opts)
        .map_err(|e| format!("zip error: {e}"))?;
    zw.write_all(sanitized_report.as_bytes())
        .map_err(|e| format!("zip write error: {e}"))?;

    zw.start_file("snapshot.json", opts)
        .map_err(|e| format!("zip error: {e}"))?;
    zw.write_all(sanitized_json.as_bytes())
        .map_err(|e| format!("zip write error: {e}"))?;

    zw.finish().map_err(|e| format!("zip finish error: {e}"))?;
    Ok(dest.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_sid_and_ppid() {
        let raw = "SID: S-1-5-21-1383177443-1415932789-1052755586-500 PPID : 230316851605738";
        let clean = sanitize_text(raw);
        assert!(!clean.contains("1383177443"));
        assert!(!clean.contains("230316851605738"));
        assert!(clean.contains("<SID>"));
        assert!(clean.contains("<REDACTED>"));
    }
}
