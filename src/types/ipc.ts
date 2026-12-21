export type ThemeId = "cyber" | "minimal-dark" | "minimal-light";
export type AccentColor = "red" | "cyan" | "violet";
export type MotionMode = "full" | "reduced";
export type CloseBehavior = "auto" | "minimize-to-tray" | "exit";
export type AppLanguage = "system" | "zh-cn" | "en-us";

export interface AppConfig {
  realtime_monitoring: boolean;
  poll_interval_secs: number;
  stuck_threshold_secs: number;
  auto_restart_on_stuck: boolean;
  restart_cooldown_mins: number;
  max_restarts_per_window: number;
  autostart: boolean;
  close_behavior: CloseBehavior;
  theme: ThemeId;
  accent: AccentColor;
  motion: MotionMode;
  language: AppLanguage;
  ignored_profile_ids: string[];
  log_dir_override: string;
  rls_download_overrides: string[];
  auto_check_updates: boolean;
  include_prerelease: boolean;
  update_proxy: string;
  skipped_update_version: string;
}

export type HealthState =
  | { kind: "healthy" }
  | { kind: "updating"; device: string; percent: number; elapsed_secs: number }
  | { kind: "suspect_stuck"; device: string; percent: number; repeat_count: number; stuck_secs: number }
  | { kind: "guard_blocked"; device: string; percent: number; stuck_secs: number; reasons: string[] }
  | { kind: "confirmed_stuck"; device: string; percent: number; repeat_count: number; stuck_secs: number }
  | { kind: "recovering" }
  | { kind: "recovery_failed"; error: string };

export interface ParsedLogLine {
  timestamp: string;
  level: "info" | "warn" | "error" | "debug";
  component: string;
  message: string;
  raw: string;
}

export interface GuardCheckItem {
  id: string;
  passed: boolean;
  detail: string;
}

export interface ServiceInfo {
  name: string;
  display_name: string;
  status: string;
  start_type: string;
  pid: number | null;
  exists: boolean;
}

export interface ProcessBrief {
  pid: number;
  parent_pid: number;
  name: string;
  reason: string;
}

export type PackageIssueKind =
  | "healthy"
  | "missing_install_bat"
  | "incomplete_extract"
  | "corrupt_archive"
  | "ignored";

export type SignatureStatus =
  | "trusted_asus"
  | "valid_other"
  | "unsigned"
  | "invalid"
  | "not_checked";

export interface SignatureInfo {
  status: SignatureStatus;
  subject: string | null;
  detail: string | null;
}

export interface MsiMetadata {
  path: string;
  file_name: string;
  product_name: string | null;
  product_version: string | null;
  product_code: string | null;
  manufacturer: string | null;
  signature: SignatureInfo;
}

export interface PackageFinding {
  id: string;
  device_folder: string;
  category_folder: string;
  profile_id: string;
  zip_path: string | null;
  extracted_dir: string | null;
  size_bytes: number;
  modified_at: string | null;
  entries: string[];
  has_install_bat: boolean;
  has_uninstall_bat: boolean;
  msi_files: MsiMetadata[];
  issue_kind: PackageIssueKind;
  summary: string;
}

export interface CacheSyncEntry {
  section: string;
  item_type: string;
  profile_id: string;
  model: string;
  ini_local_version: string;
  ini_server_version: string;
  registry_version: string | null;
  update_pending_in_ini: boolean;
  cache_desynced: boolean;
}

export interface DiagnosticSnapshot {
  checked_at: string;
  is_elevated: boolean;
  realtime_active: boolean;
  health: HealthState;
  log_file_path: string | null;
  log_total_lines_read: number;
  rls_status_flag: string | null;
  last_update_device: string | null;
  last_update_percent: number | null;
  stuck_repeat_count: number;
  stuck_duration_secs: number;
  recent_logs: ParsedLogLine[];
  guard_checks: GuardCheckItem[];
  safe_to_restart: boolean;
  blocking_processes: ProcessBrief[];
  services: ServiceInfo[];
  packages: PackageFinding[];
  cache_sync: CacheSyncEntry[];
  reboot_status: { cbs_pending: boolean; wu_required: boolean };
  restarts_in_window: number;
  cooldown_remaining_secs: number;
}

export interface HistoryEvent {
  id: string;
  timestamp: string;
  kind: string;
  title: string;
  detail: string;
  success: boolean;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string | null;
  update_available: boolean;
  release_notes: string;
  release_url: string;
  published_at: string | null;
  signed_updater_ready: boolean;
  download_url: string | null;
  asset_name: string | null;
  is_prerelease: boolean;
  error: string | null;
}

export interface ActionResult {
  success: boolean;
  message: string;
  log_path: string | null;
}

export interface MigrateDataResult {
  success: boolean;
  old_dir: string;
  new_dir: string;
  files_migrated: number;
  bytes_migrated: number;
  message: string;
}

export interface AppInfo {
  version: string;
  repo_url: string;
  signed_updater_ready: boolean;
  exe_path: string;
  is_portable: boolean;
  data_dir: string;
  default_data_dir: string;
  config_path: string;
  history_path: string;
  logs_dir: string;
}
