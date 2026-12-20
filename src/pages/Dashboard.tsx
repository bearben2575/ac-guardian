import { AlertTriangle, CheckCircle2, Database, PackageSearch, RefreshCw } from "lucide-react";
import { HeroStatusCard } from "../components/HeroStatusCard";
import { LogViewer } from "../components/LogViewer";
import type { DiagnosticSnapshot } from "../types/ipc";

interface Props {
  snapshot: DiagnosticSnapshot | null;
  checking: boolean;
  busy: boolean;
  onCheckNow: () => void;
  onRestartRls: () => void;
  onExport: () => void;
  onGoPackages: () => void;
  onGoHealth: () => void;
  onCopy: (text: string) => void;
  t: (k: string) => string;
}

export function Dashboard({
  snapshot,
  checking,
  busy,
  onCheckNow,
  onRestartRls,
  onExport,
  onGoPackages,
  onGoHealth,
  onCopy,
  t,
}: Props) {
  const brokenCount =
    snapshot?.packages.filter(
      (p) =>
        p.issue_kind === "missing_install_bat" ||
        p.issue_kind === "incomplete_extract" ||
        p.issue_kind === "corrupt_archive"
    ).length ?? 0;

  const desyncCount = snapshot?.cache_sync.filter((c) => c.cache_desynced).length ?? 0;
  const pendingCount = snapshot?.cache_sync.filter((c) => c.update_pending_in_ini).length ?? 0;

  return (
    <>
      <HeroStatusCard
        snapshot={snapshot}
        checking={checking}
        busy={busy}
        onCheckNow={onCheckNow}
        onRestartRls={onRestartRls}
        onExport={onExport}
        t={t}
      />

      <div className="kpi-grid">
        <div className="card kpi-card" onClick={onGoHealth} style={{ cursor: "pointer" }}>
          <div className="kpi-label">
            <span>{t("kpi.updateStatus")}</span>
            <RefreshCw size={14} />
          </div>
          <div className="kpi-value">
            {snapshot?.last_update_percent != null && snapshot.health.kind !== "healthy"
              ? `${snapshot.last_update_percent}%`
              : snapshot
              ? t("kpi.idle")
              : "--"}
          </div>
          <div className="kpi-note">
            {snapshot?.last_update_device && snapshot.health.kind !== "healthy"
              ? `${snapshot.last_update_device} (${snapshot.stuck_repeat_count}x)`
              : snapshot?.rls_status_flag ?? "--"}
          </div>
        </div>

        <div className="card kpi-card" onClick={onGoPackages} style={{ cursor: "pointer" }}>
          <div className="kpi-label">
            <span>{t("kpi.brokenPkgs")}</span>
            {brokenCount > 0 ? <AlertTriangle size={14} color="var(--status-warn)" /> : <PackageSearch size={14} />}
          </div>
          <div className="kpi-value" style={{ color: brokenCount > 0 ? "var(--status-warn)" : undefined }}>
            {snapshot ? brokenCount : "--"}
          </div>
          <div className="kpi-note">
            {snapshot ? `${snapshot.packages.length} cached in RLSDownload` : "--"}
          </div>
        </div>

        <div className="card kpi-card" onClick={onGoHealth} style={{ cursor: "pointer" }}>
          <div className="kpi-label">
            <span>{t("kpi.cacheSync")}</span>
            {desyncCount > 0 ? <AlertTriangle size={14} color="var(--status-warn)" /> : <CheckCircle2 size={14} color="var(--status-ok)" />}
          </div>
          <div className="kpi-value">
            {!snapshot ? "--" : desyncCount > 0 ? `${desyncCount} Drift` : t("kpi.synced")}
          </div>
          <div className="kpi-note">
            <Database size={10} style={{ verticalAlign: "middle", marginRight: 4 }} />
            {snapshot ? `${pendingCount} pending in INI` : "--"}
          </div>
        </div>
      </div>

      <LogViewer logs={snapshot?.recent_logs ?? []} onCopy={onCopy} t={t} />
    </>
  );
}
