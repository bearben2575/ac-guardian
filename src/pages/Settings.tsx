import { FolderOpen, RotateCcw } from "lucide-react";
import type { AccentColor, AppConfig, AppInfo, AppLanguage, CloseBehavior, MotionMode, ThemeId } from "../types/ipc";

interface Props {
  config: AppConfig;
  appInfo: AppInfo | null;
  busy: boolean;
  onChange: (next: AppConfig) => void;
  onPickDataDir: () => void;
  onResetDataDir: () => void;
  onOpenFolder: (path: string) => void;
  t: (k: string) => string;
}

const ACCENTS: { id: AccentColor; color: string; label: string }[] = [
  { id: "red", color: "#ff1f4b", label: "ROG Red" },
  { id: "cyan", color: "#00e5ff", label: "Cyber Cyan" },
  { id: "violet", color: "#a855f7", label: "Aura Violet" },
];

export function Settings({
  config,
  appInfo,
  busy,
  onChange,
  onPickDataDir,
  onResetDataDir,
  onOpenFolder,
  t,
}: Props) {
  const update = <K extends keyof AppConfig>(k: K, v: AppConfig[K]) => {
    onChange({ ...config, [k]: v });
  };
  const isCustomDataDir = Boolean(
    appInfo && appInfo.data_dir.toLowerCase() !== appInfo.default_data_dir.toLowerCase()
  );

  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">{t("set.title")}</h1>
          <p className="page-subtitle">{t("set.subtitle")}</p>
        </div>
      </div>

      {/* Watchdog & Detection */}
      <section className="card">
        <div className="card-title-row">
          <div className="card-title">{t("set.watchdogSection")}</div>
          <span className={`tag ${config.realtime_monitoring ? "ok" : "muted"}`}>
            {config.realtime_monitoring ? t("mode.realtime") : t("mode.manual")}
          </span>
        </div>

        <div className="setting-row">
          <div>
            <div className="setting-label">{t("set.realtime")}</div>
            <div className="setting-desc">{t("set.realtimeDesc")}</div>
          </div>
          <button
            className={`toggle ${config.realtime_monitoring ? "on" : ""}`}
            onClick={() => update("realtime_monitoring", !config.realtime_monitoring)}
            aria-label={t("set.realtime")}
          />
        </div>

        <div className="setting-row">
          <div>
            <div className="setting-label">{t("set.pollInterval")}</div>
            <div className="setting-desc">{t("set.pollIntervalDesc")}</div>
          </div>
          <input
            className="input"
            style={{ width: 90 }}
            type="number"
            min={5}
            max={300}
            value={config.poll_interval_secs}
            disabled={!config.realtime_monitoring}
            onChange={(e) => update("poll_interval_secs", Math.max(5, Math.min(300, Number(e.target.value) || 15)))}
          />
        </div>

        <div className="setting-row">
          <div>
            <div className="setting-label">{t("set.stuckThreshold")}</div>
            <div className="setting-desc">{t("set.stuckThresholdDesc")}</div>
          </div>
          <input
            className="input"
            style={{ width: 90 }}
            type="number"
            min={30}
            max={1800}
            value={config.stuck_threshold_secs}
            onChange={(e) => update("stuck_threshold_secs", Math.max(30, Math.min(1800, Number(e.target.value) || 120)))}
          />
        </div>

        <div className="setting-row">
          <div>
            <div className="setting-label">{t("set.autoRestart")}</div>
            <div className="setting-desc">{t("set.autoRestartDesc")}</div>
          </div>
          <button
            className={`toggle ${config.auto_restart_on_stuck ? "on" : ""}`}
            disabled={!config.realtime_monitoring}
            onClick={() => update("auto_restart_on_stuck", !config.auto_restart_on_stuck)}
          />
        </div>

        <div className="setting-row">
          <div>
            <div className="setting-label">{t("set.autostart")}</div>
            <div className="setting-desc">{t("set.autostartDesc")}</div>
          </div>
          <button
            className={`toggle ${config.autostart ? "on" : ""}`}
            onClick={() => update("autostart", !config.autostart)}
          />
        </div>

        <div className="setting-row">
          <div>
            <div className="setting-label">{t("set.closeBehavior")}</div>
          </div>
          <select
            className="select"
            value={config.close_behavior}
            onChange={(e) => update("close_behavior", e.target.value as CloseBehavior)}
          >
            <option value="auto">{t("set.closeAuto")}</option>
            <option value="minimize-to-tray">{t("set.closeTray")}</option>
            <option value="exit">{t("set.closeExit")}</option>
          </select>
        </div>
      </section>

      {/* Appearance & Themes */}
      <section className="card">
        <div className="card-title-row">
          <div className="card-title">{t("set.appearanceSection")}</div>
        </div>

        <div className="theme-grid">
          {(
            [
              { id: "cyber" as ThemeId, title: t("theme.cyber"), desc: t("theme.cyberDesc") },
              { id: "minimal-dark" as ThemeId, title: t("theme.minimalDark"), desc: t("theme.minimalDarkDesc") },
              { id: "minimal-light" as ThemeId, title: t("theme.minimalLight"), desc: t("theme.minimalLightDesc") },
            ] as const
          ).map((th) => (
            <button
              key={th.id}
              className={`theme-card ${config.theme === th.id ? "active" : ""}`}
              onClick={() => update("theme", th.id)}
            >
              <div className={`theme-swatch ${th.id}`} />
              <div style={{ fontWeight: 700, fontSize: 13 }}>{th.title}</div>
              <div style={{ fontSize: 11.5, color: "var(--text-secondary)" }}>{th.desc}</div>
            </button>
          ))}
        </div>

        <div className="setting-row" style={{ marginTop: 8 }}>
          <div className="setting-label">{t("set.accent")}</div>
          <div className="accent-dots">
            {ACCENTS.map((a) => (
              <button
                key={a.id}
                className={`accent-dot ${config.accent === a.id ? "active" : ""}`}
                style={{ background: a.color }}
                title={a.label}
                disabled={config.theme !== "cyber"}
                onClick={() => update("accent", a.id)}
              />
            ))}
          </div>
        </div>

        <div className="setting-row">
          <div className="setting-label">{t("set.motion")}</div>
          <select
            className="select"
            value={config.motion}
            onChange={(e) => update("motion", e.target.value as MotionMode)}
          >
            <option value="full">{t("set.motionFull")}</option>
            <option value="reduced">{t("set.motionReduced")}</option>
          </select>
        </div>

        <div className="setting-row">
          <div className="setting-label">{t("set.language")}</div>
          <select
            className="select"
            value={config.language}
            onChange={(e) => update("language", e.target.value as AppLanguage)}
          >
            <option value="system">{t("set.langSystem")}</option>
            <option value="zh-cn">简体中文</option>
            <option value="en-us">English</option>
          </select>
        </div>
      </section>

      {/* Updates */}
      <section className="card">
        <div className="card-title-row">
          <div className="card-title">{t("set.updatesSection")}</div>
        </div>

        <div className="setting-row">
          <div className="setting-label">{t("set.autoCheckUpdates")}</div>
          <button
            className={`toggle ${config.auto_check_updates ? "on" : ""}`}
            onClick={() => update("auto_check_updates", !config.auto_check_updates)}
          />
        </div>

        <div className="setting-row">
          <div className="setting-label">{t("set.includePre")}</div>
          <button
            className={`toggle ${config.include_prerelease ? "on" : ""}`}
            onClick={() => update("include_prerelease", !config.include_prerelease)}
          />
        </div>

        <div className="setting-row">
          <div className="setting-label">{t("set.proxy")}</div>
          <input
            className="input"
            style={{ width: 240 }}
            placeholder={t("set.proxyPlaceholder")}
            value={config.update_proxy}
            onChange={(e) => update("update_proxy", e.target.value)}
          />
        </div>
      </section>

      {/* Local Data Path */}
      <section className="card">
        <div className="card-title-row">
          <div className="card-title">{t("set.dataDirSection")}</div>
          {isCustomDataDir && <span className="tag info">Custom</span>}
        </div>

        <div className="setting-row" style={{ alignItems: "flex-start" }}>
          <div style={{ minWidth: 0, flex: 1 }}>
            <div className="setting-label">{t("set.dataDirLabel")}</div>
            <div className="setting-desc">{t("set.dataDirDesc")}</div>
            <div className="row-item-sub" style={{ marginTop: 6 }}>
              {appInfo?.data_dir ?? "--"}
            </div>
          </div>
          <div className="row-actions" style={{ marginTop: 4 }}>
            <button
              className="btn btn-sm btn-primary"
              disabled={busy || !appInfo}
              onClick={onPickDataDir}
            >
              <span>{t("set.dataDirChange")}</span>
            </button>
            {isCustomDataDir && (
              <button
                className="btn btn-sm"
                disabled={busy}
                onClick={onResetDataDir}
              >
                <RotateCcw size={12} />
                <span>{t("set.dataDirReset")}</span>
              </button>
            )}
            {appInfo && (
              <button
                className="btn btn-sm"
                onClick={() => onOpenFolder(appInfo.data_dir)}
                title={t("action.openFolder")}
              >
                <FolderOpen size={13} />
              </button>
            )}
          </div>
        </div>
      </section>
    </>
  );
}
