# ADR 0002：许可证与再分发策略

<!-- doc-id: adr-0002 -->
> 语言：**简体中文** · [English](../../en/adr/0002-license-and-redistribution-policy.md)

## 背景

DLSS 生态混杂宽松 add-on、GPL 中间件、NVIDIA 专有二进制、无许可证包装器与泄露运行时。提交或镜像专有 DLL 会违反 NVIDIA RTX SDK 许可证并污染开源仓库。

## 决策

- NeuralBridge 采用 Apache-2.0。
- 每个资源都登记 SPDX 元数据、再分发标志、安装策略；允许自动下载时必须固定 SHA-256。
- 绝不提交或镜像 NVIDIA DLL、模型权重、修补的跨代运行时或游戏资产。
- GPL Provider 作为从上游下载的外部工具；绝不打包或链接。
- 专有 SDK 与研究代码可采用仅元数据条目；专有运行时要求用户自备文件并提供明确哈希。
- 目录排除无许可证项目与再分发 NVIDIA DLL 的项目。

## 后果

- 仓库保持许可证干净且可分发。
- 用户必须自行从授权来源获取专有运行时；NeuralBridge 不能提供 DLSS 5 NR 二进制。
- GPL Provider 用户从上游获得程序，保留源码可用性与 copyleft。
- 某些社区工具即使技术上可用也不能集成；这是有意为之。
- 目录成为强制执行点：缺少哈希或许可证禁止自动下载时校验失败。

## 考虑过的替代方案

- **为便利打包 OptiScaler：** 因 GPL 与“不得做成简单套壳”的要求而放弃。
- **下载社区 DLSS-NR 运行时：** 拒绝；未签名衍生物违反 NVIDIA 条款且无可信来源。
- **NeuralBridge 使用 Unlicense/MIT：** Apache-2.0 增加明确专利条款，与宽松生态兼容。
