import { useEffect, useMemo, useState } from "react";
import {
  Activity,
  ChevronDown,
  Cpu,
  Download,
  ExternalLink,
  FileArchive,
  Github,
  Globe,
  HardDriveDownload,
  KeyRound,
  Lock,
  Moon,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
  Sparkles,
  Sun,
  Zap,
} from "lucide-react";
import { BrandShield } from "./components/BrandShield";
import { CyberBackdrop } from "./components/CyberBackdrop";
import {
  CyberShieldScene,
  type AccentId,
  type MotionId,
  type ThemeId,
} from "./components/CyberShieldScene";
import { InteractiveDemo } from "./components/InteractiveDemo";
import { ThemeArena } from "./components/ThemeArena";
import { COPY, extractNotesForLang, type Lang } from "./i18n";

const REPO = "bearben2575/ac-guardian";
const REPO_URL = `https://github.com/${REPO}`;
const RELEASES_URL = `${REPO_URL}/releases`;

interface ReleaseAsset {
  name: string;
  size: number;
  browser_download_url: string;
}

interface ReleaseInfo {
  tagName: string;
  publishedAt: string;
  htmlUrl: string;
  body: string;
  assets: ReleaseAsset[];
  isFallback: boolean;
}

const FALLBACK_RELEASE: ReleaseInfo = {
  tagName: "v0.1.4",
  publishedAt: "2026-12-21",
  htmlUrl: `${RELEASES_URL}/tag/v0.1.4`,
  isFallback: true,
  body: `<!-- lang:en -->
- In-place signed self-update for portable builds via Ed25519 + version check.
- Automatic Portable vs Installed mode detection and matching asset links.
- About page displays run mode badge and full executable path.
<!-- /lang:en -->
<!-- lang:zh-CN -->
- 便携版原地签名自替换更新（Ed25519 + 版本号校验，支持回滚与自动重启）。
- 自动识别便携版与安装版，下载按钮精准匹配对应安装包。
- 关于页新增运行模式标签与完整可执行文件路径展示。
<!-- /lang:zh-CN -->`,
  assets: [
    {
      name: "ac-guardian-0.1.4-windows-x64-setup.exe",
      size: 3536859,
      browser_download_url: `${RELEASES_URL}/download/v0.1.4/ac-guardian-0.1.4-windows-x64-setup.exe`,
    },
    {
      name: "ac-guardian-0.1.4-windows-x64-portable.exe",
      size: 12480000,
      browser_download_url: `${RELEASES_URL}/download/v0.1.4/ac-guardian-0.1.4-windows-x64-portable.exe`,
    },
    {
      name: "ac-guardian-0.1.4-windows-x64-portable.zip",
      size: 4823121,
      browser_download_url: `${RELEASES_URL}/download/v0.1.4/ac-guardian-0.1.4-windows-x64-portable.zip`,
    },
    {
      name: "SHA256SUMS.txt",
      size: 552,
      browser_download_url: `${RELEASES_URL}/download/v0.1.4/SHA256SUMS.txt`,
    },
  ],
};

