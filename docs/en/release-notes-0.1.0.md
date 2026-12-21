# Release Notes 0.1.0

<!-- doc-id: release-notes-0.1.0 -->
> Language: **English** · [简体中文](../zh-CN/release-notes-0.1.0.md)

Release date: 2026-12-21. Tag: `v0.1.0`.

## Summary

NeuralBridge 0.1.0 is the first real infrastructure release: Rust Core, localized CLI, MCP server, GPUI Kit dashboard, pinned resource management, version-isolated Providers, transactional deployment and rollback, and a verified offline game loop on Cyberpunk 2077 with DLSS 4.5 SR/RR/FG.

DLSS 5 Neural Rendering remains officially unsupported on the validation RTX 4090 D. The project reports that verdict with evidence and does not distribute or patch leaked NVIDIA runtimes.

## Verified evidence

- Hardware: RTX 4090 D, 49,140 MiB, Ada, `sm_89`, driver 621.47, Windows 11 26H2.
- Compatibility: `dlss5_nr` unsupported (Blackwell-only official support), `dlss4_sr`/`dlss3_fg`/`dlaa`/`reflex`/`vsr` supported, `mfg` unsupported.
- Game index: 75 Steam entries after filtering, with anti-cheat blocking.
- Provider install: PresentMon and OptiScaler installed, health checks passed.
- Game loop: proxy `dxgi.dll` + `OptiScaler.ini` deployed next to Cyberpunk 2077; OptiScaler log shows Streamline/NGX DLSS SR, DLSSD Ray Reconstruction, DLSSG on.
- Measurement: 9,800 frames / 51.5 s → 190.23 average FPS, 5.2569 ms average, 114.64 FPS 1% low on the title/menu scene.
- Quality: injected consecutive-frame SSIM 0.98878 / PSNR 43.24 dB; baseline captured after rollback.
- Rollback: transaction `rolledBack`, all deployed files removed, deployment state empty.
- MCP: 26 dynamic tools, structured results; deployment tools hidden until deploy-ready.
- GUI: GPUI Kit dashboard rendered with real state.

## Assets and checksum

Asset: `NeuralBridge-0.1.0-windows-x64.zip` (CLI + MCP binaries, README, license and third-party notices).

SHA-256: `3c4e882f4a1e213b391e711d0648d6932ebf6cde9f4247b3995fc6bd011003c1`

The archive contains no NVIDIA DLLs, model weights, GPL Provider binaries or game assets.

## Known limitations

- DLSS 5 NR requires official RTX 50/RTX Spark support or authorized partner access; no lawful Ada path exists.
- PresentMon live ETW capture requires administrator or Performance Log Users; the release was validated without admin using OptiScaler frame-time logs.
- P2 parameter optimization, P3 offline NR, P4 LoRA training and P5 engine integrations are not implemented and are not exposed as fake APIs.
- Measurements are single-run, title/menu-scene engineering evidence, not gameplay benchmarks.
- ReShade is install/health only; no deployment capability is claimed.

## License and safety

Apache-2.0. No anti-cheat bypass, system DLL modification or proprietary runtime redistribution. GPL Providers are external tools downloaded from upstream. See `THIRD_PARTY_NOTICES.md`, `SECURITY.md` and `docs/en/security-and-licensing.md`.
