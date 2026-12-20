import { Minus, Palette, ShieldCheck, Square, X } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { ThemeId } from "../types/ipc";

interface Props {
  version: string;
  realtimeActive: boolean;
  theme: ThemeId;
  onCycleTheme: () => void;
  t: (k: string) => string;
}

const THEME_LABEL: Record<ThemeId, string> = {
  cyber: "Cyber",
  "minimal-dark": "Dark",
  "minimal-light": "Light",
};

export function TitleBar({ version, realtimeActive, theme, onCycleTheme, t }: Props) {
  const win = getCurrentWindow();

  return (
    <header className="titlebar" data-tauri-drag-region>
      <div className="titlebar-brand" data-tauri-drag-region>
        <div className="brand-mark">
          <ShieldCheck size={19} strokeWidth={2.2} />
        </div>
        <span>AC GUARDIAN</span>
        <span className="brand-ver">v{version}</span>
      </div>

      <div className={`titlebar-center ${realtimeActive ? "live" : ""}`} data-tauri-drag-region>
        <span className={`pulse-dot ${realtimeActive ? "ok animated" : ""}`} />
        <span>{realtimeActive ? t("mode.realtime") : t("mode.manual")}</span>
      </div>

      <div className="titlebar-actions">
        <button className="theme-pill-btn" onClick={onCycleTheme} title="Switch Theme">
          <Palette size={13} />
          <span>{THEME_LABEL[theme]}</span>
        </button>
        <button className="win-btn" onClick={() => win.minimize()} aria-label="Minimize">
          <Minus size={14} />
        </button>
        <button className="win-btn" onClick={() => win.toggleMaximize()} aria-label="Maximize">
          <Square size={11} />
        </button>
        <button className="win-btn close" onClick={() => win.close()} aria-label="Close">
          <X size={14} />
        </button>
      </div>
    </header>
  );
}
