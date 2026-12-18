//! 硬件适配层：纯协议、系统身份、写入白名单与只读监控。
//!
//! 这里不包含安全策略；策略在 `crate::safety` 中，由唯一控制线程调用。

pub mod clevo;
pub mod generic;
pub mod identity;
pub mod nvml;
pub mod protocol;

use std::fmt;
use std::time::Instant;

/// 底层硬件或协议返回的错误。携带面向诊断的文本，不包含敏感信息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareError {
    pub message: String,
}

impl HardwareError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for HardwareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for HardwareError {}

impl From<String> for HardwareError {
    fn from(message: String) -> Self {
        Self { message }
    }
}

impl From<&str> for HardwareError {
    fn from(message: &str) -> Self {
        Self {
            message: message.to_string(),
        }
    }
}

/// 一个风扇通道的完整读数。
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelReading {
    pub index: usize,
    /// 通道温度（°C）；Clevo 通道 0 对应 CPU、通道 1 对应 GPU。
    pub temperature_c: f32,
    /// 固件返回的原始占空比字节，读回比对必须使用它而不是丢失精度的百分比。
    pub duty_raw: u8,
    pub duty_percent: u8,
    pub counter: u16,
    pub rpm: u32,
}

#[derive(Clone, Debug)]
pub struct Telemetry {
    pub fan_count: usize,
    pub channels: Vec<ChannelReading>,
    pub read_at: Instant,
}

/// 安全状态机依赖的最小硬件接口。实现必须把写入门禁作为最后一道检查。
pub trait FanBackend: Send {
    fn identity(&self) -> &identity::SystemIdentity;
    fn expected_channels(&self) -> usize;
    fn is_write_eligible(&self) -> bool;
    /// 只读遥测；不得隐式执行任何写入。
    fn read_telemetry(&mut self) -> Result<Telemetry, HardwareError>;
    /// 写入单个通道的原始占空比（已验证的单通道命令）。
    fn write_channel(&mut self, channel: usize, raw: u8) -> Result<(), HardwareError>;
    /// 请求固件自动模式（频道掩码命令 0x69）。
    fn restore_auto(&mut self, fan_count: usize) -> Result<(), HardwareError>;
}
