; Fan-Control 风扇控制 Windows 安装程序（NSIS 3.x / MUI2，Unicode）
; 构建：makensis /DVERSION=0.1.0 installer\Fan-Control.nsi
; 输入：..\dist\Fan-Control.exe（已构建的 release exe）
; 输出：..\dist\Fan-Control-Setup-<版本>.exe
; 需要管理员权限写入 Program Files 与 HKLM 卸载项；安装包本身未数字签名。

Unicode true
ManifestDPIAware true
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "nsDialogs.nsh"
!include "LogicLib.nsh"

!ifndef VERSION
  !define VERSION "0.1.0"
!endif

!define APP_NAME "Fan-Control"
!define APP_NAME_ZH "Fan-Control 风扇控制"
!define INSTALL_DIR_NAME "Fan-Control"
!define APP_EXE "Fan-Control.exe"
!define APP_PUBLISHER "TaoJinGe"
!define APP_REG_KEY "Software\Fan-Control"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Fan-Control"
!define SOURCE_EXE "..\dist\Fan-Control.exe"
!define SOURCE_ICON "..\assets\generated\fan-control.ico"
!define EXIT_EVENT "Local\Fan-Control.RequestExit"

Name "${APP_NAME}"
OutFile "..\dist\Fan-Control-Setup-${VERSION}.exe"
InstallDir "$PROGRAMFILES32\${INSTALL_DIR_NAME}"
InstallDirRegKey HKLM "${APP_REG_KEY}" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
ShowInstDetails hide
ShowUninstDetails hide
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=2052 "ProductName" "Fan-Control 风扇控制"
VIAddVersionKey /LANG=2052 "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=2052 "FileDescription" "Fan-Control 安装程序"
VIAddVersionKey /LANG=2052 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=2052 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=2052 "LegalCopyright" "MIT License"
VIAddVersionKey /LANG=1033 "ProductName" "Fan-Control"
VIAddVersionKey /LANG=1033 "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=1033 "FileDescription" "Fan-Control Setup"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "MIT License"

!define MUI_ICON "${SOURCE_ICON}"
!define MUI_UNICON "${SOURCE_ICON}"
!define MUI_ABORTWARNING

; 安装器语言对话框：始终显示作为第一步；默认简体中文（无已保存选择时）。
!define MUI_LANGDLL_REGISTRY_ROOT "HKCU"
!define MUI_LANGDLL_REGISTRY_KEY "${APP_REG_KEY}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "InstallerLanguage"
!define MUI_LANGDLL_ALWAYSSHOW
!define MUI_LANGDLL_WINDOWTITLE "Fan-Control 安装程序 · 选择安装语言"
!define MUI_LANGDLL_INFO "请选择安装过程中使用的语言。安装完成后，所选语言也会用于软件首次启动界面。$\r$\n$\r$\nPlease select the language used by Setup. It will also be used for the first launch of Fan-Control."

; 语言选择对话框（.onInit 中显示）之后，向导第一步是自定义“选择安装位置”页。
Page custom DirectoryPageCreate DirectoryPageLeave
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "$(FINISH_RUN)"
!insertmacro MUI_PAGE_FINISH

!define MUI_UNCONFIRMPAGE_TEXT_TOP "$(UNINSTALL_CONFIRM)"
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_RESERVEFILE_LANGDLL

Var DriveList
Var DriveCombo
Var PathEdit
Var BrowseButton
Var SpaceLabel
Var DefaultDrive

