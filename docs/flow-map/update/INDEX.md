# 功能地图 — update（GitHub Releases 更新）

FLOW_ID：UPD_CHECK_001
功能名称：检测最新正式版并展示版本/更新说明
入口：设置页“检测更新”按钮；`Fan-Control.exe --update-check`；设置页打开不自动请求
触发点：`UpdateUi::start_check` → 后台线程 `UpdateClient::default().check()` → `UpdateEvent::CheckDone` → `UpdateUi::poll`
客户端文件：`src/app/update_ui.rs`、`src/app/settings_page.rs`、`src/update/mod.rs`、`src/cli.rs`
客户端函数或事件：`UpdateClient::check`、`get_json_limited`、`parse_release`、`parse_stable_tag`、`validate_asset_url`、`show_release`
API/服务端入口：`GET https://api.github.com/repos/TaoJinGe/Fan-Control/releases/latest`（Accept: GitHub JSON，User-Agent: Fan-Control/0.1.0，15s 超时、响应≤1MiB）
服务端核心文件：不适用（GitHub 托管）
数据影响：只读网络响应；内存 `last_outcome`/`UpdateState`（UpToDate/Available/NoRelease/Failed）；不写设置/文件/硬件
状态变化：Idle→Checking→Available（有新正式版且展示 installer/checksums 信息）/UpToDate/NoRelease/Failed；仅 available 且 installable 时“安装更新”按钮可用；非正式、draft、prerelease、非法资产 URL 被拒绝/忽略
关联功能：UPD_DOWNLOAD_002、UPD_INSTALL_003、UI_SETTINGS_003、INST_BUILD_004
风险等级：中（更新源信任）
验证方式：`parse_stable_tag`/`parse_release`/URL 白名单单测（17 个更新测试之一）；真实 `--update-check` 与真实 GUI 点击：GitHub 返回无 Release → `NoRelease` 文案“GitHub Releases 上还没有正式发布版本”；未发布正式版故 Available/UpToDate 分支仅单测（无法真实触发）
状态：已实现，真实 API `NoRelease` 已验证；正式发布场景未授权未验证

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
验证方式：本地 HTTP 夹具测试：成功下载进度/最终哈希/无 part、哈希不匹配、大小不匹配、缺校验条目、不可信前缀、启动前篡改拒绝；`--update-check` 真实 API NoRelease；真实 Release 下载未授权未验证；Authenticode 测试验证当前测试 EXE 返回 Unsigned/Valid 且不 panic
状态：已实现，夹具/单测验证；真实 Release 未验证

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
验证方式：单测 `launch_refuses_tampered_file_before_shell_execute`；正常启动安装器的真实调用因无 Release 仅由 GUI 安装测试间接验证 ShellExecute 可用；未在应用内真实触发“检测到更新→下载→校验→弹安装向导”
状态：已实现，前置校验单测验证；应用内真实更新安装流程未授权未验证
