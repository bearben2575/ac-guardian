import { invoke } from "@tauri-apps/api/core";
import type {
  ActionResult,
  AppConfig,
  AppInfo,
  DiagnosticSnapshot,
  HistoryEvent,
  MigrateDataResult,
  UpdateCheckResult,
} from "./types/ipc";

export const api = {
  getAppInfo: () => invoke<AppInfo>("get_app_info"),
  getSnapshot: () => invoke<DiagnosticSnapshot | null>("get_snapshot"),
  runFullCheck: () => invoke<DiagnosticSnapshot>("run_full_check"),
  serviceAction: (action: "start-service" | "stop-service" | "restart-service", name: string) =>
    invoke<ActionResult>("service_action", { action, name }),
  installBrokenMsi: (msiPath: string) =>
    invoke<ActionResult>("install_broken_msi", { msiPath }),
  cleanOldPackages: (paths: string[]) =>
    invoke<ActionResult>("clean_old_packages", { paths }),
  openPathInExplorer: (path: string) => invoke<void>("open_path_in_explorer", { path }),
  exportDiagnostics: (dest: string) => invoke<ActionResult>("export_diagnostics", { dest }),
  getConfig: () => invoke<AppConfig>("get_config"),
  saveConfig: (cfg: AppConfig) => invoke<AppConfig>("save_config", { cfg }),
  migrateDataDir: (newDir: string) =>
    invoke<MigrateDataResult>("migrate_data_dir", { newDir }),
  getHistory: () => invoke<HistoryEvent[]>("get_history"),
  clearHistory: () => invoke<void>("clear_history"),
  checkAppUpdate: () => invoke<UpdateCheckResult>("check_app_update"),
  installSignedUpdate: () => invoke<ActionResult>("install_signed_update"),
};
