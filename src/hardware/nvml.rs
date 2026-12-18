//! NVIDIA NVML 只读 GPU 温度监控。
//!
//! 仅调用 NVML 的查询函数（初始化、取设备、取温度、取名称、关闭），
//! 不调用任何风扇或功率控制接口。NVML 不可用时静默返回 `None`，
//! 由上层显示“GPU 温度不可用”，不会编造读数。

use std::ffi::{c_char, c_void, CStr, CString};

use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

type NvmlInit = unsafe extern "system" fn() -> i32;
type NvmlShutdown = unsafe extern "system" fn() -> i32;
type NvmlGetCount = unsafe extern "system" fn(*mut u32) -> i32;
type NvmlGetHandle = unsafe extern "system" fn(u32, *mut *mut c_void) -> i32;
type NvmlGetTemperature = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
type NvmlGetName = unsafe extern "system" fn(*mut c_void, *mut c_char, u32) -> i32;

const NVML_SUCCESS: i32 = 0;
const NVML_TEMPERATURE_GPU: u32 = 0;

pub struct NvmlMonitor {
    module: HMODULE,
    shutdown: NvmlShutdown,
    get_temperature: NvmlGetTemperature,
    handle: *mut c_void,
    name: String,
}

// NVML 设备句柄只在 worker 线程使用；NVML 本身是线程安全的库。
unsafe impl Send for NvmlMonitor {}

impl Drop for NvmlMonitor {
    fn drop(&mut self) {
        unsafe {
            (self.shutdown)();
            FreeLibrary(self.module);
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn nvml_dll_path() -> Option<Vec<u16>> {
    let mut buf = [0u16; 260];
    let n = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    let dir = String::from_utf16_lossy(&buf[..n]);
    Some(wide(&format!("{dir}\\nvml.dll")))
}

unsafe fn resolve<T: Copy>(module: HMODULE, name: &str) -> Option<T> {
    let cname = CString::new(name).ok()?;
    let proc = GetProcAddress(module, cname.as_ptr() as *const u8);
    proc.map(|p| std::mem::transmute_copy::<_, T>(&p))
}

impl NvmlMonitor {
    /// 打开 NVML 并选择第一个设备。任何一步失败都返回 `None`。
    pub fn open() -> Option<Self> {
        let path = nvml_dll_path()?;
        let module = unsafe { LoadLibraryW(path.as_ptr()) };
        if module.is_null() {
            return None;
        }
        unsafe {
            let init: Option<NvmlInit> =
                resolve(module, "nvmlInit_v2").or_else(|| resolve(module, "nvmlInit"));
            let shutdown: Option<NvmlShutdown> = resolve(module, "nvmlShutdown");
            let get_count: Option<NvmlGetCount> = resolve(module, "nvmlDeviceGetCount_v2")
                .or_else(|| resolve(module, "nvmlDeviceGetCount"));
            let get_handle: Option<NvmlGetHandle> =
                resolve(module, "nvmlDeviceGetHandleByIndex_v2")
                    .or_else(|| resolve(module, "nvmlDeviceGetHandleByIndex"));
            let get_temperature: Option<NvmlGetTemperature> =
                resolve(module, "nvmlDeviceGetTemperature");
            let get_name: Option<NvmlGetName> = resolve(module, "nvmlDeviceGetName");
            let (
                Some(init),
                Some(shutdown),
                Some(get_count),
                Some(get_handle),
                Some(get_temperature),
                Some(get_name),
            ) = (
                init,
                shutdown,
                get_count,
                get_handle,
                get_temperature,
                get_name,
            )
            else {
                FreeLibrary(module);
                return None;
            };
            if init() != NVML_SUCCESS {
                FreeLibrary(module);
                return None;
            }
            let mut count = 0u32;
            if get_count(&mut count) != NVML_SUCCESS || count == 0 {
                shutdown();
                FreeLibrary(module);
                return None;
            }
            let mut handle: *mut c_void = std::ptr::null_mut();
            if get_handle(0, &mut handle) != NVML_SUCCESS || handle.is_null() {
                shutdown();
                FreeLibrary(module);
                return None;
            }
            let mut name_buf = [0i8; 96];
            let mut name = String::new();
            if get_name(handle, name_buf.as_mut_ptr(), name_buf.len() as u32) == NVML_SUCCESS {
                if let Ok(c) = CStr::from_ptr(name_buf.as_ptr()).to_str() {
                    name = c.trim().to_string();
                }
            }
            if name.is_empty() {
                name = "NVIDIA GPU".to_string();
            }
            Some(Self {
                module,
                shutdown,
                get_temperature,
                handle,
                name,
            })
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// 读取当前 GPU 温度（°C）。失败返回 `None` 而不是旧值。
    pub fn read_temperature(&self) -> Option<f32> {
        let mut temp = 0u32;
        let rc = unsafe { (self.get_temperature)(self.handle, NVML_TEMPERATURE_GPU, &mut temp) };
        if rc == NVML_SUCCESS && temp > 0 && temp <= 150 {
            Some(temp as f32)
        } else {
            None
        }
    }
}
