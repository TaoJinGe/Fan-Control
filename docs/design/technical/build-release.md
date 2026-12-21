# 构建、测试、打包与发布流程（已实现）

## 1. 工具链

- Rust stable（本机 rustc/cargo 1.100.1，x86_64-pc-windows-msvc；`Cargo.toml` 声明 rust-version 1.85；`Cargo.lock` 固定依赖）。
- 主要依赖：eframe 0.31.1（glow）、egui_plot 0.31.0、tray-icon 0.24.2、windows-sys 0.59.0（Win32 DLL/注册表/线程/窗口/控制台/WinTrust）、winreg 0.52.0、serde/serde_json、sha2 0.10.8、ureq 2.12.1（rustls `tls` + `json`）、sysinfo 0.33.1（`system`+`component`）、png 0.17.14（应用内截图编码）；build-dependency：winresource 0.1.19。
- 图标工具独立工程 `tools/icon-gen`（resvg 0.45.1 + tiny-skia 0.11.4 + png 0.17.14）；不进入主程序发布依赖。
- NSIS 3.13（本机经 Chocolatey 安装到 `C:\Program Files (x86)\NSIS`；脚本自动探测 PATH/NSIS_DIR/默认安装位置）。NSIS 脚本必须保留 UTF-8 BOM（本仓库文件已带）。
- 构建配置：release `opt-level="s"`, `lto="thin"`, `codegen-units=1`, `strip=true`（**未**设 panic=abort，以便 worker/UI 的 catch_unwind 安全恢复）；dev `opt-level=1`，依赖 `opt-level=2`。

## 2. 脚本

- `scripts/check.ps1`：读取 Cargo.toml 的 SemVer 版本并检查 `docs/releases/vX.Y.Z/README.md` 存在 → `cargo run --manifest-path tools/icon-gen/Cargo.toml -- --check`（生成物与 SVG 一致性）→ `cargo fmt --check` → `cargo clippy --lib --bins --locked -- -D warnings` → `cargo test --locked` → 扫描工作区中典型 token/私钥模式（排除 .git/target/dist/.tmp/二进制等）→ 打印 git 变更数量。全部通过才继续。
- `scripts/build.ps1 [-SkipTests]`：调用 check（或只检查图标）→ `cargo build --release --locked --bin Fan-Control` → 复制 `target/release/Fan-Control.exe` 到 `dist/Fan-Control.exe` → 调 `makensis /DVERSION=<ver> installer/Fan-Control.nsi` → 生成 `dist/SHA256SUMS.txt`（`<sha256小写>  <filename>` 两行：绿色版 exe 与安装包）→ 复制 `docs/releases/vX.Y.Z/README.md` 到 `dist/RELEASE_NOTES-vX.Y.Z.md` → 打印产物大小与校验和。可重复执行，幂等覆盖 dist。
- `scripts/release.ps1`：**默认仅预检构建（无 -Publish）**：校验版本/发布说明、运行 build.ps1，打印“Nothing was published”。只有显式 `-Publish` 才：要求工作区干净、分支 main、本地 HEAD == origin/main、tag/Release 尚不存在 → build.ps1 → 创建注释标签 `vX.Y.Z` 并推送 → 用现有 git credential（仅在内存中读取，绝不打印/写文件）调 GitHub REST API 创建正式 Release（body 取 `docs/releases/vX.Y.Z/README.md`）→ 上传安装包/绿色 exe/SHA256SUMS.txt/RELEASE_NOTES → 查询 Release 校验 tag/非 draft/资产名与大小。发布失败保留本地标签与真实进度。**v0.1.0 曾在用户明确授权后运行一次 `-Publish`：构建、打标签、推送成功；创建 Release 时因 Windows PowerShell 5.1 的 JSON 序列化/编码问题失败，随后标签触发 `release.yml` 成功创建正式 Release。** 交付前已修复脚本并做语法校验：发布说明读为字符串、JSON 以 UTF-8 无 BOM 临时文件交给 `curl.exe --data-binary @file` 提交，资产同样用 `curl.exe` 上传并检查 HTTP 状态。修复版未再执行 `-Publish`（同版本 Release 已存在，按设计会被拒绝）。
- `.github/workflows/ci.yml`：push main、PR、手动触发；windows-latest；checkout、rust stable+rustfmt+clippy、`choco install nsis`、图标 check、fmt、clippy `-D warnings`、test、`./scripts/build.ps1 -SkipTests`、上传 dist artifact。
- `.github/workflows/release.yml`：仅 push tag `v*`；校验 tag == Cargo.toml version 且 `docs/releases/<tag>/README.md` 存在；`./scripts/build.ps1` 全量检查/构建；`gh release create <tag> <4 assets> --title ... --notes-file ... --verify-tag`；`gh release view` 校验非 draft/prerelease 且四个资产存在。**触发此工作流即正式发布，需独立授权。**
- **GitHub Actions 实际运行（2026-12-18，用户授权提交/推送/发布后）**：CI run `50215613065`（push main）success；Release run `50215734920`（push tag `v0.1.0`）success，由该 run 的 `gh release create` 创建正式 Release。Actions 构建的 `Fan-Control-Setup-0.1.0.exe`、`Fan-Control.exe` 与本机 `dist/` 哈希不同（各自独立构建均有效），以 Release 上的 `SHA256SUMS.txt` 为准。

### 已发布的官方资产（Actions 构建，Release `v0.1.0`，tag 指向 `4bc49d1`）

