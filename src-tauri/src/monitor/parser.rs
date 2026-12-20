use crate::models::{LogLevel, ParsedLogLine};
use chrono::NaiveDateTime;
use regex::Regex;
use std::sync::OnceLock;

fn line_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\[(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}(?:\.\d+)?)\]\s+\[([^\]]+)\]\s+\[([^\]]+)\]\s+(.*)$")
            .expect("valid log line regex")
    })
}

fn pct_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"MSG_TYPE_UPDATE_PERCENTAGE\s*:\s*(\d+)\s*,\s*(\d+)\s*,\s*(.+)$")
            .expect("valid percentage regex")
    })
}

fn status_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"MSG_TYPE_SERVICE_UPDATESTATUS\s*:\s*(\S+)")
            .expect("valid status regex")
    })
}

fn start_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"MSG_TYPE_UPDATE_START\s*:\s*(.+)$")
            .expect("valid update start regex")
    })
}

pub fn parse_line(raw: &str) -> ParsedLogLine {
    let trimmed = raw.trim_end_matches(&['\r', '\n'][..]);
    if let Some(caps) = line_regex().captures(trimmed) {
        let timestamp = caps[1].to_string();
        let lvl = caps[2].trim().to_ascii_lowercase();
        let level = match lvl.as_str() {
            "warn" | "warning" => LogLevel::Warn,
            "erro" | "error" | "err" | "crit" => LogLevel::Error,
            "debu" | "debug" => LogLevel::Debug,
            _ => LogLevel::Info,
        };
        let component = caps[3].trim().to_string();
        let message = caps[4].trim().to_string();
        ParsedLogLine {
            timestamp,
            level,
            component,
            message,
            raw: trimmed.to_string(),
        }
    } else {
        ParsedLogLine {
            timestamp: String::new(),
            level: LogLevel::Info,
            component: "RAW".to_string(),
            message: trimmed.to_string(),
            raw: trimmed.to_string(),
        }
    }
}

fn parse_naive_ts(ts: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(ts, "%Y-%m-%d %H:%M:%S%.f")
        .or_else(|_| NaiveDateTime::parse_from_str(ts, "%Y-%m-%d %H:%M:%S"))
        .ok()
}

#[derive(Debug, Default, Clone)]
pub struct LogAnalysis {
    pub rls_status_flag: Option<String>,
    pub active_update: bool,
    pub last_device: Option<String>,
    pub last_percent: Option<u8>,
    pub last_update_start_ts: Option<NaiveDateTime>,
    pub last_progress_change_ts: Option<NaiveDateTime>,
    pub latest_pct_ts: Option<NaiveDateTime>,
    pub stuck_repeat_count: u32,
    pub stuck_duration_secs: u64,
    pub active_profile_hint: Option<String>,
    pub firmware_update_hint: bool,
    pub service_restarted_after_stuck: bool,
    pub relevant_tail: Vec<ParsedLogLine>,
}

