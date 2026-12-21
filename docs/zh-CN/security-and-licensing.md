# 安全与许可证

<!-- doc-id: security-and-licensing -->
> 语言：**简体中文** · [English](../en/security-and-licensing.md)

本文件描述 NeuralBridge 安全与许可证策略背后的强制执行层。负责任的漏洞披露见 [SECURITY.zh-CN.md](../../SECURITY.zh-CN.md)。

## 强制执行层

- **目录模型：** 每个资源携带许可证对象、再分发标志、下载策略与固定摘要。没有哈希的自动下载不可能发生。
- **Provider 清单：** 能力与资源引用针对目录校验。不受支持的能力无法被 MCP 暴露。
- **安全护栏：** 游戏类型、反作弊、配置选择加入、运行中进程与路径安全在规划/应用前检查。
- **事务层：** 原始哈希与备份；回滚拒绝被修改的目标；被中断事务可恢复。
- **文件系统护栏：** 规范化、路径包含与 Windows 拥有目录拒绝。
- **进程隔离：** 后台任务是显式 worker 进程，参数已记录；不提供任意命令面。

## 反作弊策略

- NeuralBridge 从不向受反作弊保护的游戏注入，也从不尝试绕过反作弊。
- 保护通过文件特征（Easy Anti-Cheat、BattlEye、nProtect、XignCode、Vanguard）与保守的已知 Steam app-id 表（VAC 标题、Apex、Call of Duty、PUBG、Delta Force、Battlefield 6）检测。
- 检查是永久的：`--force` 不能覆盖，MCP `confirm=true` 也不能。
- 受保护游戏可以列出以供可见；部署被阻止。

## 路径与事务保证

- 部署目标必须为相对路径、不含 `..`、解析在游戏根目录内，且不在 Windows 目录或 `System32`/`SysWOW64`/`WinSxS` 下。
- 注入部署根在可执行文件已知时使用其目录；否则使用安装根并给出警告。
- 每个操作记录存在性、原始 SHA-256、备份路径、新 SHA-256 与大小。
- 应用在替换前校验计划的现有哈希；竞态会产生 `deploy_target_modified`。
- 回滚按部署哈希校验当前内容；用户修改会产生 `transaction_rollback_conflict`。
- 崩溃恢复会回滚 `pending`、`failed` 或 `recovering` 状态的事务。

## 资源与供应链策略

- 下载来自固定一手 URL 或显式用户来源覆盖；目录摘要始终强制校验。
- 哈希不匹配的文件移动到 `cache/quarantine`，绝不使用。
- 归档拒绝路径穿越与符号链接；7z 输出会再次校验。
- 第三方可执行 Provider 安装到隔离目录，安装期间不执行。
- 尊重 Feeder 发布中关于伪造恶意构建的警告，仅安装固定校验资产。
- 仓库不存储密钥、令牌或游戏资产。

## 许可证矩阵

| 组件 | 许可证 | NeuralBridge 处理 |
|---|---|---|
| NeuralBridge | Apache-2.0 | 仓库许可证。 |
| PresentMon | MIT | 固定下载，保留声明可再分发。 |
| ReShade | BSD-3-Clause | 从官方网站固定下载；仅安装/健康检查。 |
| OptiScaler | GPL-3.0 | 外部工具；从上游下载，绝不打包/链接。 |
| DLSS-NR 分支 | GPL-3.0 | 目录化外部工具；NVIDIA 运行时仍由用户自备。 |
| RenoDX / DLSS5 Feeder | MIT | 固定 add-on 下载。 |
| `three-dlss-nr` / `OpenDLSS-NR` / `dlssnr-pytorch` | MIT | 仅代码/元数据；不分发权重。 |
| NVIDIA DLSS/Streamline 二进制 | NVIDIA RTX SDKs License | 仅元数据；永不下载、修补或再分发。 |
| 社区 `nvngx_dlssnr.dll` | 专有/未核实 | 仅用户自备并提供明确 SHA-256；无自动下载。 |

## 分发边界

- Git 仓库包含源码、目录元数据、清单、测试与文档，不包含专有运行时或模型权重。
- GPL 程序不属于 NeuralBridge 发布归档；用户在安装时从上游下载。
- 无许可证包装器与提交 NVIDIA DLL 的仓库排除在目录之外。
- 法律许可证原文以其原始语言为权威；中文声明是解释，不是替代。
- 商标归各自所有者；项目不声明隶属或背书。

## 审计

- `neuralbridge resources show <id>` 暴露许可证、来源、哈希与安装策略。
- `neuralbridge providers health` 报告清单漂移与缺失文件。
- `neuralbridge doctor` 检查被中断事务与 Provider 健康。
- `THIRD_PARTY_NOTICES.zh-CN.md` 列出依赖家族、运行时下载与专有排除项。
- 安全修复记录于 `CHANGELOG.zh-CN.md`；问题按 `SECURITY.zh-CN.md` 私下报告。
