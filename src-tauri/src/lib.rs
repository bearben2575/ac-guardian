pub mod config;
pub mod diagnostics;
pub mod exporter;
pub mod history;
pub mod models;
pub mod monitor;
pub mod repair;
pub mod scanner;
pub mod system;
pub mod tray;
pub mod updater;

use crate::diagnostics::run_full_diagnostics;
use crate::models::{
    ActionResult, AppConfig, DiagnosticSnapshot, HealthState, HistoryEvent, HistoryEventKind,
    MigrateDataResult, PackageIssueKind, UpdateCheckResult,
};
use crate::repair::CooldownTracker;
use crate::tray::{build_tray_icon, tone_for_snapshot};
use std::sync::{Arc, Mutex};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt as AutostartExt};
use tauri_plugin_notification::NotificationExt;
use tauri::async_runtime::JoinHandle;

#[derive(serde::Serialize)]
pub struct AppInfo {
    pub version: String,
    pub repo_url: String,
    pub signed_updater_ready: bool,
    pub exe_path: String,
    pub is_portable: bool,
    pub data_dir: String,
    pub default_data_dir: String,
    pub config_path: String,
    pub history_path: String,
    pub logs_dir: String,
}

pub struct AppState {
    pub config: Arc<Mutex<AppConfig>>,
    pub last_snapshot: Arc<Mutex<Option<DiagnosticSnapshot>>>,
    pub cooldown: Arc<Mutex<CooldownTracker>>,
    pub watchdog_handle: Arc<Mutex<Option<JoinHandle<()>>>>,
    pub last_notified_stuck: Arc<Mutex<bool>>,
    pub tray_realtime_item: Arc<Mutex<Option<CheckMenuItem<tauri::Wry>>>>,
}

fn count_broken(snapshot: &DiagnosticSnapshot) -> usize {
    snapshot
        .packages
        .iter()
        .filter(|p| {
            matches!(
                p.issue_kind,
                PackageIssueKind::MissingInstallBat
                    | PackageIssueKind::IncompleteExtract
                    | PackageIssueKind::CorruptArchive
            )
        })
        .count()
}

fn update_tray_visual(app: &AppHandle, snapshot: &DiagnosticSnapshot) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let tone = tone_for_snapshot(&snapshot.health, count_broken(snapshot));
        let _ = tray.set_icon(Some(build_tray_icon(tone)));
        let mode_label = if snapshot.realtime_active {
            "Watchdog ON"
        } else {
            "Manual Mode"
        };
        let status_label = match &snapshot.health {
            HealthState::Healthy => "Healthy",
            HealthState::Updating { .. } => "Updating",
            HealthState::SuspectStuck { .. } => "Suspect Stuck",
            HealthState::GuardBlocked { .. } => "Guard Blocked",
            HealthState::ConfirmedStuck { .. } => "STUCK (99%)",
            HealthState::Recovering => "Recovering",
            HealthState::RecoveryFailed { .. } => "Recovery Failed",
        };
        let _ = tray.set_tooltip(Some(format!("AC Guardian · {status_label} ({mode_label})")));
    }
}

