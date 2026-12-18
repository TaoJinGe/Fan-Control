# 代码详细索引 — `src/`

覆盖 `src/` 顶层的库入口、二进制入口与跨模块服务；子目录见各自索引。所有生产源码文件均不超过 500 行（大文件按职责拆分；见 005 验收记录）。

- `src/main.rs` — 进程入口：CLI 分派（--version/--help/--probe/--write-test/--update-check）、单实例互斥体、设置加载/语言/静默判断、隐藏自有控制台、eframe NativeOptions（Glow/居中/图标）、panic 兜底。高影响：进程生命周期、单实例、窗口创建。关联 FLOW_ID：SYS_SINGLE_007、HW_PROBE_001、UPD_CHECK_001。
- `src/lib.rs` — 库模块聚合（app、brand、cli、hardware、safety、settings、single_instance、tray、update、worker）；供二进制与测试复用。
- `src/cli.rs` — 命令行输出：`version_line`、`help_text`、`probe()`（只读真机探测）、`write_test()`（仅 100% 写入 + 读回 + 0x69 恢复）、`update_check()`（真实 GitHub Releases 查询）。关联 FLOW_ID：HW_PROBE_001、HW_WRITE_004、HW_AUTO_RESTORE_005、UPD_CHECK_001。
- `src/brand.rs` — 唯一 `assets/logo.svg` 与生成 RGBA/ICO 的嵌入引用；`window_icon()`、`tray_icon()`、Logo 纹理加载；单元测试校验生成资源尺寸与 ICO 头。影响 UI 品牌、托盘、窗口/EXE 图标。
- `src/settings.rs` — Settings schema v2（language/auto_start/silent_start/theme/curve）、ThemeMode/Language、原子 `SettingsStore` 读写、`effective_language`、`set_autostart`/`autostart_value`、注册表只读；8 个单元测试。关联 FLOW_ID：UI_SETTINGS_003、SYS_AUTOSTART_010、SAFE_CURVE_004。高影响：持久化、注册表、主题/语言。
- `src/single_instance.rs` — `CreateMutexW` 命名互斥体 `Local\Fan-Control.SingleInstance.1`；单元测试。关联 FLOW_ID：SYS_SINGLE_007。
- `src/tray.rs` — tray-icon 托盘图标、菜单项、左键/菜单回调；`TraySignals` 原子标志；触发 `wake_hidden_window`；中英菜单文案。关联 FLOW_ID：UI_TRAY_004、UI_CLOSE_005、SYS_EXIT_EVENT_008。
- `src/worker.rs` — 唯一控制线程：命令通道、RuntimeSnapshot、历史采样（120 点）、GenericMonitor/NVML 条件轮询、隐藏 3 秒自适应轮询、退出/刷新命令、panic 与 Drop 安全兜底。高影响：硬件访问串行化、后台 CPU、退出安全。关联 FLOW_ID：SYS_WORKER_011、HW_TELEMETRY_003、SAFE_START_001、SAFE_SHUTDOWN_008。
- `src/app/` — 界面层，详见 `docs/code-map/src/app/INDEX.md`。
- `src/hardware/` — 硬件层，详见 `docs/code-map/src/hardware/INDEX.md`。
- `src/safety/` — 安全状态机与测试，详见 `docs/code-map/src/safety/INDEX.md`。
- `src/update/` — 更新模块与测试，详见 `docs/code-map/src/update/INDEX.md`。
