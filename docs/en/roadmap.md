# Roadmap

<!-- doc-id: roadmap -->
> Language: **English** · [简体中文](../zh-CN/roadmap.md)

The roadmap is evidence-driven. A phase is complete only when a real, reproducible artifact exists. Mock tests, compilation and documentation do not count as feature completion.

## Delivery principles

- Build infrastructure before features that depend on it: hardware, scanning, pinned resources, Providers, transactions, i18n.
- Never fabricate unavailable vendor capabilities; record blockers with primary-source evidence.
- Keep CLI and MCP contracts identical in capability: every core operation is callable both ways.
- Every phase ships bilingual documentation and tests.

## P0 and P1 completed

- Hardware detection and compatibility matrix, validated on RTX 4090 D / Ada / `sm_89`.
- Steam, Epic and GOG scanning with PE analysis, engine/API detection and anti-cheat guards (75 entries after filtering on the validation host).
- Pinned resource catalog with license policy, SHA-256, quarantine, safe extraction.
- Version-isolated Providers: PresentMon, ReShade, OptiScaler; health checks and manifest drift.
- Transactional deployment and rollback, crash recovery, deployment verification.
- Real offline game loop on Cyberpunk 2077 with DLSS 4.5 SR/RR/FG via OptiScaler, including performance sampling, 4K captures and complete rollback.
- Community DLSS 5 NR path validated on RTX 4090 D through `optiscaler-dlssnr` with a user-supplied patched runtime; unofficial, not redistributed (v0.2.0).
- CLI, MCP (dynamic tools), GUI, bilingual docs and CI gates.

The DLSS 5 NR portion of P1 remains blocked: NVIDIA's SDK is partner-only and official GPU support is RTX 50/RTX Spark. No leaked runtime will be used to bypass this.

## P2 status

Implemented:

- PresentMon CSV analysis and live capture wrapper (admin/Performance Log Users required).
- Windows Graphics Capture integration via `xcap`.
- PSNR/global SSIM/MSE comparison and JSON reports.
- OptiScaler frame-time log extraction used as a non-admin measurement fallback in validation.

Not implemented:

- Automated parameter search / optimization loop.
- Statistical multi-run benchmarking, regression detection and baseline databases.
- Aligned A/B image capture with frozen scenes.
- CapFrameX MCP integration and NVIDIA Nsight automation.

These require real automation and hardware time; they are not exposed as fake commands.

## P3 and P4 status

P3:

- Model catalog exists with provenance labels (full models, quantized models, partial weight overrides, LoRA).
- No offline image/video neural-rendering pipeline, model conversion, quantization or inference adapter is implemented.
- Licensed code bases such as OpenDLSS-NR and dlssnr-pytorch are cataloged as metadata-only; weights are not distributed.

P4:

- **No DLSS-NR LoRA ecosystem exists.** No licensed LoRA adapter, trainer or merge tool was found in the audit.
- NeuralBridge does not fabricate LoRA support. Training will only be attempted if a lawful base model, dataset and adapter format exist.

## P5 status

- Engine descriptors exist for UE5, Godot and three.js with honest statuses (`planned`, `experimental`).
- No plugin wrapper or in-engine integration is implemented.
- three-dlss-nr is cataloged as a WebGPU research path with synthetic weights only; it is not real-time and not an upscaler.

## Next milestones

1. Add a PresentMon service mode for non-admin capture if Intel provides a supported service path.
2. Implement aligned A/B capture and multi-run statistical analysis.
3. Add a generic ReShade add-on deployment Provider with transactional add-on directory management.
4. Design a sandboxed external Provider protocol before accepting third-party adapters.
5. Re-audit DLSS 5 NR when NVIDIA ships RTX 40 support or a public SDK; update the matrix, tests and docs together.
6. Explore offline inference only with licensed weights and a clear redistribution policy.
7. Implement engine integrations behind explicit feature flags with reproducible samples.
