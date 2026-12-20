import {
  AlertTriangle,
  Download,
  RefreshCw,
  RotateCw,
  ShieldAlert,
  ShieldCheck,
  ShieldOff,
} from "lucide-react";
import type { DiagnosticSnapshot } from "../types/ipc";

interface Props {
  snapshot: DiagnosticSnapshot | null;
  checking: boolean;
  busy: boolean;
  onCheckNow: () => void;
  onRestartRls: () => void;
  onExport: () => void;
  t: (k: string) => string;
}

export function HeroStatusCard({
  snapshot,
  checking,
  busy,
  onCheckNow,
  onRestartRls,
  onExport,
  t,
}: Props) {
  let tone = "info";
  let headline = t("hero.notCheckedTitle");
  let desc = t("hero.notCheckedDesc");
  let Icon = ShieldCheck;
  let badgeText: string | null = null;

  if (snapshot) {
    const h = snapshot.health;
    switch (h.kind) {
      case "healthy":
        tone = "ok";
        headline = t("hero.healthyTitle");
        desc = t("hero.healthyDesc");
        Icon = ShieldCheck;
        break;
      case "updating":
        tone = "info";
        headline = t("hero.updatingTitle");
        desc = `${h.device} · ${h.percent}% (${h.elapsed_secs}s)`;
        badgeText = `${h.percent}%`;
        Icon = RefreshCw;
        break;
      case "suspect_stuck":
        tone = "warn";
        headline = t("hero.suspectTitle");
        desc = `${h.device} · ${h.percent}% · ${h.repeat_count}x (${h.stuck_secs}s)`;
        badgeText = `${h.percent}%`;
        Icon = AlertTriangle;
        break;
      case "guard_blocked":
        tone = "warn";
        headline = t("hero.blockedTitle");
        desc = h.reasons.join(" · ");
        Icon = ShieldOff;
        break;
      case "confirmed_stuck":
        tone = "err";
        headline = t("hero.stuckTitle");
        desc = `${h.device} · ${h.percent}% · ${h.repeat_count}x (${h.stuck_secs}s)`;
        badgeText = "99% STUCK";
        Icon = ShieldAlert;
        break;
      case "recovering":
        tone = "info";
        headline = "Recovering…";
        desc = "Restarting ROG Live Service";
        Icon = RefreshCw;
        break;
      case "recovery_failed":
        tone = "err";
        headline = "Recovery Failed";
        desc = h.error;
        Icon = ShieldAlert;
        break;
    }
  }

  const rls = snapshot?.services.find((s) => s.name === "ROG Live Service");
  const checkedAt = snapshot ? new Date(snapshot.checked_at).toLocaleTimeString() : "--:--:--";

  return (
    <section className={`hero-card tone-${tone}`}>
      <div className="hero-orb">
        <Icon size={30} strokeWidth={1.9} className={tone === "info" && snapshot ? "spin" : ""} />
      </div>

      <div className="hero-body">
        <div className="hero-headline">
          <span>{headline}</span>
          {badgeText && <span className={`tag ${tone}`}>{badgeText}</span>}
        </div>
        <p className="hero-desc">{desc}</p>

        <div className="hero-meta">
          <span>
            RLS: {rls ? `${rls.status}${rls.pid ? ` (PID ${rls.pid})` : ""}` : "--"}
          </span>
          <span>FLAG: {snapshot?.rls_status_flag ?? "--"}</span>
          <span>LAST: {checkedAt}</span>
        </div>

        <div className="hero-actions">
          <button className="btn btn-primary" disabled={checking || busy} onClick={onCheckNow}>
            <RefreshCw size={14} className={checking ? "spin" : ""} />
            <span>{checking ? t("action.checking") : t("action.checkNow")}</span>
          </button>

          <button
            className={`btn ${snapshot?.health.kind === "confirmed_stuck" ? "btn-danger" : ""}`}
            disabled={busy || (snapshot ? !snapshot.safe_to_restart : false)}
            onClick={onRestartRls}
          >
            <RotateCw size={14} />
            <span>{t("action.restartRls")}</span>
          </button>

          <button className="btn" disabled={busy || !snapshot} onClick={onExport}>
            <Download size={14} />
            <span>{t("action.export")}</span>
          </button>
        </div>
      </div>
    </section>
  );
}