| 资产 | 大小（字节） | SHA-256 |
| --- | ---: | --- |
| `Fan-Control-Setup-0.1.0.exe` | 2,681,210 | `a16e5b2fe997eb87ae9616adc04d225a0e1c6af33165f92efaf70c8c10e1d214` |
| `Fan-Control.exe` | 6,593,024 | `59080877dbac8307c80446e6aa154e77f8af142981501502841eaba7d82a5c7d` |
| `SHA256SUMS.txt` | 176 | — |
| `RELEASE_NOTES-v0.1.0.md` | 5,895 | — |

下载 Release 资产后已本地复算哈希并与 `SHA256SUMS.txt` 核对一致。Release URL：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.1.0>。

发布后已通过 GitHub REST API 将 Release body 更新为与 `docs/releases/v0.1.0/README.md` 一致的正式发布说明（去除“发布前准备”旧句），并用更新后的说明文件替换了旧的 `RELEASE_NOTES-v0.1.0.md` 资产（旧资产 5,311 字节 → 新资产 5,895 字节）。标签 `v0.1.0` 未移动；EXE/安装包/SHA256SUMS 资产未改动。

## 3. v0.1.0 时本机构建结果（2026-12-18，scripts/build.ps1 通过；v0.2.0 见第 7 节）

- 检查：图标一致性 OK；`cargo fmt --check` OK；`cargo clippy --lib --bins --locked -- -D warnings` 0 警告；`cargo test --locked` 69 个单元测试通过（另有 0 个 doc test）；敏感模式扫描无命中。
- 产物（`dist/`）：

| 文件 | 大小（字节） | SHA-256 |
| --- | ---: | --- |
| `Fan-Control.exe` | 6,592,512 | `a5a73cc735e50b97f239d93878625bb9f4013a9db89368d3f097f769a28d571b` |
| `Fan-Control-Setup-0.1.0.exe` | 2,680,119 | `f79bd3ac895ad66b4a688c9208e56f40757f171423f2d1184c6fbe84c269cf99` |
| `SHA256SUMS.txt` | 176 | — |
| `RELEASE_NOTES-v0.1.0.md` | 5,253 | — |

- 安装包（NSIS LZMA 压缩）约为绿色 exe 的 40.7%；exe 未做 UPX 等额外压缩。安装包与 exe 均未数字签名。
- 以上为本机 `dist/` 构建；正式发布资产为 Actions 构建，见上表（两者哈希不同属于正常现象）。

## 4. 性能与功能实测（release 构建，HASEE N960SC / i5-10400 / 48GB / Win10 19045，2026-12-18）

| 项目 | 方法 | 结果 |
| --- | --- | --- |
| 冷启动 | `Start-Process dist/Fan-Control.exe` 起表，每 25ms 检查 `MainWindowHandle != 0`，3 次 | 286ms / 173ms / 187ms，中位 187ms（亮色主题、有托盘、含 worker 初始化/恢复固件自动） |
| 主界面内存 | 启动 2 秒后 `Get-Process` WorkingSet / Private | WS 111.1–121.5 MB；Private 139.9–155.3 MB |
| 主界面 CPU | 可见状态 10 秒 `Process.CPU` 差 / 10 | 3.75% 单核（含 eframe 可见状态约 5fps 重绘 + 1Hz 遥测） |
| 托盘后台内存 | 静默启动、窗口隐藏 5 秒后 | WS 111.3 MB；Private 141.4 MB（与可见状态相当，OpenGL 上下文未释放） |
| 托盘后台 CPU | 隐藏并处于 Auto/Protect（固件归属）15 秒 CPU 差 / 15 | **0.94% 单核**（自适应轮询 3s + 无 UI 重绘；优化前 debug 约 2.8%） |
| 静默启动 | `silent_start=true` 普通启动；EnumWindows + IsWindowVisible | 主窗口 `Fan-Control` 存在但 visible=False；进程存活；托盘图标可见；点击托盘后 visible=True 并正常显示 |
| 自启动 | 真实点击设置开关→查 HKCU Run→再点击关闭 | 开启：`Run\Fan-Control = "…\Fan-Control.exe"`、settings.auto_start=true；关闭：值删除、auto_start=false |
| 安全退出 | 可见窗口 WM_CLOSE；隐藏窗口信号事件；安装/升级/卸载触发 | 进程退出后 `--probe` 正常，恢复自动；升级 2.1s 完成且设置保留；卸载清理干净；退出失败模态路径未真机复现（引擎单测覆盖） |

注：以上为单机一次测量，不含统计置信区间；未测试低端 CPU/集成显卡、4K/高 DPI、多显示器、多用户会话等环境。内存数字包含系统字体（msyh.ttc 约 19MB）加载与 OpenGL 驱动；未做内存剖析优化。

## 5. 构建/测试边界与剩余风险

