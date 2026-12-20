use crate::config::app_data_dir;
use crate::models::{ActionResult, SignatureStatus};
use crate::scanner::{default_rls_download_dirs, signature};
use crate::system::{
    find_blocking_processes, is_process_elevated, query_tracked_services, restart_service_direct,
    start_service_direct, stop_service_direct,
};
use chrono::Local;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct CooldownTracker {
    restarts: VecDeque<Instant>,
}

impl CooldownTracker {
    pub fn prune(&mut self, window_mins: u64) {
        let window = Duration::from_secs(window_mins.saturating_mul(60));
        let now = Instant::now();
        while let Some(front) = self.restarts.front() {
            if now.duration_since(*front) > window {
                self.restarts.pop_front();
            } else {
                break;
            }
        }
    }

    pub fn count_in_window(&mut self, window_mins: u64) -> u32 {
        self.prune(window_mins);
        self.restarts.len() as u32
    }

    pub fn can_auto_restart(&mut self, window_mins: u64, max_restarts: u32) -> (bool, u64) {
        self.prune(window_mins);
        if self.restarts.len() < max_restarts as usize {
            return (true, 0);
        }
        let window = Duration::from_secs(window_mins.saturating_mul(60));
        let remaining = self
            .restarts
            .front()
            .map(|t| window.saturating_sub(Instant::now().duration_since(*t)).as_secs())
            .unwrap_or(0);
        (false, remaining)
    }

    pub fn record_restart(&mut self) {
        self.restarts.push_back(Instant::now());
    }
}

/// Validates that a path stays strictly within one of the allowed RLSDownload roots.
pub fn is_within_rls_download(path: &Path, extra_roots: &[String]) -> bool {
    let Ok(canon) = fs::canonicalize(path) else {
        return false;
    };
    let mut roots = default_rls_download_dirs();
    for r in extra_roots {
        if !r.trim().is_empty() {
            roots.push(PathBuf::from(r.trim()));
        }
    }
    roots.into_iter().any(|root| {
        fs::canonicalize(root)
            .map(|rc| canon.starts_with(&rc))
            .unwrap_or(false)
    })
}

pub fn handle_elevated_cli(args: &[String]) -> Option<i32> {
    let pos = args.iter().position(|a| a == "--elevated-action")?;
    let action = args.get(pos + 1).map(|s| s.as_str()).unwrap_or("");
    let target = args.get(pos + 2).map(|s| s.as_str()).unwrap_or("");
    let log_file = args.get(pos + 3).map(PathBuf::from);

    let res = match action {
        "restart-service" => restart_service_direct(target),
        "start-service" => start_service_direct(target),
        "stop-service" => stop_service_direct(target),
        "install-msi" => {
            let msi_path = Path::new(target);
            install_msi_direct(msi_path, log_file.as_deref()).map(|_| ())
        }
        other => Err(format!("Unknown elevated action: {other}")),
    };

    match res {
        Ok(()) => Some(0),
        Err(err) => {
            if let Some(lf) = log_file {
                let _ = fs::write(lf.with_extension("err.txt"), err);
            }
            Some(1)
        }
    }
}

#[cfg(windows)]
fn run_elevated_self(action: &str, target: &str, log_path: Option<&Path>) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    let exe = std::env::current_exe().map_err(|e| format!("current_exe failed: {e}"))?;
    let mut params = format!("--elevated-action {action} \"{target}\"");
    if let Some(lp) = log_path {
        params.push_str(&format!(" \"{}\"", lp.display()));
    }

    let verb_w: Vec<u16> = OsStr::new("runas").encode_wide().chain(Some(0)).collect();
    let exe_w: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
    let params_w: Vec<u16> = OsStr::new(&params).encode_wide().chain(Some(0)).collect();

    let mut sei = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR(verb_w.as_ptr()),
        lpFile: PCWSTR(exe_w.as_ptr()),
        lpParameters: PCWSTR(params_w.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };

    unsafe { ShellExecuteExW(&mut sei) }
        .map_err(|e| format!("UAC elevation cancelled or failed: {e}"))?;

    if sei.hProcess.is_invalid() {
        return Err("Failed to acquire elevated process handle".to_string());
    }

    let wait_res = unsafe { WaitForSingleObject(sei.hProcess, INFINITE) };
    let mut exit_code: u32 = 1;
    if wait_res == WAIT_OBJECT_0 {
        let _ = unsafe { GetExitCodeProcess(sei.hProcess, &mut exit_code) };
    }
    unsafe {
        let _ = CloseHandle(sei.hProcess);
    }

    if exit_code == 0 {
        Ok(())
    } else {
        let err_detail = log_path
            .and_then(|lp| fs::read_to_string(lp.with_extension("err.txt")).ok())
            .unwrap_or_else(|| format!("Elevated action exited with code {exit_code}"));
        Err(err_detail)
    }
}

#[cfg(not(windows))]
fn run_elevated_self(_action: &str, _target: &str, _log_path: Option<&Path>) -> Result<(), String> {
    Err("Windows only".into())
}

