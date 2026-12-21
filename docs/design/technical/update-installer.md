# 更新与安装程序（已实现）

## 1. 应用内更新（唯一渠道 GitHub Releases）

- API：`https://api.github.com/repos/TaoJinGe/Fan-Control/releases/latest`（`UpdateClient::default()`；`--update-check` CLI 同样使用）。仅接受非 `draft`、非 `prerelease` 的**正式**语义化版本标签（`vMAJOR.MINOR.PATCH`，拒绝预发布/构建元数据/前导零）。`SemVer` 数值比较；`available = latest > current`（`env!("CARGO_PKG_VERSION")`）。
- 超时 15s（连接/读取）；响应体上限 1 MiB（`get_json_limited`）；`ureq 2.12` 使用 rustls `tls` feature（曾验证 native-tls 未配置时无 TLS backend，已改用 `tls`）。错误映射：404 → `NoRelease`；其它 HTTP → `Http(code)`；传输错误 → `Network`；超限/JSON 无效 → `Parse`。
- 资产筛选（`parse_release`）：安装包名必须精确为 `Fan-Control-Setup-{version}.exe`；校验文件必须为 `SHA256SUMS.txt`；`validate_asset_url` 要求 `browser_download_url` 必须以 `https://github.com/TaoJinGe/Fan-Control/releases/download/{tag}/` 开头且后缀等于资产名（无 `/`、`\`、`..`、空白）。非法 URL 的资产被忽略（不当作可安装包）。`installable = installer.is_some() && checksums.is_some()`。
- 下载校验 `update::download::download_and_verify(release, dest_dir, progress)`：
  1. 目录：`%APPDATA%\Fan-Control\updates\vX.Y.Z\`（`settings::data_dir()/updates/v{version}`）；
  2. 下载同 Release 的 `SHA256SUMS.txt`（≤128 KiB），`parse_sha256sums` 解析 `<64hex>  <filename>`（兼容 `*filename`/单空格/CRLF）；取安装包对应哈希，缺失即失败；
  3. 流式 GET 安装包到 `{name}.part`，边写边算 SHA-256，按约 120ms / 256 KiB / 完成时发送进度回调；累计超过声明大小立即失败；
  4. 字节数必须等于 Release asset.size（若 >0）与 Content-Length；SHA-256 必须匹配（大小写不敏感）；
  5. `fs::rename` 原子落盘（清理旧同名文件），删除 `.part`；
  6. `verify_authenticode`（WinVerifyTrust，`WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL`）：`Valid` 放行；`Unsigned`（`TRUST_E_NOSIGNATURE/SUBJECT_FORM_UNKNOWN/PROVIDER_UNKNOWN`）放行并在 UI 如实标注；`Invalid(code)` 删除文件并返回 `Signature` 错误。
  7. 失败路径统一清理 `.part`；返回类型只有成功才包含 `VerifiedInstaller { path, file_name, version, tag, sha256, size, signature }`。
- 启动 `update::install::launch_installer(&VerifiedInstaller)`：重新检查文件大小与 SHA-256 与校验时一致（防止下载后被替换），再用 `ShellExecuteW(None, "runas", path, ..., SW_SHOWNORMAL)` 弹出 NSIS 向导（触发 UAC；`<=32` 视为失败）。仅由设置页用户点击“安装更新”触发的线程在 `Downloaded(Ok)` 后调用；UI 状态 `InstallerLaunched{version, signature}` 显示安装包是否签名。**下载/校验失败绝不调用**。
- 信任模型与限制：官方 GitHub Releases HTTPS + 同 Release 校验和 + 文件大小 + 无无效签名；未配置代码签名证书，v0.1.0、v0.2.0、v0.3.0、v0.3.1 与 v0.3.2 构建均为未数字签名（`SignatureStatus::Unsigned`）。签名只表示 Authenticode 状态，不替代校验和来源。
- UI：`src/app/update_ui.rs`（见 `ui.md`）。2026-12-18 正式发布 `v0.1.0` 后用 `dist/Fan-Control.exe --update-check` 实测识别最新正式版 `v0.1.0`、状态“已是最新正式版本”（`available=false`）；随后用临时示例程序对真实 Release 执行 `download_and_verify`，成功下载并校验官方安装包（2,681,210 字节，SHA-256 `a16e5b2fe997eb87ae9616adc04d225a0e1c6af33165f92efaf70c8c10e1d214`，`signature=Unsigned`，含进度事件，输出 `LIVE_UPDATE_VERIFY_OK`）。**2026-12-19 正式发布 `v0.2.0` 后**，用版本递增前保留的 `Fan-Control 0.1.0` 构建运行 `--update-check`（exit 0）实测：当前 `v0.1.0`、最新正式版 `v0.2.0`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.2.0.exe`（2,680,425 字节）+ `SHA256SUMS.txt`，并显示真实更新说明；官方下载的 `Fan-Control.exe 0.2.0 --update-check`（exit 0）返回“已是最新正式版本”。**2026-12-19 正式发布 `v0.3.0` 后**：已安装的 `Fan-Control 0.2.0 --update-check`（完整重定向，exit 0）返回当前 `v0.2.0`、最新正式版 `v0.3.0`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.0.exe`（2,696,255字节）+ `SHA256SUMS.txt` 并显示真实更新说明；官方下载的 `Fan-Control.exe 0.3.0 --update-check`（exit 0）返回当前/最新 `v0.3.0`、“已是最新正式版本”。**设置页 GUI 的“发现新版本→点击安装更新→下载进度→点击安装→UAC→NSIS 向导并升级”完整鼠标点击交互仍未由代理执行**（由用户自行在应用内验证）；下载/校验/失败/签名/启动前再校验由真实 Release 校验、`src/update/tests.rs` 的本地 HTTP 夹具与单元测试覆盖：
  - 成功下载：进度事件、最终字节数、SHA-256、文件落盘、无 `.part`、签名状态不得谎报 Valid；
  - 哈希不匹配、大小不匹配、缺安装包校验条目、非可信前缀 → 正确错误类型且无残留安装包/.part；
  - 发行 JSON：正式版本解析、非法 URL 资产被忽略、prerelease/draft/非正式 tag 被拒绝；
  - 启动前篡改文件 → `launch_installer` 在 ShellExecute 之前拒绝（`Checksum` 错误）。
- **2026-12-21 正式发布 v0.3.1 后**：已安装官方 `Fan-Control 0.3.0 --update-check`（完整重定向，exit 0）返回当前 `v0.3.0`、最新正式版 `v0.3.1`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.1.exe`（2,696,780字节）+ `SHA256SUMS.txt` 并显示 v0.3.1 官方说明；官方下载的 `Fan-Control.exe 0.3.1 --update-check`（exit 0）返回当前/最新 `v0.3.1`、“已是最新正式版本”。应用内 GUI 点击安装→UAC→NSIS 升级仍由用户验证；代理关闭旧实例时确认固件自动两路100%。
- **2026-12-21 正式发布 v0.3.2 后**：已安装官方 `Fan-Control 0.3.1 --update-check`（完整重定向，exit 0）返回当前 `v0.3.1`、最新正式版 `v0.3.2`、状态“发现新版本”、可自动安装 `Fan-Control-Setup-0.3.2.exe`（2,697,213字节）+ `SHA256SUMS.txt` 并显示 v0.3.2 官方说明；官方下载的 `Fan-Control.exe 0.3.2 --update-check`（exit 0）返回当前/最新 `v0.3.2`、“已是最新正式版本”。应用内GUI点击更新安装及真实鼠标滚轮验收仍由用户确认。

