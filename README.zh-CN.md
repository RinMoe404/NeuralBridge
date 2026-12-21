# NeuralBridge — DLSS5-MCP

<!-- doc-id: readme -->
> 语言：**简体中文** · [English](README.md)

[![CI](https://github.com/RinMoe404/NeuralBridge/actions/workflows/ci.yml/badge.svg)](https://github.com/RinMoe404/NeuralBridge/actions/workflows/ci.yml)

**面向 NVIDIA DLSS 5 的 Agent 原生神经渲染基础设施，覆盖运行时管理、模型检查与自动化优化。**

NeuralBridge 是一个开源 Rust workspace：它发现硬件与游戏，管理经固定校验的神经渲染资源与版本隔离的 Provider 适配器，以可审计事务完成部署与完整回滚，并通过 `neuralbridge` CLI 与 `dlss5-mcp` MCP 服务暴露全部核心能力。GPUI Kit 桌面仪表盘读取同一份 Core 状态。

项目只遵守一条原则：**不宣称硬件、许可证与源码不支持的结论。**

## DLSS 5 现实核查

DLSS 5 神经渲染是新增的最终阶段神经渲染通道，而不是超分器。它使用帧颜色与运动矢量，通过专有的 Streamline `sl.dlss_nr` 插件运行；截至 2026-12-21，官方仅支持 GeForce RTX 50 系列（Blackwell）与 RTX Spark。DLSS 5 SDK 仅面向合作伙伴；NVIDIA 表示 RTX 40 支持已列入计划但没有发布日期。NVIDIA RTX SDK 许可证禁止独立再分发与逆向工程。

因此，在验证机（RTX 4090 D，Ada，SM 8.9）上：

- 官方 DLSS 5 NR：**不受支持**；NeuralBridge 会给出带证据的判定，而不是假装可用。
- 社区存在 Ada 修补运行时，但它们是 NVIDIA 二进制的未签名衍生物。NeuralBridge 永不下载、修补或再分发它们；可在提供明确 SHA-256 的前提下部署用户自备副本用于离线验证。
- 首个游戏闭环使用 OptiScaler 验证了 DLSS 4.5 超分辨率、光线重建与帧生成。随后通过 OptiScaler DLSS-NR Provider，在 RTX 4090 D 上使用用户自备的社区修补 310.9.16 运行时实际执行了 DLSS 5 NR 本体（非官方；不再分发）。

## 当前可用能力（v0.2.0）

| 阶段 | 能力 | 状态 |
|---|---|---|
| P0 | 硬件检测、兼容矩阵、Steam/Epic/GOG 扫描、PE 渲染 API 与反作弊识别、固定校验资源库、i18n、CLI、MCP | **已完成** |
| P1 | 版本隔离 Provider 框架、OptiScaler/ReShade/PresentMon 适配器、事务化部署、健康检查、崩溃恢复、回滚 | **已完成** |
| P1 | 真实离线游戏闭环 | **已在 Cyberpunk 2077 完成**：通过 OptiScaler 运行 DLSS 4.5 SR/RR/FG，含部署 → 运行 → 采集 → 回滚完整证据 |
| P1 | DLSS 5 NR 游戏运行 | **官方支持受阻；社区路径已验证**：`optiscaler-dlssnr` 在 RTX 4090 D 上运行用户自备修补运行时（非官方、不再分发） |
| P2 | PresentMon 解析/运行器、帧时间指标、Windows 采集、PSNR/SSIM 对比 | **已实现**；PresentMon 实时采集需要管理员或 Performance Log Users（验证主机非管理员，改用 OptiScaler 帧时间日志） |
| P2 | 自动参数搜索 / 优化闭环 | **未实现**；不提供虚假的 CLI 或 MCP 工具 |
| P3 | 离线图片/视频神经渲染、模型转换、量化 | **未实现**；已收录合规模型条目与来源策略 |
| P4 | 真实 DLSS-NR LoRA 训练/合并/加载 | **未实现**；不存在有许可证的 DLSS-NR LoRA 生态，因此不伪造 |
| P5 | Unreal/Godot/three.js 可编程集成 | **未实现**；仅提供诚实的引擎描述符 |

## 架构

```text
┌──────────────────────┐   ┌──────────────────────┐   ┌──────────────────────┐
│ neuralbridge CLI     │   │ dlss5-mcp (stdio)    │   │ neuralbridge-gui     │
│ 本地化人类/JSON 输出 │   │ 动态工具目录         │   │ GPUI Kit 仪表盘      │
└───────────┬──────────┘   └───────────┬──────────┘   └───────────┬──────────┘
            └──────────────────────────┼──────────────────────────┘
                                       ▼
                         ┌─────────────────────────────┐
                         │ neuralbridge-core           │
                         │ hardware · compat · games   │
                         │ resources · providers       │
                         │ transactions · deploy       │
                         │ jobs · perf · quality       │
                         └──────────┬──────────────────┘
                                    ▼
              固定校验内容存储 · 版本化 Provider 安装
              备份 · 事务清单 · 持久化任务
```

- **机器接口为英文且稳定。** 错误码、JSON 字段、CLI 命令与 MCP 工具不随界面语言改变。
- **人类文本已本地化。** 英中资源会检查键一致性与占位符一致性。
- **每次写入均可逆。** 部署计划可预演；应用会创建含原始哈希与备份的事务；目标被修改时回滚会拒绝执行。
- **Provider 隔离且诚实。** 能力由清单声明，且仅在已编译适配器实现时暴露。
- **反作弊与系统路径是硬边界。** 任何 force 参数都无法绕过。

## 快速开始

前置条件：Windows 10/11 64 位、带 `nvidia-smi` 的 NVIDIA 驱动、Rust stable 1.100.1+（GPUI Kit 宏需要）、以及用于 DLSS 路径的 NVIDIA RTX GPU。

```powershell
git clone https://github.com/RinMoe404/NeuralBridge.git
cd NeuralBridge

cargo build --release -p neuralbridge-cli -p dlss5-mcp

# 硬件、兼容性、游戏
.\target\release\neuralbridge.exe hw detect --json
.\target\release\neuralbridge.exe compat check dlss5_nr
.\target\release\neuralbridge.exe games scan

# 固定校验资源与 Provider 安装
.\target\release\neuralbridge.exe resources install presentmon
.\target\release\neuralbridge.exe providers install optiscaler

# 部署总是先规划，再显式确认应用
.\target\release\neuralbridge.exe deploy plan --game steam:1091500 --provider optiscaler
.\target\release\neuralbridge.exe deploy apply  --game steam:1091500 --provider optiscaler --yes
.\target\release\neuralbridge.exe deploy status
.\target\release\neuralbridge.exe deploy rollback <transaction-id>
```

在 Agent 客户端注册 MCP 服务：

```json
{
  "mcpServers": {
    "dlss5-mcp": {
      "command": "F:/NeuralBridge/target/release/dlss5-mcp.exe",
      "args": ["--data-dir", "C:/Users/you/AppData/Local/NeuralBridge"]
    }
  }
}
```

MCP 工具在每次 `tools/list` 时重新评估。只有在游戏索引存在且已安装具备部署能力的 Provider 后，部署工具才会出现。修改类工具要求 `confirm=true`；长时操作返回任务 ID，通过 `jobs_status` 轮询。

## 本机验证

- GPU：NVIDIA GeForce RTX 4090 D，49,140 MiB，驱动 621.47，CUDA 13.5，Ada，`sm_89`。
- 主机：Windows 11 26H2 build 26300，AMD EPYC 4585PX，63 GB RAM。
- 游戏索引：过滤工具与社区应用后共 75 个 Steam 条目；反作弊标题会被标记并永久拒绝部署。
- 闭环：Cyberpunk 2077（`steam:1091500`），DLSS Transformer + 帧生成 + 路径追踪；OptiScaler 以 `dxgi.dll` 注入。
- DLSS 5 NR 社区验证：OptiScaler-DLSSNR 0.2.0 + 用户自备 310.9.16 修补运行时；日志显示 `DlssNr.Enabled: true`，`DLSS-NR cost` 平均 1.936 ms；事务 `c5877209…` 已回滚并移除全部 17 个文件。
- 运行证据：NGX `EvaluateFeature` 包含 DLSSD 深度/速度/输出，`Upscaling done: true`，DLSSG `eOn`，观测呈现帧时间 4.6–5.6 ms。
- 测量：51.5 秒内采集 9,800 帧时间 → 平均 190.2 FPS、平均 5.26 ms、1% Low 114.6 FPS。
- 采集：两张 3840×2160 帧；注入态连续帧 SSIM 0.9888 / PSNR 43.24 dB；回滚后采集了无注入基线。
- 回滚：`dxgi.dll` 与 `OptiScaler.ini` 均被移除，原始状态恢复，部署状态为空。
- GUI：GPUI Kit 仪表盘成功渲染，显示 2/2 健康 Provider 与 75 个已索引游戏。

完整证据与限制：[docs/zh-CN/performance-validation.md](docs/zh-CN/performance-validation.md)。

## 安全与许可证

- 不分发 NVIDIA DLL、模型权重、泄露运行时或商业游戏资产。
- 不绕过反作弊；受保护标题同时通过文件特征与已知 app-id 表拒绝。
- 不修改系统 DLL；部署需要 `allowGameModification=true` 与 `--yes`。
- GPL Provider（OptiScaler 系）从上游作为独立外部工具下载，绝不打包或链接。
- 仓库采用 Apache-2.0。第三方声明见 [THIRD_PARTY_NOTICES.zh-CN.md](THIRD_PARTY_NOTICES.zh-CN.md)。

## 文档

- [文档索引](docs/zh-CN/README.md)
- [架构](docs/zh-CN/architecture.md)
- [生态审计与许可证报告](docs/zh-CN/ecosystem-audit.md)
- [兼容性矩阵](docs/zh-CN/compatibility-matrix.md)
- [安装](docs/zh-CN/installation.md)
- [CLI 参考](docs/zh-CN/cli-reference.md)
- [MCP API](docs/zh-CN/mcp-api.md)
- [Provider 开发](docs/zh-CN/provider-development.md)
- [安全与许可证](docs/zh-CN/security-and-licensing.md)
- [社区 DLSS 5 NR 生态](docs/zh-CN/dlssnr-community.md)
- [性能验证](docs/zh-CN/performance-validation.md)
- [路线图](docs/zh-CN/roadmap.md)
- [故障排查](docs/zh-CN/troubleshooting.md)
- [阶段报告](docs/zh-CN/stage-report-p0.md)
- [架构决策记录](docs/zh-CN/adr/0001-rust-and-gpui-kit.md)

## 贡献与许可证

请阅读 [CONTRIBUTING.zh-CN.md](CONTRIBUTING.zh-CN.md) 与 [AGENTS.md](AGENTS.md)。变更需要双语文档、`cargo run -p xtask -- all` 全绿，并遵守 400/500 行规则。

采用 [Apache License 2.0](LICENSE) 授权。NeuralBridge 与 NVIDIA、Intel、AMD、ReShade、OptiScaler 或 RenoDX 无隶属或背书关系。
