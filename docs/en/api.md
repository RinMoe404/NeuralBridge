# Core API

<!-- doc-id: api -->
> Language: **English** · [简体中文](../zh-CN/api.md)

`neuralbridge-core` exposes typed Rust services. The CLI, MCP server and GUI are adapters. No HTTP server is required; every operation can be called in-process.

## Core composition

`DataPaths::resolve` establishes the data root. `ConfigStore` loads and saves configuration atomically. `Localizer` loads embedded catalogs. Services are constructed with `DataPaths` (and configuration where needed):

```rust
let paths = DataPaths::resolve(None)?;
let config = ConfigStore::new(paths.clone()).load()?;
let localizer = Localizer::new(Some(&config.language));
let snapshot = HardwareDetector::default().detect_and_save(&paths).await?;
```

Results use `NbError` with a stable `code()`, English developer message, structured `details` and optional source. Use the CLI/MCP envelope layer to expose it.

## Hardware and compatibility

- `HardwareDetector::detect` / `detect_and_save` — async; parses `nvidia-smi`, host data and warnings; persists `state/hardware.json`.
- `hardware::load_snapshot` — returns `Option<HardwareSnapshot>`.
- `compat::evaluate_all` / `evaluate_feature` — return `CompatibilityResult` with status, reasons, requirements and evidence URLs.
- `GpuArchitecture` serializes to stable lowercase values (`ada`, `blackwell`, ...); SM values are strings such as `sm_89`.

## Games and resources

- `GameScanner::scan` — pure scan returning `ScanOutcome`; `scan_and_save` persists the index.
- `ScanOptions` accepts a platform subset, manual `{path,name}` targets and max depth.
- `games::load_index` / `GameIndex::get_or_err`.
- `ResourceCatalog::embedded` validates every entry at load.
- `ResourceStore::install` — async, takes `InstallOptions` (local file, expected hash, source override, progress callback, cancellation token). It verifies the pinned digest, quarantines mismatches and extracts archives safely.
- `ResourceStore::verify` returns a `VerifyReport`; `remove` checks catalog dependencies and refuses Provider references at the CLI/MCP layer.

## Providers and deployment

- `ProviderManager::manifests` — built-in plus external discovery, compatibility and installed state.
- `ProviderManager::install` — async; installs pinned resources first, then copies them into a versioned Provider directory. Requires a compatible snapshot for architecture-restricted Providers.
- `ProviderManager::health` — adapter checks plus manifest drift.
- `ProviderManager::plan_deployment` — returns a `DeploymentPlan`; the Provider adapter chooses proxy/config operations.
- `DeploymentService::apply` — validates safety, requires confirmation, begins a transaction, applies operations, auto-rolls back on failure, records the deployment.
- `DeploymentService::rollback` / `status` — reverse a transaction, verify deployed hashes.
- `TransactionService` — begin/apply/rollback/load/list/recover/verify; all writes use backups and per-file hashes.

Example plan/apply shape:

```rust
let manager = ProviderManager::new(paths.clone());
let plan = manager.plan_deployment("optiscaler", &game, &DeploymentRequest::default())?;
let service = DeploymentService::new(paths.clone());
let record = service.apply(&plan, &game, &config, true)?;
// later
service.rollback(&record.transaction_id)?;
```

## Jobs and diagnostics

- `JobManager::start(kind, params)` creates a record and spawns a detached worker; returns immediately.
- Supported kinds: `resource_install`, `provider_install`, `deployment_apply`.
- `JobManager::status/list/cancel`; cancellation is cooperative.
- `doctor::run` returns checks with stable ids and severity.
- `perf::analyze_file` parses PresentMon CSV; `perf::capture_with_presentmon` runs the console tool and requires privileges.
- `quality::compare_images` computes MSE, PSNR and global SSIM.
- `engines::descriptors` returns honest integration status.

## Stability and errors

- Public structs use camelCase JSON via serde and stable string enums. Adding a field should be additive; removing or renaming is a breaking change.
- Error codes are constants in `error::codes`; never localize them.
- Progress callbacks are `Arc<dyn Fn(u64, Option<u64>) + Send + Sync>`.
- Async services use Tokio; mutating deployment paths are synchronous and guarded by an advisory file lock.
- Core tests must not require a GPU except where explicitly marked integration evidence; unit tests use fixtures and temp directories.
