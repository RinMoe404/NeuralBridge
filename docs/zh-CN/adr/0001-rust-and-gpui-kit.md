# ADR 0001：Rust 与 GPUI Kit

<!-- doc-id: adr-0001 -->
> 语言：**简体中文** · [English](../../en/adr/0001-rust-and-gpui-kit.md)

## 背景

项目需要 CLI-first、MCP-first 的 Agent 接口、长期运行的桌面 UI、贴近 GPU 的工具链与严格的内存/性能控制。初始需求提到 .NET 10，但人类所有者明确将指令改为 Rust 并优先 GPUI Kit。工作区必须不依赖外部运行时即可使用。

## 决策

- 使用 Rust 2024 workspace：`neuralbridge-core`、`neuralbridge-cli`、`dlss5-mcp`、`neuralbridge-gui` 与 `xtask`。
- 使用官方 `rmcp` Rust SDK 实现 stdio MCP。
- 桌面仪表盘使用 GPUI Kit 1.1.0（GPUI + GPUI Base + GPUI Component + assets）。
- Core 不依赖 GUI/CLI；GUI 只读持久化状态。
- 要求 Rust stable 1.100.1+，因为当前 GPUI 宏使用近期稳定的 API。

## 后果

- 单一静态二进制、无 .NET 运行时、启动开销低，并可直接访问 Windows API 用于采集/ETW。
- GPUI Kit 编译时间较长且生态年轻；GUI 通过真实渲染窗口验证，但仍为薄仪表盘。
- CLI/MCP 契约独立于 GUI，无头 Agent 是一等公民。
- 直接依赖的许可证保持宽松（Apache-2.0/MIT）。

## 考虑过的替代方案

- **.NET 10 + C#：** 在所有者明确指令后放弃；该栈的 MCP 与 GUI 集成成熟度也较低。
- **Electron/Tauri GUI：** Tauri 更轻但非 GPU 原生；Electron 增加运行时与内存开销。所有者要求 GPUI Kit，且它原生渲染。
- **无 GUI：** 因所有者指定 GPUI Kit 而放弃；只读仪表盘在不改变 Core 契约的前提下提供价值。