## 2. NSIS 安装程序 `installer/Fan-Control.nsi`

工具：NSIS 3.13（本机安装；脚本用 UTF-8 BOM 保存）。`scripts/build.ps1` 调 `makensis /DVERSION=<version> installer\Fan-Control.nsi`；产物 `dist/Fan-Control-Setup-<version>.exe`（约 2.68 MB）。EXE/卸载器图标均用 `assets/generated/fan-control.ico`；`ManifestDPIAware true`、`RequestExecutionLevel admin`、`SetRegView 64`、Unicode。

### 页面顺序与语言

1. `.onInit` 中 `MUI_LANGDLL_DISPLAY`（`MUI_LANGDLL_ALWAYSSHOW`）：**首先显示语言选择对话框**（LangDLL，简体中文/English 下拉）；无历史选择时先 `StrCpy $LANGUAGE 2052` 强制默认简体中文；`MUI_LANGDLL_REGISTRY_*` 保存到 `HKCU\Software\Fan-Control\InstallerLanguage`，已保存语言作为下次默认。选择结果写入 `HKCU\Software\Fan-Control\Language`（2052→`zh-CN`，1033→`en-US`），应用首次启动读取。
2. 自定义目录页（`Page custom DirectoryPageCreate DirectoryPageLeave`）：`MUI_HEADER_TEXT` 的标题/副标题/说明通过 LangString 切换；路径 Edit、盘符 ComboBox、浏览按钮、可用空间 Label。
   - `.onInit` 用 `${GetDrives} "HDD" DriveEnumCallback` 枚举固定本地磁盘（含 `C:\`、`D:\`... 存入 `$DriveList`）；默认盘优先 `D:`，否则 `C:`，否则第一块固定盘；没有旧安装时 `$INSTDIR = <drive>\Program Files (x86)\Fan-Control`。
   - 组合框只加入去掉反斜线的 `"C:"`/`"D:"` 等（`StrCpy $R2 $R1 2`）；切换盘符（`nsDialogs::OnChange`）时路径重置为 `<drive>\Program Files (x86)\Fan-Control`；浏览使用 `nsDialogs::SelectFolderDialog` 并同步组合框/空间标签。${DriveSpace} 显示 MB 可用空间。
   - 离开页校验：路径长度 <4 或裸盘符根目录拒绝；`CreateDirectory` 并在失败时显示错误并 Abort；成功写 `$INSTDIR`。
   - 升级默认沿用旧目录：`InstallDirRegKey HKLM "Software\Fan-Control" "InstallDir"` + `.onInit` 读取旧 InstallDir；即使不是默认 D 盘也沿用。
3. 安装页（`MUI_PAGE_INSTFILES`）：Section `Install` 首先 `Call CloseRunningApp`（见下）→ `SetOutPath "$INSTDIR"`；`File "..\dist\Fan-Control.exe"`；`WriteUninstaller "$INSTDIR\Uninstall.exe"`。
   - 快捷方式：`$SMPROGRAMS\Fan-Control\Fan-Control.lnk`、`卸载 Fan-Control.lnk`（English 为 Uninstall Fan-Control）、桌面 `Fan-Control.lnk`（图标来自 exe 内嵌 ICO）。`CreateShortCut` 指向 exe。
   - 注册表：`HKLM\Software\Fan-Control` `InstallDir`、`Version`；`HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall\Fan-Control`：`DisplayName=Fan-Control 风扇控制`、`DisplayVersion`、`Publisher=TaoJinGe`、`InstallLocation`、`DisplayIcon`、`UninstallString`/`QuietUninstallString`、`NoModify=1`、`NoRepair=1`；`HKCU\Software\Fan-Control` `InstallDir`、`InstallerLanguage`、`Language`。不写/不清 `%APPDATA%\Fan-Control` 设置。
4. 完成页（`MUI_PAGE_FINISH`）：`MUI_FINISHPAGE_RUN "$INSTDIR\Fan-Control.exe"`，复选框文案 `$(FINISH_RUN)` = “启动 Fan-Control（风扇控制）” / “Launch Fan-Control”，**默认勾选**（未定义 `NOTCHECKED`）。取消勾选后仅关闭向导；保持勾选点击完成立即启动软件。

### 安全关闭运行中的 Fan-Control

`CloseRunningApp`（安装与卸载共用逻辑）：用 NSIS `System::Call` 创建/打开命名事件 `Local\Fan-Control.RequestExit`（`CreateEventW` manual reset）并 `SetEvent`（应用的后台监视线程收到后设置退出标志、唤醒 UI 并走 `attempt_exit`：停止/恢复固件自动并读回确认后才关闭窗口）；同时 `FindWindow "" "Fan-Control"` 发 `WM_CLOSE` 作为可见窗口的辅助。随后每 500ms 轮询 `FindWindow` 最多 30 次（15s）；进程未退出→`MessageBox MB_ICONSTOP` 显示 `$(CLOSE_TIMEOUT)` 并 `Abort`（中止安装，不 taskkill、不绕过恢复确认）。恢复失败时应用自身会保持窗口打开并显示错误模态，安装器等待超时后中止；不损坏现有安装。卸载器同样 `un.CloseRunningApp`。

### 卸载（标准 Windows 卸载）

`MUI_UNPAGE_CONFIRM`（`MUI_UNCONFIRMPAGE_TEXT_TOP=$(UNINSTALL_CONFIRM)`）→ `MUI_UNPAGE_INSTFILES`；`un.onInit` 用 `MUI_UNGETLANGUAGE` 沿用已选安装语言。`Section "Uninstall"`：`un.CloseRunningApp` → 删除 `Fan-Control.exe`、`Uninstall.exe`、`RMDir "$INSTDIR"`（不递归删除非本程序文件）；`RMDir /r "$SMPROGRAMS\Fan-Control"`；删除桌面快捷方式；删除 `HKCU\...\Run\Fan-Control`；删除 `HKCU\Software\Fan-Control`、`HKLM\...\Uninstall\Fan-Control`、`HKLM\Software\Fan-Control`。**保留 `%APPDATA%\Fan-Control` 用户设置（含 settings.json 与曲线）**。

## 3. 已验证记录（2026-12-18 v0.1.0 安装测试；2026-12-19 v0.2.0/v0.3.0；2026-12-21 v0.3.1/v0.3.2 发布核验）

- 构建：`makensis` 3.13，输出 3 pages/2 language tables；release exe 6,592,512 字节；安装包 2,680,119 字节。
- 正式 Release（Actions 构建）为 `Fan-Control-Setup-0.1.0.exe` 2,681,210 字节 / SHA-256 `a16e5b2fe997eb87ae9616adc04d225a0e1c6af33165f92efaf70c8c10e1d214`；本机 `dist/` 产物为 2,680,119 字节（独立构建，均未签名）。
- v0.2.0 正式 Release（Actions 构建，run `50426683336`）：`Fan-Control-Setup-0.2.0.exe` 2,680,425 字节 / SHA-256 `f20bc29d2efd9b424600ba148a53760e1c5a1e80a4494d16c241587d7d493712`；`Fan-Control.exe` 6,590,976 字节 / SHA-256 `755b31e8c54560b521c176d3e58445adfb3661c8a8dad7f71c1bce2ab884b33f`。本地下载后复算与 Release `SHA256SUMS.txt` 及 API digest 一致；均未签名。v0.2.0 未重新进行 NSIS 安装/升级/卸载真机点击（安装器脚本自 v0.1.0 后未改动；以上 v0.1.0 安装/升级/卸载行为为最近一次真机实测）。
- v0.3.0 正式 Release（Actions 构建，Release run `50466958257`，Release id `488925409`）：`Fan-Control-Setup-0.3.0.exe` 2,696,255 字节 / SHA-256 `43ad50fc8e53eaa6f42342a3079c5756d9abcaa0c9f084a5e08ea881faa5143b`；`Fan-Control.exe` 6,645,248 字节 / SHA-256 `148614ea4080f3ddd49ad0e3bc1332f118f4bace8db6d67e936f8eec1bd1c1c5`。下载后复算与 Release `SHA256SUMS.txt`、API digest 一致，均未签名。v0.3.0 未重新进行 NSIS 安装/升级/卸载真机点击（安装器脚本未改动；GUI 内更新流程由用户验证）。
- v0.3.1 正式 Release（Actions构建，Release run `50728031231`，Release id `490707336`）：`Fan-Control-Setup-0.3.1.exe` 2,696,780字节 SHA-256 `1c544af366ee59fff0bf2dff910cc064f2538106ef370d677189e65a0fa3a347`；`Fan-Control.exe` 6,646,784字节 `2a250d032d81456e026f61e7b78ac4b5122777cce83250d1cee5717b9f611210`；发布后替换的 `RELEASE_NOTES-v0.3.1.md` 4,925字节 `841dd76028c6f56a1ec8ac8fdd9c491fd840bda0d874e3b8eb81a3e6717b13ad`。下载复算与 `SHA256SUMS.txt`/API digest一致，均未签名；GUI内更新安装点击由用户验证。
- v0.3.2 正式 Release（Actions构建，Release run `50789522956`，Release id `491104687`）：`Fan-Control-Setup-0.3.2.exe` 2,697,213字节 `038bec3f3d66b16fe311de9f7928d9a56dc9f74c13789652869c2303743b6ade`；`Fan-Control.exe` 6,646,784字节 `3a680e837f38f1d8664894c59cf36b59f67cebd713d3bcad4a8bc87b63c244fe`；发布后替换的 `RELEASE_NOTES-v0.3.2.md` 4,734字节 `ac2797e61b78a3369bc0556bd6cb292a71d991271ba7969fc85b11e69b33e9d7`。下载复算与 `SHA256SUMS.txt`/API digest一致，均未签名；GUI内更新安装点击由用户验证。
- 静默安装到临时目录（`/S /D=<临时目录>\Fan-Control`）：exit 0；`Fan-Control.exe`、`Uninstall.exe` 存在；`HKLM\Software\Fan-Control` InstallDir/Version、卸载项、`HKCU\Software\Fan-Control` Language/InstallerLanguage 正确；桌面与开始菜单快捷方式存在。
- **运行中静默升级**（先启动已安装 exe，再运行 `/S` 无 `/D`）：安装器读取旧 InstallDir；2.1 秒完成；应用进程退出（收到退出事件并安全退出）；settings.json 哈希前后一致（保留设置）；安装后仍为原目录。
- **运行中卸载**：先启动已安装 exe，再运行 `Uninstall.exe /S`：exit 0；应用进程退出；安装目录/桌面快捷方式/开始菜单目录/卸载注册表/HKLM/HKCU Fan-Control 键均删除；settings.json 仍存在。
- **GUI 向导（默认路径真机安装）**：启动安装器后首个可见顶层窗口为 `#32770` 语言对话框（PrintWindow 截图 `docs/images/installer-language.png`，下拉显示“中文(简体)”）；点击 OK 后为自定义目录页（`installer-directory.png`）：路径 Edit 文本 `D:\Program Files (x86)\Fan-Control`，ComboBox 显示 `D:`，`CB_GETCOUNT=5`（C/D/E/F/G 五个固定盘，仅显示字母+冒号），可用空间 106884 MB。发送 `WM_COMMAND IDOK` 后开始安装并到达完成页（`installer-finish.png`）：窗口 title `Fan-Control 安装 `，按钮文案“完成(&F)”，复选框“启动 Fan-Control（风扇控制）”的 `BM_GETCHECK=1`（默认勾选）。点击完成后安装的 `D:\Program Files (x86)\Fan-Control\Fan-Control.exe` 进程启动（MainWindowTitle `Fan-Control`）。随后对其运行 `/S` 静默升级成功，再用 `Uninstall.exe /S` 卸载，目录/快捷方式/注册表清理完毕。
- 未验证：签名（未签名，如实披露）；标准 Windows 设置界面的卸载入口点击（注册表项已验证）；从普通（非管理员）用户会话的 UAC 交互流（本机测试在已提升 PowerShell 中运行）；静默安装无 `/D` 时默认路径（脚本默认按 `$PROGRAMFILES32\Fan-Control` 由 NSIS 决定；GUI 默认路径已实测）。
