# 为 NeuralBridge 做贡献

<!-- doc-id: contributing -->
> 语言：**简体中文** · [English](CONTRIBUTING.md)

感谢你帮助构建 Agent 原生神经渲染基础设施。贡献按 Apache-2.0 许可证接受。

## 行为准则

对证据保持精确。硬件、游戏与许可证结论必须引用可复现测试或一手来源。不得提交泄露、未签名或无许可证的二进制、模型权重或专有游戏资产。不得提出反作弊绕过方案。

## 开发环境

- Windows 10/11 64 位，MSVC Rust 工具链（GPUI Kit 需要 stable 1.100.1 或更新版本）。
- 用于 DLSS 相关验证的 NVIDIA 驱动与 `nvidia-smi`。
- 构建与测试：
  ```powershell
  cargo build -p neuralbridge-cli -p dlss5-mcp
  cargo test -p neuralbridge-core -p neuralbridge-cli -p dlss5-mcp
  cargo run -p xtask -- all
  ```
- GUI：`cargo run -p neuralbridge-gui`。

## 架构规则

- 核心业务逻辑位于 `neuralbridge-core`；CLI、MCP 与 GUI 必须保持为薄适配层。
- 单文件应不超过 400 行；超过 500 行是 CI 硬失败。
- Provider 实现 `ProviderAdapter` trait。Provider 特有行为不得泄漏到通用部署服务。
- MCP 工具动态重算；不得暴露未实现的能力。
- 所有游戏写入必须经过 `DeploymentService` → `TransactionService`。直接写入会在评审中被拒绝。

## 国际化与文档

- 标识符、注释、提交信息、错误码与 Schema 使用英语。
- 所有人类可读字符串必须位于 `locales/en-US.json` 与 `locales/zh-CN.json`；同一变更中同时补齐两种语言。
- 正式文档必须在 `docs/zh-CN/` 下提供完整副本，路径、`doc-id`、章节数与固定哈希一致。
- 运行 `cargo run -p xtask -- docs-check` 与 `i18n-check`。

## 安全与许可证

- 永不下载或再分发 NVIDIA DLL、权重或修补过的跨代运行时。
- GPL Provider 保持为从上游下载的外部程序；不得链接或打包。
- 受反作弊保护的游戏与 Windows 拥有的路径是永久拒绝项。
- 新资源目录条目需要已核实 SPDX 许可证、一手来源 URL、自动下载所用的固定 SHA-256，以及双语说明。

## 测试与质量门禁

- 解析器、安全护栏、哈希、事务回滚与 Provider 规划必须有单元测试。
- 集成结论必须在 `docs/en/performance-validation.md` 及中文副本中记录证据。
- Pull Request 必须通过 `cargo fmt --check`、测试与 `xtask all`。

## 提交与 Pull Request 流程

- 英文提交信息使用祈使语气，例如 `feat(providers): add ReShade adapter health checks`。
- 每个 Pull Request 只做一项逻辑变更；描述证据、许可证与回滚行为。
- 不得提交生成数据、大二进制、游戏资产或密钥。
- 合并前 CI 必须全绿。维护者可能要求补充硬件证据。

## 报告安全问题

不要为漏洞开公开 Issue。请遵循 [SECURITY.zh-CN.md](SECURITY.zh-CN.md) 并私下联系维护者。
