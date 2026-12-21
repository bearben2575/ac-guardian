use crate::models::{AppConfig, UpdateCheckResult};
use base64::Engine as _;
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

pub const REPO_OWNER: &str = "bearben2575";
pub const REPO_NAME: &str = "ac-guardian";
pub const PORTABLE_PLATFORM_KEY: &str = "windows-x86_64-portable";
const LATEST_JSON_URL: &str =
    "https://github.com/bearben2575/ac-guardian/releases/latest/download/latest.json";

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    prerelease: bool,
    draft: bool,
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
pub struct LatestManifest {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    pub platforms: HashMap<String, LatestPlatform>,
}

#[derive(Debug, Deserialize)]
pub struct LatestPlatform {
    pub signature: String,
    pub url: String,
}

fn parse_ver(s: &str) -> Option<Version> {
    let clean = s.trim().trim_start_matches(['v', 'V']);
    Version::parse(clean).ok()
}

pub fn has_signed_updater_pubkey(pubkey: &str) -> bool {
    !pubkey.trim().is_empty()
}

/// Returns true when the executable resides in a folder without an NSIS `uninstall.exe`.
pub fn is_portable_dir(exe_dir: &Path) -> bool {
    !exe_dir.join("uninstall.exe").exists()
}

pub fn is_portable_mode() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(is_portable_dir))
        .unwrap_or(false)
}

/// Best-effort cleanup of leftover `.old` and `.ac-guardian-update.tmp` files next to the running exe.
pub fn cleanup_old_portable_artifacts() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(dir) = exe.parent() else {
        return;
    };
    let exe_name = exe
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        let is_tmp = name == ".ac-guardian-update.tmp";
        let is_old = !exe_name.is_empty()
            && (name == format!("{exe_name}.old")
                || name.starts_with(&format!("{exe_name}.old.")));
        if is_tmp || is_old {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn decode_b64_or_raw(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.starts_with("untrusted comment:") {
        return Ok(trimmed.to_string());
    }
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(trimmed)
        .map_err(|e| format!("Invalid base64 encoding: {e}"))?;
    String::from_utf8(decoded).map_err(|e| format!("Decoded key/signature is not UTF-8: {e}"))
}

pub fn verify_minisign_signature(
    bytes: &[u8],
    sig_input: &str,
    pubkey_input: &str,
    expected_version: Option<&str>,
) -> Result<(), String> {
    let pub_text = decode_b64_or_raw(pubkey_input)
        .map_err(|e| format!("Failed to decode updater public key: {e}"))?;
    let sig_text = decode_b64_or_raw(sig_input)
        .map_err(|e| format!("Failed to decode portable signature: {e}"))?;

    let pk = PublicKey::decode(&pub_text)
        .map_err(|e| format!("Invalid minisign public key: {e}"))?;
    let sig = Signature::decode(&sig_text)
        .map_err(|e| format!("Invalid minisign signature: {e}"))?;

    pk.verify(bytes, &sig, false)
        .map_err(|e| format!("Ed25519 signature verification failed: {e}"))?;

    // If the signature binds an app version in its trusted comment (tauri signer --app-version),
    // verify it matches the manifest version to prevent downgrade/tampered manifest pairing.
    if let Some(expected) = expected_version {
        let expected_clean = expected.trim().trim_start_matches(['v', 'V']);
        for field in sig.trusted_comment().split('\t') {
            if let Some(signed_ver) = field.strip_prefix("version:") {
                let signed_clean = signed_ver.trim().trim_start_matches(['v', 'V']);
                if signed_clean != expected_clean {
                    return Err(format!(
                        "Signed version mismatch: signature is for v{signed_clean}, manifest claims v{expected_clean}"
                    ));
                }
            }
        }
    }

    Ok(())
}

fn build_http_client(current_version: &str, proxy_str: &str, timeout_secs: u64) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        .user_agent(format!("ac-guardian/{current_version}"))
        .timeout(Duration::from_secs(timeout_secs));
    let trimmed = proxy_str.trim();
    if !trimmed.is_empty() {
        let proxy = reqwest::Proxy::all(trimmed)
            .map_err(|e| format!("Invalid proxy URL: {e}"))?;
        builder = builder.proxy(proxy);
    }
    builder
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))
}

