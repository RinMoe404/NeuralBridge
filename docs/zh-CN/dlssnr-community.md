# 社区 DLSS 5 NR 生态与集成

<!-- doc-id: dlssnr-community -->
> 语言：**简体中文** · [English](../en/dlssnr-community.md)

本页把社区 DLSS 5 生态分为五类，并精确记录 NeuralBridge 集成了什么、只收录了什么、拒绝再分发什么。NVIDIA 官方支持仍仅限 RTX 50/RTX Spark。

## 五类社区修改

1. **硬件解锁版**——修改后的 `nvngx_dlssnr.dll` 或解锁包，使 NR 能运行在 RTX 20/30/40 上，以及多帧生成解锁。它们是 NVIDIA 二进制的衍生物，没有许可授予。
2. **增强运行时**——增加神经渲染通道、多 Pass 控制、色彩合成、INT8/FP8/NVFP4 内核与帧生成调优的 OptiScaler 分支。
3. **模型修改版**——重训/微调网络、量化模型、提取权重与局部权重覆盖。量化模型与完整检查点不是 LoRA 适配器。
4. **独立推理版**——独立实现网络（OpenDLSS-NR、dlssnr-pytorch、DLSS5-Pytorch、three-dlss-nr），需要用户自备权重或包含提取权重。
5. **注入及管理工具**——ReShade、RenoDX、DLSS5 Feeder、Display Filter、NR Nexus、DLSS Unlocked 与安装器。它们配置或供给运行时，不是 NR 模型本身。

## 硬件解锁衍生物

验证主机上已确认：

- NVIDIA 签名原始 310.9.16（仅 RTX 50）：`2bc19bc09a7b89dd44f73e2ac0108fcc586e2154bdd0830f242f4f040e28789f`（Portal RTX 自带的 `.trex` 目录中也有）。
- 来自本机 `DLSSNR-DLL-Options` 包、面向 RTX 20/30/40 的社区修补 310.9.16：`a8a237a967469c455a84654932b513ab656fbaa1e0c44504b1e1bf0890f902b8`，未签名，版本 310.9.16.0。
- 本机某游戏目录中的另一份 165 MB 运行时：`f95feb54137ea11979f9b4ec4f00afd84b5c98a5624d3388fbf6a87714a39fcc`；Authenticode 报 HashMismatch（被修改的 310.8.3.0）。
- 另有一份不同的 276 MB 未签名 310.9.16 构建（`60511921…`），说明存在多个修补变体。

NeuralBridge 永不下载、修补或分发这些文件。它仅接受带有明确 SHA-256 的用户自备运行时，并标记为不可再分发。

## 增强运行时分支

| 项目 | NeuralBridge 状态 | 说明 |
|---|---|---|
| OptiScaler DLSS-NR（Dagherbou v0.2.0） | **已集成 Provider**（`optiscaler-dlssnr`） | GPL-3.0 外部工具，从上游下载；用户自备 `nvngx_dlssnr.dll`；注入代理 DLL、转发器与 INI。 |
| OptiScaler NR PreSR Multipass（wilsjo2） | 仅目录元数据 | 大型发布包与可选内嵌权重需用户审查。 |
| OptiScaler-F5（janblade） | 仅目录元数据 | 可选权重与 INT8 内核来源未记录。 |
| OptiScaler-NR-PreSR-MFG（ShyVortex） | 不自动集成 | 社区分支含 MFG 解锁；遵循外部工具策略。 |

## 模型修改与量化

- NR Nexus（williamstosh v1.8.0）：多 Pass 链式 NR 的 ReShade add-on。发布包捆绑社区修改的 NR DLL 与 NVIDIA 运行时；源码为 MIT 但产物不可再分发。仅元数据收录。
- OptiScaler NR：INT8/FP8/NVFP4 内核与可选模型变体。没有经核实的许可证覆盖这些权重；仅用户自备。
- OptiScaler-F5：可选模型权重与 INT8 内核；来源未记录，仅元数据。
- DLSS5-Pytorch（DylanWaken）：MIT 代码，Git LFS 中包含提取的 FP8/FP16 检查点。NeuralBridge 不下载或再分发检查点；仅元数据。
- 真正的 LoRA 适配器（冻结基座上的低秩增量）在已审计生态中仍未证实/不存在。项目不暴露虚假的 LoRA 工具。

## 独立推理与训练

