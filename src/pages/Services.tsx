import { Play, RefreshCw, RotateCw, Shield, Square } from "lucide-react";
import type { DiagnosticSnapshot } from "../types/ipc";

interface Props {
  snapshot: DiagnosticSnapshot | null;
  checking: boolean;
  busy: boolean;
  onCheckNow: () => void;
  onServiceAction: (action: "start-service" | "stop-service" | "restart-service", name: string) => void;
  t: (k: string) => string;
}

export function Services({ snapshot, checking, busy, onCheckNow, onServiceAction, t }: Props) {
  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">{t("svc.title")}</h1>
          <p className="page-subtitle">{t("svc.subtitle")}</p>
        </div>
        <button className="btn btn-primary" onClick={onCheckNow} disabled={checking}>
          <RefreshCw size={14} className={checking ? "spin" : ""} />
          <span>{checking ? t("action.checking") : t("action.checkNow")}</span>
        </button>
      </div>

      {!snapshot ? (
        <div className="card empty-state">{t("hero.notCheckedDesc")}</div>
      ) : (
        <div className="stack">
          {snapshot.services.map((s) => {
            const running = s.status === "Running";
            const tone = running ? "ok" : s.exists ? "warn" : "muted";
            const isRls = s.name === "ROG Live Service";
            return (
              <section className="card" key={s.name} style={{ padding: "14px 16px" }}>
                <div className="row-item" style={{ padding: 0, background: "transparent", border: "none" }}>
                  <div className="row-item-main">
                    <div className="row-item-title">
                      <span>{s.display_name}</span>
                      <span className={`tag ${tone}`}>{s.status}</span>
                      <span className="tag muted">{s.start_type}</span>
                    </div>
                    <div className="row-item-sub">
                      {s.name} {s.pid ? `· PID ${s.pid}` : ""}
                    </div>
                  </div>

                  <div className="row-actions">
                    {!running && s.exists && (
                      <button
                        className="btn btn-sm btn-primary"
                        disabled={busy}
                        onClick={() => onServiceAction("start-service", s.name)}
                      >
                        <Play size={12} />
                        <span>{t("action.start")}</span>
                      </button>
                    )}
                    {running && (
                      <button
                        className="btn btn-sm"
                        disabled={busy || (isRls && !snapshot.safe_to_restart)}
                        onClick={() => onServiceAction("stop-service", s.name)}
                      >
                        <Square size={11} />
                        <span>{t("action.stop")}</span>
                      </button>
                    )}
                    {s.exists && (
                      <button
                        className={`btn btn-sm ${isRls ? "btn-primary" : ""}`}
                        disabled={busy || (isRls && !snapshot.safe_to_restart)}
                        onClick={() => onServiceAction("restart-service", s.name)}
                      >
                        {!snapshot.is_elevated && <Shield size={12} />}
                        <RotateCw size={12} />
                        <span>{t("action.restart")}</span>
                      </button>
                    )}
                  </div>
                </div>
              </section>
            );
          })}
        </div>
      )}
    </>
  );
}