LangString DIR_TITLE ${LANG_SIMPCHINESE} "选择安装位置"
LangString DIR_TITLE ${LANG_ENGLISH} "Choose Install Location"
LangString DIR_SUBTITLE ${LANG_SIMPCHINESE} "选择 ${APP_NAME} 的安装目录"
LangString DIR_SUBTITLE ${LANG_ENGLISH} "Where should ${APP_NAME} be installed?"
LangString DIR_INTRO ${LANG_SIMPCHINESE} "安装程序会把 ${APP_NAME} 安装到下面的文件夹。使用右侧下拉菜单选择磁盘（只会列出本机固定磁盘），或点击“浏览…”自定义路径。切换磁盘时目录结构固定为 Program Files (x86)\Fan-Control。"
LangString DIR_INTRO ${LANG_ENGLISH} "Setup will install ${APP_NAME} into the folder below. Choose a local fixed disk from the drop-down list, or click Browse… to pick a custom folder. Switching the drive always uses the Program Files (x86)\Fan-Control structure."
LangString BROWSE_BTN ${LANG_SIMPCHINESE} "浏览…"
LangString BROWSE_BTN ${LANG_ENGLISH} "Browse…"
LangString SPACE_PREFIX ${LANG_SIMPCHINESE} "目标磁盘可用空间："
LangString SPACE_PREFIX ${LANG_ENGLISH} "Free space on target drive: "
LangString BROWSE_TITLE ${LANG_SIMPCHINESE} "选择 ${APP_NAME} 安装目录"
LangString BROWSE_TITLE ${LANG_ENGLISH} "Select the ${APP_NAME} install folder"
LangString INVALID_DIR ${LANG_SIMPCHINESE} "请选择有效的安装目录（不能为空，也不能直接使用磁盘根目录）。"
LangString INVALID_DIR ${LANG_ENGLISH} "Please choose a valid install folder (not empty and not a drive root)."
LangString CREATE_DIR_FAILED ${LANG_SIMPCHINESE} "无法创建安装目录。请检查磁盘空间和写入权限。"
LangString CREATE_DIR_FAILED ${LANG_ENGLISH} "The install folder could not be created. Check free disk space and write permission."
LangString CLOSE_TIMEOUT ${LANG_SIMPCHINESE} "检测到 ${APP_NAME} 仍在运行，但未能在 15 秒内完成安全退出。$\r$\n请先在主界面或系统托盘中退出它，再重新运行安装程序。安装程序不会强制结束正在控制风扇的进程，以免绕过恢复固件自动的确认。"
LangString CLOSE_TIMEOUT ${LANG_ENGLISH} "${APP_NAME} is still running and did not exit safely within 15 seconds.$\r$\nPlease exit it from its window or system tray and run Setup again. Setup will never force-kill a process that may be controlling fans, because firmware AUTO restoration must be confirmed."
LangString FINISH_RUN ${LANG_SIMPCHINESE} "启动 ${APP_NAME}（风扇控制）"
LangString FINISH_RUN ${LANG_ENGLISH} "Launch ${APP_NAME}"
LangString UNINSTALL_SHORTCUT ${LANG_SIMPCHINESE} "卸载 ${APP_NAME}"
LangString UNINSTALL_SHORTCUT ${LANG_ENGLISH} "Uninstall ${APP_NAME}"
LangString UNINSTALL_CONFIRM ${LANG_SIMPCHINESE} "确定要卸载 ${APP_NAME} 吗？$\r$\n$\r$\n将删除程序文件、快捷方式与卸载注册表项；用户设置 (%APPDATA%\Fan-Control) 会保留。"
LangString UNINSTALL_CONFIRM ${LANG_ENGLISH} "Uninstall ${APP_NAME}?$\r$\n$\r$\nProgram files, shortcuts and uninstall registry entries will be removed. User settings (%APPDATA%\Fan-Control) are preserved."
LangString UNINSTALL_RUNNING ${LANG_SIMPCHINESE} "${APP_NAME} 仍在运行，未能在 15 秒内安全退出。卸载已中止，不会强制结束进程。"
LangString UNINSTALL_RUNNING ${LANG_ENGLISH} "${APP_NAME} is still running and did not exit safely within 15 seconds. Uninstall was aborted without force-killing it."

; ---------- 自定义目录页（编译期页面顺序中的首个向导页） ----------
Function DriveEnumCallback
  StrCmp $8 "HDD" 0 +2
    StrCpy $DriveList "$DriveList$9|"
  Push ""
FunctionEnd

