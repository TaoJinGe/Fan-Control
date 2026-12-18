//! 启动已经通过完整性与可信性校验的安装程序（用户已明确点击“安装更新”）。

use std::os::windows::ffi::OsStrExt;

use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use super::verify::sha256_file;
use super::{UpdateError, VerifiedInstaller};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// 启动安装向导前再次核对大小与 SHA-256，防止下载后被替换。
/// 通过 ShellExecuteW `runas` 弹出 UAC 并显示 NSIS 图形向导。
pub fn launch_installer(installer: &VerifiedInstaller) -> Result<(), UpdateError> {
    let meta = std::fs::metadata(&installer.path)
        .map_err(|e| UpdateError::Io(format!("读取已校验安装包失败：{e}")))?;
    if meta.len() != installer.size {
        return Err(UpdateError::Checksum(
            "安装包大小在下载后发生变化，已拒绝执行；请重新检查更新".to_string(),
        ));
    }
    let actual = sha256_file(&installer.path)?;
    if !actual.eq_ignore_ascii_case(&installer.sha256) {
        return Err(UpdateError::Checksum(
            "安装包在下载后发生了变化（SHA-256 不一致），已拒绝执行".to_string(),
        ));
    }

    let verb = wide("runas");
    let path_wide: Vec<u16> = installer
        .path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            path_wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = result as isize;
    if code <= 32 {
        return Err(UpdateError::Io(format!(
            "启动安装向导失败（ShellExecuteW 返回 {code}）"
        )));
    }
    Ok(())
}
