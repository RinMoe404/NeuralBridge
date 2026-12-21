# Provider Development

<!-- doc-id: provider-development -->
> Language: **English** · [简体中文](../zh-CN/provider-development.md)

A Provider is an isolated adapter for an external runtime/tool. Providers declare capabilities, install resources into versioned directories, expose health checks and produce deployment plans. They must never write to games directly.

## Manifest model

```json
{
  "schemaVersion": "1",
  "id": "optiscaler",
  "name": "OptiScaler",
  "version": "0.9.5",
  "kind": "injector",
  "description": {"en": "...", "zhCN": "..."},
  "license": {
    "spdx": "GPL-3.0",
    "url": "https://...",
    "bundlePolicy": "externalTool",
    "notes": {"en": "...", "zhCN": "..."}
  },
  "capabilities": ["install", "deploy", "health", "diagnose", "rollback"],
  "supportedApis": ["dx11", "dx12", "vulkan"],
  "supportedArchitectures": ["turing", "ampere", "ada", "blackwell"],
  "requiresNvidiaRuntime": false,
  "resources": [{"id": "optiscaler", "version": "0.9.5"}],
  "notes": {"en": "...", "zhCN": "..."}
}
```

Rules enforced by `ProviderManifest::validate`:

- IDs are stable slugs; versions are required; descriptions and license notes are bilingual.
- `install` capability requires at least one resource reference.
- Resource ids must exist in the catalog and versions must match exactly; version drift is a hard error.
- Capabilities are not claims of convenience: a capability must have an adapter implementation.

## Adapter trait

```rust
pub trait ProviderAdapter: Send + Sync {
    fn install(&self, install_dir: &Path, resources: &[InstalledResource]) -> Result<()>;
    fn health(&self, installation: &ProviderInstallation) -> ProviderHealth;
    fn plan(&self, installation: &ProviderInstallation,
            game: &GameInfo, request: &DeploymentRequest) -> Result<DeploymentPlan>;
}
```

- `install` copies verified resource content into the Provider's own directory. It does not download; `ProviderManager` installs resources first with pinned hashes.
- `health` checks required files and returns stable check names (`mainLibrary`, `baseConfig`, `presentmonBinary`, ...). `ProviderManager` adds a manifest-drift check.
- `plan` computes exact operations and conflicts. It may pick a free proxy DLL, generate configuration text, and warn about APIs or anti-cheat, but it must not write.
- Tools that are not deployers (PresentMon, ReShade) return `deploy_no_files` from `plan`; their manifests do not declare `deploy`.

## Installation isolation and health

- Resources install into the shared content store; each Provider copies them under `provider-installs/<id>/<version>/resources/<resource-id>`.
- Reinstalling the same version replaces that version directory; other versions remain addressable by path. The Provider state records one active installation per id.
- Health failures are isolated: one broken Provider does not fail `providers list` for others, and MCP tools remain available.
- Manifest hashes are recorded at install time; if the embedded manifest changes, health reports drift and asks for reinstallation.

## Deployment planning rules

- Use the **executable directory**, not the install root, as the injection root when the executable is known.
- Select proxy names from a documented allowlist; never overwrite an existing proxy by default. Use `Replace` only for a Provider-owned config that the plan explicitly intends to update.
- Compute `expectedExistingSha256` for replacements so apply can detect races between plan and apply.
- Return conflicts rather than silently degrading. Examples: no free proxy, unsupported API, explicit proxy already present.
- Runtime artifacts created by the tool (for example `OptiScaler.log`) are diagnostics; document them and clean them during validation. Payload files are the transactional responsibility.
- Never set `game_root` outside the game directory; the transaction service re-validates every target anyway.

## License and capability policy

- `bundlePolicy: bundled` requires a permissive license that permits redistribution; a pinned hash is mandatory for automatic downloads.
- `externalTool` Providers (GPL) may be downloaded from upstream but never bundled into NeuralBridge artifacts or linked in-process.
- `doNotBundle` entries are metadata-only and cannot be installed automatically.
- User-supplied artifacts require an explicit local file and optional expected digest. NVIDIA proprietary runtimes are never auto-downloaded or patched.
- A Provider must not claim `modelTraining` or `modelInference` without a real adapter and licensed weights.

## Testing a provider

- Manifest test: validate against the embedded catalog, assert versions match and resource hashes are pinned.
- Adapter test: create a temp install directory with fixture files, assert health results, proxy selection and INI generation.
- Deployment test: run a plan against a temp game directory; apply/rollback is covered by transaction tests.
- Add MCP availability tests when the tool catalog depends on the Provider; deployment tools must stay hidden until both conditions are met.
- Run `cargo run -p xtask -- all` before submitting.

## External manifests

`providers/*.json` in the data directory can be discovered and listed, but they have no compiled adapter. `adapter_available=false` and they cannot be installed. This prevents arbitrary JSON from gaining executable capabilities. A future external Provider SDK must use a separate, sandboxed process model and an explicit trust decision.
