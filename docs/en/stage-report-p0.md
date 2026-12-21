# Stage Report: P0/P1

<!-- doc-id: stage-report-p0 -->
> Language: **English** · [简体中文](../zh-CN/stage-report-p0.md)

Report date: 2026-12-21. This is an engineering stage report, not a marketing release note. Claims are limited to what was executed and observed.

## Scope and environment

- Target platform: Windows 11 26H2 build 26300, AMD EPYC 4585PX, 63 GB RAM.
- GPU: NVIDIA GeForce RTX 4090 D, 49,140 MiB, Ada, `sm_89`, driver 621.47, CUDA 13.5.
- Toolchain: Rust stable 1.100.1, .NET not used; official `rmcp` 3.16; GPUI Kit 1.1.0.
- Privileges: standard user, so live PresentMon ETW capture was unavailable.
- DLSS 5 official support at report date: RTX 50/RTX Spark only; RTX 40 planned with no release date. This is the central blocker.

## Delivered artifacts

- Rust workspace with Core, CLI, MCP server, GPUI Kit GUI and xtask gates.
- Hardware detection, evidence-based compatibility, Steam/Epic/GOG scanning, PE/engine/API/anti-cheat inspection.
- Pinned resource catalog (16 resources), SHA-256 verification, quarantine, zip/7z extraction, content store.
- Provider framework with three built-in adapters: PresentMon, ReShade, OptiScaler.
- Transactional deployment: dry-run plans, backups, per-file hashes, rollback conflict detection, crash recovery.
- Persistent asynchronous jobs with detached workers and cancellation.
- MCP server with 26 dynamically exposed tools before Provider installation; deployment tools appear after OptiScaler install.
- PresentMon CSV analysis, Windows capture, PSNR/SSIM comparison.
- English/Simplified Chinese catalogs with 568 messages each; complete bilingual documentation and CI gates.
- Apache-2.0 license, third-party notices, security policy, contributing guide and ADRs.

## Machine-verifiable evidence

- `hw detect` produced the exact GPU/architecture/driver/SM values above.
- `compat check dlss5_nr` returns `unsupported` with three evidence URLs and the planned-RTX-40 note.
- `games scan` indexed 75 Steam entries after tool filtering; protected titles (VAC/EAC/BattlEye/Ricochet/nProtect) are marked and deployment is refused.
- `resources install presentmon` downloaded the pinned 980,320-byte asset, verified SHA-256 `809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a`, and the binary executed.
- `providers install optiscaler` installed a 70,418,897-byte archive with the pinned digest, extracted it and passed DLL/INI/manifest health checks.
- `providers install presentmon` installed and passed health checks.
- MCP JSON-RPC `initialize`, `tools/list` and `tools/call` succeeded; hardware data returned through structured content.
- GPUI Kit dashboard rendered with GPU, DLSS 5 verdict, 75 games, 2/2 healthy Providers and zero active deployments.
- Unit tests cover hashing, i18n parity, VDF/ACF parsing, ZIP traversal, resource installs, transaction apply/rollback, Provider planning and compatibility. CI runs them on Windows.

## Real game closed loop

- Game: Cyberpunk 2077, `steam:1091500`, DX12, no anti-cheat, DLSS Transformer + Frame Generation + path tracing enabled.
- Plan: proxy `dxgi.dll` + `OptiScaler.ini` next to `Cyberpunk2077.exe`; no conflicts.
- Apply: transaction `a90b8bd5-411a-47ca-8ad5-88395d4bac1c`; deployed `dxgi.dll` hash `e2300905b2b7e6e14c8c4b02c0c555c4582fafc92a2e36e117ce027b7e259d59` and INI hash `068212e60a9ca785d24379c28400caff66a7d427f4d39460bfc4dfa7d8a17959`.
- Runtime: OptiScaler log shows `DLSSG Modified Mode: eOn`, NGX `EvaluateFeature`, DLSSD depth/velocity/output and `Upscaling done: true`; GPU at 95%, ~9.6 GB VRAM.
- Measurement: 9,800 frame times over 51.5 s gave 190.23 average FPS, 5.2569 ms average and 114.64 FPS 1% low (title/menu scene, not gameplay).
- Quality: consecutive injected frames SSIM 0.98878, PSNR 43.24 dB; a no-injection baseline was captured after rollback.
- Rollback: deployed files removed, transaction `rolledBack`, deployment state empty; runtime log copied to evidence and removed from the game.
- This validates infrastructure and official DLSS 4.5 neural rendering, **not DLSS 5 Neural Rendering**.

## Internationalization and documentation

- 568 message keys in both catalogs; parity and placeholder tests pass; `xtask i18n-check` is green.
- All formal documents have complete English/Chinese pairs with matching `doc-id`, section counts, links and pinned hashes; `xtask docs-check` is part of CI.
- CLI help, diagnostics and JSON envelopes are separated into machine fields and localized text.
- All Rust files are ≤400 lines; `xtask linecheck` fails >500.

## Known blockers and risks

- **DLSS 5 NR on Ada is objectively blocked.** NVIDIA's SDK is partner-only and official support is RTX 50/RTX Spark. No lawful path exists to run the official model on the validation GPU, and NeuralBridge will not distribute or patch leaked runtimes.
- **PresentMon live capture was not validated** due to non-admin privileges. The parser, tool wrapper, and non-admin fallback were validated; ETW capture must be re-validated as admin.
- **No automated optimization loop.** P2 parameter search is documented but not implemented.
- **P3/P4/P5 are not implemented.** Model weights are not distributed; no real DLSS-NR LoRA exists; engine integration is descriptor-only.
- **Single-run, menu-scene measurements** are engineering evidence, not statistical benchmarks. Aligned A/B captures and gameplay runs remain future work.
- ReShade deployment is not claimed; only installation and health checks exist.

## Acceptance status

| Requirement | Status |
|---|---|
| P0 infrastructure and research | Passed with documented evidence |
| P1 Provider installation, configuration, deployment, diagnosis, rollback | Passed |
| P1 offline game neural-rendering loop | Passed with DLSS 4.5 SR/RR/FG |
| P1 DLSS 5 NR loop on RTX 4090D | **Blocked by NVIDIA support policy and license** |
| P2 performance capture/quality | Partial: measured with OptiScaler logs and capture; ETW admin path unverified |
| P3/P4/P5 | Not started; documented, not faked |
| Bilingual docs and i18n | Passed |
| Safety/licensing policy | Passed for distributed artifacts; no proprietary binaries in repo |

The project is a real, usable 0.1.0 infrastructure release, not a finished P5 product. The next stage must begin with public/authorized DLSS 5 access or a lawful alternative model path.

**Update after this report (v0.2.0):** DLSS 5 NR was subsequently executed on RTX 4090 D through the opt-in `optiscaler-dlssnr` Provider with a user-supplied community-patched 310.9.16 runtime. This is an unofficial community path and does not change NVIDIA's official RTX 50-only verdict. See `docs/en/dlssnr-community.md` and `docs/en/performance-validation.md`.
