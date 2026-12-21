# 功能地图 — desktop（界面、设置与系统集成）

FLOW_ID：UI_DASH_001
功能名称：仪表盘、精准采样、转速自校准与实时趋势显示
入口：主窗口默认“监控”页；托盘显示/切回监控
触发点：`App::update`（可见时 200ms 读取快照请求重绘）→ `dashboard::show`；worker 可见0.5s刷新快照；`settings.show_trends` 为真时才调用 `charts::show`
客户端文件：`src/app/dashboard.rs`、`src/app/charts.rs`、`src/app/mod.rs`、`src/worker.rs`
客户端函数或事件：`App::update`、`content_needs_scroll_area`、`dashboard::show`、`hero_row`、`control_bar`、`fan_cards`、`fan_card`、`slider_spec`、`slider_commit_due`、`format_slider_target`、`parse_slider_target`、`format_rpm`、`draw_gauge`、`basis_label`、`charts::show`、`reconcile_manual_targets`、`Command::SetTargets/Takeover/ReturnAuto`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：只读 `RuntimeSnapshot`（safety/channels/fan_model/history/memory/gpu）；滑块预览写内存 `App.manual_targets`（非 Manual 阶段重置为当前实际占空比并按 floor 钳制）；关闭趋势时 worker 不追加 history 并释放容量；不直接写硬件/模型文件
状态变化：显示0.5s刷新的温度（EC 1°C整数）与 RPM/占空比、实测占最高%、预计稳态 RPM/依据；圆形仪表为**实时 RPM 转速表**；滑块释放帧即使changed=false也发送SetTargets，拖动中仅预览不写；趋势仍1Hz开启时追加120点，关闭不绘制不读取历史。**v0.3.2布局**：Dashboard且关闭趋势且中央可用高度≥650px→不创建纵向ScrollArea（无右侧滚动条/轻微上下滚动）；开启趋势、高度<650px、Settings/Curve→原ScrollArea可滚动；自动学习由 worker/UI_RPM_013完成
关联功能：HW_TELEMETRY_003、UI_CURVE_002、UI_RPM_013、SAFE_TAKEOVER_002、SAFE_ADJUST_003
风险等级：中（展示真实性与控制入口）
验证方式：`docs/images/dashboard-calibration-light.png`为v0.3.2 release构建（隔离用户真实设置/模型副本、关闭趋势、自动模式默认尺寸：88/95°C、圆心实时RPM5,259/5,529、基线5261/5549、实际占最高100.0%/99.6%、滑块`≈5,261/5,549 RPM`、页脚v0.3.2；**右边缘无滚动条、首屏到页脚完整显示**）；`docs/images/dashboard-trends-on-light.png`为同尺寸开启趋势对照（趋势图在折叠下方，走原ScrollArea）。App 7单测（含真实egui指针释放与无趋势滚动策略）；静态截图未代替真实鼠标滚轮/窗口缩放。worker历史/1Hz与真机Engine 80%写入/学习/恢复见UI_RPM_013。
状态：v0.3.2发布（2026-12-21）；关闭趋势首页不创建ScrollArea/开启趋势仍可滚动修复、88单测与双截图通过；真实鼠标滚轮/缩放体验由用户确认。

FLOW_ID：UI_CURVE_002
功能名称：曲线编辑与保存/启用
入口：顶部导航“温度曲线”页（控制条不再放同名模式按钮）
触发点：`curve_view::show`、DragValue 改变、添加/删除/恢复默认、仅保存/启用并应用
客户端文件：`src/app/curve_view.rs`、`src/app/mod.rs`、`src/settings.rs`
客户端函数或事件：`curve_view::show`、`normalize_curve`、`App::save_settings`、`Command::{SetCurve, EnableCurve}`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：`settings.curve` 写入 settings.json；曲线点内存编辑；EnableCurve 通过 worker 写入风扇（受安全约束）
状态变化：编辑即时在内存/预览更新；保存持久化；启用/更新改变 phase→Curve（高温提示期间仍可启用，按档位下限钳制）；故障/只读返回错误
关联功能：SAFE_CURVE_004、UI_SETTINGS_003、HW_WRITE_004
风险等级：中（曲线编辑数据影响控制目标）
验证方式：旧版亮色主题截图 `docs/images/curve-light.png`（6 节点、预览、当前 90°C→100%、按钮状态正确）；状态机 `curve_enable_is_allowed_during_protection_with_floor` 验证高温可启用且仅按 80% 下限；曲线单测覆盖验证/求值/归一化；**新版界面与真机启用未复测**
状态：已实现，已单测验证；新版真机未启用曲线

