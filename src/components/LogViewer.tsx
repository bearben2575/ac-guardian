import { useState } from "react";
import { Copy, Terminal } from "lucide-react";
import type { ParsedLogLine } from "../types/ipc";

interface Props {
  logs: ParsedLogLine[];
  onCopy: (text: string) => void;
  t: (k: string) => string;
}

type FilterMode = "all" | "update" | "warn" | "error";

export function LogViewer({ logs, onCopy, t }: Props) {
  const [filter, setFilter] = useState<FilterMode>("all");

  const filtered = logs.filter((l) => {
    if (filter === "all") return true;
    if (filter === "update") {
      return (
        l.message.includes("UPDATE") ||
        l.message.includes("DeviceUpdater") ||
        l.message.includes("ShellExecute") ||
        l.component === "WATCHDOG"
      );
    }
    if (filter === "warn") return l.level === "warn" || l.level === "error";
    return l.level === "error";
  });

  const handleCopy = () => {
    const text = filtered
      .map((l) => `[${l.timestamp}] [${l.level}] [${l.component}] ${l.message}`)
      .join("\n");
    onCopy(text);
  };

  return (
    <section className="card">
      <div className="card-title-row">
        <div className="card-title">
          <Terminal size={15} />
          <span>{t("log.title")}</span>
          <span className="tag muted">{filtered.length}</span>
        </div>

        <div className="log-controls">
          {(["all", "update", "warn", "error"] as FilterMode[]).map((m) => (
            <button
              key={m}
              className={`chip ${filter === m ? "active" : ""}`}
              onClick={() => setFilter(m)}
            >
              {t(`log.${m}`)}
            </button>
          ))}
          <button className="btn btn-sm" onClick={handleCopy} disabled={filtered.length === 0}>
            <Copy size={12} />
            <span>{t("action.copy")}</span>
          </button>
        </div>
      </div>

      <div className="log-list">
        {filtered.length === 0 ? (
          <div className="empty-state">—</div>
        ) : (
          filtered.map((l, idx) => (
            <div key={idx} className={`log-row ${l.level}`}>
              <span className="log-ts">{l.timestamp.slice(11, 23) || "--:--:--"}</span>
              <span className="log-comp">[{l.component}]</span>
              <span className="log-msg">{l.message}</span>
            </div>
          ))
        )}
      </div>
    </section>
  );
}
