# 生态审计与许可证报告

<!-- doc-id: ecosystem-audit -->
> 语言：**简体中文** · [English](../en/ecosystem-audit.md)

审计日期：2026-12-21。本报告基于实时源码、发布、许可证文件与一手厂商文档，记录生态的真实状态。未经核实的宣传与历史资料不被采纳。

## 方法与核验标签

- GitHub 元数据通过 REST API 读取：仓库状态、Star、最新发布、资产名、大小、自动 `sha256:` 摘要、提交与许可证文件。
- 许可证从原始 `LICENSE`/`license.txt` 读取，而不是仓库摘要。
- NVIDIA 事实取自官方 GeForce 新闻、开发者博客、DLSS/Streamline 仓库与许可证文本；独立测量来自 TechPowerUp、Digital Foundry、Tom's Hardware、PC Gamer 与 Igor's Lab。
- 标签：**VERIFIED**（一手来源或独立测试）、**UNVERIFIED**（单一社区来源）、**CONTRADICTED**（证据冲突）、**NOT FOUND**（无可靠来源）。
- 已知缺口：Streamline 2.14.16 发布 ZIP 未被完整枚举；审计主机无法访问 Hugging Face；流通的 `nvngx_dlssnr.dll` 构建没有 NVIDIA 发布的哈希。

## 官方 DLSS 5 结论

- DLSS 5 于 2026 年 3 月 GTC 发布，2026 年 9 月 3 日随 NBA 2K27 上线。它是**最终阶段神经渲染通道**，不是超分器。**VERIFIED**。
- 公开描述的输入：帧颜色与运动矢量；严格一帧进一帧出；确定性且时域稳定；单 GPU 最高 4K。**VERIFIED**。
- 神经效果包括光照/全局光照、环境光遮蔽、接触阴影、反射、皮肤次表面散射、头发/植被透射与材质响应。面部几何被保留；角色可被遮罩。**VERIFIED**。
- 超分辨率、帧生成/MFG、光线重建与 DLAA 仍属 DLSS 4.5，独立于 DLSS 5。Reflex 与 RTX VSR 是独立技术。**VERIFIED**。
- 集成使用 Streamline 新插件 `sl.dlss_nr`（2.14.0 加入），并为合作伙伴提供 Unreal Engine 5 插件。**VERIFIED**。
- 公开 Streamline 包声明 `kFeatureDLSS_NR = 1004`、`UpliftInputColor`、`UpliftOutputColor` 与 `UpliftControlMask`，但不包含 NR 插件、NR 头文件、集成指南或 `nvngx_dlssnr` 运行时。NVIDIA 员工表示 DLSS 5 SDK 仅面向合作伙伴，无评估许可。**VERIFIED**。
- 公开 NVIDIA/DLSS 仓库仍为 DLSS 4.5：无 DLSS 5 发布、无 NR 示例、无 `nvngx_dlssnr.dll`。审计时最新发布为 310.9.16。**VERIFIED**。
- NVIDIA RTX SDK 许可证：仅允许以目标代码嵌入具备实质附加功能的获许可应用；禁止独立分发；禁止逆向工程；禁止绕过技术限制；不得置于开源许可证之下。**VERIFIED**。

## 硬件与 API 契约

