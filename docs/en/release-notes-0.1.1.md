# Release Notes 0.1.1

<!-- doc-id: release-notes-0.1.1 -->
> Language: **English** · [简体中文](../zh-CN/release-notes-0.1.1.md)

Release date: 2026-12-21. Tag: `v0.1.1`.

## Summary

NeuralBridge 0.1.1 is a correctness release for the asynchronous job path. It does not change the verified DLSS 4.5 game-loop evidence or the official DLSS 5 NR unsupported verdict on Ada.

## Changes since 0.1.0

- Jobs started from `dlss5-mcp` now locate and launch the sibling `neuralbridge.exe` worker instead of accidentally starting another MCP server. `NEURALBRIDGE_WORKER` can override the path for custom layouts.
- MCP `i18n_check` now applies the optional locale filter.
- Added a CLI integration test suite for version output, JSON envelopes, i18n checking and missing hardware snapshots.
- Documentation, release notes and CI badge updates.

## Assets and checksum

Asset: `NeuralBridge-0.1.1-windows-x64.zip` (CLI + MCP binaries, README, license and third-party notices).

SHA-256: `cd4d451e8256cda318e85230c1b08ce3a3b0ca84ae37415467b85fe05a2d0d14`

The archive contains no NVIDIA DLLs, model weights, GPL Provider binaries or game assets.

## Verification

- `providers_install` launched from the MCP server completed as a detached job; the job record reached `completed` with the expected Provider result.
- 51 Core tests and 4 CLI integration tests pass locally; CI runs formatting, clippy, tests, repository gates and a Release build on Windows, plus a GPUI Kit check.
- The real game-loop evidence remains in `docs/en/performance-validation.md` and `evidence/p0-validation/`.

## Known limitations

- DLSS 5 NR is still officially unsupported on RTX 4090 D; the partner SDK and RTX 50-only policy are unchanged.
- PresentMon live ETW capture still requires administrator or Performance Log Users.
- P2 parameter optimization, P3 offline NR, P4 LoRA and P5 engine integrations remain unimplemented and are not exposed as fake APIs.
