# CLI Reference

<!-- doc-id: cli-reference -->
> Language: **English** · [简体中文](../zh-CN/cli-reference.md)

Binary: `neuralbridge`. Run `neuralbridge help <command>` or add `--help` to any command. `--json` produces a stable machine envelope; human text is localized.

## Global options

| Option | Meaning |
|---|---|
| `--json` | Print a versioned JSON envelope on stdout. Human text is suppressed. |
| `--lang <locale>` | `en-US` or `zh-CN`; `auto` follows `NEURALBRIDGE_LANG`, then OS UI language. |
| `--data-dir <path>` | Override the data root. |
| `--verbose` / `--quiet` | More stderr diagnostics / suppress non-error output. |
| `--no-color` | Disable ANSI colors. |
| `-y`, `--yes` | Confirm a mutation. Required for `deploy apply` in non-interactive mode. |
| `--dry-run` | Plan without writing; used by transactions recovery and deploy apply. |
| `--async` | Start a persistent background job and print its id. Available for resource install, Provider install and deployment apply. |
| `--force` | Override non-safety refusals only. Anti-cheat and path guards cannot be bypassed. |
| `--timeout <seconds>` | Timeout for external tools. |

## Environment commands

- `neuralbridge doctor [--json]` — runtime, GPU, DLSS 5 verdict, catalog, Providers, transactions and PresentMon checks.
- `neuralbridge hw detect` — runs `nvidia-smi`, infers architecture/SM, persists a snapshot.
- `neuralbridge hw show` — reads the persisted snapshot.
- `neuralbridge compat list` — evaluates all features.
- `neuralbridge compat check <feature>` — evaluates one feature with reasons and evidence URLs.

## Games

- `neuralbridge games scan [--platform steam|epic|gog|manual]` — scans libraries, inspects executables/imports, DLSS files and anti-cheat, persists the index.
- `neuralbridge games list` — shows indexed games.
- `neuralbridge games show <gameId>` — details for one game.
- `neuralbridge games add <path> [--name <name>]` — adds a manual target and rescans.

Anti-cheat protected entries are listed for visibility but deployment is permanently refused.

## Resources and Providers

- `neuralbridge resources list [--kind <kind>] [--provider <id>]`
- `neuralbridge resources show <resourceId>` — license, source, pinned hash, compatibility, requirements.
- `neuralbridge resources install <resourceId> [--local-file <path>] [--sha256 <digest>] [--async]`
- `neuralbridge resources verify [resourceId]`
- `neuralbridge resources remove <resourceId> [--force]`
- `neuralbridge providers list`
- `neuralbridge providers install <providerId> [--reinstall] [--async]`
- `neuralbridge providers health [providerId]`
- `neuralbridge providers remove <providerId>`
- `neuralbridge models list` / `models verify <resourceId>`
- `neuralbridge engines list`

GPL Providers are external tools. Metadata-only resources cannot be installed. User-supplied resources require `--local-file` and optionally `--sha256`.

## Deployment and transactions

- `neuralbridge deploy plan --game <gameId> --provider <providerId> [--proxy <dll>]` — pure plan, no writes.
- `neuralbridge deploy apply --game <gameId> --provider <providerId> [--proxy <dll>] --yes [--async] [--dry-run]` — apply or job.
- `neuralbridge deploy status` — verify recorded files against hashes.
- `neuralbridge deploy rollback <transactionId>` — restore backups/remove written files.
- `neuralbridge transactions list`
- `neuralbridge transactions show <transactionId>` — manifest, backups and verification.
- `neuralbridge transactions recover [--dry-run]` — roll back interrupted transactions.
- `neuralbridge transactions rollback <transactionId>`

Applying requires `allowGameModification=true`, a non-protected game, a stopped process, confirmation and safe paths. Apply fails and auto-rolls back if an operation fails.

## Jobs and observations

- `neuralbridge jobs list`
- `neuralbridge jobs status <jobId>`
- `neuralbridge jobs cancel <jobId>`
- `neuralbridge perf analyze --csv <path>` — PresentMon CSV metrics: frames, duration, average/1%/0.1% low FPS, frame times, optional GPU time.
- `neuralbridge perf capture --game <gameId> [--seconds 60] [--output <csv>]` — PresentMon live capture; admin or Performance Log Users required.
- `neuralbridge quality compare <imageA> <imageB> [--output <json>]` — PSNR, global SSIM, MSE.
- `neuralbridge capture desktop [--output <dir>] [--frames N] [--interval s]`
- `neuralbridge capture window --title <substring> [--output <dir>] [--frames N] [--interval s]`

## Configuration and maintenance

- `neuralbridge config list`
- `neuralbridge config get <key>`
- `neuralbridge config set <key> <value>` — language, logLevel, color, extraGameRoots, manualGames, sourceOverrides, allowGameModification, allowLocalFixtureDeployment, preferredGameId.
- `neuralbridge i18n list`
- `neuralbridge i18n check [locale]`
- `neuralbridge help [command...]`
- `neuralbridge mcp serve` launches the sibling `dlss5-mcp` binary with inherited stdio, so either binary can be registered as an MCP server.

## JSON envelope and exit codes

Success:

```json
{
  "schemaVersion": "1",
  "ok": true,
  "command": "games scan",
  "data": { "...": "..." },
  "warnings": []
}
```

Failure:

```json
{
  "schemaVersion": "1",
  "ok": false,
  "command": "deploy apply",
  "warnings": [],
  "error": {
    "code": "deploy_anticheat_blocked",
    "messageKey": "error.deploy_anticheat_blocked",
    "message": "localized text",
    "details": { "game": "..." }
  }
}
```

Exit codes: `0` success, `2` usage error, `3` not found, `4` compatibility verdict failure, `5` hash/verification failure, `6` safety refusal/confirmation required, `7` job failed, `8` job cancelled, `1` other failure.
