# Fan-Control · 风扇控制

Fan-Control 是一款面向通用 Windows 电脑的**轻量、美观、稳定**的风扇控制与硬件温度监控软件。使用 Rust 与 egui/eframe + glow 原生绘制，不依赖 Electron、Tauri、Wails 或 WebView2。

> 当前状态：**v0.2.0 已正式发布** — [GitHub Releases v0.2.0](https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.2.0)（2026-12-19）。CI、Release、测试与真机验证结果见 `docs/design/technical/build-release.md`。
>
> v0.2.0 修复与改进：高温提示不再阻止手动/曲线控制、手动默认值跟随当前自动转速、统一温度曲线入口、修复 100% 滑块位置、新增可关闭的实时趋势开关。高温提示期间仍保留 40/60/80% 温度档安全下限、读回校验与回退保护；85°C 以上降低转速会减小散热余量，请谨慎验证并观察温度。

![Fan-Control 亮色主题（默认）监控界面](docs/images/dashboard-light.png)

## 功能

- **硬件自动识别**：读取厂商、机型、BIOS、CPU/GPU 信息，自动识别 Clevo DCHU 适配器与可用风扇通道；未通过写入门禁的设备只读监控，绝不写入未知接口。
- **实时监控**：CPU / GPU 温度、每路风扇实际 RPM 与占空比、内存使用；NVIDIA GPU 温度另经 NVML 只读读取，通用系统热区作为回退。
- **独立手动调速**：每路风扇一个滑块；写入后逐通道读回校验，低于安全下限的请求自动提升。
- **自定义温度曲线**：按最高通道温度查询折线得到目标转速；节点可增删/编辑，结果受 40/60/80% 温度档安全下限约束；≥85°C 的高温提示不会阻止启用或更新曲线。
- **实时趋势**：最近 120 秒温度与转速曲线（egui_plot），每 1 秒采样真实硬件读数；可在设置中关闭，关闭后不绘制图表，后台停止历史采样并释放已保存样本。
- **安全保护**：≥85°C 高温提示锁存（≤80°C 解除，只提示、不阻止切换手动/曲线、不强制 100%）、40/60/80% 分段下限与 3°C 滞回、外部接管回退、连续 3 次读取失败回退、故障锁定、睡眠恢复、退出恢复固件自动并读回确认。手动/曲线仍逐次读回校验；高温下调低转速会降低散热能力，请自行评估风险。
- **设置**：开机自启动、静默启动（两项独立且持久化）、界面语言（简体中文/English）、亮色/深色主题（默认亮色·白天主题）、实时趋势开关（默认开启）、版本与检测更新。
- **托盘**：左键显示主窗口，右键菜单（打开主界面/设置/退出）；“收起到托盘”隐藏主窗口并继续后台监控，隐藏时停止界面重绘并降低遥测轮询频率。
- **单实例、安全退出**：命名互斥体防止第二个控制线程；关闭/托盘退出/安装升级前必须先恢复固件自动并读回确认，失败会阻止退出并给出提示。
- **统一品牌**：唯一 `assets/logo.svg` 源文件，生成主界面左上角、底部状态栏、系统托盘、窗口/EXE、安装程序与快捷方式图标（由 `tools/icon-gen` 统一栅格化）。
- **NSIS 安装向导**：首屏语言选择（默认简体中文）、盘符下拉与自定义路径（默认 `D:\Program Files (x86)\Fan-Control`，无 D 盘回退 C 盘）、升级沿用旧目录、安装/卸载前安全关闭旧实例、完成页默认勾选启动、标准卸载。
- **应用内更新**：从 GitHub Releases 检测最新正式版，显示版本与更新内容；点击“安装更新”后下载并显示进度，完成大小 / SHA-256 / 来源 / 签名状态校验后弹出安装向导；失败不执行安装程序。

## 界面截图

> 以下截图为 **v0.1.0 发布版本**的界面；v0.2.0 的新两态控制条、高温提示文案与趋势开关尚未重新截图。

| 亮色（默认） | 深色（设置中切换） |
| --- | --- |
| ![亮色监控](docs/images/dashboard-light.png) | ![深色监控](docs/images/dashboard-dark.png) |
| ![温度曲线](docs/images/curve-light.png) | ![亮色设置](docs/images/settings-light.png) |

更多截图：`docs/images/`（含深色设置页与安装向导语言/位置/完成页）。

## 快速开始

### 运行已构建的绿色版

```powershell
.\dist\Fan-Control.exe
```

### 命令行

```text
Fan-Control.exe --probe          只读硬件探测（不调用任何写入函数）
Fan-Control.exe --write-test     真机写入验证：仅写 100% + 读回 + 恢复自动
Fan-Control.exe --update-check   查询 GitHub Releases 最新正式版本
Fan-Control.exe --silent         本次启动隐藏到系统托盘
Fan-Control.exe --version | --help
```

`--probe` 与 `--write-test` 在真机上输出实际读数/协议结果；不会把测试数据伪装成硬件数据。

### 从源码构建与测试

要求：Windows 10/11 x64、Rust stable（MSVC 工具链）、NSIS 3.x（默认安装位置即可），以及 PowerShell 5.1+。

```powershell
cargo test --locked          # 76 个单元测试：协议、门禁、状态机、手动基准、滑块范围、趋势采样、设置、更新校验
.\scripts\check.ps1          # 图标一致性 + fmt + clippy + 测试 + 敏感 token 模式扫描
.\scripts\build.ps1          # 完整检查 + release 构建 + NSIS 安装包 + dist/SHA256SUMS.txt
.\scripts\release.ps1        # 默认仅预检构建；发布需显式 -Publish 与独立授权
```

