export type Lang = "zh-CN" | "en-US";

export interface SiteCopy {
  nav: {
    caseStudy: string;
    features: string;
    themes: string;
    downloads: string;
    faq: string;
    github: string;
    motionOn: string;
    motionOff: string;
  };
  hero: {
    eyebrow: string;
    titleLine1: string;
    titleAccent: string;
    subtitle: string;
    primaryBtn: string;
    secondaryBtn: string;
    portableNote: string;
    metaPlatform: string;
    metaLicense: string;
    metaVersion: string;
    metaLatestPrefix: string;
    sceneStatus: string;
    stats: Array<{ label: string; value: string }>;
  };
  caseStudy: {
    eyebrow: string;
    title: string;
    subtitle: string;
    steps: Array<{ time: string; tag: string; title: string; desc: string; tone: "ok" | "warn" | "err" | "info" }>;
    demoTitle: string;
    demoBadgeIdle: string;
    demoBadgeHung: string;
    demoBadgeChecking: string;
    demoBadgeSafe: string;
    demoBadgeRecovered: string;
    demoBtnSimulate: string;
    demoBtnRestart: string;
    demoBtnReset: string;
    demoProgressLabel: string;
    demoGuardTitle: string;
    demoGuards: Array<{ id: string; label: string; detail: string }>;
    demoLogInit: string;
    demoLogHung: string[];
    demoLogRecover: string[];
    demoDisclaimer: string;
  };
  features: {
    eyebrow: string;
    title: string;
    subtitle: string;
    items: Array<{
      id: string;
      tag: string;
      title: string;
      desc: string;
      span?: "wide" | "normal";
    }>;
  };
  themes: {
    eyebrow: string;
    title: string;
    subtitle: string;
    modeCyber: string;
    modeDark: string;
    modeLight: string;
    accentLabel: string;
    accentRed: string;
    accentCyan: string;
    accentViolet: string;
    motionLabel: string;
    motionFull: string;
    motionReduced: string;
    previewTitle: string;
    previewSubtitle: string;
    previewStatus: string;
    previewBtnPrimary: string;
    previewBtnGhost: string;
    previewMetrics: Array<{ label: string; value: string }>;
  };
  downloads: {
    eyebrow: string;
    title: string;
    subtitle: string;
    latestTag: string;
    publishedPrefix: string;
    viewRelease: string;
    checksums: string;
    setupTitle: string;
    setupBadge: string;
    setupDesc: string;
    setupPerks: string[];
    setupBtn: string;
    portableTitle: string;
    portableBadge: string;
    portableDesc: string;
    portablePerks: string[];
    portableBtn: string;
    portableZipLink: string;
    changelogTitle: string;
    changelogFallbackNotice: string;
  };
  faq: {
    eyebrow: string;
    title: string;
    items: Array<{ q: string; a: string }>;
  };
  footer: {
    tagline: string;
    disclaimer: string;
    linksTitle: string;
    licenseNote: string;
  };
}

