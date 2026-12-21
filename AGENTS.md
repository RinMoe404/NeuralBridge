# AGENTS.md — Development Rules for NeuralBridge

<!-- doc-id: agents -->

These rules are mandatory for automated agents and human contributors working in this repository.

## Architecture and file size

- Single-file source code should stay at or below **400 lines**. A file **above 500 lines is a hard failure** enforced by `cargo run -p xtask -- linecheck`.
- Large modules must be split by responsibility, not compressed by removing formatting or tests.
- Core business logic belongs in `crates/neuralbridge-core`. The CLI and MCP server must not duplicate it.
- GUI code belongs in `crates/neuralbridge-gui` and must depend on Core only.
- Provider-specific behavior belongs in a Provider adapter; never hard-code one Provider into generic services.

## Languages

- Source identifiers, comments, commit messages, test names, JSON fields, error codes, CLI commands, MCP tool names and schemas are **English only**.
- Human-facing text must come from `locales/en-US.json` and `locales/zh-CN.json`; do not hard-code UI strings in business logic.
- English is the authoritative documentation language. Every formal document under `docs/en/` requires a complete counterpart under `docs/zh-CN/` with the same path, `doc-id`, section count and pinned hashes.
- Add new message keys to both catalogs in the same commit and run `cargo run -p xtask -- all`.

## Safety and licensing

- Never bundle, mirror, patch or redistribute NVIDIA proprietary DLLs, model weights or leaked runtimes.
- Never deploy into anti-cheat protected games. The known-protection table plus file signatures are safety guards, not suggestions.
- Never write into Windows-owned directories or system DLLs.
- All game writes must go through `DeploymentService` and a transaction with backups and hashes. Direct writes in Provider code are forbidden.
- Respect Provider licenses: GPL tools are external programs downloaded from upstream at install time, never linked or bundled.
- Do not add a "DLSS LoRA" artifact unless a real, licensed adapter exists. The current ecosystem has none.

## Testing

- Add unit tests for parsing, safety guards, hashing, transactions and Provider planning.
- Do not replace real verification with mocks. Hardware, GPU and game claims require recorded evidence in `docs/en/performance-validation.md` and its Chinese counterpart.
- Run before every commit:
  - `cargo fmt --all -- --check`
  - `cargo test -p neuralbridge-core -p neuralbridge-cli -p dlss5-mcp`
  - `cargo run -p xtask -- all`
