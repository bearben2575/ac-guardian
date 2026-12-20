import { CheckCircle2, RefreshCw, ShieldAlert, XCircle } from "lucide-react";
import type { DiagnosticSnapshot } from "../types/ipc";

interface Props {
  snapshot: DiagnosticSnapshot | null;
  checking: boolean;
  onCheckNow: () => void;
  t: (k: string) => string;
}

export function HealthCheck({ snapshot, checking, onCheckNow, t }: Props) {
  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">{t("health.title")}</h1>
          <p className="page-subtitle">{t("health.subtitle")}</p>
        </div>
        <button className="btn btn-primary" onClick={onCheckNow} disabled={checking}>
          <RefreshCw size={14} className={checking ? "spin" : ""} />
          <span>{checking ? t("action.checking") : t("action.checkNow")}</span>
        </button>
      </div>

      {!snapshot ? (
        <div className="card empty-state">{t("hero.notCheckedDesc")}</div>
      ) : (
        <>
          <section className="card">
            <div className="card-title-row">
              <div className="card-title">
                <ShieldAlert size={15} />
                <span>Safety Guard Checks</span>
              </div>
              <span className={`tag ${snapshot.safe_to_restart ? "ok" : "err"}`}>
                {snapshot.safe_to_restart ? "SAFE TO RESTART" : "BLOCKED"}
              </span>
            </div>
            <div className="stack">
              {snapshot.guard_checks.map((g) => (
                <div className="row-item" key={g.id}>
                  <div className="row-item-main">
                    <div className="row-item-title">
                      {g.passed ? (
                        <CheckCircle2 size={15} color="var(--status-ok)" />
                      ) : (
                        <XCircle size={15} color="var(--status-err)" />
                      )}
                      <span>{g.id}</span>
                    </div>
                    <div className="row-item-sub">{g.detail}</div>
                  </div>
                  <span className={`tag ${g.passed ? "ok" : "err"}`}>
                    {g.passed ? "PASS" : "BLOCK"}
                  </span>
                </div>
              ))}
            </div>
          </section>

          <section className="card">
            <div className="card-title-row">
              <div className="card-title">{t("health.rebootTitle")}</div>
            </div>
            <div className="stack">
              <div className="row-item">
                <span>CBS RebootPending</span>
                <span className={`tag ${snapshot.reboot_status.cbs_pending ? "warn" : "ok"}`}>
                  {snapshot.reboot_status.cbs_pending ? "Pending" : "False"}
                </span>
              </div>
              <div className="row-item">
                <span>Windows Update RebootRequired</span>
                <span className={`tag ${snapshot.reboot_status.wu_required ? "warn" : "ok"}`}>
                  {snapshot.reboot_status.wu_required ? "Required" : "False"}
                </span>
              </div>
            </div>
          </section>

          <section className="card">
            <div className="card-title-row">
              <div className="card-title">{t("health.cacheTitle")}</div>
              <span className="tag muted">{snapshot.cache_sync.length}</span>
            </div>
            {snapshot.cache_sync.length === 0 ? (
              <div className="empty-state">{t("kpi.synced")}</div>
            ) : (
              <div className="stack">
                {snapshot.cache_sync.map((c, idx) => (
                  <div className="row-item" key={`${c.section}-${c.profile_id}-${idx}`}>
                    <div className="row-item-main">
                      <div className="row-item-title">
                        <span>{c.model}</span>
                        <span className="tag muted">{c.item_type}</span>
                        {c.cache_desynced && <span className="tag warn">Cache Drift</span>}
                        {c.update_pending_in_ini && <span className="tag info">Pending</span>}
                      </div>
                      <div className="row-item-sub">
                        {c.section} · ID {c.profile_id} · INI: {c.ini_local_version} → {c.ini_server_version}
                        {c.registry_version ? ` · Registry: ${c.registry_version}` : ""}
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </section>
        </>
      )}
    </>
  );
}
