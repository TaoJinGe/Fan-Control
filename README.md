# Fan-Control · 风扇控制

Fan-Control 是一款面向通用 Windows 电脑的风扇控制与硬件温度监控软件，目标是轻量、美观、稳定，尽可能降低资源占用。

> 当前状态：项目初始化完成，处于开发阶段。已完成功能与验证结果将在实测后如实更新。

## 目标（规划）

- 自动识别电脑硬件及支持的风扇控制通道，只对可安全验证的硬件执行写入。
- 实时显示 CPU、GPU 温度、风扇实际转速（RPM）及硬件支持的转速百分比。
- 通过滑块独立调整各风扇转速，支持手动模式与硬件自动模式。
- 根据温度自动调整风扇转速的自定义曲线。
- 实时显示温度与转速变化趋势。
- 高温保护、异常回退、安全退出及恢复硬件自动控制。
- 最小化到系统托盘、单实例运行。
- 开机自启动、静默启动、持久化设置、通过 GitHub Releases 检测并安装更新。

## 技术选型（规划）

Rust 核心程序，egui + eframe 图形界面，glow 渲染，egui_plot 趋势曲线，windows-rs 调用 Windows 接口，tray-icon 系统托盘，NSIS 制作 Windows 安装程序。不使用 Electron、Tauri、Wails、WebView2 等依赖浏览器内核的界面方案。

## 相关链接

- GitHub 仓库：<https://github.com/TaoJinGe/Fan-Control>
- 发布页：<https://github.com/TaoJinGe/Fan-Control/releases>
