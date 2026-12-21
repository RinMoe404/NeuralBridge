# Provider 开发

<!-- doc-id: provider-development -->
> 语言：**简体中文** · [English](../en/provider-development.md)

Provider 是外部运行时/工具的隔离适配器。Provider 声明能力，将资源安装到版本化目录，提供健康检查并生成部署计划。它们绝不直接写入游戏。

## 清单模型

```json
{
  "schemaVersion": "1",
  "id": "optiscaler",
  "name": "OptiScaler",
  "version": "0.9.5",
  "kind": "injector",
  "description": {"en": "...", "zhCN": "..."},
  "license": {
    "spdx": "GPL-3.0",
    "url": "https://...",
    "bundlePolicy": "externalTool",
    "notes": {"en": "...", "zhCN": "..."}
  },
  "capabilities": ["install", "deploy", "health", "diagnose", "rollback"],
  "supportedApis": ["dx11", "dx12", "vulkan"],
  "supportedArchitectures": ["turing", "ampere", "ada", "blackwell"],
  "requiresNvidiaRuntime": false,
  "resources": [{"id": "optiscaler", "version": "0.9.5"}],
  "notes": {"en": "...", "zhCN": "..."}
}
```

`ProviderManifest::validate` 强制执行的规则：

- ID 为稳定 slug；版本必填；描述与许可证说明必须双语。
- `install` 能力至少需要一个资源引用。
- 资源 ID 必须存在于目录中且版本完全一致；版本漂移是硬错误。
- 能力不是便利声明：能力必须有适配器实现。

## 适配器 trait

```rust
pub trait ProviderAdapter: Send + Sync {
    fn install(&self, install_dir: &Path, resources: &[InstalledResource]) -> Result<()>;
    fn health(&self, installation: &ProviderInstallation) -> ProviderHealth;
    fn plan(&self, installation: &ProviderInstallation,
            game: &GameInfo, request: &DeploymentRequest) -> Result<DeploymentPlan>;
}
```

- `install` 将已校验的资源内容复制到 Provider 自己的目录。它不下载；`ProviderManager` 先用固定哈希安装资源。
- `health` 检查必需文件并返回稳定检查名（`mainLibrary`、`baseConfig`、`presentmonBinary` 等）。`ProviderManager` 追加清单漂移检查。
- `plan` 计算精确操作与冲突。它可以选择空闲代理 DLL、生成配置文本、警告 API 或反作弊，但不得写入。
- 非部署工具（PresentMon、ReShade）的 `plan` 返回 `deploy_no_files`；其清单不声明 `deploy`。

## 安装隔离与健康

- 资源安装进共享内容存储；每个 Provider 将其复制到 `provider-installs/<id>/<version>/resources/<resource-id>`。
- 重新安装同版本会替换该版本目录；其他版本仍可按路径访问。Provider 状态每个 id 记录一个活动安装。
- 健康失败相互隔离：一个损坏的 Provider 不会让其他 Provider 的 `providers list` 失败，MCP 工具仍可用。
- 安装时记录清单哈希；若内嵌清单变化，健康检查报告漂移并要求重装。

## 部署规划规则

- 当可执行文件已知时，使用**可执行文件目录**而不是安装根目录作为注入根。
- 代理名从文档化允许列表中选择；默认绝不覆盖已有代理。仅对计划明确要更新的 Provider 自有配置使用 `Replace`。
- 为替换操作计算 `expectedExistingSha256`，使 apply 能检测计划与应用之间的竞态。
- 返回冲突而不是静默降级。示例：无空闲代理、API 不受支持、显式指定的代理已存在。
- 工具运行时产生的工件（例如 `OptiScaler.log`）属于诊断信息；应记录并在验证时清理。事务负责的是部署负载文件。
- 绝不把 `game_root` 设到游戏目录之外；事务服务仍会重新校验每个目标。

## 许可证与能力策略

- `bundlePolicy: bundled` 要求允许再分发的宽松许可证；自动下载必须固定哈希。
- `externalTool` Provider（GPL）可以从上游下载，但绝不打包进 NeuralBridge 工件或进程内链接。
- `doNotBundle` 条目仅元数据，不能自动安装。
- 用户自备工件需要显式本地文件与可选预期摘要。NVIDIA 专有运行时永不自动下载或修补。
- 没有真实适配器与获许可权重时，Provider 不得声明 `modelTraining` 或 `modelInference`。

## 测试 Provider

- 清单测试：针对内嵌目录校验，断言版本一致且资源哈希已固定。
- 适配器测试：创建含 fixture 文件的临时安装目录，断言健康结果、代理选择与 INI 生成。
- 部署测试：在临时游戏目录运行计划；apply/rollback 由事务测试覆盖。
- 当工具目录依赖 Provider 时添加 MCP 可用性测试；两个条件满足前，部署工具必须保持隐藏。
- 提交前运行 `cargo run -p xtask -- all`。

## 外部清单

数据目录中的 `providers/*.json` 可被发现与列出，但没有已编译适配器。`adapter_available=false` 且不可安装。这防止任意 JSON 获得可执行能力。未来的外部 Provider SDK 必须使用独立的沙箱进程模型与显式信任决策。
