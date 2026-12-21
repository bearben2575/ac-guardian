import { CheckCircle2, Download, ExternalLink, RefreshCw, ShieldCheck } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { extractReleaseNotesForLang } from "../i18n";
import type { AppInfo, UpdateCheckResult } from "../types/ipc";

interface Props {
  appInfo: AppInfo | null;
  lang: "zh-cn" | "en-us";
  updateResult: UpdateCheckResult | null;
  checkingUpdate: boolean;
  installingUpdate: boolean;
  updateProgress: { downloaded: number; total?: number } | null;
  onCheckUpdate: () => void;
  onInstallSignedUpdate: () => void;
  onSkipVersion: (ver: string) => void;
  t: (k: string) => string;
}

export function About({
  appInfo,
  lang,
  updateResult,
  checkingUpdate,
  installingUpdate,
  updateProgress,
  onCheckUpdate,
  onInstallSignedUpdate,
  onSkipVersion,
  t,
}: Props) {
  const localizedNotes = updateResult
    ? extractReleaseNotesForLang(updateResult.release_notes, lang)
    : "";
  const pct =
    updateProgress && updateProgress.total
      ? Math.round((updateProgress.downloaded / updateProgress.total) * 100)
      : null;

  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">{t("about.title")}</h1>
          <p className="page-subtitle">{t("about.subtitle")}</p>
        </div>
        <button className="btn btn-primary" onClick={onCheckUpdate} disabled={checkingUpdate || installingUpdate}>
          <RefreshCw size={14} className={checkingUpdate ? "spin" : ""} />
          <span>{t("action.checkUpdate")}</span>
        </button>
      </div>

      <section className="card">
        <div className="row-item" style={{ padding: 0, background: "transparent", border: "none" }}>
          <div className="row-item-main">
            <div className="row-item-title">
              <ShieldCheck size={18} color="var(--accent)" />
              <span>AC Guardian</span>
              <span className="tag info">v{appInfo?.version ?? "0.1.4"}</span>
              <span className="tag muted">
                {appInfo?.is_portable ? t("about.modePortable") : t("about.modeInstalled")}
              </span>
              <span className="tag muted">MIT</span>
            </div>
            <div className="row-item-sub" style={{ marginTop: 6 }}>
              {appInfo?.repo_url ?? "https://github.com/bearben2575/ac-guardian"}
            </div>
          </div>
          {appInfo?.repo_url && (
            <button className="btn btn-sm" onClick={() => openUrl(appInfo.repo_url)}>
              <ExternalLink size={12} />
              <span>GitHub</span>
            </button>
          )}
        </div>
      </section>

      {updateResult && (
        <section className="card">
          <div className="card-title-row">
            <div className="card-title">
              {updateResult.update_available ? (
                <Download size={15} color="var(--accent)" />
              ) : (
                <CheckCircle2 size={15} color="var(--status-ok)" />
              )}
              <span>
                {updateResult.error
                  ? "Update Check Error"
                  : updateResult.update_available
                  ? `${t("about.newVersion")}: v${updateResult.latest_version}`
                  : t("about.upToDate")}
              </span>
            </div>
            {updateResult.is_prerelease && <span className="tag warn">Pre-release</span>}
          </div>

          {updateResult.error ? (
            <div className="row-item-sub" style={{ color: "var(--status-err)" }}>
              {updateResult.error}
            </div>
          ) : (
            <>
              {!updateResult.signed_updater_ready && (
                <div className="row-item-sub" style={{ marginBottom: 8, color: "var(--status-warn)" }}>
                  {t("about.unsignedHint")}
                </div>
              )}

              {updateResult.update_available && updateResult.is_prerelease && (
                <div className="row-item-sub" style={{ marginBottom: 8, color: "var(--status-warn)" }}>
                  {t("about.prereleaseHint")}
                </div>
              )}

              {updateResult.update_available && updateResult.signed_updater_ready && !updateResult.is_prerelease && appInfo?.is_portable && (
                <div className="row-item-sub" style={{ marginBottom: 8, color: "var(--status-info)" }}>
                  {t("about.portableUpdateHint")}
                </div>
              )}

              {localizedNotes && (
                <pre className="pre-notes">{localizedNotes}</pre>
              )}

              {installingUpdate && (
                <div className="row-item-sub" style={{ marginTop: 8 }}>
                  Downloading… {pct != null ? `${pct}%` : ""}
                </div>
              )}

              <div className="hero-actions">
                {updateResult.update_available && updateResult.signed_updater_ready && !updateResult.is_prerelease && (
                  <button
                    className="btn btn-primary"
                    disabled={installingUpdate}
                    onClick={onInstallSignedUpdate}
                  >
                    <Download size={14} />
                    <span>{t("action.installUpdate")}</span>
                  </button>
                )}
                <button
                  className="btn"
                  onClick={() => openUrl(updateResult.download_url ?? updateResult.release_url)}
                >
                  <ExternalLink size={14} />
                  <span>{t("action.openRelease")}</span>
                </button>
                {updateResult.update_available && updateResult.latest_version && (
                  <button
                    className="btn"
                    onClick={() => onSkipVersion(updateResult.latest_version!)}
                  >
                    <span>{t("action.skipVersion")}</span>
                  </button>
                )}
              </div>
            </>
          )}
        </section>
      )}

      {appInfo && (
        <section className="card">
          <div className="card-title-row">
            <div className="card-title">{t("about.paths")}</div>
          </div>
          <div className="stack">
            <div className="row-item-sub">Executable: {appInfo.exe_path}</div>
            <div className="row-item-sub">Data Dir: {appInfo.data_dir}</div>
            <div className="row-item-sub">Config: {appInfo.config_path}</div>
            <div className="row-item-sub">History: {appInfo.history_path}</div>
            <div className="row-item-sub">Logs: {appInfo.logs_dir}</div>
          </div>
        </section>
      )}
    </>
  );
}
