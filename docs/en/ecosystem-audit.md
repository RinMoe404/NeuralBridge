# Ecosystem Audit and License Report

<!-- doc-id: ecosystem-audit -->
> Language: **English** · [简体中文](../zh-CN/ecosystem-audit.md)

Audit date: 2026-12-21. This report records what the ecosystem actually is, based on live source, releases, license files and primary vendor documentation. Marketing claims and historical notes were not accepted without verification.

## Method and verification labels

- GitHub metadata was read through the REST API: repository state, stars, latest releases, asset names, sizes, automatic `sha256:` digests, commits and license files.
- Licenses were read from raw `LICENSE`/`license.txt` blobs, not from repository summaries.
- NVIDIA facts were taken from official GeForce news, developer blogs, the DLSS/Streamline repositories and license texts; independent measurements came from TechPowerUp, Digital Foundry, Tom's Hardware, PC Gamer and Igor's Lab.
- Labels: **VERIFIED** (primary source or independent test), **UNVERIFIED** (single community source), **CONTRADICTED** (conflicting evidence), **NOT FOUND** (no credible source).
- Reported gaps: Streamline 2.14.16 release ZIP contents were not fully enumerated; Hugging Face was unreachable from the audit host; no NVIDIA-published hash exists for circulating `nvngx_dlssnr.dll` builds.

## Official DLSS 5 findings

- DLSS 5 was unveiled at GTC March 2026 and launched September 3, 2026 in NBA 2K27. It is a **final-stage neural rendering pass**, not an upscaler. **VERIFIED**.
- Inputs publicly described: frame color and motion vectors; strict one-frame-in/one-frame-out; deterministic and temporally stable; single GPU up to 4K. **VERIFIED**.
- Neural effects include lighting/global illumination, ambient occlusion, contact shadows, reflections, skin subsurface scattering, hair/foliage transmission and material response. Face geometry is preserved; characters can be masked. **VERIFIED**.
- Super Resolution, Frame Generation/MFG, Ray Reconstruction and DLAA remain DLSS 4.5 technologies, independent from DLSS 5. Reflex and RTX VSR are separate. **VERIFIED**.
- Integration uses Streamline with a new plugin `sl.dlss_nr`, added in Streamline 2.14.0, plus an Unreal Engine 5 plugin for partners. **VERIFIED**.
- The public Streamline package declares `kFeatureDLSS_NR = 1004`, `UpliftInputColor`, `UpliftOutputColor` and `UpliftControlMask`, but does not ship the NR plugin, NR header, integration guide or `nvngx_dlssnr` runtime. NVIDIA staff state the DLSS 5 SDK is partner-only with no evaluation license. **VERIFIED**.
- The public NVIDIA/DLSS repository remains DLSS 4.5: no DLSS 5 release, no NR sample, no `nvngx_dlssnr.dll`. Latest release at audit time: 310.9.16. **VERIFIED**.
- NVIDIA RTX SDK license: redistribution only as object code embedded in a licensed application with material additional functionality; no standalone distribution; no reverse engineering; no bypass of technical limitations; no open-source relicensing. **VERIFIED**.

## Hardware and API contract

- Official GPU support: GeForce RTX 50 Series desktop/laptop, RTX Spark PCs and GeForce NOW Ultimate. RTX 40 was initially excluded; NVIDIA later said it plans RTX 40 support with no date. As of audit date no official RTX 40 release exists. **VERIFIED**.
- The gate is Blackwell-targeted compiled code and support policy, not a documented “PRIME” block. The model is FP8-based; FP4 is not the enabling requirement. **VERIFIED** (FP8) / **NOT FOUND** (PRIME).
- Community patch reports: an RTX 4090 ran Control with a 36–39% performance drop; an RTX 4080 report showed roughly 51% loss. These are unofficial, unsigned derivatives. **VERIFIED as reports**.
- Driver: GeForce Game Ready 616.64 at launch; OS support includes Windows 10 64-bit and Windows 11. No official minimum VRAM is published; practical 4K guidance favors RTX 5080/5090. **VERIFIED**.
- Performance is a fixed cost: Digital Foundry measured about 8.3 ms at 4K on RTX 5090; NBA 2K27 4K performance dropped about 51% (128.4 → 62.7 FPS). **VERIFIED**.
- Shipping titles by December 2026 included NBA 2K27, Hogwarts Legacy, War Thunder, Where Winds Meet, Portal with RTX and the Half-Life 2 RTX demo. Metro Redux exposes DLSS-NR in-game, but NVIDIA's own patch notes only claim DLSS Super Resolution; treat it as ambiguous. **VERIFIED/ambiguous**.
- The full 3D-guidance buffer contract is not public. Community injectors feed depth/motion through ReShade, but that is not an NVIDIA API contract. **NOT PUBLIC**.

## Community ecosystem audit

