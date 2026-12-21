# Release Notes 0.1.0

<!-- doc-id: release-notes-0.1.0 -->
> 语言：**简体中文** · [English](../en/release-notes-0.1.0.md)

发布日期：2026-12-21。标签：`v0.1.0`。

## 摘要

NeuralBridge 0.1.0 是首个真实基础设施发布：Rust Core、本地化 CLI、MCP 服务、GPUI Kit 仪表盘、固定校验资源管理、版本隔离 Provider、事务化部署与回滚，以及在 Cyberpunk 2077 上通过 DLSS 4.5 SR/RR/FG 验证的离线游戏闭环。

DLSS 5 神经渲染在验证机 RTX 4090 D 上仍不受官方支持。项目以证据给出该判定，且不分发或修补泄露的 NVIDIA 运行时。

## 已验证证据

- 硬件：RTX 4090 D，49,140 MiB，Ada，`sm_89`，驱动 621.47，Windows 11 26H2。
- 兼容性：`dlss5_nr` 不受支持（官方仅 Blackwell）；`dlss4_sr`/`dlss3_fg`/`dlaa`/`reflex`/`vsr` 受支持，`mfg` 不受支持。
- 游戏索引：过滤后 75 个 Steam 条目，含反作弊阻止。
- Provider 安装：PresentMon 与 OptiScaler 安装成功，健康检查通过。
- 游戏闭环：在 Cyberpunk 2077 旁部署代理 `dxgi.dll` + `OptiScaler.ini`；OptiScaler 日志显示 Streamline/NGX DLSS SR、DLSSD 光线重建、DLSSG 开启。
- 测量：9,800 帧 / 51.5 秒 → 标题/菜单场景平均 190.23 FPS、5.2569 ms、1% Low 114.64 FPS。
- 画质：注入态连续帧 SSIM 0.98878 / PSNR 43.24 dB；回滚后采集基线。
- 回滚：事务 `rolledBack`，所有部署文件移除，部署状态为空。
- MCP：26 个动态工具、结构化结果；部署工具在就绪前隐藏。
- GUI：GPUI Kit 仪表盘使用真实状态渲染。

## 资产与校验和

资产：`NeuralBridge-0.1.0-windows-x64.zip`（CLI + MCP 二进制、README、许可证与第三方声明）。

SHA-256：`3c4e882f4a1e213b391e711d0648d6932ebf6cde9f4247b3995fc6bd011003c1`

归档不包含 NVIDIA DLL、模型权重、GPL Provider 二进制或游戏资产。

## 已知限制

- DLSS 5 NR 需要官方 RTX 50/RTX Spark 支持或授权合作伙伴访问；Ada 上不存在合法路径。
- PresentMon 实时 ETW 采集需要管理员或 Performance Log Users；本次发布在非管理员下使用 OptiScaler 帧时间日志验证。
- P2 参数优化、P3 离线 NR、P4 LoRA 训练与 P5 引擎集成未实现，也不以虚假 API 暴露。
- 测量为单次、标题/菜单场景工程证据，不是玩法基准。
- ReShade 仅安装/健康检查；不声明部署能力。

## 许可证与安全

Apache-2.0。不绕过反作弊、不修改系统 DLL、不再分发专有运行时。GPL Provider 是从上游下载的外部工具。见 `THIRD_PARTY_NOTICES.zh-CN.md`、`SECURITY.zh-CN.md` 与 `docs/zh-CN/security-and-licensing.md`。