export const COPY: Record<Lang, SiteCopy> = {
  "zh-CN": {
    nav: {
      caseStudy: "根因与模拟",
      features: "核心能力",
      themes: "主题预览",
      downloads: "下载",
      faq: "常见问题",
      github: "GitHub",
      motionOn: "动态光效",
      motionOff: "静态降帧",
    },
    hero: {
      eyebrow: "RUST · TAURI V2 · WINDOWS 10/11 X64",
      titleLine1: "终结 Armoury Crate",
      titleAccent: "99% 假死与灰按钮",
      subtitle:
        "面向华硕奥创中心用户的开源诊断与安全修复工具。精准识别缺失 install.bat 的缺陷更新包，在严格安全守卫下重启 ROG Live Service，并提供 Ed25519 签名的安装版与便携版原地更新。",
      primaryBtn: "下载安装版",
      secondaryBtn: "下载便携版",
      portableNote: "支持免安装单文件运行，且内置 Ed25519 验签原地自替换更新",
      metaPlatform: "Windows 10/11 x64",
      metaLicense: "MIT 开源",
      metaVersion: "当前最新",
      metaLatestPrefix: "发布版本",
      sceneStatus: "守护就绪 · 手动模式",
      stats: [
        { label: "安装包体积", value: "~3.4 MB" },
        { label: "默认后台轮询", value: "0%" },
        { label: "数字签名校验", value: "Ed25519 + WinVerifyTrust" },
      ],
    },
    caseStudy: {
      eyebrow: "REAL-WORLD INCIDENT · 74269.ZIP",
      title: "为什么更新总是卡在 99%？",
      subtitle:
        "以真实的 PRIME Z790-P WIFI 更新假死案例为例：问题并非网络断开，而是下载包漏打包了 install.bat，导致服务进程在空循环里永远报 99%。",
      steps: [
        {
          time: "14:52:38",
          tag: "OK",
          title: "执行 uninstall.bat",
          desc: "ROG Live Service 成功卸载旧版 AniMeVisionFont_MB 组件并准备安装新版。",
          tone: "ok",
        },
        {
          time: "14:52:39",
          tag: "MISS",
          title: "找不到 install.bat",
          desc: "缓存包 74269.zip 内含 .msi 与 uninstall.bat，但漏打包 install.bat，安装线程中止退出。",
          tone: "err",
        },
        {
          time: "14:52:40+",
          tag: "LOOP",
          title: "进度条锁死在 99%",
          desc: "上报线程持续死循环刷 MSG_TYPE_UPDATE_PERCENTAGE : 1,99（19,774+ 次），UI 按钮全灰。",
          tone: "warn",
        },
        {
          time: "SAFE FIX",
          tag: "PASS",
          title: "守卫校验 → 安全重启",
          desc: "确认无 msiexec / 子进程 / BIOS 刷新后重启服务，并提示验证 ASUSTeK 官方签名 MSI。",
          tone: "info",
        },
      ],
      demoTitle: "交互式诊断控制台",
      demoBadgeIdle: "待机 · 等待检测",
      demoBadgeHung: "异常 · 99% 假死",
      demoBadgeChecking: "校验安全守卫…",
      demoBadgeSafe: "可安全重启",
      demoBadgeRecovered: "已恢复正常",
      demoBtnSimulate: "模拟 99% 假死",
      demoBtnRestart: "安全重启服务",
      demoBtnReset: "重置",
      demoProgressLabel: "ROGLiveService 状态进度",
      demoGuardTitle: "安全守卫校验",
      demoGuards: [
        { id: "msiexec", label: "无活跃 msiexec.exe", detail: "确认没有正在进行的 MSI 安装事务" },
        { id: "child", label: "无服务子进程", detail: "ROGLiveService.exe 未派生活跃子进程" },
        { id: "rls", label: "无 RLSDownload 进程", detail: "没有可执行文件正在从缓存目录运行" },
        { id: "bios", label: "无固件 / BIOS 刷写", detail: "确保不会在关键刷写阶段中断服务" },
      ],
      demoLogInit: "[READY] AC Guardian 处于手动检测模式。点击「模拟 99% 假死」体验真实诊断流程。",
      demoLogHung: [
        "[14:52:38] [RLS] Running uninstall.bat for AniMeVisionFont_MB 2.1.0 -> ExitCode 0",
        "[14:52:39] [ZIP] 74269.zip missing entry: install.bat (MSI found: AniMeVisionFont_MB.msi)",
        "[14:52:40] [WARN] MSG_TYPE_UPDATE_PERCENTAGE : 1,99, ALL MB (repeated 19,774 times)",
        "[14:52:41] [ALERT] UI locked in UPDATING state with no active installer process.",
      ],
      demoLogRecover: [
        "[GUARD] Checking msiexec.exe -> NONE | RLS child -> NONE | RLSDownload -> NONE | BIOS -> FALSE",
        "[GUARD] All safety guards PASSED. Restart cooldown ready.",
        "[UAC] Elevated action: Restart-Service 'ROG Live Service'",
        "[OK] Service restarted cleanly. Update Center buttons unlocked.",
        "[SIGN] AniMeVisionFont_MB.msi Authenticode verified: ASUSTeK Computer Inc.",
      ],
      demoDisclaimer: "注：上方为前端交互演示，日志节选自真实故障模式，不会访问你的本机系统。",
    },
    features: {
      eyebrow: "CORE ARCHITECTURE",
      title: "为稳定与零打扰而设计的工具链",
      subtitle: "平时不占资源、不弹广告、不碰系统关键文件；只在真正卡死时出手。",
      items: [
        {
          id: "watchdog",
          tag: "ZERO POLLING",
          title: "默认手动检测 · 支持热切换 Watchdog",
          desc: "启动后零后台轮询；随时可在「设置」里一键启停实时日志守护，无需重启软件，关闭主窗口时智能退出或最小化到托盘。",
          span: "wide",
        },
        {
          id: "guards",
          tag: "SAFETY FIRST",
          title: "四重安全守卫",
          desc: "重启前强制检测 msiexec、服务子进程、RLSDownload 目录活跃进程及疑似固件/BIOS 刷新，配合冷却计时器防止循环重启。",
        },
        {
          id: "inspector",
          tag: "NO EXTRACT",
          title: "免解压坏包扫描 + 签名校验",
          desc: "直接扫描 RLSDownload 下的 .zip 与 Temp\\，识别缺 install.bat 或解压中断；通过 Windows Installer API 只读提取 MSI 信息，并调用 WinVerifyTrust 验明 ASUSTeK 官方签名。",
          span: "wide",
        },
        {
          id: "cache",
          tag: "DRIFT CHECK",
          title: "版本缓存一致性核对",
          desc: "自动对比 deviceinfo.ini 与 Windows 注册表实际安装版本，一眼识别「明明装完了却仍提示有更新」的缓存漂移。",
        },
        {
          id: "updater",
          tag: "ED25519 SIGNED",
          title: "安装版与便携版双通道签名更新",
          desc: "内置代理与预发布开关、右上角双语更新弹窗。便携版点击更新即可下载新版 .exe、校验 Ed25519 签名与版本号、原子替换（带回滚）并自动重启。",
          span: "wide",
        },
        {
          id: "uac",
          tag: "LEAST PRIVILEGE",
          title: "按需 UAC 提权",
          desc: "日常浏览诊断以普通用户权限运行，仅在重启服务或安装已验签 MSI 时拉起受控的 --elevated-action。",
        },
        {
          id: "export",
          tag: "PRIVACY READY",
          title: "隐私脱敏诊断包导出",
          desc: "一键导出 report.md + snapshot.json 压缩包，自动抹除用户名、计算机名、Windows SID 与 PPID，放心提交 GitHub Issue。",
        },
      ],
    },
    themes: {
      eyebrow: "DUAL AESTHETIC · LIVE PREVIEW",
      title: "电竞光效或克制简约，随你切换",
      subtitle: "点击下方按钮实时预览客户端同款设计系统 —— 切换后会同步作用于当前整个官网（含 3D 能量护盾配色）。",
      modeCyber: "ROG 电竞风",
      modeDark: "简约暗黑",
      modeLight: "简约浅色",
      accentLabel: "强调色",
      accentRed: "炽焰红",
      accentCyan: "赛博青",
      accentViolet: "星耀紫",
      motionLabel: "动态光效",
      motionFull: "完整动效",
      motionReduced: "静态降帧",
      previewTitle: "安全守卫已激活",
      previewSubtitle: "无扫描线干扰的切角毛玻璃 HUD，结合 3D 透视地平线与呼吸光晕。",
      previewStatus: "SAFE TO RESTART",
      previewBtnPrimary: "立即体检",
      previewBtnGhost: "导出脱敏报告",
      previewMetrics: [
        { label: "RLS 状态", value: "RUNNING" },
        { label: "异常坏包", value: "0" },
        { label: "缓存一致性", value: "SYNCED" },
      ],
    },
    downloads: {
      eyebrow: "GITHUB RELEASES",
      title: "获取 AC Guardian",
      subtitle: "每次发版均通过 GitHub Actions 构建并附加 SHA256SUMS.txt 与 Ed25519 .sig 签名文件。",
      latestTag: "最新版本",
      publishedPrefix: "发布于",
      viewRelease: "查看完整 Release",
      checksums: "SHA256 校验文件",
      setupTitle: "安装版（推荐）",
      setupBadge: "NSIS Setup",
      setupDesc: "标准 Windows 安装向导，支持开始菜单快捷方式与应用内无缝签名更新。",
      setupPerks: [
        "体积极小，约 3.4 MB",
        "支持 Tauri Ed25519 自动签名更新",
        "干净卸载，自定义本地数据目录与迁移",
      ],
      setupBtn: "下载 setup.exe",
      portableTitle: "便携版（免安装）",
      portableBadge: "Single EXE",
      portableDesc: "单文件即开即用，适合放在 U 盘或工具箱目录；现已支持原地验签自替换更新。",
      portablePerks: [
        "无需安装，无注册表残留",
        "v0.1.4+ 原地 Ed25519 验签自替换并重启",
        "支持失败自动回滚与启动清理旧文件",
      ],
      portableBtn: "下载 portable.exe",
      portableZipLink: "或下载 portable.zip 压缩包",
      changelogTitle: "当前版本更新摘要",
      changelogFallbackNotice: "离线或 API 限频时展示最近一次已知发版信息。",
    },
    faq: {
      eyebrow: "FAQ",
      title: "常见问题",
      items: [
        {
          q: "AC Guardian 会一直驻留后台占用内存吗？",
          a: "不会。默认启动为手动检测模式，零后台轮询，打开诊断完即可关闭；只有在你手动开启 Watchdog 实时守护时才会监听日志。",
        },
        {
          q: "为什么安全守卫有时候会阻止重启 ROG Live Service？",
          a: "如果检测到 msiexec.exe 正在运行、服务派生了子进程或疑似 BIOS/固件刷新，强行重启可能损坏组件甚至影响设备，因此工具会主动拦截并提示等待完成。",
        },
        {
          q: "便携版怎么更新？会悄悄装成安装版吗？",
          a: "从 v0.1.4 起，程序通过检测同目录是否存在 uninstall.exe 自动区分模式。便携版会直接下载新版 portable.exe，完成 Ed25519 签名与版本号校验后原地替换当前文件并自动重启，绝不会静默变成安装版。",
        },
        {
          q: "这个工具是华硕官方出品的吗？",
          a: "不是。AC Guardian 是独立的 MIT 开源社区项目，与华硕电脑（ASUSTeK Computer Inc.）没有任何隶属、授权或赞助关系。",
        },
      ],
    },
    footer: {
      tagline: "轻量、透明、可审计的 Armoury Crate 诊断与安全修复工具。",
      disclaimer:
        "免责声明：AC Guardian 为独立社区开源项目，与 ASUSTeK Computer Inc.（华硕电脑）无任何隶属、背书或赞助关系。Armoury Crate、ROG 为其各自所有者的商标。",
      linksTitle: "项目链接",
      licenseNote: "基于 MIT 许可证开源 · 网站部署于 GitHub Pages",
    },
  },
  "en-US": {
    nav: {
      caseStudy: "Incident & Demo",
      features: "Features",
      themes: "Themes",
      downloads: "Download",
      faq: "FAQ",
      github: "GitHub",
      motionOn: "Motion On",
      motionOff: "Reduced",
    },
    hero: {
      eyebrow: "RUST · TAURI V2 · WINDOWS 10/11 X64",
      titleLine1: "Unstick Armoury Crate",
      titleAccent: "99% Hangs & Grey Buttons",
      subtitle:
        "An open-source diagnostic and safe auto-repair tool for ASUS Armoury Crate. Detects broken packages missing install.bat, safely restarts ROG Live Service under strict guards, and ships Ed25519-signed updates for both installer and portable builds.",
      primaryBtn: "Download Setup",
      secondaryBtn: "Download Portable",
      portableNote: "Single-file portable mode now supports Ed25519-verified in-place self-updates",
      metaPlatform: "Windows 10/11 x64",
      metaLicense: "MIT License",
      metaVersion: "Latest",
      metaLatestPrefix: "Release",
      sceneStatus: "SHIELD READY · MANUAL",
      stats: [
        { label: "Installer Size", value: "~3.4 MB" },
        { label: "Default Polling", value: "0%" },
        { label: "Verification", value: "Ed25519 + WinVerifyTrust" },
      ],
    },
    caseStudy: {
      eyebrow: "REAL-WORLD INCIDENT · 74269.ZIP",
      title: "Why Does Update Freeze at 99%?",
      subtitle:
        "Based on a real PRIME Z790-P WIFI hang: the network was fine — ASUS shipped a package missing install.bat, leaving the progress reporter stuck in an infinite 99% loop.",
      steps: [
        {
          time: "14:52:38",
          tag: "OK",
          title: "uninstall.bat Succeeded",
          desc: "ROG Live Service removed the previous AniMeVisionFont_MB package and prepared to install the new build.",
          tone: "ok",
        },
        {
          time: "14:52:39",
          tag: "MISS",
          title: "install.bat Missing",
          desc: "Cached 74269.zip contained the .msi and uninstall.bat, but omitted install.bat so installation halted.",
          tone: "err",
        },
        {
          time: "14:52:40+",
          tag: "LOOP",
          title: "UI Frozen at 99%",
          desc: "The reporter thread spammed MSG_TYPE_UPDATE_PERCENTAGE : 1,99 (19,774+ times), greying out every button.",
          tone: "warn",
        },
        {
          time: "SAFE FIX",
          tag: "PASS",
          title: "Guard Checks → Safe Restart",
          desc: "After confirming no active msiexec, child process, or BIOS flash, safely restart and verify the signed MSI.",
          tone: "info",
        },
      ],
      demoTitle: "Interactive Diagnostic Console",
      demoBadgeIdle: "IDLE · MANUAL",
      demoBadgeHung: "FAULT · STUCK 99%",
      demoBadgeChecking: "CHECKING GUARDS…",
      demoBadgeSafe: "SAFE TO RESTART",
      demoBadgeRecovered: "RECOVERED",
      demoBtnSimulate: "Simulate 99% Hang",
      demoBtnRestart: "Safe Restart Service",
      demoBtnReset: "Reset",
      demoProgressLabel: "ROGLiveService Progress Loop",
      demoGuardTitle: "Safety Guard Checks",
      demoGuards: [
        { id: "msiexec", label: "No active msiexec.exe", detail: "Confirms no MSI transaction is running" },
        { id: "child", label: "No RLS child process", detail: "ROGLiveService.exe has no spawned worker" },
        { id: "rls", label: "No RLSDownload binary", detail: "Nothing is executing from cache folder" },
        { id: "bios", label: "No firmware / BIOS flash", detail: "Prevents interrupting a critical update" },
      ],
      demoLogInit: "[READY] Manual mode active. Click 'Simulate 99% Hang' to walk through a real incident.",
      demoLogHung: [
        "[14:52:38] [RLS] Running uninstall.bat for AniMeVisionFont_MB 2.1.0 -> ExitCode 0",
        "[14:52:39] [ZIP] 74269.zip missing entry: install.bat (MSI found: AniMeVisionFont_MB.msi)",
        "[14:52:40] [WARN] MSG_TYPE_UPDATE_PERCENTAGE : 1,99, ALL MB (repeated 19,774 times)",
        "[14:52:41] [ALERT] UI locked in UPDATING state with no active installer process.",
      ],
      demoLogRecover: [
        "[GUARD] Checking msiexec.exe -> NONE | RLS child -> NONE | RLSDownload -> NONE | BIOS -> FALSE",
        "[GUARD] All safety guards PASSED. Restart cooldown ready.",
        "[UAC] Elevated action: Restart-Service 'ROG Live Service'",
        "[OK] Service restarted cleanly. Update Center buttons unlocked.",
        "[SIGN] AniMeVisionFont_MB.msi Authenticode verified: ASUSTeK Computer Inc.",
      ],
      demoDisclaimer: "Interactive browser simulation modeled on a real log pattern. Does not access your PC.",
    },
    features: {
      eyebrow: "CORE ARCHITECTURE",
      title: "Engineered for Safety and Zero Bloat",
      subtitle: "Quiet until you need it — no background nagging, no guesswork, no blind service kills.",
      items: [
        {
          id: "watchdog",
          tag: "ZERO POLLING",
          title: "Manual by Default · Hot-Toggle Watchdog",
          desc: "Zero background polling on launch. Toggle real-time log monitoring on or off anytime in Settings without restarting the app, with smart close-to-tray behavior.",
          span: "wide",
        },
        {
          id: "guards",
          tag: "SAFETY FIRST",
          title: "Four-Layer Safety Guardrails",
          desc: "Refuses to restart while msiexec.exe, RLS child processes, RLSDownload binaries, or suspected firmware/BIOS flashes are active, backed by cooldown throttling.",
        },
        {
          id: "inspector",
          tag: "NO EXTRACT",
          title: "Non-Extracting Package Inspector",
          desc: "Scans RLSDownload .zip archives and Temp\\ without extraction to catch missing install.bat or corrupt files. Reads MSI metadata read-only and verifies ASUSTeK signatures via WinVerifyTrust.",
          span: "wide",
        },
        {
          id: "cache",
          tag: "DRIFT CHECK",
          title: "Version Cache Sync Check",
          desc: "Compares deviceinfo.ini against installed Windows registry versions to expose stale cache drift immediately.",
        },
        {
          id: "updater",
          tag: "ED25519 SIGNED",
          title: "Dual-Channel Signed Auto-Update",
          desc: "Optional proxy, pre-release toggle, and bilingual top-right update toast. Portable builds download, verify Ed25519 signature + version comment, atomically self-replace (with rollback), and relaunch.",
          span: "wide",
        },
        {
          id: "uac",
          tag: "LEAST PRIVILEGE",
          title: "On-Demand UAC Elevation",
          desc: "Runs as a standard user for diagnostics. Elevates via --elevated-action only when restarting services or installing a verified MSI.",
        },
        {
          id: "export",
          tag: "PRIVACY READY",
          title: "Sanitized Diagnostics Export",
          desc: "Creates a .zip bundle (report.md + snapshot.json) with usernames, computer names, SIDs, and PPIDs redacted for safe sharing on GitHub Issues.",
        },
      ],
    },
    themes: {
      eyebrow: "DUAL AESTHETIC · LIVE PREVIEW",
      title: "Cyber HUD or Minimal Calm",
      subtitle: "Preview the exact app design tokens live — switching updates this entire page and the 3D energy shield palette instantly.",
      modeCyber: "ROG Cyber",
      modeDark: "Minimal Dark",
      modeLight: "Minimal Light",
      accentLabel: "Accent",
      accentRed: "Crimson Red",
      accentCyan: "Cyber Cyan",
      accentViolet: "Pulse Violet",
      motionLabel: "Motion",
      motionFull: "Full Glow",
      motionReduced: "Reduced",
      previewTitle: "Safety Guard Active",
      previewSubtitle: "Chamfered frosted-glass HUD with a 3D perspective grid and breathing glow — zero scanlines.",
      previewStatus: "SAFE TO RESTART",
      previewBtnPrimary: "Run Scan",
      previewBtnGhost: "Export Bundle",
      previewMetrics: [
        { label: "RLS Status", value: "RUNNING" },
        { label: "Bad Packages", value: "0" },
        { label: "Cache Sync", value: "SYNCED" },
      ],
    },
    downloads: {
      eyebrow: "GITHUB RELEASES",
      title: "Get AC Guardian",
      subtitle: "Every release is built via GitHub Actions with SHA256SUMS.txt and Ed25519 .sig signatures.",
      latestTag: "Latest",
      publishedPrefix: "Released",
      viewRelease: "View Release Notes",
      checksums: "SHA256 Checksums",
      setupTitle: "Installer (Recommended)",
      setupBadge: "NSIS Setup",
      setupDesc: "Standard Windows setup with Start Menu shortcuts and seamless in-app signed updates.",
      setupPerks: [
        "Tiny footprint (~3.4 MB)",
        "Tauri Ed25519 signed in-app updates",
        "Custom local data directory with safe migration",
      ],
      setupBtn: "Download setup.exe",
      portableTitle: "Portable (No Install)",
      portableBadge: "Single EXE",
      portableDesc: "Run straight from any folder or USB drive with in-place Ed25519-verified self-replacement.",
      portablePerks: [
        "Zero installation, no Start Menu clutter",
        "v0.1.4+ in-place signed self-replace & relaunch",
        "Automatic .old backup rollback & startup cleanup",
      ],
      portableBtn: "Download portable.exe",
      portableZipLink: "Or grab portable.zip archive",
      changelogTitle: "Release Highlights",
      changelogFallbackNotice: "Showing cached release metadata when offline or rate-limited.",
    },
    faq: {
      eyebrow: "FAQ",
      title: "Frequently Asked Questions",
      items: [
        {
          q: "Does AC Guardian stay running in the background?",
          a: "No. It defaults to manual checks with zero background polling. It only watches logs in real time if you enable Watchdog in Settings.",
        },
        {
          q: "Why might Safety Guard block restarting ROG Live Service?",
          a: "If msiexec.exe, an RLS child process, or a suspected BIOS/firmware flash is active, restarting could corrupt an update. AC Guardian pauses the action until it finishes safely.",
        },
        {
          q: "Will updating the portable build overwrite it with the installer?",
          a: "No. Starting in v0.1.4, AC Guardian checks for uninstall.exe next to the binary. Portable builds download the signed portable.exe, verify Ed25519 + version metadata, replace themselves in place, and relaunch.",
        },
        {
          q: "Is AC Guardian affiliated with ASUS?",
          a: "No. AC Guardian is an independent MIT-licensed community project and is not affiliated with, endorsed by, or sponsored by ASUSTeK Computer Inc.",
        },
      ],
    },
    footer: {
      tagline: "Lightweight, transparent, auditable diagnostics for Armoury Crate.",
      disclaimer:
        "Disclaimer: AC Guardian is an independent community project and is not affiliated with, endorsed by, or sponsored by ASUSTeK Computer Inc. Armoury Crate and ROG are trademarks of their respective owners.",
      linksTitle: "Links",
      licenseNote: "Open source under MIT · Hosted on GitHub Pages",
    },
  },
};

export function extractNotesForLang(body: string, lang: Lang): string {
  if (!body.trim()) return "";
  const marker =
    lang === "zh-CN"
      ? /<!--\s*lang:zh-CN\s*-->([\s\S]*?)<!--\s*\/lang:zh-CN\s*-->/i
      : /<!--\s*lang:en\s*-->([\s\S]*?)<!--\s*\/lang:en\s*-->/i;
  const match = body.match(marker);
  if (match?.[1]?.trim()) {
    return match[1].trim();
  }
  return body.replace(/<!--[\s\S]*?-->/g, "").trim();
}
