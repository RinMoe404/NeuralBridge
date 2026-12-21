# MCP API

<!-- doc-id: mcp-api -->
> 语言：**简体中文** · [English](../en/mcp-api.md)

服务名：`dlss5-mcp`。传输：stdio。协议实现：官方 `rmcp` 3.16。所有工具名、参数与负载字段均为稳定英文标识符。

## 传输与启动

```powershell
dlss5-mcp.exe --data-dir C:\Users\you\AppData\Local\NeuralBridge
```

- stdout 仅承载 JSON-RPC 帧；日志写入 stderr 与滚动文件日志。
- 验证时使用的协议版本：`2025-06-18`。
- 服务标识：`dlss5-mcp`，标题 `NeuralBridge — DLSS5-MCP`。
- 服务与 CLI 共享 Core 服务；业务逻辑绝不通过调用 CLI 实现。

## 动态工具目录

`tools/list` 在每次请求时重算。只有适配器与能力真实存在时，工具才存在：

- 核心工具（硬件、兼容性、游戏、资源、Provider、任务、事务、诊断）按已实现功能暴露。
- 只有在游戏索引存在**且**已安装具备部署能力的 Provider 时，`deployment_plan` 与 `deployment_apply` 才出现。
- 未实现阶段（参数搜索、离线 NR、LoRA 训练、引擎集成）的工具不存在。
- Provider 安装前验证目录为 26 个工具；OptiScaler 安装后部署规划/应用才出现。

## 工具参考

| 工具 | 参数 | 修改 | 说明 |
|---|---|---|---|
| `hardware_detect` | 无 | 持久化快照 | 运行 nvidia-smi；不做 GPU 推理。 |
| `hardware_show` | 无 | 否 | 最近快照。 |
| `compatibility_list` | 无 | 否 | 全部功能判定与证据。 |
| `compatibility_check` | `feature` | 否 | 单个功能。 |
| `games_scan` | 可选 `platforms[]` | 持久化索引 | Steam/Epic/GOG/manual。 |
| `games_list` | 无 | 否 | 已索引游戏。 |
| `games_show` | `gameId` | 否 | 游戏详情与反作弊证据。 |
| `resources_list` | 可选 `kind`、`providerId` | 否 | 目录与安装状态。 |
| `resources_show` | `resourceId` | 否 | 许可证、哈希、策略、要求。 |
| `resources_install` | `resourceId`、可选 `localFile`、`sha256`、`confirm` | 任务 | 固定校验或用户自备安装。 |
| `resources_verify` | 可选 `resourceId` | 否 | 重新哈希已安装文件。 |
| `resources_remove` | `resourceId`、`confirm` | 是 | 依赖检查；拒绝被 Provider 引用的资源。 |
| `providers_list` | 无 | 否 | 清单、能力、兼容性、适配器。 |
| `providers_install` | `providerId`、可选 `reinstall`、`confirm` | 任务 | 版本隔离安装。 |
| `providers_health` | 可选 `providerId` | 否 | 文件与清单检查。 |
| `providers_remove` | `providerId`、`confirm` | 是 | 移除安装。 |
| `deployment_plan` | `gameId`、`providerId`、可选 `proxyDll` | 否 | 部署就绪前隐藏。 |
| `deployment_apply` | `gameId`、`providerId`、可选 `proxyDll`、`confirm` | 任务 | 事务化；反作弊拒绝。 |
| `deployment_status` | 无 | 否 | 校验部署哈希。 |
| `deployment_rollback` | `transactionId`、`confirm` | 是 | 目标被修改时拒绝。 |
| `transactions_list` | 无 | 否 | 事务摘要。 |
| `transactions_show` | `transactionId` | 否 | 清单、备份、校验。 |
| `transactions_recover` | `confirm` | 是 | 回滚被中断事务。 |
| `jobs_list` | 无 | 否 | 后台任务。 |
| `jobs_status` | `jobId` | 否 | 进度/结果/失败。 |
| `jobs_cancel` | `jobId` | 是 | 协作式取消。 |
| `i18n_check` | 可选 `locale` | 否 | 语言资源一致性审计。 |
| `models_list` | 无 | 否 | 模型/权重/LoRA 来源；LoRA 列表按设计为空。 |

## 确认与异步任务

- 标记为“任务”或修改游戏文件的工具都需要 `confirm: true`。缺少确认会返回工具级错误，代码 `usage_missing_confirmation`。
- 任务型工具立即返回：
  ```json
  {"jobId":"...","kind":"provider_install","state":"queued"}
  ```
- 轮询 `jobs_status`；进度包含 `downloaded`、可选 `total`、可选 `message`，CLI 输出另含百分比。
- `jobs_cancel` 写入标记；worker 约 500 ms 内注意到并标记任务为 `cancelled`。
- 任务持久化于 `jobs/<id>.json`，以独立 worker 运行，因此能在 MCP 服务进程结束后继续。

## 结构化结果与错误

成功调用：

```json
{
  "schemaVersion": "1",
  "ok": true,
  "tool": "hardware_show",
  "data": { "gpus": [{ "name": "NVIDIA GeForce RTX 4090 D", "architecture": "ada", "sm": "sm_89" }] },
  "warnings": []
}
```

工具级失败会设置 `isError: true` 并返回：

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

- `code` 与 `messageKey` 稳定且为英文。Agent 契约为英文，因此消息为英文；CLI 单独本地化同一错误码。
- 参数畸形或未知工具是 JSON-RPC invalid-params 错误；领域失败是带结构化内容的工具级错误。
- 错误码永不随语言或 UI 语言改变。

## 示例会话

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"agent","version":"1.0"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"compatibility_check","arguments":{"feature":"dlss5_nr"}}}
```

在 RTX 4090 D 上验证返回 `status: unsupported`，并附 Blackwell 要求与 RTX 40 已计划但未发布的说明。

## 客户端配置

注册 stdio 服务时使用绝对可执行文件路径与 `--data-dir`。必须共享同一数据目录，以便 CLI、MCP 与 GUI 读取一致状态。不要同时运行两个修改进程；事务锁会拒绝第二个写入者。

Agent 应将 `ok:false` 视为拒绝或失败，检查 `error.code`，并且绝不用修改后的路径重试安全拒绝。
