# 技术设计总览：Fan-Control v0.3.1

## 1. 技术栈（实际版本见 Cargo.toml / Cargo.lock）

| 领域 | 选型 |
| --- | --- |
| 语言/工具链 | Rust stable x86_64-pc-windows-msvc（rust-version 1.85；本机 1.100.1） |
| GUI/渲染 | eframe 0.31.1 + egui 0.31.1（`glow` 渲染，非浏览器内核）；egui_plot 0.31.0 |
| Windows 系统 | windows-sys 0.59.0（DLL、线程、窗口消息、控制台、WinVerifyTrust）、winreg 0.52.0 |
| 托盘 | tray-icon 0.24.2（+ muda 菜单） |
| 网络/更新 | ureq 2.12.1（rustls `tls` + `json`）、sha2 0.10.8、serde/serde_json |
| 只读监控 | sysinfo 0.33.1（`system`+`component`）、NVML DLL 直接调用 |
| 资源/截图 | png 0.17.14；品牌生成工具独立：resvg 0.45.1 + tiny-skia 0.11.4 + png |
| 安装器 | NSIS 3.13（MUI2、nsDialogs、FileFunc、LogicLib、System 插件）；脚本 `installer/Fan-Control.nsi` |

不使用 Electron、Tauri、Wails、WebView2 或其他浏览器内核界面方案。

## 2. 进程与线程模型

```text
main 线程
 ├─ CLI 分派（--version/--help/--probe/--write-test/--update-check），不取锁不建界面
 ├─ 单实例命名互斥体 Local\Fan-Control.SingleInstance.1
 ├─ SettingsStore::load → effective_language → hidden = silent_start || --silent
 └─ eframe/winit 事件循环（唯一 UI 线程）
      ├─ App::update：处理 close_requested、托盘信号、外部退出事件、更新事件
      ├─ 可见时渲染并每 200ms 请求重绘；隐藏时直接 return（零 UI 渲染/重绘）
      ├─ 设置页后台线程：检测更新 / 下载校验（mpsc 回传进度与结果）
      └─ 退出事件监视线程：等待 Local\Fan-Control.RequestExit → 唤醒并安全退出

worker 线程（fan-control-worker，唯一硬件控制线程）
 ├─ Engine（src/safety）：Auto / Manual / Curve / Protect / Fault 状态机
 │    └─ FanBackend：ClevoDchuBackend（真实） / MonitorOnlyBackend（无适配器只读）
 ├─ GenericMonitor（sysinfo，仅无 Clevo 通道时每秒使用）
 ├─ NvmlMonitor（仅作 GPU 温度回退；有 Clevo 通道时不每秒读取）
 └─ 每 1 秒 tick（隐藏且非软件控制时 3 秒）；命令经 mpsc 串行执行；共享 RuntimeSnapshot

托盘线程（tray-icon 隐藏窗口）：左键 show；右键菜单 show/settings/exit → 原子标志 + request_repaint + wake_hidden_window
```

**单线程所有权**：所有硬件读写、恢复自动与安全转换只发生在 worker 线程；UI 只读取共享快照、发送命令。`Shutdown(reply_channel)` 同步等待安全报告，ok 才退出窗口；失败 worker 继续存活以允许 `Recover` 重试。

**隐藏与唤醒**：窗口隐藏时 `App::update` 不渲染、不安排重绘；worker 在隐藏且 `Owner != Software` 时把轮询间隔降到 3 秒（手动/曲线保持 1 秒）。winit 对隐藏窗口的 `request_redraw` 不产生 RedrawRequested（已实测 `ctx.request_repaint` 无法唤醒），所以托盘/退出事件调用 `app::wake_hidden_window()`（FindWindowW + ShowWindow(SW_SHOWNOACTIVATE)）触发一次 update；`show_window` 同时发送 `Command::Refresh` 立即采样。eframe 首帧会强制把窗口设为可见，因此静默启动在 `App::new` 中发送 `ViewportCommand::Visible(false)` 并在后续 update 中因 `visible=false` 停止渲染。

## 3. 模块职责

| 路径 | 职责 |
| --- | --- |
| `src/main.rs` | 进程入口、CLI 分派、单实例、设置加载、隐藏自有控制台、eframe 启动（Glow、居中、图标）、panic 兜底 |
| `src/lib.rs` | 库模块聚合（app、brand、cli、hardware、safety、settings、single_instance、tray、update、worker） |
| `src/cli.rs` | `--version/--help/--probe/--write-test/--update-check` 输出与退出码 |
| `src/brand.rs` | 唯一 SVG 源与生成 PNG/RGBA/ICO 的统一嵌入引用；托盘/窗口图标；Logo 纹理 |
| `src/settings.rs` | Settings（schema v2、语言、主题、实时趋势开关、自启动/静默、曲线）、`SettingsStore` 原子读写、语言解析、HKCU Run 读写 |
| `src/single_instance.rs` | `CreateMutexW` 单实例句柄 |
| `src/tray.rs` | tray-icon 菜单/点击/退出信号；中英菜单；`wake_hidden_window` 调用 |
| `src/worker.rs` | 唯一控制线程、命令、`RuntimeSnapshot`、历史采样、隐藏自适应轮询、panic/关闭兜底 |
| `src/safety/{mod,engine,actions,curve}.rs` | 安全状态机（见 `safety.md`）与确定性测试 `tests/*` |
| `src/fan_model.rs` | 每路 100% 稳态最高 RPM 基线、档位→RPM 锚点自校准、预测/实测占比、4 秒稳定窗口、`fan_model.json` 原子存储与重置（见 `fan-speed-calibration.md`） |
| `src/hardware/{protocol,identity,clevo,nvml,generic,mod}.rs` | 协议、身份门禁、Clevo 后端、NVML 只读、通用只读监控（见 `hardware.md`） |
| `src/update/{mod,verify,download,install,tests}.rs` | GitHub Releases 检查、SemVer、校验和/哈希/Authenticode、下载、启动安装器、夹具测试（见 `update-installer.md`） |
| `src/app/{mod,theme,i18n,dashboard,charts,curve_view,settings_page,update_ui}.rs` | eframe 外壳与页面、主题调色板（默认亮色）、双语取词、可关闭的实时趋势图表、两态控制条、设置开关、更新状态（见 `ui.md`） |
| `tools/icon-gen/` | 从 `assets/logo.svg` 生成 ICO（9 尺寸）、PNG、RGBA 并支持 `--check` |
| `assets/logo.svg` | 唯一原创品牌 SVG 源；`assets/generated/*` 为派生资源（由 `icon-gen --check` 验证一致） |
| `installer/Fan-Control.nsi` | NSIS 安装/卸载向导（UTF-8 BOM）；见 `update-installer.md` |
| `scripts/{check,build,release}.ps1` | 检查、可重复构建打包、发布（默认仅预检） |
| `.github/workflows/{ci,release}.yml` | CI 检查/构建；标签触发的正式发布（v0.1.0/v0.2.0/v0.3.0 已成功；v0.3.1：CI run `50726792818`、Release run `50728031231`，均 success，见 `build-release.md` 第11节） |