- 真机（HASEE N960SC）验证：CPU/GPU 温度、双风扇 RPM/占空比读取；100% 写入并读回；0x69 恢复自动并读回；运行中安全退出（事件/安装器路径）；托盘左键显示、收起到托盘隐藏；开机自启动注册表；静默启动隐藏；安装/升级/卸载；应用内 `--update-check` 在真实 GitHub API 上识别已发布的最新正式版 v0.1.0（`available=false`）。
- **真实更新链路已验证（不启动安装向导）**：用临时示例程序对当前正式 Release `v0.1.0` 执行 `download_and_verify`，从 GitHub 真实下载 2,681,210 字节安装包，校验 `sha256=a16e5b2fe997eb87ae9616adc04d225a0e1c6af33165f92efaf70c8c10e1d214`、`signature=Unsigned`，记录进度事件并输出 `LIVE_UPDATE_VERIFY_OK`。该临时示例未提交（仅用于本地验证）。
- **未真机验证**：低于 100% 的风扇降速写入（v0.1.0 原始真机验证仅做 100% 写读回/恢复自动；2026-12-18 后续修复已将高温锁存改为提示并允许手动/曲线，但未在真机点击或降速；当前设备 87–90°C，旧版进程占用单实例；≥75°C 档 80% 下限、不强制 100% 与 80°C 解除提示由确定性状态机测试覆盖）；真实 FnKey 抢写/睡眠恢复/恢复失败；非 Clevo 适配器硬件写入（架构上未提供）；**有更高版本可用时**设置页“检测更新→下载→点击安装→UAC→安装向导”的 UI 交互（本地夹具覆盖下载/校验/启动前再校验；真实 Release 的当前版本没有可用更新）；托盘右键菜单项与系统关机路径；UAC 以标准用户交互流程；GitHub Release 工作流的后续版本再次运行（v0.1.0 已成功运行一次）。
- 代码签名证书未提供：EXE/安装程序未签名；应用内更新只接受官方来源 + 同 Release SHA-256 + 大小 + 无无效 Authenticode 签名，并在 UI 明确“未签名”。
- 业务代码已按用户授权提交并推送到 `origin/main`（`4bc49d1`）；标签 `v0.1.0` 已推送并保持不可变；正式 Release 与 Actions 构建产物已发布。后续发布必须重新获得独立授权（v0.2.0 的后续授权与结果见第 7 节）。

## 6. 源码行数与职责例外（2026-12-19 复核）

`Get-Content | Measure-Object -Line` 统计（含注释/空行）超过 300 行的源码及处理：

| 文件 | 行数 | 评估与处理 |
| --- | ---: | --- |
| `src/app/mod.rs` | 1126 | **例外保留**：eframe 应用外壳需要同时持有 `App` 全部字段（worker、托盘信号、退出屏蔽、主题、更新 UI）；头部/底部/模态/退出事件监视与窗口生命周期同一所有权；含手动基准/滑块范围/预测格式/滑块提交/真实egui指针拖动释放/无趋势首页滚动策略 7 个 App 测试（2026-12-21 v0.3.2 增加策略与条件绘制约39行）。拆出需大量跨模块访问与样板，收益低于风险。 |
| `src/safety/engine.rs` | 813 | **例外保留**：单一 `Engine` 状态机的数据所有权、初始化、各阶段 refresh、写入/读回与恢复逻辑高度耦合；新增异步读回/恢复轮询（约46行）；仍由38个安全/曲线测试及全库88项测试覆盖。属“逻辑内聚性确需例外”。 |
| `src/app/dashboard.rs` | 773 | **例外保留**：仪表盘各卡片、两态模式栏、警示条、实时 RPM 圆弧表、滑块与预测格式共享 `App`/`RuntimeSnapshot` 布局上下文；本次 v0.3.0 增加 RPM/预测显示，2026-12-20修复增加 `slider_commit_due`、千位分组与实时 RPM 表；按页面职责保留单文件。 |
| `src/app/settings_page.rs` | 719 | **例外保留**：设置页所有分区共享同一 `settings_message`/`update` 状态与保存调用；新增“仪表盘显示→实时趋势”、每路校准状态/路径/重置；拆分会把同一设置表单读写逻辑分离，增加漏同步风险。 |
| `src/safety/actions.rs` | 562 | **例外保留**：所有用户动作/回退/重试/退出屏障共享 `write_all_and_verify` 与回退语义；已移除失效的 `fallback_after_release_failure`；集中保证安全契约一致。 |
| `src/worker.rs` | 645 | **例外保留**（>500）：唯一控制线程的命令循环、快照、硬件监控、安全引擎所有权与退出协议高度绑定；本次新增模型加载/学习/保存/重置与历史1Hz节流约87行；按线程所有权保留单文件，避免跨模块泄露硬件/引擎状态。 |
| `src/settings.rs` | 421 | 401–500 区间评估后保留：配置结构、原子存储、语言/主题/趋势开关/自启动注册表与测试同属持久化职责。 |
| `src/app/theme.rs` | 410 | 401–500 区间评估后保留：两套调色板+所有语义色访问器+字体/Visuals 装配为单一主题职责。 |
| `src/fan_model.rs` | 326 | 301–400 区间保留：转速模型、稳定跟踪与原子存储内聚于独立模块；测试拆到 `src/fan_model/tests.rs`（187行），避免超过500行。 |
| `src/safety/tests/state_machine.rs`（383）、`src/app/curve_view.rs`（378）、`src/update/tests.rs`（322）、`src/update/mod.rs`（307）等 | 301–400 | 评估后保留；高温/延迟读回测试在 `src/safety/tests/high_temp.rs`（188行），避免测试文件超500行。 |

其他未列文件均 ≤300 行。以上例外在验收时重新评估；不因行数做机械切割，保持行为与调用清晰。构建脚本不设固定行数硬门槛（遵循规则的推荐/评估/例外说明机制）。

## 7. 2026-12-18/19 用户反馈修复与 v0.2.0 正式发布