Function .onInit
  SetRegView 64

  ; 默认简体中文；若本机没有已保存的安装器语言则强制默认 2052。
  StrCpy $LANGUAGE 2052
  ReadRegStr $0 HKCU "${APP_REG_KEY}" "InstallerLanguage"
  StrCmp $0 "" noSavedInstallerLang
    StrCpy $LANGUAGE $0
  noSavedInstallerLang:

  ${IfNot} ${Silent}
    !insertmacro MUI_LANGDLL_DISPLAY
  ${EndIf}

  ; 保存安装器语言选择，并写入软件首次启动语言。
  WriteRegStr HKCU "${APP_REG_KEY}" "InstallerLanguage" "$LANGUAGE"
  ${If} $LANGUAGE == 1033
    WriteRegStr HKCU "${APP_REG_KEY}" "Language" "en-US"
  ${Else}
    WriteRegStr HKCU "${APP_REG_KEY}" "Language" "zh-CN"
  ${EndIf}

  ; 枚举固定本地磁盘（C:\、D:\、...），不含网络/可移动/光驱。
  StrCpy $DriveList ""
  ${GetDrives} "HDD" "DriveEnumCallback"
  StrCmp $DriveList "" 0 +2
    StrCpy $DriveList "C:\|"

  ; 默认优先 D:；没有 D: 时优先 C:；否则使用第一块固定磁盘。
  StrCpy $DefaultDrive ""
  StrCpy $R1 $DriveList
  findDDrive:
    StrCmp $R1 "" noDDrive
    StrCpy $R2 $R1 2
    StrCpy $R1 $R1 "" 4
    StrCmp $R2 "D:" 0 findDDrive
      StrCpy $DefaultDrive "D:"
      Goto findDefaultDriveDone
  noDDrive:
    StrCpy $R1 $DriveList
  findCDrive:
    StrCmp $R1 "" fallbackDefaultDrive
    StrCpy $R2 $R1 2
    StrCpy $R1 $R1 "" 4
    StrCmp $R2 "C:" 0 findCDrive
      StrCpy $DefaultDrive "C:"
      Goto findDefaultDriveDone
  fallbackDefaultDrive:
    StrCpy $DefaultDrive $DriveList 2
  findDefaultDriveDone:

  ; 升级时沿用旧安装目录；否则按默认盘生成固定目录结构。
  ReadRegStr $R0 HKLM "${APP_REG_KEY}" "InstallDir"
  StrCmp $R0 "" noPreviousInstall
    StrCpy $INSTDIR $R0
    Goto initDone
  noPreviousInstall:
    ${IfNot} ${Silent}
      StrCpy $INSTDIR "$DefaultDrive\Program Files (x86)\${INSTALL_DIR_NAME}"
    ${EndIf}
  initDone:
FunctionEnd

Function UpdateSpaceLabel
  ${NSD_GetText} $DriveCombo $R0
  StrCpy $R4 $R0 2
  ${DriveSpace} "$R4\" "/D=F /S=M" $R1
  ${NSD_SetText} $SpaceLabel "$(SPACE_PREFIX)$R1"
FunctionEnd

Function DirectoryPageCreate
  !insertmacro MUI_HEADER_TEXT "$(DIR_TITLE)" "$(DIR_SUBTITLE)"
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  ${NSD_CreateLabel} 0 0 300u 38u "$(DIR_INTRO)"
  Pop $0
  ${NSD_CreateText} 0 44u 194u 15u "$INSTDIR"
  Pop $PathEdit
  ${NSD_CreateComboBox} 198u 44u 46u 72u ""
  Pop $DriveCombo
  ${NSD_CreateButton} 248u 44u 52u 15u "$(BROWSE_BTN)"
  Pop $BrowseButton
  ${NSD_OnClick} $BrowseButton BrowsePath
  GetFunctionAddress $0 DriveChanged
  nsDialogs::OnChange $DriveCombo $0
  ${NSD_CreateLabel} 0 70u 300u 18u ""
  Pop $SpaceLabel

  StrCpy $R1 $DriveList
  populateDrives:
    StrCmp $R1 "" populateDrivesDone
    StrCpy $R2 $R1 2
    StrCpy $R1 $R1 "" 4
    ${NSD_CB_AddString} $DriveCombo $R2
    Goto populateDrives
  populateDrivesDone:
  StrCpy $R4 $INSTDIR 2
  ${NSD_CB_SelectString} $DriveCombo $R4
  Call UpdateSpaceLabel
  nsDialogs::Show
FunctionEnd

Function DriveChanged
  Pop $0
  ${NSD_GetText} $DriveCombo $R0
  StrCpy $R4 $R0 2
  ${NSD_SetText} $PathEdit "$R4\Program Files (x86)\${INSTALL_DIR_NAME}"
  Call UpdateSpaceLabel
FunctionEnd

Function BrowsePath
  Pop $0
  ${NSD_GetText} $PathEdit $R0
  nsDialogs::SelectFolderDialog "$(BROWSE_TITLE)" "$R0"
  Pop $R1
  StrCmp $R1 "error" browseDone
  ${NSD_SetText} $PathEdit $R1
  StrCpy $R2 $R1 2
  ${NSD_CB_SelectString} $DriveCombo $R2
  Call UpdateSpaceLabel
  browseDone:
FunctionEnd