pub fn parse_latest_manifest(json: &str) -> Result<LatestManifest, String> {
    serde_json::from_str::<LatestManifest>(json)
        .map_err(|e| format!("Failed to parse latest.json: {e}"))
}

/// Downloads the signed portable executable listed under `windows-x86_64-portable`
/// in `latest.json`, verifies its Ed25519 signature against `pubkey`, atomically
/// replaces `current_exe()`, spawns a detached restart helper, and exits the old process.
pub async fn download_verify_and_replace_portable(
    app: &AppHandle,
    cfg: &AppConfig,
    pubkey: &str,
    current_version: &str,
) -> Result<String, String> {
    let client = build_http_client(current_version, &cfg.update_proxy, 120)?;

    let manifest_text = client
        .get(LATEST_JSON_URL)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch latest.json: {e}"))?
        .error_for_status()
        .map_err(|e| format!("latest.json returned error: {e}"))?
        .text()
        .await
        .map_err(|e| format!("Failed to read latest.json body: {e}"))?;

    let manifest = parse_latest_manifest(&manifest_text)?;
    let latest_clean = manifest.version.trim().trim_start_matches(['v', 'V']);
    let is_newer = match (parse_ver(current_version), parse_ver(latest_clean)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => latest_clean != current_version,
    };
    if !is_newer {
        return Ok(format!("Already on latest version (v{current_version})"));
    }

    let platform = manifest.platforms.get(PORTABLE_PLATFORM_KEY).ok_or_else(|| {
        format!(
            "Release v{latest_clean} does not include '{PORTABLE_PLATFORM_KEY}' in latest.json. Please download manually from GitHub Releases."
        )
    })?;

    let current_exe =
        std::env::current_exe().map_err(|e| format!("Failed to resolve current_exe: {e}"))?;
    let exe_dir = current_exe
        .parent()
        .ok_or_else(|| "Current executable has no parent directory".to_string())?;
    let tmp_path = exe_dir.join(".ac-guardian-update.tmp");

    let mut resp = client
        .get(&platform.url)
        .send()
        .await
        .map_err(|e| format!("Failed to download portable update: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Portable download returned error: {e}"))?;

    let total = resp.content_length();
    let mut downloaded: usize = 0;
    let mut bytes: Vec<u8> = match total {
        Some(len) => Vec::with_capacity(len.min(64 * 1024 * 1024) as usize),
        None => Vec::new(),
    };

    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("Error reading portable update stream: {e}"))?
    {
        downloaded = downloaded.saturating_add(chunk.len());
        bytes.extend_from_slice(&chunk);
        let _ = app.emit(
            "update-progress",
            serde_json::json!({ "downloaded": downloaded, "total": total }),
        );
    }

    // Verify signature BEFORE touching the filesystem or the running binary.
    verify_minisign_signature(&bytes, &platform.signature, pubkey, Some(latest_clean))?;

    // Write verified payload to temp file in the SAME directory (atomic rename target).
    let mut tmp_file = fs::File::create(&tmp_path).map_err(|e| {
        format!(
            "Failed to create temp update file in {} (check folder write permission): {e}",
            exe_dir.display()
        )
    })?;
    if let Err(e) = tmp_file.write_all(&bytes).and_then(|_| tmp_file.sync_all()) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to write temp update file: {e}"));
    }
    drop(tmp_file);

    // Swap running exe -> .old, .tmp -> current_exe (with rollback if step 2 fails).
    let mut backup_path = PathBuf::from(format!("{}.old", current_exe.display()));
    if backup_path.exists() && fs::remove_file(&backup_path).is_err() {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        backup_path = PathBuf::from(format!("{}.old.{ts}", current_exe.display()));
    }

    if let Err(e) = fs::rename(&current_exe, &backup_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to move old portable executable aside: {e}"));
    }

    if let Err(e) = fs::rename(&tmp_path, &current_exe) {
        let _ = fs::rename(&backup_path, &current_exe);
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to activate new portable executable: {e}"));
    }

    // Spawn a detached hidden helper that waits for this process to exit (releasing
    // the single-instance mutex) before launching the freshly replaced binary.
    spawn_relaunch_after_exit(std::process::id(), &current_exe)?;
    app.exit(0);
    Ok(format!("Updated portable executable to v{latest_clean}"))
}

