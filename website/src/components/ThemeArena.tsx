import { Activity, Download, Moon, ShieldCheck, Sparkles, Sun, Zap } from "lucide-react";
import type { SiteCopy } from "../i18n";
import type { AccentId, MotionId, ThemeId } from "./CyberShieldScene";

interface ThemeArenaProps {
  copy: SiteCopy["themes"];
  theme: ThemeId;
  accent: AccentId;
  motion: MotionId;
  onThemeChange: (t: ThemeId) => void;
  onAccentChange: (a: AccentId) => void;
  onMotionChange: (m: MotionId) => void;
}

export function ThemeArena({
  copy,
  theme,
  accent,
  motion,
  onThemeChange,
  onAccentChange,
  onMotionChange,
}: ThemeArenaProps) {
  const accentOptions: Array<{ id: AccentId; label: string; color: string }> = [
    { id: "red", label: copy.accentRed, color: "#ff1f4b" },
    { id: "cyan", label: copy.accentCyan, color: "#00e5ff" },
    { id: "violet", label: copy.accentViolet, color: "#a855f7" },
  ];

  return (
    <div className="theme-arena">
      <div className="theme-controls hud-card">
        <div className="theme-mode-grid">
          <button
            type="button"
            className={`theme-tile ${theme === "cyber" ? "active" : ""}`}
            onClick={() => onThemeChange("cyber")}
          >
            <div className="swatch swatch-cyber" data-accent={accent} />
            <div className="tile-meta">
              <Zap size={14} />
              <span>{copy.modeCyber}</span>
            </div>
          </button>
          <button
            type="button"
            className={`theme-tile ${theme === "minimal-dark" ? "active" : ""}`}
            onClick={() => onThemeChange("minimal-dark")}
          >
            <div className="swatch swatch-dark" />
            <div className="tile-meta">
              <Moon size={14} />
              <span>{copy.modeDark}</span>
            </div>
          </button>
          <button
            type="button"
            className={`theme-tile ${theme === "minimal-light" ? "active" : ""}`}
            onClick={() => onThemeChange("minimal-light")}
          >
            <div className="swatch swatch-light" />
            <div className="tile-meta">
              <Sun size={14} />
              <span>{copy.modeLight}</span>
            </div>
          </button>
        </div>

        <div className="theme-sub-controls">
          <div className="sub-control-group">
            <span className="sub-control-label">{copy.accentLabel}</span>
            <div className="accent-pills">
              {accentOptions.map((opt) => (
                <button
                  key={opt.id}
                  type="button"
                  className={`accent-pill ${accent === opt.id && theme === "cyber" ? "active" : ""}`}
                  onClick={() => {
                    onThemeChange("cyber");
                    onAccentChange(opt.id);
                  }}
                >
                  <span className="dot" style={{ background: opt.color }} />
                  <span>{opt.label}</span>
                </button>
              ))}
            </div>
          </div>

          <div className="sub-control-group">
            <span className="sub-control-label">{copy.motionLabel}</span>
            <div className="motion-toggle">
              <button
                type="button"
                className={`seg-btn ${motion === "full" ? "active" : ""}`}
                onClick={() => onMotionChange("full")}
              >
                <Sparkles size={13} />
                <span>{copy.motionFull}</span>
              </button>
              <button
                type="button"
                className={`seg-btn ${motion === "reduced" ? "active" : ""}`}
                onClick={() => onMotionChange("reduced")}
              >
                <span>{copy.motionReduced}</span>
              </button>
            </div>
          </div>
        </div>
      </div>

      <div className="theme-mock hud-card">
        <div className="mock-topbar">
          <span className="mock-brand mono">AC GUARDIAN</span>
          <span className="status-pill pill-recovered">{copy.previewStatus}</span>
        </div>
        <div className="mock-hero">
          <div className="mock-shield-icon">
            <ShieldCheck size={28} />
          </div>
          <div>
            <h3>{copy.previewTitle}</h3>
            <p>{copy.previewSubtitle}</p>
          </div>
        </div>
        <div className="mock-metrics">
          {copy.previewMetrics.map((m) => (
            <div key={m.label} className="mock-metric">
              <span className="metric-label">{m.label}</span>
              <span className="metric-val mono">{m.value}</span>
            </div>
          ))}
        </div>
        <div className="mock-actions">
          <span className="btn btn-primary btn-sm mock-btn">
            <Activity size={14} />
            <span>{copy.previewBtnPrimary}</span>
          </span>
          <span className="btn btn-ghost btn-sm mock-btn">
            <Download size={14} />
            <span>{copy.previewBtnGhost}</span>
          </span>
        </div>
      </div>
    </div>
  );
}
