// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(exit_code) = ac_guardian_lib::repair::handle_elevated_cli(&args) {
        std::process::exit(exit_code);
    }

    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    ac_guardian_lib::run();
}
