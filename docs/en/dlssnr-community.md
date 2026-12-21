# Community DLSS 5 NR Ecosystem and Integration

<!-- doc-id: dlssnr-community -->
> Language: **English** · [简体中文](../zh-CN/dlssnr-community.md)

This page classifies the community DLSS 5 ecosystem into five categories and records exactly what NeuralBridge integrates, what it only catalogs, and what it refuses to redistribute. Official NVIDIA support remains RTX 50/RTX Spark only.

## Five community categories

1. **Hardware-unlock builds** — modified `nvngx_dlssnr.dll` or unlock packages that make NR run on RTX 20/30/40, and multi-frame-generation unlocks. They are derivatives of NVIDIA binaries and have no redistribution grant.
2. **Enhanced runtimes** — OptiScaler forks adding neural-rendering passes, multi-pass control, color composition, INT8/FP8/NVFP4 kernels and frame-generation tuning.
3. **Model modifications** — retrained/fine-tuned networks, quantized models, extracted weights and partial weight overrides. Quantized models and full checkpoints are not LoRA adapters.
4. **Standalone inference** — clean-room/reimplemented networks (OpenDLSS-NR, dlssnr-pytorch, DLSS5-Pytorch, three-dlss-nr) that need user-supplied weights or ship extracted weights.
5. **Injection and management tools** — ReShade, RenoDX, DLSS5 Feeder, Display Filter, NR Nexus, DLSS Unlocked and installers. They configure or feed the runtime; they are not themselves NR models.

## Hardware-unlock derivatives

Verified on the validation host:

