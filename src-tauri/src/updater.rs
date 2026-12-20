use crate::models::{AppConfig, UpdateCheckResult};
use semver::Version;
use serde::Deserialize;
use std::time::Duration;

pub const REPO_OWNER: &str = "bearben2575";
pub const REPO_NAME: &str = "ac-guardian";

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

fn parse_ver(s: &str) -> Option<Version> {
    let clean = s.trim().trim_start_matches(['v', 'V']);
    Version::parse(clean).ok()
}

pub fn has_signed_updater_pubkey(pubkey: &str) -> bool {
    !pubkey.trim().is_empty()
}

pub async fn check_github_release(
    current_version: &str,
    cfg: &AppConfig,
    signed_updater_ready: bool,
) -> UpdateCheckResult {
    let fallback_url = format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases");

    let mut builder = reqwest::Client::builder()
        .user_agent(format!("ac-guardian/{current_version}"))
        .timeout(Duration::from_secs(12));

    let proxy_str = cfg.update_proxy.trim();
    if !proxy_str.is_empty() {
        match reqwest::Proxy::all(proxy_str) {
            Ok(proxy) => builder = builder.proxy(proxy),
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
                    error: Some(format!("Invalid proxy URL: {e}")),
                };
            }
        }
    }

    let client = match builder.build() {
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
                error: Some(format!("HTTP client error: {e}")),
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

    let preferred_asset = rel
        .assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().ends_with("setup.exe"))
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
