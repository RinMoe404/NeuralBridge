# Security Policy

<!-- doc-id: security -->
> Language: **English** · [简体中文](SECURITY.zh-CN.md)

NeuralBridge modifies game directories and downloads third-party runtimes. Security and integrity are part of the product, not an afterthought.

## Reporting a vulnerability

Do not open a public issue for vulnerabilities, leaked binaries, path-guard bypasses or transaction rollback flaws. Contact the maintainer privately through the GitHub profile `RinMoe404`, including reproduction steps and affected versions. Acknowledgement is targeted within 7 days; coordinated disclosure follows the fix.

## Scope and threat model

- Malicious or corrupted resource downloads: mitigated by pinned SHA-256 verification and quarantine on mismatch.
- Supply-chain substitution: catalog hashes are pinned to primary release assets; third-party mirrors require explicit source override and still verify the pinned digest.
- Unsafe extraction: zip traversal and symlinks are rejected; 7z output is validated after extraction.
- Path escape or system file modification: deployment targets are canonicalized, confined to the game root and refused inside Windows-owned directories.
- Unwanted game modification: explicit `allowGameModification=true` plus `--yes`/`confirm=true` are required.
- Anti-cheat harm: file signatures and a known-app-id table permanently block protected titles; there is no override.
- Irreversible changes: transaction manifests, backups and per-file hashes enable rollback; modified targets make rollback refuse rather than overwrite.
- Job persistence: detached workers are only launched from the NeuralBridge executable and only execute parameters already stored in the job record.

Out of scope: protecting a user who deliberately supplies a malicious local file with a matching expected hash, Windows administrator-level compromise, and third-party Provider vulnerabilities.

## Hard safety boundaries

- No anti-cheat bypass and no injection into anti-cheat protected games.
- No writes to `System32`, `SysWOW64`, `WinSxS` or the Windows directory.
- No system-wide DLL replacement or global shims.
- No execution of unverified downloaded binaries; downloads are stored and verified first.
- No redistribution of NVIDIA proprietary DLLs, model weights or modified cross-generation runtimes.

## Licensing and supply chain

The repository is Apache-2.0. GPL Providers are external tools downloaded from upstream and never bundled. NVIDIA SDK binaries are never committed. Model entries carry explicit provenance and install policies; metadata-only entries cannot be installed. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Disclosure policy

Fixes are released with a changelog entry and, when relevant, a rollback or migration note. Users are encouraged to re-run `providers health`, `resources verify` and `transactions recover` after security updates.
