use crate::models::{
    AppConfig, DiagnosticSnapshot, GuardCheckItem, HealthState, PackageIssueKind,
};
use crate::monitor::{analyze_lines, default_rls_log_dir, find_latest_rls_log, parse_line, read_log_tail_lines};
use crate::repair::CooldownTracker;
use crate::scanner::{default_rls_download_dirs, scan_cache_sync, scan_rls_packages};
use crate::system::{check_reboot_status, find_blocking_processes, is_process_elevated, query_tracked_services};
use chrono::Local;
use std::path::PathBuf;

pub const MAX_LOG_TAIL_BYTES: u64 = 3 * 1024 * 1024; // Read up to last 3MB so long 1,99 spam runs are captured

pub fn resolve_log_dir(cfg: &AppConfig) -> PathBuf {
    let custom = cfg.log_dir_override.trim();
    if custom.is_empty() {
        default_rls_log_dir()
    } else {
        PathBuf::from(custom)
    }
}

pub fn resolve_rls_download_dirs(cfg: &AppConfig) -> Vec<PathBuf> {
    let custom: Vec<PathBuf> = cfg
        .rls_download_overrides
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect();
    if custom.is_empty() {
        default_rls_download_dirs()
    } else {
        custom
    }
}

pub fn run_full_diagnostics(
    cfg: &AppConfig,
    realtime_active: bool,
    cooldown: &mut CooldownTracker,
) -> DiagnosticSnapshot {
    let services = query_tracked_services();
    let rls_svc = services
        .iter()
        .find(|s| s.name.eq_ignore_ascii_case("ROG Live Service"));
    let rls_pid = rls_svc.and_then(|s| s.pid);
    let rls_running = rls_svc.is_some_and(|s| s.status == "Running");

    let blocking_processes = find_blocking_processes(rls_pid);
    let reboot_status = check_reboot_status();

    let log_dir = resolve_log_dir(cfg);
    let log_file = find_latest_rls_log(&log_dir);
    let (raw_lines, total_lines_read) = log_file
        .as_deref()
        .and_then(|p| read_log_tail_lines(p, MAX_LOG_TAIL_BYTES).ok())
        .unwrap_or_default();

    let parsed: Vec<_> = raw_lines.iter().map(|s| parse_line(s)).collect();
    let analysis = analyze_lines(&parsed);

    let pkg_roots = resolve_rls_download_dirs(cfg);
    let packages = scan_rls_packages(&pkg_roots, &cfg.ignored_profile_ids);
    let cache_sync = scan_cache_sync();

    let mut guard_checks = Vec::new();
    let no_msiexec = !blocking_processes
        .iter()
        .any(|p| p.name.eq_ignore_ascii_case("msiexec.exe"));
    let no_rls_child = !blocking_processes
        .iter()
        .any(|p| rls_pid.is_some() && Some(p.parent_pid) == rls_pid);
    let no_rls_download_proc = !blocking_processes
        .iter()
        .any(|p| p.reason.contains("RLSDownload"));
    let no_fw_update = !analysis.firmware_update_hint
        && !blocking_processes
            .iter()
            .any(|p| p.reason.to_ascii_lowercase().contains("firmware"));

    let (cooldown_ok, cooldown_remaining_secs) =
        cooldown.can_auto_restart(cfg.restart_cooldown_mins, cfg.max_restarts_per_window);
    let restarts_in_window = cooldown.count_in_window(cfg.restart_cooldown_mins);

    guard_checks.push(GuardCheckItem {
        id: "no_msiexec".to_string(),
        passed: no_msiexec,
        detail: if no_msiexec {
            "No active msiexec.exe process detected".to_string()
        } else {
            "Windows Installer (msiexec.exe) is currently running".to_string()
        },
    });
    guard_checks.push(GuardCheckItem {
        id: "no_rls_child".to_string(),
        passed: no_rls_child,
        detail: if no_rls_child {
            "No active child process spawned by ROG Live Service".to_string()
        } else {
            "ROG Live Service has active child process(es)".to_string()
        },
    });
    guard_checks.push(GuardCheckItem {
        id: "no_rls_download_proc".to_string(),
        passed: no_rls_download_proc,
        detail: if no_rls_download_proc {
            "No process running from RLSDownload directory".to_string()
        } else {
            "An installer process from RLSDownload is active".to_string()
        },
    });
    guard_checks.push(GuardCheckItem {
        id: "no_firmware_flash".to_string(),
        passed: no_fw_update,
        detail: if no_fw_update {
            "No active BIOS/firmware flash detected".to_string()
        } else {
            "Possible firmware or BIOS update in progress — restart blocked".to_string()
        },
    });
    guard_checks.push(GuardCheckItem {
        id: "restart_cooldown".to_string(),
        passed: cooldown_ok,
        detail: if cooldown_ok {
            format!("Cooldown OK ({restarts_in_window}/{} used)", cfg.max_restarts_per_window)
        } else {
            format!("Cooldown active ({cooldown_remaining_secs}s remaining)")
        },
    });

    let safe_to_restart = no_msiexec && no_rls_child && no_rls_download_proc && no_fw_update;

    let health = if rls_running && analysis.active_update {
        let device = analysis
            .last_device
            .clone()
            .unwrap_or_else(|| "Unknown".to_string());
        let percent = analysis.last_percent.unwrap_or(0);
        let stuck_secs = analysis.stuck_duration_secs;
        let repeats = analysis.stuck_repeat_count;

        let is_stalled_pct = percent >= 99 && repeats >= 3;
        if is_stalled_pct && stuck_secs >= cfg.stuck_threshold_secs {
            if safe_to_restart {
                HealthState::ConfirmedStuck {
                    device,
                    percent,
                    repeat_count: repeats,
                    stuck_secs,
                }
            } else {
                let reasons = guard_checks
                    .iter()
                    .filter(|g| !g.passed && g.id != "restart_cooldown")
                    .map(|g| g.detail.clone())
                    .collect();
                HealthState::GuardBlocked {
                    device,
                    percent,
                    stuck_secs,
                    reasons,
                }
            }
        } else if is_stalled_pct && stuck_secs >= 20 {
            HealthState::SuspectStuck {
                device,
                percent,
                repeat_count: repeats,
                stuck_secs,
            }
        } else {
            HealthState::Updating {
                device,
                percent,
                elapsed_secs: stuck_secs,
            }
        }
    } else {
        HealthState::Healthy
    };

    // Prefer keeping warning package summary visible in counts on frontend.
    let _broken_count = packages
        .iter()
        .filter(|p| {
            matches!(
                p.issue_kind,
                PackageIssueKind::MissingInstallBat
                    | PackageIssueKind::IncompleteExtract
                    | PackageIssueKind::CorruptArchive
            )
        })
        .count();

    DiagnosticSnapshot {
        checked_at: Local::now(),
        is_elevated: is_process_elevated(),
        realtime_active,
        health,
        log_file_path: log_file.map(|p| p.display().to_string()),
        log_total_lines_read: total_lines_read,
        rls_status_flag: analysis.rls_status_flag,
        last_update_device: analysis.last_device,
        last_update_percent: analysis.last_percent,
        stuck_repeat_count: analysis.stuck_repeat_count,
        stuck_duration_secs: analysis.stuck_duration_secs,
        recent_logs: analysis.relevant_tail,
        guard_checks,
        safe_to_restart,
        blocking_processes,
        services,
        packages,
        cache_sync,
        reboot_status,
        restarts_in_window,
        cooldown_remaining_secs,
    }
}