- OpenDLSS-NR（MIT，无权重，Vulkan 重实现，Ada+）：仅目录元数据；推理 Provider 尚未实现。
- dlssnr-pytorch（MIT，无权重，自备 DLL 用于提取）：仅目录元数据。
- three-dlss-nr（MIT，仅合成权重，WebGPU）：仅目录元数据；非实时且不是超分器。
- openNR（`clshortfuse/openNR`，MIT 构建器）：从用户自备基础 DLL 在本地重建兼容运行时；不分发二进制或权重。仅目录元数据；构建 Provider 属后续工作。
- DLSS5-Pytorch 训练研究：见上；不自动安装。

## 注入及管理工具

- ReShade（BSD-3-Clause）与 RenoDX/DLSS5 Feeder（MIT）已收录，可作为外部 add-on 使用；仅安装/健康检查，不声明部署。
- Display Filter（GPL-3.0，wilsjo2）是独立屏幕叠加层；发布包可能捆绑衍生模型，仅元数据。
- DLSS Unlocked（ShyVortex）捆绑修补的 NVIDIA DLL 与第三方二进制；仅元数据收录，不再分发。
- GUI-DLSS5 无许可证且提交 NVIDIA 运行时；排除。
- 本机发现的 MagicalGirl DLSS5 Bridge 没有明确许可证授予（默认版权保留）；在获得许可前排除。

## 在 RTX 4090 D 上验证社区 DLSS 5 NR 运行

环境：RTX 4090 D 48 GB，Ada `sm_89`，驱动 621.47，Windows 11 26H2。游戏：Cyberpunk 2077 `steam:1091500`（DX12，DLSS Transformer + 帧生成 + 路径追踪）。

1. 安装 GPL OptiScaler-DLSSNR 0.2.0（SHA-256 `8eece7a4d7de6de5917f0c99ac60540b2d77022e7699bba717b0a6d9e1829bce`）。
2. 通过 `resources install --local-file --sha256` 安装用户自备的社区修补运行时 `a8a237a967469c455a84654932b513ab656fbaa1e0c44504b1e1bf0890f902b8`。
3. Provider 健康检查通过：OptiScaler.dll、转发器、基础配置、用户运行时与清单哈希。
4. 部署计划：17 个文件、无冲突、代理 `dxgi.dll`，外加 `nvngx.dll_dlssnr.dll`、`nvngx_dlssnr.dll`、OptiScaler 库以及含 `[DlssNr] Enabled=true` 的生成 INI。
5. 应用事务 `c5877209-7285-40c2-b626-9edcce4ee080`。
6. 启动游戏。`OptiScaler.log` 含 131 行 DLSS-NR 日志：`DlssNr.Enabled: true`、曝光扫描、结构/色调/皮肤参数的 `DLSS-NR readback`。`DlssNr_Dx12::Dispatch DLSS-NR cost` 采样 7 次，平均 **1.936 ms**，最小 1.54 ms，最大 2.14 ms。
7. 采集运行中标题画面的三张 1024x768 窗口帧；游戏叠加层在 NR 启用时显示菜单约 385 FPS。
8. 关闭游戏并回滚。17 个部署文件全部移除；事务状态 `rolledBack`；部署状态为空。更新后的回滚/Provider 清理会删除空目录与 `OptiScaler.log`，并有新增测试验证。

## 策略与集成矩阵

| 类别 | 自动集成？ | NeuralBridge 的处理方式 |
|---|---|---|
| 官方 NVIDIA 运行时（RTX 50） | 否 | 专有内容仅元数据；绝不再分发。 |
| 社区修补运行时（Ada） | **不下载** | 用户自备文件并提供明确 SHA-256；本地存储与部署，标记不可再分发。 |
| GPL 运行时前端 | 是，从上游下载 | 安装时从上游下载；作为外部工具；绝不打包。 |
| MIT/BSD add-on | 是，固定哈希时 | 固定下载；安装/健康检查；仅在有测试过的适配器时部署。 |
| 提取权重/模型 | 否 | 仅元数据；用户必须提供授权文件。 |
| 训练/LoRA | 否 | 没有经核实的生态或有许可的基础权重；不暴露。 |
| 反作弊保护游戏 | 永不 | 与 Provider 无关，永久拒绝。 |

许可证警告：NVIDIA RTX SDK 许可证禁止逆向工程、绕过技术限制与独立再分发。社区修补运行时由用户自备且非官方；NeuralBridge 不声称 NVIDIA 授权，不再分发，并仅限离线单人验证。
