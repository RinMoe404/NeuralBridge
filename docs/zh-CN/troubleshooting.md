# 故障排查

<!-- doc-id: troubleshooting -->
> 语言：**简体中文** · [English](../en/troubleshooting.md)

先运行 `neuralbridge doctor --lang zh-CN` 与 `neuralbridge providers health`。JSON 错误带有稳定 code 与 details。

## 硬件检测失败

- `hardware_nvidia_smi_unavailable`：安装/更新 NVIDIA 驱动；确保 `nvidia-smi.exe` 位于 `System32` 或 `%ProgramFiles%\NVIDIA Corporation\NVSMI`。
- `nvidia-smi` 返回无 GPU：检查驱动、笔记本独显模式与虚拟机直通。
- 旧快照：升级后重新运行 `hw detect`；快照为增量字段，但 Provider 状态可能需要重装。
- 架构未知：兼容性保持 `unknown`；不要假设支持。

## 游戏索引问题

- `game index: invalid JSON`：通常是旧 schema。用 `neuralbridge games scan` 重扫；新 schema 容忍缺失的可选字段。
- 工具或基准被当成游戏：扫描器过滤已知 Steam 工具 ID；用 `games list`/`games show` 检查，仅添加真实游戏目标。基准标记为 `benchmark`，不可部署。
- 可执行文件错误：评分优先名称 token、`Binaries/Win64` 路径与大小，并排除 crash/update/import 助手。查看 `games show`；对特殊引擎布局用 `games add` 添加手动目标。
- 受保护游戏未检测：已知 app-id 表覆盖常见 VAC、EAC、BattlEye、Ricochet、ACE 与 EA AC 标题；未知反作弊仍属人工审查风险。部署要求非保护游戏，且永不强制。

## Provider 下载与安装

- GitHub 下载慢或中断：用 `config set sourceOverrides` 指向 `file://` 镜像；固定摘要仍会校验。绝不使用未核实镜像。
- `resource_hash_mismatch`：下载已隔离。检查镜像/资产版本；不要绕过哈希。
- `zip entry escapes` / `symlink` 错误：归档被拒绝；使用官方固定资产。
- 7z 解压失败：检查磁盘空间与归档完整性（大小 + 哈希）。
- `provider_health_failed`：运行 `providers health <id>`；缺少 `OptiScaler.dll` 或配置意味着重装。
- 清单漂移：内嵌清单已变化；用 `providers install <id> --reinstall` 重装。

## 部署拒绝

- `deploy_anticheat_blocked`：永久；选择离线、无保护游戏。
- `deploy_modification_disabled`：`neuralbridge config set allowGameModification true`。
- `deploy_game_running`：关闭游戏。NeuralBridge 不结束游戏进程。
- `deploy_unsafe_path`：目标逃逸游戏根目录或触及 Windows 拥有目录。使用正常游戏安装。
- 无空闲代理 / API 不受支持：计划列出冲突；用 `--proxy` 选择其他代理或换受支持 API 标题。
- 需要确认：CLI 传 `--yes`，MCP 传 `confirm=true`。

## 回滚冲突与恢复

- `transaction_rollback_conflict`：已部署文件被修改。不要覆盖用户修改；查看 `transactions show <id>`，手动恢复或接受当前状态。
- `transactions recover --dry-run` 列出被中断事务；`transactions recover` 回滚它们。
- 部署活动期间绝不要删除数据目录；备份与清单在那里。
- 如果 Steam 更新了游戏，部署状态可能报告修改/缺失文件；更新游戏前先回滚。

## 采集与性能问题

- PresentMon `access denied`：以管理员运行或加入 Performance Log Users。解析器仍可分析已有 CSV；OptiScaler 帧时间日志可按验证中的方式转换为 CSV。
- PresentMon 参数：使用 `--timed` 与 `--output_file`；不存在 `--csv`/`--capture_time`。
- 桌面采集 `invalid handle`：RDP/虚拟显示切换可能使句柄失效；重试或改为采集窗口。
- 找不到窗口：标题子串必须匹配窗口标题或应用名；用任务管理器检查。
- 画质比较尺寸不匹配：两张图片必须尺寸一致；工具不会静默缩放。

## GUI 与 MCP 问题

- Rust < 1.100.1 时 GUI 构建失败：GPUI Kit 宏需要已稳定 API；更新 stable 工具链。
- MCP 客户端看不到工具：服务仅 stdio；检查可执行文件路径与 `--data-dir`，并解析 stderr 启动错误。
- `tools/list` 缺少部署工具：在游戏索引存在且已安装具备部署能力的 Provider 前属预期。它们是动态的，不是故障。
- 未知工具或参数错误：JSON-RPC invalid-params；核对 `tools/list` 中的精确 Schema。
- 任务看似卡住：查看 `jobs status <id>` 与 `jobs/<id>.log`；取消是协作式的，worker 约 500 ms 内更新。
