# Release Notes 0.1.1

<!-- doc-id: release-notes-0.1.1 -->
> 语言：**简体中文** · [English](../en/release-notes-0.1.1.md)

发布日期：2026-12-21。标签：`v0.1.1`。

## 摘要

NeuralBridge 0.1.1 是异步任务路径的正确性修复版本。它不改变已验证的 DLSS 4.5 游戏闭环证据，也不改变 Ada 上 DLSS 5 NR 不受官方支持的判定。

## 自 0.1.0 以来的变更

- 从 `dlss5-mcp` 启动的任务现在会定位并调用同目录的 `neuralbridge.exe` worker，而不会误启动另一个 MCP 服务。`NEURALBRIDGE_WORKER` 可为自定义布局覆盖路径。
- MCP `i18n_check` 现在会应用可选的语言过滤。
- 新增 CLI 集成测试：版本输出、JSON 信封、i18n 检查与缺失硬件快照。
- 文档、发布说明与 CI 徽章更新。

## 资产与校验和

资产：`NeuralBridge-0.1.1-windows-x64.zip`（CLI + MCP 二进制、README、许可证与第三方声明）。

SHA-256：`cd4d451e8256cda318e85230c1b08ce3a3b0ca84ae37415467b85fe05a2d0d14`

归档不包含 NVIDIA DLL、模型权重、GPL Provider 二进制或游戏资产。

## 验证

- 从 MCP 服务启动的 `providers_install` 作为独立任务完成；任务记录达到 `completed` 并包含预期 Provider 结果。
- 本机 51 项 Core 测试与 4 项 CLI 集成测试通过；CI 在 Windows 上运行格式化、clippy、测试、仓库门禁与 Release 构建，并检查 GPUI Kit。
- 真实游戏闭环证据仍位于 `docs/zh-CN/performance-validation.md` 与 `evidence/p0-validation/`。

## 已知限制

- RTX 4090 D 上 DLSS 5 NR 仍不受官方支持；合作伙伴 SDK 与仅 RTX 50 的政策未变。
- PresentMon 实时 ETW 采集仍需要管理员或 Performance Log Users。
- P2 参数优化、P3 离线 NR、P4 LoRA 与 P5 引擎集成仍未实现，也不以虚假 API 暴露。
