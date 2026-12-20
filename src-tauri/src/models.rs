use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeId {
    Cyber,
    MinimalDark,
    MinimalLight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccentColor {
    Red,
    Cyan,
    Violet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MotionMode {
    Full,
    Reduced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CloseBehavior {
    Auto,
    MinimizeToTray,
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppLanguage {
    System,
    ZhCn,
    EnUs,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Default false (manual check only). Users can opt into background watchdog in Settings.
    pub realtime_monitoring: bool,
    /// Log polling interval in seconds when realtime monitoring is enabled.
    pub poll_interval_secs: u64,
    /// Consecutive seconds stuck at >=99% (or frozen percentage) before marking ConfirmedStuck.
    pub stuck_threshold_secs: u64,
    /// Whether realtime watchdog should attempt automatic service restart (requires elevation).
    pub auto_restart_on_stuck: bool,
    /// Cooldown window in minutes for automatic restart loop protection.
    pub restart_cooldown_mins: u64,
    /// Max auto-restarts allowed within the cooldown window.
    pub max_restarts_per_window: u32,
    /// Start minimized/autostart with OS.
    pub autostart: bool,
    /// Window close behavior: Auto (exit in manual mode, tray in realtime mode).
    pub close_behavior: CloseBehavior,
    /// UI theme preset.
    pub theme: ThemeId,
    /// Cyber theme accent color.
    pub accent: AccentColor,
    /// Animation / glow intensity.
    pub motion: MotionMode,
    /// UI language preference.
    pub language: AppLanguage,
    /// Ignored profile IDs (user chose to hide warnings for these packages).
    pub ignored_profile_ids: Vec<String>,
    /// Custom ROG Live Service log directory override (empty = default).
    pub log_dir_override: String,
    /// Custom RLSDownload directories override (empty = defaults).
    pub rls_download_overrides: Vec<String>,
    /// Check GitHub Releases automatically once on launch (non-blocking).
    pub auto_check_updates: bool,
    /// Receive pre-release builds when checking GitHub API.
    pub include_prerelease: bool,
    /// Optional HTTP/SOCKS proxy URL for update checks (empty = system/direct).
    pub update_proxy: String,
    /// Version tag user explicitly skipped.
    pub skipped_update_version: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            realtime_monitoring: false,
            poll_interval_secs: 15,
            stuck_threshold_secs: 120,
            auto_restart_on_stuck: false,
            restart_cooldown_mins: 15,
            max_restarts_per_window: 2,
            autostart: false,
            close_behavior: CloseBehavior::Auto,
            theme: ThemeId::Cyber,
            accent: AccentColor::Red,
            motion: MotionMode::Full,
            language: AppLanguage::System,
            ignored_profile_ids: Vec::new(),
            log_dir_override: String::new(),
            rls_download_overrides: Vec::new(),
            auto_check_updates: false,
            include_prerelease: false,
            update_proxy: String::new(),
            skipped_update_version: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HealthState {
    Healthy,
    Updating {
        device: String,
        percent: u8,
        elapsed_secs: u64,
    },
    SuspectStuck {
        device: String,
        percent: u8,
        repeat_count: u32,
        stuck_secs: u64,
    },
    GuardBlocked {
        device: String,
        percent: u8,
        stuck_secs: u64,
        reasons: Vec<String>,
    },
    ConfirmedStuck {
        device: String,
        percent: u8,
        repeat_count: u32,
        stuck_secs: u64,
    },
    Recovering,
    RecoveryFailed {
        error: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Info,
    Warn,
    Error,
    Debug,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedLogLine {
    pub timestamp: String,
    pub level: LogLevel,
    pub component: String,
    pub message: String,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardCheckItem {
    pub id: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInfo {
    pub name: String,
    pub display_name: String,
    pub status: String,
    pub start_type: String,
    pub pid: Option<u32>,
    pub exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessBrief {
    pub pid: u32,
    pub parent_pid: u32,
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackageIssueKind {
    Healthy,
    MissingInstallBat,
    IncompleteExtract,
    CorruptArchive,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureStatus {
    TrustedAsus,
    ValidOther,
    Unsigned,
    Invalid,
    NotChecked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureInfo {
    pub status: SignatureStatus,
    pub subject: Option<String>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MsiMetadata {
    pub path: String,
    pub file_name: String,
    pub product_name: Option<String>,
    pub product_version: Option<String>,
    pub product_code: Option<String>,
    pub manufacturer: Option<String>,
    pub signature: SignatureInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageFinding {
    pub id: String,
    pub device_folder: String,
    pub category_folder: String,
    pub profile_id: String,
    pub zip_path: Option<String>,
    pub extracted_dir: Option<String>,
    pub size_bytes: u64,
    pub modified_at: Option<String>,
    pub entries: Vec<String>,
    pub has_install_bat: bool,
    pub has_uninstall_bat: bool,
    pub msi_files: Vec<MsiMetadata>,
    pub issue_kind: PackageIssueKind,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheSyncEntry {
    pub section: String,
    pub item_type: String,
    pub profile_id: String,
    pub model: String,
    pub ini_local_version: String,
    pub ini_server_version: String,
    pub registry_version: Option<String>,
    pub update_pending_in_ini: bool,
    pub cache_desynced: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebootStatus {
    pub cbs_pending: bool,
    pub wu_required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticSnapshot {
    pub checked_at: DateTime<Local>,
    pub is_elevated: bool,
    pub realtime_active: bool,
    pub health: HealthState,
    pub log_file_path: Option<String>,
    pub log_total_lines_read: usize,
    pub rls_status_flag: Option<String>,
    pub last_update_device: Option<String>,
    pub last_update_percent: Option<u8>,
    pub stuck_repeat_count: u32,
    pub stuck_duration_secs: u64,
    pub recent_logs: Vec<ParsedLogLine>,
    pub guard_checks: Vec<GuardCheckItem>,
    pub safe_to_restart: bool,
    pub blocking_processes: Vec<ProcessBrief>,
    pub services: Vec<ServiceInfo>,
    pub packages: Vec<PackageFinding>,
    pub cache_sync: Vec<CacheSyncEntry>,
    pub reboot_status: RebootStatus,
    pub restarts_in_window: u32,
    pub cooldown_remaining_secs: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryEventKind {
    Check,
    StuckDetected,
    AutoRestart,
    ManualRestart,
    ServiceAction,
    MsiInstall,
    CacheClean,
    Export,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEvent {
    pub id: String,
    pub timestamp: DateTime<Local>,
    pub kind: HistoryEventKind,
    pub title: String,
    pub detail: String,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_notes: String,
    pub release_url: String,
    pub published_at: Option<String>,
    pub signed_updater_ready: bool,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub is_prerelease: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub success: bool,
    pub message: String,
    pub log_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrateDataResult {
    pub success: bool,
    pub old_dir: String,
    pub new_dir: String,
    pub files_migrated: usize,
    pub bytes_migrated: u64,
    pub message: String,
}
