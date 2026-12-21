# CLI 参考

<!-- doc-id: cli-reference -->
> 语言：**简体中文** · [English](../en/cli-reference.md)

二进制：`neuralbridge`。运行 `neuralbridge help <command>` 或在任意命令后加 `--help`。`--json` 输出稳定的机器信封；人类文本已本地化。

## 全局选项

| 选项 | 含义 |
|---|---|
| `--json` | 在 stdout 输出带版本的 JSON 信封，同时抑制人类文本。 |
| `--lang <locale>` | `en-US` 或 `zh-CN`；`auto` 依次跟随 `NEURALBRIDGE_LANG`、系统 UI 语言。 |
| `--data-dir <path>` | 覆盖数据根目录。 |
| `--verbose` / `--quiet` | 更多 stderr 诊断 / 抑制非错误输出。 |
| `--no-color` | 禁用 ANSI 颜色。 |
| `-y`、`--yes` | 确认修改。非交互模式下 `deploy apply` 必须使用。 |
| `--dry-run` | 只规划不写入；用于事务恢复与 deploy apply。 |
| `--async` | 启动持久化后台任务并输出任务 ID。适用于资源安装、Provider 安装与部署应用。 |
| `--force` | 仅覆盖非安全类拒绝。反作弊与路径护栏不可绕过。 |
| `--timeout <seconds>` | 外部工具超时。 |

## 环境命令

- `neuralbridge doctor [--json]` — 运行时、GPU、DLSS 5 判定、目录、Provider、事务与 PresentMon 检查。
- `neuralbridge hw detect` — 运行 `nvidia-smi`，推断架构/SM，持久化快照。
- `neuralbridge hw show` — 读取持久化快照。
- `neuralbridge compat list` — 评估全部功能。
- `neuralbridge compat check <feature>` — 评估单个功能，附原因与证据 URL。

## 游戏

- `neuralbridge games scan [--platform steam|epic|gog|manual]` — 扫描游戏库、检查可执行文件/导入、DLSS 文件与反作弊，持久化索引。
- `neuralbridge games list` — 显示已索引游戏。
- `neuralbridge games show <gameId>` — 单个游戏详情。
- `neuralbridge games add <path> [--name <name>]` — 添加手动目标并重扫。

受反作弊保护的条目会列出以供可见，但部署永久拒绝。

## 资源与 Provider

- `neuralbridge resources list [--kind <kind>] [--provider <id>]`
- `neuralbridge resources show <resourceId>` — 许可证、来源、固定哈希、兼容性、要求。
- `neuralbridge resources install <resourceId> [--local-file <path>] [--sha256 <digest>] [--async]`
- `neuralbridge resources verify [resourceId]`
- `neuralbridge resources remove <resourceId> [--force]`
- `neuralbridge providers list`
- `neuralbridge providers install <providerId> [--reinstall] [--async]`
- `neuralbridge providers health [providerId]`
- `neuralbridge providers remove <providerId>`
- `neuralbridge models list` / `models verify <resourceId>`
- `neuralbridge engines list`

GPL Provider 是外部工具。仅元数据资源不可安装。用户自备资源需要 `--local-file`，可选 `--sha256`。

## 部署与事务

- `neuralbridge deploy plan --game <gameId> --provider <providerId> [--proxy <dll>]` — 纯计划，不写入。
- `neuralbridge deploy apply --game <gameId> --provider <providerId> [--proxy <dll>] --yes [--async] [--dry-run]` — 应用或任务。
- `neuralbridge deploy status` — 按哈希校验已记录文件。
- `neuralbridge deploy rollback <transactionId>` — 恢复备份/移除写入文件。
- `neuralbridge transactions list`
- `neuralbridge transactions show <transactionId>` — 清单、备份与校验。
- `neuralbridge transactions recover [--dry-run]` — 回滚被中断事务。
- `neuralbridge transactions rollback <transactionId>`

应用需要 `allowGameModification=true`、非保护游戏、已停止进程、确认与安全路径。任一操作失败会自动回滚。

## 任务与观测

- `neuralbridge jobs list`
- `neuralbridge jobs status <jobId>`
- `neuralbridge jobs cancel <jobId>`
- `neuralbridge perf analyze --csv <path>` — PresentMon CSV 指标：帧数、时长、平均/1%/0.1% Low FPS、帧时间、可选 GPU 时间。
- `neuralbridge perf capture --game <gameId> [--seconds 60] [--output <csv>]` — PresentMon 实时采集；需要管理员或 Performance Log Users。
- `neuralbridge quality compare <imageA> <imageB> [--output <json>]` — PSNR、全局 SSIM、MSE。
- `neuralbridge capture desktop [--output <dir>] [--frames N] [--interval s]`
- `neuralbridge capture window --title <substring> [--output <dir>] [--frames N] [--interval s]`

## 配置与维护

- `neuralbridge config list`
- `neuralbridge config get <key>`
- `neuralbridge config set <key> <value>` — language、logLevel、color、extraGameRoots、manualGames、sourceOverrides、allowGameModification、allowLocalFixtureDeployment、preferredGameId。
- `neuralbridge i18n list`
- `neuralbridge i18n check [locale]`
- `neuralbridge help [command...]`
- `neuralbridge mcp serve` 启动同目录的 `dlss5-mcp` 二进制并继承 stdio，因此任一入口都可注册为 MCP 服务。

## JSON 信封与退出码

成功：

```json
{
  "schemaVersion": "1",
  "ok": true,
  "command": "games scan",
  "data": { "...": "..." },
  "warnings": []
}
```

失败：

```json
{
  "schemaVersion": "1",
  "ok": false,
  "command": "deploy apply",
  "warnings": [],
  "error": {
    "code": "deploy_anticheat_blocked",
    "messageKey": "error.deploy_anticheat_blocked",
    "message": "本地化文本",
    "details": { "game": "..." }
  }
}
```

退出码：`0` 成功，`2` 用法错误，`3` 未找到，`4` 兼容判定失败，`5` 哈希/校验失败，`6` 安全拒绝/需要确认，`7` 任务失败，`8` 任务取消，`1` 其他失败。
