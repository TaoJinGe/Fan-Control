# 代码详细索引 — `src/app/`（egui 界面）

覆盖全部界面文件。UI 线程只读 `RuntimeSnapshot` 并发送 `Command`；不直接访问硬件。主题全部经 `theme.rs` 的语义色访问器，默认亮色（白天）。

- `src/app/mod.rs` — `App` 状态、`View`、eframe 启动/`impl eframe::App::update`、头部/底部栏、关闭请求→`attempt_exit` 屏障、托盘信号、外部退出事件监视、退出失败模态窗、warning banner、更新轮询、应用内截图调试环境变量、`theme.rs/i18n.rs` 装配。高影响：窗口生命周期、安全退出、托盘唤醒。关联 FLOW_ID：UI_DASH_001、UI_CLOSE_005、UI_TRAY_004、SYS_EXIT_EVENT_008。
- `src/app/theme.rs` — `Palette` 亮/暗两套调色板（默认 LIGHT）、线程局部 ACTIVE、20+ 语义色访问器、字体安装（系统 msyh 优先）、Visuals 同时写入 Light/Dark 主题槽位、`apply`/`install`、卡片/内嵌 Frame、自绘开关、温度配色、pill、`action_button`。影响全部视觉；主题选择即时生效。
- `src/app/i18n.rs` — `t(lang, zh, en)` 静态双语文案取词；动态技术诊断仍为中文。
- `src/app/dashboard.rs` — 概览温度/内存卡、控制模式栏与状态行、高温/故障警示条、只读提示卡、每路风扇卡片（自绘圆弧仪表 + 独立滑块 + 下限/提示）、`SendTargets/Takeover/EnableCurve/ReturnAuto/Recover` 交互；关联 FLOW_ID：UI_DASH_001、SAFE_TAKEOVER_002、SAFE_ADJUST_003、SAFE_CURVE_004、SAFE_PROTECT_005、SAFE_RETURN_007。
- `src/app/charts.rs` — egui_plot 最近 120 秒温度（CPU/GPU）与每路 RPM 趋势；深/浅主题网格与图例；`show_background` 等交互禁用；只追加新鲜样本。关联 FLOW_ID：UI_DASH_001。
- `src/app/curve_view.rs` — egui_plot 曲线预览（当前最高温/求值点）、节点 `DragValue` 表、增删节点/恢复默认/规范化、仅保存（SetCurve+settings）、启用/更新曲线（EnableCurve+settings），按钮可用性依赖 `can_curve`。关联 FLOW_ID：UI_CURVE_002、SAFE_CURVE_004。
- `src/app/settings_page.rs` — 启动行为开关（自启动/静默）、界面语言切换、外观主题（浅色·白天/深色·夜晚）、版本与更新区（检测更新、更新说明、安装更新按钮、下载进度条、失败重试、签名说明）、硬件与安全信息（身份、门禁原因、设置路径）；调用 `App::set_auto_start/set_silent_start/set_language/set_theme`。关联 FLOW_ID：UI_SETTINGS_003、SYS_AUTOSTART_010、UPD_CHECK_001、UPD_DOWNLOAD_002、UPD_INSTALL_003、UI_THEME_012。
- `src/app/update_ui.rs` — `UpdateUi`/`UpdateState`/`UpdateEvent`：后台检测线程、下载进度节流、Downloaded(Ok)→UI 线程调用 `launch_installer`→InstallerLaunched/Failed；`can_install`、`last_outcome` 供重试。关联 FLOW_ID：UPD_CHECK_001、UPD_DOWNLOAD_002、UPD_INSTALL_003。