## 4. 关键安全不变量

1. **门禁先于加载**：DLL 字节 SHA-256 不匹配时绝不 `LoadLibraryW`；厂商/机型/BIOS/导出/通道数任一不匹配则禁写，只读仍尽量可用（通用监控回退）。
2. **写前门禁**：`ClevoDchuBackend::write_channel/restore_auto` 每次再次检查 `write_eligible`。
3. **启动恢复自动**：可写会话初始化先 0x69 并读回确认；不恢复上次手动目标；通道数不符立即转只读，不做盲写。
4. **读回验证**：每次写入后重新读遥测并按原始占空比字节逐通道比对；不一致不视为成功。
5. **高温保护仅提示**：≥85°C 锁存提示、≤80°C 解除；固件自动时只读，不阻止用户切换 Manual/Curve，也不强制写 100%；手动/曲线仍受 40/60/80% 温度档下限、读回校验、外部接管与读失败回退；故障或只读门禁仍按原规则拒绝写入。
6. **失败不伪装成功**：任何“未确认”进入 Fault 或返回错误；Fault 停止写，仅显式 `Recover` 或 `Shutdown` 可再写；退出失败阻止关闭。
7. **更新先校验后执行**：仅接受本项目官方 Release HTTPS 下载前缀 + 同 Release SHA256SUMS.txt + 大小 + SHA-256；无效 Authenticode 签名拒绝；启动前再次核对大小与哈希；未签名如实披露。
8. **主题/设置不破坏安全**：主题、语言、自启动、静默、曲线编辑均不改变写入门禁；手动目标不持久化；静默启动同样先恢复固件自动。

## 5. 子主题与实测文档

- `hardware.md` — 协议、门禁、NVML/通用只读、真机探测与 100% 写入实测记录。
- `safety.md` — 状态机全部转换、回退表、错误语义、38 个安全/曲线测试覆盖（含异步读回等待）。
- `ui.md` — 窗口/页面、品牌资源、默认亮色主题与深色切换、托盘/隐藏渲染、i18n、应用内截图验收。
- `system.md` — 设置存储、自启动/静默、worker、单实例、关闭/退出屏障与实测。
- `update-installer.md` — 更新检查/下载/校验/签名/启动、NSIS 四步向导、安全关闭、卸载、真机安装/升级/卸载验证。
- `build-release.md` — 脚本、工作流、最终产物哈希、性能测量、未验证/剩余风险。

## 6. 验证策略摘要

- **87 个 `cargo test --lib` 单元测试**（v0.3.1，2026-12-21；v0.3.0发布时85）：安全/曲线 38（状态机16 + 恢复12 + 高温/延迟读回6 + 曲线4）、fan_model 5（学习/预测/稳定窗口/持久化/sanitize）、更新校验/下载/签名状态 12、协议 8、设置 8、app 6（手动基准2 + 滑块范围1 + 预测格式1 + 滑块释放提交1 + egui指针拖动回归1）、worker 3（历史采样/释放/1Hz节流）、门禁 3、通用监控 1、Clevo 1、品牌 1、单实例 1。另有 `cargo fmt --check`、Clippy `-D warnings`、完整构建与 `scripts/check.ps1` 见 `docs/todo/completed/009-修复手动滑块提交与转速表.md`。
- 旧版 v0.1.0/0.2.0 真机已验证：只读 `--probe`、100% 写入并读回 + 0x69 恢复自动 `--write-test`；GUI 截图、自启动/静默/语言/检测更新、托盘左键/收起/事件退出、安装/升级/卸载。**v0.3.0（2026-12-19 正式发布）**已用受控真机程序验证 CPU 80%短时写入/稳态学习/恢复自动并截图自动模式新界面（85项单测）；鼠标拖动、设置重置未自动化，未做GPU降速/长期误差统计，详见 `fan-speed-calibration.md`。
- v0.1.0、v0.2.0、v0.3.0 已由 GitHub Actions 构建发布并完成真实更新检测/下载核验（`LIVE_UPDATE_VERIFY_OK`）；**v0.3.1 已正式发布（2026-12-21）**，已安装官方 v0.3.0 检测到 v0.3.1 的可自动安装验证、CI/Release run 与官方资产哈希见 `build-release.md` 第11节。
