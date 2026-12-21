# 性能与画质验证

<!-- doc-id: performance-validation -->
> 语言：**简体中文** · [English](../en/performance-validation.md)

验证日期：2026-12-21。本报告只记录在验证主机上实际取得的测量结果，不宣称执行了 DLSS 5 NR。

## 环境

| 项目 | 值 |
|---|---|
| GPU | NVIDIA GeForce RTX 4090 D |
| 架构 | Ada，`sm_89` |
| 显存 | 49,140 MiB |
| 驱动 | 621.47 |
| CUDA UMD | 13.5 |
| 操作系统 | Windows 11 26H2 build 26300 |
| CPU / 内存 | AMD EPYC 4585PX / 63,015 MiB |
| 权限 | 标准用户（非管理员） |
| 采集 | 通过 `xcap` 使用 Windows Graphics Capture（3840×2160 桌面） |

## 游戏配置

- 游戏：Cyberpunk 2077，`steam:1091500`，自研 REDengine，DX12，未检测到反作弊，10 个 DLSS 相关文件。
- 验证时用户设置：`ResolutionScaling = DLSS`、`DLSS_BackendPreset = Transformer`、`DLSSFrameGen = true`、路径追踪开启、分辨率 2560×1440。
- 这意味着游戏执行 DLSS 4.5 超分辨率 + 光线重建 + 帧生成——Ada 上真实的神经渲染——但**不是 DLSS 5 神经渲染**，后者官方仅支持 RTX 50。

## 部署证据

计划：

- 注入方式：代理 DLL。
- 部署根：`...\Cyberpunk 2077\bin\x64`（可执行文件目录，而不是安装根）。
- 操作：从固定校验的 OptiScaler 资源写入 `dxgi.dll`；写入生成的 `OptiScaler.ini`。
- 冲突：无。代理名空闲，所有目标安全。

已应用事务：`a90b8bd5-411a-47ca-8ad5-88395d4bac1c`。

- OptiScaler 压缩包：`77e3ed76bed04e1fb32bacb5a72799ff172f3da22ed5231c0cf3e84fe6761662`。
- 部署的 `dxgi.dll`（26,052,912 字节）：`e2300905b2b7e6e14c8c4b02c0c555c4582fafc92a2e36e117ce027b7e259d59`。
- 生成的 `OptiScaler.ini`（182 字节）：`068212e60a9ca785d24379c28400caff66a7d427f4d39460bfc4dfa7d8a17959`。
- 原文件不存在，因此回滚会移除两者；清单明确记录了这一点。

## 运行证据

启动 `Cyberpunk2077.exe` 后的 OptiScaler 日志：

```text
StreamlineHooks::hkslDLSSGSetOptions DLSSG Modified Mode: eOn
StreamlineHooks::hkslEvaluateFeature frameIndex: 3958
NVSDK_NGX_D3D12_EvaluateFeature Handle: 1000000
DLSSDFeatureDx12::Evaluate Depth exist, ... Velocity exist, ... Output exist, ...
NVSDK_NGX_D3D12_EvaluateFeature Upscaling done: true
LocalPresent SyncInterval: 0, Flags: 200, Frametime: 4.600 ms
```

这证明注入运行时拦截了 Streamline/NGX，执行 DLSS 光线重建（DLSSD）与 DLSS SR，启用帧生成并呈现帧。观测 GPU 利用率 95%；显存约 9.6 GB。

## 性能指标

游戏运行在标题/菜单场景。尝试 PresentMon 实时 ETW 采集，但因验证进程非管理员且不在 Performance Log Users 而返回 `access denied`。因此从注入运行时自身的 `Frametime:` 值提取为 PresentMon 兼容 CSV，并用 `neuralbridge perf analyze` 分析。

| 指标 | 值 |
|---|---|
| 帧数 | 9,800 |
| 时长 | 51,517.791 ms |
| 平均 FPS | 190.23 |
| 平均帧时间 | 5.2569 ms |
| 1% Low FPS | 114.64 |
| 0.1% Low FPS | 11.59 |
| 最低 / 最高瞬时 FPS | 1.09 / 1,152.07 |

最低/最高极端值反映启动/加载卡顿与偶发日志噪声；1%/0.1% Low 更有参考价值。该场景并非代表性游戏内基准，不得作为玩法 FPS 宣传。

## 画质

注入态采集两张 3840×2160 帧，间隔一秒：

- MSE 3.0856；PSNR 43.2374 dB；SSIM 0.98878——实时菜单具有较高时域稳定性。

回滚后在无注入状态启动游戏并采集两张基线帧：

- 基线连续帧：PSNR 26.21 dB，SSIM 0.6249——菜单动画在两次采集间变化显著。
- 跨状态帧对比：PSNR 25.44 dB，SSIM 0.4875——**仅供参考**，因为帧并非同一场景/时间，不能隔离渲染质量。

NeuralBridge 的 `quality compare` 会正确报告这些并非对齐的 A/B 测量；真正的画质研究需要相同相机/存档状态并冻结动画。

## 基线与回滚

- 回滚后 `deploy status`：部署列表为空。
- 游戏目录中不存在 `dxgi.dll` 与 `OptiScaler.ini`。
- 事务状态：`rolledBack`；无活动部署。
- 事务清单与证据 CSV/日志保存在 `target/evidence/` 以供审计。
- 第三方工具创建的运行日志 `OptiScaler.log` 已复制到证据并从游戏目录移除。它是诊断工件，不是事务负载的一部分。

## 可复现性与限制

1. 设置 `allowGameModification=true`，运行 `deploy plan`，再执行 `deploy apply --yes`。绝不要跳过计划审阅。
2. 游戏由用户自行启动；NeuralBridge 不会自动启动或结束游戏。
3. 以管理员身份运行（或加入 Performance Log Users）才能使用 PresentMon 实时 ETW。本次非管理员路径依赖 Provider 的帧时间日志。
4. 本次运行不能证明 Ada 上的 DLSS 5 NR。它证明了基础设施与官方 DLSS 4.5 神经流水线；DLSS 5 NR 仍受 NVIDIA partner-only SDK 与仅 RTX 50 支持阻塞。
5. 未执行自动参数优化；P2 的优化闭环仍未实现。
6. 数值为单次运行观测，不是统计严格的基准；它们作为工程证据记录，而非营销声明。

机器可读报告、事务清单、运行日志摘录与 GPUI 仪表盘截图提交于 `evidence/p0-validation/`。

## 社区 DLSS 5 NR 验证（v0.2.0）

在以上官方判定章节之后，又通过 `optiscaler-dlssnr` Provider、用户自备的社区修补 310.9.16 运行时（`a8a237a967469c455a84654932b513ab656fbaa1e0c44504b1e1bf0890f902b8`）与 OptiScaler-DLSSNR 0.2.0（`8eece7a4d7de6de5917f0c99ac60540b2d77022e7699bba717b0a6d9e1829bce`），在 RTX 4090 D 上实际执行了 DLSS 5 NR 本体。事务 `c5877209-7285-40c2-b626-9edcce4ee080` 部署 17 个文件；游戏日志显示 `DlssNr.Enabled: true`、131 行 DLSS-NR 日志、`DLSS-NR readback` 以及 7 次 `DLSS-NR cost` 采样，平均 1.936 ms（最小 1.54、最大 2.14）。采集三张 1024x768 窗口帧；标题画面叠加层显示约 385 FPS。回滚移除了全部 17 个文件，清理空目录与 `OptiScaler.log`。这是非官方社区路径，不改变 NVIDIA 官方仅 RTX 50 的判定与再分发限制。