- 官方 GPU 支持：GeForce RTX 50 系列桌面/笔记本、RTX Spark PC 与 GeForce NOW Ultimate。RTX 40 最初被排除；NVIDIA 后来表示计划支持 RTX 40，但没有日期。截至审计日没有官方 RTX 40 发布。**VERIFIED**。
- 门控是 Blackwell 定向编译代码与支持政策，而不是有文档的“PRIME”模块。模型基于 FP8；FP4 不是启用条件。**VERIFIED**（FP8）/ **NOT FOUND**（PRIME）。
- 社区补丁报告：RTX 4090 在 Control 中性能下降 36–39%；RTX 4080 报告约 51% 损失。这些都是非官方、未签名的衍生物。**VERIFIED 作为报告**。
- 驱动：发布时 GeForce Game Ready 616.64；操作系统支持 Windows 10 64 位与 Windows 11。没有官方最低显存；4K 实用建议偏向 RTX 5080/5090。**VERIFIED**。
- 性能是固定成本：Digital Foundry 在 RTX 5090 上测得 4K 约 8.3 ms；NBA 2K27 4K 性能下降约 51%（128.4 → 62.7 FPS）。**VERIFIED**。
- 截至 2026 年 12 月已上线标题包括 NBA 2K27、Hogwarts Legacy、War Thunder、Where Winds Meet、Portal with RTX 与 Half-Life 2 RTX 演示。Metro Redux 游戏内出现 DLSS-NR，但 NVIDIA 自己的补丁说明只宣称 DLSS 超分辨率；应视为模糊。**VERIFIED/模糊**。
- 完整 3D 引导缓冲区契约未公开。社区注入器通过 ReShade 提供深度/运动，但这不是 NVIDIA API 契约。**未公开**。

## 社区生态审计

- **OptiScaler**（GPL-3.0，原版）：DX11/12/Vulkan 超分与帧生成中间件。没有 DLSS 5 NR 路径；神经特性仅为锐化。插件 SDK 为 MIT，程序为 GPL。**VERIFIED**。
- **DLSS-NR 分支**（Dagherbou、janblade、Skynizz、OpenNR-OptiScaler、wilsjo2 Display Filter）：GPL-3.0 外部工具。RTX 50 使用签名运行时；RTX 20/30/40 需要未签名修改的跨代 DLL。它们本身不内嵌 NVIDIA 运行时；某些无许可证运行时托管站会。**VERIFIED**。
- **RenoDX**（MIT）与 **DLSSFix** 在 ReShade 下维持 Streamline/NGX 钩子。DLSS 5 add-on 仅存在于社区源码镜像，不在公开主树。**VERIFIED**。
- **ReShade**（BSD-3-Clause）：通用注入器与 add-on 宿主；完整 add-on 版本未签名。保留声明可分发，但上游请求用户从 reshade.me 下载。**VERIFIED**。
- **DLSS5 Feeder**（MIT）：合成深度/运动的 ReShade add-on。需要用户自备 NR 运行时；本身不执行神经渲染。**VERIFIED**。
- **OpenDLSS-NR**（MIT，1,109 Star）：DLSS-NR 网络的 Vulkan 重实现；无权重；Ada+ 与 `VK_KHR_cooperative_matrix`。**VERIFIED**。
- **dlssnr-pytorch**（MIT）：PyTorch 重实现与权重提取；不分发权重；提取需要用户自备 NVIDIA DLL。**VERIFIED**。
- **three-dlss-nr**（MIT）：three.js WebGPU/TSL 移植，仅合成权重；同分辨率神经重渲染，不是超分器且非实时。npm 包未发布。**VERIFIED**。
- **GUI-DLSS5**：无许可证，自我描述为面向泄露版 DLSS 5 制作，提交三个 165 MB NR 运行时与 VSR DLL。**不可用**。
- **SmarterGamers DLSS5 Swapper**：代码 MIT，但提交 NVIDIA 签名 `nvngx_dlss.dll`、`nvngx_dlssd.dll`、`nvngx_dlssg.dll`、`sl.dlss_nr.dll` 与 165 MB `nvngx_dlssnr.dll` LFS 对象。资产不可再分发。原上游仓库已删除。**按发行形态不可用**。
- **不存在 DLSS-NR LoRA 生态。** GitHub 搜索 DLSS5 LoRA / dlssnr LoRA 返回零个相关仓库。现存的是完整提取检查点、量化变体与权重目录覆盖。NeuralBridge 不伪造 LoRA 支持。

## 许可证与再分发风险

