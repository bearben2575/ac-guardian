import { useCallback, useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { AlertCircle, CheckCircle2, Download, X } from "lucide-react";
import { api } from "./api";
import { createTranslator, extractReleaseNotesForLang, resolveLang } from "./i18n";
import { CyberBackdrop } from "./components/CyberBackdrop";
import { TitleBar } from "./components/TitleBar";
import { Sidebar, type NavTab } from "./components/Sidebar";
import { Dashboard } from "./pages/Dashboard";
import { HealthCheck } from "./pages/HealthCheck";
import { Packages } from "./pages/Packages";
import { Services } from "./pages/Services";
import { History } from "./pages/History";
import { Settings } from "./pages/Settings";
import { About } from "./pages/About";
import type {
  AppConfig,
  AppInfo,
  DiagnosticSnapshot,
  HistoryEvent,
  ThemeId,
  UpdateCheckResult,
} from "./types/ipc";

type ConfirmModal =
  | { kind: "restart-rls" }
  | { kind: "install-msi"; path: string; title: string }
  | { kind: "migrate-data"; newDir: string }
  | null;

const THEME_ORDER: ThemeId[] = ["cyber", "minimal-dark", "minimal-light"];

export default function App() {
  const [tab, setTab] = useState<NavTab>("dashboard");
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [snapshot, setSnapshot] = useState<DiagnosticSnapshot | null>(null);
  const [history, setHistory] = useState<HistoryEvent[]>([]);
  const [checking, setChecking] = useState(false);
  const [busy, setBusy] = useState(false);
  const [toast, setToast] = useState<{ text: string; tone: "ok" | "err" } | null>(null);
  const [confirm, setConfirm] = useState<ConfirmModal>(null);
  const [updateResult, setUpdateResult] = useState<UpdateCheckResult | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [updateProgress, setUpdateProgress] = useState<{ downloaded: number; total?: number } | null>(null);
  const [updateBannerDismissed, setUpdateBannerDismissed] = useState(false);

  const showToast = useCallback((text: string, tone: "ok" | "err" = "ok") => {
    setToast({ text, tone });
    window.setTimeout(() => {
      setToast((cur) => (cur?.text === text ? null : cur));
    }, 3400);
  }, []);

  const lang = resolveLang(config?.language ?? "system");
  const t = useMemo(() => createTranslator(lang), [lang]);

  useEffect(() => {
    if (!config) return;
    document.documentElement.dataset.theme = config.theme;
    document.documentElement.dataset.accent = config.accent;
    document.documentElement.dataset.motion = config.motion;
    document.documentElement.lang = lang;
  }, [config, lang]);

  useEffect(() => {
    (async () => {
      const [info, cfg, snap, hist] = await Promise.all([
        api.getAppInfo(),
        api.getConfig(),
        api.getSnapshot(),
        api.getHistory(),
      ]);
      setAppInfo(info);
      setConfig(cfg);
      if (snap) setSnapshot(snap);
      setHistory(hist);
      if (cfg.auto_check_updates) {
        api.checkAppUpdate().then((res) => {
          if (res.update_available && res.latest_version && res.latest_version !== cfg.skipped_update_version) {
            setUpdateResult(res);
            setUpdateBannerDismissed(false);
          }
        }).catch(() => {});
      }
    })();

    const unlistenDiag = listen<DiagnosticSnapshot>("diagnostics-updated", (ev) => {
      setSnapshot(ev.payload);
      api.getHistory().then(setHistory).catch(() => {});
    });
    const unlistenUpd = listen<{ downloaded: number; total?: number }>("update-progress", (ev) => {
      setUpdateProgress(ev.payload);
    });
    return () => {
      unlistenDiag.then((f) => f());
      unlistenUpd.then((f) => f());
    };
  }, []);

  const handleSaveConfig = async (next: AppConfig) => {
    setConfig(next);
    try {
      const saved = await api.saveConfig(next);
      setConfig(saved);
    } catch (e) {
      showToast(String(e), "err");
    }
  };

  const handleCycleTheme = () => {
    if (!config) return;
    const idx = THEME_ORDER.indexOf(config.theme);
    const nextTheme = THEME_ORDER[(idx + 1) % THEME_ORDER.length];
    handleSaveConfig({ ...config, theme: nextTheme });
  };

  const handleCheckNow = async () => {
    setChecking(true);
    try {
      const snap = await api.runFullCheck();
      setSnapshot(snap);
      setHistory(await api.getHistory());
    } catch (e) {
      showToast(String(e), "err");
    } finally {
      setChecking(false);
    }
  };

  const handleServiceAction = async (
    action: "start-service" | "stop-service" | "restart-service",
    name: string
  ) => {
    setBusy(true);
    try {
      const res = await api.serviceAction(action, name);
      showToast(res.message, res.success ? "ok" : "err");
      setHistory(await api.getHistory());
    } catch (e) {
      showToast(String(e), "err");
    } finally {
      setBusy(false);
    }
  };

  const handleInstallMsi = async (path: string) => {
    setBusy(true);
    try {
      const res = await api.installBrokenMsi(path);
      showToast(res.message, res.success ? "ok" : "err");
      setHistory(await api.getHistory());
    } catch (e) {
      showToast(String(e), "err");
    } finally {
      setBusy(false);
    }
  };

  const handleCleanPaths = async (paths: string[]) => {
    setBusy(true);
    try {
      const res = await api.cleanOldPackages(paths);
      showToast(res.message, res.success ? "ok" : "err");
      setHistory(await api.getHistory());
    } catch (e) {
      showToast(String(e), "err");
    } finally {
      setBusy(false);
    }
  };

  const handleExport = async () => {
    try {
      const dest = await save({
        defaultPath: `ac-guardian-diagnostics-${new Date().toISOString().slice(0, 10)}.zip`,
        filters: [{ name: "ZIP Archive", extensions: ["zip"] }],
      });
      if (!dest) return;
      const res = await api.exportDiagnostics(dest);
      showToast(res.message, res.success ? "ok" : "err");
      setHistory(await api.getHistory());
    } catch (e) {
      showToast(String(e), "err");
    }
  };

  const handleCopy = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      showToast("Copied to clipboard", "ok");
    } catch (e) {
      showToast(String(e), "err");
    }
  };

  const handleToggleIgnore = (profileId: string) => {
    if (!config) return;
    const exists = config.ignored_profile_ids.includes(profileId);
    const nextIds = exists
      ? config.ignored_profile_ids.filter((id) => id !== profileId)
      : [...config.ignored_profile_ids, profileId];
    handleSaveConfig({ ...config, ignored_profile_ids: nextIds }).then(() => handleCheckNow());
  };

  const handlePickDataDir = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        defaultPath: appInfo?.data_dir,
      });
      if (!selected || typeof selected !== "string") return;
      if (appInfo && selected.toLowerCase() === appInfo.data_dir.toLowerCase()) {
        showToast("Already using this directory", "ok");
        return;
      }
      setConfirm({ kind: "migrate-data", newDir: selected });
    } catch (e) {
      showToast(String(e), "err");
    }
  };

  const handleMigrateDataDir = async (newDir: string) => {
    setBusy(true);
    try {
      const res = await api.migrateDataDir(newDir);
      showToast(res.message, res.success ? "ok" : "err");
      const [info, hist] = await Promise.all([api.getAppInfo(), api.getHistory()]);
      setAppInfo(info);
      setHistory(hist);
    } catch (e) {
      showToast(String(e), "err");
    } finally {
      setBusy(false);
    }
  };

  const handleCheckUpdate = async () => {
    setCheckingUpdate(true);
    try {
      const res = await api.checkAppUpdate();
      setUpdateResult(res);
    } catch (e) {
      showToast(String(e), "err");
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleInstallSignedUpdate = async () => {
    setInstallingUpdate(true);
    setUpdateProgress(null);
    try {
      const res = await api.installSignedUpdate();
      showToast(res.message, res.success ? "ok" : "err");
    } catch (e) {
      showToast(String(e), "err");
    } finally {
      setInstallingUpdate(false);
    }
  };

  const brokenCount =
    snapshot?.packages.filter(
      (p) =>
        p.issue_kind === "missing_install_bat" ||
        p.issue_kind === "incomplete_extract" ||
        p.issue_kind === "corrupt_archive"
    ).length ?? 0;

  const isStuck = snapshot?.health.kind === "confirmed_stuck";
  const updateAvailable = Boolean(
    updateResult?.update_available &&
      updateResult.latest_version !== config?.skipped_update_version
  );

  const showUpdateToast = Boolean(
    updateAvailable && !updateBannerDismissed && tab !== "about"
  );

  const updatePreviewLine = useMemo(() => {
    const localized = updateResult
      ? extractReleaseNotesForLang(updateResult.release_notes, lang)
      : "";
    if (!localized) return t("update.popupHint");
    const first = localized
      .split(/\r?\n/)
      .map((s) => s.replace(/^[#*\->\s`]+/, "").trim())
      .find((s) => s.length > 0 && !/^(added|changed|fixed|新增|变更|修复)$/i.test(s));
    return first || t("update.popupHint");
  }, [updateResult, lang, t]);

  if (!config) {
    return <div className="app-shell" />;
  }

  return (
    <div className="app-shell">
      <CyberBackdrop />
      <TitleBar
        version={appInfo?.version ?? "0.1.0"}
        realtimeActive={snapshot?.realtime_active ?? config.realtime_monitoring}
        theme={config.theme}
        onCycleTheme={handleCycleTheme}
        t={t}
      />

      <div className="app-body">
        <Sidebar
          active={tab}
          onSelect={setTab}
          brokenCount={brokenCount}
          isStuck={isStuck}
          updateAvailable={updateAvailable}
          version={appInfo?.version ?? "0.1.0"}
          isElevated={snapshot?.is_elevated ?? false}
          t={t}
        />

        <main className="main-content">
          {tab === "dashboard" && (
            <Dashboard
              snapshot={snapshot}
              checking={checking}
              busy={busy}
              onCheckNow={handleCheckNow}
              onRestartRls={() => setConfirm({ kind: "restart-rls" })}
              onExport={handleExport}
              onGoPackages={() => setTab("packages")}
              onGoHealth={() => setTab("health")}
              onCopy={handleCopy}
              t={t}
            />
          )}

          {tab === "health" && (
            <HealthCheck
              snapshot={snapshot}
              checking={checking}
              onCheckNow={handleCheckNow}
              t={t}
            />
          )}

          {tab === "packages" && (
            <Packages
              snapshot={snapshot}
              ignoredIds={config.ignored_profile_ids}
              checking={checking}
              busy={busy}
              onCheckNow={handleCheckNow}
              onOpenFolder={(p) => api.openPathInExplorer(p).catch((e) => showToast(String(e), "err"))}
              onCopy={handleCopy}
              onRequestInstallMsi={(path, title) => setConfirm({ kind: "install-msi", path, title })}
              onToggleIgnore={handleToggleIgnore}
              onCleanPaths={handleCleanPaths}
              t={t}
            />
          )}

          {tab === "services" && (
            <Services
              snapshot={snapshot}
              checking={checking}
              busy={busy}
              onCheckNow={handleCheckNow}
              onServiceAction={handleServiceAction}
              t={t}
            />
          )}

          {tab === "history" && (
            <History
              events={history}
              onClear={() => api.clearHistory().then(() => setHistory([]))}
              t={t}
            />
          )}

          {tab === "settings" && (
            <Settings
              config={config}
              appInfo={appInfo}
              busy={busy}
              onChange={handleSaveConfig}
              onPickDataDir={handlePickDataDir}
              onResetDataDir={() => {
                if (appInfo) setConfirm({ kind: "migrate-data", newDir: appInfo.default_data_dir });
              }}
              onOpenFolder={(p) => api.openPathInExplorer(p).catch((e) => showToast(String(e), "err"))}
              t={t}
            />
          )}

          {tab === "about" && (
            <About
              appInfo={appInfo}
              lang={lang}
              updateResult={updateResult}
              checkingUpdate={checkingUpdate}
              installingUpdate={installingUpdate}
              updateProgress={updateProgress}
              onCheckUpdate={handleCheckUpdate}
              onInstallSignedUpdate={handleInstallSignedUpdate}
              onSkipVersion={(ver) => {
                handleSaveConfig({ ...config, skipped_update_version: ver });
                showToast(`Skipped v${ver}`, "ok");
              }}
              t={t}
            />
          )}
        </main>
      </div>

      {confirm && (
        <div className="modal-backdrop" onClick={() => setConfirm(null)}>
          <div className="modal-box" onClick={(e) => e.stopPropagation()}>
            <h2 className="page-title" style={{ fontSize: 17 }}>
              {confirm.kind === "restart-rls"
                ? t("confirm.restartTitle")
                : confirm.kind === "migrate-data"
                ? t("confirm.migrateTitle")
                : t("pkg.confirmInstallTitle")}
            </h2>
            <p className="page-subtitle" style={{ marginTop: 8 }}>
              {confirm.kind === "restart-rls"
                ? t("confirm.restartDesc")
                : confirm.kind === "migrate-data"
                ? `${t("confirm.migrateDesc")} → ${confirm.newDir}`
                : `${t("pkg.confirmInstallDesc")} (${confirm.title})`}
            </p>
            <div className="hero-actions" style={{ justifyContent: "flex-end", marginTop: 18 }}>
              <button className="btn" onClick={() => setConfirm(null)}>
                {t("action.cancel")}
              </button>
              <button
                className="btn btn-primary"
                onClick={() => {
                  const target = confirm;
                  setConfirm(null);
                  if (target.kind === "restart-rls") {
                    handleServiceAction("restart-service", "ROG Live Service");
                  } else if (target.kind === "migrate-data") {
                    handleMigrateDataDir(target.newDir);
                  } else {
                    handleInstallMsi(target.path);
                  }
                }}
              >
                {t("action.confirm")}
              </button>
            </div>
          </div>
        </div>
      )}

      {showUpdateToast && updateResult && (
        <aside className="update-toast" role="status" aria-live="polite">
          <div className="update-toast-head">
            <div className="update-toast-title">
              <Download size={14} color="var(--accent)" />
              <span>
                {t("about.newVersion")} v{updateResult.latest_version}
              </span>
              {updateResult.is_prerelease && <span className="tag warn">Pre</span>}
            </div>
            <button
              className="update-toast-close"
              onClick={() => setUpdateBannerDismissed(true)}
              aria-label="Close"
            >
              <X size={13} />
            </button>
          </div>
          <div className="update-toast-body">{updatePreviewLine}</div>
          <div className="update-toast-actions">
            <button
              className="btn btn-sm btn-primary"
              onClick={() => {
                setUpdateBannerDismissed(true);
                setTab("about");
              }}
            >
              <span>{t("update.popupView")}</span>
            </button>
            {updateResult.latest_version && (
              <button
                className="btn btn-sm"
                onClick={() => {
                  const ver = updateResult.latest_version!;
                  handleSaveConfig({ ...config, skipped_update_version: ver });
                  setUpdateBannerDismissed(true);
                  showToast(`Skipped v${ver}`, "ok");
                }}
              >
                <span>{t("action.skipVersion")}</span>
              </button>
            )}
          </div>
        </aside>
      )}

      {toast && (
        <div className={`toast ${toast.tone}`}>
          {toast.tone === "ok" ? (
            <CheckCircle2 size={15} color="var(--status-ok)" />
          ) : (
            <AlertCircle size={15} color="var(--status-err)" />
          )}
          <span>{toast.text}</span>
        </div>
      )}
    </div>
  );
}