FLOW_ID：UI_SETTINGS_003
功能名称：设置读取/保存与界面（启动行为、语言、主题、实时趋势、转速校准重置、更新、硬件信息）
入口：顶部“设置”页；`App::new` 启动加载
触发点：`settings_page::show`、`App::{set_auto_start,set_silent_start,set_language,set_show_trends,save_settings}`
客户端文件：`src/app/settings_page.rs`、`src/settings.rs`、`src/app/mod.rs`
客户端函数或事件：`SettingsStore::{load,save}`、`Settings::sanitize`、`effective_language`、`set_autostart`、`Command::ResetFanModel`、`FanModelStore`（模型文件由`UI_RPM_013`展示/重置）
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：`%APPDATA%\Fan-Control\settings.json`（schema v2，language/auto_start/silent_start/theme/show_trends/curve）；独立 `fan_model.json`（重置时清空）与模型路径显示；HKCU Run 值；注册表安装器语言读取
状态变化：开关/选择即时修改内存→保存成功才生效（失败回滚）；实时趋势保存成功后发送 `Command::SetTrendsEnabled`；重置按钮发送 `Command::ResetFanModel` 并提示100%保持约4s；损坏设置回退默认且不覆盖；旧 schema 升级
关联功能：SYS_AUTOSTART_010、UI_THEME_012、UI_CURVE_002、UPD_CHECK_001
风险等级：中（持久化与注册表）
验证方式：settings 单测覆盖往返/旧文件兼容（含 `trend_visibility_round_trips_and_defaults_to_on`）；旧版真机验证自启动/静默/语言/亮暗设置；新项目模型重置命令/设置页校准状态逻辑已编译接入，**新增设置控件/重置按钮未鼠标点击/截图**；worker 逻辑单测覆盖
状态：已实现，旧核心设置真机验证；新增趋势开关/校准状态与重置界面未鼠标复测

FLOW_ID：UI_TRAY_004
功能名称：系统托盘、隐藏到托盘与静默启动
入口：托盘图标左键/右键；顶部“收起到托盘”按钮；`silent_start=true` 或 `--silent` 启动
触发点：`tray::create` 回调、`TraySignals`、`App::{show_window,hide_to_tray}`、`App::new` 隐藏首帧
客户端文件：`src/tray.rs`、`src/app/mod.rs`、`src/main.rs`、`src/worker.rs`
客户端函数或事件：`TrayIconEvent`、`MenuEvent`、`wake_hidden_window`、`ViewportCommand::Visible`、`window_icon/tray_icon`（brand）
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：只读品牌 32px RGBA 生成托盘图标；写内存 visible 标志与 worker visibility（隐藏降频）；无持久化（除 silent_start 设置）
状态变化：隐藏→`visible=false`、停止重绘、worker 3s 轮询；托盘左键→窗口显示、`Command::Refresh`；右键菜单 show/settings/exit
关联功能：UI_CLOSE_005、SYS_WORKER_011、UI_SETTINGS_003、SYS_EXIT_EVENT_008
风险等级：中（后台驻留与不可见状态）
验证方式：真机托盘图标截图（32px 品牌图标）；真实左键点击→窗口 visible=True 并渲染；真实点击“收起到托盘”→窗口 visible=False 进程存活；静默启动→窗口 visible=False、进程存活、CPU 约 0.94%（15s）；**右键菜单弹出未用真实右键自动化验证**
状态：已实现，已真机验证（左键/隐藏/静默）；右键菜单项未实测

