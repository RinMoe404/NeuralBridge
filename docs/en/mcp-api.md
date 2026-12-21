# MCP API

<!-- doc-id: mcp-api -->
> Language: **English** · [简体中文](../zh-CN/mcp-api.md)

Server name: `dlss5-mcp`. Transport: stdio. Protocol implementation: official `rmcp` 3.16. All tool names, arguments and payload fields are stable English identifiers.

## Transport and startup

```powershell
dlss5-mcp.exe --data-dir C:\Users\you\AppData\Local\NeuralBridge
```

- stdout carries JSON-RPC frames only; logs go to stderr and the rolling file log.
- Supported protocol version in validation: `2025-06-18`.
- Server identity: `dlss5-mcp` with title `NeuralBridge — DLSS5-MCP`.
- The server shares Core services with the CLI; it never shells out to the CLI for business logic.

## Dynamic tool catalog

`tools/list` is recomputed on every request. A tool exists only when its adapter and capability are real:

- Core tools (hardware, compatibility, games, resources, Providers, jobs, transactions, diagnostics) are exposed according to implemented functionality.
- `deployment_plan` and `deployment_apply` are hidden until a game index exists **and** a deploy-capable Provider is installed.
- Tools for unimplemented phases (parameter search, offline NR, LoRA training, engine integration) do not exist.
- Validated catalog size before Provider installation: 26 tools; deployment plan/apply appeared only after OptiScaler installation.

## Tool reference

| Tool | Arguments | Mutates | Notes |
|---|---|---|---|
| `hardware_detect` | none | persists snapshot | Runs nvidia-smi; no GPU inference. |
| `hardware_show` | none | no | Last snapshot. |
| `compatibility_list` | none | no | All feature verdicts with evidence. |
| `compatibility_check` | `feature` | no | One feature. |
| `games_scan` | optional `platforms[]` | persists index | Steam/Epic/GOG/manual. |
| `games_list` | none | no | Indexed games. |
| `games_show` | `gameId` | no | Game detail and anti-cheat evidence. |
| `resources_list` | optional `kind`, `providerId` | no | Catalog and install state. |
| `resources_show` | `resourceId` | no | License, hash, policy, requirements. |
| `resources_install` | `resourceId`, optional `localFile`, `sha256`, `confirm` | job | Pinned or user-supplied install. |
| `resources_verify` | optional `resourceId` | no | Re-hash installed files. |
| `resources_remove` | `resourceId`, `confirm` | yes | Dependency checks; refuses Provider references. |
| `providers_list` | none | no | Manifests, capabilities, compatibility, adapters. |
| `providers_install` | `providerId`, optional `reinstall`, `confirm` | job | Version-isolated install. |
| `providers_health` | optional `providerId` | no | File and manifest checks. |
| `providers_remove` | `providerId`, `confirm` | yes | Removes installation. |
| `deployment_plan` | `gameId`, `providerId`, optional `proxyDll` | no | Hidden until deploy-ready. |
| `deployment_apply` | `gameId`, `providerId`, optional `proxyDll`, `confirm` | job | Transactional; anti-cheat refused. |
| `deployment_status` | none | no | Verify deployed hashes. |
| `deployment_rollback` | `transactionId`, `confirm` | yes | Refuses modified targets. |
| `transactions_list` | none | no | Transaction summaries. |
| `transactions_show` | `transactionId` | no | Manifest, backups, verification. |
| `transactions_recover` | `confirm` | yes | Rolls back interrupted transactions. |
| `jobs_list` | none | no | Background jobs. |
| `jobs_status` | `jobId` | no | Progress/result/failure. |
| `jobs_cancel` | `jobId` | yes | Cooperative cancellation. |
| `i18n_check` | optional `locale` | no | Catalog parity audit. |
| `models_list` | none | no | Model/weights/LoRA provenance; LoRA list is empty by design. |

## Confirmation and asynchronous jobs

- Any tool marked “job” or that mutates game files requires `confirm: true`. Missing confirmation returns a tool-level error with code `usage_missing_confirmation`.
- Job tools return immediately:
  ```json
  {"jobId":"...","kind":"provider_install","state":"queued"}
  ```
- Poll `jobs_status`; progress carries `downloaded`, optional `total`, optional `message`, and derived percent in CLI output.
- `jobs_cancel` sets a marker; the worker notices within ~500 ms and marks the job `cancelled`.
- Jobs persist in `jobs/<id>.json` and survive the MCP server process because they run in a detached worker.

## Structured results and errors

Successful tool call:

```json
{
  "schemaVersion": "1",
  "ok": true,
  "tool": "hardware_show",
  "data": { "gpus": [{ "name": "NVIDIA GeForce RTX 4090 D", "architecture": "ada", "sm": "sm_89" }] },
  "warnings": []
}
```

Tool-level failure sets `isError: true` and returns:

```json
{
  "schemaVersion": "1",
  "ok": false,
  "tool": "deployment_apply",
  "warnings": [],
  "error": {
    "code": "deploy_anticheat_blocked",
    "messageKey": "error.deploy_anticheat_blocked",
    "message": "Refusing deployment: ...",
    "details": { "game": "Counter-Strike 2" }
  }
}
```

- `code` and `messageKey` are stable and English. Messages are English because the agent contract is English; the CLI localizes the same codes separately.
- Malformed arguments or unknown tool names are JSON-RPC invalid-params errors; domain failures are tool-level errors with structured content.
- Error codes never change with locale or UI language.

## Example session

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"agent","version":"1.0"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"compatibility_check","arguments":{"feature":"dlss5_nr"}}}
```

Validation on the RTX 4090 D returned `status: unsupported` with the Blackwell requirement and the planned-but-unreleased RTX 40 note.

## Client configuration

Register a stdio server with an absolute executable path and `--data-dir`. The shared data directory is required so the CLI, MCP and GUI read the same state. Do not run two mutating processes concurrently; transaction locks reject a second writer.

Agents should treat `ok:false` as a refusal or failure, inspect `error.code`, and never retry a safety refusal with altered paths.