`scripts/build.ps1` 产物位于 `dist/`：`Fan-Control.exe`、`Fan-Control-Setup-0.2.0.exe`、`SHA256SUMS.txt`、`RELEASE_NOTES-v0.2.0.md`。
`.github/workflows/ci.yml` 在 push/PR 上执行相同检查；`.github/workflows/release.yml` 仅在推送正式 SemVer 标签 `vX.Y.Z` 时构建并发布 GitHub Release（唯一官方发布渠道）。

### 更新与安装

- 官方发布页：<https://github.com/TaoJinGe/Fan-Control/releases>
- 更新流程：设置 → 版本与更新 → 检测更新 → 安装更新（自动下载 → 显示进度 → 校验 → 弹出 NSIS 安装向导）。
- 安装向导安装到 `D:\Program Files (x86)\Fan-Control`（无 D 盘时 `C:\Program Files (x86)\Fan-Control`），可在下拉框切换盘符或点击“浏览…”自定义。
- 升级沿用原安装目录并保留 `%APPDATA%\Fan-Control\settings.json`；卸载保留用户设置。

## 安全边界与限制（重要）

- **只允许已验证的白名单写入**：仅 `HASEE Computer / N960SC / BIOS 1.07.02THZX / InsydeDCHU.dll SHA-256 5bc9d882… / 两个导出函数 / 2 路风扇` 全部匹配时允许写入；其他硬件/版本保持只读。DLL 哈希不匹配时不会加载该 DLL。
- **协议限制**：已验证协议没有“控制所有者”查询寄存器；恢复固件的读回确认只证明命令被接受且设备仍可读，不宣称排他控制。`0x0D` / `0x0C` / `0x04` / `0x69` 之外的未知接口一律不写。
- **未数字签名**：本版本 EXE 与安装程序没有代码签名，Windows 可能提示未知发布者；应用内更新会在官方来源 + 同版本 SHA-256 匹配且无无效签名的前提下才启动安装向导，并明确标注未签名状态。
- **真机验证范围**：本机 HASEE N960SC 上已实测 CPU/GPU 温度、双风扇 RPM/占空比读取；100% 写入并读回；`0x69` 恢复自动并读回；运行中升级/卸载安全退出；开机自启动注册表；静默启动隐藏窗口与托盘显示。真机长期处于 ≥85°C，**未进行低于 100% 的降速写入实测**（由单元测试覆盖）；v0.2.0（2026-12-19 发布）的高温提示/手动基准/趋势开关修复仅通过单元测试、构建与 CLI 更新检查，**新版界面未在真机点击或降速**（旧版本进程占用单实例）；外部 FnKey 抢写、真实睡眠恢复与恢复失败回读等异常路径仅由单元测试覆盖，未在真机复现。
- **GitHub Release 更新流程**：v0.2.0 已由受标签触发的 GitHub Actions 正式发布（CI run `50425829183`、Release run `50426683336`，均 success）。用版本递增前保留的 `Fan-Control 0.1.0` 构建执行 `--update-check` 实测：当前 v0.1.0、最新正式版 v0.2.0、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.2.0.exe`（2,680,425 字节）+ `SHA256SUMS.txt`，并显示完整更新说明；官方 v0.2.0 构建执行 `--update-check` 返回“已是最新正式版本”。官方 v0.2.0 的绿色 exe 与安装包已下载复算 SHA-256，并与 Release `SHA256SUMS.txt` 核对一致；均未数字签名（`SignatureStatus::Unsigned`）。本地 HTTP 夹具覆盖成功/进度/哈希不匹配/大小不符/缺校验/非可信来源/启动前篡改拒绝。**设置页 GUI 的“检测更新→点击安装更新→下载进度→点击安装→UAC→NSIS 向导”整条点击流程未由代理执行**，请按下面的更新步骤在应用内验证。

## 项目结构

```text
src/
  main.rs            进程入口（CLI、单实例、eframe 启动、panic 兜底）
  lib.rs             库模块聚合
  cli.rs             --probe / --write-test / --update-check
  brand.rs           唯一 SVG 源与生成资源的统一引用
  settings.rs        settings.json、语言/主题、HKCU 自启动
  single_instance.rs 命名互斥体单实例
  worker.rs          唯一控制线程：命令串行、1 秒轮询、历史采样、隐藏降频
  safety/            安全状态机、曲线、全部状态转换
  hardware/          Clevo DCHU 适配器、协议编解码、门禁、NVML、通用监控
  update/            GitHub Releases 检查、下载校验、签名状态、启动安装器
  app/               egui 界面（仪表盘、曲线编辑、设置、主题、托盘信号）
  tray.rs            tray-icon 托盘菜单与左键显示
tools/icon-gen/      从 assets/logo.svg 生成 PNG/RGBA/ICO 的唯一工具
assets/logo.svg      唯一原创 SVG Logo 源（品牌设计）
assets/generated/    由 icon-gen 生成并校验的 ICO/PNG/RGBA
installer/           NSIS 图形安装/卸载脚本
scripts/             本地检查、构建打包、发布脚本
docs/                规则、产品/技术设计、代码地图、功能地图、todo、发布说明、截图
```

详细设计见 `docs/design/`；代码与功能索引见 `docs/code-map/INDEX.md`、`docs/flow-map/INDEX.md`；任务与验证证据见 `docs/todo/`。

## 许可证

MIT License（见 `LICENSE`）。
