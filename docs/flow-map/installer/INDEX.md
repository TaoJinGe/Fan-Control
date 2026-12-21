# 功能地图 — installer（安装、升级、卸载、构建发布）

FLOW_ID：INST_INSTALL_001
功能名称：NSIS 四步图形安装向导（语言→位置→安装→完成）
入口：运行 `Fan-Control-Setup-0.3.2.exe`
触发点：`.onInit`（语言对话框/驱动枚举/默认路径）→ 自定义目录页 → Section Install → Finish 页
客户端文件：`installer/Fan-Control.nsi`、`assets/generated/fan-control.ico`、`src/settings.rs`（Language 读取）、`src/app/theme.rs`/`i18n.rs`（首次启动语言）
客户端函数或事件：`MUI_LANGDLL_DISPLAY`、`DirectoryPageCreate/Leave`、`DriveChanged`、`BrowsePath`、`CloseRunningApp`、`Section Install`、`MUI_FINISHPAGE_RUN`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：写 `$INSTDIR\Fan-Control.exe`、`Uninstall.exe`、开始菜单/桌面快捷方式、`HKLM\Software\Fan-Control`、卸载注册表、`HKCU\Software\Fan-Control\{InstallDir,InstallerLanguage,Language}`；不触碰 `%APPDATA%\Fan-Control`
状态变化：语言默认简体中文（无保存语言时 $LANGUAGE 2052）；目录默认 D: 优先→否则 C:→否则首个固定盘，固定 `\Program Files (x86)\Fan-Control`；下拉仅 C:/D:/...（5 个固定盘）；安装开始先安全关闭运行实例；完成页默认勾选启动，点击完成按勾选启动或仅关闭
关联功能：INST_UPGRADE_002、SYS_EXIT_EVENT_008、SAFE_SHUTDOWN_008、HW_PROBE_001
风险等级：高（系统安装/注册表/快捷方式）
验证方式：NSIS 3.13 编译通过；静默安装到临时目录；GUI 真机安装默认 D 盘：语言对话框截图（默认“中文(简体)”）、目录页 Edit 文本 `D:\Program Files (x86)\Fan-Control`、ComboBox `D:` 且 CB_GETCOUNT=5、Finish 页复选框 `BM_GETCHECK=1`、点击完成启动安装后的 exe；随后静默升级/卸载通过
状态：已实现，已真机验证（静默 + GUI 默认路径）

FLOW_ID：INST_UPGRADE_002
功能名称：覆盖升级（沿用旧目录、保留设置、运行中安全退出）
入口：再次运行安装程序（GUI 或 `/S`）
触发点：`.onInit` 读取 `HKLM\Software\Fan-Control\InstallDir` / `InstallDirRegKey`；Section Install 先 `CloseRunningApp`
客户端文件：`installer/Fan-Control.nsi`、`src/app/mod.rs`（退出事件）、`src/safety/actions.rs`（shutdown）
客户端函数或事件：`CloseRunningApp`（CreateEventW/SetEvent `Local\Fan-Control.RequestExit` + FindWindow/SendMessage WM_CLOSE + 轮询 30×500ms；超时 Abort）、`Engine::shutdown`、`attempt_exit`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：保留原 `$INSTDIR`（即使非默认盘）；覆盖程序文件/卸载器/快捷方式/注册表版本；保留 `%APPDATA%\Fan-Control\settings.json` 与用户曲线；不 taskkill
状态变化：检测旧 InstallDir→继续在该目录安装；运行中实例收到事件/WM_CLOSE→恢复固件自动并读回→关闭窗口→安装器继续；15 秒未退出→提示并中止安装；升级后可启动新 exe
关联功能：INST_INSTALL_001、SYS_EXIT_EVENT_008、SAFE_SHUTDOWN_008、UI_CLOSE_005
风险等级：高（升级期间硬件控制状态）
验证方式：真机临时路径静默升级运行中实例：安装器 2.1 秒退出 0，应用进程退出，settings.json 哈希不变，InstallDir 仍为旧目录；真机默认 GUI 安装后对运行中实例 `/S` 升级成功；未验证超时中止提示模态（代码路径，未真机触发）
状态：已实现，已真机验证（运行中升级）

FLOW_ID：INST_UNINSTALL_003
功能名称：标准 Windows 卸载（先安全关闭、清理自有文件/注册表、保留用户设置）
入口：设置→应用→卸载；开始菜单卸载快捷方式；`Uninstall.exe /S`
触发点：`un.onInit`（MUI_UNGETLANGUAGE）→ 确认页 → Section Uninstall → `un.CloseRunningApp`
客户端文件：`installer/Fan-Control.nsi`
客户端函数或事件：`un.CloseRunningApp`、`Section Uninstall`、`RMDir`、`DeleteRegKey/DeleteRegValue`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：删除 `$INSTDIR\Fan-Control.exe`、`Uninstall.exe`（`RMDir` 仅空目录）；开始菜单文件夹/桌面快捷方式；`HKCU\...\Run\Fan-Control`；`HKCU\Software\Fan-Control`、`HKLM\...\Uninstall\Fan-Control`、`HKLM\Software\Fan-Control`；保留 `%APPDATA%\Fan-Control`
状态变化：运行中实例先安全退出（同 INST_UPGRADE_002，超时 Abort 不强杀）→清理；卸载完成后再安装为全新安装
关联功能：INST_UPGRADE_002、SYS_EXIT_EVENT_008、SAFE_SHUTDOWN_008
风险等级：中（用户数据删除边界）
验证方式：真机临时路径卸载运行中实例：退出码 0、进程退出、安装目录/快捷方式/卸载与 HKLM/HKCU 键删除、settings.json 仍存在；默认路径安装后 `/S` 卸载同样清理；GUI 卸载确认页未单独截图但使用标准 MUI 页面
状态：已实现，已真机验证（静默卸载 + 运行中）