- 触发：用户截图与反馈（启动即高温保护导致无法切手动、控制条与顶部“温度曲线”同名入口行为不一致、100% 滑块手柄在中点、希望关闭实时趋势降低占用），同时要求手动默认值随当前自动转速、不要把上次手动目标带回，并明确高温保护只提示、允许手动/曲线控制。
- 状态机（`safety/{mod,engine,actions}.rs`）：移除高温锁存强制 floor=100 与软件控制自动写 100%/切回 Protect；`Protect` 仅固件自动提示；`takeover`/`set_targets`/`enable_curve` 在锁存下仍允许并保留锁存；80°C 才解除；`return_auto`/回退路径保留锁存按新读数更新；保留 40/60/80% 温度档下限、逐通道写读回、外部接管回退、Fault 与只读门禁、退出恢复确认。移除未被引用的 `fallback_after_release_failure`。
- 界面：控制条移除同名“温度曲线”按钮，保留顶部导航（Curve 生效时控制条显示说明文字）；高温条改为提示并明确不阻止手动/曲线；`slider_spec` 防退化范围，100% 绘在最右端；设置页新增“仪表盘显示 → 实时趋势”开关；关闭时不调用 `charts::show`，worker 停止采样并释放历史容量；`reconcile_manual_targets` 在非 Manual 阶段把手动基准重置为当前实际占空比，首次 Manual 使用引擎确认目标。
- 测试与检查（2026-12-18 本地实际运行）：`cargo test --lib` **76 passed**（新增/迁移：手动基准 2、滑块范围 1、趋势历史 2、设置旧文件兼容 1、高温接管 1）；`cargo fmt --check` 通过；`cargo clippy --lib --bins --locked -- -D warnings` 通过；`scripts/check.ps1` 全通过（图标一致性、敏感模式扫描、全部测试）。
- 版本递增与本地打包：按“兼容的用户可见新功能 → MINOR 递增”将 `Cargo.toml`/`Cargo.lock` 从 `0.1.0` 升至 **`0.2.0`**，新增 `docs/releases/v0.2.0/README.md`。2026-12-19 09:30 本机 `scripts/build.ps1` 完整通过：本地 `dist/Fan-Control.exe` 6,590,976 字节，SHA-256 `b606472fd0bd6d5233aea6c694db11a6c33d831486529cee3cf1f124f9e456c0`；本地 `dist/Fan-Control-Setup-0.2.0.exe` 2,679,781 字节，SHA-256 `40db9120bee9251dcd78f139e83488bae9ae100f510d2400301568b9e723e453`。EXE `ProductVersion`/`FileVersion` 为 `0.2.0.0`，`--version` 输出 `Fan-Control 0.2.0`（exit 0）。本地与 Actions 独立构建，哈希不同但均有效，**官方附件以本版 Release 的 Actions 资产为准**。
- 只读冒烟（新本地构建）：`dist/Fan-Control.exe --probe`（不取单实例、不写硬件）exit 0，读得 HASEE N960SC / Clevo DCHU / 87°C 与 90°C / 100%（raw 255）/ 5234 与 5501 RPM / 写入门禁通过；日志“没有调用任何写入函数”。未运行 `--write-test` 或 GUI 降速（旧进程在运行，需用户明确确认）。
- **GitHub 发布闭环（2026-12-19，用户明确指示提交/推送/发布）**：提交 `75259ac977af311f1a4f522a4fd9ebd3d3aaf66d` `feat: Fan-Control v0.2.0 高温提示与界面修复` 推送到 `origin/main`；CI run `50425829183`（push main）success；推送 annotated tag `v0.2.0`（tag object `7c2aeb6ac2211b7d1bcb2a294dddd54fa59a325a` → commit `75259ac977af311f1a4f522a4fd9ebd3d3aaf66d`）；Release run `50426683336`（tag push）success，由 `gh release create` 创建正式 Release。Release id `488684515`，`published_at=2026-12-19T01:49:22Z`，非 draft、非 prerelease：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.2.0>。
- **v0.2.0 官方 Actions 资产（已本地下载复算）**：

| 资产 | 大小（字节） | SHA-256 |
| --- | ---: | --- |
| `Fan-Control-Setup-0.2.0.exe` | 2,680,425 | `f20bc29d2efd9b424600ba148a53760e1c5a1e80a4494d16c241587d7d493712` |
| `Fan-Control.exe` | 6,590,976 | `755b31e8c54560b521c176d3e58445adfb3661c8a8dad7f71c1bce2ab884b33f` |
| `SHA256SUMS.txt` | 176 | `3918169179af987a87df71ed8f92b681ab0609bc392f0905bbcc8136aaeb2f6f` |
| `RELEASE_NOTES-v0.2.0.md`（发布后更新） | 6,575 | `225cc990295d576f827c0851fdcf67c02049ac32fd6175d2048e718303d48349` |

