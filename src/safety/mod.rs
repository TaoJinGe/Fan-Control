//! 风扇安全状态机。
//!
//! 引擎不是线程安全的：它由唯一 worker 线程持有并在该线程内调用。
//! 所有硬件写入都经过这里的门禁、读回校验、下限、高温锁存与故障回退。
//! `FanBackend` 可以使用测试替身，但生产构建只注入真实适配器。

pub mod actions;
pub mod curve;
pub mod engine;
#[cfg(test)]
mod tests;

pub use curve::{default_curve, evaluate_curve, normalize_curve, validate_curve, CurvePoint};
pub use engine::Engine;

use std::fmt;
use std::time::Instant;

pub const PROTECT_ENTER_C: f32 = 85.0;
pub const PROTECT_RELEASE_C: f32 = 80.0;

pub const FLOOR_HIGH_ENTER_C: f32 = 75.0;
pub const FLOOR_HIGH_LEAVE_C: f32 = 72.0;
pub const FLOOR_MID_ENTER_C: f32 = 65.0;
pub const FLOOR_MID_LEAVE_C: f32 = 62.0;

pub const FLOOR_LOW_PERCENT: u8 = 40;
pub const FLOOR_MID_PERCENT: u8 = 60;
pub const FLOOR_HIGH_PERCENT: u8 = 80;
pub const FLOOR_PROTECT_PERCENT: u8 = 100;

pub const READ_FAILURE_LIMIT: u32 = 3;
pub const RESUME_GAP_FACTOR: u32 = 4;

/// 用户可见的主控制状态。`Protect` 与 `Fault` 是独立锁存状态，不是模式请求。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Auto,
    Manual,
    Curve,
    Protect,
    Fault,
}

impl Phase {
    pub fn is_software(self) -> bool {
        matches!(self, Phase::Manual | Phase::Curve)
    }
}

/// 软件对“谁在控制风扇”的判断。已验证协议没有所有者查询，因此这只是
/// 基于已接受命令的信念，不能证明排他控制。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Firmware,
    Software,
    Unknown,
}

/// 手动/曲线模式下随温度档位变化的最低占空比（带滞回）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FloorBand {
    Low,
    Mid,
    High,
}

impl FloorBand {
    pub fn percent(self) -> u8 {
        match self {
            FloorBand::Low => FLOOR_LOW_PERCENT,
            FloorBand::Mid => FLOOR_MID_PERCENT,
            FloorBand::High => FLOOR_HIGH_PERCENT,
        }
    }

    pub fn initial(max_temp: f32) -> Self {
        if max_temp >= FLOOR_HIGH_ENTER_C {
            FloorBand::High
        } else if max_temp >= FLOOR_MID_ENTER_C {
            FloorBand::Mid
        } else {
            FloorBand::Low
        }
    }

    /// 75/65°C 上升进入高档，72/62°C 下降退出，约 3°C 滞回避免抖动。
    pub fn next(self, valid: bool, max_temp: f32) -> Self {
        if !valid {
            return Self::initial(max_temp);
        }
        match self {
            FloorBand::High => {
                if max_temp <= FLOOR_MID_LEAVE_C {
                    FloorBand::Low
                } else if max_temp <= FLOOR_HIGH_LEAVE_C {
                    FloorBand::Mid
                } else {
                    FloorBand::High
                }
            }
            FloorBand::Mid => {
                if max_temp >= FLOOR_HIGH_ENTER_C {
                    FloorBand::High
                } else if max_temp <= FLOOR_MID_LEAVE_C {
                    FloorBand::Low
                } else {
                    FloorBand::Mid
                }
            }
            FloorBand::Low => {
                if max_temp >= FLOOR_HIGH_ENTER_C {
                    FloorBand::High
                } else if max_temp >= FLOOR_MID_ENTER_C {
                    FloorBand::Mid
                } else {
                    FloorBand::Low
                }
            }
        }
    }
}

/// 把请求百分比提升到当前安全下限；手动模式永远不会请求 0%。
pub fn clamp_to_floor(requested: u8, floor_percent: u8) -> u8 {
    let floor = floor_percent.clamp(1, 100);
    requested.clamp(floor, 100)
}

#[derive(Clone, Debug)]
pub struct ChannelState {
    pub index: usize,
    pub temperature_c: f32,
    pub duty_percent: u8,
    pub rpm: u32,
    /// 是否来自最近一次成功读取；读取失败时保留上次读数但 valid=false。
    pub valid: bool,
}

/// 跨线程传递的只读快照；由 worker 拷贝到共享状态，不包含后端句柄。
#[derive(Clone, Debug)]
pub struct SafetySnapshot {
    pub initialized: bool,
    pub phase: Phase,
    pub owner: Owner,
    pub telemetry_ok: bool,
    pub write_eligible: bool,
    pub read_only_reason: String,
    pub fan_count: usize,
    pub channels: Vec<ChannelState>,
    /// 软件控制时当前已确认的目标百分比（与通道一一对应）；固件自动时为空。
    pub targets: Vec<u8>,
    pub floor_percent: u8,
    pub protection_latched: bool,
    pub full_blast_confirmed: bool,
    pub read_failures: u32,
    pub notice: String,
    pub error: String,
    pub curve_points: Vec<CurvePoint>,
    pub updated_at: Option<Instant>,
    pub can_takeover: bool,
    pub can_adjust: bool,
    pub can_curve: bool,
    pub can_return_auto: bool,
    pub can_recover: bool,
}

impl SafetySnapshot {
    pub fn empty(now: Option<Instant>) -> Self {
        Self {
            initialized: false,
            phase: Phase::Auto,
            owner: Owner::Firmware,
            telemetry_ok: false,
            write_eligible: false,
            read_only_reason: String::new(),
            fan_count: 0,
            channels: Vec::new(),
            targets: Vec::new(),
            floor_percent: FLOOR_LOW_PERCENT,
            protection_latched: false,
            full_blast_confirmed: false,
            read_failures: 0,
            notice: String::new(),
            error: String::new(),
            curve_points: default_curve(),
            updated_at: now,
            can_takeover: false,
            can_adjust: false,
            can_curve: false,
            can_return_auto: false,
            can_recover: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ShutdownReport {
    pub ok: bool,
    pub auto_restored: bool,
    pub full_blast_attempted: bool,
    pub full_blast_confirmed: bool,
    pub read_only: bool,
    pub message: String,
    pub snapshot: SafetySnapshot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafetyError {
    pub message: String,
}

impl SafetyError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for SafetyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SafetyError {}

impl From<String> for SafetyError {
    fn from(message: String) -> Self {
        Self { message }
    }
}

impl From<&str> for SafetyError {
    fn from(message: &str) -> Self {
        Self {
            message: message.to_string(),
        }
    }
}
