<div align="center">
  <a href="https://pengyou0926.github.io/X-Pilot-Crossbow/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./design/logo/current/app-icon-dark.svg" />
      <img width="64" src="./design/logo/current/app-icon.svg" alt="X-Pilot Crossbow" />
    </picture>
  </a>
  <h1>X-Pilot Crossbow</h1>
  <p>See every connection clearly — an open-source tri-core proxy client for Windows and Linux.</p>
  <p>
    <a href="https://pengyou0926.github.io/X-Pilot-Crossbow/">Website</a> ·
    <a href="https://pengyou0926.github.io/X-Pilot-Crossbow/features">Features</a> ·
    <a href="https://pengyou0926.github.io/X-Pilot-Crossbow/guide">Documentation</a> ·
    <a href="https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/latest">Releases</a>
  </p>
  <p>English | <a href="./README.zh-CN.md">简体中文</a></p>
</div>

> Forked from the original repository: [Richard-Zhang1019/Crossbow](https://github.com/Richard-Zhang1019/Crossbow). Huge thanks to the original author and all contributors.

X-Pilot Crossbow is built with **Tauri 2**, **React**, and **Rust**, supporting **three proxy cores**: **Concord (bundled default)**, **mihomo**, and **sing-box**. It brings subscriptions, node selection, **MITM & Modules (Concord)**, system proxy, TUN, diagnostics, overrides, and live traffic monitoring into one clean interface, with real-time up/down speeds in the menu bar / tray.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-overview-en-dark.png" />
  <img alt="X-Pilot Crossbow Overview workbench" src="./apps/site/public/app-overview-en-light.png" />
</picture>

- **Latest release:** [v1.1.0](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/tag/v1.1.0) (ships **Concord `v0.1.0+3`** as the default bundled core with MITM & module support; `mihomo` and `sing-box` remain downloadable and hot-switchable in-app).
- **Legacy v1.0.0 preserved:** Prefer the original `mihomo`-default build? [v1.0.0](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/tag/v1.0.0) remains permanently available on GitHub Releases.

Provides the Windows x64 installer (with controlled TUN service) and experimental Linux x86_64 archive.

## What's New in v1.1.0

- **Tri-core engine architecture (Concord default + mihomo + sing-box)**: Bundles **Concord `v0.1.0+3`** out of the box as the default core, while preserving one-click in-app SHA-256 verified downloads and hot-switching for **mihomo** and **sing-box**.
- **MITM & Modules workbench (Concord)**: Unlocks a dedicated **MITM & Modules** page when using Concord:
  - Toggle MITM decryption, skip certificate verification, customize CA paths, and edit hostname matching rules;
  - Generate or import Root CA certificates and install/remove trust in the OS store with quick status inspection;
  - Import and toggle popular module formats (Surge `.sgmodule`, Loon plugins, Quantumult X rewrites, Stash `.stoverride`) in one place.
- **Silent autostart on login**: Starts hidden in the system tray at login; fixes dropped `--autostart` flags across Windows UAC/de-elevation handoffs, duplicate startup entries, and second-instance window popups during autostart.
- **Auto-start core on launch**: Added an "Auto-start core on launch" toggle under **Settings → General → System** to automatically launch the configured proxy core in the background on startup or login.
- **Windows tray left double-click & hardened PID check**: Left double-clicking the tray icon opens the main window (right-click keeps the context menu), and `app.pid` validation verifies executable image names to resist recycled PIDs.

![General Settings (Silent Autostart & Auto-Start Core)](./docs/screenshots/settings-general.png)

## Highlights

- **Visible connection path & live workbench** — The Overview page displays the full route from your device through routing rules to the active exit node, alongside live traffic charts and independent System Proxy / TUN toggles.
- **7-step dependency diagnostics & self-healing** — Checks core, controller API, rendered config, mixed port, system proxy, connectivity, and DNS in dependency order, surfacing the first real blocker and recovering across Wi-Fi/hotspot switches and sleep/wake.
- **Tri-core hot switch & node probes** — Hot-switch across `Concord`, `mihomo`, and `sing-box` with compatibility preflight; run cancellation-aware unified delay tests and probe YouTube / X / Google / GitHub reachability directly.
- **MITM decryption & module ecosystem** — Import `.sgmodule`, `.stoverride`, Loon, and QX modules under Concord and manage CA trust seamlessly alongside sandboxed JS / Merge overrides.
- **Sandboxed override chain & auto snapshots** — Transform subscriptions with pure JS scripts or Merge patches, dry-run on save, fall back safely on error, and keep the last 5 automatic snapshots for device migration or rollback.
- **System proxy snapshot guard** — Snapshots original network settings before takeover and restores them cleanly on exit, crash, or force-quit, with no repeated admin prompts when toggling the system proxy.
- **Quiet daily ergonomics** — Quick node switching and latency checks from the tray menu, lightweight mode to release WebView memory when closed, and an in-app issue-reporting entry with sanitized diagnostics.

<details>
<summary>More screenshots (Nodes, Diagnostics, Overrides)</summary>

**Nodes & reachability probes**
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-nodes-en-dark.png" />
  <img alt="X-Pilot Crossbow Nodes view" src="./apps/site/public/app-nodes-en-light.png" />
</picture>

**7-step diagnostics**
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-diagnostics-en-dark.png" />
  <img alt="X-Pilot Crossbow Diagnostics view" src="./apps/site/public/app-diagnostics-en-light.png" />
</picture>

**Overrides sandbox**
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-override-en-dark.png" />
  <img alt="X-Pilot Crossbow Configuration Overrides view" src="./apps/site/public/app-override-en-light.png" />
</picture>

</details>

## Install & use

| Platform | Latest (`v1.1.0`) | Legacy Preserved (`v1.0.0`) | Notes |
|---|---|---|---|
| Windows x64 | [Download installer (v1.1.0)](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/download/v1.1.0/X-Pilot-Crossbow_1.1.0_x64-Setup.exe) | [v1.0.0 installer](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/download/v1.0.0/X-Pilot-Crossbow_1.0.0_x64-Setup.exe) | Verify against `SHA256SUMS.txt` on [GitHub Releases](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases) |
| Linux x86_64 (experimental) | [Download TAR.GZ (v1.1.0)](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/download/v1.1.0/X-Pilot-Crossbow_1.1.0_linux_x86_64.tar.gz) | [v1.0.0 TAR.GZ](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/download/v1.0.0/X-Pilot-Crossbow_1.0.0_linux_x86_64.tar.gz) | Extract and run `./run.sh` as a normal user; manual proxy or optional TUN service |

> Official binaries and release notes are published on [GitHub Releases](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/latest) with `SHA256SUMS.txt` and signed `latest.json`. You can check for updates inside the app under **Settings → Logs & updates** (`main` may contain unreleased changes; full third-party notices and license texts are in [THIRD-PARTY-NOTICES](docs/THIRD-PARTY-NOTICES.md)).

### Quick start

1. **Import & pick a node** — Import a subscription URL or local config file, then pick a node on the **Nodes** page (or switch nodes and check latency from the tray menu).
2. **Enable takeover** — Toggle **System proxy** on the **Overview** page for everyday browser/app traffic, or enable **TUN** to capture apps that ignore system proxy settings.
3. **Switch cores or enable MITM (optional)** — **Concord** is bundled and selected by default, enabling **MITM & Modules**; you can download and hot-switch to **mihomo** or **sing-box** anytime under **Settings → Network & core**.
4. **Avoid conflicts** — System proxy and TUN can run together and are controlled independently. First-time TUN enablement requests admin authorization; turn off other proxies' or VPNs' TUN first to prevent routing conflicts.

### Platform notes

- **Windows**: Under active development; TUN uses the controlled system service bundled with the installer. Field verification steps and network caveats are documented in [Windows testing](docs/WINDOWS-TESTING.md).
- **Linux (experimental)**: Staged adaptation for **CachyOS x86_64 + niri/Wayland** (bundled Concord HTTP/SOCKS explicit proxy works independently; optional mihomo TUN service refuses takeover when conflicting proxies, VPNs, or policy routes exist; system proxy, AppImage/DEB, and auto-update are not available yet). See [Linux testing](docs/LINUX-TESTING.md) and [Linux network takeover](docs/LINUX-NETWORK.md).

## Development

Requires **Node.js 20+**, **pnpm**, and **Rust stable** (local macOS builds also need Xcode Command Line Tools).

```bash
pnpm install
pnpm tauri dev
pnpm --filter @crossbow/site build
```

Point to a local core binary during desktop development if needed, or create a local unsigned bundle without release updater artifacts:

```bash
CROSSBOW_CONCORD_BIN=/path/to/concord pnpm tauri dev
# or mihomo / sing-box
CROSSBOW_MIHOMO_BIN=/path/to/mihomo pnpm tauri dev

cd apps/desktop
pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

Repository layout:

```text
crates/crossbow-core  shared config, MITM & module parser, override, diagnostics, and storage logic
apps/desktop          macOS / Windows / Linux desktop app (Tauri 2 + React)
apps/service          privileged TUN helper service (Windows / Linux)
apps/site             product website & documentation (Astro)
apps/ios              iOS project skeleton
docs                  architecture, verification, license notices, and release guides
```

Architecture and maintainer docs: [DESIGN](docs/DESIGN.md) · [DESIGN-SYSTEM](docs/DESIGN-SYSTEM.md) · [MVP](docs/MVP.md) · [ROADMAP](docs/ROADMAP.md) · [RELEASE](docs/RELEASE.md) · [THIRD-PARTY-NOTICES](docs/THIRD-PARTY-NOTICES.md).

## Anonymous usage statistics

On desktop versions that support usage statistics, this feature is enabled by default. Crossbow sends only the date, platform, app version, and a random identifier that changes daily. The identifier is used only to deduplicate daily reports and cannot track an installation across days.

Reports do not include subscription URLs, proxy nodes, browsing history, account details, or hardware identifiers. The metrics database does not store IP addresses. You can turn reporting off at any time in **Settings → Application & updates → Anonymous usage statistics**.

## Thanks to all contributors

<a href="https://github.com/Richard-Zhang1019/Crossbow/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=Richard-Zhang1019/Crossbow" alt="Contributors" />
</a>

## License & Open-Source Compliance

- **X-Pilot Crossbow source code**: MIT License — see [LICENSE](LICENSE), preserving upstream copyright from [Richard-Zhang1019/Crossbow](https://github.com/Richard-Zhang1019/Crossbow).
- **Third-party proxy cores (separate sidecar processes)**:
  - [Concord](https://github.com/concord-net/concord) (`v0.1.0+3`) — **GPL-3.0**
  - [mihomo](https://github.com/MetaCubeX/mihomo) (`v1.19.32`) — **GPL-3.0**
  - [sing-box](https://github.com/SagerNet/sing-box) (`v1.14.2`) — **GPL-3.0-or-later**
- Each core runs as an unmodified standalone executable launched as a sidecar process over loopback HTTP/RPC (not statically or dynamically linked), maintaining a clean GPL-3.0 aggregate boundary. Complete license texts ([docs/LICENSES/GPL-3.0.txt](docs/LICENSES/GPL-3.0.txt)) and upstream source attributions ([docs/THIRD-PARTY-NOTICES.md](docs/THIRD-PARTY-NOTICES.md)) are included in the repository and bundled inside both Windows and Linux release distributions.