- 从官方 Release 下载 `Fan-Control.exe` 与 `Fan-Control-Setup-0.2.0.exe` 后复算 SHA-256，均与资产 `SHA256SUMS.txt` 及 GitHub API `digest` 一致（未签名仍如实显示为 Unsigned）。发布后已通过 API 将 Release body 更新为与 `docs/releases/v0.2.0/README.md` 一致的最终说明（含官方大小与哈希），并以“上传更新临时资产 → 删除旧说明资产 → 改名”替换 `RELEASE_NOTES-v0.2.0.md`（原 6,181 字节 → 新 6,575 字节）；标签 `v0.2.0` 未移动，安装包/绿色 exe/SHA256SUMS 未改动。
- **真实更新检查（CLI，GitHub 线上）**：用版本递增前保留的 `Fan-Control 0.1.0` 构建运行 `--update-check`（exit 0）：当前 `v0.1.0`、最新正式版本 `v0.2.0`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.2.0.exe`（2,680,425 字节）+ `SHA256SUMS.txt`，并显示真实更新说明。官方下载的 `Fan-Control.exe 0.2.0 --update-check`（exit 0）返回最新正式版 `v0.2.0`、状态“已是最新正式版本”。**设置页 GUI 的“发现新版本→点击安装更新→下载进度→点击安装→UAC→NSIS 向导并升级”完整点击交互未由代理执行**（旧版 v0.1.0 进程仍在用户桌面运行，未关闭；用户将自行在应用内验证）；下载/校验/启动前再校验由真实 Release 下载核对与单元测试夹具覆盖。
- 真机/界面边界：v0.2.0 发布时未重新截图/鼠标点击；现存旧 `docs/images/` 多数仍是修复前界面。**发布当时未在真机执行 <100% 风扇降速写入**；后续2026-12-19本地构建已在用户明确授权下完成CPU80%短测并学习，详见第8节。其余真实 FnKey 抢写/睡眠恢复/恢复失败/关机路径仍待真机复现。签名状态：EXE/安装包未数字签名。

## 8. 2026-12-19 后续：精准采样、转速自校准与异步读回修复（v0.3.0）

- 状态：本地实现与验证完成后，用户明确要求“CI，然后提交github Release，随后我更新试试”；按兼容性用户可见新功能将 SemVer 从0.2.0递增到 **0.3.0**，提交/CI/标签/Release核验结果见第9节。新增独立设计文档 `fan-speed-calibration.md`，任务记录 `docs/todo/completed/008-精准采样与转速自校准.md`。
- 实现：`src/fan_model.rs`（+tests文件）以实测100%稳态最高RPM为基线，4秒稳定窗口学习非100%档位锚点，支持预测依据 Measured/Interpolated/Extrapolated/Proportional、实测占比、原子保存 `%APPDATA%\Fan-Control\fan_model.json`、损坏回退、重置；worker可见刷新0.5s（隐藏自动3s/隐藏软件1s）、趋势仍1Hz120点；仪表盘圆弧改为实测占最高%、滑块框显示 `duty% → ≈预计 RPM`、预测行显示占最高%与依据；设置页显示校准状态/文件并可重置。
- 异步读回修复：真机CPU写80% raw204约218ms后才在遥测可见；`0x69` 后约293ms占空比开始离开旧手动raw（经90%中间档）、约1.3s raw=100%、约2.7s RPM接近满转。`write_all_and_verify` 改为每通道只写一次+每40ms轮询≤1.5s确认；`restore_auto_and_confirm` 对曾<100%的软件目标轮询等待占空比离开旧raw（≤1.5s），全100%仍按命令接受+可读确认；协议仍无控制所有者不宣称排他。旧即时读回会把成功80%写入误判为Mismatch并回退，已在本地修复并用真机验证。
- 检查（本地实际运行）：`cargo test --lib` **85 passed**（fan_model5、worker3、app4、safety/curve38含延迟读回2等）；`cargo fmt --check`、`cargo clippy --lib --bins --locked -- -D warnings` 无警告；`scripts/check.ps1` 与 `scripts/build.ps1` 全通过（图标一致性、敏感模式无命中、release/NSIS打包）。v0.3.0 本地 release 构建产物（官方附件由 Actions 独立构建）：`dist/Fan-Control.exe` 6,645,248字节 SHA-256 `6fe53580690d899f33aad072b150bca21dce41a8958e287951177cdc43a982c7`；`dist/Fan-Control-Setup-0.3.0.exe` 2,696,242字节 SHA-256 `5658bde812a20a6afcfa07ccd45dfada7691205915a5cb489b1b4e05e24aa68b`；`--version` 输出 `Fan-Control 0.3.0`。本地与官方Actions构建哈希不同但均有效，**以Release上的Actions资产与SHA256SUMS.txt为准**。
- 新界面截图：`docs/images/dashboard-calibration-light.png`（v0.3.0 release构建，隔离数据目录，自动模式87/91°C、5246/5515RPM、实测占最高100.0%/99.9%、基线5245/5523RPM、来源EC1°C·0.5s、滑块与预测行、页脚v0.3.0）；旧截图保留为历史。旧HKCU Run在调试启动时被auto_start逻辑改写，已恢复为 `"D:\Program Files (x86)\Fan-Control\Fan-Control.exe"`；无测试进程残留。
- **真机受控 CPU80%短测**（用户明确授权，临时 examples 程序已删除，隔离数据目录）：初始87/90°C、100%约5246/5515RPM；`set_targets([80,100])` 成功写CPU raw204、GPU保持100%；CPU RPM约0.5s内降到4330–4356并稳定，温度87–88°C，GPU90–91°C；4秒稳定后模型保存 CPU 80%→4344RPM（GPU基线更新5526）；预测80%→4344 Measured、85%→4570 Interpolated、90%→4795 Interpolated、95%→5021 Interpolated、100%→5246 Measured；实测占比4356→83.0%、4792→91.3%、5234→99.7%。`return_auto` 观测 raw204→230→255、RPM约4330→4792→满转，tick至两路100%；独立 `--probe` 复核CPU约5234RPM raw255=100%、GPU约5501RPM raw255=100%，随后无控制进程。更早定位异步行为时用 `--write-test` 显式写回100%+0x69并探针确认，未将失败回合误报为降速成功。
- 未验证边界：**鼠标点击/拖动 UI 未由自动化执行**（CUA 窗口输入不能驱动 egui，且 `systemInput=false`；截图使用应用内调试截图）；设置页重置未点击；GPU风扇未降速；无长期压力、多温度/多机、老化后的误差统计，也没有厂商额定最高RPM真值可比；0.5s可见轮询下CPU/内存占用未做完整回归。

## 9. v0.3.0 正式发布与更新检查（2026-12-19）

- 授权与版本：用户 2026-12-19 指示“CI，然后提交github Release，随后我更新试试”；按兼容的用户可见新功能（0.5s刷新、转速自校准/预测）将版本从 `0.2.0` 递增为 **`0.3.0`**。提交 `5b692b19adf9435b5d25125de3a35154806da2ec` `feat: Fan-Control v0.3.0 精准采样与转速自校准` 推送 `origin/main`。
- **CI**：run `50465954504`（push main，head `5b692b1`）success；图标一致性、fmt、Clippy -D warnings、85 tests、Node/NSIS构建打包与 artifact 上传全部成功。
- **Release 发布闭环**：annotated tag `v0.3.0`（tag object `b3b4d6f169d520b24896239f4e2a35e546718a30` → commit `5b692b19adf9435b5d25125de3a35154806da2ec`）已推送；Release run `50466958257`（tag push）success，由 `gh release create` 创建正式 Release id `488925409`，`published_at=2026-12-19T08:52:48Z`，非 draft/非 prerelease：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.3.0>。

### v0.3.0 官方 Actions 资产（下载复算）

| 资产 | 大小（字节） | SHA-256 |
| --- | ---: | --- |
| `Fan-Control-Setup-0.3.0.exe` | 2,696,255 | `43ad50fc8e53eaa6f42342a3079c5756d9abcaa0c9f084a5e08ea881faa5143b` |
| `Fan-Control.exe` | 6,645,248 | `148614ea4080f3ddd49ad0e3bc1332f118f4bace8db6d67e936f8eec1bd1c1c5` |
| `SHA256SUMS.txt` | 176 | `0a4e546d054417c4bf21a6f63ff5b9bf094f358d226703585839da5d83bf2722` |
| `RELEASE_NOTES-v0.3.0.md`（发布后更新） | 7,639 | `866ee75e900dd066ab9c6300b87037d6d45d5f0af3e1d8faa3083b7ada858bc6` |

- 从官方 Release 下载 `Fan-Control.exe` 与 `Fan-Control-Setup-0.3.0.exe` 后复算 SHA-256，均与 Release 的 `SHA256SUMS.txt` 及 API digest 一致；未数字签名。官方 v0.3.0 构建与本地检查构建独立，哈希不同但均有效（本地：exe6,645,248字节 SHA-256 `6fe53580690d899f33aad072b150bca21dce41a8958e287951177cdc43a982c7`、Setup2,696,242字节 `5658bde812a20a6afcfa07ccd45dfada7691205915a5cb489b1b4e05e24aa68b`）；以官方 Release 资产为准。
- 发布后通过 API 将 Release body 更新为与 `docs/releases/v0.3.0/README.md` 一致的含官方大小/哈希版本，并替换 `RELEASE_NOTES-v0.3.0.md` 资产（初始 tag 构建 7,302 字节 `010fb967…c60` → 最终 7,639 字节 `866ee75e…8bc6`）；下载更新后的说明资产复算哈希与本地一致；标签未移动，安装包/绿色exe/SHA256SUMS未改。Release API `body` 与本地文件换行归一后逐字一致。
- **真实更新检查（CLI，GitHub 线上）**：已安装的 `D:\Program Files (x86)\Fan-Control\Fan-Control.exe`（0.2.0）执行 `--update-check`（完整重定向，exit 0）返回：当前 `v0.2.0`、最新正式版本 `v0.3.0`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.0.exe`（2,696,255 字节）+ `SHA256SUMS.txt`，并显示官方更新说明。官方下载的 `Fan-Control.exe 0.3.0 --version` 输出 `Fan-Control 0.3.0`（exit 0）；其 `--update-check`（exit 0）返回当前 `v0.3.0`、最新正式 `v0.3.0`、状态“已是最新正式版本”。
- **仍未由代理执行**：应用内 GUI 的“检测更新→点击安装更新→下载进度→点击安装→UAC→NSIS向导→升级”鼠标点击链路由用户按提示自行验证；设置页重置校准按钮、鼠标拖动预测界面、GPU降速/长期误差统计亦未自动化。完成本发布不改变第8节真机验证边界与未签名声明。

