# 功能地图 — update（GitHub Releases 更新）

FLOW_ID：UPD_CHECK_001
功能名称：检测最新正式版并展示版本/更新说明
入口：设置页“检测更新”按钮；`Fan-Control.exe --update-check`；设置页打开不自动请求
触发点：`UpdateUi::start_check` → 后台线程 `UpdateClient::default().check()` → `UpdateEvent::CheckDone` → `UpdateUi::poll`
客户端文件：`src/app/update_ui.rs`、`src/app/settings_page.rs`、`src/update/mod.rs`、`src/cli.rs`
客户端函数或事件：`UpdateClient::check`、`get_json_limited`、`parse_release`、`parse_stable_tag`、`validate_asset_url`、`show_release`
API/服务端入口：`GET https://api.github.com/repos/TaoJinGe/Fan-Control/releases/latest`（Accept: GitHub JSON，User-Agent: Fan-Control/0.3.2，15s 超时、响应≤1MiB）
服务端核心文件：不适用（GitHub 托管）
数据影响：只读网络响应；内存 `last_outcome`/`UpdateState`（UpToDate/Available/NoRelease/Failed）；不写设置/文件/硬件
状态变化：Idle→Checking→Available（有新正式版且展示 installer/checksums 信息）/UpToDate/NoRelease/Failed；仅 available 且 installable 时“安装更新”按钮可用；非正式、draft、prerelease、非法资产 URL 被拒绝/忽略
关联功能：UPD_DOWNLOAD_002、UPD_INSTALL_003、UI_SETTINGS_003、INST_BUILD_004
风险等级：中（更新源信任）
验证方式：`parse_stable_tag`/`parse_release`/URL 白名单单测（12 个更新测试之一）；发布前真实 GUI 点击曾验证 GitHub 无 Release → `NoRelease`；2026-12-18 v0.1.0 发布后 `--update-check` 实测最新 v0.1.0 “已是最新正式版本”；2026-12-19 v0.2.0 发布后保留的 v0.1.0 构建 `--update-check`（exit 0）实测当前 v0.1.0、最新 v0.2.0、状态“发现新版本”、可自动安装 Setup-0.2.0（2,680,425字节）+ SHA256SUMS；官方 v0.2.0 返回“已是最新正式版本”。**v0.3.0 发布后**已安装 `Fan-Control 0.2.0 --update-check`（完整重定向，exit 0）实测：当前 v0.2.0、最新 v0.3.0、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.0.exe`（2,696,255字节）+ SHA256SUMS 并显示官方说明；官方下载的 `Fan-Control.exe 0.3.0 --update-check`（exit 0）返回最新 v0.3.0、“已是最新正式版本”
状态：已实现；真实 API 的 `NoRelease`、`UpToDate`（v0.1.0/v0.2.0/v0.3.0/v0.3.1/v0.3.2）与 `Available`（v0.1.0→v0.2.0、v0.2.0→v0.3.0、v0.3.0→v0.3.1、v0.3.1→v0.3.2，CLI）均已验证；设置页 GUI 的 Available 点击交互未由代理执行（用户自行在应用内验证）

v0.3.1 追加（2026-12-21）：正式 Release id `490707336`。已安装官方 `Fan-Control 0.3.0 --update-check`（完整重定向，exit 0）实测：当前 `v0.3.0`、最新正式版 `v0.3.1`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.1.exe`（2,696,780字节）+ `SHA256SUMS.txt` 并显示官方 v0.3.1 说明；官方下载的 `Fan-Control.exe 0.3.1 --version` 输出 `Fan-Control 0.3.1`（exit0），`--update-check`（exit0）返回当前/最新 `v0.3.1`、“已是最新正式版本”。官方 Setup 2,696,780字节 `1c544af366ee59fff0bf2dff910cc064f2538106ef370d677189e65a0fa3a347`、exe 6,646,784字节 `2a250d032d81456e026f61e7b78ac4b5122777cce83250d1cee5717b9f611210` 已下载复算并与 `SHA256SUMS.txt`/API digest一致；发布后说明资产4,925字节 `841dd76028c6f56a1ec8ac8fdd9c491fd840bda0d874e3b8eb81a3e6717b13ad` 与本地/Release body一致；均未签名。

