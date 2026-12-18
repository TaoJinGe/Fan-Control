# 设计知识入口

本目录保存 Fan-Control（风扇控制）的产品设计与技术设计，是当前权威知识来源；代码位置见 `docs/code-map/INDEX.md`，功能链路见 `docs/flow-map/INDEX.md`，任务与验证证据见 `docs/todo/`。

## 分类导航

- 产品设计：`docs/design/product/README.md` — 目标、用户、功能行为、安全边界与验收。
- 技术设计：`docs/design/technical/README.md` — 架构、模块职责、硬件协议、安全状态机、界面与系统集成、更新与安装。

## 当前状态

- 项目：Fan-Control v0.1.0 已正式发布（2026-12-18）：公开仓库 <https://github.com/TaoJinGe/Fan-Control>，业务提交 `4bc49d1`，标签/Release `v0.1.0`；CI 与 Release GitHub Actions 均成功运行，官方 Release 资产已下载复算 SHA-256。浅色/深色主题（默认浅色）已包含在 v0.1.0。
- 平台：Windows 10/11 x64；界面使用 Rust + egui/eframe + glow，不使用浏览器内核；默认亮色主题，可切换深色主题。
- 真机验证环境：HASEE Computer N960SC（BIOS `1.07.02THZX`），Windows 10 Pro 19045，Intel i5-10400，NVIDIA RTX 2070。
- 子主题文档：`docs/design/product/README.md` 与 `docs/design/technical/{README,hardware,safety,ui,system,update-installer,build-release}.md`。
- 验证记录与未验证项：见 `docs/todo/006-剩余验证与授权事项.md` 与 `build-release.md` 第 5 节。