pub fn analyze_lines(lines: &[ParsedLogLine]) -> LogAnalysis {
    let mut out = LogAnalysis::default();
    let mut prev_pct_key: Option<(u8, String)> = None;
    let mut current_streak_start: Option<NaiveDateTime> = None;
    let mut current_streak_count: u32 = 0;

    for line in lines {
        let ts = parse_naive_ts(&line.timestamp);
        let msg = &line.message;

        // Detect service initialization (resets stuck flags).
        if msg.contains("[MainServiceThread] Init end")
            || msg.contains("NotifyCCUpdateStatus] Send UpdateStatus to ACS. 0")
            || msg.contains("[UpdateViaList] MSG_TYPE_SERVICE_UPDATESTATUS : NORMAL")
        {
            out.active_update = false;
            out.rls_status_flag = Some("NORMAL".to_string());
            prev_pct_key = None;
            current_streak_start = None;
            current_streak_count = 0;
            out.firmware_update_hint = false;
            out.service_restarted_after_stuck = true;
            continue;
        }

        if let Some(caps) = status_regex().captures(msg) {
            let status = caps[1].trim().to_ascii_uppercase();
            out.rls_status_flag = Some(status.clone());
            if status == "UPDATING" {
                out.active_update = true;
                out.service_restarted_after_stuck = false;
            } else if status == "NORMAL" {
                out.active_update = false;
                prev_pct_key = None;
                current_streak_start = None;
                current_streak_count = 0;
            }
        }

        if let Some(caps) = start_regex().captures(msg) {
            out.active_update = true;
            out.last_device = Some(caps[1].trim().to_string());
            out.last_update_start_ts = ts;
            out.service_restarted_after_stuck = false;
            prev_pct_key = None;
            current_streak_start = ts;
            current_streak_count = 0;
        }

        if msg.contains("ProfileID :") && msg.contains("update start") {
            out.active_profile_hint = Some(msg.clone());
            let lower = msg.to_ascii_lowercase();
            if lower.contains("fwupdate") || lower.contains("firmware") || lower.contains("bios") {
                out.firmware_update_hint = true;
            }
        }

        if msg.contains("MSG_TYPE_UPDATE_END")
            || msg.contains("MSG_TYPE_UPDATE_SUCCESS")
            || msg.contains("MSG_TYPE_UPDATE_FAIL")
            || msg.contains("Update Success") && msg.contains("ALL")
        {
            out.active_update = false;
            out.firmware_update_hint = false;
            prev_pct_key = None;
            current_streak_start = None;
            current_streak_count = 0;
            out.rls_status_flag = Some("NORMAL".to_string());
        }

        if let Some(caps) = pct_regex().captures(msg) {
            let pct = caps[2].parse::<u8>().unwrap_or(0);
            let dev = caps[3].trim().to_string();
            out.active_update = true;
            out.service_restarted_after_stuck = false;
            out.last_device = Some(dev.clone());
            out.last_percent = Some(pct);
            out.latest_pct_ts = ts;

            let key = (pct, dev);
            if prev_pct_key.as_ref() == Some(&key) {
                current_streak_count = current_streak_count.saturating_add(1);
                if current_streak_start.is_none() {
                    current_streak_start = ts;
                }
            } else {
                prev_pct_key = Some(key);
                current_streak_start = ts;
                current_streak_count = 1;
                out.last_progress_change_ts = ts;
            }
        }
    }

    if out.active_update {
        out.stuck_repeat_count = current_streak_count;
        if let (Some(start), Some(end)) = (current_streak_start, out.latest_pct_ts) {
            let diff = end.signed_duration_since(start).num_seconds();
            out.stuck_duration_secs = diff.max(0) as u64;
        }
    }

    // Build compact UI log tail: collapse runs of identical 1,99 percentage spam while keeping context.
    let mut collapsed: Vec<ParsedLogLine> = Vec::with_capacity(120);
    let mut last_pct_msg: Option<String> = None;
    let mut repeat_skipped = 0usize;

    for line in lines.iter().rev().take(400).collect::<Vec<_>>().into_iter().rev() {
        let is_pct = line.message.contains("MSG_TYPE_UPDATE_PERCENTAGE");
        if is_pct && last_pct_msg.as_deref() == Some(line.message.as_str()) {
            repeat_skipped += 1;
            continue;
        }
        if repeat_skipped > 0 {
            collapsed.push(ParsedLogLine {
                timestamp: line.timestamp.clone(),
                level: LogLevel::Warn,
                component: "WATCHDOG".to_string(),
                message: format!("... repeated {repeat_skipped} more identical progress lines"),
                raw: String::new(),
            });
            repeat_skipped = 0;
        }
        if is_pct {
            last_pct_msg = Some(line.message.clone());
        } else {
            last_pct_msg = None;
        }
        collapsed.push(line.clone());
    }
    if repeat_skipped > 0 {
        collapsed.push(ParsedLogLine {
            timestamp: String::new(),
            level: LogLevel::Warn,
            component: "WATCHDOG".to_string(),
            message: format!("... repeated {repeat_skipped} more identical progress lines"),
            raw: String::new(),
        });
    }
    if collapsed.len() > 120 {
        collapsed.drain(0..collapsed.len() - 120);
    }
    out.relevant_tail = collapsed;

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_99_percent_stall_loop() {
        let sample = vec![
            "[2026-12-20 14:52:12.686931] [info] [RLS] [UpdateViaList] MSG_TYPE_UPDATE_START : PRIME Z790-P WIFI",
            "[2026-12-20 14:52:37.983303] [info] [UP ] [DeviceUpdater] AniMeVisionFont_MB ProfileID : 74269 update start",
            "[2026-12-20 14:53:58.557425] [info] [RLS] [UpdateViaList] MSG_TYPE_UPDATE_PERCENTAGE : 1,98, ALL MB",
            "[2026-12-20 14:53:59.658811] [info] [RLS] [UpdateViaList] MSG_TYPE_UPDATE_PERCENTAGE : 1,99, ALL MB",
            "[2026-12-20 14:56:00.658811] [info] [RLS] [UpdateViaList] MSG_TYPE_UPDATE_PERCENTAGE : 1,99, ALL MB",
            "[2026-12-20 14:56:01.658811] [info] [RLS] [UpdateViaList] MSG_TYPE_UPDATE_PERCENTAGE : 1,99, ALL MB",
        ];
        let parsed: Vec<_> = sample.into_iter().map(parse_line).collect();
        let a = analyze_lines(&parsed);
        assert!(a.active_update);
        assert_eq!(a.last_percent, Some(99));
        assert_eq!(a.last_device.as_deref(), Some("ALL MB"));
        assert_eq!(a.stuck_repeat_count, 3);
        assert_eq!(a.stuck_duration_secs, 122);
        assert!(!a.firmware_update_hint);
    }

    #[test]
    fn resets_after_normal_or_init_end() {
        let sample = vec![
            "[2026-12-20 14:53:59.658811] [info] [RLS] [UpdateViaList] MSG_TYPE_UPDATE_PERCENTAGE : 1,99, ALL MB",
            "[2026-12-20 14:56:00.658811] [info] [RLS] [UpdateViaList] MSG_TYPE_UPDATE_PERCENTAGE : 1,99, ALL MB",
            "[2026-12-20 20:59:36.381522] [info] [RLS] [NotifyCCUpdateStatus] Send UpdateStatus to ACS. 0",
            "[2026-12-20 20:59:50.088032] [info] [RLS] [MainServiceThread] Init end",
        ];
        let parsed: Vec<_> = sample.into_iter().map(parse_line).collect();
        let a = analyze_lines(&parsed);
        assert!(!a.active_update);
        assert_eq!(a.stuck_repeat_count, 0);
        assert_eq!(a.stuck_duration_secs, 0);
        assert_eq!(a.rls_status_flag.as_deref(), Some("NORMAL"));
    }

    #[test]
    fn handles_firmware_hint() {
        let sample = vec![
            "[2026-12-20 10:00:00.000] [info] [UP ] [DeviceUpdater] MouseFirmware ProfileID : 99999 update start",
            "[2026-12-20 10:01:00.000] [info] [RLS] [UpdateViaList] MSG_TYPE_UPDATE_PERCENTAGE : 1,99, ROG MOUSE",
        ];
        let parsed: Vec<_> = sample.into_iter().map(parse_line).collect();
        let a = analyze_lines(&parsed);
        assert!(a.firmware_update_hint);
    }
}