FLOW_ID：UI_CLOSE_005
功能名称：关闭窗口/托盘退出/外部请求的安全退出屏障
入口：窗口关闭按钮（WM_CLOSE/close_requested）、托盘菜单退出（TraySignals.exit）、外部退出命名事件
触发点：`App::handle_close_request`、`App::attempt_exit`、`App::update` 外部标志、`shutdown_modal`
客户端文件：`src/app/mod.rs`、`src/worker.rs`
客户端函数或事件：`handle_close_request`、`attempt_exit`、`WorkerHandle::shutdown`、`shutdown_modal`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：阻塞等待 `ShutdownReport`；成功→`allow_close=true` 并 `ViewportCommand::Close`；失败→`shutdown_error`，窗口保持/显示
状态变化：请求退出→worker 恢复自动/读回→成功关闭；失败保持进程与故障态并给模态（重试恢复/再次退出/关闭提示）；关闭时 `CancelClose`
关联功能：SAFE_SHUTDOWN_008、HW_AUTO_RESTORE_005、UI_TRAY_004、SYS_EXIT_EVENT_008
风险等级：高（防止绕过恢复确认）
验证方式：真机可见窗口 `CloseMainWindow()`（WM_CLOSE）→进程退出、--probe 正常；真实关闭后重启正常；退出失败路径由安全单测覆盖（未真机复现）；模态按钮未真机点击
状态：已实现，已真机验证（成功路径）

FLOW_ID：SYS_SINGLE_007
功能名称：单实例互斥体
入口：第二个 `Fan-Control.exe` 启动
触发点：`SingleInstance::acquire("Local\\Fan-Control.SingleInstance.1")`
客户端文件：`src/single_instance.rs`、`src/main.rs`
客户端函数或事件：`CreateMutexW`、`GetLastError()==ERROR_ALREADY_EXISTS`、`MessageBoxW` 提示
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：无持久化；第二实例不读设置、不创建 worker、不访问硬件
状态变化：首实例持锁→第二实例 MessageBox 并退出 0；首实例退出释放
关联功能：SYS_WORKER_011、UI_TRAY_004
风险等级：中（防止并发硬件控制）
验证方式：单测同进程重复获取失败/释放后再获取；真机第二实例未通过真实双击验证（逻辑简单；单测覆盖 mutex）
状态：已实现，已单测验证；第二实例提示未真机交互验证

FLOW_ID：SYS_EXIT_EVENT_008
功能名称：安装器/卸载器请求安全退出（命名事件 + 隐藏唤醒）
入口：NSIS `CloseRunningApp` / `un.CloseRunningApp` 设置 `Local\Fan-Control.RequestExit`
触发点：`spawn_exit_event_watcher` 的 `WaitForSingleObject` 返回 0 → `external_exit=true`、`ctx.request_repaint()`、`wake_hidden_window()`
客户端文件：`src/app/mod.rs`、`installer/Fan-Control.nsi`
客户端函数或事件：`spawn_exit_event_watcher`、`wake_hidden_window`（FindWindowW + ShowWindow SW_SHOWNOACTIVATE）、`attempt_exit`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：无文件；命名事件内核对象；唤醒隐藏窗口进入 update
状态变化：事件信号→UI 醒来→attempt_exit→worker 恢复自动并读回→Close；应用不在运行则 NSIS FindWindow 直接通过
关联功能：UI_CLOSE_005、SAFE_SHUTDOWN_008、INST_UPGRADE_002、INST_UNINSTALL_003
风险等级：高（升级前必须安全退出，不能强杀）
验证方式：真机调试日志确认 watcher Wait 返回 0→“update saw external exit flag”→shutdown ok→进程退出；真机静默隐藏进程收到信号 3s 内退出；运行中静默升级 2.1s 完成并保留设置；运行中卸载成功；可见窗口 WM_CLOSE 也能退出
状态：已实现，已真机验证

