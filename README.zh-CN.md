<div align="center">
  <a href="https://pengyou0926.github.io/X-Pilot-Crossbow/zh/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./design/logo/current/app-icon-dark.svg" />
      <img width="64" src="./design/logo/current/app-icon.svg" alt="X-Pilot Crossbow" />
    </picture>
  </a>
  <h1>X-Pilot Crossbow</h1>
  <p>让连接，清晰可见 —— 面向 Windows 与 Linux 的开源三内核桌面代理客户端。</p>
  <p>
    <a href="https://pengyou0926.github.io/X-Pilot-Crossbow/zh/">官网</a> ·
    <a href="https://pengyou0926.github.io/X-Pilot-Crossbow/zh/features">功能详解</a> ·
    <a href="https://pengyou0926.github.io/X-Pilot-Crossbow/zh/guide">使用文档</a> ·
    <a href="https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/latest">发布版本</a>
  </p>
  <p><a href="./README.md">English</a> | 简体中文</p>
</div>

> 本项目 Fork 自原作者仓库：[Richard-Zhang1019/Crossbow](https://github.com/Richard-Zhang1019/Crossbow)，感谢原作者及所有贡献者的开源工作。

X-Pilot Crossbow 使用 **Tauri 2**、**React** 与 **Rust** 构建，现已支持 **Concord（默认内置）**、**mihomo** 与 **sing-box** 三内核自由切换。它把订阅管理、节点选择、MITM 与模块脚本（Concord）、系统代理、TUN、7 步诊断、配置覆写与实时观测放进同一个简洁工作台，并在菜单栏 / 托盘实时显示上下行速率。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-overview-zh-dark.png" />
  <img alt="X-Pilot Crossbow 概览工作台" src="./apps/site/public/app-overview-zh-light.png" />
</picture>

- **当前最新版本：** [v1.1.0](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/tag/v1.1.0)（默认内置 **Concord `v0.1.0+3`** 内核，支持 MITM 与模块；仍可一键按需下载并热切换 `mihomo` 与 `sing-box`）。
- **原版 v1.0.0 保留：** 如偏好 `v1.0.0` 原版默认 `mihomo` 构建，可随时前往 [v1.0.0 Release 页面](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/tag/v1.0.0) 下载，历史版本长期保留。

提供面向 Windows x64（附带受控 TUN 服务）的安装程序与 Linux x86_64 实验版归档。

## v1.1.0 新增功能与改进

- **三内核引擎（Concord 默认内置 + mihomo + sing-box）**：默认随包集成高兼容性、原生支持扩展模块的 **Concord `v0.1.0+3`** 内核，同时保留应用内按需下载（SHA-256 校验）与热切换 **mihomo**、**sing-box** 的能力。
- **MITM 与模块工作台（Concord 专属）**：当当前内核为 Concord 时，侧边/顶栏解锁 **MITM & 模块** 页面，支持：
  - MITM 总开关、跳过证书校验、自定义 CA 证书路径以及主机名（Hostname）匹配规则管理；
  - 一键生成或导入根 CA 证书并写入/移除系统信任存储，提供常见客户端快速信任状态查看；
  - 支持导入与启停主流模块格式（Surge `.sgmodule`、Loon 插件、Quantumult X 重写、Stash `.stoverride`），集中管理脚本与重写规则。
- **开机静默自启动**：登录后自动隐藏主窗口并静默驻留系统托盘；修复 Windows 管理员/降权交接过程中 `--autostart` 参数丢失、重复自启项冲突及单实例二次自启误弹主窗口的问题。
- **启动时自动启动内核**：在「设置 → 常规 → 系统」新增「启动时自动启动内核」开关，支持应用启动或开机自启后在后台自动拉起当前配置对应的代理内核。
- **Windows 托盘左键双击唤起 & 单实例 PID 加固**：左键双击托盘图标直接打开主窗口（右键保留快捷菜单），检查 `app.pid` 时同步校验进程名避免 PID 复用误判。

![常规设置（开机静默自启与自动启动内核）](./docs/screenshots/settings-general.png)

## 核心特性

- **清晰可见的连接工作台**：在「概览」页直观呈现「本机 → 规则分流 → 出口节点」完整路径与实时流量趋势，支持系统代理与 TUN 独立开关、同开共存。
- **7 步依赖诊断与自愈**：按内核、控制器、配置、端口、系统代理、连通性与 DNS 真实依赖链逐层校验，优先标出首个阻塞项；支持 Wi-Fi/热点切换及睡眠唤醒后的接管自愈。
- **三内核热切换与站点探测**：`Concord` / `mihomo` / `sing-box` 一键兼容预检与热重启切换；提供可随时取消的统一延迟测速（扣除握手开销、跨协议可比）及 YouTube / X / Google / GitHub 站点直测。
- **MITM 解密与外部模块生态**：在 Concord 内核下直接导入 `.sgmodule` / `.stoverride` / Loon / QX 模块并统一管理 MITM CA 信任，与既有 JS / Merge 覆写链互补共存。
- **沙箱覆写链与自动快照**：通过纯 JS 脚本或 Merge 补丁过滤节点与改写规则，保存即试运行，报错自动进入安全模式保活并保留最近 5 份快照用于回滚或配置包迁移。
- **系统代理快照守护**：开启前自动存档各网络服务原设置，正常退出、崩溃甚至强杀均可全量还原告别断网；日常开关系统代理不再弹出管理员授权框。
- **克制安静的日常体验**：托盘菜单直接切换节点与查看延迟、轻量模式关闭窗口释放 WebView 内存，以及内置脱敏「反馈问题」入口。

<details>
<summary>更多界面截图（节点 / 诊断 / 覆写）</summary>

**节点选择与站点探测**
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-nodes-zh-dark.png" />
  <img alt="X-Pilot Crossbow 节点页面" src="./apps/site/public/app-nodes-zh-light.png" />
</picture>

**7 步依赖诊断**
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-diagnostics-zh-dark.png" />
  <img alt="X-Pilot Crossbow 诊断页面" src="./apps/site/public/app-diagnostics-zh-light.png" />
</picture>

**JS 覆写沙盒**
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./apps/site/public/app-override-zh-dark.png" />
  <img alt="X-Pilot Crossbow 配置覆写页面" src="./apps/site/public/app-override-zh-light.png" />
</picture>

</details>

## 安装与使用

| 平台 | 最新版本 (`v1.1.0`) | 原版保留 (`v1.0.0`) | 说明 |
|---|---|---|---|
| Windows x64 | [下载安装程序 (v1.1.0)](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/download/v1.1.0/X-Pilot-Crossbow_1.1.0_x64-Setup.exe) | [v1.0.0 安装程序](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/download/v1.0.0/X-Pilot-Crossbow_1.0.0_x64-Setup.exe) | 安装后启动；请核对对应 [Release](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases) 中的 `SHA256SUMS.txt` |
| Linux x86_64（实验版） | [下载 TAR.GZ (v1.1.0)](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/download/v1.1.0/X-Pilot-Crossbow_1.1.0_linux_x86_64.tar.gz) | [v1.0.0 TAR.GZ](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/download/v1.0.0/X-Pilot-Crossbow_1.0.0_linux_x86_64.tar.gz) | 解压后以普通用户运行 `./run.sh`；需手动设置代理或另装可选 TUN 服务 |

> 正式安装包与更新说明均以 [GitHub Releases](https://github.com/Pengyou0926/X-Pilot-Crossbow/releases/latest) 为准（附 `SHA256SUMS.txt` 校验文件与签名 `latest.json`）。应用内可在「设置 → 日志与更新」检查更新（`main` 分支可能包含尚未发布的改动；完整第三方许可与声明见 [THIRD-PARTY-NOTICES](docs/THIRD-PARTY-NOTICES.md)）。

### 快速开始

1. **导入并选定节点**：导入订阅链接或本地配置文件，在 **节点** 页选择出口节点（也可在菜单栏 / 托盘菜单直接切换节点并查看延迟）。
2. **开启网络接管**：在 **概览** 页开启 **系统代理** 即可满足日常浏览；需要接管不走系统代理的应用时，可独立开启 **TUN 模式**。
3. **选择内核 / 配置 MITM（可选）**：默认已内置 **Concord** 内核，可在「MITM & 模块」页导入模块或签发 CA 证书；如需使用 `mihomo` 或 `sing-box`，在「设置 → 网络与内核」一键下载并切换即可。
4. **避免路由冲突**：系统代理与 TUN 可同时开启、互不干扰；TUN 首次开启需系统授权，开启前请先关闭其他代理或 VPN 的 TUN。

### 平台说明

- **Windows**：持续完善中，TUN 使用安装包附带的受控系统服务；实机验收流程与已知边界见 [Windows 测试说明](docs/WINDOWS-TESTING.md)。
- **Linux（实验性）**：面向 **CachyOS x86_64 + niri/Wayland** 分阶段适配（默认内置 Concord 显式 HTTP/SOCKS 代理可独立使用；可选 mihomo TUN 服务在检测到其他代理/VPN/策略路由时拒绝接管；系统代理、AppImage/DEB 与应用内更新暂未开放）。详情见 [Linux 测试说明](docs/LINUX-TESTING.md) 与 [Linux 网络接管](docs/LINUX-NETWORK.md)。

## 开发

依赖 **Node.js 20+**、**pnpm** 与 **Rust stable**（macOS 本地构建还需 Xcode Command Line Tools）。

```bash
pnpm install
pnpm tauri dev
pnpm --filter @crossbow/site build
```

桌面端开发可通过环境变量指定本地内核，或执行不含签名更新器产物的本地打包：

```bash
CROSSBOW_CONCORD_BIN=/path/to/concord pnpm tauri dev
# 或指定 mihomo / sing-box
CROSSBOW_MIHOMO_BIN=/path/to/mihomo pnpm tauri dev

cd apps/desktop
pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

仓库结构：

```text
crates/crossbow-core  共享的配置、MITM 与模块解析、覆写、诊断与存储逻辑
apps/desktop          macOS / Windows / Linux 桌面客户端（Tauri 2 + React）
apps/service          受控特权 TUN 服务（Windows / Linux）
apps/site             产品官网与使用文档（Astro）
apps/ios              iOS 工程骨架
docs                  架构设计、验证规范、第三方许可与发版说明
```

设计文档与维护规范：[DESIGN](docs/DESIGN.md) · [DESIGN-SYSTEM](docs/DESIGN-SYSTEM.md) · [MVP](docs/MVP.md) · [ROADMAP](docs/ROADMAP.md) · [RELEASE](docs/RELEASE.md) · [THIRD-PARTY-NOTICES](docs/THIRD-PARTY-NOTICES.md)。

## 匿名使用统计

支持使用统计的桌面版本默认开启此功能。Crossbow 仅上报日期、系统平台、应用版本和每天更换的随机标识。随机标识只用于当天去重，无法用于跨天追踪同一安装。

上报不包含订阅链接、代理节点、访问记录、账号信息或硬件标识。统计数据库不保存 IP 地址。你可以随时在「设置 → 应用与更新 → 匿名使用统计」关闭。

## 感谢所有贡献者

<a href="https://github.com/Richard-Zhang1019/Crossbow/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=Richard-Zhang1019/Crossbow" alt="Contributors" />
</a>

## 开源许可与合规

- **本项目源代码**：基于上游 [Richard-Zhang1019/Crossbow](https://github.com/Richard-Zhang1019/Crossbow) 保留原始版权声明，继续以 [MIT](LICENSE) 许可证开源发布。
- **第三方代理内核（聚合分发 / Sidecar）**：
  - [Concord](https://github.com/concord-net/concord) (`v0.1.0+3`) — **GPL-3.0**
  - [mihomo](https://github.com/MetaCubeX/mihomo) (`v1.19.32`) — **GPL-3.0**
  - [sing-box](https://github.com/SagerNet/sing-box) (`v1.14.2`) — **GPL-3.0-or-later**
- 上述内核均作为**未修改的独立可执行程序**以外部进程（sidecar）方式启动、通过本地环回接口通信，依 GPL-3.0 聚合边界（aggregate）与本项目 MIT 源码分离。完整 GPL-3.0 许可全文及组件源码链接见 [docs/LICENSES/GPL-3.0.txt](docs/LICENSES/GPL-3.0.txt) 与 [docs/THIRD-PARTY-NOTICES.md](docs/THIRD-PARTY-NOTICES.md)，且随每次 Windows / Linux 发布产物一并分发。
