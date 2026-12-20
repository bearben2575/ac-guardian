import { CheckCircle2, Trash2, XCircle } from "lucide-react";
import type { HistoryEvent } from "../types/ipc";

interface Props {
  events: HistoryEvent[];
  onClear: () => void;
  t: (k: string) => string;
}

export function History({ events, onClear, t }: Props) {
  return (
    <>
      <div className="page-header">
        <div>
          <h1 className="page-title">{t("hist.title")}</h1>
          <p className="page-subtitle">{t("hist.subtitle")}</p>
        </div>
        <button className="btn" onClick={onClear} disabled={events.length === 0}>
          <Trash2 size={13} />
          <span>{t("action.clear")}</span>
        </button>
      </div>

      {events.length === 0 ? (
        <div className="card empty-state">{t("hist.empty")}</div>
      ) : (
        <div className="stack">
          {events.map((ev) => (
            <section className="card" key={ev.id} style={{ padding: "12px 16px" }}>
              <div className="row-item" style={{ padding: 0, background: "transparent", border: "none" }}>
                <div className="row-item-main">
                  <div className="row-item-title">
                    {ev.success ? (
                      <CheckCircle2 size={14} color="var(--status-ok)" />
                    ) : (
                      <XCircle size={14} color="var(--status-err)" />
                    )}
                    <span>{ev.title}</span>
                    <span className="tag muted">{ev.kind}</span>
                  </div>
                  <div className="row-item-sub">
                    {new Date(ev.timestamp).toLocaleString()} · {ev.detail}
                  </div>
                </div>
              </div>
            </section>
          ))}
        </div>
      )}
    </>
  );
}
