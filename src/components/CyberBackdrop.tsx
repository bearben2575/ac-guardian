/**
 * Pure-CSS animated gaming/HUD backdrop visible only under data-theme="cyber".
 * Freezes cleanly when data-motion="reduced" and hides completely in Minimal themes.
 */
export function CyberBackdrop() {
  return (
    <div className="cyber-backdrop" aria-hidden="true">
      <div className="cyber-grid" />
      <div className="cyber-horizon">
        <div className="cyber-horizon-plane" />
      </div>
      <div className="cyber-slashes" />
      <div className="cyber-orb orb-a" />
      <div className="cyber-orb orb-b" />
      <div className="cyber-orb orb-c" />
      <svg className="cyber-hud-svg" viewBox="0 0 1080 700" preserveAspectRatio="none">
        <polyline
          points="830,52 1030,52 1060,82 1060,210"
          fill="none"
          stroke="var(--accent)"
          strokeOpacity="0.28"
          strokeWidth="1.5"
        />
        <polyline
          points="900,66 1022,66 1044,88"
          fill="none"
          stroke="var(--cyber-secondary)"
          strokeOpacity="0.22"
          strokeWidth="1"
        />
        <polyline
          points="240,660 280,660 300,680 540,680"
          fill="none"
          stroke="var(--cyber-secondary)"
          strokeOpacity="0.24"
          strokeWidth="1.2"
        />
        <path
          d="M 1018 520 L 1060 478 L 1060 668 L 880 668"
          fill="none"
          stroke="var(--accent)"
          strokeOpacity="0.22"
          strokeWidth="1.4"
        />
        <circle cx="1030" cy="52" r="3" fill="var(--accent)" fillOpacity="0.7" />
        <circle cx="1044" cy="88" r="2.2" fill="var(--cyber-secondary)" fillOpacity="0.65" />
      </svg>
    </div>
  );
}
