# 第三方声明

<!-- doc-id: third-party-notices -->
> 语言：**简体中文** · [English](THIRD_PARTY_NOTICES.md)

本文件概述第三方组件与分发边界，不替代下方链接的权威许可证文本。英文版本为权威版本。

## 项目许可证

NeuralBridge 源码采用 Apache License 2.0。见 [LICENSE](LICENSE)。

## Rust 依赖

工作区依赖以下 crate 家族（直接依赖；传递依赖的许可证同样有效）：

- `serde`、`serde_json`、`thiserror`、`anyhow`、`tracing`、`walkdir`、`hex`、`uuid`、`chrono`、`url`、`semver` — MIT 和/或 Apache-2.0。
- `tokio`、`tokio-util` — MIT。
- `reqwest` — MIT 和/或 Apache-2.0。
- `sha2` — MIT 和/或 Apache-2.0。
- `goblin` — MIT。
- `image` — MIT 和/或 Apache-2.0。
- `zip` — MIT。
- `sevenz-rust` — Apache-2.0。
- `fs2` — MIT 和/或 Apache-2.0。
- `csv` — MIT 和/或 Unlicense。
- `sysinfo` — MIT。
- `sys-locale` — MIT 和/或 Apache-2.0。
- `winreg` — MIT。
- `rmcp`（官方 Model Context Protocol Rust SDK）— Apache-2.0。
- `xcap` — Apache-2.0。
- `gpui-kit` 及 GPUI Component/GPUI Base 层 — Apache-2.0；GPUI 本身由 Zed Industries 按其发布许可分发。内置平台依赖各自保留其许可证。

精确解析版本与许可证元数据记录于 `Cargo.lock`，可在下游流水线中用 `cargo metadata` 与 `cargo deny` 审计。

## 运行时下载的 Provider 与资源

NeuralBridge 不把这些二进制提交到仓库。安装时下载固定校验的上游资产并记录哈希：

- **Intel PresentMon 2.6.1** — MIT License，保留声明可再分发。
- **ReShade 6.9.1 Setup** — BSD-3-Clause，从官方网站下载；完整 add-on 版本未签名。上游请求用户从 reshade.me 获取二进制。
- **OptiScaler 0.9.5** — GPL-3.0，严格作为独立外部工具处理，绝不打包或链接进 NeuralBridge 二进制。上游警告不要在带反作弊的在线游戏中使用。
- **OptiScaler DLSS-NR 0.2.0** — GPL-3.0 外部工具，故意不包含 NVIDIA NR 运行时。
- **DLSS5 Feeder 2.0.0** — MIT License，ReShade add-on，需要用户自备 NR 运行时。
- **RenoDX snapshot add-on** — MIT License。
- **libjxl 0.13.0 Windows 工具** — BSD-3-Clause，提供 Butteraugli 与 SSIMULACRA2 二进制。

所有下载 URL、大小与 SHA-256 摘要固定在 `catalog/resources.json`。GPL 源码可从上游仓库获取。

## NVIDIA 专有组件

以下内容**不**由 NeuralBridge 分发，仅作为元数据收录：

- NVIDIA DLSS SDK 310.9.16 运行时 DLL（`nvngx_dlss.dll`、`nvngx_dlssd.dll`、`nvngx_dlssg.dll` 等）。
- NVIDIA Streamline 预编译插件，包括 `sl.dlss_nr.dll`。
- DLSS 5 NR 模型权重与社区修补的跨代运行时。

它们受 NVIDIA RTX SDKs License 约束：禁止独立再分发、禁止逆向工程或绕过、不得置于开源许可证之下。用户可以安装自己获授权使用的副本并提供明确 SHA-256；NeuralBridge 永不获取或修补这些文件。

## 第三方来源引用

研究与兼容性决策引用一手来源，包括 NVIDIA GeForce 新闻与开发者文档、NVIDIA/DLSS 与 NVIDIA-RTX/Streamline 仓库及许可证文本、TechPowerUp、Digital Foundry、Tom's Hardware、Igor's Lab 以及上游项目仓库。URL 与核验标签见 `docs/zh-CN/ecosystem-audit.md`。项目名称与商标归各自所有者；NeuralBridge 与其无隶属或背书关系。
