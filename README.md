# NeuralBridge — DLSS5-MCP

<!-- doc-id: readme -->
> Language: **English** · [简体中文](README.zh-CN.md)

[![CI](https://github.com/RinMoe404/NeuralBridge/actions/workflows/ci.yml/badge.svg)](https://github.com/RinMoe404/NeuralBridge/actions/workflows/ci.yml)

**Agent-native neural rendering infrastructure for NVIDIA DLSS 5, runtime management, model inspection and automated optimization.**

NeuralBridge is an open-source Rust workspace that discovers hardware and games, manages pinned neural-rendering resources and version-isolated Provider adapters, deploys them through audited transactions with full rollback, and exposes every core capability through both a `neuralbridge` CLI and a `dlss5-mcp` MCP server. A GPUI Kit desktop dashboard reads the same Core state.

The project is built around one rule: **do not claim what the hardware, licenses and source code do not support.**

## The DLSS 5 reality check

DLSS 5 Neural Rendering is a new final-stage neural pass, not an upscaler. It uses the frame color and motion vectors, runs through the proprietary Streamline `sl.dlss_nr` plugin, and is **officially supported only on GeForce RTX 50 Series (Blackwell) and RTX Spark as of 2026-12-21**. The DLSS 5 SDK is partner-only; NVIDIA states that RTX 40 support is planned with no release date. NVIDIA's RTX SDK license prohibits standalone redistribution and reverse engineering.

Therefore, on the validation machine (RTX 4090 D, Ada, SM 8.9):

- Official DLSS 5 NR: **unsupported**; NeuralBridge reports this verdict with evidence instead of pretending otherwise.
- Community-patched Ada runtimes exist, but they are unsigned derivatives of NVIDIA binaries. NeuralBridge never downloads, patches or redistributes them; it can deploy a user-supplied copy with an explicit SHA-256 for offline validation.
- The first game loop was validated with DLSS 4.5 Super Resolution, Ray Reconstruction and Frame Generation through OptiScaler. Later, DLSS 5 NR itself was executed on RTX 4090 D using a user-supplied community-patched 310.9.16 runtime through the OptiScaler DLSS-NR Provider (unofficial; not redistributed).

## What works today (v0.2.0)

| Phase | Capability | Status |
|---|---|---|
| P0 | Hardware detection, compatibility matrix, Steam/Epic/GOG scanning, PE-based render API and anti-cheat inspection, pinned resource store, i18n, CLI, MCP | **Complete** |
| P1 | Version-isolated Provider framework, OptiScaler/ReShade/PresentMon adapters, transactional deployment, health checks, crash recovery, rollback | **Complete** |
| P1 | Real offline-game closed loop | **Complete on Cyberpunk 2077** with DLSS 4.5 SR/RR/FG via OptiScaler; full deploy → run → capture → rollback evidence |
| P1 | DLSS 5 NR game run | **Official support blocked; community path validated**: `optiscaler-dlssnr` runs a user-supplied patched runtime on RTX 4090 D (unofficial, not redistributed) |
| P2 | PresentMon parser/runner, frame-time metrics, Windows capture, PSNR/SSIM comparison | **Implemented**; PresentMon live capture needs administrator or Performance Log Users (validation host was non-admin; OptiScaler frame-time logs were used instead) |
| P2 | Automatic parameter search / optimization loop | **Not implemented**; no fake CLI or MCP tools exist for it |
| P3 | Offline image/video NR, model conversion, quantization | **Not implemented**; licensed model entries and provenance policy are cataloged |
| P4 | Real DLSS-NR LoRA training/merge/load | **Not implemented**; no licensed DLSS-NR LoRA ecosystem exists, so none is fabricated |
| P5 | Unreal/Godot/three.js programmable integration | **Not implemented**; honest engine descriptors only |

## Architecture

```text
┌──────────────────────┐   ┌──────────────────────┐   ┌──────────────────────┐
│ neuralbridge CLI     │   │ dlss5-mcp (stdio)    │   │ neuralbridge-gui     │
│ localized human/JSON │   │ dynamic tool catalog │   │ GPUI Kit dashboard   │
└───────────┬──────────┘   └───────────┬──────────┘   └───────────┬──────────┘
            └──────────────────────────┼──────────────────────────┘
                                       ▼
                         ┌─────────────────────────────┐
                         │ neuralbridge-core           │
                         │ hardware · compat · games   │
                         │ resources · providers       │
                         │ transactions · deploy       │
                         │ jobs · perf · quality       │
                         └──────────┬──────────────────┘
                                    ▼
              pinned content store · versioned provider installs
              backups · transaction manifests · persistent jobs
```

- **Machine interfaces are English and stable.** Error codes, JSON fields, CLI commands and MCP tools never change with UI language.
- **Human text is localized.** English and Simplified Chinese catalogs are checked for key parity and placeholder consistency.
- **Every write is reversible.** Deployment plans are dry-runnable; apply creates a transaction with original hashes and backups; rollback refuses modified targets.
- **Providers are isolated and honest.** Capabilities are declared per manifest and only exposed when a compiled adapter implements them.
- **Anti-cheat and system paths are hard boundaries.** No force flag can bypass them.

## Quick start

Prerequisites: Windows 10/11 64-bit, an NVIDIA driver with `nvidia-smi`, Rust stable 1.100.1+ (required by GPUI Kit's macros), and a NVIDIA RTX GPU for DLSS paths.

```powershell
git clone https://github.com/RinMoe404/NeuralBridge.git
cd NeuralBridge

cargo build --release -p neuralbridge-cli -p dlss5-mcp

# Hardware, compatibility, games
.\target\release\neuralbridge.exe hw detect --json
.\target\release\neuralbridge.exe compat check dlss5_nr
.\target\release\neuralbridge.exe games scan

# Pinned resources and Provider installation
.\target\release\neuralbridge.exe resources install presentmon
.\target\release\neuralbridge.exe providers install optiscaler

# Deployment is always planned first, then applied with explicit confirmation
.\target\release\neuralbridge.exe deploy plan --game steam:1091500 --provider optiscaler
.\target\release\neuralbridge.exe deploy apply  --game steam:1091500 --provider optiscaler --yes
.\target\release\neuralbridge.exe deploy status
.\target\release\neuralbridge.exe deploy rollback <transaction-id>
```

Register the MCP server with an agent client:

```json
{
  "mcpServers": {
    "dlss5-mcp": {
      "command": "F:/NeuralBridge/target/release/dlss5-mcp.exe",
      "args": ["--data-dir", "C:/Users/you/AppData/Local/NeuralBridge"]
    }
  }
}
```

MCP tools are re-evaluated on every `tools/list` request. Deployment tools appear only after a game index exists and a deploy-capable Provider is installed. Mutating tools require `confirm=true`; long-running operations return a job id that is polled with `jobs_status`.

## Verified on this machine

- GPU: NVIDIA GeForce RTX 4090 D, 49,140 MiB, driver 621.47, CUDA 13.5, Ada, `sm_89`.
- Host: Windows 11 26H2 build 26300, AMD EPYC 4585PX, 63 GB RAM.
- Game index: 75 Steam entries after filtering tools and community apps; anti-cheat titles are marked and permanently refused.
- Closed loop: Cyberpunk 2077 (`steam:1091500`) with DLSS Transformer + Frame Generation + Path Tracing; OptiScaler injected as `dxgi.dll`.
- DLSS 5 NR community validation: OptiScaler-DLSSNR 0.2.0 + user-supplied 310.9.16 patched runtime; log shows `DlssNr.Enabled: true` and `DLSS-NR cost` averaging 1.936 ms; transaction `c5877209…` rolled back and all 17 files removed.
- Runtime evidence: NGX `EvaluateFeature` with DLSSD depth/velocity/output, `Upscaling done: true`, DLSSG `eOn`, observed 4.6–5.6 ms presents.
- Measurement: 9,800 captured frame times over 51.5 s → 190.2 avg FPS, 5.26 ms average, 114.6 FPS 1% low.
- Captures: two 3840×2160 frames, SSIM 0.9888 / PSNR 43.24 dB for consecutive injected frames; a no-injection baseline was captured after rollback.
- Rollback: `dxgi.dll` and `OptiScaler.ini` removed, original state restored, deployment status empty.
- GUI: GPUI Kit dashboard rendered with 2/2 healthy Providers and 75 indexed games.

Full evidence and limitations: [docs/en/performance-validation.md](docs/en/performance-validation.md).

## Safety and licensing

- No distribution of NVIDIA DLLs, model weights, leaked runtimes or commercial game assets.
- No anti-cheat bypass; protected titles are refused by both file signatures and a known-app-id table.
- No system DLL modification; deployment requires `allowGameModification=true` and `--yes`.
- GPL Providers (OptiScaler family) are downloaded from upstream as separate external tools, never bundled or linked.
- The repository is Apache-2.0. Third-party notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Documentation

- [Documentation index](docs/en/README.md)
- [Architecture](docs/en/architecture.md)
- [Ecosystem audit and license report](docs/en/ecosystem-audit.md)
- [Compatibility matrix](docs/en/compatibility-matrix.md)
- [Installation](docs/en/installation.md)
- [CLI reference](docs/en/cli-reference.md)
- [MCP API](docs/en/mcp-api.md)
- [Provider development](docs/en/provider-development.md)
- [Security and licensing](docs/en/security-and-licensing.md)
- [Community DLSS 5 NR ecosystem](docs/en/dlssnr-community.md)
- [Performance validation](docs/en/performance-validation.md)
- [Roadmap](docs/en/roadmap.md)
- [Troubleshooting](docs/en/troubleshooting.md)
- [Stage report](docs/en/stage-report-p0.md)
- [Architecture decision records](docs/en/adr/0001-rust-and-gpui-kit.md)

## Contributing and license

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). Changes require bilingual documentation, a green `cargo run -p xtask -- all`, and no violation of the 400/500-line rule.

Licensed under the [Apache License 2.0](LICENSE). NeuralBridge is not affiliated with or endorsed by NVIDIA, Intel, AMD, ReShade, OptiScaler or RenoDX.
