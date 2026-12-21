# Fan-Control v0.3.1 更新说明

发布日期：2026-12-21。手动调速滑块与转速表修复补丁：修复鼠标拖动滑块后未真正提交目标的问题，并把右侧圆形仪表改为实时 RPM 转速表。

## 修复

- **鼠标拖动滑块现在会实际调速**：v0.3.0 把“发送目标”放在只有数值变化的帧里；鼠标拖动过程中只更新预览，松开那一帧通常 `changed=false`、`drag_stopped=true`，导致 `SetTargets` 从未发出，所以看起来只有监控效果。v0.3.1 在**释放帧即使数值未再变化也提交目标**（`drag_stopped || (changed && !dragged)`）；拖动中仍只预览，键盘/直接输入仍正常提交。提交后经既有安全状态机写入固件并轮询读回校验；高温只提示、40/60/80% 档位安全下限与回退保护不变。
- **右侧圆形仪表改为实时转速表**：圆心显示该路当前实测 RPM（千位分组，如 `5,234`，小字 `RPM · 实时`），270° 圆弧按实测 RPM / 实测最高基线填充。v0.3.0 在圆心显示“实测占最高百分比”，容易被误解为温度或节气门开度且不是转速值。现在圆心始终是实时 RPM；未校准最高基线时空环但仍显示实时 RPM 并提示待校准。
- **百分比移到明确定义的文字行**：数字 RPM 下方继续显示 `实测占最高 x% · 基线 n RPM`，与圆心转速区分清楚。
- 列表、滑块预计 RPM 与基线 RPM 统一使用千位逗号（如 `≈5,025 RPM`）；滑块解析与目标值语义不变。

## 模型与升级兼容

- `fan_model.json`（schema 1）格式未变；v0.3.0 已学习并保存的最高 RPM 基线和各档位稳态锚点继续保留，升级不会重置。
- `settings.json` schema、手动目标基准、曲线、主题、语言和自启/静默配置不变。
- 从 v0.3.0 升级：应用内 设置 → 版本与更新 → 检测更新 → 安装更新。下载并校验官方 `Fan-Control-Setup-0.3.1.exe` 与 `SHA256SUMS.txt` 后弹出 NSIS 安装向导；安装程序会先请求旧实例恢复固件自动并安全退出。

## 下载（Windows x64）

- **推荐：** [`Fan-Control-Setup-0.3.1.exe`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.3.1/Fan-Control-Setup-0.3.1.exe) — NSIS 安装向导，2,696,780 字节；SHA-256 `1c544af366ee59fff0bf2dff910cc064f2538106ef370d677189e65a0fa3a347`。
- [`Fan-Control.exe`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.3.1/Fan-Control.exe) — 单文件绿色版，不依赖额外运行库，6,646,784 字节；SHA-256 `2a250d032d81456e026f61e7b78ac4b5122777cce83250d1cee5717b9f611210`。
- [`SHA256SUMS.txt`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.3.1/SHA256SUMS.txt) — 官方安装包与绿色版的 SHA-256 校验和（176 字节；文件本身 SHA-256 `63d76cebcb615d5dd379def08a2ef7f828d29715d96147f234a5d12239f522c9`）；下载后请对照核对。
- [`RELEASE_NOTES-v0.3.1.md`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.3.1/RELEASE_NOTES-v0.3.1.md) — 本更新说明。

官方资产由 GitHub Actions 从标签 `v0.3.1`（提交 `e75f14af7e9db396e8a5b1dc9a9e266e9b211cc2`）构建；唯一官方发布渠道：<https://github.com/TaoJinGe/Fan-Control/releases>（本版本：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.3.1>）。安装包与程序未数字签名（Windows 可能提示未知发布者），请只从官方 Release 附件下载并以 `SHA256SUMS.txt` 核对。

## 验证与边界

- **本地验证：** 87 个库单元测试通过（v0.3.0 发布时 85，本次新增 2 个滑块回归）；其中用真实 egui `Context` 驱动 Slider 完成指针按下→移动→释放，确认释放帧报告 `drag_stopped=true`、非拖动且触发一次目标提交；另有纯提交条件与千位分组/解析测试。`cargo fmt --check`、Clippy `-D warnings`、图标/token 检查与完整 release 构建通过。
- **真机范围：** 2026-12-19/20 在本机 HASEE N960SC 上已由受控程序验证 CPU 风扇 80% 实际降速、4 秒稳态学习与恢复固件自动；用户实际使用 v0.3.0 也已在 `fan_model.json` 学到多档位稳态点。v0.3.1 的修复在本地以真实 egui 指针事件回归与既有真机 Engine 写入验证分别覆盖；**新版本的真实鼠标拖动效果请用户在安装后确认**（代理桌面系统输入 API 不可用，未替用户操作鼠标）。
- **限制：** 最高 RPM 是本机实测稳态基线，不是厂商额定值；预计 RPM 是稳态估算，实际会随温度/老化等变化，并受已学习锚点质量影响。没有长期压力/多机误差统计；v0.3.1 未新增硬件协议、未降低任何安全下限。
- **未签名：** EXE 与安装程序仍无 Authenticode 代码签名；应用内更新会在官方来源 + 同 Release 校验和/大小 + 无无效签名的前提下才启动安装向导，并明确显示未签名。