function formatMB(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function getInitialLang(): Lang {
  const nav = navigator.language?.toLowerCase() ?? "";
  return nav.startsWith("zh") ? "zh-CN" : "en-US";
}

function getInitialMotion(): MotionId {
  if (typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) {
    return "reduced";
  }
  return "full";
}

const FEATURE_ICONS: Record<string, typeof Activity> = {
  watchdog: Activity,
  guards: ShieldAlert,
  inspector: FileArchive,
  cache: RefreshCw,
  updater: KeyRound,
  uac: Lock,
  export: Cpu,
};

export default function App() {
  const [lang, setLang] = useState<Lang>(getInitialLang);
  const [theme, setTheme] = useState<ThemeId>("cyber");
  const [accent, setAccent] = useState<AccentId>("red");
  const [motion, setMotion] = useState<MotionId>(getInitialMotion);
  const [release, setRelease] = useState<ReleaseInfo>(FALLBACK_RELEASE);
  const [openFaq, setOpenFaq] = useState<number>(0);

  const copy = COPY[lang];

  useEffect(() => {
    const root = document.documentElement;
    root.lang = lang;
    root.dataset.theme = theme;
    root.dataset.accent = accent;
    root.dataset.motion = motion;

    const metaTheme = document.querySelector('meta[name="theme-color"]');
    if (metaTheme) {
      metaTheme.setAttribute(
        "content",
        theme === "minimal-light" ? "#f4f5f7" : theme === "minimal-dark" ? "#131316" : "#06070c",
      );
    }
  }, [lang, theme, accent, motion]);

  useEffect(() => {
    const controller = new AbortController();
    fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
      signal: controller.signal,
      headers: { Accept: "application/vnd.github+json" },
    })
      .then((res) => {
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        return res.json();
      })
      .then((data) => {
        if (!data?.tag_name || !Array.isArray(data.assets)) return;
        setRelease({
          tagName: String(data.tag_name),
          publishedAt: String(data.published_at ?? "").slice(0, 10) || FALLBACK_RELEASE.publishedAt,
          htmlUrl: String(data.html_url || RELEASES_URL),
          body: String(data.body ?? ""),
          assets: data.assets.map((a: Record<string, unknown>) => ({
            name: String(a.name ?? ""),
            size: Number(a.size ?? 0),
            browser_download_url: String(a.browser_download_url ?? RELEASES_URL),
          })),
          isFallback: false,
        });
      })
      .catch(() => {
        // Keep verified fallback release info when offline or rate-limited
      });
    return () => controller.abort();
  }, []);

  const setupAsset = useMemo(
    () =>
      release.assets.find((a) => a.name.endsWith("-setup.exe")) ??
      FALLBACK_RELEASE.assets[0],
    [release.assets],
  );

  const portableAsset = useMemo(
    () =>
      release.assets.find((a) => a.name.endsWith("-portable.exe")) ??
      FALLBACK_RELEASE.assets[1],
    [release.assets],
  );

  const portableZipAsset = useMemo(
    () =>
      release.assets.find((a) => a.name.endsWith("-portable.zip")) ??
      FALLBACK_RELEASE.assets[2],
    [release.assets],
  );

  const checksumsAsset = useMemo(
    () =>
      release.assets.find((a) => a.name === "SHA256SUMS.txt") ??
      FALLBACK_RELEASE.assets[3],
    [release.assets],
  );

  const notesLines = useMemo(() => {
    const raw = extractNotesForLang(release.body, lang);
    return raw
      .split(/\r?\n/)
      .map((l) => l.trim())
      .filter((l) => l && !l.startsWith("#"))
      .slice(0, 6);
  }, [release.body, lang]);

  // Subtle reveal-on-scroll animation (respects reduced motion)
  useEffect(() => {
    const nodes = Array.from(document.querySelectorAll<HTMLElement>(".reveal"));
    if (motion === "reduced" || typeof IntersectionObserver === "undefined") {
      nodes.forEach((n) => n.classList.add("in-view"));
      return;
    }
    const io = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            entry.target.classList.add("in-view");
            io.unobserve(entry.target);
          }
        }
      },
      { threshold: 0.12 },
    );
    nodes.forEach((n) => io.observe(n));
    return () => io.disconnect();
  }, [motion]);

  const cycleTheme = () => {
    setTheme((prev) =>
      prev === "cyber" ? "minimal-dark" : prev === "minimal-dark" ? "minimal-light" : "cyber",
    );
  };

  return (
    <div className="site-shell">
      <CyberBackdrop />

      <header className="hud-navbar">
        <div className="container nav-inner">
          <a href="#top" className="brand-link">
            <BrandShield size={28} />
            <span className="brand-wordmark mono">AC GUARDIAN</span>
            <span className="version-chip mono">{release.tagName}</span>
          </a>

          <nav className="nav-links" aria-label="Primary">
            <a href="#case-study">{copy.nav.caseStudy}</a>
            <a href="#features">{copy.nav.features}</a>
            <a href="#themes">{copy.nav.themes}</a>
            <a href="#downloads">{copy.nav.downloads}</a>
            <a href="#faq">{copy.nav.faq}</a>
          </nav>

          <div className="nav-controls">
            {theme === "cyber" && (
              <div className="nav-accent-dots" aria-label={copy.themes.accentLabel}>
                {(
                  [
                    ["red", "#ff1f4b"],
                    ["cyan", "#00e5ff"],
                    ["violet", "#a855f7"],
                  ] as const
                ).map(([id, color]) => (
                  <button
                    key={id}
                    type="button"
                    aria-label={id}
                    className={`accent-dot-btn ${accent === id ? "active" : ""}`}
                    style={{ background: color }}
                    onClick={() => setAccent(id)}
                  />
                ))}
              </div>
            )}

            <button
              type="button"
              className="icon-pill"
              onClick={() => setMotion((m) => (m === "full" ? "reduced" : "full"))}
              title={motion === "full" ? copy.nav.motionOn : copy.nav.motionOff}
            >
              <Sparkles size={14} />
              <span className="pill-hide-sm">
                {motion === "full" ? copy.nav.motionOn : copy.nav.motionOff}
              </span>
            </button>

            <button
              type="button"
              className="icon-pill"
              onClick={cycleTheme}
              title={theme}
            >
              {theme === "cyber" ? (
                <Zap size={14} />
              ) : theme === "minimal-dark" ? (
                <Moon size={14} />
              ) : (
                <Sun size={14} />
              )}
            </button>

            <button
              type="button"
              className="icon-pill mono"
              onClick={() => setLang((l) => (l === "zh-CN" ? "en-US" : "zh-CN"))}
              aria-label="Switch language"
            >
              <Globe size={14} />
              <span>{lang === "zh-CN" ? "EN" : "中"}</span>
            </button>

            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="icon-pill"
              aria-label={copy.nav.github}
            >
              <Github size={14} />
              <span className="pill-hide-sm">{copy.nav.github}</span>
            </a>
          </div>
        </div>
        <div className="nav-neon-strip" aria-hidden="true" />
      </header>

      <main id="top">
        {/* HERO */}
        <section className="hero-section">
          <div className="container hero-grid">
            <div className="hero-copy">
              <div className="eyebrow mono">
                <span className="eyebrow-pulse" />
                <span>{copy.hero.eyebrow}</span>
              </div>

              <h1 className="hero-title">
                <span>{copy.hero.titleLine1}</span>
                <span className="hero-title-accent">{copy.hero.titleAccent}</span>
              </h1>

              <p className="hero-subtitle">{copy.hero.subtitle}</p>

              <div className="hero-cta-row">
                <a
                  href={setupAsset.browser_download_url}
                  className="btn btn-primary btn-lg"
                >
                  <Download size={18} />
                  <span>{copy.hero.primaryBtn}</span>
                  <span className="btn-meta mono">{formatMB(setupAsset.size)}</span>
                </a>
                <a
                  href={portableAsset.browser_download_url}
                  className="btn btn-ghost btn-lg"
                >
                  <HardDriveDownload size={18} />
                  <span>{copy.hero.secondaryBtn}</span>
                  <span className="btn-meta mono">{formatMB(portableAsset.size)}</span>
                </a>
              </div>

              <p className="hero-note">
                <ShieldCheck size={14} className="icon-ok" />
                <span>{copy.hero.portableNote}</span>
              </p>

              <div className="hero-stats">
                {copy.hero.stats.map((s) => (
                  <div key={s.label} className="stat-chip">
                    <span className="stat-value mono">{s.value}</span>
                    <span className="stat-label">{s.label}</span>
                  </div>
                ))}
              </div>
            </div>

            <div className="hero-visual">
              <CyberShieldScene
                theme={theme}
                accent={accent}
                motion={motion}
                statusLabel={copy.hero.sceneStatus}
              />
            </div>
          </div>
        </section>

        {/* CASE STUDY & INTERACTIVE DEMO */}
        <section id="case-study" className="section">
          <div className="container">
            <div className="section-head reveal">
              <span className="section-eyebrow mono">{copy.caseStudy.eyebrow}</span>
              <h2>{copy.caseStudy.title}</h2>
              <p>{copy.caseStudy.subtitle}</p>
            </div>

            <div className="timeline-grid reveal">
              {copy.caseStudy.steps.map((step) => (
                <article key={step.time} className={`hud-card timeline-card tone-${step.tone}`}>
                  <div className="timeline-top">
                    <span className="mono timeline-time">{step.time}</span>
                    <span className={`mini-badge badge-${step.tone}`}>{step.tag}</span>
                  </div>
                  <h3>{step.title}</h3>
                  <p>{step.desc}</p>
                </article>
              ))}
            </div>

            <div className="reveal demo-wrapper">
              <InteractiveDemo copy={copy.caseStudy} />
            </div>
          </div>
        </section>

        {/* FEATURES BENTO */}
        <section id="features" className="section">
          <div className="container">
            <div className="section-head reveal">
              <span className="section-eyebrow mono">{copy.features.eyebrow}</span>
              <h2>{copy.features.title}</h2>
              <p>{copy.features.subtitle}</p>
            </div>

            <div className="bento-grid reveal">
              {copy.features.items.map((item) => {
                const Icon = FEATURE_ICONS[item.id] ?? ShieldCheck;
                return (
                  <article
                    key={item.id}
                    className={`hud-card feature-card ${item.span === "wide" ? "span-2" : ""}`}
                  >
                    <div className="feature-top">
                      <div className="feature-icon-box">
                        <Icon size={20} />
                      </div>
                      <span className="feature-tag mono">{item.tag}</span>
                    </div>
                    <h3>{item.title}</h3>
                    <p>{item.desc}</p>
                  </article>
                );
              })}
            </div>
          </div>
        </section>

        {/* THEME ARENA */}
        <section id="themes" className="section">
          <div className="container">
            <div className="section-head reveal">
              <span className="section-eyebrow mono">{copy.themes.eyebrow}</span>
              <h2>{copy.themes.title}</h2>
              <p>{copy.themes.subtitle}</p>
            </div>

            <div className="reveal">
              <ThemeArena
                copy={copy.themes}
                theme={theme}
                accent={accent}
                motion={motion}
                onThemeChange={setTheme}
                onAccentChange={setAccent}
                onMotionChange={setMotion}
              />
            </div>
          </div>
        </section>

        {/* DOWNLOADS */}
        <section id="downloads" className="section">
          <div className="container">
            <div className="section-head reveal">
              <span className="section-eyebrow mono">{copy.downloads.eyebrow}</span>
              <h2>{copy.downloads.title}</h2>
              <p>{copy.downloads.subtitle}</p>
            </div>

            <div className="release-meta-bar reveal">
              <div className="release-meta-left">
                <span className="version-chip version-chip-lg mono">{release.tagName}</span>
                <span className="release-date">
                  {copy.downloads.publishedPrefix} {release.publishedAt}
                </span>
              </div>
              <div className="release-meta-links">
                <a href={checksumsAsset.browser_download_url} target="_blank" rel="noreferrer">
                  <KeyRound size={14} />
                  <span>{copy.downloads.checksums}</span>
                </a>
                <a href={release.htmlUrl} target="_blank" rel="noreferrer">
                  <ExternalLink size={14} />
                  <span>{copy.downloads.viewRelease}</span>
                </a>
              </div>
            </div>

            <div className="download-grid reveal">
              <article className="hud-card download-card featured">
                <div className="download-head">
                  <div>
                    <span className="mini-badge badge-info mono">{copy.downloads.setupBadge}</span>
                    <h3>{copy.downloads.setupTitle}</h3>
                  </div>
                  <span className="mono file-size">{formatMB(setupAsset.size)}</span>
                </div>
                <p className="download-desc">{copy.downloads.setupDesc}</p>
                <ul className="perk-list">
                  {copy.downloads.setupPerks.map((perk) => (
                    <li key={perk}>
                      <ShieldCheck size={14} className="icon-ok" />
                      <span>{perk}</span>
                    </li>
                  ))}
                </ul>
                <a href={setupAsset.browser_download_url} className="btn btn-primary btn-block">
                  <Download size={16} />
                  <span>{copy.downloads.setupBtn}</span>
                </a>
              </article>

              <article className="hud-card download-card">
                <div className="download-head">
                  <div>
                    <span className="mini-badge badge-ok mono">{copy.downloads.portableBadge}</span>
                    <h3>{copy.downloads.portableTitle}</h3>
                  </div>
                  <span className="mono file-size">{formatMB(portableAsset.size)}</span>
                </div>
                <p className="download-desc">{copy.downloads.portableDesc}</p>
                <ul className="perk-list">
                  {copy.downloads.portablePerks.map((perk) => (
                    <li key={perk}>
                      <ShieldCheck size={14} className="icon-ok" />
                      <span>{perk}</span>
                    </li>
                  ))}
                </ul>
                <a href={portableAsset.browser_download_url} className="btn btn-ghost btn-block">
                  <HardDriveDownload size={16} />
                  <span>{copy.downloads.portableBtn}</span>
                </a>
                <a href={portableZipAsset.browser_download_url} className="secondary-download-link">
                  {copy.downloads.portableZipLink} ({formatMB(portableZipAsset.size)})
                </a>
              </article>
            </div>

            {notesLines.length > 0 && (
              <div className="hud-card changelog-box reveal">
                <div className="changelog-head">
                  <span className="mono">{copy.downloads.changelogTitle} · {release.tagName}</span>
                  {release.isFallback && (
                    <span className="fallback-note">{copy.downloads.changelogFallbackNotice}</span>
                  )}
                </div>
                <ul className="changelog-list">
                  {notesLines.map((line, idx) => (
                    <li key={`${idx}-${line.slice(0, 12)}`}>
                      {line.replace(/^[-*]\s*/, "").replace(/\*\*/g, "")}
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        </section>

        {/* FAQ */}
        <section id="faq" className="section">
          <div className="container narrow">
            <div className="section-head reveal">
              <span className="section-eyebrow mono">{copy.faq.eyebrow}</span>
              <h2>{copy.faq.title}</h2>
            </div>

            <div className="faq-list reveal">
              {copy.faq.items.map((item, idx) => {
                const open = openFaq === idx;
                return (
                  <div key={item.q} className={`hud-card faq-item ${open ? "open" : ""}`}>
                    <button
                      type="button"
                      className="faq-trigger"
                      onClick={() => setOpenFaq(open ? -1 : idx)}
                      aria-expanded={open}
                    >
                      <span>{item.q}</span>
                      <ChevronDown size={18} className="faq-chevron" />
                    </button>
                    {open && <div className="faq-answer">{item.a}</div>}
                  </div>
                );
              })}
            </div>
          </div>
        </section>
      </main>

      <footer className="site-footer">
        <div className="container footer-inner">
          <div className="footer-brand">
            <div className="brand-link">
              <BrandShield size={24} />
              <span className="brand-wordmark mono">AC GUARDIAN</span>
            </div>
            <p>{copy.footer.tagline}</p>
            <p className="footer-disclaimer">{copy.footer.disclaimer}</p>
          </div>
          <div className="footer-links">
            <span className="footer-links-title mono">{copy.footer.linksTitle}</span>
            <a href={REPO_URL} target="_blank" rel="noreferrer">GitHub Repository</a>
            <a href={RELEASES_URL} target="_blank" rel="noreferrer">Releases &amp; Changelogs</a>
            <a href={`${REPO_URL}/issues`} target="_blank" rel="noreferrer">Report Issue</a>
            <a href={`${REPO_URL}/blob/main/LICENSE`} target="_blank" rel="noreferrer">MIT License</a>
          </div>
        </div>
        <div className="container footer-bottom">
          <span>{copy.footer.licenseNote}</span>
        </div>
      </footer>
    </div>
  );
}
