# 路线图

<!-- doc-id: roadmap -->
> 语言：**简体中文** · [English](../en/roadmap.md)

路线图由证据驱动。只有真实、可复现的交付物存在时，阶段才算完成。Mock 测试、编译通过和文档编写不计为功能完成。

## 交付原则

- 先建设基础设施：硬件、扫描、固定资源、Provider、事务、i18n，再建设依赖它们的功能。
- 绝不伪造厂商不可用能力；用一手来源证据记录阻塞项。
- CLI 与 MCP 能力契约一致：每个核心操作两种方式均可调用。
- 每个阶段都交付双语文档与测试。

## P0 与 P1 已完成

- 硬件检测与兼容矩阵，在 RTX 4090 D / Ada / `sm_89` 上验证。
- Steam、Epic、GOG 扫描，含 PE 分析、引擎/API 检测与反作弊护栏（验证主机过滤后 75 个条目）。
- 固定校验资源目录，含许可证策略、SHA-256、隔离、安全解压。
- 版本隔离 Provider：PresentMon、ReShade、OptiScaler；健康检查与清单漂移。
- 事务化部署与回滚、崩溃恢复、部署校验。
- Cyberpunk 2077 上真实离线游戏闭环：通过 OptiScaler 运行 DLSS 4.5 SR/RR/FG，含性能采样、4K 采集与完整回滚。
- 通过 `optiscaler-dlssnr` 与用户自备修补运行时，在 RTX 4090 D 上验证社区 DLSS 5 NR 路径；非官方、不再分发（v0.2.0）。
- CLI、MCP（动态工具）、GUI、双语文档与 CI 门禁。

P1 的 DLSS 5 NR 部分仍被阻塞：NVIDIA SDK 仅面向合作伙伴，官方 GPU 支持为 RTX 50/RTX Spark。不会使用泄露运行时绕过。

## P2 状态

已实现：

- PresentMon CSV 分析与实时采集包装（需要管理员/Performance Log Users）。
- 通过 `xcap` 的 Windows Graphics Capture 集成。
- PSNR/全局 SSIM/MSE 对比与 JSON 报告。
- 验证中使用 OptiScaler 帧时间日志提取作为非管理员测量回退。

未实现：

- 自动参数搜索/优化闭环。
- 统计多轮基准、回归检测与基线数据库。
- 冻结场景的对齐 A/B 图像采集。
- CapFrameX MCP 集成与 NVIDIA Nsight 自动化。

这些需要真实自动化与硬件时间；不以虚假命令暴露。

## P3 与 P4 状态

P3：

- 模型目录存在，并标注来源类型（完整模型、量化模型、局部权重覆盖、LoRA）。
- 没有离线图片/视频神经渲染流水线、模型转换、量化或推理适配器。
- OpenDLSS-NR、dlssnr-pytorch 等合规代码库仅作为元数据收录；不分发权重。

P4：

- **不存在 DLSS-NR LoRA 生态。** 审计未找到有许可证的 LoRA 适配器、训练器或合并工具。
- NeuralBridge 不伪造 LoRA 支持。只有在存在合法基础模型、数据集与适配器格式时才会尝试训练。

## P5 状态

- UE5、Godot 与 three.js 的引擎描述符已存在，状态诚实（`planned`、`experimental`）。
- 未实现插件包装或引擎内集成。
- three-dlss-nr 作为 WebGPU 研究路径收录，仅合成权重；非实时且不是超分器。

## 后续里程碑

1. 若 Intel 提供受支持的服务路径，为 PresentMon 增加非管理员服务模式采集。
2. 实现对齐 A/B 采集与多轮统计分析。
3. 增加通用 ReShade add-on 部署 Provider，以事务方式管理 add-on 目录。
4. 在接受第三方适配器前设计沙箱化外部 Provider 协议。
5. NVIDIA 发布 RTX 40 支持或公开 SDK 后重新审计 DLSS 5 NR；同步更新矩阵、测试与文档。
6. 仅在权重获许可且再分发策略明确时探索离线推理。
7. 通过显式特性开关与可复现示例实现引擎集成。
