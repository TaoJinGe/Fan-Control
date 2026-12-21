# 界面、品牌与国际化（已实现）

## 1. 技术栈与窗口

- `eframe 0.31.1` / `egui 0.31.1`，显式启用 `glow` 渲染与 `default_fonts`；`egui_plot 0.31.0` 用于趋势图与曲线预览。
- `src/main.rs`：`NativeOptions` 窗口 1180×820（最小 1024×700）、`centered: true`、`Renderer::Glow`、`vsync: true`、窗口图标 `brand::window_icon()`（由 SVG 生成的 256px RGBA）。标题固定 `Fan-Control`（安装器/退出事件通过它找到窗口）。
- 图标资源：`src/brand.rs` 嵌入唯一 `assets/logo.svg` 文本及由 `tools/icon-gen` 从该 SVG 生成的 `logo-32/64/256.rgba`、`logo-256.png`、`fan-control.ico`。主界面左上角用 64px 纹理、页脚用 32px、托盘用 32px RGBA、窗口图标用 256px RGBA、EXE/卸载器/快捷方式/安装程序图标用 ICO。**没有任何第二套图案源**；`icon-gen --check` 验证生成物与 SVG 当前内容一致。
- 构建脚本 `build.rs` 用 `winresource` 将 ICO 与 ProductName/FileDescription/版本写入 EXE 资源（`0.3.2.0`）。
- 中文字体：从 `C:\Windows\Fonts` 依次尝试 `msyh.ttc/msyh.ttf/simhei.ttf/Deng.ttf/simsun.ttc`，找不到时回退 `segoeui.ttf` 与 egui 默认字体；字体数据不随仓库分发（读取失败时中文可能显示缺字）。

## 2. 视图与布局

`src/app/mod.rs` 管理 `View::{Dashboard, Curve, Settings}`：

- 顶部栏：Logo + “Fan-Control / 风扇控制 · 硬件监控” + 状态 pill（高温保护/硬件自动/手动控制/温度曲线/故障回退）+ 导航（监控/温度曲线/设置）+ “收起到托盘”按钮。
- 底部状态栏：小号 Logo、`Fan-Control v0.3.2`、遥测状态点、适配器·机型、后台轮询/隐藏不重绘提示。
- 中央：通常由 `ScrollArea::vertical().auto_shrink([false,false])` 承载所选视图；**v0.3.2 起**，当 `View::Dashboard && !settings.show_trends && ui.available_height() >= 650px` 时直接调用 `dashboard::show`，不创建 `ScrollArea`（无右侧滚动条、无轻微上下滚动）；开启实时趋势、窗口高度不足650px、设置或曲线页仍走原可滚动区域。`DASHBOARD_NO_TRENDS_MIN_HEIGHT=650.0`，默认1180×820内部窗口的中央可用高度约665px。`warning_banner` 在滚动区外或直接页面上方显示启动时的设置/托盘警告；退出失败模态窗（`shutdown_modal`）置顶居中。

### 仪表盘（`src/app/dashboard.rs` + `charts.rs`）

