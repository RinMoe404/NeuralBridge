# Contributing to NeuralBridge

<!-- doc-id: contributing -->
> Language: **English** · [简体中文](CONTRIBUTING.zh-CN.md)

Thanks for helping build agent-native neural-rendering infrastructure. Contributions are accepted under the Apache-2.0 license.

## Code of conduct

Be precise about evidence. Hardware, game and license claims must cite reproducible tests or primary sources. Do not submit leaked, unsigned or unlicensed binaries, model weights or proprietary game assets. Do not propose anti-cheat bypasses.

## Development setup

- Windows 10/11 64-bit with the MSVC Rust toolchain (stable 1.100.1 or newer for GPUI Kit).
- NVIDIA driver with `nvidia-smi` for DLSS-related validation.
- Build and test:
  ```powershell
  cargo build -p neuralbridge-cli -p dlss5-mcp
  cargo test -p neuralbridge-core -p neuralbridge-cli -p dlss5-mcp
  cargo run -p xtask -- all
  ```
- GUI: `cargo run -p neuralbridge-gui`.

## Architecture rules

- Core business logic lives in `neuralbridge-core`; CLI, MCP and GUI must remain thin adapters.
- One file should stay ≤400 lines; >500 is a hard CI failure.
- Providers implement the `ProviderAdapter` trait. Provider-specific quirks must not leak into generic deployment services.
- MCP tools are recomputed dynamically; never expose a tool whose capability is not implemented.
- All game writes go through `DeploymentService` → `TransactionService`. Direct writes are rejected in review.

## Internationalization and documentation

- English identifiers, comments, commits, error codes and schemas.
- All human-facing strings belong in `locales/en-US.json` and `locales/zh-CN.json`; add both in the same change.
- Formal documentation requires a complete counterpart under `docs/zh-CN/` with identical path, `doc-id`, section count and pinned hashes.
- Run `cargo run -p xtask -- docs-check` and `i18n-check`.

## Safety and licensing

- Never download or redistribute NVIDIA DLLs, weights or patched cross-generation runtimes.
- GPL Providers remain external programs downloaded from upstream; do not link or bundle them.
- Anti-cheat protected games and Windows-owned paths are permanent refusals.
- New catalog entries need a verified SPDX license, a primary source URL, a pinned SHA-256 for any automatic download, and bilingual notes.

## Testing and quality gates

- Unit tests are required for parsers, safety guards, hashing, transaction rollback and Provider planning.
- Integration claims need recorded evidence under `docs/en/performance-validation.md` and its Chinese copy.
- Pull requests must pass `cargo fmt --check`, tests and `xtask all`.

## Commit and pull request process

- English commit messages in imperative mood, for example `feat(providers): add ReShade adapter health checks`.
- One logical change per pull request; describe evidence, licenses and rollback behaviour.
- Do not commit generated data, large binaries, game assets or secrets.
- CI must be green before merge. Maintainers may request additional hardware evidence.

## Reporting security issues

Do not open a public issue for vulnerabilities. Follow [SECURITY.md](SECURITY.md) and contact the maintainer privately.
