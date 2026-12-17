# 第三方组件与许可声明

X-Pilot Crossbow（Fork 自 [Richard-Zhang1019/Crossbow](https://github.com/Richard-Zhang1019/Crossbow)）分发、按需下载或引用的第三方组件及其许可。各组件版权归其各自作者所有。

## 随安装包 / 发布归档分发的组件

| 组件 | 来源与版本 | 许可证 | 分发方式与校验 |
| --- | --- | --- | --- |
| [Concord](https://github.com/concord-net/concord) | `concord-net/concord` [`v0.1.0+3`](https://github.com/concord-net/concord/tree/v0.1.0%2B3) | [GPL-3.0](LICENSES/GPL-3.0.txt) | 未修改的独立 sidecar 可执行文件，经独立进程与本地环回 API 通信（不静态或动态链接）；自 `v1.1.0` 起作为 Windows 安装包与 Linux 归档默认内置内核。Windows x64 归档 SHA-256：`49606e1932b953b3f969062e70bccb47373fda28f18b455a2dcb1ef2de89f818`（二进制 `6ddccdbb94b4fb5de537ea2f649142a4fca306826711729fd099ef42cbb94d42`） |
| [mihomo](https://github.com/MetaCubeX/mihomo) | `MetaCubeX/mihomo` [`v1.19.32`](https://github.com/MetaCubeX/mihomo/releases/tag/v1.19.32) | [GPL-3.0](LICENSES/GPL-3.0.txt) | 未修改的官方 sidecar 可执行文件；Windows 端可在应用内按需下载切换，Linux 实验归档随附以支持可选 systemd TUN 服务 |
| [sing-box](https://github.com/SagerNet/sing-box) | `SagerNet/sing-box` [`v1.14.2`](https://github.com/SagerNet/sing-box/releases/tag/v1.14.2) | GPL-3.0-or-later | 未修改的官方 sidecar 可执行文件；在应用内按需下载并经 SHA-256 校验后切换使用 |
| [wintun](https://www.wintun.net/) | wintun.net 官方构建 `0.14.1` | 见 [wintun.net](https://www.wintun.net/) 许可条款 | 随 Windows 安装包分发（`wintun.dll`，与内核同目录），仅用于 TUN 虚拟网卡模式 |
| geoip.metadb / geosite.dat | [MetaCubeX/meta-rules-dat](https://github.com/MetaCubeX/meta-rules-dat) | GPL-3.0 | 规则与地理数据库数据文件，按需自动下载并更新 |
| [Manrope](https://fonts.google.com/specimen/Manrope) 字体 | Manrope 贡献者 | [SIL OFL 1.1](https://openfontlicense.org/) | 桌面端与官网界面字体（完整文本见 `apps/site/src/assets/fonts/OFL-Manrope.txt`） |

## 运行时引用（不以二进制随包单独分发）

- [React](https://react.dev/) / [Astro](https://astro.build/) / [Tauri](https://tauri.app/) 及其余开源依赖：各自仓库的许可证（MIT / Apache-2.0 等），详见仓库内 `pnpm-lock.yaml`、各 `Cargo.toml` 与 `Cargo.lock`。

## 开源合规说明

- **GPL-3.0 聚合（Aggregate）边界**：`Concord`、`mihomo` 与 `sing-box` 均作为**未修改的独立可执行程序（sidecar）**通过操作系统进程启动，并使用本地环回 HTTP/RPC 接口通信，未将 GPL 代码静态或动态链接进 X-Pilot Crossbow 本体（见 GPL-3.0 第 5 节末尾关于“独立程序聚合”的说明）。
- **许可证全文与源码对应获取**：完整 GPL-3.0 许可全文保存在仓库 [`docs/LICENSES/GPL-3.0.txt`](LICENSES/GPL-3.0.txt)，并随 Windows 安装程序及 Linux 发布归档一并安装为 `LICENSE-GPL-3.0.txt` 与 `THIRD-PARTY-NOTICES.md`；各内核对应版本完整源码均可在上表所列官方上游标签仓库公开获取。
- **本项目许可证**：X-Pilot Crossbow 自身源代码基于上游 [Crossbow](https://github.com/Richard-Zhang1019/Crossbow) 保留原始版权声明，继续以 [MIT](../LICENSE) 许可证开源发布。