## 10. 2026-12-20/21 用户实测 v0.3.0 后的 v0.3.1 修复

- 用户截图与反馈：手动控制下把 CPU 滑块拖到91%，数值框/预测行显示91%，但实际占空比仍100%、RPM约5234；右侧圆形表中心显示99.8%（实测占最高比例）被误认为无意义/不是转速。期望圆表是实时转速表，拖动能够真正改变风扇转速。
- 根因：`dashboard.rs` 把“发送 `SetTargets`”放在 `if response.changed()` 内，并判断 `drag_stopped() || !dragged()`。鼠标拖动中 `changed=true, dragged=true` 只更新预览不发送；释放帧 `changed=false, drag_stopped=true` 整段不执行，目标从未发到 worker/Engine。键盘或直接输入才能发送。
- 修复：`slider_commit_due(changed, dragged, drag_stopped) = drag_stopped || (changed && !dragged)`；拖动中仅更新本地预览，释放帧即使 `changed=false` 也提交 `Command::SetTargets(manual_targets)`；键盘/直接输入即时提交；空闲不发送。保持 Manual `can_adjust`、温度档下限、Engine 读回/回退不变。
- 圆表：`draw_gauge` 中心改显示当前实测 RPM 千位分组（`5,234`，小字 `RPM · 实时`）；弧按实测 RPM/实测最高基线填充；未校准中心仍显示 RPM，不再在圆心显示百分比/`--`。数字 RPM 下方保留明确文字`实测占最高 x% · 基线 n RPM`。
- 测试与本地构建：全库 **87 passed**（新增2：拖动/释放/键盘提交条件；真实 egui Context 指针按下→移动→释放，验证释放帧 `changed=false, dragged=false, drag_stopped=true` 且调用提交）。`cargo fmt --check`、Clippy `-D warnings`、`scripts/build.ps1` 全通过（fmt、图标一致性、敏感扫描、87 tests、release、NSIS、SHA256）。v0.3.1 本地候选（非官方附件）：`dist/Fan-Control.exe` 6,646,272字节 SHA-256 `9232ee5bbfc205cb395041985e7726e6d2188a63f7ea7d3f1dce665fd4d2dad6`；`dist/Fan-Control-Setup-0.3.1.exe` 2,695,908字节 `5d9d3bd34683f3bf52e4b872c7accbe5f22bceca318b4e53f15560f77bbedc92`；`--version` 输出 `Fan-Control 0.3.1`。
- 截图与旧实例收尾：用户 2026-12-21 通过选择明确授权提交/发布 v0.3.1 并安全关闭旧实例复测。使用命名事件 `Local\Fan-Control.RequestExit` 请求运行中的官方 v0.3.0 退出并等待进程结束；退出后探针首次短暂读到 CPU raw230=90%（固件自动仍在恢复），随后读到两路100% raw255（CPU约5246RPM、GPU约5543RPM），确认恢复自动；未强杀。**保留用户真实 `fan_model.json`**（其中已有真实学习锚点 CPU30/97%、GPU20/87/91/93/95/97%，v0.3.1 schema不变全部保留）与全部设置。隔离复制模型/设置后以 v0.3.1本地 release 捕获 `docs/images/dashboard-calibration-light.png`（359,354字节）：87/93°C、圆表实时RPM `5,246`/`5,543`、基线5254/5539、实际占最高99.8%/100.0%、滑块框 `≈5,254/5,539 RPM`、页脚v0.3.1。
- 边界：CUA 仍 `systemInput=false`，不能真实鼠标拖动新版本；修复由真实 egui 指针事件回归与既有真机 Engine 写入验证分别覆盖；最终鼠标操作效果由用户安装 v0.3.1 后确认。v0.3.0 官方内容不含此修复；v0.3.1 正式发布结果见第11节。

