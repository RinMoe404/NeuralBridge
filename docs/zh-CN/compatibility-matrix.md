# 兼容性矩阵

<!-- doc-id: compatibility-matrix -->
> 语言：**简体中文** · [English](../en/compatibility-matrix.md)

兼容性基于持久化硬件快照与文档化规则评估。状态：`supported`、`unsupported`、`unknown`、`notApplicable`。Unknown 是有效且诚实的结论。

## 判定规则

- 架构优先取自 `nvidia-smi` 的 Product Architecture，否则按产品家族名称推断。未知名称保持未知。
- 驱动版本按组件逐段数值比较。
- DLSS 5 NR 需要 Blackwell、驱动 ≥ 616.64 与 Windows；不能从 DLSS 4.5 支持推断。
- 平台级支持不等于单游戏支持。游戏必须暴露该功能；DLSS 5 NR 还必须基于合作伙伴 SDK 构建。
- Provider 兼容性额外检查支持的 API、架构与 NVIDIA 运行时要求。

## 已验证主机

| 项目 | 值 |
|---|---|
| GPU | NVIDIA GeForce RTX 4090 D |
| 显存 | 49,140 MiB |
| 架构 | Ada Lovelace |
| 计算能力 | 8.9（`sm_89`） |
| 驱动 | 621.47 |
| CUDA UMD | 13.5 |
| 操作系统 | Windows 11 26H2，build 26300 |
| CPU / 内存 | AMD EPYC 4585PX / 63,015 MiB |
| 验证方式 | `neuralbridge hw detect` 实时快照 |

## 功能矩阵

| 功能 | RTX 4090 D 判定 | 要求 | 说明 |
|---|---|---|---|
| `dlss5_nr` | **官方不受支持** | RTX 50/RTX Spark、驱动 ≥ 616.64、合作伙伴 SDK | NVIDIA 表示 RTX 40 支持已计划但无日期。社区修补运行时可在 RTX 20/30/40 上运行 NR；NeuralBridge 已在 4090 D 上用用户自备运行时验证（非官方、不再分发）。 |
| `dlss4_sr` | **受支持** | RTX 20 系列及以上 | Transformer 超分辨率；在受支持 GPU 上可与 DLSS 5 并行。 |
| `dlss3_fg` | **受支持** | RTX 40 系列及以上，驱动 ≥ 537.42 | Ada 上 2x 帧生成。 |
| `dlaa` | **受支持** | RTX 20 系列及以上 | 原生分辨率 DLSS。 |
| `reflex` | **受支持** | GTX 900 系列及以上 | 延迟降低，非神经。 |
| `mfg` | **不受支持** | 仅 RTX 50 系列，驱动 ≥ 571.96 | 3x–6x 多帧生成仅 Blackwell。 |
| `vsr` | **受支持** | RTX 20 系列及以上 | RTX Video Super Resolution 与 DLSS 5 独立。 |

每个兼容结果内嵌官方证据 URL（`nvidia.com` DLSS 5 发布、TechPowerUp RTX 50-only 报告、NVIDIA RTX SDK 许可证）。

## Provider 兼容性

| Provider | 版本 | 许可证 | 主机判定 | 部署能力 | 说明 |
|---|---|---|---|---|---|
| PresentMon | 2.6.1 | MIT | 兼容 | 无 | ETW 采集需要管理员或 Performance Log Users。 |
| ReShade | 6.9.1 | BSD-3-Clause | 兼容 | 未声明 | 未签名完整 add-on 版本；仅安装/健康检查。 |
| OptiScaler | 0.9.5 | GPL-3.0 外部 | 兼容 | DLL + INI 代理计划 | 原版 OptiScaler 不提供 DLSS 5 NR。 |
| OptiScaler DLSS-NR | 0.2.0 | GPL-3.0 外部 | 配合用户自备运行时兼容 | DLL + 转发器 + 运行时 + INI 代理计划 | **已集成并在 RTX 4090 D 上验证**（使用社区修补运行时；非官方）。 |

## 观测到的游戏目标

| 游戏 | ID | 引擎 / API | 反作弊 | DLSS 文件 | 部署 |
|---|---|---|---|---|---|
| Cyberpunk 2077 | `steam:1091500` | 自研 REDengine / DX12 | 未检测到 | 10 | 已验证 DLSS 4.5 与社区 DLSS 5 NR（用户自备运行时）闭环并干净回滚 |
| Phasmophobia | `steam:739630` | Unity / DX11 | 未检测到 | 0 | 仅扫描；无 DLSS/超分输入，无法有意义的 NR |
| Counter-Strike 2 | `steam:730` | 自研 / 未知 | VAC（已知表） | 0 | 永久拒绝 |
| Apex Legends | `steam:1172470` | 自研 / DX12 | Easy Anti-Cheat（已知表） | 0 | 永久拒绝 |
| Call of Duty | `steam:1938090` | 自研 / DX12 | Ricochet（已知表） | 18 | 永久拒绝 |
| HELLDIVERS 2 | `steam:553850` | 自研 / 未知 | nProtect 文件证据 | 2 | 拒绝 |

索引采取保守策略：即使首次启动前守护文件不存在，已知反作弊 app-id 也会被阻止。

## “不受支持”意味着什么

- 该功能不在官方平台契约中提供。NeuralBridge 不会修补驱动或二进制。用户可通过显式选择的 `optiscaler-dlssnr` Provider 部署自备社区修补运行时；官方判定仍为不受支持。
- 游戏仍可在 Ada 上使用 DLSS 4.5 SR/RR/FG；这些是独立功能且真正受支持。
- 如果 NVIDIA 后续发布官方 RTX 40 DLSS 5 支持，必须同时更新功能规则、证据 URL、测试与本矩阵。
- “未知”意味着无法识别 GPU 或驱动，而不是功能可用。除非提供证据，Agent 必须将其视为阻塞项。
