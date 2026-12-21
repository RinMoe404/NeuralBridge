# ADR 0003: Transactional Deployment

<!-- doc-id: adr-0003 -->
> Language: **English** · [简体中文](../../zh-CN/adr/0003-transactional-deployment.md)

## Context

Injecting a proxy DLL and configuration into a game is a destructive operation. Users must be able to inspect the exact changes, recover from failures and remove all artifacts. A simple copy/uninstall script is insufficient: files can be replaced, modified by other tools or left half-written after a crash.

## Decision

- Represent deployments as plans with exact relative targets, source payloads, expected existing hashes, conflicts and warnings.
- Require explicit confirmation and configuration opt-in before applying.
- Execute every operation through a transaction that records original existence/hash, copies backups, writes atomically and persists progress after each operation.
- Verify hashes before replace/delete and before rollback; refuse rollback when a target was modified.
- Persist transaction manifests and provide recovery for interrupted states.
- Keep Provider adapters pure planners; only the transaction layer writes.

## Consequences

- Rollback restores original content or removes files that did not exist.
- Users get dry-run visibility and machine-readable audit records.
- Failure during apply triggers best-effort rollback; a crash leaves a recoverable manifest.
- Deployment is slower than blind copying but safe and auditable.
- Provider runtime logs are not part of the payload; they are documented diagnostics and should be cleaned during validation.

## Alternatives considered

- **Direct copy with an uninstall list:** rejected; cannot detect concurrent modification or crashes.
- **Whole-directory snapshots:** expensive for large games and risks copying licensed assets; file-level backups are sufficient.
- **Overwrite on rollback regardless of changes:** rejected; could destroy user data.
- **External package manager:** no existing one handles injected game proxies with hash-level rollback.
