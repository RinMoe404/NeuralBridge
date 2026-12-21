# Release Notes 0.2.0

<!-- doc-id: release-notes-0.2.0 -->
> Language: **English** · [简体中文](../zh-CN/release-notes-0.2.0.md)

Release date: 2026-12-21. Tag: `v0.2.0`.

## Summary

NeuralBridge 0.2.0 adds an opt-in community DLSS 5 NR path (`optiscaler-dlssnr`) and validates it on RTX 4090 D with a user-supplied community-patched NVIDIA runtime. The official NVIDIA verdict is unchanged: DLSS 5 NR remains RTX 50/RTX Spark only, and NeuralBridge does not download, patch or redistribute NVIDIA binaries.

## Changes since 0.1.1

- New Provider `optiscaler-dlssnr` 0.2.0 (GPL-3.0 external tool, downloaded from upstream at install time). It deploys a proxy DLL, forwarder, OptiScaler libraries, licenses and a generated `OptiScaler.ini` with `[DlssNr] Enabled=true`; it requires a user-supplied `nvngx_dlssnr.dll` installed through the resource catalog with an explicit SHA-256.
- Added resource catalog entry `community-dlssnr-runtime-310916` (user-supplied, non-redistributable) and metadata-only catalog entries for NR Nexus, DLSS5-Pytorch, Display Filter, DLSS Unlocked and openNR; catalog now lists 22 resources.
- Rollback now prunes empty directories created by nested deployment writes and Provider adapters clean up their diagnostic logs after rollback.
- Doctor reports a warning when the community runtime path is installed and healthy, keeping the official/unofficial distinction visible.
- New bilingual documentation: community ecosystem classification and policy matrix (`docs/en/dlssnr-community.md`, `docs/zh-CN/dlssnr-community.md`), compatibility Matrix, performance validation evidence and stage/roadmap updates.
- New evidence bundle in `evidence/dlssnr-community-validation/` covering install, plan, apply transaction, game logs, cost samples, captures summary and rollback.

## Assets and checksum

Asset: `NeuralBridge-0.2.0-windows-x64.zip` (CLI + MCP binaries, README, license and third-party notices).

SHA-256: `2976f8d6162bc4e715ff9d894db2df889e6b83aa3f30e7b74cbf3f6e6f538cec`

The archive contains no NVIDIA DLLs, model weights, GPL Provider binaries, community runtime builds or game assets.

## Verification

- On RTX 4090 D, Cyberpunk 2077 (`steam:1091500`) with a user-supplied community-patched 310.9.16 runtime (`a8a237a967469c455a84654932b513ab656fbaa1e0c44504b1e1bf0890f902b8`): Provider health 5/5, deployment plan 17 files, apply transaction `c5877209-7285-40c2-b626-9edcce4ee080`.
- Game log confirmed `DlssNr.Enabled: true`, 131 DLSS-NR log lines, readback of NR parameters and 7 dispatch cost samples averaging 1.936 ms (min 1.54 ms, max 2.14 ms); menu overlays reported about 385 FPS.
- Rollback returned transaction state `rolledBack` and removed all 17 files; updated tests verify empty-directory pruning and Provider log cleanup.
- 54 Core tests and 4 CLI integration tests pass; repository gates (`i18n-check`, `linecheck`, `docs-check` with 26 bilingual pairs) pass.

## Known limitations

- The community-patched runtime is unofficial and unsigned; NVIDIA's RTX SDK license prohibits reverse engineering, bypassing technical limitations and standalone redistribution. NeuralBridge only deploys a user-supplied file for offline single-player validation.
- Other community projects (NR Nexus, OptiScaler-F5/PreSR variants, DLSS Unlocked, openNR, standalone inference/training) are metadata-only or not integrated; no LoRA, inference or training Provider is exposed.
- Official DLSS 5 NR remains unsupported on RTX 4090 D; AMD/Intel hardware and 20/30-series real-machine validation are not claimed.
- PresentMon live ETW capture still requires administrator or Performance Log Users.