FLOW_ID：SYS_AUTOSTART_010
功能名称：开机自启动（当前用户 HKCU Run）
入口：设置页“开机自启动”开关
触发点：`App::set_auto_start(enabled)` → `settings::set_autostart(enabled, exe_path)`
客户端文件：`src/settings.rs`、`src/app/mod.rs`、`src/app/settings_page.rs`、`src/main.rs`
客户端函数或事件：`set_autostart`、`autostart_command`、`autostart_value`；`App::new` 启用了设置时同步当前 exe 路径
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 值 `Fan-Control` = `"<exe绝对路径>"`（带引号无参数）；settings.auto_start
状态变化：开启→写 Run 后保存；禁用→删除 Run 值后保存；保存失败回滚注册表；不触碰其他 Run 项
关联功能：UI_SETTINGS_003、SYS_WORKER_011
风险等级：中（系统启动项）
验证方式：真实点击开关：Run 值出现为 debug exe 路径、settings.auto_start=true；再次点击 Run 值消失、auto_start=false；settings 单测（命令加引号）；**未在真实注销/重启后验证自动启动**
状态：已实现，注册表读写真机验证；实际重启自启动未验证

FLOW_ID：SYS_WORKER_011
功能名称：唯一后台控制线程与共享快照
入口：`WorkerHandle::spawn(settings.curve, settings.show_trends)`（`App::new`）
触发点：线程 `fan-control-worker` 循环：`recv_timeout` 命令/超时 tick；`publish` 更新共享 `RuntimeSnapshot`；`Shutdown` 退出；`run_worker` 加载 `FanModelStore`
客户端文件：`src/worker.rs`、`src/main.rs`、`src/app/mod.rs`
客户端函数或事件：`WorkerHandle::{spawn,snapshot,send,set_visible,shutdown}`、`run_worker`、`worker_loop`、`WorkerLoop::{tick,handle_command,poll_interval}`、`push_history_sample`、`history_sample_due`、`apply_trends_enabled`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：内存 `RuntimeSnapshot`（最多120 Sample、`fan_model`、action_error）；`fan_model.json` 在模型实质变化/重置时原子保存；线程生命周期
状态变化：启动即tick/初始化；可见0.5s、隐藏固件自动3s、隐藏软件1s；有效tick经 `RpmStabilityTracker` 4秒稳定后更新模型；趋势每1秒采样；`ResetFanModel` 清空；Shutdown ok退出否则继续存活待重试
关联功能：SAFE_START_001、UI_DASH_001、UI_RPM_013、UI_TRAY_004、UI_CLOSE_005
风险等级：中（并发与生命周期）
验证方式：真机GUI旧版0.94%后台基线；新调试构建可见运行/内部截图与模型文件落盘；worker 3个历史/节流单测；受控真机程序验证80%写入稳态学习/恢复自动；事件退出/升级/卸载旧版实测；**0.5s可见轮询CPU/内存占用未重新测量**；panic兜底未真机注入
状态：已实现；快照/学习/保存经新构建与真机程序验证；性能回归未全量测量