- 三张概览卡：CPU 温度、GPU 温度（大字号，颜色随温度档位：<65 青、65–74 暖白/深琥珀、75–84 琥珀、≥85 红）、系统内存（自绘进度条）。
- 控制条：**仅两态模式按钮**（硬件自动 / 手动控制，选中态强调色填充）、“重试恢复固件自动”（仅 Fault 可恢复时）、右侧安全下限百分比；下方状态行显示 `action_error` → `last_error` → `notice`（错误红色）。温度曲线不再在控制条放同名按钮，统一从顶部导航“温度曲线”进入曲线页编辑/启用；Curve 生效时控制条以说明文字“当前：温度曲线（在顶部‘温度曲线’页调整）”提示。`Protect`（固件自动高温提示）下 `can_takeover` 为真，手动控制按钮可用。
- 高温提示/Fault 警示条：`protection_latched` 或 `Fault` 时显示。高温条只作提示，文案说明 85°C 触发、≤80°C 解除、不阻止切换手动控制或温度曲线，仍受安全下限与读回校验约束；不再按 `full_blast_confirmed` 显示“两路已满转/尚未确认全部满转”，也不宣称手动锁定。Fault 条显示真实错误。
- 温度卡片（2026-12-19 本地改动）：可见时 worker 0.5s 刷新，来源行标注 `EC · 1°C · 0.5s` 或 `通用 Windows 热区（0.5s）` / `NVIDIA NVML（只读 · 0.5s）`；仍显示整数 °C，不伪造小数精度。页脚写“可见时每 0.5 秒采样 · 隐藏时不重绘界面”。
- 风扇卡片：按通道等宽 `ui.columns(2)`（每行最多 2 张）；显示通道号、CPU/GPU 风扇名、通道温度、270° **实时 RPM 圆弧转速表**（中心当前实测 RPM 千位分组，如 `5,234`，小字 `RPM · 实时`；弧按实测 RPM/实测最高基线填充；未校准中心仍显示实时 RPM、空环与待校准提示，不在圆心显示百分比）、左侧独立数字 RPM、EC 实际占空比、每路独立滑块/提示。数字 RPM 下方显示“实测占最高 x% · 基线 n RPM”，未校准时提示“最高转速基线待校准：手动设为 100% 并保持约 4 秒”。模型来自 `%APPDATA%\Fan-Control\fan_model.json` 的 `FanSpeedModel`（见 `fan-speed-calibration.md`）。
- 仅 Manual 且 `can_adjust` 时滑块启用，范围 `floor..=100`。**v0.3.1 修复**：`slider_commit_due(changed, dragged, drag_stopped)` 为 `drag_stopped || (changed && !dragged)`；鼠标拖动中只更新本地预览，**释放帧即使 `changed=false` 也因 `drag_stopped=true` 发送 `SetTargets`**（v0.3.0 把发送包在 `changed` 内导致鼠标拖动不写硬件）；键盘/直接输入非拖动变化仍即时发送，空闲帧不发送。Auto 显示实际占空比并提示切换；Curve 显示曲线目标；Manual + `protection_latched` 时滑块仍启用并提示“高温提示不阻止手动调速”；Protect（固件自动）显示“点击手动控制可接管”提示，Fault 显示故障提示并禁用。
- **滑块数值框显示目标与预计 RPM**：`custom_formatter` 将当前值显示为 `{duty}% → ≈{预计 RPM} RPM`（整数千位分组，如 `≈5,250 RPM`；无模型时只显示 `{duty}%`）；`custom_parser` 解析 `%` 前的整数，点击编辑/键盘调整仍只改变占空比目标。拖动时本地 `manual_targets` 更新，数值框与下方预测行即时反映新目标；实际 RPM 另由 worker 实测更新。
  - **预测行**：`目标/占空比 x% → 预计 RPM · 最高占比%（依据：实测稳态点/插值估算/外推估算/粗估）`；无校准时提示需 100% 保持约4秒。预测是稳态估算，不表示立即达到；实际转速可能数秒渐变。
  - **滑块 100% 位置修复**：`slider_spec(floor, manual_enabled)` 在 `floor>=100` 时改用完整范围 `0..=100` 且禁用拖动，避免 egui `Slider` 在 `100..=100` 单点范围把手柄画在轨道中点；当前引擎高温提示下下限为 80%（≥75°C 档），范围 `80..=100`，100% 手柄位于最右端。仅 `floor<100` 且 Manual 可调时允许拖动，避免 100% 下限仅名义可调。
  - **手动目标基准重置**：`reconcile_manual_targets` 在非 Manual 阶段把 `manual_targets` 始终同步为当前实际占空比（按 `floor_percent` 钳制），首次进入 Manual 时再同步引擎确认的 `SafetySnapshot.targets`；Manual 期间不覆盖正在拖动的本地值。这样“手动→硬件自动→手动”从当前实际高速档（如 100%）起步，不恢复上一次调低的手动目标；重启仍不恢复手动目标。
- 只读卡片：无通道时显示原因与“不会写入未知硬件接口”。
- 趋势图（可关闭）：仅当 `settings.show_trends=true` 时在仪表盘底部创建 `charts::show` 区域；为 false 时**不调用图表绘制，也不读取/克隆历史样本**。开启时 `Plot::new("fc_trend_temperature")` 132px 高（CPU 青、GPU 琥珀，图例不重复）；`Plot::new("fc_trend_rpm")` 118px 高（每路一条线，颜色表 8 色）；两图横轴 0..max(60, 最新秒数) 向左保留最近 120 秒；0.5s 可见刷新下仍由 `history_sample_due` 限为每1秒采样一次，仅追加真实遥测有效/只读新鲜样本（Clevo 读取失败时不追加旧值）。图表底色/图例使用主题 `plot_bg/plot_faint`，`show_grid`、`allow_drag/zoom/scroll=false`。

### 温度曲线页（`src/app/curve_view.rs`）

