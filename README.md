# Fan-Control · 风扇控制

Fan-Control 是一款面向通用 Windows 电脑的**轻量、美观、稳定**的风扇控制与硬件温度监控软件。使用 Rust 与 egui/eframe + glow 原生绘制，不依赖 Electron、Tauri、Wails 或 WebView2。

> 当前状态：**v0.3.2 已正式发布** — [GitHub Releases v0.3.2](https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.3.2)（2026-12-21）。CI、Release、测试与真机验证结果见 `docs/design/technical/build-release.md`。
>
> v0.3.2 修复：关闭“设置 → 仪表盘显示 → 实时趋势”后，默认窗口监控首屏直接完整显示，**不创建纵向滚动区、无右侧滚动条、不会轻微上下滚动**；重新开启实时趋势或把窗口缩到内容放不下时，仍可正常上下滚动。v0.3.1 的滑块释放提交、实时 RPM 转速表及 v0.3.0 的 0.5 秒刷新/自校准继续保留。详见 [v0.3.2 更新说明](docs/releases/v0.3.2/README.md)。

![Fan-Control 亮色主题（默认）监控界面](docs/images/dashboard-light.png)

## 功能

- **硬件自动识别**：读取厂商、机型、BIOS、CPU/GPU 信息，自动识别 Clevo DCHU 适配器与可用风扇通道；未通过写入门禁的设备只读监控，绝不写入未知接口。
- **实时监控**：可见时每0.5秒刷新 CPU / GPU 温度、每路风扇实际 RPM 与占空比、内存使用（EC温度原始分辨率1°C，不伪造小数）；趋势图仍每1秒采样。NVIDIA GPU 温度另经 NVML 只读读取，通用系统热区作为回退。
- **独立手动调速**：每路风扇一个滑块；拖动中只预览，松开后提交目标并实际写入，随后轮询逐通道读回校验，低于安全下限的请求自动提升。**实时 RPM 转速表与自校准**：右侧圆形仪表圆心显示当前实测 RPM（千位分组，小字 `RPM · 实时`），弧按实测 RPM/实测最高基线；百分比在数字 RPM 下方以文字明确标注。拖动滑块时显示预计稳态 RPM及占最高百分比，并标明实测点/插值/外推/粗估依据；稳定运行4秒后自动学习新档位并保存到 `fan_model.json`（可在设置中重置）。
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

> 以下旧表格截图为历史版本；v0.3.2 的实时 RPM 转速表、转速自校准、0.5s 采样与预计 RPM 界面见下方的 `docs/images/dashboard-calibration-light.png`。

| 亮色（默认） | 深色（设置中切换） |
| --- | --- |
| ![亮色监控](docs/images/dashboard-light.png) | ![深色监控](docs/images/dashboard-dark.png) |
| ![温度曲线](docs/images/curve-light.png) | ![亮色设置](docs/images/settings-light.png) |

更多截图：`docs/images/`（含深色设置页与安装向导语言/位置/完成页）。

