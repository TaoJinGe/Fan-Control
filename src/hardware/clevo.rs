//! Clevo / Insyde DCHU 适配器（本机 HASEE N960SC 已验证）。
//!
//! 安全边界：
//! 1. 先读取 DLL 字节并计算 SHA-256，只有哈希与真机白名单一致时才调用
//!    `LoadLibraryW`；哈希不匹配的 DLL 永远不会被加载。
//! 2. 机型 / BIOS / 厂商任何一个不匹配，或导出函数缺失，都禁用写入；
//!    哈希匹配但机型不匹配时仍可只读遥测。
//! 3. `write_channel` / `restore_auto` 每次再次检查门禁。
//! 4. 只使用已验证的导出函数与命令：0x0D、0x0C、0x04、0x69；不使用 0x68 批量写。

use std::mem::transmute_copy;
use std::time::Instant;

use sha2::{Digest, Sha256};
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use super::identity::{
    evaluate_write_gate, read_system_identity, SystemIdentity, CLEVO_ADAPTER_NAME,
    CLEVO_CHANNEL_COUNT, CLEVO_DLL_PATH,
};
use super::protocol::{
    decode_fan_count, decode_telemetry, encode_restore_auto, encode_write_channel,
    CMD_READ_FAN_COUNT, CMD_READ_FAN_DATA, CMD_RESTORE_AUTO, CMD_WRITE_CHANNEL, READ_BUFFER_SIZE,
    READ_SENTINEL, WRITE_BUFFER_SIZE,
};
use super::{ChannelReading, FanBackend, HardwareError, Telemetry};

type GetDchuFn = unsafe extern "system" fn(u32, *mut u8) -> i32;
type SetDchuFn = unsafe extern "system" fn(u32, *mut u8, u32) -> i32;

pub struct ClevoDchuBackend {
    identity: SystemIdentity,
    module: Option<HMODULE>,
    get_data: Option<GetDchuFn>,
    set_data: Option<SetDchuFn>,
}

// HMODULE 是进程内模块句柄，函数指针无状态；只由单一 worker 线程使用。
unsafe impl Send for ClevoDchuBackend {}

impl Drop for ClevoDchuBackend {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            unsafe {
                FreeLibrary(module);
            }
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

unsafe fn resolve<T: Copy>(module: HMODULE, name: &str) -> Option<T> {
    let cname = std::ffi::CString::new(name).ok()?;
    let proc = GetProcAddress(module, cname.as_ptr() as *const u8);
    proc.map(|p| transmute_copy::<_, T>(&p))
}

/// 检测结果：即使没有可用后端，也会返回身份信息与非写入门禁原因，供界面展示。
pub struct ClevoOpenOutcome {
    pub identity: SystemIdentity,
    pub backend: Option<ClevoDchuBackend>,
    /// 后端不可用的原因（例如 DLL 不存在、哈希不匹配、加载失败）。
    pub unavailable_reason: Option<String>,
}

/// 探测并（仅在哈希匹配时）加载 Clevo 厂商 DLL。
pub fn open_clevo_backend() -> ClevoOpenOutcome {
    let mut identity = read_system_identity();
    identity.dll_path = CLEVO_DLL_PATH.to_string();
    identity.adapter = CLEVO_ADAPTER_NAME.to_string();
    identity.expected_channels = CLEVO_CHANNEL_COUNT;

    let bytes = match std::fs::read(CLEVO_DLL_PATH) {
        Ok(bytes) => bytes,
        Err(err) => {
            let reason = format!("读取厂商 DLL 失败：{err}");
            identity.write_block_reason = format!("写入已禁用：{reason}");
            return ClevoOpenOutcome {
                identity,
                backend: None,
                unavailable_reason: Some(reason),
            };
        }
    };
    let hash = sha256_hex(&bytes);
    identity.dll_sha256 = hash.clone();
    if !hash.eq_ignore_ascii_case(super::identity::CLEVO_DLL_SHA256) {
        let reason = format!("DLL SHA-256 不匹配（实际 {hash}）；出于安全考虑未加载该 DLL");
        identity.write_eligible = false;
        identity.write_block_reason = format!("写入已禁用：{reason}");
        return ClevoOpenOutcome {
            identity,
            backend: None,
            unavailable_reason: Some(reason),
        };
    }

    let wide = to_wide(CLEVO_DLL_PATH);
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    if module.is_null() {
        let reason = "加载厂商 DLL 失败：LoadLibraryW 返回空句柄".to_string();
        identity.write_block_reason = format!("写入已禁用：{reason}");
        return ClevoOpenOutcome {
            identity,
            backend: None,
            unavailable_reason: Some(reason),
        };
    }
    let get_data: Option<GetDchuFn> = unsafe { resolve(module, "GetDCHU_Data_Buffer") };
    let set_data: Option<SetDchuFn> = unsafe { resolve(module, "SetDCHU_Data") };
    if get_data.is_none() {
        unsafe {
            FreeLibrary(module);
        }
        let reason = "查找 GetDCHU_Data_Buffer 失败".to_string();
        identity.write_block_reason = format!("写入已禁用：{reason}");
        return ClevoOpenOutcome {
            identity,
            backend: None,
            unavailable_reason: Some(reason),
        };
    }
    let exports_ok = set_data.is_some();
    let (eligible, reason) = evaluate_write_gate(&identity, exports_ok);
    identity.write_eligible = eligible;
    identity.write_block_reason = if eligible { String::new() } else { reason };
    let backend = ClevoDchuBackend {
        identity: identity.clone(),
        module: Some(module),
        get_data,
        set_data,
    };
    ClevoOpenOutcome {
        identity,
        backend: Some(backend),
        unavailable_reason: None,
    }
}

impl ClevoDchuBackend {
    fn ensure_write_allowed(&self) -> Result<(), HardwareError> {
        if !self.identity.write_eligible || self.set_data.is_none() {
            let reason = if self.identity.write_block_reason.is_empty() {
                "写入门禁未通过".to_string()
            } else {
                self.identity.write_block_reason.clone()
            };
            return Err(HardwareError::new(reason));
        }
        Ok(())
    }