#[cfg(windows)]
fn spawn_relaunch_after_exit(old_pid: u32, exe_path: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let escaped = exe_path.display().to_string().replace('\'', "''");
    let script = format!(
        "Wait-Process -Id {old_pid} -Timeout 15 -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 250; Start-Process -FilePath '{escaped}'"
    );
    std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to schedule relaunch: {e}"))?;
    Ok(())
}

#[cfg(not(windows))]
fn spawn_relaunch_after_exit(_old_pid: u32, _exe_path: &Path) -> Result<(), String> {
    Err("Portable self-replace is Windows-only".to_string())
}

pub async fn check_github_release(
    current_version: &str,
    cfg: &AppConfig,
    signed_updater_ready: bool,
    is_portable: bool,
) -> UpdateCheckResult {
    let fallback_url = format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases");

    let client = match build_http_client(current_version, &cfg.update_proxy, 12) {
        Ok(c) => c,
        Err(e) => {
            return UpdateCheckResult {
                current_version: current_version.to_string(),
                latest_version: None,
                update_available: false,
                release_notes: String::new(),
                release_url: fallback_url,
                published_at: None,
                signed_updater_ready,
                download_url: None,
                asset_name: None,
                is_prerelease: false,
                error: Some(e),
            };
        }
    };

    let url = if cfg.include_prerelease {
        format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases?per_page=10")
    } else {
        format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases/latest")
    };

    let resp = match client.get(&url).send().await {
        Ok(r) => r,
        Err(e) => {
            return UpdateCheckResult {
                current_version: current_version.to_string(),
                latest_version: None,
                update_available: false,
                release_notes: String::new(),
                release_url: fallback_url,
                published_at: None,
                signed_updater_ready,
                download_url: None,
                asset_name: None,
                is_prerelease: false,
                error: Some(format!("Network error checking GitHub Releases: {e}")),
            };
        }
    };

    if resp.status().as_u16() == 404 {
        return UpdateCheckResult {
            current_version: current_version.to_string(),
            latest_version: None,
            update_available: false,
            release_notes: String::new(),
            release_url: fallback_url,
            published_at: None,
            signed_updater_ready,
            download_url: None,
            asset_name: None,
            is_prerelease: false,
            error: None,
        };
    }

    if !resp.status().is_success() {
        let code = resp.status().as_u16();
        return UpdateCheckResult {
            current_version: current_version.to_string(),
            latest_version: None,
            update_available: false,
            release_notes: String::new(),
            release_url: fallback_url,
            published_at: None,
            signed_updater_ready,
            download_url: None,
            asset_name: None,
            is_prerelease: false,
            error: Some(format!("GitHub API returned HTTP {code}")),
        };
    }

    let release: Option<GhRelease> = if cfg.include_prerelease {
        match resp.json::<Vec<GhRelease>>().await {
            Ok(list) => list.into_iter().find(|r| !r.draft),
            Err(e) => {
                return UpdateCheckResult {
                    current_version: current_version.to_string(),
                    latest_version: None,
                    update_available: false,
                    release_notes: String::new(),
                    release_url: fallback_url,
                    published_at: None,
                    signed_updater_ready,
                    download_url: None,
                    asset_name: None,
                    is_prerelease: false,
                    error: Some(format!("Failed to parse releases JSON: {e}")),
                };
            }
        }
    } else {
        match resp.json::<GhRelease>().await {
            Ok(r) => Some(r),
            Err(e) => {
                return UpdateCheckResult {
                    current_version: current_version.to_string(),
                    latest_version: None,
                    update_available: false,
                    release_notes: String::new(),
                    release_url: fallback_url,
                    published_at: None,
                    signed_updater_ready,
                    download_url: None,
                    asset_name: None,
                    is_prerelease: false,
                    error: Some(format!("Failed to parse release JSON: {e}")),
                };
            }
        }
    };

    let Some(rel) = release else {
        return UpdateCheckResult {
            current_version: current_version.to_string(),
            latest_version: None,
            update_available: false,
            release_notes: String::new(),
            release_url: fallback_url,
            published_at: None,
            signed_updater_ready,
            download_url: None,
            asset_name: None,
            is_prerelease: false,
            error: None,
        };
    };

    let latest_clean = rel.tag_name.trim_start_matches(['v', 'V']).to_string();
    let update_available = match (parse_ver(current_version), parse_ver(&latest_clean)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => latest_clean != current_version,
    };

    // Match preferred manual download asset to current mode (portable vs NSIS setup).
    let suffix = if is_portable {
        "portable.exe"
    } else {
        "setup.exe"
    };
    let preferred_asset = rel
        .assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().ends_with(suffix))
        .or_else(|| {
            rel.assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
        });

    UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: Some(latest_clean),
        update_available,
        release_notes: rel.body.unwrap_or_default(),
        release_url: rel.html_url,
        published_at: rel.published_at,
        signed_updater_ready,
        download_url: preferred_asset.map(|a| a.browser_download_url.clone()),
        asset_name: preferred_asset.map(|a| a.name.clone()),
        is_prerelease: rel.prerelease,
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn detects_portable_vs_installed_dir() {
        let dir = tempdir().unwrap();
        assert!(is_portable_dir(dir.path()));
        fs::write(dir.path().join("uninstall.exe"), b"stub").unwrap();
        assert!(!is_portable_dir(dir.path()));
    }

    #[test]
    fn parses_latest_manifest_with_portable_entry() {
        let json = r#"{
            "version": "0.1.4",
            "notes": "Portable updater",
            "platforms": {
                "windows-x86_64": { "signature": "sig-setup", "url": "https://example.com/setup.exe" },
                "windows-x86_64-portable": { "signature": "sig-port", "url": "https://example.com/portable.exe" }
            }
        }"#;
        let m = parse_latest_manifest(json).unwrap();
        assert_eq!(m.version, "0.1.4");
        let port = m.platforms.get(PORTABLE_PLATFORM_KEY).unwrap();
        assert_eq!(port.signature, "sig-port");
        assert!(port.url.ends_with("portable.exe"));
    }

    #[test]
    fn rejects_invalid_minisign_signature() {
        // Real format example public key from minisign-verify docs
        let pub_b64 = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
        let pub_text = format!("untrusted comment: test\n{pub_b64}");
        let sig_text = "untrusted comment: signature from minisign secret key\nRUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=\ntrusted comment: timestamp:1633700835\tfile:test\tprehashed\nwLMDjy9FLAuxZ3q4NlEvkgtyhrr0gtTu6KC4KBJdITbbOeAi1zBIYo0v4iTgt8jJpIidRJnp94ABQkJAgAooBQ==";
        let sig_b64 = base64::engine::general_purpose::STANDARD.encode(sig_text.as_bytes());
        assert!(verify_minisign_signature(b"test", &sig_b64, &pub_text, None).is_ok());
        assert!(verify_minisign_signature(b"tampered", &sig_b64, &pub_text, None).is_err());
    }
}
