use crate::models::ServiceInfo;
use std::time::{Duration, Instant};

pub const TRACKED_SERVICES: &[(&str, &str)] = &[
    ("ROG Live Service", "ROG Live Service"),
    ("ArmouryCrateService", "Armoury Crate Service"),
    ("LightingService", "ASUS AURA SYNC lighting service"),
    ("AsusCertService", "ASUS Certificate Service"),
    ("AsusFanControlService", "AsusFanControlService"),
];

pub fn is_allowed_service(name: &str) -> bool {
    TRACKED_SERVICES
        .iter()
        .any(|(n, _)| n.eq_ignore_ascii_case(name))
}

#[cfg(windows)]
pub fn query_tracked_services() -> Vec<ServiceInfo> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::System::Services::{
        CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceConfigW,
        QueryServiceStatusEx, QUERY_SERVICE_CONFIGW, SC_MANAGER_CONNECT, SC_STATUS_PROCESS_INFO,
        SERVICE_AUTO_START, SERVICE_DEMAND_START, SERVICE_DISABLED, SERVICE_PAUSE_PENDING,
        SERVICE_PAUSED, SERVICE_QUERY_CONFIG, SERVICE_QUERY_STATUS, SERVICE_RUNNING,
        SERVICE_START_PENDING, SERVICE_STATUS_PROCESS, SERVICE_STOPPED, SERVICE_STOP_PENDING,
    };

    let scm = match unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) } {
        Ok(h) => h,
        Err(_) => {
            return TRACKED_SERVICES
                .iter()
                .map(|(name, disp)| ServiceInfo {
                    name: (*name).to_string(),
                    display_name: (*disp).to_string(),
                    status: "Unknown".to_string(),
                    start_type: "Unknown".to_string(),
                    pid: None,
                    exists: false,
                })
                .collect();
        }
    };

    let mut out = Vec::with_capacity(TRACKED_SERVICES.len());
    for (name, default_disp) in TRACKED_SERVICES {
        let name_w: Vec<u16> = OsStr::new(name).encode_wide().chain(Some(0)).collect();
        let Ok(svc) = (unsafe {
            OpenServiceW(
                scm,
                PCWSTR(name_w.as_ptr()),
                SERVICE_QUERY_STATUS | SERVICE_QUERY_CONFIG,
            )
        }) else {
            out.push(ServiceInfo {
                name: (*name).to_string(),
                display_name: (*default_disp).to_string(),
                status: "NotInstalled".to_string(),
                start_type: "Unknown".to_string(),
                pid: None,
                exists: false,
            });
            continue;
        };

        let mut ssp = SERVICE_STATUS_PROCESS::default();
        let mut needed: u32 = 0;
        let ssp_bytes = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut ssp as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
                std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
            )
        };
        let status_ok = unsafe {
            QueryServiceStatusEx(svc, SC_STATUS_PROCESS_INFO, Some(ssp_bytes), &mut needed)
        }
        .is_ok();

        let status = if status_ok {
            match ssp.dwCurrentState {
                SERVICE_RUNNING => "Running",
                SERVICE_STOPPED => "Stopped",
                SERVICE_START_PENDING => "StartPending",
                SERVICE_STOP_PENDING => "StopPending",
                SERVICE_PAUSED => "Paused",
                SERVICE_PAUSE_PENDING => "PausePending",
                _ => "Unknown",
            }
            .to_string()
        } else {
            "Unknown".to_string()
        };
        let pid = if status_ok && ssp.dwProcessId > 0 {
            Some(ssp.dwProcessId)
        } else {
            None
        };

        let mut cfg_needed: u32 = 0;
        let _ = unsafe { QueryServiceConfigW(svc, None, 0, &mut cfg_needed) };
        let mut display_name = (*default_disp).to_string();
        let mut start_type = "Unknown".to_string();
        if cfg_needed > 0 {
            let mut buf = vec![0u8; cfg_needed as usize];
            let cfg_ptr = buf.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
            if unsafe { QueryServiceConfigW(svc, Some(cfg_ptr), cfg_needed, &mut cfg_needed) }
                .is_ok()
            {
                let cfg = unsafe { &*cfg_ptr };
                start_type = match cfg.dwStartType {
                    SERVICE_AUTO_START => "Automatic",
                    SERVICE_DEMAND_START => "Manual",
                    SERVICE_DISABLED => "Disabled",
                    _ => "Other",
                }
                .to_string();
                if !cfg.lpDisplayName.is_null() {
                    let s = unsafe { cfg.lpDisplayName.to_string() }.unwrap_or_default();
                    if !s.is_empty() {
                        display_name = s;
                    }
                }
            }
        }

        unsafe {
            let _ = CloseServiceHandle(svc);
        }

        out.push(ServiceInfo {
            name: (*name).to_string(),
            display_name,
            status,
            start_type,
            pid,
            exists: true,
        });
    }

    unsafe {
        let _ = CloseServiceHandle(scm);
    }
    out
}

