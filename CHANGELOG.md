# Changelog

All notable changes to this project will be documented in this file.

## [0.1.4] - 2026-12-21

### Added
- **In-place signed self-update for portable builds**: `package.ps1` signs `ac-guardian-<version>-windows-x64-portable.exe` (`--app-version`) with the Ed25519 key and `release.yml` publishes a `windows-x86_64-portable` entry inside `latest.json`.
- **Automatic portable vs installed detection**: detects portable mode when `uninstall.exe` is absent next to the running binary; portable builds download the signed `portable.exe`, verify the Ed25519 signature and embedded `version:` trusted comment (`minisign-verify`), atomically replace the current executable (with `.old` backup + rollback), release the single-instance lock, and relaunch cleanly. Leftover `.old` / `.tmp` files are removed on startup.
- **Executable path & mode badge**: About page now displays the active run mode (`Portable` / `Installed`) and full executable path, and manual download links prefer the matching asset (`portable.exe` vs `setup.exe`).

## [0.1.3] - 2026-12-20

### Added
- **Bilingual release notes**: added `CHANGELOG_CN.md` and updated the Release workflow to publish language-tagged EN + ZH-CN release notes. The app automatically displays Chinese notes in `zh-CN` mode and English notes in `en-US` mode (in both the About page and the top-right update toast).

### Changed
- Falls back gracefully to the full release notes text for older releases without language markers.

## [0.1.2] - 2026-12-20

### Added
- **Top-right update notification toast**: when a newer unskipped version is detected (outside the About page), a theme-aware floating toast slides in below the titlebar with the version number, release notes preview line, **View Update**, **Skip Version**, and dismiss buttons (respects reduced motion).

### Changed
- **Faster GitHub Release workflow**: switched `release.yml` to `./scripts/package.ps1 -SkipTests` to avoid compiling all crates twice (debug + release); `ci.yml` continues running `npm run build`, `cargo test --lib`, and `clippy` on every push and PR.

### Fixed
- Guarded `createUpdaterArtifacts` in `release.yml` against empty `plugins.updater.pubkey` values.
- Tightened startup update check to surface `updateResult` only when `update_available` is true and not skipped.

## [0.1.1] - 2026-12-20

### Added
- **Customizable local data directory with safe migration**: change where `config.json`, `history.json`, and `logs/` are stored in **Settings → Local Data Directory**. Copies and size-verifies all existing data before atomically updating the bootstrap pointer (`%APPDATA%\ac-guardian\data_dir.txt`) and cleaning up old files (supports cross-drive moves and reset to default).
- **Automated `latest.json` generation** in GitHub Release workflow (`.github/workflows/release.yml`) aligned with renamed `.sig` files (`ac-guardian-<version>-windows-x64-setup.exe.sig`).
- **Embedded Ed25519 updater public key** in `tauri.conf.json` to enable signed in-app auto-updates once `TAURI_SIGNING_PRIVATE_KEY` is configured in GitHub Secrets.

### Fixed
- Passed the user-configured `update_proxy` into `app.updater_builder()` during signed in-app update downloads (previously only the GitHub API check honored the proxy).
- Clarified pre-release update handling in the About page (signed in-app install is shown only for stable releases served via `latest.json`).

## [0.1.0] - 2026-12-20

### Added
- Initial open-source release of **AC Guardian** (Rust + Tauri v2 + React 18 + TypeScript).
- Manual-by-default diagnostics for `ROG Live Service` logs with hot-toggleable real-time Watchdog monitoring in Settings.
- Safety guard checks (`msiexec.exe`, RLS child processes, `RLSDownload` processes, firmware flash hints, restart cooldown tracker).
- Non-extracting `RLSDownload` `.zip` / `Temp\` broken-package scanner (`missing_install_bat`, `incomplete_extract`, `corrupt_archive`).
- Read-only MSI metadata reader (`MsiOpenDatabaseW`) and Windows `WinVerifyTrust` Authenticode signature verification (`TrustedAsus`).
- `deviceinfo.ini` vs Windows Registry cache drift detection.
- On-demand UAC elevation (`--elevated-action`) for service control and safe MSI installation.
- Dynamic 32x32 RGBA status tray icon, desktop notifications, and smart window close behavior.
- Privacy-sanitized diagnostic bundle export (`.zip` with `report.md` and `snapshot.json`).
- Three-preset theme system: **ROG Cyber** (frosted glass chamfered HUD, 3D perspective scrolling grid, diagonal speed slashes, dual-tone breathing aurora orbs, flowing titlebar neon strip, Red / Cyan / Violet accents, and dynamic motion toggle), **Minimal Dark**, and **Minimal Light**.
- Bilingual UI (`zh-CN` / `en-US`).
- GitHub Releases update checker with optional proxy support, pre-release toggle, and `tauri-plugin-updater` Ed25519 signed auto-update wiring.
- GitHub Actions CI (`ci.yml`), automated Release pipeline (`release.yml`), issue templates (including broken ASUS package reporting), and `scripts/package.ps1` (auto-loading MSVC `vcvars64.bat` and closing running `ac-guardian*` instances).

### Fixed
- Prevented vertical flexbox card shrinking and clipping inside `.main-content` so all diagnostic, package, and settings pages scroll cleanly.
- Synced the `ROG Cyber` theme preview swatch dynamically with the selected neon accent color.
- Removed scanline overlay and sweeping beam from `ROG Cyber` for a cleaner, sharper HUD look.
