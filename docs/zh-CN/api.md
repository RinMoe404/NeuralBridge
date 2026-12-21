# Core API

<!-- doc-id: api -->
> 语言：**简体中文** · [English](../en/api.md)

`neuralbridge-core` 暴露类型化 Rust 服务。CLI、MCP 服务与 GUI 都是适配层。不需要 HTTP 服务；所有操作都可进程内调用。

## Core 组装

`DataPaths::resolve` 确定数据根目录。`ConfigStore` 原子加载与保存配置。`Localizer` 加载内嵌语言资源。服务用 `DataPaths`（需要时再加配置）构造：

```rust
let paths = DataPaths::resolve(None)?;
let config = ConfigStore::new(paths.clone()).load()?;
let localizer = Localizer::new(Some(&config.language));
let snapshot = HardwareDetector::default().detect_and_save(&paths).await?;
```

结果使用 `NbError`，带稳定 `code()`、英文开发者消息、结构化 `details` 与可选 source。通过 CLI/MCP 信封层对外暴露。

## 硬件与兼容性

- `HardwareDetector::detect` / `detect_and_save` — 异步；解析 `nvidia-smi`、主机数据与警告；持久化 `state/hardware.json`。
- `hardware::load_snapshot` — 返回 `Option<HardwareSnapshot>`。
- `compat::evaluate_all` / `evaluate_feature` — 返回 `CompatibilityResult`，含状态、原因、要求与证据 URL。
- `GpuArchitecture` 序列化为稳定小写值（`ada`、`blackwell` 等）；SM 值为 `sm_89` 这类字符串。

## 游戏与资源

- `GameScanner::scan` — 纯扫描返回 `ScanOutcome`；`scan_and_save` 持久化索引。
- `ScanOptions` 接受平台子集、手动 `{path,name}` 目标与最大深度。
- `games::load_index` / `GameIndex::get_or_err`。
- `ResourceCatalog::embedded` 在加载时校验每个条目。
- `ResourceStore::install` — 异步，接受 `InstallOptions`（本地文件、预期哈希、来源覆盖、进度回调、取消 token）。它校验固定摘要、隔离不匹配文件并安全解压归档。
- `ResourceStore::verify` 返回 `VerifyReport`；`remove` 检查目录依赖，并在 CLI/MCP 层拒绝 Provider 引用。

## Provider 与部署

- `ProviderManager::manifests` — 内置加外部发现、兼容性与安装状态。
- `ProviderManager::install` — 异步；先安装固定资源，再复制到版本化 Provider 目录。架构受限 Provider 需要兼容快照。
- `ProviderManager::health` — 适配器检查加清单漂移。
- `ProviderManager::plan_deployment` — 返回 `DeploymentPlan`；Provider 适配器选择代理/配置操作。
- `DeploymentService::apply` — 校验安全、要求确认、启动事务、应用操作、失败自动回滚、记录部署。
- `DeploymentService::rollback` / `status` — 反转事务、校验部署哈希。
- `TransactionService` — begin/apply/rollback/load/list/recover/verify；所有写入使用备份与逐文件哈希。

计划/应用形状示例：

```rust
let manager = ProviderManager::new(paths.clone());
let plan = manager.plan_deployment("optiscaler", &game, &DeploymentRequest::default())?;
let service = DeploymentService::new(paths.clone());
let record = service.apply(&plan, &game, &config, true)?;
// 之后
service.rollback(&record.transaction_id)?;
```

## 任务与诊断

- `JobManager::start(kind, params)` 创建记录并启动独立 worker，立即返回。
- 支持类型：`resource_install`、`provider_install`、`deployment_apply`。
- `JobManager::status/list/cancel`；取消为协作式。
- `doctor::run` 返回带稳定 id 与严重级别的检查。
- `perf::analyze_file` 解析 PresentMon CSV；`perf::capture_with_presentmon` 运行控制台工具，需要权限。
- `quality::compare_images` 计算 MSE、PSNR 与全局 SSIM。
- `engines::descriptors` 返回诚实的集成状态。

## 稳定性与错误

- 公共结构体通过 serde 使用 camelCase JSON 与稳定字符串枚举。新增字段应为增量；删除或改名是破坏性变更。
- 错误码是 `error::codes` 中的常量；永不本地化。
- 进度回调为 `Arc<dyn Fn(u64, Option<u64>) + Send + Sync>`。
- 异步服务使用 Tokio；修改部署路径为同步操作，并由建议性文件锁保护。
- 除明确标记的集成证据外，Core 测试不得要求 GPU；单元测试使用 fixture 与临时目录。