pub fn execute_service_action(action: &str, name: &str) -> ActionResult {
    if action == "restart-service" || action == "stop-service" {
        let services = query_tracked_services();
        let rls_pid = services
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case("ROG Live Service"))
            .and_then(|s| s.pid);
        if name.eq_ignore_ascii_case("ROG Live Service") {
            let blockers = find_blocking_processes(rls_pid);
            if !blockers.is_empty() {
                let summary = blockers
                    .iter()
                    .map(|b| format!("{} (PID {}): {}", b.name, b.pid, b.reason))
                    .collect::<Vec<_>>()
                    .join("; ");
                return ActionResult {
                    success: false,
                    message: format!("Safety guard blocked action: {summary}"),
                    log_path: None,
                };
            }
        }
    }

    let res = if is_process_elevated() {
        match action {
            "restart-service" => restart_service_direct(name),
            "start-service" => start_service_direct(name),
            "stop-service" => stop_service_direct(name),
            _ => Err(format!("Unsupported service action: {action}")),
        }
    } else {
        run_elevated_self(action, name, None)
    };

    match res {
        Ok(()) => ActionResult {
            success: true,
            message: format!("{action} succeeded for {name}"),
            log_path: None,
        },
        Err(err) => ActionResult {
            success: false,
            message: err,
            log_path: None,
        },
    }
}

pub fn install_msi_direct(msi_path: &Path, log_path: Option<&Path>) -> Result<String, String> {
    if !msi_path.exists() {
        return Err(format!("MSI file not found: {}", msi_path.display()));
    }
    let sig = signature::verify_authenticode(msi_path);
    if sig.status != SignatureStatus::TrustedAsus {
        return Err(format!(
            "Refused to install MSI without trusted ASUSTeK signature (status: {:?}, subject: {:?})",
            sig.status, sig.subject
        ));
    }

    let services = query_tracked_services();
    let rls_pid = services
        .iter()
        .find(|s| s.name.eq_ignore_ascii_case("ROG Live Service"))
        .and_then(|s| s.pid);
    let blockers = find_blocking_processes(rls_pid);
    if !blockers.is_empty() {
        return Err("Another installer or child process is currently running".to_string());
    }

    let log_buf;
    let effective_log = match log_path {
        Some(lp) => lp,
        None => {
            let log_dir = app_data_dir().join("logs");
            let _ = fs::create_dir_all(&log_dir);
            log_buf = log_dir.join(format!("msi_{}.log", Local::now().format("%Y%m%d_%H%M%S")));
            &log_buf
        }
    };

    let status = std::process::Command::new("msiexec.exe")
        .arg("/i")
        .arg(msi_path)
        .arg("/qn")
        .arg("/norestart")
        .arg("/L*v")
        .arg(effective_log)
        .status()
        .map_err(|e| format!("Failed to spawn msiexec.exe: {e}"))?;

    if status.success() {
        Ok(effective_log.display().to_string())
    } else {
        Err(format!(
            "msiexec exited with status {:?} (see log: {})",
            status.code(),
            effective_log.display()
        ))
    }
}

pub fn execute_safe_msi_install(msi_path_str: &str, extra_roots: &[String]) -> ActionResult {
    let msi_path = Path::new(msi_path_str);
    if !is_within_rls_download(msi_path, extra_roots) {
        return ActionResult {
            success: false,
            message: "Refused: MSI path is outside allowed RLSDownload directories".to_string(),
            log_path: None,
        };
    }

    let log_dir = app_data_dir().join("logs");
    let _ = fs::create_dir_all(&log_dir);
    let log_path = log_dir.join(format!("msi_{}.log", Local::now().format("%Y%m%d_%H%M%S")));

    let res = if is_process_elevated() {
        install_msi_direct(msi_path, Some(&log_path)).map(|_| ())
    } else {
        let sig = signature::verify_authenticode(msi_path);
        if sig.status != SignatureStatus::TrustedAsus {
            return ActionResult {
                success: false,
                message: format!(
                    "Refused to install: signature is not trusted ASUSTeK ({:?})",
                    sig.status
                ),
                log_path: None,
            };
        }
        run_elevated_self("install-msi", msi_path_str, Some(&log_path))
    };

    match res {
        Ok(()) => ActionResult {
            success: true,
            message: "MSI installed successfully".to_string(),
            log_path: Some(log_path.display().to_string()),
        },
        Err(err) => ActionResult {
            success: false,
            message: err,
            log_path: Some(log_path.display().to_string()),
        },
    }
}

pub fn clean_package_paths(paths: &[String], extra_roots: &[String]) -> ActionResult {
    let mut removed = 0usize;
    let mut errors = Vec::new();
    for p_str in paths {
        let p = Path::new(p_str);
        if !is_within_rls_download(p, extra_roots) {
            errors.push(format!("Skipped outside RLSDownload: {p_str}"));
            continue;
        }
        let res = if p.is_dir() {
            fs::remove_dir_all(p)
        } else {
            fs::remove_file(p)
        };
        match res {
            Ok(()) => removed += 1,
            Err(e) => errors.push(format!("{p_str}: {e}")),
        }
    }
    if errors.is_empty() {
        ActionResult {
            success: true,
            message: format!("Removed {removed} cached item(s)"),
            log_path: None,
        }
    } else {
        ActionResult {
            success: removed > 0,
            message: format!("Removed {removed}, errors: {}", errors.join("; ")),
            log_path: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooldown_blocks_after_max_restarts() {
        let mut tracker = CooldownTracker::default();
        assert_eq!(tracker.can_auto_restart(15, 2), (true, 0));
        tracker.record_restart();
        assert_eq!(tracker.can_auto_restart(15, 2), (true, 0));
        tracker.record_restart();
        let (allowed, remaining) = tracker.can_auto_restart(15, 2);
        assert!(!allowed);
        assert!(remaining > 0);
    }
}
