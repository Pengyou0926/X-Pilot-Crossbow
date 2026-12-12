<div align="center">
  <a href="https://pengyou0926.github.io/X-Pliot-Crossbow/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./design/logo/current/app-icon-dark.svg" />
      <img width="64" src="./design/logo/current/app-icon.svg" alt="X-Pliot Crossbow" />
    </picture>
  </a>
  <h1>X-Pliot Crossbow</h1>
  <p>See every connection clearly — an open-source proxy client for macOS, Windows, and Linux.</p>
  <p>
    <a href="https://pengyou0926.github.io/X-Pliot-Crossbow/">Website</a> ·
    <a href="https://pengyou0926.github.io/X-Pliot-Crossbow/features">Features</a> ·
    <a href="https://pengyou0926.github.io/X-Pliot-Crossbow/guide">Documentation</a> ·
    <a href="https://github.com/Pengyou0926/X-Pliot-Crossbow/releases/latest">Releases</a>
  </p>
  <p>English | <a href="./README.zh-CN.md">简体中文</a></p>
</div>

> Forked from the original repository: [Richard-Zhang1019/Crossbow](https://github.com/Richard-Zhang1019/Crossbow). Huge thanks to the original author and all contributors.

Crossbow is built with **Tauri 2**, **React**, and **Rust**, supporting the **mihomo** and **sing-box** dual cores. It brings subscriptions, node selection, system proxy, TUN, diagnostics, overrides, and live traffic monitoring into one clean interface, with real-time up/down speeds in the menu bar / tray.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-overview-en-dark.png" />
  <img alt="Crossbow Overview workbench" src="./apps/site/public/app-overview-en-light.png" />
</picture>

**Current version:** [v1.0.0](https://github.com/Pengyou0926/X-Pliot-Crossbow/releases/tag/v1.0.0).

Provides the Windows x64 build with a controlled TUN service while preserving upstream macOS and Linux support.

## Additions & Improvements

- **Silent autostart on login**: Starts hidden in the system tray at login; fixes dropped `--autostart` flags across Windows UAC/de-elevation handoffs, duplicate startup entries, and second-instance window popups during autostart.
- **Auto-start core on launch**: Added an "Auto-start core on launch" toggle under **Settings → General → System** to automatically launch the configured proxy core in the background on startup or login.
- **Windows tray left double-click to open window**: Left double-clicking the Windows system tray icon opens the main window while keeping the right-click context menu intact.
- **Hardened Windows single-instance PID check**: Validates the executable image name of any live `app.pid` process on Windows so stale or recycled PIDs cannot block startup.

![General Settings (Silent Autostart & Auto-Start Core)](./docs/screenshots/settings-general.png)

## Highlights

- **Visible connection path & live workbench** — The Overview page displays the full route from your device through routing rules to the active exit node, alongside live traffic charts and independent System Proxy / TUN toggles.
- **7-step dependency diagnostics & self-healing** — Checks core, controller API, rendered config, mixed port, system proxy, connectivity, and DNS in dependency order, surfacing the first real blocker and recovering across Wi-Fi/hotspot switches and sleep/wake.
- **Dual cores & node probes** — Hot-switch between `mihomo` and `sing-box` with compatibility preflight; run cancellation-aware unified delay tests and probe YouTube / X / Google / GitHub reachability directly.
- **Sandboxed override chain & auto snapshots** — Transform subscriptions with pure JS scripts or Merge patches, dry-run on save, fall back safely on error, and keep the last 5 automatic snapshots for device migration or rollback.
- **System proxy snapshot guard** — Snapshots original network settings before takeover and restores them cleanly on exit, crash, or force-quit, with no repeated admin prompts when toggling the system proxy.
- **Quiet daily ergonomics** — Fixed-width up/down rates and quick node switching in the macOS menu bar / tray, lightweight mode to release WebView memory when closed, and an in-app issue-reporting entry with sanitized diagnostics.

<details>
<summary>More screenshots (Nodes, Diagnostics, Overrides)</summary>

**Nodes & reachability probes**
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-nodes-en-dark.png" />
  <img alt="Crossbow Nodes view" src="./apps/site/public/app-nodes-en-light.png" />
</picture>

**7-step diagnostics**
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-diagnostics-en-dark.png" />
  <img alt="Crossbow Diagnostics view" src="./apps/site/public/app-diagnostics-en-light.png" />
</picture>

**Overrides sandbox**
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-override-en-dark.png" />
  <img alt="Crossbow Configuration Overrides view" src="./apps/site/public/app-override-en-light.png" />
</picture>

</details>

## Install & use

| Platform | Package | Notes |
|---|---|---|
| Windows x64 | [Download installer](https://github.com/Pengyou0926/X-Pliot-Crossbow/releases/download/v1.0.0/X-Pliot-Crossbow_1.0.0_x64-Setup.exe) | Verify against `SHA256SUMS.txt` on [GitHub Releases](https://github.com/Pengyou0926/X-Pliot-Crossbow/releases/latest) |

> Official binaries and release notes are published on [GitHub Releases](https://github.com/Pengyou0926/X-Pliot-Crossbow/releases/latest) with `SHA256SUMS.txt`. You can check for updates inside the app under **Settings → Logs & updates** (`main` may contain unreleased changes; third-party notices are in [THIRD-PARTY-NOTICES](docs/THIRD-PARTY-NOTICES.md)).

### Quick start

1. **Import & pick a node** — Import a subscription URL or local config file, then pick a node on the **Nodes** page (or switch nodes and check latency from the tray menu).
2. **Enable takeover** — Toggle **System proxy** on the **Overview** page for everyday browser/app traffic, or enable **TUN** to capture apps that ignore system proxy settings.
3. **Avoid conflicts** — System proxy and TUN can run together and are controlled independently. First-time TUN enablement requests admin authorization; turn off other proxies' or VPNs' TUN first to prevent routing conflicts.

### Platform notes

- **macOS**: Configs and logs are stored in `~/Library/Application Support/com.richard.crossbow/` (data from legacy `com.crossbow.app` migrates automatically; backing up before upgrading is recommended). Before testing advanced network changes, review [TUN offline recovery](docs/TUN-RECOVERY.md).
- **Windows**: Under active development; TUN uses the controlled system service bundled with the installer. Field verification steps and network caveats are documented in [Windows testing](docs/WINDOWS-TESTING.md).
- **Linux (experimental)**: Staged adaptation for **CachyOS x86_64 + niri/Wayland** (HTTP/SOCKS works independently; optional mihomo TUN service refuses takeover when conflicting proxies, VPNs, or policy routes exist; system proxy, AppImage/DEB, and auto-update are not available yet). See [Linux testing](docs/LINUX-TESTING.md) and [Linux network takeover](docs/LINUX-NETWORK.md).

## Development

Requires **Node.js 20+**, **pnpm**, and **Rust stable** (local macOS builds also need Xcode Command Line Tools).

```bash
pnpm install
pnpm tauri dev
pnpm --filter @crossbow/site build
```

Point to a local core binary during desktop development if needed, or create a local unsigned bundle without release updater artifacts:

```bash
CROSSBOW_MIHOMO_BIN=/path/to/mihomo pnpm tauri dev

cd apps/desktop
pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

Repository layout:

```text
crates/crossbow-core  shared config, override, diagnostics, and storage logic
apps/desktop          macOS / Windows / Linux desktop app (Tauri 2 + React)
apps/service          privileged TUN helper service (Windows / Linux)
apps/site             product website & documentation (Astro / Netlify)
apps/ios              iOS project skeleton
docs                  architecture, verification, release, and recovery guides
```

Architecture and maintainer docs: [DESIGN](docs/DESIGN.md) · [DESIGN-SYSTEM](docs/DESIGN-SYSTEM.md) · [MVP](docs/MVP.md) · [ROADMAP](docs/ROADMAP.md) · [RELEASE](docs/RELEASE.md) · [MIHOMO-CONTROL](docs/MIHOMO-CONTROL.md).

## Anonymous usage statistics

On desktop versions that support usage statistics, this feature is enabled by default. Crossbow sends only the date, platform, app version, and a random identifier that changes daily. The identifier is used only to deduplicate daily reports and cannot track an installation across days.

Reports do not include subscription URLs, proxy nodes, browsing history, account details, or hardware identifiers. The metrics database does not store IP addresses. You can turn reporting off at any time in **Settings → Application & updates → Anonymous usage statistics**.

## Thanks to all contributors

<a href="https://github.com/Richard-Zhang1019/Crossbow/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=Richard-Zhang1019/Crossbow" alt="Contributors" />
</a>

## License

MIT — see [LICENSE](LICENSE). `mihomo` and `sing-box` run as separate sidecar processes (not linked) and remain under their own licenses.
