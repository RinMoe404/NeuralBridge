# 安装

<!-- doc-id: installation -->
> 语言：**简体中文** · [English](../en/installation.md)

NeuralBridge 是源码构建的 Rust workspace。它不需要常驻服务；持久化状态位于单一数据目录，后台任务是独立 worker 进程。

## 前置条件

- Windows 10/11 64 位（验证主机为 Windows 11 26H2 build 26300）。
- 带 `nvidia-smi` 的 NVIDIA 驱动，用于硬件与 DLSS 验证。
- Rust stable 1.100.1 或更新版本与 MSVC 工具链。GPUI Kit 当前宏需要 1.98 之后稳定的 API。
- 示例使用 PowerShell；Git Bash 同样可用。
- 可选：PresentMon 实时 ETW 采集需要管理员权限。安装、扫描、部署与回滚不需要管理员。

## 从源码构建

```powershell
git clone https://github.com/RinMoe404/NeuralBridge.git
cd NeuralBridge
cargo build --release -p neuralbridge-cli -p dlss5-mcp
# 可选桌面仪表盘
cargo build --release -p neuralbridge-gui
```

产物：`target/release/neuralbridge.exe`、`target/release/dlss5-mcp.exe`、`target/release/neuralbridge-gui.exe`。

贡献时运行质量门禁：

```powershell
cargo fmt --all -- --check
cargo test -p neuralbridge-core -p neuralbridge-cli -p dlss5-mcp
cargo run -p xtask -- all
```

## 首次运行

```powershell
.\target\release\neuralbridge.exe hw detect
.\target\release\neuralbridge.exe compat check dlss5_nr
.\target\release\neuralbridge.exe games scan
.\target\release\neuralbridge.exe doctor
```

数据根目录解析顺序：`--data-dir`、`NEURALBRIDGE_HOME`、`%LOCALAPPDATA%\NeuralBridge`，最后是临时目录回退。扫描只读；硬件检测会持久化快照。

## Provider 安装

```powershell
.\target\release\neuralbridge.exe resources install presentmon
.\target\release\neuralbridge.exe providers install presentmon
.\target\release\neuralbridge.exe providers install optiscaler
.\target\release\neuralbridge.exe providers health
```

下载由 `catalog/resources.json` 的 SHA-256 固定；不匹配会被隔离。Provider 安装到 `provider-installs/<id>/<version>`，绝不直接写入数据根目录。GPL 工具从上游下载并作为外部程序处理。

GitHub 访问慢或被阻断时，可设置按资源的镜像覆盖；固定摘要仍会校验：

```powershell
.\target\release\neuralbridge.exe config set sourceOverrides '{\"optiscaler\":\"file:///F:/mirror/Optiscaler.7z\"}'
.\target\release\neuralbridge.exe providers install optiscaler
.\target\release\neuralbridge.exe config set sourceOverrides '{}'
```

## MCP 客户端注册

添加 stdio 服务条目。Windows 上使用绝对路径：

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

服务只把日志写到 stderr；stdout 承载 JSON-RPC 帧。`tools/list` 是动态的：只有在游戏索引与具备部署能力的 Provider 存在后，部署工具才出现。

## 管理员要求

- PresentMon 实时采集：管理员或 `Performance Log Users` 组成员。否则 ETW 返回 `access denied`；NeuralBridge 会报告该限制，仍可解析 CSV 或分析 OptiScaler 帧时间日志。
- Windows Graphics Capture 窗口采集不需要管理员，但受保护/DRM 表面不可采集。
- 部署到游戏不需要管理员，除非游戏目录本身权限受限。

## 卸载与数据清理

```powershell
.\target\release\neuralbridge.exe providers remove optiscaler
.\target\release\neuralbridge.exe resources remove optiscaler
.\target\release\neuralbridge.exe transactions list
# 先回滚所有活动部署
.\target\release\neuralbridge.exe deploy status
```

停止使用二进制后，如果所有部署都已回滚，可删除 `%LOCALAPPDATA%\NeuralBridge`。部署活动期间绝不要删除数据目录：备份与事务清单都在那里。
