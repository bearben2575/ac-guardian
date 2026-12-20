use crate::models::CacheSyncEntry;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn default_device_ini_path() -> PathBuf {
    let pd = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string());
    PathBuf::from(pd)
        .join("ASUS")
        .join("ROG Live Service")
        .join("deviceinfo.ini")
}

#[derive(Default)]
pub struct RawEntry {
    pub profile_id: String,
    pub model: String,
    pub regkey: String,
    pub regkeyname: String,
    pub local: String,
    pub server: String,
}

pub fn parse_deviceinfo_ini(text: &str) -> Vec<(String, String, RawEntry)> {
    let mut section = String::new();
    let mut grouped: BTreeMap<(String, String, String), RawEntry> = BTreeMap::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }
        if let Some(sec) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section = sec.trim().to_string();
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        if let Some((prefix_field, idx)) = k.rsplit_once('_') {
            if !idx.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Some((item_type, field)) = prefix_field.rsplit_once('_') {
                let key = (section.clone(), item_type.to_string(), idx.to_string());
                let entry = grouped.entry(key).or_default();
                match field {
                    "profileid" => entry.profile_id = v.to_string(),
                    "model" => entry.model = v.to_string(),
                    "regkey" => entry.regkey = v.to_string(),
                    "regkeyname" => entry.regkeyname = v.to_string(),
                    "LocalVersion" => entry.local = v.to_string(),
                    "ServerVersion" => entry.server = v.to_string(),
                    _ => {}
                }
            }
        }
    }

    grouped
        .into_iter()
        .map(|((sec, item_type, _), e)| (sec, item_type, e))
        .filter(|(_, _, e)| !e.server.is_empty() && !e.model.is_empty())
        .collect()
}

pub fn scan_cache_sync() -> Vec<CacheSyncEntry> {
    scan_cache_sync_from(&default_device_ini_path())
}

pub fn scan_cache_sync_from(ini_path: &Path) -> Vec<CacheSyncEntry> {
    let Ok(bytes) = fs::read(ini_path) else {
        return Vec::new();
    };
    let text = if bytes.starts_with(&[0xFF, 0xFE]) {
        let (cow, _, _) = encoding_rs::UTF_16LE.decode(&bytes[2..]);
        cow.into_owned()
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };

    let mut out = Vec::new();
    for (section, item_type, entry) in parse_deviceinfo_ini(&text) {
        let registry_version = lookup_installed_version(&item_type, &entry.model, &entry.regkey, &entry.regkeyname);
        let update_pending_in_ini = entry.local != entry.server;
        let cache_desynced = match &registry_version {
            Some(rv) => !rv.is_empty() && rv != &entry.local,
            None => false,
        };
        if update_pending_in_ini || cache_desynced {
            out.push(CacheSyncEntry {
                section,
                item_type,
                profile_id: entry.profile_id,
                model: entry.model,
                ini_local_version: entry.local,
                ini_server_version: entry.server,
                registry_version,
                update_pending_in_ini,
                cache_desynced,
            });
        }
    }
    out
}

#[cfg(windows)]
fn read_reg_string(subkey: &str, value_name: &str) -> Option<String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
        REG_VALUE_TYPE,
    };

    let key_w: Vec<u16> = OsStr::new(subkey).encode_wide().chain(Some(0)).collect();
    let val_w: Vec<u16> = OsStr::new(value_name).encode_wide().chain(Some(0)).collect();
    let mut hkey = HKEY::default();
    if unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(key_w.as_ptr()), 0, KEY_READ, &mut hkey) }
        .is_err()
    {
        return None;
    }

    let mut data_type = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    let first = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(val_w.as_ptr()),
            None,
            Some(&mut data_type),
            None,
            Some(&mut size),
        )
    };
    let mut result = None;
    if first.is_ok() && size >= 2 {
        let mut buf = vec![0u8; size as usize];
        if unsafe {
            RegQueryValueExW(
                hkey,
                PCWSTR(val_w.as_ptr()),
                None,
                Some(&mut data_type),
                Some(buf.as_mut_ptr()),
                Some(&mut size),
            )
        }
        .is_ok()
        {
            let u16_slice: Vec<u16> = buf[..size as usize]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect();
            let s = String::from_utf16_lossy(&u16_slice)
                .trim_end_matches('\0')
                .to_string();
            if !s.is_empty() {
                result = Some(s);
            }
        }
    }
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    result
}

#[cfg(windows)]
fn lookup_installed_version(
    item_type: &str,
    model: &str,
    regkey: &str,
    regkeyname: &str,
) -> Option<String> {
    let val_name = if regkeyname.is_empty() {
        "Version"
    } else {
        regkeyname
    };
    if item_type.eq_ignore_ascii_case("Font") {
        let k1 = format!(r"SOFTWARE\ASUS\ROG Fonts\{regkey}");
        if let Some(v) = read_reg_string(&k1, val_name) {
            return Some(v);
        }
        let k2 = format!(r"SOFTWARE\ASUS\ROG Fonts\{model}");
        if let Some(v) = read_reg_string(&k2, val_name) {
            return Some(v);
        }
    }
    if !regkey.is_empty() {
        let candidates = [
            format!(r"SOFTWARE\ASUS\{regkey}"),
            format!(r"SOFTWARE\WOW6432Node\ASUS\{regkey}"),
            format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{{{regkey}}}"),
            format!(r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{{{regkey}}}"),
        ];
        for c in candidates {
            if let Some(v) = read_reg_string(&c, val_name) {
                return Some(v);
            }
            if let Some(v) = read_reg_string(&c, "DisplayVersion") {
                return Some(v);
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn lookup_installed_version(
    _item_type: &str,
    _model: &str,
    _regkey: &str,
    _regkeyname: &str,
) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_deviceinfo_font_and_hal_entries() {
        let sample = r#"
[ALL MB]
Font_Count=1
Font_profileid_1=74269
Font_model_1=AniMeVisionFont_MB
Font_regkey_1=AniMeVisionFont_MB
Font_regkeyname_1=Version
Font_LocalVersion_1=2.0.0
Font_ServerVersion_1=2.1.0
[ROG CHAKRAM X_0B051A18]
HAL_profileid_1=116437
HAL_model_1=AacMouseSetup
HAL_LocalVersion_1=1.2.1.39
HAL_ServerVersion_1=1.2.1.43
"#;
        let parsed = parse_deviceinfo_ini(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].1, "Font");
        assert_eq!(parsed[0].2.profile_id, "74269");
        assert_eq!(parsed[0].2.local, "2.0.0");
        assert_eq!(parsed[0].2.server, "2.1.0");
        assert_eq!(parsed[1].1, "HAL");
        assert_eq!(parsed[1].2.model, "AacMouseSetup");
    }
}