v0.3.2 追加（2026-12-21）：正式 Release id `491104687`。已安装官方 `Fan-Control 0.3.1 --update-check`（完整重定向，exit0）实测：当前 `v0.3.1`、最新正式版 `v0.3.2`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.2.exe`（2,697,213字节）+ `SHA256SUMS.txt` 并显示官方 v0.3.2 说明；官方下载 `Fan-Control.exe 0.3.2 --version` 输出 `Fan-Control 0.3.2`（exit0），`--update-check`（exit0）返回当前/最新 `v0.3.2`、“已是最新正式版本”。官方 Setup 2,697,213字节 `038bec3f3d66b16fe311de9f7928d9a56dc9f74c13789652869c2303743b6ade`、exe 6,646,784字节 `3a680e837f38f1d8664894c59cf36b59f67cebd713d3bcad4a8bc87b63c244fe` 已下载复算并与 `SHA256SUMS.txt`/API digest一致；发布后说明资产4,734字节 `ac2797e61b78a3369bc0556bd6cb292a71d991271ba7969fc85b11e69b33e9d7` 与本地/Release body一致；均未签名。

FLOW_ID：UPD_DOWNLOAD_002
功能名称：下载并校验更新安装包（进度/大小/SHA-256/来源/签名状态）
入口：设置页“安装更新”/失败后“重新下载并校验” → `UpdateUi::start_install(dest_dir)`
触发点：后台线程 `download_and_verify(release, %APPDATA%\\Fan-Control\\updates\\vX.Y.Z, progress)`；`UpdateEvent::Progress/Downloaded`
客户端文件：`src/app/update_ui.rs`、`src/app/settings_page.rs`、`src/update/download.rs`、`src/update/verify.rs`
客户端函数或事件：`download_and_verify`、`download_and_verify_with_prefix`、`parse_sha256sums`、`find_checksum`、`verify_authenticode`、`SignatureStatus`
API/服务端入口：`GET` 同 Release 的 `SHA256SUMS.txt`（≤128KiB）与 `Fan-Control-Setup-vX.Y.Z.exe`（官方 GitHub Releases HTTPS 前缀）
服务端核心文件：不适用
数据影响：写 `%APPDATA%\\Fan-Control\\updates\\vX.Y.Z\\<name>.part`→原子 rename 为安装包；失败删除 part/无效文件；`VerifiedInstaller` 仅在成功返回；不写注册表
状态变化：Available→Downloading{received,total}（约每120ms/256KiB 进度）→Verifying→（Ok）触发 UPD_INSTALL_003 /（Err）Failed；进度条真实字节/百分比；缺校验条目/大小不符/哈希不符/非可信 URL/HTTP 错误/无效签名均失败且无残留
关联功能：UPD_CHECK_001、UPD_INSTALL_003
风险等级：高（下载执行链路的完整性/可信性）
验证方式：本地 HTTP 夹具测试：成功下载进度/最终哈希/无 part、哈希不匹配、大小不匹配、缺校验条目、不可信前缀、启动前篡改拒绝；Authenticode 测试验证当前测试 EXE 返回 Unsigned/Valid 且不 panic。2026-12-18 真实 Release `v0.1.0` 下载验证（临时示例，未提交）：从 GitHub 下载安装包 2,681,210 字节，SHA-256 与官方清单一致（`a16e5b2f…d214`），签名状态 Unsigned，记录进度事件并输出 `LIVE_UPDATE_VERIFY_OK`。2026-12-19 官方 `v0.2.0` 发布资产已下载复算匹配（exe6,590,976字节/Setup2,680,425字节，未签名）。**v0.3.0** 官方发布资产已下载复算：`Fan-Control.exe` 6,645,248字节 SHA-256 `148614ea4080f3ddd49ad0e3bc1332f118f4bace8db6d67e936f8eec1bd1c1c5`；`Fan-Control-Setup-0.3.0.exe` 2,696,255字节 `43ad50fc8e53eaa6f42342a3079c5756d9abcaa0c9f084a5e08ea881faa5143b`，均与 `SHA256SUMS.txt` 及 API digest 一致，未签名；更新后的说明资产7,639字节 SHA-256 `866ee75e900dd066ab9c6300b87037d6d45d5f0af3e1d8faa3083b7ada858bc6` 与本地/Release body一致
状态：已实现；夹具/单测通过，真实 Release（v0.1.0/v0.2.0/v0.3.0）下载/校验已验证；设置页 GUI 点击下载流程未由代理执行（用户自行在应用内验证）

FLOW_ID：UPD_INSTALL_003
功能名称：启动已校验的安装向导（再次校验 + UAC/ShellExecute）
入口：`UpdateEvent::Downloaded(Ok(VerifiedInstaller))` → `UpdateUi::poll` 在 UI 线程调用 `launch_installer`
触发点：`update::install::launch_installer(&VerifiedInstaller)`；设置页“InstallerLaunched”状态展示
客户端文件：`src/update/install.rs`、`src/app/update_ui.rs`、`src/app/settings_page.rs`
客户端函数或事件：`launch_installer`、`sha256_file`、`ShellExecuteW("runas", path, SW_SHOWNORMAL)`、`signature_note`
API/服务端入口：不适用（本地安装程序）
服务端核心文件：不适用
数据影响：只读校验安装包（大小+哈希后再核对）；启动 NSIS 安装向导；UI 状态 `InstallerLaunched{version,signature}`；不自动静默安装、不传外部路径
状态变化：Verifying→InstallerLaunched（显示 Valid 或 Unsigned 说明）或 Failed（校验/启动失败，不执行安装包）；安装器随后经 `SYS_EXIT_EVENT_008` 请求本应用安全退出并升级
关联功能：UPD_DOWNLOAD_002、SYS_EXIT_EVENT_008、INST_UPGRADE_002
风险等级：高（执行安装程序的最后门禁）
验证方式：单测 `launch_refuses_tampered_file_before_shell_execute`；正常启动安装器的真实调用仅由 GUI 安装器测试间接验证 ShellExecute 可用；真实 Release 当前版本无可用更新，未在应用内真实触发“检测到更新→下载→校验→点击安装→UAC→弹安装向导”
状态：已实现，前置校验单测验证；应用内真实更新安装流程（有更高版本时）仍待验证