## 11. v0.3.1 正式发布与更新检查（2026-12-21）

- 用户实测反馈后，代理先完成本地修复与验证并询问补丁发布；用户通过选择明确授权“授权发布 v0.3.1 并复测”（包含提交/推送/CI/Release 与安全关闭旧实例、复测/截图）。按 SemVer 补丁将版本从 `0.3.0` 递增为 **`0.3.1`**，提交 `e75f14af7e9db396e8a5b1dc9a9e266e9b211cc2` `fix: Fan-Control v0.3.1 手动滑块释放提交与实时RPM转速表` 推送到 `origin/main`。
- **CI**：run `50726792818`（push main，head `e75f14a`）success：图标一致性、fmt、Clippy `-D warnings`、87 tests、Release 构建/NSIS打包与 artifact 上传均成功。
- **Release**：annotated tag `v0.3.1`（tag object `64657d666dcea0440415f934b72afe506799f5d5` → commit `e75f14af7e9db396e8a5b1dc9a9e266e9b211cc2`）已推送；Release run `50728031231`（tag push）success，由 `gh release create` 创建正式 Release id `490707336`，`published_at=2026-12-21T04:34:49Z`，非draft/非prerelease：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.3.1>。

### v0.3.1 官方 Actions 资产（已下载复算）

| 资产 | 大小（字节） | SHA-256 |
| --- | ---: | --- |
| `Fan-Control-Setup-0.3.1.exe` | 2,696,780 | `1c544af366ee59fff0bf2dff910cc064f2538106ef370d677189e65a0fa3a347` |
| `Fan-Control.exe` | 6,646,784 | `2a250d032d81456e026f61e7b78ac4b5122777cce83250d1cee5717b9f611210` |
| `SHA256SUMS.txt` | 176 | `63d76cebcb615d5dd379def08a2ef7f828d29715d96147f234a5d12239f522c9` |
| `RELEASE_NOTES-v0.3.1.md`（发布后更新） | 4,925 | `841dd76028c6f56a1ec8ac8fdd9c491fd840bda0d874e3b8eb81a3e6717b13ad` |