- **OptiScaler** (GPL-3.0, canonical): DX11/12/Vulkan upscaler and frame-generation middleware. No DLSS 5 NR paths; neural features are sharpening only. Its plugin SDK is MIT, the program is GPL. **VERIFIED**.
- **DLSS-NR forks** (Dagherbou, janblade, Skynizz, OpenNR-OptiScaler, wilsjo2 Display Filter): GPL-3.0 external tools. RTX 50 uses the signed runtime; RTX 20/30/40 requires an unsigned modified cross-generation DLL. None redistributes the NVIDIA runtime by design; some unlicensed runtime hosts do. **VERIFIED**.
- **RenoDX** (MIT) and **DLSSFix** keep Streamline/NGX hooks working under ReShade. A DLSS 5 add-on exists only as community source mirrors, not in the public main tree. **VERIFIED**.
- **ReShade** (BSD-3-Clause): generic injector and add-on host; the full add-on build is unsigned. Distribution is allowed with notices, but upstream asks users to download from reshade.me. **VERIFIED**.
- **DLSS5 Feeder** (MIT): ReShade add-on that synthesizes depth/motion. Requires a user-supplied NR runtime; performs no neural rendering itself. **VERIFIED**.
- **OpenDLSS-NR** (MIT, 1,109 stars): Vulkan reimplementation of the DLSS-NR network; no weights; Ada+ and `VK_KHR_cooperative_matrix`. **VERIFIED**.
- **dlssnr-pytorch** (MIT): PyTorch reimplementation and weight extraction; ships no weights; extraction requires a user-supplied NVIDIA DLL. **VERIFIED**.
- **three-dlss-nr** (MIT): three.js WebGPU/TSL port with synthetic weights only; same-resolution neural re-rendering, not an upscaler and not real-time. npm package is unpublished. **VERIFIED**.
- **GUI-DLSS5**: no license, self-described as built for a leaked DLSS 5, commits three 165 MB NR runtimes and a VSR DLL. **UNUSABLE**.
- **SmarterGamers DLSS5 Swapper**: code MIT, but commits NVIDIA-signed `nvngx_dlss.dll`, `nvngx_dlssd.dll`, `nvngx_dlssg.dll`, `sl.dlss_nr.dll` and a 165 MB `nvngx_dlssnr.dll` LFS object. Artifacts are not redistributable. Original upstream repo is deleted. **UNUSABLE as shipped**.
- **No DLSS-NR LoRA ecosystem exists.** GitHub searches for DLSS5 LoRA / dlssnr LoRA returned zero relevant repositories. What exists is full extracted checkpoints, quantized variants and weight-directory overrides. NeuralBridge does not fabricate LoRA support.

## License and redistribution risk

- Committing NVIDIA runtime DLLs into MIT/GPL/Apache repositories conflicts with the RTX SDK license: no standalone redistribution, no open-source relicensing, no reverse engineering. This is the dominant risk in this niche.
- Extracted model weights are derivatives of NVIDIA binaries; publishing them is redistribution. Extraction code can be MIT-clean, but the weights are not.
- GPL-3.0 Providers cannot be bundled into a permissive product. They may be managed as separate external programs downloaded from upstream, with source availability.
- Several projects have no license (`NODIX-TECH/DLSS-5-MANAGER`), custom non-commercial terms, or redistributed binaries with contradictory notices (`dlss-unlocked`, `janblade/dlssnr-runtimes`, `RankFTW/rhi-repo`). They are excluded.
- Supply-chain risk is real: fake malicious Feeder releases, bundled elevation helpers, `irm | iex` installers and star-farmed empty repositories. Star counts are not a quality signal.

## Performance and capture tooling

- **Intel PresentMon 2.6.1** (MIT): console flags are `--process_name`, `--output_file`, `--timed`, `--terminate_after_timed`, not `--csv`/`--capture_time`. ETW capture requires administrator or Performance Log Users; it is vendor-neutral and used by NVIDIA FrameView and CapFrameX. **VERIFIED**.
- **CapFrameX** (MIT plus bundled terms): REST API on localhost:1337 and an in-process MCP server (disabled by default). GUI-only capture otherwise. **VERIFIED**.
- **NVIDIA Nsight Systems/Graphics** are scriptable but proprietary and non-redistributable; FrameView and ICAT are GUI-only; ICAT has no CLI. **VERIFIED**.
- **Windows Graphics Capture** and Desktop Duplication are OS APIs; `xcap` (Apache-2.0) provides a Rust wrapper used by NeuralBridge. **VERIFIED**.
- Quality metrics: libjxl (BSD-3) ships Butteraugli and SSIMULACRA2 binaries; VMAF is BSD-2-Clause-Patent and requires y4m; PSNR/SSIM are implemented locally in Core. **VERIFIED**.
- Streamline (MIT source) still ships proprietary NVIDIA plugin binaries; its public package lacks DLSS 5 NR implementation.

## What NeuralBridge adopts and rejects

Adopted:

- Apache-2.0 Rust stack, `rmcp` MCP SDK, GPUI Kit UI.
- ReShade and RenoDX as inspectable, permissively licensed add-on ecosystems.
- OptiScaler family only as separately installed GPL external tools.
- PresentMon as the primary frame-time tool, with an explicit admin requirement and OptiScaler log analysis fallback.
- Vendor-neutral quality metrics and Windows capture.

Rejected:

- Any leaked, patched or unsigned NVIDIA NR runtime as a distributed artifact.
- No-license wrappers and repositories that commit NVIDIA DLLs.
- Claims of “DLSS LoRA” or an official DLSS 5 NR path on Ada.
- Anti-cheat protected game deployment and any bypass capability.
- Fake public APIs for unimplemented P2–P5 features.

## Open evidence gaps

- No NVIDIA-published SHA-256 exists for circulating `nvngx_dlssnr.dll` builds; five variants share the same size but different hashes.
- The official Streamline release ZIP was not fully enumerated; the signed `sl.dlss_nr.dll` is observed in circulation, but the public package lacks headers/docs.
- NVIDIA's exact distribution channel for `nvngx_dlssnr.dll` is undocumented; only “partner SDK” is confirmed.
- Metro Redux DLSS-NR support is visible in-game but not claimed in NVIDIA marketing.
- Future RTX 40 official support may change the compatibility verdict; it must be re-audited when NVIDIA ships a driver or SDK update.
