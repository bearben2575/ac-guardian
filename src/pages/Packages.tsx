import { useState } from "react";
import {
  AlertTriangle,
  Copy,
  Eye,
  EyeOff,
  FolderOpen,
  RefreshCw,
  ShieldCheck,
  ShieldX,
  Trash2,
  Wrench,
} from "lucide-react";
import type { DiagnosticSnapshot, PackageFinding } from "../types/ipc";

interface Props {
  snapshot: DiagnosticSnapshot | null;
  ignoredIds: string[];
  checking: boolean;
  busy: boolean;
  onCheckNow: () => void;
  onOpenFolder: (path: string) => void;
  onCopy: (text: string) => void;
  onRequestInstallMsi: (msiPath: string, title: string) => void;
  onToggleIgnore: (profileId: string) => void;
  onCleanPaths: (paths: string[]) => void;
  t: (k: string) => string;
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function Packages({
  snapshot,
  ignoredIds,
  checking,
  busy,
  onCheckNow,
  onOpenFolder,
  onCopy,
  onRequestInstallMsi,
  onToggleIgnore,
  onCleanPaths,
  t,
}: Props) {
  const [expanded, setExpanded] = useState<string | null>(null);

  const issueTag = (p: PackageFinding) => {
    switch (p.issue_kind) {
      case "missing_install_bat":
        return <span className="tag err"><AlertTriangle size={11} />{t("pkg.missingInstall")}</span>;
      case "incomplete_extract":
        return <span className="tag warn">{t("pkg.incomplete")}</span>;
      case "corrupt_archive":
        return <span className="tag err">{t("pkg.corrupt")}</span>;
      case "ignored":
        return <span className="tag muted">{t("pkg.ignored")}</span>;
      default:
        return <span className="tag ok">{t("pkg.healthy")}</span>;
    }
  };

  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">{t("pkg.title")}</h1>
          <p className="page-subtitle">{t("pkg.subtitle")}</p>
        </div>
        <button className="btn btn-primary" onClick={onCheckNow} disabled={checking}>
          <RefreshCw size={14} className={checking ? "spin" : ""} />
          <span>{checking ? t("action.checking") : t("action.checkNow")}</span>
        </button>
      </div>

      {!snapshot ? (
        <div className="card empty-state">{t("hero.notCheckedDesc")}</div>
      ) : snapshot.packages.length === 0 ? (
        <div className="card empty-state">No cached packages found in RLSDownload.</div>
      ) : (
        <div className="stack">
          {snapshot.packages.map((p) => {
            const isIgnored = ignoredIds.includes(p.profile_id);
            const isExpanded = expanded === p.id;
            const folderPath = p.extracted_dir ?? p.zip_path;
            const trustedMsi = p.msi_files.find((m) => m.signature.status === "trusted_asus");
            const firstMsi = p.msi_files[0];

            return (
              <section
                key={p.id}
                className="card"
                style={
                  p.issue_kind === "missing_install_bat" || p.issue_kind === "corrupt_archive"
                    ? { borderColor: "color-mix(in srgb, var(--status-err) 50%, var(--border-subtle))" }
                    : undefined
                }
              >
                <div className="row-item" style={{ padding: 0, background: "transparent", border: "none" }}>
                  <div className="row-item-main">
                    <div className="row-item-title">
                      <span>{p.device_folder}</span>
                      <span className="tag muted">{p.category_folder || "root"}</span>
                      <span className="tag muted">ID {p.profile_id}</span>
                      {issueTag(p)}
                    </div>
                    <div className="row-item-sub">
                      {formatBytes(p.size_bytes)} · install.bat: {p.has_install_bat ? "YES" : "NO"} · uninstall.bat: {p.has_uninstall_bat ? "YES" : "NO"}
                      {p.modified_at ? ` · ${p.modified_at}` : ""}
                    </div>
                  </div>

                  <div className="row-actions">
                    <button className="btn btn-sm" onClick={() => setExpanded(isExpanded ? null : p.id)}>
                      <span>{isExpanded ? "Hide" : "Details"}</span>
                    </button>
                    {folderPath && (
                      <button className="btn btn-sm" onClick={() => onOpenFolder(folderPath)} title={t("action.openFolder")}>
                        <FolderOpen size={13} />
                      </button>
                    )}
                    <button className="btn btn-sm" onClick={() => onToggleIgnore(p.profile_id)}>
                      {isIgnored ? <Eye size={13} /> : <EyeOff size={13} />}
                      <span>{isIgnored ? t("action.unignore") : t("action.ignore")}</span>
                    </button>
                  </div>
                </div>

                {p.msi_files.length > 0 && (
                  <div style={{ marginTop: 10, display: "flex", flexDirection: "column", gap: 6 }}>
                    {p.msi_files.map((m) => {
                      const sigOk = m.signature.status === "trusted_asus";
                      return (
                        <div className="row-item" key={m.path} style={{ padding: "8px 12px" }}>
                          <div className="row-item-main">
                            <div className="row-item-title">
                              {sigOk ? (
                                <ShieldCheck size={14} color="var(--status-ok)" />
                              ) : (
                                <ShieldX size={14} color="var(--status-warn)" />
                              )}
                              <span>{m.product_name || m.file_name}</span>
                              {m.product_version && <span className="tag info">v{m.product_version}</span>}
                              <span className={`tag ${sigOk ? "ok" : "warn"}`}>
                                {m.signature.status === "trusted_asus"
                                  ? t("pkg.sigTrusted")
                                  : m.signature.status === "valid_other"
                                  ? t("pkg.sigOther")
                                  : m.signature.status === "unsigned"
                                  ? t("pkg.sigUnsigned")
                                  : t("pkg.sigInvalid")}
                              </span>
                            </div>
                            <div className="row-item-sub">
                              {m.signature.subject || m.file_name}
                              {m.product_code ? ` · ${m.product_code}` : ""}
                            </div>
                          </div>

                          <div className="row-actions">
                            <button
                              className="btn btn-sm"
                              onClick={() => onCopy(`msiexec /i "${m.path}" /qn /norestart`)}
                            >
                              <Copy size={12} />
                              <span>{t("action.copyCmd")}</span>
                            </button>
                            {sigOk && (
                              <button
                                className="btn btn-sm btn-primary"
                                disabled={busy || !snapshot.safe_to_restart}
                                onClick={() => onRequestInstallMsi(m.path, `${m.product_name || m.file_name} v${m.product_version || ""}`)}
                              >
                                <Wrench size={12} />
                                <span>{t("action.safeInstall")}</span>
                              </button>
                            )}
                          </div>
                        </div>
                      );
                    })}
                  </div>
                )}

                {isExpanded && (
                  <div className="pkg-files">
                    <div style={{ color: "var(--text-secondary)", marginBottom: 4 }}>
                      {p.summary}
                    </div>
                    {p.entries.length > 0 ? (
                      p.entries.map((e) => <div key={e}>• {e}</div>)
                    ) : (
                      <div>(no zip entries)</div>
                    )}
                    {!p.has_install_bat && p.has_uninstall_bat && (
                      <div style={{ color: "var(--status-err)", marginTop: 4 }}>
                        × MISSING: install.bat
                      </div>
                    )}
                    <div style={{ marginTop: 10, display: "flex", gap: 8 }}>
                      {(p.zip_path || p.extracted_dir) && (
                        <button
                          className="btn btn-sm btn-danger"
                          disabled={busy || !snapshot.safe_to_restart}
                          onClick={() => {
                            const targets = [p.zip_path, p.extracted_dir].filter(Boolean) as string[];
                            onCleanPaths(targets);
                          }}
                        >
                          <Trash2 size={12} />
                          <span>{t("action.clean")}</span>
                        </button>
                      )}
                      {!trustedMsi && firstMsi && (
                        <span className="tag warn">Install disabled: requires trusted ASUSTeK signature</span>
                      )}
                    </div>
                  </div>
                )}
              </section>
            );
          })}
        </div>
      )}
    </>
  );
}