- 从官方 Release 下载 `Fan-Control.exe` 与 `Fan-Control-Setup-0.3.1.exe` 后复算 SHA-256，均与 Release `SHA256SUMS.txt` 及 API digest 一致；未数字签名。官方 v0.3.1 与本地候选独立构建，哈希不同但均有效（本地候选 exe6,646,272字节 `9232ee5b…dad6`、Setup2,695,908字节 `5d9d3bd3…dc92`）；以官方 Release 资产为准。
- 发布后通过 API 将 Release body 更新为与 `docs/releases/v0.3.1/README.md` 一致的最终大小/哈希版，并替换说明资产（初始 tag 构建 4,538 字节 `00d04b39…573e` → 最终 4,925 字节 `841dd760…13ad`）；标签未移动，安装包/绿色exe/SHA256SUMS未改。Release API `body` 与本地说明换行归一逐字一致。
- **真实更新检查（CLI，GitHub 线上）**：已安装官方 `D:\Program Files (x86)\Fan-Control\Fan-Control.exe`（`--version` 输出 `Fan-Control 0.3.0`）执行 `--update-check`（完整重定向，exit 0）返回：当前 `v0.3.0`、最新正式版本 `v0.3.1`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.1.exe`（2,696,780 字节）+ `SHA256SUMS.txt` 并显示 v0.3.1 官方说明。官方下载的 `Fan-Control.exe 0.3.1 --version` 输出 `Fan-Control 0.3.1`（exit 0）；`--update-check`（exit 0）返回当前/最新 `v0.3.1`、状态“已是最新正式版本”。
- **用户操作边界**：旧实例已通过命名退出事件安全退出并确认硬件恢复固件自动 100%；当前无运行中的 Fan-Control 进程。新界面为 v0.3.1自动模式截图；真实鼠标释放调速与 GUI 应用内更新安装点击由用户在安装后确认（代理 `systemInput=false` 未真实鼠标操作）。

## 12. v0.3.2 首页滚动条修复正式发布与更新检查（2026-12-21）

- 用户反馈：关闭“设置 → 仪表盘显示 → 实时趋势”后，v0.3.1 首页仍可轻微上下滚动且右侧有细滚动条，而首屏卡片已可完整显示；要求关闭趋势时无滚动条/无轻微滚动，开启趋势时才可滚动。代理定位为 `App::update` 对所有视图无条件创建 `ScrollArea::vertical`；用户通过选择明确授权“发布 v0.3.2 并复测截图”。
- 修复：`src/app/mod.rs` 增加 `DASHBOARD_NO_TRENDS_MIN_HEIGHT=650.0` 与纯策略 `content_needs_scroll_area(view,show_trends,available_height)`。Dashboard 且关闭趋势且中央可用高度≥650px 时直接调用 `dashboard::show`，不创建 ScrollArea；开启趋势、低于阈值、Settings/Curve 保持原滚动。新增策略单测，全库 **88 passed**（v0.3.1为87）；fmt、Clippy `-D warnings`、图标/token检查、release/NSIS构建全部通过。
- v0.3.2 本地候选（独立构建，非官方附件）：`dist/Fan-Control.exe` 6,646,272字节 SHA-256 `aca071aa9dca445e1358ce382f35ab4078edcf2fca53a48ec8272125100f5a96`；`dist/Fan-Control-Setup-0.3.2.exe` 2,696,364字节 `3cf2b1ced9f4a048ad424b5c628bea10681ce143d3c0192d9cfa6983c9b15409`；`--version` 输出 `Fan-Control 0.3.2`。
- 界面复测（真机自动模式，隔离复制用户真实设置/模型且 `auto_start=false/silent_start=false`）：关闭趋势 `show_trends=false` 截图更新为 `docs/images/dashboard-calibration-light.png`（330,661字节）：88/95°C、圆表5,259/5,529RPM、基线5261/5549、页脚v0.3.2，**右边缘无滚动条、全部卡片与页脚完整显示，不存在上下滚动区域**。开启趋势 `show_trends=true` 捕获 `docs/images/dashboard-trends-on-light.png`（329,052字节）：同尺寸顶部卡片画面相同，趋势图在其下方，策略走原ScrollArea（可滚动）。静态截图未代替真实鼠标滚轮/窗口缩放；代理系统输入仍不可用，最终交互体验由用户确认。旧官方v0.3.1由命名退出事件安全关闭；真实用户 `settings.json`（含show_trends=false）与 `fan_model.json` 未修改，探针确认硬件自动两路100%。
- **CI**：提交 `c9976418ddb714f85e590397bb2fc6d89808f632` `fix: Fan-Control v0.3.2 关闭实时趋势时首页无滚动条` 推 `origin/main`；run `50788078320`（push main，head `c997641`）success（88 tests、fmt、Clippy、Release/NSIS/artifact）。
- **Release**：annotated tag `v0.3.2`（tag object `379df1c2572e52869f9aaf7e747929366ee76232` → commit `c9976418ddb714f85e590397bb2fc6d89808f632`）已推送；Release run `50789522956`（tag push）success，正式 Release id `491104687`，`published_at=2026-12-21T11:28:04Z`，非draft/非prerelease：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.3.2>。

### v0.3.2 官方 Actions 资产（已下载复算）

| 资产 | 大小（字节） | SHA-256 |
| --- | ---: | --- |
| `Fan-Control-Setup-0.3.2.exe` | 2,697,213 | `038bec3f3d66b16fe311de9f7928d9a56dc9f74c13789652869c2303743b6ade` |
| `Fan-Control.exe` | 6,646,784 | `3a680e837f38f1d8664894c59cf36b59f67cebd713d3bcad4a8bc87b63c244fe` |
| `SHA256SUMS.txt` | 176 | `048e88a3df8591e010cc87057e7d18a3cff2bfbc9c8936f5664cce25f80513ec` |
| `RELEASE_NOTES-v0.3.2.md`（发布后更新） | 4,734 | `ac2797e61b78a3369bc0556bd6cb292a71d991271ba7969fc85b11e69b33e9d7` |

- 下载官方 exe/Setup 后复算 SHA-256，与 Release `SHA256SUMS.txt`、API digest一致；未签名。发布后通过 API 将 Release body 更新为与 `docs/releases/v0.3.2/README.md` 一致的大小/哈希最终版，并替换说明资产（初始 tag 构建 4,346字节 `add12a45…367b` → 最终 4,734字节 `ac2797e6…e9d7`）；标签未移动，安装包/绿色exe/SHA256SUMS未改。Release API `body` 与本地说明换行归一逐字一致。
- **真实更新检查（CLI，GitHub线上）**：已安装官方 `Fan-Control 0.3.1 --update-check`（完整重定向，exit 0）返回当前 `v0.3.1`、最新正式版 `v0.3.2`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.2.exe`（2,697,213字节）+ `SHA256SUMS.txt` 并显示 v0.3.2 官方说明；官方下载的 `Fan-Control.exe 0.3.2 --version` 输出 `Fan-Control 0.3.2`（exit0），`--update-check`（exit0）返回当前/最新 `v0.3.2`、“已是最新正式版本”。
- **用户操作边界**：应用内 GUI 点击安装→UAC→NSIS 升级、真实鼠标滚轮上下滚动开启趋势/缩放窗口边界，由用户在安装后体验确认；代理未执行这些真实鼠标交互。旧 v0.3.1 实例已安全退出，无运行中 Fan-Control 进程；真实设置与学习模型完整保留。
