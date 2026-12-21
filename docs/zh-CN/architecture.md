# 架构

<!-- doc-id: architecture -->
> 语言：**简体中文** · [English](../en/architecture.md)

NeuralBridge 是一个 Rust workspace：同一份 Core 实现服务于本地化 CLI、动态暴露的 MCP 服务与 GPUI Kit 仪表盘。系统将模型推理、Provider 安装、游戏扫描与部署视为独立信任域。

## 设计原则

1. **Core 优先。** CLI、MCP 服务或 GUI 中不复制业务逻辑。
2. **机器契约稳定。** JSON 字段、错误码、工具名与 CLI 命令为英文并带版本；本地化仅作用于人类文本。
3. **证据优先于乐观。** 兼容判定附带原因与一手来源 URL；未知保持未知。
4. **最小权限。** 检测只读；修改需要确认，并经过带备份的事务。
5. **许可证边界是代码。** 下载策略、再分发标志与仅元数据条目由目录模型强制执行，而非仅写在文档里。
6. **Provider 隔离。** 每个 Provider 安装在自己的版本化目录中，并声明必须由已编译适配器支撑的能力。

## Crate 地图

| Crate | 职责 |
|---|---|
| `neuralbridge-core` | 全部服务：路径/配置、i18n、硬件、兼容性、游戏、资源、Provider、事务、部署、任务、诊断、性能解析、画质指标、引擎。 |
| `neuralbridge-cli` | `neuralbridge` 二进制；参数解析、本地化帮助、JSON 信封、命令处理器、与 GPUI 无关的采集/性能包装、隐藏任务 worker。 |
| `dlss5-mcp` | `dlss5-mcp` 二进制；`rmcp` stdio 传输、动态工具目录、类型化参数解析、结构化结果。 |
| `neuralbridge-gui` | 基于持久化状态的 GPUI Kit 仪表盘；不含业务逻辑。 |
| `xtask` | 仓库门禁：i18n 一致性、双语文档一致性、行数限制。 |

`Cargo.toml` 声明 resolver-3 工作区。Core 不依赖 GUI 或 CLI；MCP 与 CLI 依赖 Core；GUI 依赖 Core 与 `gpui-kit`。

## 核心服务

- **配置与数据路径**（`config`）：解析顺序为显式 `--data-dir`、`NEURALBRIDGE_HOME`、`%LOCALAPPDATA%/NeuralBridge`、临时回退。配置为原子 JSON。
- **本地化**（`i18n`）：内嵌语言资源、别名解析（`zh`、`zh-Hans` → `zh-CN`）、英文回退、占位符提取、结构审计。
- **硬件**（`hardware`）：`nvidia-smi` CSV 与详情解析；架构与 SM 推断；从注册表读取 Windows 版本；`sysinfo` 读取 CPU/RAM；快照持久化。
- **兼容性**（`compat`）：`dlss5_nr`、`dlss4_sr`、`dlss3_fg`、`dlaa`、`reflex`、`mfg`、`vsr` 的文档化规则；证据 URL 与驱动比较。
- **游戏**（`games`）：Steam libraryfolder VDF 与 ACF、Epic 清单、GOG 注册表、手动目标；PE 导入分析；引擎启发式；DLSS 文件发现；反作弊特征与已知 app-id 保护表；持久化索引。
- **资源**（`resources`）：内嵌目录、许可证/安装策略、流式下载器、SHA-256 校验、隔离、带路径穿越防护的 zip/7z 解压、内容寻址存储与安装索引。
- **Provider**（`providers`）：清单、能力声明、硬件兼容性、版本隔离安装、适配器分发、文件级健康检查与清单漂移检测。
- **事务与部署**（`transactions`、`deploy`）：计划校验、备份支撑的操作、逐文件哈希、冲突检测、崩溃恢复、部署状态。
- **任务**（`jobs`）：持久化记录、独立 worker 进程、进度回调、协作式取消、结构化失败。
- **诊断与质量**（`doctor`、`perf`、`quality`）：环境检查、PresentMon CSV 指标、PSNR/SSIM。
- **引擎描述符**（`engines`）：UE5、Godot 与 three.js 的诚实集成状态。

## 数据布局

```text
%LOCALAPPDATA%\NeuralBridge\
  config.json
  state\{hardware,games,resources,providers,deployments}.json
  cache\resources\<id>\<version>\content\...
  cache\quarantine\
  provider-installs\<provider>\<version>\resources\...
  providers\*.json            # 可选外部清单（仅发现）
  transactions\<uuid>.json
  backups\<uuid>\0000.bin ...
  jobs\<uuid>.{json,log,cancel}
  captures\
  logs\neuralbridge.log.YYYY-MM-DD
```

所有状态写入使用同目录临时文件与原子重命名。事务与部署获取建议性锁，防止并发修改。

## Provider 与部署模型

部署计划是纯数据结构：游戏 id 与根目录、Provider id/版本、注入方式、精确相对目标、源文件或内联内容、预期现有哈希、冲突与警告。

- OptiScaler 规划一个空闲代理 DLL（`dxgi.dll`、`winmm.dll`、`dbghelp.dll` 等）与生成的 INI，放在游戏可执行文件旁而不是安装根目录。
- `DeploymentService` 校验目标（游戏类型、反作弊、配置选择加入、运行中进程、Windows 路径），要求确认，并启动事务。
- `TransactionService` 记录原始存在性/哈希，复制备份，执行写入/删除，在每次操作后更新清单，并标记 `applied`。
- 回滚校验当前哈希等于部署哈希；文件被修改会报告冲突而不是造成数据丢失。被中断的事务可恢复。
- Provider 从不直接写入游戏。

## 异步任务与动态 MCP 工具

CLI 与 MCP 服务通过 `JobManager` 启动长时工作。管理器写入任务记录，以独立进程启动 `neuralbridge __job-worker <id>`（将数据目录置于 `NEURALBRIDGE_HOME`），输出重定向到 `jobs/<id>.log`，随后立即返回。

- Worker 原子更新进度；取消是一个标记文件，每 500 ms 轮询并通过 `CancellationToken` 传播。
- 失败记录保留稳定错误码与结构化详情。
- MCP 服务在每次 `tools/list` 时重算。只有在游戏索引与具备部署能力的 Provider 安装同时存在时，部署工具才出现。无适配器的能力仍不可作为可执行工具。

## 双语界面层

二进制内嵌两套语言资源。`Localizer` 解析请求语言、回退到英语，并暴露 `TryGet`，使缺失键可被检测而不是静默输出未翻译文本。键或占位符不一致时 `xtask` 会让 CI 失败。机器可读契约不参与本地化：工具名、参数、枚举值、错误码与 JSON 字段在任何语言下均为英文。

## GUI

`neuralbridge-gui` 初始化 GPUI Kit，使用内置资产打开窗口，并渲染只读仪表盘：GPU 与驱动、DLSS 5 判定、已索引游戏数、Provider 健康、活动部署与后台任务。它在启动时读取持久化状态，不执行修改；操作仍保留在 CLI 与 MCP，直到设计出交互式确认模型。
