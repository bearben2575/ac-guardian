/**
 * Animated Cyber / HUD backdrop layer (visible under data-theme="cyber").
 * Intentionally contains NO scanlines and NO sweeping laser beams.
 * Freezes cleanly when data-motion="reduced" and fades out in Minimal themes.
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
      <svg
        className="cyber-hud-svg"
        viewBox="0 0 1440 900"
        preserveAspectRatio="none"
      >
        <polyline
          points="1090,68 1370,68 1408,106 1408,280"
          fill="none"
          stroke="var(--accent)"
          strokeOpacity="0.28"
          strokeWidth="1.5"
        />
        <polyline
          points="1170,84 1358,84 1388,114"
          fill="none"
          stroke="var(--cyber-secondary)"
          strokeOpacity="0.24"
          strokeWidth="1"
        />
        <polyline
          points="42,740 42,844 74,876 320,876"
          fill="none"
          stroke="var(--cyber-secondary)"
          strokeOpacity="0.24"
          strokeWidth="1.2"
        />
        <path
          d="M 1345 690 L 1408 627 L 1408 860 L 1140 860"
          fill="none"
          stroke="var(--accent)"
          strokeOpacity="0.22"
          strokeWidth="1.5"
        />
        <circle cx="1370" cy="68" r="3.5" fill="var(--accent)" fillOpacity="0.8" />
        <circle
          cx="1388"
          cy="114"
          r="2.5"
          fill="var(--cyber-secondary)"
          fillOpacity="0.72"
        />
        <circle cx="42" cy="740" r="2.5" fill="var(--cyber-secondary)" fillOpacity="0.72" />
      </svg>
    </div>
  );
}