FLOW_ID：INST_BUILD_004
功能名称：可重复构建、测试、打包与发布流程
入口：`scripts/build.ps1`、`scripts/check.ps1`、`scripts/release.ps1`；GitHub Actions `ci.yml`/`release.yml`；`tools/icon-gen --check`
触发点：手动本地运行 / push 分支 / PR / 手动 CI / 推 tag vX.Y.Z（最后一项需授权）
客户端文件：`scripts/build.ps1`、`scripts/check.ps1`、`scripts/release.ps1`、`.github/workflows/ci.yml`、`.github/workflows/release.yml`、`tools/icon-gen/src/main.rs`、`Cargo.toml`、`build.rs`
客户端函数或事件：`cargo fmt --check`、`cargo clippy -D warnings`、`cargo test --locked`、`cargo build --release --locked`、`makensis /DVERSION=<ver> installer/Fan-Control.nsi`、`Get-FileHash`、`gh release create`
API/服务端入口：`https://api.github.com/repos/TaoJinGe/Fan-Control/releases`（仅 release.ps1 -Publish 或 tag 工作流）
服务端核心文件：不适用
数据影响：`target/release/Fan-Control.exe`→`dist/Fan-Control.exe`；`dist/Fan-Control-Setup-0.3.2.exe`；`dist/SHA256SUMS.txt`（exe+setup 哈希）；`dist/RELEASE_NOTES-v0.3.2.md`；tag/Release 仅在显式授权时创建
状态变化：check 失败即停止→不打包；构建成功→sha256 清单；release.ps1 无 `-Publish` 仅预检不发布；`-Publish` 要求干净 main==origin/main、tag 不存在，成功后上传4资产并校验远程
关联功能：UPD_CHECK_001、UPD_DOWNLOAD_002、INST_INSTALL_001
风险等级：高（发布动作不可逆；工作流有 contents:write）
验证方式：v0.1.0：`release.ps1 -Publish` 完成构建/打标签/推送但 REST 创建 Release 因 PS 5.1 JSON 编码失败，随后 tag 触发 `release.yml` 成功创建 Release；CI run `50215613065`、Release run `50215734920` 均 success。v0.2.0：提交 `75259ac` → CI run `50425829183` success，tag `v0.2.0` → Release run `50426683336` success，正式 Release `488684515`，76 tests。v0.3.0：版本递增至 0.3.0，本地 `scripts/build.ps1` 全量通过（**85 tests**、fmt、Clippy 0 警告、敏感扫描无命中、release 构建、makensis、SHA256SUMS）；提交 `5b692b1` 推 main，CI run `50465954504` success；annotated tag `v0.3.0`（tag object `b3b4d6f1`→commit `5b692b1`）→Release run `50466958257` success，正式 Release `488925409`（非draft/prerelease），上传4个官方Actions资产；下载官方 exe 6,645,248字节/Setup 2,696,255字节复算 SHA-256 与 `SHA256SUMS.txt`、API digest 一致（见 build-release.md 第9节）；`release.ps1` 修复版仍未重新执行 `-Publish`（采用 tag→release.yml 路径）
状态：已实现；本地全量构建、CI/Release Actions 与正式发布 v0.1.0、v0.2.0、v0.3.0、v0.3.1、v0.3.2 均已验证；新版本标签由 CI 构建发布，无需重新运行 `release.ps1 -Publish`

v0.3.1 追加（2026-12-21）：用户实测 v0.3.0 后明确授权发布补丁并关闭旧实例复测。提交 `e75f14a` 推 main；CI run `50726792818` success（87 tests）；annotated tag `v0.3.1`（tag object `64657d66`→commit `e75f14a`）→Release run `50728031231` success，正式 Release `490707336`（非draft/prerelease），上传4资产；官方 exe 6,646,784字节/Setup 2,696,780字节复算与 `SHA256SUMS.txt`/API digest一致（Setup `1c544af3…a347`、exe `2a250d03…1210`），未签名；发布后替换说明资产4,925字节 `841dd760…13ad`，本地/Release body逐字一致，标签/安装包/exe/SUMS未移动或改动。已安装官方 v0.3.0 CLI 检测到 v0.3.1 Available（exit0，可自动安装 Setup 2,696,780字节+SUMS），官方 v0.3.1 CLI 返回 AlreadyLatest。代理未执行GUI内点击更新安装。

v0.3.2 追加（2026-12-21）：用户实测 v0.3.1关闭趋势仍有滚动条后明确授权发布补丁/截图复测。提交 `c997641` 推main；CI run `50788078320` success（88 tests）；annotated tag `v0.3.2`（tag object `379df1c2`→commit `c997641`）→Release run `50789522956` success，正式Release `491104687`（非draft/prerelease），4资产；官方Setup 2,697,213字节 `038bec3f…b6ade`/exe 6,646,784字节 `3a680e83…c44fe`复算与 `SHA256SUMS.txt`/API digest一致，未签名；发布后替换说明资产4,734字节 `ac2797e6…e9d7`（初始4,346字节 `add12a45…367b`），body/本地一致，标签/安装包/exe/SUMS未改。旧官方v0.3.1 CLI检测到v0.3.2 Available（exit0，Setup2,697,213字节+SUMS），官方v0.3.2 CLI返回AlreadyLatest。代理未执行GUI内点击更新安装。
