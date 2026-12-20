# Contributing

Thank you for contributing to **AC Guardian**!

## Reporting Broken ASUS Packages
If you discover a newly broken package in `RLSDownload` (for example missing `install.bat`), please export a **sanitized diagnostic bundle** inside the app and use the **Broken ASUS Package** issue template.

## Development Workflow
1. Fork and create a feature branch.
2. Run frontend type-check & build: `npm run build`.
3. Run Rust unit tests & lints: `cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings`.
4. Submit a pull request with clear context and screenshots if UI changed.
