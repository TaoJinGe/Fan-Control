# Fan-Control v0.3.2 更新说明

发布日期：2026-12-21。首页滚动条修复补丁：关闭“实时趋势”后，默认窗口的监控首屏完整显示，不再出现右侧滚动条或轻微上下滚动；开启实时趋势（或把窗口缩到放不下卡片）时，仍可正常上下滚动。

## 修复

- **关闭实时趋势时首页不再有多余滚动条**：v0.3.1 在所有页面/状态下都使用纵向 `ScrollArea`。即使“设置 → 仪表盘显示 → 实时趋势”已关闭、首屏卡片已经能够完整显示，滚动区仍会保留右侧滚动条并允许轻微上下滚动。
- v0.3.2 在**监控首页（Dashboard）且 `show_trends=false`、当前可用内容高度足够显示首屏（≥650px）**时，直接绘制仪表盘，**不创建纵向 `ScrollArea`**：右侧无滚动条，也不会轻微上下滚动。顶部标题栏/底部状态栏、警告条、温度/内存卡片、控制条、完整的风扇卡片与滑块保持原布局。
- **设置中重新打开实时趋势**时立即恢复原可滚动布局：底部两张 120 秒趋势图照常显示，页面可上下滚动查看。
- 窗口被主动缩小到不足以容纳关闭趋势后的首屏（监控内可用高度低于 650px，约相当于窗口内部高度小于约 805px）时，会自动回退为可滚动，避免卡片内容被裁掉；默认内部尺寸 `1180×820` 可完整容纳。曲线页和非首页页面始终保留滚动；警告提示条行为不变。
- 不改变温度刷新、风扇写入/安全下限、转速自校准模型、设置 schema 或已学数据。升级保留 `settings.json` 与 `fan_model.json`（含所有已学习档位锚点）。

## 下载（Windows x64）

- **推荐：** [`Fan-Control-Setup-0.3.2.exe`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.3.2/Fan-Control-Setup-0.3.2.exe) — NSIS 安装向导，2,697,213 字节；SHA-256 `038bec3f3d66b16fe311de9f7928d9a56dc9f74c13789652869c2303743b6ade`。
- [`Fan-Control.exe`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.3.2/Fan-Control.exe) — 单文件绿色版，不依赖额外运行库，6,646,784 字节；SHA-256 `3a680e837f38f1d8664894c59cf36b59f67cebd713d3bcad4a8bc87b63c244fe`。
- [`SHA256SUMS.txt`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.3.2/SHA256SUMS.txt) — 官方安装包与绿色版的 SHA-256 校验和（176 字节；文件本身 SHA-256 `048e88a3df8591e010cc87057e7d18a3cff2bfbc9c8936f5664cce25f80513ec`）；下载后请对照核对。
- [`RELEASE_NOTES-v0.3.2.md`](https://github.com/TaoJinGe/Fan-Control/releases/download/v0.3.2/RELEASE_NOTES-v0.3.2.md) — 本更新说明。

官方资产由 GitHub Actions 从标签 `v0.3.2`（提交 `c9976418ddb714f85e590397bb2fc6d89808f632`）构建；唯一官方发布渠道：<https://github.com/TaoJinGe/Fan-Control/releases>（本版本：<https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.3.2>）。安装包与程序未数字签名（Windows 可能提示未知发布者），请只从官方 Release 附件下载并以 `SHA256SUMS.txt` 核对。

## 更新

- 从 v0.3.1 升级：设置 → 版本与更新 → 检测更新；应显示 v0.3.2，点击“安装更新”下载并校验 `Fan-Control-Setup-0.3.2.exe` 与 `SHA256SUMS.txt` 后才弹出安装向导。
- 安装程序会先请求旧实例恢复固件自动并安全退出；超时中止安装，不强杀进程。升级沿用原安装目录并保留用户设置与 `fan_model.json`。

## 验证与边界

- **本地验证：** 全库 **88 passed**（v0.3.1 的 87 项 + 新增 `dashboard_without_trends_has_no_scroll_area_when_first_screen_fits`）；`cargo fmt --check`、Clippy `-D warnings`、图标/token 检查与完整 release 构建通过。策略单测覆盖：关闭趋势且高度充足→不创建滚动区；开启趋势→始终可滚动；设置/曲线页→始终可滚动；窗口缩小到阈值以下→回退可滚动。
- **真机界面：** 使用 v0.3.2 构建，在隔离的用户设置副本（`show_trends=false`）下捕获关闭趋势的默认尺寸自动模式画面，检查右侧无滚动条/完整首屏；另以 `show_trends=true` 同尺寸捕获首屏（趋势图在其下方折叠区），策略单测确认仍走原 `ScrollArea` 可滚动分支（v0.3.1 已支持趋势图上下滚动）。代理只观察静态首屏截图，**未以真实鼠标滚轮滚动或拖动窗口验证开趋势画面/缩放边界**，最终体验由用户安装后确认。
- **既有边界不变：** EXE/安装程序未签名；最高 RPM 为实测稳态基线，不是厂商额定值；手动滑块安全下限、轮询读回与回退保留；未新增硬件接口。代理未代替用户执行应用内 GUI 更新点击。
