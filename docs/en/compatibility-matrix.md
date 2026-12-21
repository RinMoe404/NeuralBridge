# Compatibility Matrix

<!-- doc-id: compatibility-matrix -->
> Language: **English** · [简体中文](../zh-CN/compatibility-matrix.md)

Compatibility is evaluated against the persisted hardware snapshot and documented rules. Statuses: `supported`, `unsupported`, `unknown`, `notApplicable`. Unknown is a valid, honest result.

## Verdict rules

- Architecture is derived from `nvidia-smi` Product Architecture when available, otherwise from product family names. Unknown names stay unknown.
- Driver versions are compared numerically component by component.
- DLSS 5 NR requires Blackwell, driver ≥ 616.64 and Windows; it is not inferred from DLSS 4.5 support.
- Platform-level support does not imply per-game support. A game must expose the feature and, for DLSS 5 NR, be built against the partner SDK.
- Provider compatibility additionally checks supported APIs, architectures and NVIDIA runtime requirements.

## Verified host

| Item | Value |
|---|---|
| GPU | NVIDIA GeForce RTX 4090 D |
| VRAM | 49,140 MiB |
| Architecture | Ada Lovelace |
| Compute capability | 8.9 (`sm_89`) |
| Driver | 621.47 |
| CUDA UMD | 13.5 |
| OS | Windows 11 26H2, build 26300 |
| CPU / RAM | AMD EPYC 4585PX / 63,015 MiB |
| Validation | `neuralbridge hw detect`, live snapshot |

## Feature matrix

| Feature | Verdict on RTX 4090 D | Requirements | Notes |
|---|---|---|---|
| `dlss5_nr` | **unsupported officially** | RTX 50/RTX Spark, driver ≥ 616.64, partner SDK | NVIDIA says RTX 40 support is planned, no date. Community-patched runtimes run NR on RTX 20/30/40; NeuralBridge validated this on 4090 D with a user-supplied runtime (unofficial, not redistributed). |
| `dlss4_sr` | **supported** | RTX 20 Series or newer | Transformer super resolution; can run alongside DLSS 5 on supported GPUs. |
| `dlss3_fg` | **supported** | RTX 40 Series or newer, driver ≥ 537.42 | Frame Generation 2x on Ada. |
| `dlaa` | **supported** | RTX 20 Series or newer | Native-resolution DLSS. |
| `reflex` | **supported** | GTX 900 Series or newer | Latency reduction, not neural. |
| `mfg` | **unsupported** | RTX 50 Series only, driver ≥ 571.96 | Multi Frame Generation 3x–6x is Blackwell-only. |
| `vsr` | **supported** | RTX 20 Series or newer | RTX Video Super Resolution is separate from DLSS 5. |

Official evidence URLs are embedded in every compatibility result (`nvidia.com` DLSS 5 launch, TechPowerUp RTX 50-only report, NVIDIA RTX SDK license).

## Provider compatibility

| Provider | Version | License | Host verdict | Deploy capability | Notes |
|---|---|---|---|---|---|
| PresentMon | 2.6.1 | MIT | Compatible | None | ETW capture requires admin or Performance Log Users. |
| ReShade | 6.9.1 | BSD-3-Clause | Compatible | Not claimed | Unsigned full add-on build; installation/health only. |
| OptiScaler | 0.9.5 | GPL-3.0 external | Compatible | DLL + INI proxy plan | Canonical OptiScaler does not provide DLSS 5 NR. |
| OptiScaler DLSS-NR | 0.2.0 | GPL-3.0 external | Compatible with user-supplied runtime | DLL + forwarder + runtime + INI proxy plan | **Integrated and validated on RTX 4090 D** with the community-patched runtime; unofficial. |

## Game targets observed

| Game | ID | Engine / API | Anti-cheat | DLSS files | Deployment |
|---|---|---|---|---|---|
| Cyberpunk 2077 | `steam:1091500` | Custom REDengine / DX12 | None detected | 10 | Validated closed loops for DLSS 4.5 and community DLSS 5 NR (user-supplied runtime); rolled back cleanly |
| Phasmophobia | `steam:739630` | Unity / DX11 | None detected | 0 | Scan-only; no DLSS/upscaler input for meaningful NR |
| Counter-Strike 2 | `steam:730` | Custom / unknown | VAC (known table) | 0 | Permanently refused |
| Apex Legends | `steam:1172470` | Custom / DX12 | Easy Anti-Cheat (known table) | 0 | Permanently refused |
| Call of Duty | `steam:1938090` | Custom / DX12 | Ricochet (known table) | 18 | Permanently refused |
| HELLDIVERS 2 | `steam:553850` | Custom / unknown | nProtect file evidence | 2 | Refused |

The index is conservative: known anti-cheat app IDs are blocked even when guard files are absent before first launch.

## What “unsupported” means

- The feature is not offered by the official platform contract. NeuralBridge will not patch drivers or binaries. A user-supplied community-patched runtime can be deployed through the opt-in `optiscaler-dlssnr` Provider; the official verdict remains unsupported.
- A game may still use DLSS 4.5 SR/RR/FG on Ada; those are separate features and are genuinely supported.
- If NVIDIA later ships official RTX 40 DLSS 5 support, update the feature rule, evidence URLs, tests and this matrix together.
- “Unknown” means the GPU or driver could not be identified, not that the feature works. Agents must treat it as a blocker unless evidence is supplied.
