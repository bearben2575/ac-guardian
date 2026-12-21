# 更新日志

本文件记录 AC Guardian 的重要变更内容。

## [0.1.4] - 2026-12-21

### 新增
- **便携版原地签名自替换更新**：`package.ps1` 使用 Ed25519 私钥为 `ac-guardian-<version>-windows-x64-portable.exe` 生成 `.sig`（绑定 `--app-version`），`release.yml` 在 `latest.json` 中同步写入 `windows-x86_64-portable` 条目。
- **自动识别便携版与安装版**：同目录无 `uninstall.exe` 即识别为便携版；便携版点击「立即下载并安装」会直接下载新版 `portable.exe`、校验 Ed25519 签名与版本号、原子替换当前可执行文件（带 `.old` 备份与失败回滚）、退出释放单实例锁后自动重启，并在下次启动时自动清理残留 `.old` / `.tmp`。
- **关于页显示运行模式与路径**：新增 `便携版 / 安装版` 标签与当前 `Executable` 完整路径，手动下载按钮也会自动匹配对应包（`portable.exe` / `setup.exe`）。

## [0.1.3] - 2026-12-20

### 新增
- **更新日志中英双语展示**：新增 `CHANGELOG_CN.md`，并在发布流程中生成带语言分区的双语 Release 正文；中文界面自动展示中文更新日志，英文界面自动展示英文更新日志（同步应用于「关于与更新」页面与右上角新版本提示弹窗）。

### 变更
- 发布旧版本（无语言标记的 Release）时，界面自动回退展示完整更新日志。

## [0.1.2] - 2026-12-20

### 新增
- **右上角新版本提示弹窗**：检测到未被跳过的新版本且当前不在「关于与更新」页时，标题栏下方右上角滑出主题适配提示框，显示版本号、更新日志首行摘要及「查看更新」「跳过此版本」和关闭按钮（遵循动态光效开关）。

### 变更
- **优化 GitHub Release 构建速度**：`release.yml` 切换为 `./scripts/package.ps1 -SkipTests`，避免在发版流程中重复执行 `debug` 编译与测试；`ci.yml` 继续在每次 push / PR 时运行前端构建、单元测试和 `clippy`。

### 修复
- 在 `release.yml` 中增加空 `plugins.updater.pubkey` 防护，避免私钥存在但公钥为空时导致打包失败。
- 收紧启动自动检查更新逻辑，仅在确有新版本且未被跳过时才记录提示状态。

## [0.1.1] - 2026-12-20

### 新增
- **自定义本地数据路径与安全迁移**：在「设置 → 本地数据路径」中可更改 `config.json`、`history.json` 与 `logs/` 的存放位置。迁移前逐文件复制并校验大小，校验通过后原子更新引导指针（`%APPDATA%\ac-guardian\data_dir.txt`）并清理旧文件（支持跨盘迁移与恢复默认）。
- **自动生成 `latest.json`**：GitHub Release 流程自动将 `.sig` 对齐为 `ac-guardian-<version>-windows-x64-setup.exe.sig` 并生成 `latest.json`。
- **内置 Ed25519 更新公钥**：`tauri.conf.json` 已写入签名公钥，配置 GitHub Secret `TAURI_SIGNING_PRIVATE_KEY` 后即可启用应用内签名原地更新。

### 修复
- 将设置中的 `update_proxy` 代理配置传入 `app.updater_builder()`，修复配了代理时能检查更新但下载超时的问题。
- 在「关于与更新」页面补充预发布版说明（预发布版不走 `latest.json`，提示跳转 GitHub 手动下载）。

## [0.1.0] - 2026-12-20

### 新增
- 首个开源版本 **AC Guardian**（Rust + Tauri v2 + React 18 + TypeScript）。
- 默认手动检测模式，可在设置中热启停 `ROG Live Service` 实时日志守护（Watchdog）。
- 严格安全守卫校验（`msiexec.exe`、服务子进程、`RLSDownload` 活跃进程、固件刷新提示、重启冷却限频）。
- 免解压扫描 `RLSDownload` `.zip` 与 `Temp\` 坏包（识别缺失 `install.bat`、解压不全、归档损坏）。
- 只读解析 MSI 元数据（`MsiOpenDatabaseW`）并通过 `WinVerifyTrust` 校验华硕 `ASUSTeK` 官方数字签名。
- 对比 `deviceinfo.ini` 与注册表实际安装版本，发现版本缓存不一致。
- 按需 UAC 提权（`--elevated-action`）执行服务控制与已验签 MSI 安装。
- 动态 32×32 RGBA 状态环托盘图标、桌面通知与智能关闭窗口行为。
- 隐私脱敏诊断包导出（`.zip`，含 `report.md` 与 `snapshot.json`）。
- 三套主题：**ROG 电竞风（`ROG Cyber`）**（毛玻璃切角 HUD、3D 透视滚动网格、斜向速度纹、双色呼吸光晕、标题栏流光灯带、红/青/紫强调色与动态光效开关）、**简约暗黑** 与 **简约浅色**。
- 中英双语界面（`zh-CN` / `en-US`）与 GitHub Releases 更新检查器。
- GitHub Actions CI/Release 工作流、Issue 模板（含坏包上报）与 `scripts/package.ps1`。

### 修复
- 修复 `.main-content` Flexbox 纵向布局下多卡片被压缩裁切、无法滚动的问题。
- 修复 `ROG 电竞风` 主题预览色块未随当前强调色实时联动的问题。
- 移除 `ROG 电竞风` 背景扫描线与扫光条，画面更干净利落。
