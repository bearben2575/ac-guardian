import {
  Activity,
  History,
  Info,
  LayoutDashboard,
  PackageSearch,
  ServerCog,
  Settings,
} from "lucide-react";

export type NavTab =
  | "dashboard"
  | "health"
  | "packages"
  | "services"
  | "history"
  | "settings"
  | "about";

interface Props {
  active: NavTab;
  onSelect: (tab: NavTab) => void;
  brokenCount: number;
  isStuck: boolean;
  updateAvailable: boolean;
  version: string;
  isElevated: boolean;
  t: (k: string) => string;
}

export function Sidebar({
  active,
  onSelect,
  brokenCount,
  isStuck,
  updateAvailable,
  version,
  isElevated,
  t,
}: Props) {
  const topItems: { id: NavTab; icon: typeof Activity; label: string; badge?: { text: string; tone: string } }[] = [
    {
      id: "dashboard",
      icon: LayoutDashboard,
      label: t("nav.dashboard"),
      badge: isStuck ? { text: "!", tone: "err" } : undefined,
    },
    { id: "health", icon: Activity, label: t("nav.health") },
    {
      id: "packages",
      icon: PackageSearch,
      label: t("nav.packages"),
      badge: brokenCount > 0 ? { text: String(brokenCount), tone: "warn" } : undefined,
    },
    { id: "services", icon: ServerCog, label: t("nav.services") },
    { id: "history", icon: History, label: t("nav.history") },
  ];

  const bottomItems: { id: NavTab; icon: typeof Activity; label: string; badge?: { text: string; tone: string } }[] = [
    { id: "settings", icon: Settings, label: t("nav.settings") },
    {
      id: "about",
      icon: Info,
      label: t("nav.about"),
      badge: updateAvailable ? { text: "NEW", tone: "accent" } : undefined,
    },
  ];

  const renderItem = (item: (typeof topItems)[number]) => {
    const Icon = item.icon;
    return (
      <button
        key={item.id}
        className={`nav-item ${active === item.id ? "active" : ""}`}
        onClick={() => onSelect(item.id)}
      >
        <Icon size={16} strokeWidth={1.9} />
        <span>{item.label}</span>
        {item.badge && <span className={`nav-badge ${item.badge.tone}`}>{item.badge.text}</span>}
      </button>
    );
  };

  return (
    <aside className="sidebar">
      <nav className="nav-group">{topItems.map(renderItem)}</nav>
      <div className="nav-divider" />
      <nav className="nav-group">{bottomItems.map(renderItem)}</nav>

      <div className="sidebar-footer">
        <span>{isElevated ? "ADMIN" : "USER"}</span>
        <span>v{version}</span>
      </div>
    </aside>
  );
}
