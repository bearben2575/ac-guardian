# AC Guardian

[![CI](https://github.com/bearben2575/ac-guardian/actions/workflows/ci.yml/badge.svg)](https://github.com/bearben2575/ac-guardian/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/bearben2575/ac-guardian?include_prereleases&sort=semver)](https://github.com/bearben2575/ac-guardian/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6.svg)](https://github.com/bearben2575/ac-guardian/releases/latest)

[中文文档](./README_CN.md) · [Official Website](https://bearben2575.github.io/ac-guardian/)

Lightweight, open-source (**MIT**) diagnostic and safe auto-repair tool for **ASUS Armoury Crate** update hangs on Windows, built with **Rust + Tauri v2 + React 18**.

> **Disclaimer**: AC Guardian is an independent community project and is **not** affiliated with, endorsed by, or sponsored by ASUSTeK Computer Inc.

## Download

Grab the latest Windows x64 installer (`*-setup.exe`) or portable package (`*-portable.exe` / `*-portable.zip`) from [**GitHub Releases**](https://github.com/bearben2575/ac-guardian/releases/latest).

Verify checksums against `SHA256SUMS.txt` attached to every release.

## Why AC Guardian?

Armoury Crate occasionally freezes indefinitely at **99%** with greyed-out Update Center buttons when **`ROG Live Service`** gets stuck inside an `UPDATING` state—for example, when a downloaded package in `RLSDownload` contains `uninstall.bat` and an `.msi` installer but is **missing `install.bat`**, leaving the service progress loop spamming `MSG_TYPE_UPDATE_PERCENTAGE : 1,99` with no active installer process.

## Features

- **Manual Check by Default (Optional Real-Time Watchdog)** — Starts with zero background polling; toggle real-time log monitoring anytime in Settings (hot start/stop without restarting).
- **Safety Guardrails** — Refuses to restart `ROG Live Service` if `msiexec.exe`, a child process of `ROGLiveService.exe`, a process running from `RLSDownload`, or a suspected firmware/BIOS flash is active. Includes restart cooldown protection.
- **RLSDownload Package Inspector** — Scans cached `.zip` archives without extraction to detect missing `install.bat`, incomplete `Temp\` extraction, or corrupt archives. Reads MSI metadata read-only via Windows Installer API and verifies **ASUSTeK Authenticode** signatures via `WinVerifyTrust`.
- **Version Cache Sync Check** — Compares `deviceinfo.ini` against installed Windows registry versions to surface stale cache drift.
- **On-Demand UAC Elevation** — Runs normally as a standard user; elevates via `runas` (`--elevated-action`) only when restarting services or installing a verified MSI.
- **Dual Theme System** — Instant zero-flicker switching between:
  - **ROG Cyber** — Obsidian frosted HUD cards, chamfered corners, 3D perspective scrolling horizon grid, diagonal speed slashes, dual-tone breathing aurora orbs, flowing titlebar neon strip, Red / Cyan / Violet neon accents, and a static/reduced motion toggle.
  - **Minimal Dark** & **Minimal Light** — Calm rounded cards, neutral surfaces, zero glare.
- **Privacy-Sanitized Diagnostics Export** — Exports a `.zip` bundle (`report.md` + `snapshot.json`) with usernames, computer names, Windows SIDs, and PPIDs redacted for safe sharing on GitHub Issues or forums.
- **Bilingual UI** — `zh-CN` & `en-US` (follows system locale or manual override).
- **GitHub Releases Updater** — Built-in check with optional HTTP/SOCKS proxy support, release notes, pre-release toggle, and Ed25519-signed in-app auto-update support via `tauri-plugin-updater`.

## Development

### Prerequisites

- Windows 10/11 with WebView2 Runtime
- Rust (`stable-x86_64-pc-windows-msvc`) + Visual Studio Build Tools (C++ workload)
- Node.js 20+

```powershell
npm install
npm run tauri dev
```

### Testing & Packaging

```powershell
npm run build
cd src-tauri
cargo test --lib
cargo clippy --all-targets -- -D warnings
cd ..
npm run package
```

## Enabling Signed Auto-Updates (Maintainers)

1. Generate an Ed25519 keypair:
   ```powershell
   npx tauri signer generate -w ~/.tauri/ac-guardian.key
   ```
2. Add the private key to GitHub Actions secrets as `TAURI_SIGNING_PRIVATE_KEY` (and optional `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`).
3. Add the public key to GitHub Actions variables as `TAURI_SIGNING_PUBLIC_KEY` (or directly into `src-tauri/tauri.conf.json` under `plugins.updater.pubkey`).
4. Push a `v*` tag; `.github/workflows/release.yml` builds, signs, packages NSIS + portable builds with `SHA256SUMS.txt`, and publishes the GitHub Release.

## License

[MIT](./LICENSE)
