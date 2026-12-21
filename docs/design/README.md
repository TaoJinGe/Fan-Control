# 设计知识入口

本目录保存 Fan-Control（风扇控制）的产品设计与技术设计，是当前权威知识来源；代码位置见 `docs/code-map/INDEX.md`，功能链路见 `docs/flow-map/INDEX.md`，任务与验证证据见 `docs/todo/`。

## 分类导航

- 产品设计：`docs/design/product/README.md` — 目标、用户、功能行为、安全边界与验收。
- 技术设计：`docs/design/technical/README.md` — 架构、模块职责、硬件协议、安全状态机、界面与系统集成、更新与安装。

## 当前状态

- 项目：Fan-Control **v0.3.2** 已正式发布（2026-12-21）：公开仓库 <https://github.com/TaoJinGe/Fan-Control>，标签/Release `v0.3.2`。本补丁修复关闭“实时趋势”后监控首页仍有轻微纵向滚动与右侧滚动条的问题：首屏高度足够时直接绘制仪表盘、不创建 ScrollArea；重新开启趋势或窗口缩小时仍可滚动。保留 v0.3.1 的滑块释放提交/实时RPM转速表以及 v0.3.0 的 0.5 秒可见刷新、实测最高 RPM 基线、稳态自学习/预测/重置与异步读回修复。发布记录见 `docs/design/technical/build-release.md`。
- 平台：Windows 10/11 x64；界面使用 Rust + egui/eframe + glow，不使用浏览器内核；默认亮色主题，可切换深色主题。
- 真机验证环境：HASEE Computer N960SC（BIOS `1.07.02THZX`），Windows 10 Pro 19045，Intel i5-10400，NVIDIA RTX 2070。
- 子主题文档：`docs/design/product/README.md` 与 `docs/design/technical/{README,hardware,safety,ui,system,fan-speed-calibration,update-installer,build-release}.md`。
- 验证记录与未验证项：见 `docs/todo/006-剩余验证与授权事项.md` 与 `build-release.md`；v0.2.0 新界面未重新截图、真机降速未执行，详见 v0.2.0 发布记录与已归档的 `docs/todo/completed/007-高温手动控制与界面修复.md`。
- 2026-12-19 v0.3.0 设计/验证：详见 `docs/design/technical/fan-speed-calibration.md` 与 `docs/todo/completed/008-精准采样与转速自校准.md`（真机 CPU80%短测、稳态学习、恢复自动与自动模式截图；GUI 鼠标拖动/重置未自动化）。
- 2026-12-20/21 v0.3.1 补丁：用户实测 v0.3.0 发现拖动滑块只改预览不提交；修复释放帧 `drag_stopped` 提交条件，新增 egui 指针拖动释放回归测试；圆形仪表改为实时 RPM 转速表。用户明确授权提交、发布与关闭旧实例复测；已正式发布，详见 `docs/todo/completed/009-修复手动滑块提交与转速表.md` 与 `build-release.md` 第10/11节。
- 2026-12-21 v0.3.2 补丁：用户关闭实时趋势后仍看到右侧轻微滚动条；按可用高度/趋势开关决定是否创建纵向 ScrollArea，首屏充分显示时无滚动条无滚动；用户明确授权发布并截图复测，详见 `docs/todo/completed/010-关闭实时趋势首页滚动条修复.md` 与 `build-release.md` 第12节。