fn run_check_and_broadcast(app: &AppHandle, state: &AppState, from_watchdog: bool) -> DiagnosticSnapshot {
    let cfg = state.config.lock().unwrap().clone();
    let realtime_active = state.watchdog_handle.lock().unwrap().is_some();
    let snapshot = {
        let mut cd = state.cooldown.lock().unwrap();
        run_full_diagnostics(&cfg, realtime_active, &mut cd)
    };

    *state.last_snapshot.lock().unwrap() = Some(snapshot.clone());
    update_tray_visual(app, &snapshot);
    let _ = app.emit("diagnostics-updated", &snapshot);

    if let HealthState::ConfirmedStuck {
        device,
        percent,
        stuck_secs,
        ..
    } = &snapshot.health
    {
        let should_notify = {
            let mut flag = state.last_notified_stuck.lock().unwrap();
            if !*flag {
                *flag = true;
                true
            } else {
                false
            }
        };

        if should_notify {
            let _ = history::append_event(
                HistoryEventKind::StuckDetected,
                format!("Stuck detected: {device}"),
                format!("Frozen at {percent}% for {stuck_secs}s with no active installer."),
                false,
            );
            let _ = app
                .notification()
                .builder()
                .title("AC Guardian")
                .body(format!(
                    "Armoury Crate update stuck at {percent}% ({device}, {stuck_secs}s)"
                ))
                .show();
        }

        if from_watchdog && cfg.auto_restart_on_stuck && snapshot.safe_to_restart {
            let (allowed, _rem) = state
                .cooldown
                .lock()
                .unwrap()
                .can_auto_restart(cfg.restart_cooldown_mins, cfg.max_restarts_per_window);
            if allowed && snapshot.is_elevated {
                state.cooldown.lock().unwrap().record_restart();
                let res = repair::execute_service_action("restart-service", "ROG Live Service");
                let _ = history::append_event(
                    HistoryEventKind::AutoRestart,
                    "Auto-restarted ROG Live Service",
                    res.message.clone(),
                    res.success,
                );
                if res.success {
                    *state.last_notified_stuck.lock().unwrap() = false;
                    let _ = app
                        .notification()
                        .builder()
                        .title("AC Guardian")
                        .body("Auto-restarted ROG Live Service to unlock Armoury Crate.")
                        .show();
                }
            }
        }
    } else if matches!(snapshot.health, HealthState::Healthy) {
        *state.last_notified_stuck.lock().unwrap() = false;
    }

    snapshot
}

