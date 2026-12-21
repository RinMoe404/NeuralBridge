# 阶段报告：P0/P1

<!-- doc-id: stage-report-p0 -->
> 语言：**简体中文** · [English](../en/stage-report-p0.md)

报告日期：2026-12-21。这是工程阶段报告，不是营销发布说明。结论仅限实际执行与观测到的内容。

## 范围与环境

- 目标平台：Windows 11 26H2 build 26300，AMD EPYC 4585PX，63 GB RAM。
- GPU：NVIDIA GeForce RTX 4090 D，49,140 MiB，Ada，`sm_89`，驱动 621.47，CUDA 13.5。
- 工具链：Rust stable 1.100.1，未使用 .NET；官方 `rmcp` 3.16；GPUI Kit 1.1.0。
- 权限：标准用户，因此 PresentMon 实时 ETW 采集不可用。
- 报告日 DLSS 5 官方支持：仅 RTX 50/RTX Spark；RTX 40 已计划但无发布日期。这是核心阻塞项。

## 交付物

- Rust workspace：Core、CLI、MCP 服务、GPUI Kit GUI 与 xtask 门禁。
- 硬件检测、证据化兼容性、Steam/Epic/GOG 扫描、PE/引擎/API/反作弊检查。
- 固定校验资源目录（16 个资源）、SHA-256 校验、隔离、zip/7z 解压、内容存储。
- Provider 框架与三个内置适配器：PresentMon、ReShade、OptiScaler。
- 事务化部署：预演计划、备份、逐文件哈希、回滚冲突检测、崩溃恢复。
- 持久化异步任务，独立 worker 与取消。
- MCP 服务在 Provider 安装前动态暴露 26 个工具；OptiScaler 安装后部署工具出现。
- PresentMon CSV 分析、Windows 采集、PSNR/SSIM 比较。
- 英中资源各 568 条消息；完整双语文档与 CI 门禁。
- Apache-2.0 许可证、第三方声明、安全策略、贡献指南与 ADR。

## 机器可验证证据

- `hw detect` 产生上述精确 GPU/架构/驱动/SM 值。
- `compat check dlss5_nr` 返回 `unsupported`，附三个证据 URL 与 RTX 40 已计划说明。
- `games scan` 过滤工具后索引 75 个 Steam 条目；保护标题（VAC/EAC/BattlEye/Ricochet/nProtect）被标记且部署被拒绝。
- `resources install presentmon` 下载固定的 980,320 字节资产，校验 SHA-256 `809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a`，二进制成功执行。
- `providers install optiscaler` 安装 70,418,897 字节归档，摘要固定，解压并通过 DLL/INI/清单健康检查。
- `providers install presentmon` 安装并通过健康检查。
- MCP JSON-RPC `initialize`、`tools/list` 与 `tools/call` 成功；硬件数据通过结构化内容返回。
- GPUI Kit 仪表盘渲染出 GPU、DLSS 5 判定、75 个游戏、2/2 健康 Provider 与零活动部署。
- 单元测试覆盖哈希、i18n 一致性、VDF/ACF 解析、ZIP 穿越、资源安装、事务应用/回滚、Provider 规划与兼容性。CI 在 Windows 上运行。

## 真实游戏闭环

- 游戏：Cyberpunk 2077，`steam:1091500`，DX12，无反作弊，DLSS Transformer + 帧生成 + 路径追踪开启。
- 计划：在 `Cyberpunk2077.exe` 旁注入代理 `dxgi.dll` 与 `OptiScaler.ini`；无冲突。
- 应用：事务 `a90b8bd5-411a-47ca-8ad5-88395d4bac1c`；部署 `dxgi.dll` 哈希 `e2300905b2b7e6e14c8c4b02c0c555c4582fafc92a2e36e117ce027b7e259d59` 与 INI 哈希 `068212e60a9ca785d24379c28400caff66a7d427f4d39460bfc4dfa7d8a17959`。
- 运行：OptiScaler 日志显示 `DLSSG Modified Mode: eOn`、NGX `EvaluateFeature`、DLSSD 深度/速度/输出与 `Upscaling done: true`；GPU 95%，显存约 9.6 GB。
- 测量：51.5 秒内 9,800 帧时间，平均 190.23 FPS、5.2569 ms、1% Low 114.64 FPS（标题/菜单场景，非玩法）。
- 画质：注入态连续帧 SSIM 0.98878、PSNR 43.24 dB；回滚后采集无注入基线。
- 回滚：部署文件移除，事务 `rolledBack`，部署状态为空；运行日志复制到证据并从游戏移除。
- 这验证了基础设施与官方 DLSS 4.5 神经渲染，**不是 DLSS 5 神经渲染**。

## 国际化与文档

- 两套资源各 568 个键；一致性与占位符测试通过；`xtask i18n-check` 全绿。
- 所有正式文档都有完整英中配对，`doc-id`、章节数、链接与固定哈希一致；`xtask docs-check` 纳入 CI。
- CLI 帮助、诊断与 JSON 信封分离为机器字段与本地化文本。
- 所有 Rust 文件 ≤400 行；`xtask linecheck` 对 >500 行硬失败。

## 已知阻塞与风险

- **Ada 上的 DLSS 5 NR 客观阻塞。** NVIDIA SDK 仅面向合作伙伴，官方支持为 RTX 50/RTX Spark。验证 GPU 上不存在运行官方模型的合法路径，NeuralBridge 不会分发或修补泄露运行时。
- **PresentMon 实时采集未验证**，因非管理员权限。解析器、工具包装与非管理员回退已验证；ETW 采集需以管理员重新验证。
- **没有自动优化闭环。** P2 参数搜索已文档化但未实现。
- **P3/P4/P5 未实现。** 不分发模型权重；不存在真实 DLSS-NR LoRA；引擎集成仅为描述符。
- **单次、菜单场景测量**是工程证据，不是统计基准。对齐 A/B 采集与玩法运行仍属后续工作。
- 不声明 ReShade 部署能力；仅存在安装与健康检查。

## 验收状态

| 要求 | 状态 |
|---|---|
| P0 基础设施与研究 | 通过，有文档化证据 |
| P1 Provider 安装、配置、部署、诊断、回滚 | 通过 |
| P1 离线游戏神经渲染闭环 | 通过，使用 DLSS 4.5 SR/RR/FG |
| P1 RTX 4090D 上的 DLSS 5 NR 闭环 | **受 NVIDIA 支持政策与许可证阻塞** |
| P2 性能采集/画质 | 部分：用 OptiScaler 日志与采集测量；ETW 管理员路径未验证 |
| P3/P4/P5 | 未开始；已文档化，未伪造 |
| 双语文档与 i18n | 通过 |
| 安全/许可证策略 | 分发工件通过；仓库无专有二进制 |

项目是真实可用的 0.1.0 基础设施发布，而不是完成的 P5 产品。下一阶段必须以公开/授权的 DLSS 5 访问或合法替代模型路径开始。

**本报告之后的更新（v0.2.0）：** 随后通过显式选择的 `optiscaler-dlssnr` Provider 与用户自备社区修补 310.9.16 运行时，在 RTX 4090 D 上实际执行了 DLSS 5 NR。这是非官方社区路径，不改变 NVIDIA 官方仅 RTX 50 的判定。见 `docs/zh-CN/dlssnr-community.md` 与 `docs/zh-CN/performance-validation.md`。
