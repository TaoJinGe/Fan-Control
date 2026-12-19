# 设置、后台线程、托盘、自启动与退出（已实现）

## 1. 设置文件

- 位置：`%APPDATA%\Fan-Control\settings.json`；若环境变量 `FAN_CONTROL_DATA_DIR` 非空则使用该目录（仅用于测试隔离）。`settings::data_dir()` / `SettingsStore::default_location()` 实现。
- `Settings { schema_version: 2, language: Option<Language>, auto_start: bool, silent_start: bool, theme: ThemeMode, show_trends: bool, curve: Vec<CurvePoint> }`，`#[serde(default)]`；未知/缺失字段使用默认。`ThemeMode::{Light（默认）, Dark}`；`show_trends` 默认 `true`（旧设置缺少该字段也开启）；`Language::{ZhCn, EnUs}`。
- `load()`：文件不存在→默认值无警告；JSON 无效/读取失败→默认值+warning，且**不覆盖原文件**；`sanitize()`：旧 schema 升级到 2；曲线经 `normalize_curve`，非法则回退 `default_curve()` 并给出 warning。
- `save()`：创建目录 → 写 `settings.json.tmp` → `write_all` + `sync_all` → `rename` 覆盖；rename 失败删除临时文件并返回错误。
- 测试：`settings::tests` 覆盖缺失默认（主题 Light、实时趋势开启）、保存/读取往返（含 `show_trends=false`）、损坏文件回退且不覆盖、非法曲线回退、语言代码大小写往返、自启动命令加引号、主题往返与旧文件无 theme 字段回退 Light（schema 升级）；新测试校验缺少 `show_trends` 的旧 JSON 默认开启、关闭状态可往返。

## 2. 语言

- 首次启动：`effective_language(settings.language)` = 设置中已保存语言 → 安装器写入 `HKCU\Software\Fan-Control\Language`（`zh-CN`/`en-US`）→ `GetUserDefaultUILanguage()`（2052 或语言子码 4 为中文，否则英文）。
- `App::new` 当 `settings.language.is_none()` 时把实际采用的语言写回内存 settings；用户保存任何设置后持久化。设置页“界面语言”切换调用 `App::set_language` 立即更新并保存。
- 安装器在每次安装（含升级）写 `Language` 值；若用户设置里已有 `language` 则以设置为准，从而升级保留用户选择。

## 3. 开机自启动与静默启动（两个独立设置）