#[cfg(windows)]
pub fn stop_service_direct(name: &str) -> Result<(), String> {
    if !is_allowed_service(name) {
        return Err(format!("Service is not in allowlist: {name}"));
    }
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::System::Services::{
        CloseServiceHandle, ControlService, OpenSCManagerW, OpenServiceW, QueryServiceStatusEx,
        SC_MANAGER_CONNECT, SC_STATUS_PROCESS_INFO, SERVICE_CONTROL_STOP, SERVICE_QUERY_STATUS,
        SERVICE_STATUS, SERVICE_STATUS_PROCESS, SERVICE_STOP, SERVICE_STOPPED,
    };

    let scm = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
        .map_err(|e| format!("OpenSCManagerW failed: {e}"))?;
    let name_w: Vec<u16> = OsStr::new(name).encode_wide().chain(Some(0)).collect();
    let svc = unsafe {
        OpenServiceW(
            scm,
            PCWSTR(name_w.as_ptr()),
            SERVICE_STOP | SERVICE_QUERY_STATUS,
        )
    }
    .map_err(|e| {
        unsafe {
            let _ = CloseServiceHandle(scm);
        }
        format!("OpenServiceW({name}) failed: {e}")
    })?;

    let mut svc_status = SERVICE_STATUS::default();
    let _ = unsafe { ControlService(svc, SERVICE_CONTROL_STOP, &mut svc_status) };

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut stopped = false;
    let mut last_pid = 0u32;
    while Instant::now() < deadline {
        let mut ssp = SERVICE_STATUS_PROCESS::default();
        let mut needed: u32 = 0;
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut ssp as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
                std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
            )
        };
        if unsafe { QueryServiceStatusEx(svc, SC_STATUS_PROCESS_INFO, Some(bytes), &mut needed) }
            .is_ok()
        {
            if ssp.dwCurrentState == SERVICE_STOPPED {
                stopped = true;
                break;
            }
            if ssp.dwProcessId > 0 {
                last_pid = ssp.dwProcessId;
            }
        }
        std::thread::sleep(Duration::from_millis(350));
    }

    unsafe {
        let _ = CloseServiceHandle(svc);
        let _ = CloseServiceHandle(scm);
    }

    if !stopped && last_pid > 0 {
        force_terminate_pid(last_pid)?;
        std::thread::sleep(Duration::from_secs(1));
        return Ok(());
    }
    if stopped {
        Ok(())
    } else {
        Err(format!("Timed out stopping service {name}"))
    }
}

#[cfg(windows)]
fn force_terminate_pid(pid: u32) -> Result<(), String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
    let h = unsafe { OpenProcess(PROCESS_TERMINATE, false, pid) }
        .map_err(|e| format!("OpenProcess({pid}) failed: {e}"))?;
    let res = unsafe { TerminateProcess(h, 1) };
    unsafe {
        let _ = CloseHandle(h);
    }
    res.map_err(|e| format!("TerminateProcess({pid}) failed: {e}"))
}

#[cfg(windows)]
pub fn start_service_direct(name: &str) -> Result<(), String> {
    if !is_allowed_service(name) {
        return Err(format!("Service is not in allowlist: {name}"));
    }
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::System::Services::{
        CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceStatusEx, StartServiceW,
        SC_MANAGER_CONNECT, SC_STATUS_PROCESS_INFO, SERVICE_QUERY_STATUS, SERVICE_RUNNING,
        SERVICE_START, SERVICE_STATUS_PROCESS,
    };

    let scm = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
        .map_err(|e| format!("OpenSCManagerW failed: {e}"))?;
    let name_w: Vec<u16> = OsStr::new(name).encode_wide().chain(Some(0)).collect();
    let svc = unsafe {
        OpenServiceW(
            scm,
            PCWSTR(name_w.as_ptr()),
            SERVICE_START | SERVICE_QUERY_STATUS,
        )
    }
    .map_err(|e| {
        unsafe {
            let _ = CloseServiceHandle(scm);
        }
        format!("OpenServiceW({name}) failed: {e}")
    })?;

    let start_res = unsafe { StartServiceW(svc, None) };
    // ERROR_SERVICE_ALREADY_RUNNING (1056) is acceptable.
    if let Err(err) = start_res {
        if err.code().0 as u32 != 0x80070420 {
            unsafe {
                let _ = CloseServiceHandle(svc);
                let _ = CloseServiceHandle(scm);
            }
            return Err(format!("StartServiceW({name}) failed: {err}"));
        }
    }

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut running = false;
    while Instant::now() < deadline {
        let mut ssp = SERVICE_STATUS_PROCESS::default();
        let mut needed: u32 = 0;
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut ssp as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
                std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
            )
        };
        if unsafe { QueryServiceStatusEx(svc, SC_STATUS_PROCESS_INFO, Some(bytes), &mut needed) }
            .is_ok()
            && ssp.dwCurrentState == SERVICE_RUNNING
        {
            running = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(350));
    }

    unsafe {
        let _ = CloseServiceHandle(svc);
        let _ = CloseServiceHandle(scm);
    }

    if running {
        Ok(())
    } else {
        Err(format!("Timed out starting service {name}"))
    }
}

#[cfg(windows)]
pub fn restart_service_direct(name: &str) -> Result<(), String> {
    stop_service_direct(name)?;
    std::thread::sleep(Duration::from_millis(500));
    start_service_direct(name)
}

#[cfg(not(windows))]
pub fn query_tracked_services() -> Vec<ServiceInfo> {
    Vec::new()
}
#[cfg(not(windows))]
pub fn stop_service_direct(_name: &str) -> Result<(), String> {
    Err("Windows only".into())
}
#[cfg(not(windows))]
pub fn start_service_direct(_name: &str) -> Result<(), String> {
    Err("Windows only".into())
}
#[cfg(not(windows))]
pub fn restart_service_direct(_name: &str) -> Result<(), String> {
    Err("Windows only".into())
}
