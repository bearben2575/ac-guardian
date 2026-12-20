use crate::models::{MsiMetadata, SignatureInfo, SignatureStatus};
use std::path::Path;

#[cfg(windows)]
pub fn read_msi_metadata(path: &Path) -> MsiMetadata {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::System::ApplicationInstallationAndServicing::{
        MsiCloseHandle, MsiDatabaseOpenViewW, MsiOpenDatabaseW, MsiViewClose, MsiViewExecute,
        MsiViewFetch, MSIHANDLE,
    };

    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();

    let mut meta = MsiMetadata {
        path: path.display().to_string(),
        file_name,
        product_name: None,
        product_version: None,
        product_code: None,
        manufacturer: None,
        signature: SignatureInfo {
            status: SignatureStatus::NotChecked,
            subject: None,
            detail: None,
        },
    };

    let wide_path: Vec<u16> = OsStr::new(path).encode_wide().chain(Some(0)).collect();
    // MSIDBOPEN_READONLY = 0
    let mut db = MSIHANDLE(0);
    let res = unsafe { MsiOpenDatabaseW(PCWSTR(wide_path.as_ptr()), PCWSTR::null(), &mut db) };
    if res != 0 || db.0 == 0 {
        return meta;
    }

    let query: Vec<u16> = OsStr::new("SELECT `Property`, `Value` FROM `Property`")
        .encode_wide()
        .chain(Some(0))
        .collect();
    let mut view = MSIHANDLE(0);
    let vres = unsafe { MsiDatabaseOpenViewW(db, PCWSTR(query.as_ptr()), &mut view) };
    if vres == 0 && view.0 != 0 {
        if unsafe { MsiViewExecute(view, MSIHANDLE(0)) } == 0 {
            let mut rec = MSIHANDLE(0);
            while unsafe { MsiViewFetch(view, &mut rec) } == 0 && rec.0 != 0 {
                let prop = read_record_string(rec, 1);
                let val = read_record_string(rec, 2);
                match prop.as_deref() {
                    Some("ProductName") => meta.product_name = val,
                    Some("ProductVersion") => meta.product_version = val,
                    Some("ProductCode") => meta.product_code = val,
                    Some("Manufacturer") => meta.manufacturer = val,
                    _ => {}
                }
                unsafe {
                    let _ = MsiCloseHandle(rec);
                }
                rec = MSIHANDLE(0);
            }
        }
        unsafe {
            let _ = MsiViewClose(view);
            let _ = MsiCloseHandle(view);
        }
    }

    unsafe {
        let _ = MsiCloseHandle(db);
    }

    meta
}

#[cfg(windows)]
fn read_record_string(
    rec: windows::Win32::System::ApplicationInstallationAndServicing::MSIHANDLE,
    field: u32,
) -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::System::ApplicationInstallationAndServicing::MsiRecordGetStringW;

    let mut buf = vec![0u16; 256];
    let mut len = buf.len() as u32;
    let res = unsafe { MsiRecordGetStringW(rec, field, PWSTR(buf.as_mut_ptr()), Some(&mut len)) };
    if res == 0 {
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    } else if res == 234 {
        // ERROR_MORE_DATA
        buf.resize((len + 1) as usize, 0);
        let mut len2 = buf.len() as u32;
        if unsafe { MsiRecordGetStringW(rec, field, PWSTR(buf.as_mut_ptr()), Some(&mut len2)) } == 0 {
            Some(String::from_utf16_lossy(&buf[..len2 as usize]))
        } else {
            None
        }
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn read_msi_metadata(path: &Path) -> MsiMetadata {
    MsiMetadata {
        path: path.display().to_string(),
        file_name: path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string(),
        product_name: None,
        product_version: None,
        product_code: None,
        manufacturer: None,
        signature: SignatureInfo {
            status: SignatureStatus::NotChecked,
            subject: None,
            detail: None,
        },
    }
}
