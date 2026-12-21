# Security and Licensing

<!-- doc-id: security-and-licensing -->
> Language: **English** · [简体中文](../zh-CN/security-and-licensing.md)

This document describes the enforcement layers behind NeuralBridge's safety and license policies. See [SECURITY.md](../../SECURITY.md) for responsible disclosure.

## Enforcement layers

- **Catalog model:** every resource carries a license object, redistribution flag, download policy and pinned digest. Automatic downloads without a hash are impossible.
- **Provider manifest:** capabilities and resource references are validated against the catalog. Unsupported capabilities cannot be exposed by MCP.
- **Safety guard:** game kind, anti-cheat, configuration opt-in, running process and path safety are checked before planning/apply.
- **Transaction layer:** original hashes and backups; rollback refuses modified targets; interrupted transactions are recoverable.
- **Filesystem guards:** canonicalization, path containment and Windows-owned directory refusal.
- **Process isolation:** background jobs are explicit worker processes with recorded parameters; no arbitrary command surface.

## Anti-cheat policy

- NeuralBridge never injects into anti-cheat protected games and never attempts to bypass anti-cheat.
- Protection is detected through file signatures (Easy Anti-Cheat, BattlEye, nProtect, XignCode, Vanguard) and a conservative known Steam app-id table (VAC titles, Apex, Call of Duty, PUBG, Delta Force, Battlefield 6).
- The check is permanent: `--force` cannot override it, and MCP `confirm=true` cannot either.
- Listing a protected game is allowed for visibility; deployment is blocked.

## Path and transaction guarantees

- Deployment targets must be relative, contain no `..`, resolve inside the game root and not live under the Windows directory or `System32`/`SysWOW64`/`WinSxS`.
- The deployment root for injection is the executable directory when known; otherwise the install root with a warning.
- Every operation records existence, original SHA-256, backup path, new SHA-256 and size.
- Apply verifies the planned existing hash before replacing; a race yields `deploy_target_modified`.
- Rollback verifies current content against the deployed hash; a user modification yields `transaction_rollback_conflict`.
- Crash recovery rolls back transactions in `pending`, `failed` or `recovering` state.

## Resource and supply-chain policy

- Downloads come from pinned primary URLs or an explicit user source override; the catalog digest is always enforced.
- Hash mismatches are moved to `cache/quarantine` and never used.
- Archives reject traversal and symlinks; 7z output is re-validated.
- Third-party executable Providers are installed into isolated directories and never executed during installation.
- The Feeder release warning about fake malicious builds is respected by installing only the pinned asset.
- No secrets, tokens or game assets are stored in the repository.

## License matrix

| Component | License | NeuralBridge treatment |
|---|---|---|
| NeuralBridge | Apache-2.0 | Repository license. |
| PresentMon | MIT | Pinned download, redistributable with notice. |
| ReShade | BSD-3-Clause | Pinned download from official site; installation/health only. |
| OptiScaler | GPL-3.0 | External tool; downloaded from upstream, never bundled/linked. |
| DLSS-NR forks | GPL-3.0 | Cataloged external tools; NVIDIA runtime remains user-supplied. |
| RenoDX / DLSS5 Feeder | MIT | Pinned add-on downloads. |
| `three-dlss-nr` / `OpenDLSS-NR` / `dlssnr-pytorch` | MIT | Code/metadata only; no weights distributed. |
| NVIDIA DLSS/Streamline binaries | NVIDIA RTX SDKs License | Metadata only; never downloaded, patched or redistributed. |
| Community `nvngx_dlssnr.dll` | Proprietary/unverified | User-supplied only with explicit SHA-256; no automatic download. |

## Distribution boundaries

- The Git repository contains source, catalog metadata, manifests, tests and documentation, not proprietary runtimes or model weights.
- GPL programs are not part of NeuralBridge release archives; users download them from upstream at install time.
- No-license wrappers and repositories committing NVIDIA DLLs are excluded from the catalog.
- Legal license texts remain authoritative in their original language; Chinese notices are explanations, not replacements.
- Trademarks belong to their owners; the project claims no affiliation or endorsement.

## Auditing

- `neuralbridge resources show <id>` exposes the license, source, hash and install policy.
- `neuralbridge providers health` reports manifest drift and missing files.
- `neuralbridge doctor` checks interrupted transactions and Provider health.
- `THIRD_PARTY_NOTICES.md` lists dependency families, runtime downloads and proprietary exclusions.
- Security fixes are recorded in `CHANGELOG.md`; conduct reports privately per `SECURITY.md`.