左：egui_plot 曲线预览（20–95°C、0–100%；每 1°C 采样求值折线；节点圆点；当前最高温竖线 + 当前求值点；顶部“当前温度 → 曲线输出% → 实际目标%”）；右：`Grid` 节点表（序号、`DragValue` 温度 20–95°C / 百分比 0–100%、“×”删除，最少 2 个）；“＋ 添加节点”（在最大温度间隙中点插入，≤12 个）；“恢复默认”；“仅保存曲线”（保存 settings + `SetCurve`）；“启用温度曲线 / 更新并应用曲线”（`can_curve` 时可用，保存并 `EnableCurve`）。编辑后 `normalize_curve` 自动排序去重。错误/成功提示条使用主题 danger/good 背景。

### 设置页（`src/app/settings_page.rs`）

顺序：启动行为（开机自启动 / 静默启动自绘开关 + 说明）→ 界面语言（简体中文 / English）→ 外观主题（浅色·白天 / 深色·夜晚，当前选中高亮，说明默认亮色）→ **仪表盘显示**（“实时趋势”开关，默认开）→ 版本与更新 → 硬件与安全信息（含**转速校准状态**：每路最高 RPM/稳态点数、`fan_model.json` 路径、“重置转速校准”按钮）。每个切换/保存立即持久化 `settings.json`；`settings_message` 显示成功/失败。开机自启动写入注册表成功后再保存设置，保存失败回滚注册表；静默启动仅保存设置；“实时趋势”保存成功后发送 `Command::SetTrendsEnabled(enabled)`，失败回滚内存值并提示；关闭立即清空并释放 worker 历史容量，监控页不再显示趋势卡片，重新开启后从新的真实样本开始累积。“重置转速校准”发送 `Command::ResetFanModel`，清空模型与持久化文件并重置稳定窗口，提示重新以100%稳态学习（约4秒）。

### 版本与更新状态机（`src/app/update_ui.rs`）

`UpdateUi` 维护 `Idle/Checking/NoRelease/UpToDate{latest}/Available(CheckOutcome)/Downloading{outcome,received,total}/Verifying(outcome)/InstallerLaunched{version,signature}/Failed{message}`，后台线程通过 mpsc 发送 `CheckDone / Progress / Downloaded`；`poll()` 在 `App::update` 每帧调用。点击“检测更新”或“安装更新”后 `ctx.request_repaint()`；下载线程约每 120ms/256KiB 发送一次进度；Downloaded(Ok) 时 UI 线程调用 `launch_installer` 并经 ShellExecuteW runas 弹出安装向导。`InstallerLaunched` 明确显示签名状态（Valid 或 Unsigned 说明）。状态条显示版本号、更新说明（可滚动）、安装包文件名/大小、进度条与字节数。

## 3. 主题（默认亮色）

`src/app/theme.rs` 定义 `Palette` 两套语义色：`DARK` 与 `LIGHT`（默认）。`ACTIVE: Cell<Palette>` 线程局部保存当前调色板；所有界面只使用 `bg()/panel()/card()/border()/text()/muted()/faint()/accent()/accent_dark()/warn()/danger()/good()/nav_selected_bg()/control_bg()/danger_bg()/good_bg()/warn_bg()/toggle_off()/knob()/plot_bg()/plot_faint()/accent_text_on()`。

- 亮色（默认·白天）：`bg #F0F5F8` 浅蓝灰、`panel/card #FFFFFF`、`border #C8D9E2`、`text #102630`、`muted #4E6874`、`accent #0489A0`（白字对比）、`warn #B06806`、`danger #C43636`、`good #128256`、`control_bg #F0F7FA`、`nav_selected_bg #DEF4F8`、`danger_bg #FDEDED`、`good_bg #E7F7F1`、`warn_bg #FFF6E0`。
- 深色（夜晚）：原深海蓝设计（bg #070F15、card #0D1E27、accent #37D6EB 等）。
- `theme::install(ctx, mode)` 首次安装字体并应用主题；`theme::apply(ctx, mode)` 可运行时切换。为避免 eframe 系统主题影响，自定义 Visuals 同时写入 `set_visuals_of(Theme::Light)` 与 `set_visuals_of(Theme::Dark)`，并设置 `ThemePreference`；`strong()` 文本颜色依赖 `widgets.active.fg_stroke`，因此 active 前景固定为正文色，强调填充按钮（`action_button(primary)`、模式/语言/主题按钮）显式设置 `accent_text_on()`。
- 持久化：`settings.theme: ThemeMode`（`light`/`dark`，默认 `light`）；`Settings::default()` 与旧版 settings.json 缺失该字段时均回退 Light（schema v2）。`App::set_theme` 立即 `theme::apply` + `save_settings` + 重绘。
- Windows 设置页“外观主题”按钮：`浅色 · 白天`（默认选中）/`深色 · 夜晚`，切换即时生效并保存。

