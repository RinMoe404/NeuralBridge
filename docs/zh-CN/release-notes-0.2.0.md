# Release Notes 0.2.0

<!-- doc-id: release-notes-0.2.0 -->
> 语言：**简体中文** · [English](../en/release-notes-0.2.0.md)

发布日期：2026-12-21。标签：`v0.2.0`。

## 摘要

NeuralBridge 0.2.0 新增显式选择的社区 DLSS 5 NR 路径（`optiscaler-dlssnr`），并使用用户自备的社区修补 NVIDIA 运行时在 RTX 4090 D 上完成验证。NVIDIA 官方判定不变：DLSS 5 NR 仍仅支持 RTX 50/RTX Spark，NeuralBridge 不下载、不修补、不再分发 NVIDIA 二进制。

## 自 0.1.1 以来的变更

- 新增 Provider `optiscaler-dlssnr` 0.2.0（GPL-3.0 外部工具，安装时从上游下载）。它部署代理 DLL、转发器、OptiScaler 库、许可证与生成的 `OptiScaler.ini`（含 `[DlssNr] Enabled=true`），并要求用户通过资源目录安装带明确 SHA-256 的自备 `nvngx_dlssnr.dll`。
- 新增资源目录条目 `community-dlssnr-runtime-310916`（用户自备、不可再分发），以及 NR Nexus、DLSS5-Pytorch、Display Filter、DLSS Unlocked、openNR 的仅元数据条目；资源目录现有 22 项。
- 回滚现在会清理嵌套部署写入创建的空目录，Provider 适配器会在回滚后清理诊断日志。
- 安装并健康检查社区运行时路径后，`doctor` 会输出警告，保持官方/非官方边界可见。
- 新增双语文档：社区生态分类与策略矩阵（`docs/en/dlssnr-community.md`、`docs/zh-CN/dlssnr-community.md`）、兼容矩阵、性能验证证据与阶段报告/路线图更新。
- 新增 `evidence/dlssnr-community-validation/` 证据包，覆盖安装、计划、应用事务、游戏日志、耗时采样、采集摘要与回滚。

## 资产与校验和

资产：`NeuralBridge-0.2.0-windows-x64.zip`（CLI + MCP 二进制、README、许可证与第三方声明）。

SHA-256：`2976f8d6162bc4e715ff9d894db2df889e6b83aa3f30e7b74cbf3f6e6f538cec`

归档不包含 NVIDIA DLL、模型权重、GPL Provider 二进制、社区运行时构建或游戏资产。

## 验证

- 在 RTX 4090 D、Cyberpunk 2077（`steam:1091500`）与用户自备社区修补 310.9.16 运行时（`a8a237a967469c455a84654932b513ab656fbaa1e0c44504b1e1bf0890f902b8`）：Provider 健康 5/5，部署计划 17 个文件，应用事务 `c5877209-7285-40c2-b626-9edcce4ee080`。
- 游戏日志确认 `DlssNr.Enabled: true`、131 行 DLSS-NR 日志、NR 参数回读，以及 7 次调度耗时采样平均 1.936 ms（最小 1.54 ms、最大 2.14 ms）；菜单叠加层显示约 385 FPS。
- 回滚后事务状态为 `rolledBack`，17 个文件全部移除；新增测试验证空目录清理与 Provider 日志清理。
- 54 项 Core 测试与 4 项 CLI 集成测试通过；仓库门禁（`i18n-check`、`linecheck`、26 对双语文档 `docs-check`）通过。

## 已知限制

- 社区修补运行时非官方且未签名；NVIDIA RTX SDK 许可证禁止逆向工程、绕过技术限制与独立再分发。NeuralBridge 仅部署用户自备文件用于离线单人验证。
- 其它社区项目（NR Nexus、OptiScaler-F5/PreSR 变体、DLSS Unlocked、openNR、独立推理/训练）仅收录元数据或尚未集成；不暴露 LoRA、推理或训练 Provider。
- 官方 DLSS 5 NR 在 RTX 4090 D 上仍不受支持；不声称 AMD/Intel 或 20/30 系实机验证。
- PresentMon 实时 ETW 采集仍需要管理员或 Performance Log Users。