- NVIDIA-signed original 310.9.16 (RTX 50-only): `2bc19bc09a7b89dd44f73e2ac0108fcc586e2154bdd0830f242f4f040e28789f` (also present in Portal RTX's own `.trex` folder).
- Community-patched 310.9.16 for RTX 20/30/40 from the local `DLSSNR-DLL-Options` package: `a8a237a967469c455a84654932b513ab656fbaa1e0c44504b1e1bf0890f902b8`, unsigned, version 310.9.16.0.
- Another 165 MB runtime in a local game folder: `f95feb54137ea11979f9b4ec4f00afd84b5c98a5624d3388fbf6a87714a39fcc`; Authenticode reports HashMismatch (modified 310.8.3.0).
- A different 276 MB unsigned 310.9.16 build (`60511921…`) also exists locally, showing that multiple patched variants circulate.

NeuralBridge never downloads, patches or ships these files. It accepts a user-supplied runtime only with an explicit SHA-256 and records it as non-redistributable.

## Enhanced runtime forks

| Project | Status in NeuralBridge | Notes |
|---|---|---|
| OptiScaler DLSS-NR (Dagherbou v0.2.0) | **Integrated Provider** (`optiscaler-dlssnr`) | GPL-3.0 external tool downloaded from upstream; user supplies `nvngx_dlssnr.dll`; injects proxy DLL, forwarder and INI. |
| OptiScaler NR PreSR Multipass (wilsjo2) | Cataloged metadata-only | Large releases and optional kernels/weights require user review. |
| OptiScaler-F5 (janblade) | Cataloged metadata-only | Optional weights and INT8 kernels have undocumented provenance. |
| OptiScaler-NR-PreSR-MFG (ShyVortex) | Not auto-integrated | Community fork with MFG unlock; follows external-tool policy. |

## Model modifications and quantization

- NR Nexus (williamstosh v1.8.0): ReShade add-on with chained NR passes. Releases bundle a community-modified NR DLL and NVIDIA runtimes; source is MIT but artifacts are not redistributable. Cataloged metadata-only.
- OptiScaler NR: INT8/FP8/NVFP4 kernels and optional model variants. No verified license covers these weights; user-supplied only.
- OptiScaler-F5: optional model weights and INT8 kernels; provenance undocumented, metadata-only.
- DLSS5-Pytorch (DylanWaken): MIT code with extracted FP8/FP16 checkpoints in Git LFS. NeuralBridge does not download or redistribute the checkpoints; metadata-only.
- True LoRA adapters (low-rank delta on a frozen base) remain unverified/nonexistent in the audited ecosystem. The project does not expose fake LoRA tools.

## Standalone inference and training

- OpenDLSS-NR (MIT, no weights, Vulkan reimplementation, Ada+): cataloged metadata-only; inference provider not implemented yet.
- dlssnr-pytorch (MIT, no weights, BYO DLL for extraction): cataloged metadata-only.
- three-dlss-nr (MIT, synthetic weights only, WebGPU): cataloged metadata-only; not real-time and not an upscaler.
- openNR (`clshortfuse/openNR`, MIT builder): rebuilds compatibility runtimes locally from a user-supplied base DLL; no binaries or weights are distributed. Cataloged metadata-only; a build Provider is future work.
- DLSS5-Pytorch training research: see above; not automatically installed.

## Injection and management tools

- ReShade (BSD-3-Clause) and RenoDX/DLSS5 Feeder (MIT) are cataloged and usable as external add-ons; install/health only, deployment not claimed.
- Display Filter (GPL-3.0, wilsjo2) is a standalone screen overlay; cataloged metadata-only because releases may bundle derived models.
- DLSS Unlocked (ShyVortex) bundles patched NVIDIA DLLs and third-party binaries; cataloged metadata-only and not redistributed.
- GUI-DLSS5 has no license and commits NVIDIA runtimes; excluded.
- MagicalGirl DLSS5 Bridge found locally has no explicit license grant (default all rights reserved); excluded until licensed.

## Validated community DLSS 5 NR run on RTX 4090 D

Environment: RTX 4090 D 48 GB, Ada `sm_89`, driver 621.47, Windows 11 26H2. Game: Cyberpunk 2077 `steam:1091500` (DX12, DLSS Transformer + Frame Generation + path tracing).

1. Installed GPL OptiScaler-DLSSNR 0.2.0 (SHA-256 `8eece7a4d7de6de5917f0c99ac60540b2d77022e7699bba717b0a6d9e1829bce`).
2. Installed the user-supplied community-patched runtime `a8a237a967469c455a84654932b513ab656fbaa1e0c44504b1e1bf0890f902b8` through `resources install --local-file --sha256`.
3. Provider health passed: OptiScaler.dll, forwarder, base config, user runtime and manifest hash.
4. Deployment plan: 17 files, no conflicts, proxy `dxgi.dll`, plus `nvngx.dll_dlssnr.dll`, `nvngx_dlssnr.dll`, OptiScaler libs and generated INI with `[DlssNr] Enabled=true`.
5. Applied transaction `c5877209-7285-40c2-b626-9edcce4ee080`.
6. Launched the game. `OptiScaler.log` contains 131 DLSS-NR lines: `DlssNr.Enabled: true`, exposure scan, `DLSS-NR readback` for structure/tone/skin and nn. `DlssNr_Dx12::Dispatch DLSS-NR cost` samples: 7, average **1.936 ms**, min 1.54 ms, max 2.14 ms.
7. Captured three 1024x768 window frames of the running title screen; the game overlay reported about 385 FPS on the menu while NR was active.
8. Closed the game and rolled back. All 17 deployed files were removed; transaction state `rolledBack`; deployment status empty. Empty directories and `OptiScaler.log` are cleaned by the updated rollback/provider cleanup, verified by new tests.

## Policy and integration matrix

| Category | Integrate automatically? | How NeuralBridge handles it |
|---|---|---|
| Official NVIDIA runtime (RTX 50) | No | Catalog metadata only if proprietary; never redistribute. |
| Community-patched runtime (Ada) | **No download** | User-supplied file with explicit SHA-256; stored and deployed locally as non-redistributable. |
| GPL runtime frontends | Yes, from upstream | Downloaded at install time; kept as external tools; never bundled. |
| MIT/BSD add-ons | Yes, when pinned | Pinned downloads; install/health; deployment only when a tested adapter exists. |
| Extracted weights/models | No | Metadata-only; user must supply authorized files. |
| Training/LoRA | No | No verified ecosystem or licensed base weights; not exposed. |
| Anti-cheat protected games | Never | Permanently refused, independent of Provider. |

License warning: NVIDIA's RTX SDK license prohibits reverse engineering, bypassing technical limitations and standalone redistribution. The community-patched runtime is user-supplied and unofficial; NeuralBridge does not claim NVIDIA authorization, does not redistribute it and limits the path to offline single-player validation.
