# ADR 0002: License and Redistribution Policy

<!-- doc-id: adr-0002 -->
> Language: **English** · [简体中文](../../zh-CN/adr/0002-license-and-redistribution-policy.md)

## Context

The DLSS ecosystem mixes permissive add-ons, GPL middleware, proprietary NVIDIA binaries, unlicensed wrappers and leaked runtimes. Committing or mirroring proprietary DLLs would violate NVIDIA's RTX SDK license and poison the open-source repository.

## Decision

- License NeuralBridge under Apache-2.0.
- Catalog every resource with SPDX metadata, a redistribution flag, an install policy and a pinned SHA-256 where automatic download is allowed.
- Never commit or mirror NVIDIA DLLs, model weights, patched cross-generation runtimes or game assets.
- Treat GPL Providers as external tools downloaded from upstream; never bundle or link them.
- Permit metadata-only entries for proprietary SDKs and research code; require user-supplied files with explicit hashes for proprietary runtimes.
- Exclude no-license projects and projects that redistribute NVIDIA DLLs from the catalog.

## Consequences

- The repository remains license-clean and distributable.
- Users must obtain proprietary runtimes from authorized sources themselves; NeuralBridge cannot provide DLSS 5 NR binaries.
- GPL Provider users receive the program from upstream, preserving source availability and copyleft.
- Some community tools cannot be integrated even if technically useful; this is intentional.
- The catalog becomes the enforcement point: validation fails if a download lacks a hash or a license disallows automatic download.

## Alternatives considered

- **Bundle OptiScaler for convenience:** rejected by GPL and the requirement not to create a wrapper-only product.
- **Download community DLSS-NR runtimes:** rejected; unsigned derivatives violate NVIDIA terms and have no trustworthy provenance.
- **Use the Unlicense/MIT for NeuralBridge:** Apache-2.0 adds explicit patent language compatible with the permissive ecosystem.