FLOW_ID：UI_RPM_013
功能名称：风扇最高RPM基线、实测占比与档位→稳态RPM自校准预测
入口：worker每次有效tick学习；仪表盘每路卡片显示/滑块预测；设置→硬件与安全校准状态与重置
触发点：`WorkerLoop::tick` → `RpmStabilityTracker::observe` → `FanSpeedModel::learn_stable` → `FanModelStore::save`；`dashboard::fan_card` → `prediction_at`/`speed_percent`；`Command::ResetFanModel`
客户端文件：`src/fan_model.rs`、`src/worker.rs`、`src/app/dashboard.rs`、`src/app/settings_page.rs`、`src/safety/engine.rs`
客户端函数或事件：`RpmStabilityTracker::observe`、`FanSpeedModel::{learn_stable,sanitize}`、`ChannelFanModel::{prediction_at,speed_percent}`、`FanModelStore::{load,save,clear}`、`format_slider_target`、`parse_slider_target`、`format_rpm`、`draw_gauge`、`slider_commit_due`、`basis_label`
API/服务端入口：不适用（仅厂商DCHU本地读取）
服务端核心文件：不适用
数据影响：新增 `%APPDATA%\Fan-Control\fan_model.json`（schema1，内存快照`fan_model`）保存每路`max_rpm: Option<u32>`、`anchors: Vec<{duty_percent 1..=99,rpm}>`；不改 settings schema/注册表/网络；不新增硬件写命令
状态变化：同占空比且RPM在容差内持续4秒→稳态平均；100%只增最高基线、其他档位写锚点；`prediction_at` 依已知点返回 Measured/Interpolated/Extrapolated/Proportional 或 None；未校准无百分比；`ResetFanModel` 清空并重学；模型损坏回退空且不覆盖原损坏文件
关联功能：SYS_WORKER_011、UI_DASH_001、UI_SETTINGS_003、SAFE_TAKEOVER_002、SAFE_ADJUST_003、SAFE_RETURN_007
风险等级：中（转速估算可信度、持久化；不改变安全写入门禁/下限/读回）
验证方式：`fan_model` 5个单测、worker 3个、app 7个（含滑块释放提交/真实egui指针拖动回归/无趋势首页滚动策略）、safety/high_temp 2个延迟读回测试；真机受控CPU80%短测基线约5246、80%稳态锚点4344 RPM、恢复自动后probe两路100%；用户v0.3.0实际使用已学习多档位（CPU30/97%、GPU20/87/91/93/95/97%）并保存；v0.3.2 release截图见`dashboard-calibration-light.png`（88/95°C、圆心5,259/5,529实时RPM、基线5261/5549、关闭趋势无滚动条）与`dashboard-trends-on-light.png`（开启趋势对照）；真实鼠标拖动/滚轮最终效果由用户确认；未做长期压力/多机误差统计。
状态：v0.3.2发布（2026-12-21；v0.3.1/0.3.0为前序）；算法/持久化/延迟读回单测与真机学习、新自动模式截图通过，非厂商额定值/非误差保证。

FLOW_ID：UI_THEME_012
功能名称：明暗主题切换与持久化（默认亮色/白天）
入口：设置页“外观主题”按钮（浅色·白天 / 深色·夜晚）；启动加载 settings.theme
触发点：`App::set_theme(ctx, mode)` → `theme::apply` + `save_settings`；`App::new` → `theme::install(ctx, settings.theme)`
客户端文件：`src/app/theme.rs`、`src/app/settings_page.rs`、`src/app/mod.rs`、`src/settings.rs`
客户端函数或事件：`ThemeMode::{Light,Dark}`、`theme::{install,apply,set_mode,palette}`、`App::set_theme`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：`settings.theme` 持久化为 `light`/`dark`；内存 `Palette`/Visuals 切换；无硬件写
状态变化：默认/旧设置无 theme → Light；切换立即改变全部语义色（Light/Dark 两套 Visuals 槽位同时写入避免 eframe 系统主题覆盖）；保存失败不阻止界面切换但记录 message
关联功能：UI_SETTINGS_003、UI_DASH_001、UI_CURVE_002
风险等级：低（视觉/持久化）
验证方式：settings 单测（默认 Light、往返 Dark、旧文件缺 theme 回退 Light、schema 升级）；以 `theme:"light"`（默认）与 `theme:"dark"` 两份 settings 启动 release，应用内截图 `dashboard-light/dark.png`、`settings-light/dark.png`、`curve-light.png` 全部检查；真实点击主题按钮未用鼠标自动化复测（与语言按钮同一 `set_language/set_theme` 模式；apply 调用路径编译/单测+持久化加载验证）
状态：已实现，亮/暗渲染与持久化加载已验证；按钮真实点击未复测