- 将 NVIDIA 运行时 DLL 提交进 MIT/GPL/Apache 仓库与 RTX SDK 许可证冲突：禁止独立再分发、禁止置于开源许可证、禁止逆向工程。这是该领域最大风险。
- 提取的模型权重是 NVIDIA 二进制衍生物；发布即再分发。提取代码可以保持 MIT，但权重不可以。
- GPL-3.0 Provider 不能打包进宽松许可证产品。它们可以作为从上游下载的独立外部程序管理，并保证源码可用。
- 多个项目无许可证（`NODIX-TECH/DLSS-5-MANAGER`）、使用自定义非商业条款，或再分发的二进制与声明矛盾（`dlss-unlocked`、`janblade/dlssnr-runtimes`、`RankFTW/rhi-repo`）。这些均排除。
- 供应链风险真实存在：伪造恶意 Feeder 发布、捆绑提权助手、`irm | iex` 安装器与刷 Star 的空仓库。Star 数不是质量信号。

## 性能与采集工具

- **Intel PresentMon 2.6.1**（MIT）：控制台参数是 `--process_name`、`--output_file`、`--timed`、`--terminate_after_timed`，不存在 `--csv`/`--capture_time`。ETW 采集需要管理员或 Performance Log Users；它厂商中立，被 NVIDIA FrameView 与 CapFrameX 使用。**VERIFIED**。
- **CapFrameX**（MIT 加捆绑条款）：localhost:1337 的 REST API 与进程内 MCP 服务（默认关闭）。其余采集仅 GUI。**VERIFIED**。
- **NVIDIA Nsight Systems/Graphics** 可脚本化但专有且不可再分发；FrameView 与 ICAT 仅 GUI；ICAT 无 CLI。**VERIFIED**。
- **Windows Graphics Capture** 与 Desktop Duplication 是操作系统 API；`xcap`（Apache-2.0）提供 Rust 包装，NeuralBridge 使用。**VERIFIED**。
- 画质指标：libjxl（BSD-3）提供 Butteraugli 与 SSIMULACRA2 二进制；VMAF 为 BSD-2-Clause-Patent 且需要 y4m；PSNR/SSIM 在 Core 本地实现。**VERIFIED**。
- Streamline（MIT 源码）仍附带专有 NVIDIA 插件二进制；其公开包缺少 DLSS 5 NR 实现。

## NeuralBridge 采纳与拒绝

采纳：

- Apache-2.0 Rust 技术栈、`rmcp` MCP SDK、GPUI Kit UI。
- ReShade 与 RenoDX 作为可审计、宽松许可的 add-on 生态。
- OptiScaler 系仅作为单独安装的 GPL 外部工具。
- PresentMon 作为首选帧时间工具，明确管理员要求，并提供 OptiScaler 日志分析回退。
- 厂商中立的画质指标与 Windows 采集。

拒绝：

- 任何泄露、修补或未签名的 NVIDIA NR 运行时作为分发资产。
- 无许可证包装器与提交 NVIDIA DLL 的仓库。
- 在 Ada 上宣称“DLSS LoRA”或官方 DLSS 5 NR 路径。
- 受反作弊保护的游戏部署与任何绕过能力。
- 为未实现的 P2–P5 能力提供虚假公开 API。

## 未解决的证据缺口

- 流通的 `nvngx_dlssnr.dll` 没有 NVIDIA 发布哈希；五个变体大小相同但哈希不同。
- 官方 Streamline 发布 ZIP 未被完整枚举；签名 `sl.dlss_nr.dll` 在流通中被观察到，但公开包缺少头文件/文档。
- NVIDIA 对 `nvngx_dlssnr.dll` 的分发渠道未公开；仅确认“合作伙伴 SDK”。
- Metro Redux 的游戏内 DLSS-NR 可见，但 NVIDIA 营销未宣称。
- 未来 RTX 40 官方支持可能改变兼容判定；NVIDIA 发布驱动或 SDK 更新后必须重新审计。