- 注册表：`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，值名 `Fan-Control`，数据为带引号的 exe 绝对路径（`"D:\...\Fan-Control.exe"`），不含额外参数；不触碰其它 Run 值或 HKLM。
- `set_autostart(enabled, exe_path)`：启用 `create_subkey` + `set_value`；禁用 `delete_value`（值或键不存在视为成功）。`autostart_value()` 用于诊断。
- `App::set_auto_start`：先写注册表，成功才改 settings 并 `save_settings()`；保存失败恢复旧 settings 并回滚注册表（`set_autostart(previous)`），并设置 `settings_message` 错误。启动时若 `settings.auto_start` 为真，`App::new` 再写一次当前 exe 路径（升级/移动后仍指向当前程序）。
- `App::set_silent_start`：仅持久化 bool；失败回滚内存值。静默启动与自启动互相独立。`hidden = settings.silent_start || args.contains("--silent")`。
- `App::set_show_trends`：设置页“仪表盘显示 → 实时趋势”开关（默认开）；先改内存并 `save_settings()`，失败回滚并报错；保存成功发送 `Command::SetTrendsEnabled(enabled)`。关闭后 worker 立即清空并释放历史样本，后续 tick 不追加；监控页也不再创建趋势卡片。
- **转速模型文件**：`%APPDATA%\Fan-Control\fan_model.json`（schema 1，独立于 `settings.json`）；`FanModelStore` 原子写（`.tmp`→sync→rename），损坏/缺失回退空模型，`Command::ResetFanModel` 清空并重置稳定窗口；模型由 worker 在真机稳定观测后持久化（详见 `fan-speed-calibration.md`）。
- 实测（HASEE N960SC，2026-12-18）：真实点击开关打开后 `Run\Fan-Control = "D:\编程\Fan-Control\target\debug\Fan-Control.exe"`，settings.auto_start=true；再次关闭后 Run 值被删除、auto_start=false。`silent_start=true` 保存后普通启动：窗口 `visible=False`（EnumWindows + IsWindowVisible），进程存活，托盘图标出现；点击托盘图标窗口恢复可见（实测）。
- worker 轮询策略：窗口可见时 **0.5s**（`VISIBLE_POLL_INTERVAL`，真机/本地新调试构建验证快照与学习更新）；隐藏且阶段属于 `Owner::Firmware`（Auto/Protect）时 3s（`HIDDEN_POLL_INTERVAL`），隐藏软件控制时 1s（`POLL_INTERVAL`）；恢复显示时发送 `Command::Refresh` 立即刷新。旧版隐藏空闲 CPU 实测约 0.94% 单核（15s 采样，针对旧1s可见/3s隐藏策略的基线）；本次0.5s可见轮询未做完整CPU/内存复测。

## 4. 唯一控制线程 `src/worker.rs`

- `WorkerHandle::spawn(curve, trends_enabled)` 创建共享 `RuntimeSnapshot`（Arc<Mutex>）；线程 `fan-control-worker` 打开 Clevo 适配器（不可用时注入 `MonitorOnlyBackend`，保持安全状态机只读）、通用监控、NVML；设置初始曲线；启动即 `engine.tick` 完成安全初始化。`App::new` 传入 `settings.show_trends`，启动时即按设置决定是否记录趋势。`run_worker` 从 `FanModelStore` 加载既有 `fan_model` 并在 `RuntimeSnapshot` 中发布。
- 循环：`rx.recv_timeout(timeout)`；`Command::{Takeover, SetTargets, EnableCurve, SetCurve, SetTrendsEnabled, ResetFanModel, ReturnAuto, Recover, Refresh, Shutdown(reply)}`；超时→`tick(now)`；间隔按可见性/软件控制状态计算（可见0.5s/隐藏自动3s/隐藏软件1s）。每次有效 `tick` 先由 `RpmStabilityTracker` 判定每路4秒同档位/RPM容差稳态，再把平均 RPM 交给 `FanSpeedModel::learn_stable`（100%更新最高基线、否则更新档位锚点）；模型实质变化或重置后原子写 `fan_model.json`（失败在 `FAN_CONTROL_DEBUG` 下诊断输出，下一 tick 重试 dirty 状态）。
- 趋势历史：`history_sample_due` 保证即使0.5s刷新也只在每≥1秒追加一次 `Sample`；容量120点仍对应约120秒。`SetTrendsEnabled(false)` 通过 `apply_trends_enabled` 将历史替换为 `Vec::new()`（释放样本容量）并清空 `last_history_at`，关闭时 `push_history_sample` 不追加；重新开启后从下一个新鲜样本开始累积。`ResetFanModel` 清空模型并重置 `RpmStabilityTracker`，发送清理 `fan_model.json`。`Shutdown` 处理：`engine.shutdown(now)` → 发布快照 → 回复 `ShutdownReport`；**ok 才退出线程**，失败继续存活（`worker_alive=true`，重置 last_tick）以便用户重试恢复；UI 的 `WorkerHandle::shutdown()` 仅在 report.ok 时 join，否则返回失败并保持线程。
- `RuntimeSnapshot` 字段：started_at、safety：SafetySnapshot、identity、adapter_available、unavailable_reason、**fan_model：FanSpeedModel**、gpu_name、nvml_temp_c、generic_cpu_temp_c、memory、history（最多 120 个 `Sample{t, cpu_temp_c, gpu_temp_c, rpms}`）、action_error、worker_alive、tick_count。`snapshot()` 克隆返回给 UI；`apply_action` 成功清 action_error，失败写入消息。
- 温度来源优先级：有 Clevo 通道 → `channels[0]`/`channels[1]` 温度，不查 sysinfo/NVML；无通道 → sysinfo 通用 CPU 与 NVML GPU。历史只在 `trends_enabled` 且新鲜样本（有通道时 telemetry_ok；无通道时有任一通用温度）追加；关闭时快照 `history` 始终为空，监控页不绘制趋势图。其余硬件轮询/安全写入不因该开关改变。
- Panic 兜底：`run_worker` 内用 `catch_unwind(AssertUnwindSafe(...))` 包裹循环；若 worker 内部 panic，调用 `emergency_shutdown`（`engine.shutdown` 尽力恢复并发布快照/worker_alive=false）。`WorkerHandle::drop`：若线程仍在（UI 非正常销毁），发送 Shutdown 并等待最多 6s；仅 ok 才 join，否则分离线程。`App::on_exit` 在未 exiting 时再尝试 shutdown。
- 测试：`worker` 3 个确定性单测覆盖“关闭时不追加/开启后容量上限120”“关闭立即释放历史容量”“0.5s轮询常量与1Hz历史节流”；`fan_model` 5 个单测覆盖学习、预测、稳定器、原子存储与损坏回退；安全/设置逻辑由 engine/app/settings 单测覆盖。真实启动/自动模式界面呈现/降速学习/恢复通过本地构建截图与受控真机 Engine 程序验证（见 `fan-speed-calibration.md`）；新界面鼠标拖动未自动化。

## 5. 单实例 `src/single_instance.rs`

- `SingleInstance::acquire("Local\\Fan-Control.SingleInstance.1")` 调 `CreateMutexW`；`GetLastError()==ERROR_ALREADY_EXISTS` 时关闭句柄并返回 Err("Fan-Control 已在运行")。互斥体句柄在 `main` 整个 GUI 生命周期持有（`_instance`）。
- 第二实例：`run_gui` 在读取设置/创建 worker 之前失败→`MessageBoxW` 提示“Fan-Control 已在运行，请在系统托盘中找到并打开它”并退出 0；不触碰硬件/设置。`--probe`/`--write-test`/`--update-check` 不取单实例锁。
- 测试：同进程重复获取同名互斥体失败、释放后可再获取；进程级第二实例的 MessageBox 未自动点击验证（代码路径简单；未验证其显示结果）。

## 6. 退出与安全屏障

- 关闭窗口（WM_CLOSE / X）：`handle_close_request` 读取 `ctx.input(|i| i.viewport().close_requested())`；若 `allow_close` 为真放行；否则发 `CancelClose` 并 `attempt_exit`。**本软件的窗口关闭 = 安全退出**（恢复自动成功后才关闭）；最小化到托盘通过顶部“收起到托盘”按钮或托盘图标实现。
- 托盘“退出（恢复自动）”：`TraySignals.exit` → `attempt_exit`。
- 外部（安装器/卸载器）请求退出：应用启动时 `spawn_exit_event_watcher` 在后台线程等待命名事件 `Local\Fan-Control.RequestExit`（手动重置）；收到信号→`external_exit=true` + `ctx.request_repaint()` + `wake_hidden_window()`（因 winit 隐藏窗口无法被 request_repaint 唤醒）。`App::update` 检测标志→`attempt_exit`。实测：隐藏 release 进程收到该事件后 3s 内退出并恢复自动；静默升级/卸载运行中实例均成功。
- `attempt_exit`：调用 `worker.shutdown()`（阻塞等待最多 8s）。`report.ok==true` → `exiting=true, allow_close=true`，发送 `ViewportCommand::Close`；`false` → `shutdown_error=Some(message)`、`show_window`（若隐藏）并显示模态窗。模态窗提供“重试恢复固件自动”（`Command::Recover`）、“再次尝试退出”（`attempt_exit`）、“关闭提示”。只要恢复未确认，窗口保持打开（不退出）。
- 系统关机/注销：winit 产生的 close 请求会走 `attempt_exit`；若恢复失败则取消关闭并保留错误提示。未在真实 Windows 关机流程中自动验证。
- 实测：可见窗口 `CloseMainWindow()`（WM_CLOSE）→进程退出→`--probe` 正常；隐藏窗口直接 WM_CLOSE 未能触发 update（winit 行为），因此依赖安装器事件唤醒；托盘左键显示后用“收起到托盘”隐藏成功；托盘右键菜单/退出菜单项未通过真实鼠标右键验证（同一菜单事件处理代码，风险低）。

## 7. 启动与命令行（`src/main.rs`）

`--version/-V`、`--help/-h`、`--probe`、`--write-test`、`--update-check` 直接执行并退出，不取单实例、不创建 GUI、不读写用户设置。GUI 启动顺序：获取单实例互斥体→`SettingsStore::load()`→`effective_language`→`hidden=silent_start || --silent`→`hide_console_if_owned()`（双击启动时，若 `GetConsoleProcessList` 仅本进程则隐藏控制台；终端启动不隐藏）→`catch_unwind(eframe::run_native)`，`App::new` 内完成主题/字体/纹理/worker/托盘/退出事件监视/截图调试初始化。eframe 错误时 `MessageBoxW` 显示并返回 1；panic 时 `App` Drop→`WorkerHandle::drop` 尽力安全恢复。
