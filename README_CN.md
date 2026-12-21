# AC Guardian

[![CI](https://github.com/bearben2575/ac-guardian/actions/workflows/ci.yml/badge.svg)](https://github.com/bearben2575/ac-guardian/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/bearben2575/ac-guardian?include_prereleases&sort=semver)](https://github.com/bearben2575/ac-guardian/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6.svg)](https://github.com/bearben2575/ac-guardian/releases/latest)

[English](./README.md) · [官方网站](https://bearben2575.github.io/ac-guardian/)

轻量、开源（**MIT**）的 **ASUS Armoury Crate（奥创中心）** 更新假死检测与安全修复工具，基于 **Rust + Tauri v2 + React 18** 构建。

> **免责声明**：AC Guardian 为独立社区开源项目，与华硕电脑（ASUSTeK Computer Inc.）无任何隶属、授权或赞助关系。

## 下载使用

前往 [**GitHub Releases**](https://github.com/bearben2575/ac-guardian/releases/latest) 下载最新的 Windows x64 安装版（`*-setup.exe`）或便携版（`*-portable.exe` / `*-portable.zip`），可对照同页附带的 `SHA256SUMS.txt` 校验文件完整性。

## 解决什么问题？

当你遇到 Armoury Crate 更新**卡在 99% / 正在安装**、所有更新按钮变成灰色无法点击时，常见原因是：
- `ROG Live Service` 后台更新线程因下载包缺陷（例如 `RLSDownload` 中某个 `.zip` 含 `uninstall.bat` + `.msi`，但**漏打包了 `install.bat`**）卡住；
- 进度上报线程仍持续死循环刷 `MSG_TYPE_UPDATE_PERCENTAGE : 1,99`，导致 UI 锁死在 `UPDATING`。

## 核心功能

- **默认手动检测（支持热切换实时守护）**：启动时零后台轮询；可在「设置」中随时一键开启/关闭 Watchdog，无需重启软件。
- **严格安全守卫**：重启 `ROG Live Service` 前强制校验是否存在 `msiexec.exe`、服务子进程、`RLSDownload` 目录活跃进程或疑似固件/BIOS 刷新，并内置冷却期防循环重启。
- **坏包扫描器（免解压）**：扫描 `RLSDownload` 下的 `.zip` 与 `Temp\`，自动识别缺失 `install.bat`、解压不完整或归档损坏；通过 Windows Installer API 只读解析 MSI 元数据并调用 `WinVerifyTrust` 校验 **ASUSTeK 官方数字签名**。
- **版本缓存一致性核对**：对比 `deviceinfo.ini` 与注册表实际安装版本，发现“已装新版但缓存未刷新”。
- **按需 UAC 提权**：平时以普通用户运行；仅在启停/重启服务或确认安装 MSI 时弹出 UAC 提权执行。
- **双风格三主题一键切换**：
  - **ROG 电竞风（`ROG Cyber`）**：深黑曜石毛玻璃切角卡片、3D 透视滚动地平线网格、斜向速度纹、双色呼吸氛围光晕、HUD 边角折线、标题栏流光灯带，支持红/青/紫强调色与「静态 / 降帧」开关；
  - **简约暗黑（`Minimal Dark`）** 与 **简约浅色（`Minimal Light`）**：柔和圆角、零炫光干扰。
- **隐私脱敏诊断导出**：导出 `.zip`（`report.md` + `snapshot.json`），自动抹除用户名、计算机名、Windows SID、PPID，方便安全上传到 GitHub Issue 或社区论坛。
- **中英双语界面**：`zh-CN` / `en-US`（跟随系统或手动切换）。
- **GitHub 自动更新**：内置检查更新、Release Notes 展示、预发布开关、代理地址配置（方便国内网络），并支持 `tauri-plugin-updater` Ed25519 签名一键原地更新。

## 开发与打包

```powershell
npm install
npm run tauri dev
```

运行测试与打包：

```powershell
npm run build
cd src-tauri
cargo test --lib
cargo clippy --all-targets -- -D warnings
cd ..
npm run package
```

## 开源许可

[MIT](./LICENSE)
