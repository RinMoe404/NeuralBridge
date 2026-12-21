# Third-Party Notices

<!-- doc-id: third-party-notices -->
> Language: **English** · [简体中文](THIRD_PARTY_NOTICES.zh-CN.md)

This file summarizes third-party components and distribution boundaries. It does not replace the authoritative license texts linked below.

## Project license

NeuralBridge source code is licensed under the Apache License 2.0. See [LICENSE](LICENSE).

## Rust dependencies

The workspace depends on the following families of crates (direct dependencies; transitive licenses remain in effect):

- `serde`, `serde_json`, `thiserror`, `anyhow`, `tracing`, `walkdir`, `hex`, `uuid`, `chrono`, `url`, `semver` — MIT and/or Apache-2.0.
- `tokio`, `tokio-util` — MIT.
- `reqwest` — MIT and/or Apache-2.0.
- `sha2` — MIT and/or Apache-2.0.
- `goblin` — MIT.
- `image` — MIT and/or Apache-2.0.
- `zip` — MIT.
- `sevenz-rust` — Apache-2.0.
- `fs2` — MIT and/or Apache-2.0.
- `csv` — MIT and/or Unlicense.
- `sysinfo` — MIT.
- `sys-locale` — MIT and/or Apache-2.0.
- `winreg` — MIT.
- `rmcp` (official Model Context Protocol Rust SDK) — Apache-2.0.
- `xcap` — Apache-2.0.
- `gpui-kit` and the GPUI Component/GPUI Base layers — Apache-2.0; GPUI itself is distributed by Zed Industries under its published license terms. Vendored platform dependencies retain their own licenses.

The exact resolved versions and license metadata are recorded in `Cargo.lock` and can be audited with `cargo metadata` and `cargo deny` in downstream pipelines.

## Runtime-downloaded providers and resources

NeuralBridge does not commit these binaries to the repository. It downloads pinned upstream assets at install time and records their hashes:

- **Intel PresentMon 2.6.1** — MIT License. Redistributable with notice.
- **ReShade 6.9.1 Setup** — BSD-3-Clause. Downloaded from the official site; the full add-on build is unsigned. Upstream asks users to obtain binaries from reshade.me.
- **OptiScaler 0.9.5** — GPL-3.0. Treated strictly as a separate external tool; never bundled or linked into NeuralBridge binaries. Upstream warns against use in anti-cheat protected online games.
- **OptiScaler DLSS-NR 0.2.0** — GPL-3.0 external tool; intentionally excludes the NVIDIA NR runtime.
- **DLSS5 Feeder 2.0.0** — MIT License. A ReShade add-on that requires a user-supplied NR runtime.
- **RenoDX snapshot add-ons** — MIT License.
- **libjxl 0.13.0 Windows tools** — BSD-3-Clause, providing Butteraugli and SSIMULACRA2 binaries.

All download URLs, sizes and SHA-256 digests are pinned in `catalog/resources.json`. GPL sources are available from the upstream repositories.

## NVIDIA proprietary components

The following are **not** distributed by NeuralBridge and are cataloged as metadata only:

- NVIDIA DLSS SDK 310.9.16 runtime DLLs (`nvngx_dlss.dll`, `nvngx_dlssd.dll`, `nvngx_dlssg.dll`, ...).
- NVIDIA Streamline prebuilt plugins, including `sl.dlss_nr.dll`.
- DLSS 5 NR model weights and community-patched cross-generation runtimes.

They remain governed by the NVIDIA RTX SDKs License: no standalone redistribution, no reverse engineering or circumvention, and no relicensing under an open-source license. A user may install a copy they are authorized to use, with an explicit SHA-256; NeuralBridge never fetches or patches these files.

## Third-party source references

Research and compatibility decisions cite primary sources including NVIDIA GeForce news and developer documentation, the NVIDIA/DLSS and NVIDIA-RTX/Streamline repositories and license texts, TechPowerUp, Digital Foundry, Tom's Hardware, Igor's Lab, and upstream project repositories. See `docs/en/ecosystem-audit.md` for URLs and verification labels. Project names and trademarks belong to their respective owners; NeuralBridge is not affiliated with or endorsed by them.
