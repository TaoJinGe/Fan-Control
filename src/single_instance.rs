//! 单实例：命名互斥体 `Local\Fan-Control.SingleInstance.1` 在 GUI 进程存活期间持有。
//!
//! 第二个实例不会创建 worker，也不会触碰硬件；它提示后退出。

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows_sys::Win32::System::Threading::CreateMutexW;

pub const SINGLE_INSTANCE_NAME: &str = r"Local\Fan-Control.SingleInstance.1";

pub struct SingleInstance {
    handle: HANDLE,
}

// 互斥体句柄由拥有它的线程关闭；跨线程移动仅用于在 App 中保存到进程结束。
unsafe impl Send for SingleInstance {}

impl SingleInstance {
    /// 尝试获取命名互斥体。若已有实例持有，返回 `Err`。
    pub fn acquire(name: &str) -> Result<Self, String> {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
        if handle.is_null() {
            return Err(format!(
                "创建单实例互斥体失败：{}",
                std::io::Error::last_os_error()
            ));
        }
        let error = unsafe { GetLastError() };
        if error == ERROR_ALREADY_EXISTS {
            unsafe { CloseHandle(handle) };
            return Err("Fan-Control 已在运行".to_string());
        }
        Ok(Self { handle })
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_acquire_fails_until_first_is_dropped() {
        let name = format!(
            r"Local\Fan-Control.Test.{}.{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let first = SingleInstance::acquire(&name).unwrap();
        assert!(SingleInstance::acquire(&name).is_err());
        drop(first);
        let second = SingleInstance::acquire(&name);
        assert!(second.is_ok());
    }
}
