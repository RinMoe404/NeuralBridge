# Architecture

<!-- doc-id: architecture -->
> Language: **English** · [简体中文](../zh-CN/architecture.md)

NeuralBridge is a Rust workspace designed so that one Core implementation serves a localized CLI, a dynamically exposed MCP server and a GPUI Kit dashboard. The system treats model inference, Provider installation, game scanning and deployment as separate trust domains.

## Design principles

1. **Core first.** No business logic is duplicated in the CLI, MCP server or GUI.
2. **Machine contract stability.** JSON fields, error codes, tool names and CLI commands are English and versioned; localization applies only to human text.
3. **Evidence over optimism.** Compatibility verdicts carry reasons and primary-source URLs; unknowns stay unknown.
4. **Least privilege.** Detection is read-only. Mutations require confirmation and run through transactions with backups.
5. **License boundaries are executable code.** Download policies, redistribution flags and metadata-only entries are enforced by the catalog model, not by documentation alone.
6. **Provider isolation.** Each Provider installs under its own versioned directory and declares capabilities that must be backed by a compiled adapter.

## Crate map

| Crate | Responsibility |
|---|---|
| `neuralbridge-core` | All services: paths/config, i18n, hardware, compatibility, games, resources, Providers, transactions, deployment, jobs, diagnostics, performance parsing, quality metrics, engines. |
| `neuralbridge-cli` | `neuralbridge` binary; argument parser, localized help, JSON envelopes, command handlers, GPUI-independent capture/perf wrappers, hidden job worker. |
| `dlss5-mcp` | `dlss5-mcp` binary; `rmcp` stdio transport, dynamic tool catalog, typed argument parsing, structured results. |
| `neuralbridge-gui` | GPUI Kit dashboard over persisted state; no business logic. |
| `xtask` | Repository gates: i18n parity, bilingual document parity, line limits. |

`Cargo.toml` declares a resolver-3 workspace. Core has no GUI or CLI dependency; MCP and CLI depend on Core; the GUI depends on Core plus `gpui-kit`.

## Core services

- **Configuration and data paths** (`config`): resolution order is explicit `--data-dir`, `NEURALBRIDGE_HOME`, `%LOCALAPPDATA%/NeuralBridge`, temp fallback. Configuration is atomic JSON.
- **Localization** (`i18n`): embedded catalogs, alias resolution (`zh`, `zh-Hans` → `zh-CN`), English fallback, placeholder extraction, structural audit.
- **Hardware** (`hardware`): `nvidia-smi` CSV and detail parsing; architecture and SM inference; Windows version from the registry; CPU/RAM from `sysinfo`; snapshot persistence.
- **Compatibility** (`compat`): documented feature rules for `dlss5_nr`, `dlss4_sr`, `dlss3_fg`, `dlaa`, `reflex`, `mfg`, `vsr`; evidence URLs and driver comparison.
- **Games** (`games`): Steam libraryfolder VDF and ACF parsing, Epic manifests, GOG registry, manual targets; PE import analysis; engine heuristics; DLSS file discovery; anti-cheat signatures and a known-app-id protection table; persisted index.
- **Resources** (`resources`): embedded catalog, license/install policies, streaming downloader, SHA-256 verification, quarantine, zip/7z extraction with traversal guards, content-addressed store and installed index.
- **Providers** (`providers`): manifests, capability declarations, hardware compatibility, version-isolated installs, adapter dispatch, file-level health checks and manifest-drift detection.
- **Transactions and deployment** (`transactions`, `deploy`): plan validation, backup-backed operations, per-file hashes, conflict detection, crash recovery, deployment state.
- **Jobs** (`jobs`): persistent records, detached worker process, progress callbacks, cooperative cancellation, structured failures.
- **Diagnostics and quality** (`doctor`, `perf`, `quality`): environment checks, PresentMon CSV metrics, PSNR/SSIM.
- **Engine descriptors** (`engines`): honest integration status for UE5, Godot and three.js.

## Data layout

```text
%LOCALAPPDATA%\NeuralBridge\
  config.json
  state\{hardware,games,resources,providers,deployments}.json
  cache\resources\<id>\<version>\content\...
  cache\quarantine\
  provider-installs\<provider>\<version>\resources\...
  providers\*.json            # optional external manifests (discovery only)
  transactions\<uuid>.json
  backups\<uuid>\0000.bin ...
  jobs\<uuid>.{json,log,cancel}
  captures\
  logs\neuralbridge.log.YYYY-MM-DD
```

All state writes use a sibling temporary file and atomic rename. Transactions and deployments acquire an advisory lock to prevent concurrent mutation.

## Provider and deployment model

A deployment plan is a pure data structure: game id and root, Provider id/version, injection method, exact relative targets, source files or inline content, expected existing hashes, conflicts and warnings.

- OptiScaler plans a free proxy DLL (`dxgi.dll`, `winmm.dll`, `dbghelp.dll`, ...) and a generated INI, next to the game executable rather than the install root.
- `DeploymentService` validates the target (game kind, anti-cheat, config opt-in, running process, Windows paths), requires confirmation, and starts a transaction.
- `TransactionService` records original existence/hash, copies backups, applies writes/deletes, updates the manifest after every operation, and marks `applied`.
- Rollback verifies the current hash equals the deployed hash; a changed file produces a conflict rather than data loss. Interrupted transactions are recoverable.
- Providers never write to games directly.

## Async jobs and dynamic MCP tools

The CLI and MCP server start long-running work through `JobManager`. The manager writes a job record, launches `neuralbridge __job-worker <id>` as a detached process with the data directory in `NEURALBRIDGE_HOME`, redirects output to `jobs/<id>.log`, and returns immediately.

- Workers update progress atomically; cancellation is a marker file polled every 500 ms and propagated through a `CancellationToken`.
- Failure records preserve stable error codes and structured details.
- The MCP server recomputes `tools/list` on every request. Deployment tools appear only when a game index and a deploy-capable Provider installation exist. Capabilities without adapters remain unavailable as executable tools.

## Bilingual interface layer

Two catalogs ship in the binary. `Localizer` resolves a requested locale, falls back to English, and exposes `TryGet` so missing keys can be detected instead of silently shipping untranslated text. `xtask` fails CI when keys or placeholders diverge. The machine-readable contract is exempt from localization: tool names, arguments, enum values, error codes and JSON fields remain English in every locale.

## GUI

`neuralbridge-gui` initializes GPUI Kit, opens a window with bundled assets and renders a read-only dashboard: GPU and driver, DLSS 5 verdict, indexed game count, Provider health, active deployments and background jobs. It reads persisted state at startup and performs no mutations; actions remain in the CLI and MCP surfaces until an interactive confirmation model is designed.
