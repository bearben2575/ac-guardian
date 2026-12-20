use crate::models::RebootStatus;

#[cfg(windows)]
pub fn check_reboot_status() -> RebootStatus {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    };

    let exists = |subkey: &str| -> bool {
        let key_w: Vec<u16> = OsStr::new(subkey).encode_wide().chain(Some(0)).collect();
        let mut h = HKEY::default();
        if unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(key_w.as_ptr()), 0, KEY_READ, &mut h) }
            .is_ok()
        {
            unsafe {
                let _ = RegCloseKey(h);
            }
            true
        } else {
            false
        }
    };

    RebootStatus {
        cbs_pending: exists(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending",
        ),
        wu_required: exists(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired",
        ),
    }
}

#[cfg(not(windows))]
pub fn check_reboot_status() -> RebootStatus {
    RebootStatus {
        cbs_pending: false,
        wu_required: false,
    }
}
