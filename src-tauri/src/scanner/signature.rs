use crate::models::{SignatureInfo, SignatureStatus};
use std::path::Path;

#[cfg(windows)]
pub fn verify_authenticode(path: &Path) -> SignatureInfo {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{GUID, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::Security::WinTrust::{
        WinVerifyTrust, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0,
        WINTRUST_DATA_PROVIDER_FLAGS, WINTRUST_DATA_UICONTEXT, WINTRUST_FILE_INFO,
        WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
        WTD_UI_NONE,
    };

    let wide_path: Vec<u16> = OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(wide_path.as_ptr()),
        hFile: HANDLE::default(),
        pgKnownSubject: std::ptr::null_mut(),
    };

    let mut data = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        pPolicyCallbackData: std::ptr::null_mut(),
        pSIPClientData: std::ptr::null_mut(),
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &mut file_info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        hWVTStateData: HANDLE::default(),
        pwszURLReference: PWSTR::null(),
        dwProvFlags: WINTRUST_DATA_PROVIDER_FLAGS(0),
        dwUIContext: WINTRUST_DATA_UICONTEXT(0),
        pSignatureSettings: std::ptr::null_mut(),
    };

    let mut action: GUID = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let status_code = unsafe {
        WinVerifyTrust(
            HWND::default(),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast(),
        )
    };

    data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        let _ = WinVerifyTrust(
            HWND::default(),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast(),
        );
    }

    let subject = read_signer_subject(path);

    match status_code {
        0 => {
            let is_asus = subject
                .as_deref()
                .is_some_and(|s| s.to_ascii_lowercase().contains("asustek"));
            SignatureInfo {
                status: if is_asus {
                    SignatureStatus::TrustedAsus
                } else {
                    SignatureStatus::ValidOther
                },
                subject,
                detail: Some("Valid Authenticode signature".to_string()),
            }
        }
        // TRUST_E_NOSIGNATURE = 0x800B0100
        x if x == 0x800B0100u32 as i32 => SignatureInfo {
            status: SignatureStatus::Unsigned,
            subject: None,
            detail: Some("File is not digitally signed".to_string()),
        },
        other => SignatureInfo {
            status: SignatureStatus::Invalid,
            subject,
            detail: Some(format!("WinVerifyTrust returned 0x{:08X}", other as u32)),
        },
    }
}

#[cfg(windows)]
fn read_signer_subject(path: &Path) -> Option<String> {
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Security::Cryptography::{
        CertCloseStore, CertFindCertificateInStore, CertFreeCertificateContext,
        CertGetNameStringW, CryptMsgClose, CryptMsgGetParam, CryptQueryObject,
        CERT_FIND_SUBJECT_CERT, CERT_NAME_SIMPLE_DISPLAY_TYPE, CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
        CERT_QUERY_FORMAT_FLAG_BINARY, CERT_QUERY_OBJECT_FILE, CERT_STORE_PROV_MSG,
        CMSG_SIGNER_INFO, CMSG_SIGNER_INFO_PARAM, PKCS_7_ASN_ENCODING, X509_ASN_ENCODING,
    };
    use windows::Win32::Security::Cryptography::CERT_INFO;

    let wide_path: Vec<u16> = OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let encoding = X509_ASN_ENCODING | PKCS_7_ASN_ENCODING;
    let mut store = windows::Win32::Security::Cryptography::HCERTSTORE::default();
    let mut msg: *mut c_void = std::ptr::null_mut();

    let ok = unsafe {
        CryptQueryObject(
            CERT_QUERY_OBJECT_FILE,
            wide_path.as_ptr().cast(),
            CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
            CERT_QUERY_FORMAT_FLAG_BINARY,
            0,
            None,
            None,
            None,
            Some(&mut store),
            Some(&mut msg),
            None,
        )
    };
    if ok.is_err() || msg.is_null() || store.is_invalid() {
        return None;
    }

    let mut result = None;
    let mut signer_len: u32 = 0;
    if unsafe { CryptMsgGetParam(msg, CMSG_SIGNER_INFO_PARAM, 0, None, &mut signer_len) }.is_ok()
        && signer_len > 0
    {
        let mut buf = vec![0u8; signer_len as usize];
        if unsafe {
            CryptMsgGetParam(
                msg,
                CMSG_SIGNER_INFO_PARAM,
                0,
                Some(buf.as_mut_ptr().cast()),
                &mut signer_len,
            )
        }
        .is_ok()
        {
            let signer_info = unsafe { &*(buf.as_ptr() as *const CMSG_SIGNER_INFO) };
            let cert_info = CERT_INFO {
                Issuer: signer_info.Issuer,
                SerialNumber: signer_info.SerialNumber,
                ..Default::default()
            };
            let cert = unsafe {
                CertFindCertificateInStore(
                    store,
                    encoding,
                    0,
                    CERT_FIND_SUBJECT_CERT,
                    Some((&cert_info as *const CERT_INFO).cast()),
                    None,
                )
            };
            if !cert.is_null() {
                let mut name_buf = vec![0u16; 256];
                let chars = unsafe {
                    CertGetNameStringW(
                        cert,
                        CERT_NAME_SIMPLE_DISPLAY_TYPE,
                        0,
                        None,
                        Some(&mut name_buf),
                    )
                };
                if chars > 1 {
                    result = Some(String::from_utf16_lossy(&name_buf[..(chars - 1) as usize]));
                }
                unsafe {
                    let _ = CertFreeCertificateContext(Some(cert));
                }
            }
        }
    }

    unsafe {
        let _ = CertCloseStore(store, 0);
        let _ = CryptMsgClose(Some(msg));
    }
    let _ = CERT_STORE_PROV_MSG;
    result
}

#[cfg(not(windows))]
pub fn verify_authenticode(_path: &Path) -> SignatureInfo {
    SignatureInfo {
        status: SignatureStatus::NotChecked,
        subject: None,
        detail: Some("Authenticode verification is Windows-only".to_string()),
    }
}
