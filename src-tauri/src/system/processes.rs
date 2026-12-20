use crate::models::ProcessBrief;

#[cfg(windows)]
pub fn is_process_elevated() -> bool {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    let mut token = HANDLE::default();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.is_err() {
        return false;
    }
    let mut elev = TOKEN_ELEVATION::default();
    let mut size = std::mem::size_of::<TOKEN_ELEVATION>() as u32;
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elev as *mut TOKEN_ELEVATION).cast()),
            size,
            &mut size,
        )
    }
    .is_ok();
    unsafe {
        let _ = CloseHandle(token);
    }
    ok && elev.TokenIsElevated != 0
}

#[cfg(windows)]
pub fn find_blocking_processes(rls_pid: Option<u32>) -> Vec<ProcessBrief> {
    use std::path::PathBuf;
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };

    let Ok(snap) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return Vec::new();
    };

    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    let mut blockers = Vec::new();
    if unsafe { Process32FirstW(snap, &mut entry) }.is_ok() {
        loop {
            let pid = entry.th32ProcessID;
            let ppid = entry.th32ParentProcessID;
            let nul = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            let exe = String::from_utf16_lossy(&entry.szExeFile[..nul]);
            let exe_lower = exe.to_ascii_lowercase();

            let mut reason: Option<String> = None;
            if exe_lower == "msiexec.exe" {
                reason = Some("Active Windows Installer (msiexec.exe)".to_string());
            } else if rls_pid.is_some() && Some(ppid) == rls_pid {
                reason = Some("Active child process of ROG Live Service".to_string());
            } else if exe_lower.contains("fwupdate") || exe_lower.contains("biosflash") {
                reason = Some("Active firmware/BIOS update process".to_string());
            } else if let Ok(h) =
                unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
            {
                let mut buf = vec![0u16; 1024];
                let mut len = buf.len() as u32;
                if unsafe {
                    QueryFullProcessImageNameW(
                        h,
                        PROCESS_NAME_FORMAT(0),
                        PWSTR(buf.as_mut_ptr()),
                        &mut len,
                    )
                }
                .is_ok()
                {
                    let img = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
                    let img_lower = img.to_string_lossy().to_ascii_lowercase();
                    if img_lower.contains("\\rlsdownload\\") {
                        reason = Some(format!("Process running from RLSDownload: {}", img.display()));
                    }
                }
                unsafe {
                    let _ = CloseHandle(h);
                }
            }

            if let Some(r) = reason {
                blockers.push(ProcessBrief {
                    pid,
                    parent_pid: ppid,
                    name: exe,
                    reason: r,
                });
            }

            if unsafe { Process32NextW(snap, &mut entry) }.is_err() {
                break;
            }
        }
    }

    unsafe {
        let _ = CloseHandle(snap);
    }
    blockers
}

#[cfg(not(windows))]
pub fn is_process_elevated() -> bool {
    false
}
#[cfg(not(windows))]
pub fn find_blocking_processes(_rls_pid: Option<u32>) -> Vec<ProcessBrief> {
    Vec::new()
}