## 4. 托盘与后台

- `src/tray.rs`：`tray-icon 0.24.2`；`TrayIconEvent` 左键/双击→`show`；`MenuEvent` 菜单项 id `fan-control.show/settings/exit`；菜单文案中英双语（按启动时语言）。三个回调均设置 `TraySignals` 原子标志、调用 `ctx.request_repaint()`，并调用 `app::wake_hidden_window()`。
- **隐藏窗口唤醒**：winit 对隐藏窗口的 `request_redraw` 不产生 `RedrawRequested`（实测 `ctx.request_repaint()` 无法唤醒）。因此托盘/退出事件在请求重绘后调用 `wake_hidden_window()`：`FindWindowW(null, "Fan-Control")` → `ShowWindow(hwnd, SW_SHOWNOACTIVATE)`，让窗口短暂可见以触发一次 update；update 读取标志后显示界面或走安全退出屏障。正常托盘驻留不会主动显示窗口。
- **隐藏不渲染**：`App::update` 处理关闭请求/托盘信号/外部退出/更新轮询后，若 `!visible` 直接 return；不调用 `request_repaint_after`。可见时每 200ms 请求重绘以读取 worker 快照。静默启动时 `ViewportBuilder::with_visible(false)` 被 eframe 首帧后强制显示覆盖，故 `App::new` 首帧再发送 `ViewportCommand::Visible(false)`，实测窗口真正隐藏。
- 托盘/静默/退出/单实例细节见 `system.md`。

## 5. 国际化

`src/app/i18n.rs::t(lang, zh, en)` 对静态 UI 文案提供简体中文/English 两套；默认语言由 settings.language → 安装器写入的 `HKCU\Software\Fan-Control\Language` → 系统 UI 语言（2052 中文，其余英文）决定。设置页可切换并持久化。**已知边界**：引擎/硬件/更新错误等技术诊断文本保持中文，英文界面下仍可能出现中文诊断详情。

## 6. 本地视觉验收

- 使用应用内截图环境变量（仅开发测试）：`FAN_CONTROL_START_VIEW=dashboard|curve|settings`、`FAN_CONTROL_SCREENSHOT_PATH=<png>`、`FAN_CONTROL_SCREENSHOT_DELAY_MS`（可选 `KEEP_OPEN`）。`App::update` 到期发送 `ViewportCommand::Screenshot(UserData)`，在 `Event::Screenshot` 回调中把 `ColorImage` 编码为 PNG 保存；默认随后 `attempt_exit` 走安全退出（实测可退出并恢复自动）。不依赖前台窗口/屏幕捕获，避免干扰用户。
- 已生成并检查：`docs/images/dashboard-light.png`、`dashboard-dark.png`、`curve-light.png`、`settings-light.png`、`settings-dark.png`（亮色默认与深色持久化加载均验证；中文/English 切换早期通过真实点击验证并保存 `language=en-US`，随后回切中文）。安装向导截图见 `update-installer.md`。
- **2026-12-21 v0.3.2 构建内部截图**：`docs/images/dashboard-calibration-light.png`（v0.3.2 release 构建，隔离复制用户真实设置与模型副本，`show_trends=false`，自动模式，0.5s采样，设备88/95°C，5259/5529 RPM；显示 EC 1°C·0.5s、圆心 `5,259` / `5,529` 实时 RPM、实测占最高100.0%/99.6%、基线5261/5549 RPM、滑块框 `100% → ≈5,261 RPM` / `≈5,549 RPM`、页脚v0.3.2；**右边缘无滚动条、首屏到页脚完整显示**）。同尺寸开启趋势的对照 `docs/images/dashboard-trends-on-light.png`（设备87/95°C，5259/5543 RPM，圆表/卡片同上，趋势图在其下方，策略仍可滚动）。v0.3.1 的鼠标拖动修复由真实 egui 指针按下/移动/释放回归测试与既有真机 Engine 写入验证覆盖（见 `fan-speed-calibration.md`、`todo/completed/009`）；静态截图未代替真实鼠标滚轮或窗口缩放验收。旧 `dashboard-light.png` 等保留为历史截图，v0.3.2 主截图已替代v0.3.1时的圆表截图。
