# ADR 0001: Rust and GPUI Kit

<!-- doc-id: adr-0001 -->
> Language: **English** · [简体中文](../../zh-CN/adr/0001-rust-and-gpui-kit.md)

## Context

The project requires a CLI-first, MCP-first agent interface, a long-running desktop UI, GPU-adjacent tooling and strict memory/performance control. The initial brief mentioned .NET 10, but the human owner explicitly changed the instruction to Rust with GPUI Kit priority. The workspace must remain usable without an external runtime.

## Decision

- Use a Rust 2024 workspace with `neuralbridge-core`, `neuralbridge-cli`, `dlss5-mcp`, `neuralbridge-gui` and `xtask`.
- Use the official `rmcp` Rust SDK for MCP over stdio.
- Use GPUI Kit 1.1.0 (GPUI + GPUI Base + GPUI Component + assets) for the desktop dashboard.
- Keep Core free of GUI/CLI dependencies; the GUI is read-only over persisted state.
- Require Rust stable 1.100.1+ because current GPUI macros use recently stabilized APIs.

## Consequences

- Single static binaries, no .NET runtime, low startup overhead and direct Windows API access for capture/ETW.
- GPUI Kit's compile time is significant and its ecosystem is young; the GUI is validated by a real rendered window but remains a thin dashboard.
- The CLI/MCP contract stays independent of the GUI, so headless agents are first-class.
- Dependency licenses remain permissive (Apache-2.0/MIT) for direct crates.

## Alternatives considered

- **.NET 10 + C#:** rejected after the explicit owner instruction; MCP and GUI integration were also less mature for this stack.
- **Electron/Tauri GUI:** Tauri is lighter but not GPU-native; Electron adds a runtime and memory overhead. GPUI Kit was requested and renders natively.
- **No GUI:** rejected because the owner specified GPUI Kit; a read-only dashboard adds value without changing Core contracts.