    fn get_response(&self, cmd: u32) -> Result<Vec<u8>, HardwareError> {
        let get = self
            .get_data
            .ok_or_else(|| HardwareError::new("GetDCHU_Data_Buffer 不可用"))?;
        // 厂商 DLL 可能写到 256 字节之外，因此使用 4096 字节缓冲并用哨兵检测未写入。
        let mut buf = vec![READ_SENTINEL; READ_BUFFER_SIZE];
        let ret = unsafe { get(cmd, buf.as_mut_ptr()) };
        if ret != cmd as i32 {
            return Err(HardwareError::new(format!(
                "GetDCHU_Data_Buffer(0x{cmd:X}) 返回 0x{:X}",
                ret as u32
            )));
        }
        if buf[..WRITE_BUFFER_SIZE].iter().all(|b| *b == READ_SENTINEL) {
            return Err(HardwareError::new(format!(
                "GetDCHU_Data_Buffer(0x{cmd:X}) 未写入缓冲区"
            )));
        }
        Ok(buf[..WRITE_BUFFER_SIZE].to_vec())
    }
}

impl FanBackend for ClevoDchuBackend {
    fn identity(&self) -> &SystemIdentity {
        &self.identity
    }

    fn expected_channels(&self) -> usize {
        CLEVO_CHANNEL_COUNT
    }

    fn is_write_eligible(&self) -> bool {
        self.identity.write_eligible && self.set_data.is_some()
    }

    fn read_telemetry(&mut self) -> Result<Telemetry, HardwareError> {
        let count_buf = self
            .get_response(CMD_READ_FAN_COUNT)
            .map_err(|e| HardwareError::new(format!("读取风扇数量失败：{e}")))?;
        let fan_count = decode_fan_count(&count_buf)?;
        let data_buf = self
            .get_response(CMD_READ_FAN_DATA)
            .map_err(|e| HardwareError::new(format!("读取风扇遥测失败：{e}")))?;
        let channels: Vec<ChannelReading> = decode_telemetry(&data_buf, fan_count)?;
        Ok(Telemetry {
            fan_count,
            channels,
            read_at: Instant::now(),
        })
    }

    fn write_channel(&mut self, channel: usize, raw: u8) -> Result<(), HardwareError> {
        self.ensure_write_allowed()?;
        let set = self
            .set_data
            .ok_or_else(|| HardwareError::new("SetDCHU_Data 不可用"))?;
        let mut buf = encode_write_channel(channel, raw)?;
        let ret = unsafe {
            set(
                CMD_WRITE_CHANNEL,
                buf.as_mut_ptr(),
                WRITE_BUFFER_SIZE as u32,
            )
        };
        if ret != CMD_WRITE_CHANNEL as i32 {
            return Err(HardwareError::new(format!(
                "通道 {} 写入失败：SetDCHU_Data(0x04) 返回 0x{:X}（期望 0x04）",
                channel + 1,
                ret as u32
            )));
        }
        Ok(())
    }

    fn restore_auto(&mut self, fan_count: usize) -> Result<(), HardwareError> {
        self.ensure_write_allowed()?;
        if fan_count != CLEVO_CHANNEL_COUNT {
            return Err(HardwareError::new(format!(
                "无法恢复固件自动：通道数 {fan_count} 与已验证的 {CLEVO_CHANNEL_COUNT} 不一致"
            )));
        }
        let set = self
            .set_data
            .ok_or_else(|| HardwareError::new("SetDCHU_Data 不可用"))?;
        let mut buf = encode_restore_auto(fan_count)?;
        let ret = unsafe { set(CMD_RESTORE_AUTO, buf.as_mut_ptr(), 4) };
        if ret != CMD_RESTORE_AUTO as i32 {
            return Err(HardwareError::new(format!(
                "恢复固件自动失败：SetDCHU_Data(0x69) 返回 0x{:X}（期望 0x69）",
                ret as u32
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_hex_matches_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
