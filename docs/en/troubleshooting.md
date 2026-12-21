# Troubleshooting

<!-- doc-id: troubleshooting -->
> Language: **English** · [简体中文](../zh-CN/troubleshooting.md)

Start with `neuralbridge doctor --lang en-US` and `neuralbridge providers health`. JSON errors carry a stable code and details.

## Hardware detection fails

- `hardware_nvidia_smi_unavailable`: install/update the NVIDIA driver; ensure `nvidia-smi.exe` is in `System32` or `%ProgramFiles%\NVIDIA Corporation\NVSMI`.
- `nvidia-smi` returns no GPUs: check the driver, laptop dGPU mode and VM passthrough.
- Older snapshots: run `hw detect` again after upgrading; snapshots are additive but provider state may need reinstall.
- Architecture unknown: compatibility stays `unknown`; do not assume support.

## Game index problems

- `game index: invalid JSON`: usually an older schema. Rescan with `neuralbridge games scan`; the new schema tolerates missing optional fields.
- A tool or benchmark appears as a game: the scanner filters known Steam tool IDs; use `games list`/`games show` and add only real game targets. Benchmarks are marked `benchmark` and cannot be deployed to.
- Wrong executable: scoring prefers name tokens, `Binaries/Win64` paths and size while excluding crash/update/import helpers. Inspect `games show`; for engine-specific layouts add a manual target with `games add`.
- Protected game not detected: the known app-id table covers VAC, EAC, BattlEye, Ricochet, ACE and EA AC for common titles; unknown anti-cheat remains a manual review risk. Deployment requires a non-protected game and is never forced.

## Provider download and install

- Slow or interrupted GitHub download: use a mirror with `config set sourceOverrides` as a `file://` URL; the pinned digest is still verified. Never use an unverified mirror.
- `resource_hash_mismatch`: the download was quarantined. Check the mirror/asset version; do not bypass the hash.
- `zip entry escapes` / `symlink` errors: the archive is rejected; use the official pinned asset.
- 7z extraction failure: verify disk space and that the archive is complete (size + hash).
- `provider_health_failed`: run `providers health <id>`; missing `OptiScaler.dll` or config means reinstall.
- Manifest drift: the embedded manifest changed; reinstall with `providers install <id> --reinstall`.

## Deployment refusals

- `deploy_anticheat_blocked`: permanent; choose an offline, unprotected game.
- `deploy_modification_disabled`: `neuralbridge config set allowGameModification true`.
- `deploy_game_running`: close the game. NeuralBridge does not terminate games.
- `deploy_unsafe_path`: target escaped the game root or touched a Windows-owned directory. Use a normal game install.
- No free proxy / unsupported API: the plan lists conflicts; choose another proxy with `--proxy` or a supported API title.
- Confirmation required: pass `--yes` for CLI or `confirm=true` for MCP.

## Rollback conflicts and recovery

- `transaction_rollback_conflict`: a deployed file changed. Do not overwrite user changes; inspect `transactions show <id>` and restore manually or accept the current state.
- `transactions recover --dry-run` lists interrupted transactions; `transactions recover` rolls them back.
- Never delete the data directory while deployments are active; backups and manifests live there.
- If the game itself is updated by Steam, deploy status may report modified/missing files; roll back before updating the game.

## Capture and performance issues

- PresentMon `access denied`: run as administrator or join Performance Log Users. The parser still analyzes existing CSV files; OptiScaler frame-time logs can be converted to CSV as done in validation.
- PresentMon flags: use `--timed` and `--output_file`; `--csv`/`--capture_time` do not exist.
- Desktop capture `invalid handle`: RDP/virtual display transitions can invalidate handles; retry or capture a window instead.
- Window not found: the title substring must match the window title or app name; check with Task Manager.
- Quality compare size mismatch: both images must have identical dimensions; the tool does not silently resize.

## GUI and MCP issues

- GUI build fails on Rust < 1.100.1: GPUI Kit macros need stabilized APIs; update the stable toolchain.
- MCP client sees no tools: the server is stdio-only; check the executable path and `--data-dir`, and parse stderr for startup errors.
- Deployment tools missing from `tools/list`: expected until a game index exists and a deploy-capable Provider is installed. They are dynamic, not broken.
- Unknown tool or invalid arguments: JSON-RPC invalid-params; check the exact schema in `tools/list`.
- Jobs appear stuck: inspect `jobs status <id>` and `jobs/<id>.log`; cancellation is cooperative and workers update within about 500 ms.
