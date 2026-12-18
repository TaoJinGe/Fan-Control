# Fan-Control v0.1.0 更新说明

发布日期：2026-12-18。首个公开正式版本：Rust + egui 原生桌面风扇控制与硬件温度监控软件。

## 新增

- 自动识别 HASEE N960SC（Clevo DCHU）适配器：读厂商/机型/BIOS、InsydeDCHU.dll SHA-256，并按写入门禁自动选择可写或只读监控。
- 实时显示 CPU / GPU 温度、每路风扇实际转速（RPM）与占空比；NVIDIA GPU 温度另经 NVML 只读监控，通用 Windows 热区作为只读回退。
- 仪表盘：温度/内存卡片、每路风扇仪表与独立滑块、最近 120 秒温度与转速趋势（egui_plot）。
- 三种控制模式：硬件自动（只读）、手动独立目标、自定义温度曲线；曲线节点可增删并持久化。
- 安全机制：85°C 高温保护锁存（80°C 解除）、40/60/80% 分段下限与滞回、写入后逐通道读回校验、外部接管回退、连续 3 次读取失败回退、故障锁定、睡眠恢复与退出恢复固件自动。
- 开机自启动、静默启动（隐藏到系统托盘并继续后台监控/控制）、最小化到托盘、单实例运行。
- 设置页：版本信息、检测 GitHub Releases 最新正式版本、显示更新内容、点击“安装更新”后自动下载并展示真实进度，校验通过后弹出 NSIS 安装向导。
- 亮色（白天）主题为默认主题，可在设置中切换深色（夜晚）主题；同时支持简体中文与 English。
- 统一品牌：唯一 `assets/logo.svg` 源文件，生成主界面/状态栏 Logo、系统托盘图标、窗口与 EXE 图标、安装程序图标。
- NSIS 图形安装向导：语言选择（默认简体中文 / English）、盘符下拉（C:、D: 等，默认优先 D 盘）、浏览自定义路径、升级沿用旧目录、安装/卸载前安全退出旧实例、完成页默认勾选启动、标准卸载。
- 可重复构建/测试/打包脚本与 GitHub Actions 工作流。

## 优化

- 后台驻留：窗口隐藏且不处于手动/曲线控制时，遥测轮询降为每 3 秒；界面停止重绘。窗口恢复时立即刷新一次遥测。
- 使用 Clevo 通道温度时不重复做 sysinfo/WMI 与 NVML 轮询，降低后台 CPU 占用。

## 修复

- 首个版本，无历史缺陷修复。

## 下载（Windows x64）

- **推荐：** [`Fan-Control-Setup-0.1.0.exe`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.1.0/Fan-Control-Setup-0.1.0.exe) — NSIS 图形安装向导，2,681,210 字节；SHA-256 `a16e5b2fe997eb87ae9616adc04d225a0e1c6af33165f92efaf70c8c10e1d214`。
- [`Fan-Control.exe`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.1.0/Fan-Control.exe) — 单文件绿色版，6,593,024 字节；SHA-256 `59080877dbac8307c80446e6aa154e77f8af142981501502841eaba7d82a5c7d`。
- [`SHA256SUMS.txt`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.1.0/SHA256SUMS.txt) — 上述两个可执行文件的 SHA-256 校验和。
- [`RELEASE_NOTES-v0.1.0.md`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.1.0/RELEASE_NOTES-v0.1.0.md) — 本更新说明。

唯一官方发布渠道：<https://github.com/TaoJinGe/Fan-Control/releases>（正式 Release：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.1.0>，标签 `v0.1.0` → 提交 `4bc49d13f5a71d0005e18e017a870ae4c6c5ae09`）。
安装包与程序未进行数字签名（Windows 可能提示未知发布者），请以官方 Release 附件与 `SHA256SUMS.txt` 核对。

## 安装

1. 运行 `Fan-Control-Setup-0.1.0.exe`，首先在语言选择界面确认安装语言（默认简体中文）。
2. 在安装位置页确认目录：默认 `D:\Program Files (x86)\Fan-Control`；无 D 盘时回退 `C:\Program Files (x86)\Fan-Control`。可用右侧下拉菜单切换盘符，或点击“浏览…”自定义目录。
3. 点击“安装”。若 Fan-Control 正在运行，安装程序会先请求它恢复固件自动并安全退出；15 秒内未确认则中止安装，绝不强制结束进程。
4. 完成页的“启动 Fan-Control（风扇控制）”默认勾选；点击完成启动软件。
5. 升级安装会沿用旧安装目录，并保留 `%APPDATA%\Fan-Control\settings.json` 用户设置。

## 更新

- 打开 设置 → 版本与更新 → 检测更新，软件从 GitHub Releases 读取最新正式版本并展示版本号与更新说明。
- 点击“安装更新”后自动下载安装程序与 `SHA256SUMS.txt`，显示下载进度并校验文件大小、SHA-256 与来源。
- 仅接受本项目官方 Release 的 HTTPS 资产；若安装包带 Authenticode 签名则必须验证通过，无签名构建会如实标注。校验失败或签名无效时不会执行安装程序。
- 校验通过后直接弹出安装向导；不会在用户点击前自动安装。

## 安全

- **未数字签名：** v0.1.0 的 EXE 与安装程序未进行代码签名；Windows 可能提示未知发布者。应用内更新在官方 Release 来源 + SHA-256 校验通过、且无无效签名时允许继续，并明确显示“未签名”。
- **只读边界：** 只有白名单校验（HASEE Computer / N960SC / BIOS 1.07.02THZX / InsydeDCHU.dll SHA-256 / 导出函数 / 2 路通道）全部通过的 Clevo DCHU 设备才允许写入；其他设备只读监控，不猜测或写入未知接口。
- **真机验证范围：** CPU/GPU 温度、双风扇 RPM/占空比读取；100% 目标写入并读回；`0x69` 恢复固件自动并读回；运行中升级/卸载的安全退出；开机自启动注册表；静默启动隐藏窗口与托盘显示。当前真机处于 ≥85°C 高温保护，未进行低于 100% 的降速写入实测，该部分由单元测试与安全状态机测试覆盖。
- **协议限制：** 已验证协议没有“当前控制所有者”只读寄存器；恢复自动的读回确认只证明命令被接受且设备仍可读，不宣称排他控制。
