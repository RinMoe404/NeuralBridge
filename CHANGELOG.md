# Changelog

<!-- doc-id: changelog -->
> Language: **English** · [简体中文](CHANGELOG.zh-CN.md)

All notable changes are documented here. Versions use Semantic Versioning.

## [0.2.0] - 2026-12-21

### Added

- `optiscaler-dlssnr` Provider (GPL-3.0 external OptiScaler fork) with proxy, forwarder, user-supplied runtime and generated `[DlssNr] Enabled=true` configuration.
- `community-dlssnr-runtime-310916` resource: user-supplied, explicit SHA-256, never downloaded or patched.
- Community ecosystem catalog entries: NR Nexus, DLSS5-Pytorch, Display Filter, DLSS Unlocked, openNR.
- Bilingual community ecosystem and integration report.
- Doctor checks for community DLSS-NR runtime health; rollback prunes empty directories and Provider cleanup removes OptiScaler logs.

### Verified

- Real DLSS 5 NR execution on RTX 4090 D with Cyberpunk 2077 and a user-supplied community-patched 310.9.16 runtime: `DlssNr.Enabled: true`, 131 DLSS-NR log lines, 1.936 ms average NR cost, 17-file transactional deploy and clean rollback.

## [0.1.1] - 2026-12-21

### Fixed

- Jobs started from the MCP server now launch the sibling `neuralbridge.exe` worker instead of accidentally starting another MCP server. `NEURALBRIDGE_WORKER` provides an explicit override for custom layouts.
- MCP `i18n_check` now applies the requested locale filter.

## [0.1.0] - 2026-12-21

### Added

- Rust workspace: `neuralbridge-core`, `neuralbridge-cli`, `dlss5-mcp`, `neuralbridge-gui`, `xtask`.
- NVIDIA hardware detection via `nvidia-smi`, architecture inference, SM mapping and persisted snapshots.
- Evidence-backed compatibility matrix, including the official DLSS 5 NR verdict for Ada.
- Steam VDF/ACF, Epic manifest and GOG registry scanning with PE import analysis, engine detection, DLSS file discovery and anti-cheat signatures/known-app-id protection.
- Bilingual English/Simplified Chinese catalogs with parity, placeholder and fallback tests.
- Pinned resource catalog with provenance, license policy, SHA-256 verification, quarantine, zip/7z extraction and content store.
- Version-isolated Provider framework with manifests, capability declarations, compatibility checks and health checks.
- Built-in Providers: PresentMon (MIT), ReShade (BSD-3), OptiScaler (GPL-3.0 external).
- Transactional deployment with dry-run plans, backups, per-operation hashes, rollback conflict detection and crash recovery.
- Persistent asynchronous jobs with detached workers, progress polling and cooperative cancellation.
- MCP server over stdio (`rmcp` 3.16) with a dynamic tool catalog, stable error codes and structured payloads.
- GPUI Kit desktop dashboard reading hardware, games, Providers, deployments and jobs.
- PresentMon CSV analysis, Windows Graphics Capture via `xcap`, PSNR/SSIM image comparison.
- Bilingual documentation, `xtask` quality gates and Windows CI.

### Verified

- RTX 4090 D, Ada `sm_89`, driver 621.47: hardware, scan, Provider install, Cyberpunk 2077 deployment, live DLSS SR/RR/FG operation, frame-time evidence, 4K captures, rollback and baseline capture.
- Extraordinary claim guard: DLSS 5 NR remains **unsupported** on this GPU; no leaked runtime is downloaded or patched.
- PresentMon live ETW capture requires administrator or Performance Log Users; the validation host was non-admin, so OptiScaler's in-process frame times were analyzed instead.

### Known limitations

- DLSS 5 NR cannot be integrated publicly until NVIDIA ships a public SDK or officially supports RTX 40.
- No automatic parameter search; no P3 offline NR pipeline; no DLSS-NR LoRA ecosystem; no UE5/Godot/three.js integration.
- ReShade deployment is intentionally not claimed; only installation and health verification are implemented.
- The model catalog is metadata-only for proprietary weights and requires user-supplied artifacts with explicit hashes.
