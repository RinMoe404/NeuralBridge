# Installation

<!-- doc-id: installation -->
> Language: **English** · [简体中文](../zh-CN/installation.md)

NeuralBridge is a source-built Rust workspace. It does not require a services daemon; persistent state lives under one data directory and background jobs are detached worker processes.

## Prerequisites

- Windows 10/11 64-bit (the validated host is Windows 11 26H2 build 26300).
- NVIDIA driver with `nvidia-smi` for hardware and DLSS validation.
- Rust stable 1.100.1 or newer with the MSVC toolchain. GPUI Kit's current macros require APIs stabilized after 1.98.
- PowerShell for the examples; Git Bash also works.
- Optional: administrator rights for live PresentMon ETW capture. Installation, scanning, deployment and rollback do not require admin.

## Build from source

```powershell
git clone https://github.com/RinMoe404/NeuralBridge.git
cd NeuralBridge
cargo build --release -p neuralbridge-cli -p dlss5-mcp
# optional desktop dashboard
cargo build --release -p neuralbridge-gui
```

Artifacts: `target/release/neuralbridge.exe`, `target/release/dlss5-mcp.exe`, `target/release/neuralbridge-gui.exe`.

Run quality gates if contributing:

```powershell
cargo fmt --all -- --check
cargo test -p neuralbridge-core -p neuralbridge-cli -p dlss5-mcp
cargo run -p xtask -- all
```

## First run

```powershell
.\target\release\neuralbridge.exe hw detect
.\target\release\neuralbridge.exe compat check dlss5_nr
.\target\release\neuralbridge.exe games scan
.\target\release\neuralbridge.exe doctor
```

The data root resolution order is `--data-dir`, `NEURALBRIDGE_HOME`, `%LOCALAPPDATA%\NeuralBridge`, then a temp fallback. Scanning is read-only; hardware detection persists a snapshot.

## Provider installation

```powershell
.\target\release\neuralbridge.exe resources install presentmon
.\target\release\neuralbridge.exe providers install presentmon
.\target\release\neuralbridge.exe providers install optiscaler
.\target\release\neuralbridge.exe providers health
```

Downloads are pinned by SHA-256 from `catalog/resources.json`; mismatches are quarantined. Providers install under `provider-installs/<id>/<version>` and never into the data root directly. GPL tools are downloaded from upstream and treated as external programs.

For slow or blocked GitHub access, use a mirror by setting a per-resource source override. The pinned digest is still enforced:

```powershell
.\target\release\neuralbridge.exe config set sourceOverrides '{\"optiscaler\":\"file:///F:/mirror/Optiscaler.7z\"}'
.\target\release\neuralbridge.exe providers install optiscaler
.\target\release\neuralbridge.exe config set sourceOverrides '{}'
```

## MCP client registration

Add a stdio server entry. Use absolute paths on Windows:

```json
{
  "mcpServers": {
    "dlss5-mcp": {
      "command": "F:/NeuralBridge/target/release/dlss5-mcp.exe",
      "args": ["--data-dir", "C:/Users/you/AppData/Local/NeuralBridge"]
    }
  }
}
```

The server writes logs to stderr only; stdout carries JSON-RPC frames. `tools/list` is dynamic: deployment tools appear after a game index and a deploy-capable Provider exist.

## Administrator requirements

- PresentMon live capture: administrator or membership in `Performance Log Users`. Without it, ETW returns `access denied`; NeuralBridge reports the limitation and can still parse CSV files or analyze OptiScaler frame-time logs.
- Window capture via Windows Graphics Capture does not require admin, but protected/DRM surfaces are not capturable.
- Deployment to a game does not require admin unless the game directory itself is permission-restricted.

## Uninstall and data removal

```powershell
.\target\release\neuralbridge.exe providers remove optiscaler
.\target\release\neuralbridge.exe resources remove optiscaler
.\target\release\neuralbridge.exe transactions list
# roll back any active deployments first
.\target\release\neuralbridge.exe deploy status
```

Then stop using the binaries and delete `%LOCALAPPDATA%\NeuralBridge` if all deployments are rolled back. Never delete the data directory while a deployment is active: backups and transaction manifests live there.