新功能真机截图（v0.3.2，隔离数据副本，自动模式，关闭实时趋势）：`docs/images/dashboard-calibration-light.png` — 圆形仪表圆心为当前实测 RPM（`5,259`/`5,529`）及 `RPM · 实时`，弧按实测最高基线；EC 1°C/0.5s、实测占最高百分比与基线在下方文字行，滑块旁显示预计 RPM 与依据；**右侧无滚动条、首屏完整**。开启趋势的同尺寸首屏对照：`docs/images/dashboard-trends-on-light.png`（趋势图在其下方，可上下滚动查看）。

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
cargo test --locked          # 88 个单元测试：协议、门禁、状态机、延迟读回、转速自校准、手动基准、滑块释放提交、首页滚动策略、趋势采样、设置、更新校验
.\scripts\check.ps1          # 图标一致性 + fmt + clippy + 测试 + 敏感 token 模式扫描
.\scripts\build.ps1          # 完整检查 + release 构建 + NSIS 安装包 + dist/SHA256SUMS.txt
.\scripts\release.ps1        # 默认仅预检构建；发布需显式 -Publish 与独立授权
```

`scripts/build.ps1` 产物位于 `dist/`：`Fan-Control.exe`、`Fan-Control-Setup-0.3.2.exe`、`SHA256SUMS.txt`、`RELEASE_NOTES-v0.3.2.md`。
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
- **真机验证范围**：本机 HASEE N960SC 上已实测 CPU/GPU 温度、双风扇 RPM/占空比读取；100% 写入并读回；`0x69` 恢复自动并读回；运行中升级/卸载安全退出；开机自启动注册表；静默启动隐藏窗口与托盘显示。**2026-12-19 在用户明确授权下完成一次 CPU 风扇80%短时写入**（GPU保持100%，温度约87–91°C）：写EC后约0.2s占空比在遥测可见，CPU RPM由约5246降至约4330–4356，稳态模型学习为4344 RPM；恢复自动后约0.3s开始离开手动档位、约2.7s回到接近满转；随后独立探针确认两路100%满转（约5234/5501 RPM）。此次测试发现并修复了EC异步读回/恢复确认问题；未对GPU降速，未进行长期压力/精度误差统计。界面鼠标拖动与外部 FnKey 抢写/真实睡眠恢复/恢复失败等仍未被自动化复现，由单元测试和受控引擎测试覆盖；v0.3.0 顶部状态为应用运行期间截图验证。
- **GitHub Release 更新流程**：**v0.3.0 已正式发布**（CI run `50465954504`、Release run `50466958257` 均 success；提交 `5b692b1`，Release id `488925409`，非 draft/prerelease：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.3.0>）。已安装的 `Fan-Control 0.2.0 --update-check` 实测 exit 0：当前 v0.2.0、最新正式版 v0.3.0、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.0.exe`（2,696,255 字节）+ `SHA256SUMS.txt` 并显示真实说明；官方下载的 `Fan-Control.exe 0.3.0 --update-check` 返回“已是最新正式版本”。官方 Setup SHA-256 `43ad50fc8e53eaa6f42342a3079c5756d9abcaa0c9f084a5e08ea881faa5143b`、exe `148614ea4080f3ddd49ad0e3bc1332f118f4bace8db6d67e936f8eec1bd1c1c5` 已下载复算并与 `SHA256SUMS.txt`、API digest一致；均未签名。说明资产已更新为含官方哈希的 7,639 字节版本（SHA-256 `866ee75e900dd066ab9c6300b87037d6d45d5f0af3e1d8faa3083b7ada858bc6`）。**设置页 GUI 的“点击安装更新→下载进度→点击安装→UAC→NSIS向导”仍由用户自行验证**；下载/校验/启动前再校验由官方资产核验与夹具覆盖。
- **v0.3.1 补丁正式发布与更新检查（2026-12-21）**：用户明确选择授权发布补丁并关闭旧实例复测。提交 `e75f14af7e9db396e8a5b1dc9a9e266e9b211cc2` 推 main；CI run `50726792818` success（87 tests）；annotated tag `v0.3.1`（tag object `64657d666dcea0440415f934b72afe506799f5d5`）→ Release run `50728031231` success，正式 Release id `490707336`，`published_at=2026-12-21T04:34:49Z`，非draft/非prerelease：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.3.1>。官方资产已下载复算与 `SHA256SUMS.txt`/API digest一致：安装包 `Fan-Control-Setup-0.3.1.exe` 2,696,780字节 SHA-256 `1c544af366ee59fff0bf2dff910cc064f2538106ef370d677189e65a0fa3a347`；绿色 exe `Fan-Control.exe` 6,646,784字节 `2a250d032d81456e026f61e7b78ac4b5122777cce83250d1cee5717b9f611210`；`SHA256SUMS.txt` 176字节 `63d76cebcb615d5dd379def08a2ef7f828d29715d96147f234a5d12239f522c9`；发布后更新的说明资产4,925字节 `841dd76028c6f56a1ec8ac8fdd9c491fd840bda0d874e3b8eb81a3e6717b13ad`；均未签名。**已安装官方 `Fan-Control 0.3.0 --update-check`（完整重定向，exit 0）实测：当前 v0.3.0、最新正式版 v0.3.1、状态“发现新版本”、可自动安装上述 Setup（2,696,780字节）+ SHA256SUMS 并显示 v0.3.1 真实说明；官方下载的 `Fan-Control.exe 0.3.1 --update-check`（exit 0）返回“已是最新正式版本”。** 请用户在已安装 v0.3.0 的应用内检测更新并点击安装，随后用真实鼠标拖动滑块确认手动调速生效；关闭旧实例时已确认硬件恢复固件自动两路100%。

- **v0.3.2 补丁正式发布与更新检查（2026-12-21）**：用户实测关闭实时趋势后仍有右侧轻微滚动条，经明确授权发布 v0.3.2 并安全关闭旧实例截图复测。提交 `c9976418ddb714f85e590397bb2fc6d89808f632` 推 main；CI run `50788078320` success（88 tests）；annotated tag `v0.3.2`（tag object `379df1c2572e52869f9aaf7e747929366ee76232`）→ Release run `50789522956` success，正式 Release id `491104687`，`published_at=2026-12-21T11:28:04Z`，非draft/非prerelease：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.3.2>。官方资产已下载复算与 `SHA256SUMS.txt`/API digest一致：安装包 `Fan-Control-Setup-0.3.2.exe` 2,697,213字节 SHA-256 `038bec3f3d66b16fe311de9f7928d9a56dc9f74c13789652869c2303743b6ade`；绿色 exe `Fan-Control.exe` 6,646,784字节 `3a680e837f38f1d8664894c59cf36b59f67cebd713d3bcad4a8bc87b63c244fe`；`SHA256SUMS.txt` 176字节 `048e88a3df8591e010cc87057e7d18a3cff2bfbc9c8936f5664cce25f80513ec`；发布后更新的说明资产4,734字节 `ac2797e61b78a3369bc0556bd6cb292a71d991271ba7969fc85b11e69b33e9d7`；均未签名。**已安装官方 `Fan-Control 0.3.1 --update-check`（完整重定向，exit 0）实测：当前 v0.3.1、最新正式版 v0.3.2、状态“发现新版本”、可自动安装上述 Setup（2,697,213字节）+ SHA256SUMS 并显示 v0.3.2 官方说明；官方下载的 `Fan-Control.exe 0.3.2 --update-check`（exit 0）返回“已是最新正式版本”。** 请用户在已安装 v0.3.1 的应用内检测更新并安装；关闭趋势的 v0.3.2 首屏截图已确认右侧无滚动条、首屏完整，开启趋势的对照截图与真实鼠标滚轮/缩放体验由用户确认。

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
