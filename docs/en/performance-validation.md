# Performance and Quality Validation

<!-- doc-id: performance-validation -->
> Language: **English** · [简体中文](../zh-CN/performance-validation.md)

Validation date: 2026-12-21. This report records only measurements actually taken on the validation host. It does not claim DLSS 5 NR execution.

## Environment

| Item | Value |
|---|---|
| GPU | NVIDIA GeForce RTX 4090 D |
| Architecture | Ada, `sm_89` |
| VRAM | 49,140 MiB |
| Driver | 621.47 |
| CUDA UMD | 13.5 |
| OS | Windows 11 26H2 build 26300 |
| CPU / RAM | AMD EPYC 4585PX / 63,015 MiB |
| Privileges | Standard user (not administrator) |
| Capture | Windows Graphics Capture via `xcap` (3840×2160 desktop) |

## Game configuration

- Game: Cyberpunk 2077, `steam:1091500`, custom REDengine, DX12, no anti-cheat detected, 10 DLSS-related files.
- User settings at validation: `ResolutionScaling = DLSS`, `DLSS_BackendPreset = Transformer`, `DLSSFrameGen = true`, path tracing enabled, resolution 2560×1440.
- This means the game performs DLSS 4.5 Super Resolution + Ray Reconstruction + Frame Generation — real neural rendering on Ada — but **not DLSS 5 Neural Rendering**, which is officially RTX 50-only.

## Deployment evidence

Plan:

- Injection method: proxy DLL.
- Deployment root: `...\Cyberpunk 2077\bin\x64` (the executable directory, not the install root).
- Operations: write `dxgi.dll` from the pinned OptiScaler resource; write generated `OptiScaler.ini`.
- Conflicts: none. The proxy was free and all targets were safe.

Applied transaction: `a90b8bd5-411a-47ca-8ad5-88395d4bac1c`.

- OptiScaler archive: `77e3ed76bed04e1fb32bacb5a72799ff172f3da22ed5231c0cf3e84fe6761662`.
- Deployed `dxgi.dll` (26,052,912 bytes): `e2300905b2b7e6e14c8c4b02c0c555c4582fafc92a2e36e117ce027b7e259d59`.
- Generated `OptiScaler.ini` (182 bytes): `068212e60a9ca785d24379c28400caff66a7d427f4d39460bfc4dfa7d8a17959`.
- Original files did not exist, so rollback removes both; the manifest records this explicitly.

## Runtime evidence

OptiScaler log after launching `Cyberpunk2077.exe`:

```text
StreamlineHooks::hkslDLSSGSetOptions DLSSG Modified Mode: eOn
StreamlineHooks::hkslEvaluateFeature frameIndex: 3958
NVSDK_NGX_D3D12_EvaluateFeature Handle: 1000000
DLSSDFeatureDx12::Evaluate Depth exist, ... Velocity exist, ... Output exist, ...
NVSDK_NGX_D3D12_EvaluateFeature Upscaling done: true
LocalPresent SyncInterval: 0, Flags: 200, Frametime: 4.600 ms
```

This demonstrates the injected runtime intercepting Streamline/NGX, exercising DLSS Ray Reconstruction (DLSSD) and DLSS SR, enabling Frame Generation and presenting frames. GPU utilization observed at 95%; VRAM about 9.6 GB.

## Performance metrics

The game ran on the title/menu scene. PresentMon live ETW capture was attempted and failed with `access denied` because the validation process was not administrator and not in Performance Log Users. Instead, the injected runtime's own `Frametime:` values were extracted into a PresentMon-compatible CSV and analyzed by `neuralbridge perf analyze`.

| Metric | Value |
|---|---|
| Frames | 9,800 |
| Duration | 51,517.791 ms |
| Average FPS | 190.23 |
| Average frame time | 5.2569 ms |
| 1% low FPS | 114.64 |
| 0.1% low FPS | 11.59 |
| Min / max instantaneous FPS | 1.09 / 1,152.07 |

The min/max extremes reflect startup/loading hitches and occasional log noise; 1%/0.1% lows are more useful. The scene is not a representative in-game benchmark and must not be presented as gameplay FPS.

## Image quality

Captured two 3840×2160 frames while injected, one second apart:

- MSE 3.0856; PSNR 43.2374 dB; SSIM 0.98878 — high temporal stability on a live menu.

After rollback, the game was launched without injection and two baseline frames were captured:

- Baseline consecutive frames: PSNR 26.21 dB, SSIM 0.6249 — the menu animation changes significantly between captures.
- Cross-state frame comparison: PSNR 25.44 dB, SSIM 0.4875 — **informational only**, because the frames are not the same scene/time and do not isolate rendering quality.

NeuralBridge's `quality compare` correctly reports that these are not aligned A/B measurements; a real quality study needs identical camera/save state and frozen animation.

## Baseline and rollback

- `deploy status` after rollback: empty deployment list.
- `dxgi.dll` and `OptiScaler.ini` absent from the game directory.
- Transaction state: `rolledBack`; no active deployment.
- The persisted transaction manifest and evidence CSV/log are kept under `target/evidence/` for audit.
- The runtime log `OptiScaler.log` created by the third-party tool was copied to evidence and removed from the game directory. It is a diagnostic artifact, not part of the transaction payload.

## Reproducibility and limitations

1. Configure `allowGameModification=true`, run `deploy plan`, then `deploy apply --yes`. Never skip the plan review.
2. Start the game yourself; NeuralBridge does not auto-launch or terminate games.
3. Run as administrator (or join Performance Log Users) to use PresentMon live ETW. The non-admin path used here relies on the Provider's frame-time log.
4. This run does not prove DLSS 5 NR on Ada. It proves the infrastructure and an official DLSS 4.5 neural pipeline; DLSS 5 NR remains blocked by NVIDIA's partner-only SDK and RTX 50-only support.
5. No automatic parameter optimization was performed; P2's optimization loop remains unimplemented.
6. Values are single-run observations, not a statistically rigorous benchmark; they are recorded as engineering evidence, not marketing claims.

Machine-readable reports, the transaction manifest, a runtime log excerpt and the GPUI dashboard screenshot are committed under `evidence/p0-validation/`.

## Community DLSS 5 NR validation (v0.2.0)

After the official-verdict sections above, DLSS 5 NR itself was executed on RTX 4090 D through the `optiscaler-dlssnr` Provider with a user-supplied community-patched 310.9.16 runtime (`a8a237a967469c455a84654932b513ab656fbaa1e0c44504b1e1bf0890f902b8`) and OptiScaler-DLSSNR 0.2.0 (`8eece7a4d7de6de5917f0c99ac60540b2d77022e7699bba717b0a6d9e1829bce`). Transaction `c5877209-7285-40c2-b626-9edcce4ee080` deployed 17 files; the game log shows `DlssNr.Enabled: true`, 131 DLSS-NR lines, `DLSS-NR readback` and seven `DLSS-NR cost` samples averaging 1.936 ms (min 1.54, max 2.14). Three 1024x768 window frames were captured; the title screen overlay showed about 385 FPS. Rollback removed all 17 files, pruned empty directories and cleaned `OptiScaler.log`. This is an unofficial community path; it does not change NVIDIA's official RTX 50-only verdict or the redistribution restrictions.