Function DirectoryPageLeave
  ${NSD_GetText} $PathEdit $R0
  StrLen $R1 $R0
  ; 拒绝空路径、盘符本身（D:）与裸盘符根目录（D:\，长度 3）。
  ${If} $R1 < 4
    Goto invalidDir
  ${EndIf}
  IfFileExists "$R0\*.*" dirExists 0
    ClearErrors
    CreateDirectory "$R0"
    IfErrors createFailed
    IfFileExists "$R0\*.*" dirExists 0
    Goto createFailed
  dirExists:
    StrCpy $INSTDIR $R0
    Return
  invalidDir:
    MessageBox MB_ICONEXCLAMATION|MB_OK "$(INVALID_DIR)"
    Abort
  createFailed:
    MessageBox MB_ICONSTOP|MB_OK "$(CREATE_DIR_FAILED)"
    Abort
FunctionEnd

; 通过命名事件 + WM_CLOSE 请求正在运行的 Fan-Control 安全退出：
; worker 必须恢复固件自动并读回确认后才关闭窗口。绝不 taskkill；超时则中止安装。
Function CloseRunningApp
  StrCpy $R0 0
  System::Call 'kernel32::CreateEventW(p 0, i 1, i 0, w "${EXIT_EVENT}") p .r1'
  ${If} $r1 != 0
    System::Call 'kernel32::SetEvent(p $r1) i .r2'
    System::Call 'kernel32::CloseHandle(p $r1)'
  ${EndIf}
  closeLoop:
    FindWindow $R1 "" "${APP_NAME}"
    StrCmp $R1 0 closeDone
    SendMessage $R1 0x0010 0 0
    Sleep 500
    IntOp $R0 $R0 + 1
    IntCmp $R0 30 closeTimeout closeLoop closeLoop
  closeTimeout:
    MessageBox MB_ICONSTOP|MB_OK "$(CLOSE_TIMEOUT)"
    Abort
  closeDone:
FunctionEnd

Section "Install" SecInstall
  SectionIn RO
  SetRegView 64
  Call CloseRunningApp

  SetOutPath "$INSTDIR"
  File "${SOURCE_EXE}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; 写入软件首次启动语言
  ${If} $LANGUAGE == 1033
    WriteRegStr HKCU "${APP_REG_KEY}" "Language" "en-US"
  ${Else}
    WriteRegStr HKCU "${APP_REG_KEY}" "Language" "zh-CN"
  ${EndIf}

  ; 快捷方式（开始菜单 + 桌面；图标来自 exe 内嵌的同一 SVG 生成 ICO）
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\$(UNINSTALL_SHORTCUT).lnk" "$INSTDIR\Uninstall.exe"
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"

  WriteRegStr HKLM "${APP_REG_KEY}" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "${APP_REG_KEY}" "Version" "${VERSION}"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayName" "Fan-Control 风扇控制"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKLM "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNINSTALL_KEY}" "NoRepair" 1
  WriteRegStr HKCU "${APP_REG_KEY}" "InstallDir" "$INSTDIR"
SectionEnd

Function un.onInit
  SetRegView 64
  StrCpy $LANGUAGE 2052
  !insertmacro MUI_UNGETLANGUAGE
FunctionEnd

Function un.CloseRunningApp
  StrCpy $R0 0
  System::Call 'kernel32::CreateEventW(p 0, i 1, i 0, w "${EXIT_EVENT}") p .r1'
  ${If} $r1 != 0
    System::Call 'kernel32::SetEvent(p $r1) i .r2'
    System::Call 'kernel32::CloseHandle(p $r1)'
  ${EndIf}
  unCloseLoop:
    FindWindow $R1 "" "${APP_NAME}"
    StrCmp $R1 0 unCloseDone
    SendMessage $R1 0x0010 0 0
    Sleep 500
    IntOp $R0 $R0 + 1
    IntCmp $R0 30 unCloseTimeout unCloseLoop unCloseLoop
  unCloseTimeout:
    MessageBox MB_ICONSTOP|MB_OK "$(UNINSTALL_RUNNING)"
    Abort
  unCloseDone:
FunctionEnd

Section "Uninstall"
  SetRegView 64
  Call un.CloseRunningApp
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  RMDir /r "$SMPROGRAMS\${APP_NAME}"
  Delete "$DESKTOP\${APP_NAME}.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Fan-Control"
  DeleteRegKey HKCU "${APP_REG_KEY}"
  DeleteRegKey HKLM "${UNINSTALL_KEY}"
  DeleteRegKey HKLM "${APP_REG_KEY}"
SectionEnd
