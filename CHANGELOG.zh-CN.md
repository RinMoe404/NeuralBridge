# 变更日志

<!-- doc-id: changelog -->
> 语言：**简体中文** · [English](CHANGELOG.md)

此处记录所有重要变更。版本遵循语义化版本。

## [0.2.0] - 2026-12-21

### 新增

- `optiscaler-dlssnr` Provider（GPL-3.0 外部 OptiScaler 分支），支持代理、转发器、用户自备运行时与生成 `[DlssNr] Enabled=true` 配置。
- `community-dlssnr-runtime-310916` 资源：用户自备、明确 SHA-256，永不下载或修补。
- 社区生态目录条目：NR Nexus、DLSS5-Pytorch、Display Filter、DLSS Unlocked、openNR。
- 双语社区生态与集成报告。
- 社区 DLSS-NR 运行时健康 Doctor 检查；回滚清理空目录，Provider 清理删除 OptiScaler 日志。

### 已验证

- 在 RTX 4090 D 上使用 Cyberpunk 2077 与用户自备社区修补 310.9.16 运行时真实执行 DLSS 5 NR：`DlssNr.Enabled: true`、131 行 DLSS-NR 日志、平均 1.936 ms NR 耗时、17 文件事务部署与干净回滚。

## [0.1.1] - 2026-12-21

### 修复

- 从 MCP 服务启动的任务现在会调用同目录的 `neuralbridge.exe` worker，而不是误启动另一个 MCP 服务。`NEURALBRIDGE_WORKER` 可为自定义布局提供显式覆盖。
- MCP `i18n_check` 现在会应用请求的语言过滤。

## [0.1.0] - 2026-12-21

### 新增

- Rust workspace：`neuralbridge-core`、`neuralbridge-cli`、`dlss5-mcp`、`neuralbridge-gui`、`xtask`。
- 通过 `nvidia-smi` 的 NVIDIA 硬件检测、架构推断、SM 映射与持久化快照。
- 有证据支撑的兼容矩阵，包括 Ada 上 DLSS 5 NR 的官方判定。
- Steam VDF/ACF、Epic 清单与 GOG 注册表扫描，含 PE 导入分析、引擎检测、DLSS 文件发现以及反作弊特征/已知 app-id 保护。
- 英中双语资源目录，含键一致性、占位符与回退测试。
- 固定校验资源目录，含来源记录、许可证策略、SHA-256 校验、隔离、zip/7z 解压与内容存储。
- 版本隔离 Provider 框架，含清单、能力声明、兼容检查与健康检查。
- 内置 Provider：PresentMon（MIT）、ReShade（BSD-3）、OptiScaler（GPL-3.0 外部工具）。
- 事务化部署：预演计划、备份、逐操作哈希、回滚冲突检测与崩溃恢复。
- 持久化异步任务：独立 worker、进度轮询与协作式取消。
- 基于 `rmcp` 3.16 的 stdio MCP 服务，动态工具目录、稳定错误码与结构化负载。
- GPUI Kit 桌面仪表盘，读取硬件、游戏、Provider、部署与任务数据。
- PresentMon CSV 分析、基于 `xcap` 的 Windows 图形采集、PSNR/SSIM 图像对比。
- 双语文档、`xtask` 质量门禁与 Windows CI。

### 已验证

- RTX 4090 D，Ada `sm_89`，驱动 621.47：硬件检测、扫描、Provider 安装、Cyberpunk 2077 部署、DLSS SR/RR/FG 实际运行、帧时间证据、4K 采集、回滚与基线采集。
- 夸大声明防护：该 GPU 上 DLSS 5 NR 仍为**不受支持**；不下载或修补任何泄露运行时。
- PresentMon 实时 ETW 采集需要管理员或 Performance Log Users；验证主机非管理员，因此改为分析 OptiScaler 进程内帧时间。

### 已知限制

- 在 NVIDIA 公开 SDK 或正式支持 RTX 40 之前，无法公开集成 DLSS 5 NR。
- 没有自动参数搜索；没有 P3 离线 NR 流水线；没有 DLSS-NR LoRA 生态；没有 UE5/Godot/three.js 集成。
- 明确不声明 ReShade 部署能力；仅实现安装与健康校验。
- 专有模型权重的目录仅提供元数据，需要用户提供带明确哈希的自备文件。