/// Hot-starts or hot-stops the background watchdog loop cleanly with zero task leaks.
pub fn apply_watchdog_mode(app: &AppHandle, state: &AppState, enable: bool) {
    let mut handle_guard = state.watchdog_handle.lock().unwrap();
    if let Some(old) = handle_guard.take() {
        old.abort();
    }

    if let Some(item) = state.tray_realtime_item.lock().unwrap().as_ref() {
        let _ = item.set_checked(enable);
    }

    if enable {
        let app_clone = app.clone();
        let cfg_arc = Arc::clone(&state.config);
        let handle = tauri::async_runtime::spawn(async move {
            loop {
                let interval_secs = {
                    let c = cfg_arc.lock().unwrap();
                    c.poll_interval_secs.clamp(5, 300)
                };
                {
                    let st = app_clone.state::<AppState>();
                    let _ = run_check_and_broadcast(&app_clone, &st, true);
                }
                tokio::time::sleep(std::time::Duration::from_secs(interval_secs)).await;
            }
        });
        *handle_guard = Some(handle);
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

#[tauri::command]
fn get_app_info(app: AppHandle) -> AppInfo {
    let pubkey = read_updater_pubkey(&app);
    let data_dir = config::app_data_dir();
    let exe_path = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    AppInfo {
        version: app.package_info().version.to_string(),
        repo_url: format!("https://github.com/{}/{}", updater::REPO_OWNER, updater::REPO_NAME),
        signed_updater_ready: updater::has_signed_updater_pubkey(&pubkey),
        exe_path,
        is_portable: updater::is_portable_mode(),
        data_dir: data_dir.display().to_string(),
        default_data_dir: config::default_app_data_dir().display().to_string(),
        config_path: config::config_path().display().to_string(),
        history_path: history::history_path().display().to_string(),
        logs_dir: data_dir.join("logs").display().to_string(),
    }
}

#[tauri::command]
async fn migrate_data_dir(new_dir: String) -> Result<MigrateDataResult, String> {
    let target = new_dir.clone();
    let res = tokio::task::spawn_blocking(move || config::migrate_data_dir(&target))
        .await
        .map_err(|e| format!("Migration task failed: {e}"))??;
    let _ = history::append_event(
        HistoryEventKind::ServiceAction,
        "Migrated local data directory",
        res.message.clone(),
        res.success,
    );
    Ok(res)
}

fn read_updater_pubkey(app: &AppHandle) -> String {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|v| v.get("pubkey"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> Option<DiagnosticSnapshot> {
    state.last_snapshot.lock().unwrap().clone()
}

#[tauri::command]
async fn run_full_check(app: AppHandle, state: State<'_, AppState>) -> Result<DiagnosticSnapshot, String> {
    let app_clone = app.clone();
    let cfg = state.config.lock().unwrap().clone();
    let realtime_active = state.watchdog_handle.lock().unwrap().is_some();
    let cooldown = Arc::clone(&state.cooldown);
    let last_snap = Arc::clone(&state.last_snapshot);

    let snap = tokio::task::spawn_blocking(move || {
        let mut cd = cooldown.lock().unwrap();
        let s = run_full_diagnostics(&cfg, realtime_active, &mut cd);
        *last_snap.lock().unwrap() = Some(s.clone());
        s
    })
    .await
    .map_err(|e| format!("Diagnostic task failed: {e}"))?;

    update_tray_visual(&app_clone, &snap);
    let _ = app_clone.emit("diagnostics-updated", &snap);
    Ok(snap)
}

#[tauri::command]
async fn service_action(
    app: AppHandle,
    state: State<'_, AppState>,
    action: String,
    name: String,
) -> Result<ActionResult, String> {
    let action_c = action.clone();
    let name_c = name.clone();
    let res = tokio::task::spawn_blocking(move || repair::execute_service_action(&action_c, &name_c))
        .await
        .map_err(|e| format!("Service task failed: {e}"))?;

    let kind = if action == "restart-service" {
        HistoryEventKind::ManualRestart
    } else {
        HistoryEventKind::ServiceAction
    };
    let _ = history::append_event(kind, format!("{action}: {name}"), res.message.clone(), res.success);
    if res.success && action == "restart-service" {
        state.cooldown.lock().unwrap().record_restart();
        *state.last_notified_stuck.lock().unwrap() = false;
    }

    let _ = run_full_check(app, state).await;
    Ok(res)
}

#[tauri::command]
async fn install_broken_msi(
    app: AppHandle,
    state: State<'_, AppState>,
    msi_path: String,
) -> Result<ActionResult, String> {
    let extra = state.config.lock().unwrap().rls_download_overrides.clone();
    let path_c = msi_path.clone();
    let res = tokio::task::spawn_blocking(move || repair::execute_safe_msi_install(&path_c, &extra))
        .await
        .map_err(|e| format!("Install task failed: {e}"))?;

    let _ = history::append_event(
        HistoryEventKind::MsiInstall,
        format!("Installed MSI: {}", std::path::Path::new(&msi_path).file_name().and_then(|s| s.to_str()).unwrap_or(&msi_path)),
        res.message.clone(),
        res.success,
    );
    let _ = run_full_check(app, state).await;
    Ok(res)
}

#[tauri::command]
async fn clean_old_packages(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<ActionResult, String> {
    let extra = state.config.lock().unwrap().rls_download_overrides.clone();
    let res = tokio::task::spawn_blocking(move || repair::clean_package_paths(&paths, &extra))
        .await
        .map_err(|e| format!("Cleanup task failed: {e}"))?;

    let _ = history::append_event(HistoryEventKind::CacheClean, "Cleaned cached packages", res.message.clone(), res.success);
    let _ = run_full_check(app, state).await;
    Ok(res)
}

#[tauri::command]
fn open_path_in_explorer(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        let p = std::path::Path::new(&path);
        if !p.exists() {
            return Err(format!("Path does not exist: {path}"));
        }
        let mut cmd = std::process::Command::new("explorer.exe");
        if p.is_file() {
            cmd.arg(format!("/select,{}", p.display()));
        } else {
            cmd.arg(p);
        }
        cmd.spawn().map_err(|e| format!("Failed to open Explorer: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("Windows only".into())
    }
}

#[tauri::command]
async fn export_diagnostics(
    app: AppHandle,
    state: State<'_, AppState>,
    dest: String,
) -> Result<ActionResult, String> {
    let existing = state.last_snapshot.lock().unwrap().clone();
    let snap = match existing {
        Some(s) => s,
        None => run_full_check(app, state).await?,
    };
    let dest_path = std::path::PathBuf::from(&dest);
    let res = tokio::task::spawn_blocking(move || exporter::export_diagnostic_bundle(&snap, &dest_path))
        .await
        .map_err(|e| format!("Export task failed: {e}"))?;

    match res {
        Ok(p) => {
            let _ = history::append_event(HistoryEventKind::Export, "Exported sanitized diagnostics", p.clone(), true);
            Ok(ActionResult {
                success: true,
                message: format!("Exported to {p}"),
                log_path: Some(p),
            })
        }
        Err(e) => Ok(ActionResult {
            success: false,
            message: e,
            log_path: None,
        }),
    }
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
fn save_config(app: AppHandle, state: State<'_, AppState>, cfg: AppConfig) -> Result<AppConfig, String> {
    config::save_config(&cfg)?;

    let prev_realtime = state.config.lock().unwrap().realtime_monitoring;
    let prev_autostart = state.config.lock().unwrap().autostart;
    *state.config.lock().unwrap() = cfg.clone();

    if cfg.autostart != prev_autostart {
        let mgr = app.autolaunch();
        let _ = if cfg.autostart {
            mgr.enable()
        } else {
            mgr.disable()
        };
    }

    if cfg.realtime_monitoring != prev_realtime {
        apply_watchdog_mode(&app, &state, cfg.realtime_monitoring);
    }

    // Update snapshot realtime_active flag immediately for UI feedback.
    if let Some(snap) = state.last_snapshot.lock().unwrap().as_mut() {
        snap.realtime_active = state.watchdog_handle.lock().unwrap().is_some();
        update_tray_visual(&app, snap);
        let _ = app.emit("diagnostics-updated", snap.clone());
    }

    Ok(cfg)
}

#[tauri::command]
fn get_history() -> Vec<HistoryEvent> {
    history::load_history()
}

#[tauri::command]
fn clear_history() -> Result<(), String> {
    history::clear_history()
}

#[tauri::command]
async fn check_app_update(app: AppHandle, state: State<'_, AppState>) -> Result<UpdateCheckResult, String> {
    let cfg = state.config.lock().unwrap().clone();
    let current = app.package_info().version.to_string();
    let signed_ready = updater::has_signed_updater_pubkey(&read_updater_pubkey(&app));
    let is_portable = updater::is_portable_mode();
    Ok(updater::check_github_release(&current, &cfg, signed_ready, is_portable).await)
}

#[tauri::command]
async fn install_signed_update(app: AppHandle, state: State<'_, AppState>) -> Result<ActionResult, String> {
    use tauri_plugin_updater::UpdaterExt;
    let pubkey = read_updater_pubkey(&app);
    if !updater::has_signed_updater_pubkey(&pubkey) {
        return Ok(ActionResult {
            success: false,
            message: "Signed updater public key is not configured in this build. Please download the installer from GitHub Releases.".to_string(),
            log_path: None,
        });
    }

    // Portable builds self-update in place via signed `windows-x86_64-portable` entry in latest.json.
    if updater::is_portable_mode() {
        let cfg = state.config.lock().unwrap().clone();
        let current = app.package_info().version.to_string();
        return match updater::download_verify_and_replace_portable(&app, &cfg, &pubkey, &current).await {
            Ok(msg) => Ok(ActionResult {
                success: true,
                message: msg,
                log_path: None,
            }),
            Err(err) => Ok(ActionResult {
                success: false,
                message: err,
                log_path: None,
            }),
        };
    }

    let proxy_str = state.config.lock().unwrap().update_proxy.trim().to_string();
    let mut builder = app.updater_builder();
    if !proxy_str.is_empty() {
        let proxy_url = tauri::Url::parse(&proxy_str)
            .map_err(|e| format!("Invalid update proxy URL: {e}"))?;
        builder = builder.proxy(proxy_url);
    }

    let updater_inst = builder.build().map_err(|e| format!("Updater init failed: {e}"))?;
    let update = updater_inst
        .check()
        .await
        .map_err(|e| format!("Update check failed: {e}"))?;

    if let Some(u) = update {
        let app_ev = app.clone();
        let mut downloaded = 0usize;
        u.download_and_install(
            move |chunk, total| {
                downloaded += chunk;
                let _ = app_ev.emit(
                    "update-progress",
                    serde_json::json!({ "downloaded": downloaded, "total": total }),
                );
            },
            || {},
        )
        .await
        .map_err(|e| format!("Update install failed: {e}"))?;

        app.restart();
    } else {
        Ok(ActionResult {
            success: true,
            message: "Already on latest version".to_string(),
            log_path: None,
        })
    }
}

pub fn run() {
    let initial_cfg = config::load_config();
    let state = AppState {
        config: Arc::new(Mutex::new(initial_cfg.clone())),
        last_snapshot: Arc::new(Mutex::new(None)),
        cooldown: Arc::new(Mutex::new(CooldownTracker::default())),
        watchdog_handle: Arc::new(Mutex::new(None)),
        last_notified_stuck: Arc::new(Mutex::new(false)),
        tray_realtime_item: Arc::new(Mutex::new(None)),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(state)
        .setup(|app| {
            updater::cleanup_old_portable_artifacts();
            let show_i = MenuItem::with_id(app, "show", "打开面板 / Open", true, None::<&str>)?;
            let check_i = MenuItem::with_id(app, "check", "立即体检 / Check Now", true, None::<&str>)?;
            let restart_rls_i = MenuItem::with_id(app, "restart-rls", "重启 ROG Live Service", true, None::<&str>)?;
            let rt_initial = app.state::<AppState>().config.lock().unwrap().realtime_monitoring;
            let rt_i = CheckMenuItem::with_id(
                app,
                "toggle-realtime",
                "实时检测 / Realtime Watchdog",
                true,
                rt_initial,
                None::<&str>,
            )?;
            let quit_i = MenuItem::with_id(app, "quit", "退出 / Exit", true, None::<&str>)?;
            let sep1 = PredefinedMenuItem::separator(app)?;
            let sep2 = PredefinedMenuItem::separator(app)?;

            *app.state::<AppState>().tray_realtime_item.lock().unwrap() = Some(rt_i.clone());

            let menu = Menu::with_items(
                app,
                &[&show_i, &check_i, &sep1, &restart_rls_i, &rt_i, &sep2, &quit_i],
            )?;

            TrayIconBuilder::with_id("main-tray")
                .icon(build_tray_icon(tray::TrayTone::Healthy))
                .tooltip("AC Guardian · Manual Mode")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main_window(app),
                    "check" => {
                        let app_c = app.clone();
                        tauri::async_runtime::spawn_blocking(move || {
                            let st = app_c.state::<AppState>();
                            let _ = run_check_and_broadcast(&app_c, &st, false);
                        });
                    }
                    "restart-rls" => {
                        let app_c = app.clone();
                        tauri::async_runtime::spawn_blocking(move || {
                            let res = repair::execute_service_action("restart-service", "ROG Live Service");
                            let _ = history::append_event(
                                HistoryEventKind::ManualRestart,
                                "Tray restart: ROG Live Service",
                                res.message.clone(),
                                res.success,
                            );
                            let st = app_c.state::<AppState>();
                            let _ = run_check_and_broadcast(&app_c, &st, false);
                        });
                    }
                    "toggle-realtime" => {
                        let st = app.state::<AppState>();
                        let next = {
                            let mut c = st.config.lock().unwrap();
                            c.realtime_monitoring = !c.realtime_monitoring;
                            let _ = config::save_config(&c);
                            c.realtime_monitoring
                        };
                        apply_watchdog_mode(app, &st, next);
                        let _ = run_check_and_broadcast(app, &st, false);
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // Start watchdog ONLY if user explicitly enabled realtime monitoring in config.
            if rt_initial {
                let st = app.state::<AppState>();
                apply_watchdog_mode(app.handle(), &st, true);
            }

            // Respect --minimized flag when launched via autostart.
            let args: Vec<String> = std::env::args().collect();
            if args.iter().any(|a| a == "--minimized") {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.hide();
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                let st = app.state::<AppState>();
                let cfg = st.config.lock().unwrap().clone();
                let should_hide = match cfg.close_behavior {
                    models::CloseBehavior::MinimizeToTray => true,
                    models::CloseBehavior::Exit => false,
                    models::CloseBehavior::Auto => cfg.realtime_monitoring,
                };
                if should_hide {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            get_snapshot,
            run_full_check,
            service_action,
            install_broken_msi,
            clean_old_packages,
            open_path_in_explorer,
            export_diagnostics,
            get_config,
            save_config,
            migrate_data_dir,
            get_history,
            clear_history,
            check_app_update,
            install_signed_update,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AC Guardian");
}
