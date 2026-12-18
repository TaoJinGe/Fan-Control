//! 安全状态机核心：初始化、周期刷新、写入读回、保护与恢复转换。

use std::time::{Duration, Instant};

use crate::hardware::protocol::{duty_to_raw, MAX_FAN_CHANNELS};
use crate::hardware::{ChannelReading, FanBackend, Telemetry};

use super::*;

pub const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(1);

/// 写读回失败的分类：`Mismatch` 表示外部接管，不能再抢写 100%。
#[derive(Debug)]
pub(super) enum WriteFailure {
    Mismatch(String),
    Other(String),
}

impl std::fmt::Display for WriteFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WriteFailure::Mismatch(s) | WriteFailure::Other(s) => f.write_str(s),
        }
    }
}

pub struct Engine {
    pub(super) backend: Box<dyn FanBackend>,
    pub(super) initialized: bool,
    pub(super) write_session: bool,
    pub(super) read_only_reason: String,
    pub(super) fan_count: usize,
    pub(super) phase: Phase,
    pub(super) owner: Owner,
    pub(super) targets: Vec<u8>,
    pub(super) curve_points: Vec<CurvePoint>,
    pub(super) floor: FloorBand,
    pub(super) floor_valid: bool,
    pub(super) protection_latch: bool,
    pub(super) readings: Vec<ChannelReading>,
    pub(super) telemetry_ok: bool,
    pub(super) read_failures: u32,
    pub(super) notice: String,
    pub(super) last_error: String,
    pub(super) updated_at: Option<Instant>,
    pub(super) last_tick: Option<Instant>,
    pub(super) poll_interval: Duration,
    pub(super) resume_gap: Duration,
}

impl Engine {
    pub fn new(backend: Box<dyn FanBackend>) -> Self {
        Self::with_poll_interval(backend, DEFAULT_POLL_INTERVAL)
    }

    pub fn with_poll_interval(backend: Box<dyn FanBackend>, poll_interval: Duration) -> Self {
        let poll_interval = if poll_interval.is_zero() {
            DEFAULT_POLL_INTERVAL
        } else {
            poll_interval
        };
        let write_session = backend.is_write_eligible();
        let read_only_reason = backend.identity().write_block_reason.clone();
        Self {
            backend,
            initialized: false,
            write_session,
            read_only_reason,
            fan_count: 0,
            phase: Phase::Auto,
            owner: Owner::Firmware,
            targets: Vec::new(),
            curve_points: default_curve(),
            floor: FloorBand::Low,
            floor_valid: false,
            protection_latch: false,
            readings: Vec::new(),
            telemetry_ok: false,
            read_failures: 0,
            notice: String::new(),
            last_error: String::new(),
            updated_at: None,
            last_tick: None,
            poll_interval,
            resume_gap: poll_interval * RESUME_GAP_FACTOR,
        }
    }

    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    pub fn curve_points(&self) -> &[CurvePoint] {
        &self.curve_points
    }

    /// 当前适配器的机器身份与写入门禁详情（只读）。
    pub fn identity(&self) -> &crate::hardware::identity::SystemIdentity {
        self.backend.identity()
    }

    /// 轮询间隔（睡眠/恢复检测窗口为它的 4 倍）。
    pub fn poll_interval(&self) -> Duration {
        self.poll_interval
    }

    pub(super) fn expected_channels(&self) -> usize {
        self.backend.expected_channels()
    }

    pub(super) fn floor_percent_now(&self) -> u8 {
        if self.protection_latch {
            FLOOR_PROTECT_PERCENT
        } else if self.floor_valid {
            self.floor.percent()
        } else {
            FLOOR_LOW_PERCENT
        }
    }

    pub(super) fn max_temp(&self) -> Option<f32> {
        if self.fan_count < 1 || self.readings.len() < self.fan_count {
            return None;
        }
        let mut max = self.readings[0].temperature_c;
        for reading in &self.readings[1..self.fan_count] {
            if reading.temperature_c > max {
                max = reading.temperature_c;
            }
        }
        if max.is_finite() {
            Some(max)
        } else {
            None
        }
    }

    /// 构造 UI 快照。不接触硬件、不改变状态。
    pub fn snapshot(&self) -> SafetySnapshot {
        let full_blast_confirmed = self.protection_latch
            && self.telemetry_ok
            && self.fan_count > 0
            && self.readings.len() >= self.fan_count
            && self.readings[..self.fan_count]
                .iter()
                .all(|c| c.duty_percent == 100);
        let channels = self
            .readings
            .iter()
            .take(self.fan_count)
            .map(|r| ChannelState {
                index: r.index,
                temperature_c: r.temperature_c,
                duty_percent: r.duty_percent,
                rpm: r.rpm,
                valid: self.telemetry_ok,
            })
            .collect();
        let can_takeover = self.write_session
            && self.telemetry_ok
            && !self.protection_latch
            && matches!(self.phase, Phase::Auto | Phase::Curve);
        let can_adjust = self.phase == Phase::Manual && self.write_session && self.telemetry_ok;
        let can_curve = self.write_session
            && self.telemetry_ok
            && !self.protection_latch
            && matches!(self.phase, Phase::Auto | Phase::Manual | Phase::Curve);
        let can_return_auto = self.write_session && self.owner == Owner::Software;
        let can_recover = self.phase == Phase::Fault && self.write_session;
        SafetySnapshot {
            initialized: self.initialized,
            phase: self.phase,
            owner: self.owner,
            telemetry_ok: self.telemetry_ok,
            write_eligible: self.write_session,
            read_only_reason: self.read_only_reason.clone(),
            fan_count: self.fan_count,
            channels,
            targets: if self.owner == Owner::Software {
                self.targets.clone()
            } else {
                Vec::new()
            },
            floor_percent: self.floor_percent_now(),
            protection_latched: self.protection_latch,
            full_blast_confirmed,
            read_failures: self.read_failures,
            notice: self.notice.clone(),
            error: self.last_error.clone(),
            curve_points: self.curve_points.clone(),
            updated_at: self.updated_at,
            can_takeover,
            can_adjust,
            can_curve,
            can_return_auto,
            can_recover,
        }
    }

    pub(super) fn apply_telemetry(&mut self, tel: Telemetry, at: Instant) -> bool {
        if tel.fan_count == 0
            || tel.fan_count > MAX_FAN_CHANNELS
            || tel.channels.len() < tel.fan_count
        {
            return false;
        }
        // fan_count == 0 仅用于首次读取，允许发现真实通道数；
        // 之后通道数发生变化属于协议异常，必须拒绝。
        if self.fan_count != 0 && tel.fan_count != self.fan_count {
            return false;
        }
        self.fan_count = tel.fan_count;
        self.readings = tel.channels[..tel.fan_count].to_vec();
        self.telemetry_ok = true;
        self.read_failures = 0;
        self.updated_at = Some(at);
        if let Some(max) = self.max_temp() {
            self.floor = FloorBand::next(self.floor, self.floor_valid, max);
            self.floor_valid = true;
        }
        true
    }

    pub(super) fn update_latch_from_readings(&mut self) {
        let Some(max) = self.max_temp() else {
            return;
        };
        if max >= PROTECT_ENTER_C {
            self.protection_latch = true;
            self.floor = FloorBand::High;
            self.floor_valid = true;
        } else if self.protection_latch && max <= PROTECT_RELEASE_C {
            self.protection_latch = false;
        }
    }

    pub(super) fn record_read_failure(&mut self) {
        self.read_failures = self.read_failures.saturating_add(1);
        self.telemetry_ok = false;
        self.notice = format!(
            "读取失败（{} 次）：保留上次读数，禁止把手动写入当作已验证。",
            self.read_failures
        );
    }

    /// 周期性入口，并承担睡眠/恢复检测：距上次 tick 超过 4×轮询间隔即重新回到安全 AUTO。
    pub fn tick(&mut self, now: Instant) -> SafetySnapshot {
        if !self.initialized {
            self.initialize(now);
            return self.snapshot();
        }
        if let Some(last) = self.last_tick {
            if now.saturating_duration_since(last) > self.resume_gap {
                self.last_tick = Some(now);
                self.handle_resume(now);
                return self.snapshot();
            }
        }
        self.last_tick = Some(now);
        self.refresh(now);
        self.snapshot()
    }

    fn refresh(&mut self, at: Instant) {
        match self.phase {
            Phase::Manual | Phase::Curve => self.refresh_software(at),
            Phase::Protect => self.refresh_protect(at),
            Phase::Fault => self.refresh_fault(at),
            Phase::Auto => self.refresh_auto(at),
        }
    }

    /// 建立启动姿态：可写会话必须先恢复固件自动并读回确认，再进入只读 AUTO/保护。
    /// 不恢复上次手动目标。
    pub(super) fn initialize(&mut self, at: Instant) {
        self.initialized = true;
        self.last_tick = Some(at);
        self.updated_at = Some(at);
        self.write_session = self.backend.is_write_eligible();
        self.read_only_reason = self.backend.identity().write_block_reason.clone();
        self.phase = Phase::Auto;
        self.owner = Owner::Firmware;
        self.targets.clear();
        self.protection_latch = false;
        self.floor = FloorBand::Low;
        self.floor_valid = false;
        self.read_failures = 0;
        self.telemetry_ok = false;
        self.readings.clear();
        self.last_error.clear();
        self.notice.clear();
        self.fan_count = 0;

        if !self.write_session {
            if self.read_only_reason.is_empty() {
                self.read_only_reason = "当前设备未通过写入校验，已进入只读模式。".to_string();
            }
            match self.backend.read_telemetry() {
                Ok(tel) => {
                    if self.apply_telemetry(tel, at) {
                        self.owner = Owner::Firmware;
                        self.update_latch_from_readings();
                        if self.protection_latch {
                            self.phase = Phase::Protect;
                        }
                        self.notice =
                            format!("只读模式：{} 未执行任何写入。", self.read_only_reason);
                    } else {
                        self.last_error = "只读模式下返回的遥测无效。".to_string();
                    }
                }
                Err(err) => {
                    self.last_error = format!("只读模式下读取遥测失败：{err}");
                }
            }
            return;
        }

        let expected = self.expected_channels();
        match self.backend.read_telemetry() {
            Err(first_err) => {
                // 读失败时无法取得通道数；只对已确认两通道的白名单适配器执行恢复。
                self.fan_count = expected;
                if self.restore_auto_and_confirm(at).is_ok() {
                    self.owner = Owner::Firmware;
                    self.targets.clear();
                    self.update_latch_from_readings();
                    self.phase = if self.protection_latch {
                        Phase::Protect
                    } else {
                        Phase::Auto
                    };
                    self.notice = format!(
                        "启动：首次遥测读取失败（{first_err}），但已恢复固件自动并读回确认。"
                    );
                } else {
                    self.fallback_after_init_failure(
                        at,
                        &format!("启动初始化失败：无法读取遥测（{first_err}）"),
                    );
                }
            }
            Ok(tel) => {
                let fan_count = tel.fan_count;
                if !self.apply_telemetry(tel, at) {
                    self.phase = Phase::Fault;
                    self.owner = Owner::Unknown;
                    self.last_error = "启动初始化失败：首次遥测无效，未执行写入。".to_string();
                    return;
                }
                if fan_count != expected {
                    self.write_session = false;
                    self.read_only_reason =
                        format!("检测到 {fan_count} 路风扇，仅支持 {expected} 路；写入已禁用。");
                    self.phase = Phase::Auto;
                    self.owner = Owner::Firmware;
                    self.targets.clear();
                    self.update_latch_from_readings();
                    if self.protection_latch {
                        self.phase = Phase::Protect;
                    }
                    self.notice = format!("只读模式：{} 未执行任何写入。", self.read_only_reason);
                    return;
                }
                if let Err(auto_err) = self.restore_auto_and_confirm(at) {
                    self.fallback_after_init_failure(
                        at,
                        &format!("启动恢复固件自动失败（{auto_err}）"),
                    );
                    return;
                }
                self.owner = Owner::Firmware;
                self.targets.clear();
                self.protection_latch = false;
                self.update_latch_from_readings();
                if self.protection_latch {
                    self.phase = Phase::Protect;
                    self.notice = "启动已恢复固件自动并读回确认；当前最高温度达到 85°C，进入高温保护（自动模式不写目标占空比）。".to_string();
                } else {
                    self.phase = Phase::Auto;
                    self.notice = "启动已恢复固件自动并读回确认，进入只读 AUTO 模式。".to_string();
                }
            }
        }
    }

    fn refresh_auto(&mut self, at: Instant) {
        let tel = match self.backend.read_telemetry() {
            Ok(tel) => tel,
            Err(_) => {
                self.record_read_failure();
                return;
            }
        };
        let was_failing = self.read_failures > 0;
        if !self.apply_telemetry(tel, at) {
            self.record_read_failure();
            return;
        }
        if was_failing {
            self.notice = "遥测读取已恢复。".to_string();
        }
        self.owner = Owner::Firmware;
        let Some(max) = self.max_temp() else {
            self.record_read_failure();
            return;
        };
        if max >= PROTECT_ENTER_C {
            self.enter_protection(at, false);
            return;
        }
        self.update_latch_from_readings();
        if self.phase == Phase::Protect && !self.protection_latch {
            self.phase = Phase::Auto;
            self.owner = Owner::Firmware;
            self.targets.clear();
            self.last_error.clear();
            self.notice =
                "最高温度已降至 80°C 或以下，高温保护解除，继续由固件自动控制。".to_string();
        }
    }

    fn refresh_fault(&mut self, at: Instant) {
        match self.backend.read_telemetry() {
            Ok(tel) => {
                if self.apply_telemetry(tel, at) {
                    self.update_latch_from_readings();
                } else {
                    self.record_read_failure();
                }
            }
            Err(_) => self.record_read_failure(),
        }
    }

    pub(super) fn fmt_targets(&self, targets: &[u8]) -> String {
        targets
            .iter()
            .map(|t| format!("{t}%"))
            .collect::<Vec<_>>()
            .join("/")
    }

    /// 手动/曲线模式的周期评估：读回校验、下限提升、曲线重算、高温保护与外部接管。
    fn refresh_software(&mut self, at: Instant) {
        let tel = match self.backend.read_telemetry() {
            Ok(tel) => tel,
            Err(_) => {
                self.record_read_failure();
                if self.read_failures >= READ_FAILURE_LIMIT {
                    self.handle_software_read_failure(at);
                }
                return;
            }
        };
        let was_failing = self.read_failures > 0;
        if !self.apply_telemetry(tel, at) {
            self.record_read_failure();
            if self.read_failures >= READ_FAILURE_LIMIT {
                self.handle_software_read_failure(at);
            }
            return;
        }
        if was_failing {
            self.notice = "遥测读取已恢复，控制目标保持不变。".to_string();
        }
        let Some(max) = self.max_temp() else {
            self.record_read_failure();
            return;
        };
        if max >= PROTECT_ENTER_C {
            self.enter_protection(at, true);
            return;
        }
        let floor = self.floor.percent();
        let desired: Vec<u8> = match self.phase {
            Phase::Manual => self
                .targets
                .iter()
                .map(|t| clamp_to_floor(*t, floor))
                .collect(),
            Phase::Curve => {
                let pct = clamp_to_floor(evaluate_curve(&self.curve_points, max), floor);
                vec![pct; self.fan_count]
            }
            _ => return,
        };
        if desired.len() != self.fan_count {
            self.record_read_failure();
            return;
        }
        if desired != self.targets {
            let old = self.targets.clone();
            match self.write_all_and_verify(&desired, at) {
                Ok(()) => {
                    self.owner = Owner::Software;
                    self.targets = desired.clone();
                    self.last_error.clear();
                    self.notice = if self.phase == Phase::Curve {
                        format!(
                            "曲线控制：最高温度 {max:.0}°C，目标已调整为 {}（原 {}），读回一致。",
                            self.fmt_targets(&desired),
                            self.fmt_targets(&old)
                        )
                    } else {
                        format!(
                            "安全下限随温度升高：目标已从 {} 提高到 {} 并读回确认。",
                            self.fmt_targets(&old),
                            self.fmt_targets(&desired)
                        )
                    };
                }
                Err(WriteFailure::Mismatch(detail)) => {
                    let reason =
                        format!("检测到固件/FnKey 重新接管，读回占空比与目标不一致（{detail}）");
                    self.auto_fallback(at, &reason, false);
                }
                Err(WriteFailure::Other(err)) => {
                    let reason = format!("写入目标或写入后读回失败（{err}）");
                    self.auto_fallback(at, &reason, true);
                }
            }
            return;
        }
        // 目标没变：核对实际读回，偏离即视为固件重新接管，不抢写。
        let readings = self.readings.clone();
        let targets = self.targets.clone();
        if let Some(detail) = self.duty_mismatch(&readings, &targets) {
            let reason = format!("检测到固件/FnKey 重新接管，读回占空比与目标不一致（{detail}）");
            self.auto_fallback(at, &reason, false);
        }
    }

    fn refresh_protect(&mut self, at: Instant) {
        if !self.write_session || self.owner != Owner::Software {
            let tel = match self.backend.read_telemetry() {
                Ok(tel) => tel,
                Err(_) => {
                    self.record_read_failure();
                    return;
                }
            };
            let was_failing = self.read_failures > 0;
            if !self.apply_telemetry(tel, at) {
                self.record_read_failure();
                return;
            }
            if was_failing {
                self.notice = "遥测读取已恢复；继续高温保护监测。".to_string();
            }
            self.update_latch_from_readings();
            if !self.protection_latch && self.phase == Phase::Protect {
                self.phase = Phase::Auto;
                self.owner = Owner::Firmware;
                self.targets.clear();
                self.last_error.clear();
                self.notice =
                    "最高温度已降至 80°C 或以下，高温保护解除，继续由固件自动控制。".to_string();
            }
            return;
        }

        // owner == Software：当前由本程序写入 100% 并持有保护锁存。
        let tel = match self.backend.read_telemetry() {
            Ok(tel) => tel,
            Err(_) => {
                self.record_read_failure();
                if self.read_failures >= READ_FAILURE_LIMIT {
                    self.handle_software_read_failure(at);
                }
                return;
            }
        };
        let was_failing = self.read_failures > 0;
        if !self.apply_telemetry(tel, at) {
            self.record_read_failure();
            if self.read_failures >= READ_FAILURE_LIMIT {
                self.handle_software_read_failure(at);
            }
            return;
        }
        if was_failing {
            self.notice = "遥测读取已恢复；高温保护仍保持，软件目标 100%。".to_string();
        }
        let Some(max) = self.max_temp() else {
            self.record_read_failure();
            return;
        };
        if max <= PROTECT_RELEASE_C {
            // 释放条件满足：先恢复固件自动并读回确认。
            self.protection_latch = true;
            match self.restore_auto_and_confirm(at) {
                Ok(()) => {
                    self.update_latch_from_readings();
                    self.owner = Owner::Firmware;
                    self.targets.clear();
                    self.last_error.clear();
                    if self.protection_latch {
                        self.phase = Phase::Protect;
                        self.notice = "保护解除条件已满足，但恢复自动后的读回仍需保持保护：已由固件自动控制。".to_string();
                    } else {
                        self.phase = Phase::Auto;
                        self.notice =
                            "高温保护解除：已恢复固件自动并读回确认，回到只读 AUTO。".to_string();
                    }
                    return;
                }
                Err(auto_err) => {
                    self.fallback_after_release_failure(at, &auto_err);
                    return;
                }
            }
        }
        // 保护仍锁存：核对软件写入的 100% 是否仍在；偏离视为固件重新接管。
        let readings = self.readings.clone();
        let targets = vec![100u8; self.fan_count];
        if let Some(detail) = self.duty_mismatch(&readings, &targets) {
            match self.restore_auto_and_confirm(at) {
                Ok(()) => {
                    self.owner = Owner::Firmware;
                    self.targets.clear();
                    self.last_error.clear();
                    self.protection_latch = false;
                    self.update_latch_from_readings();
                    self.phase = if self.protection_latch {
                        Phase::Protect
                    } else {
                        Phase::Auto
                    };
                    self.notice = format!(
                        "高温保护期间检测到固件/FnKey 重新接管（{detail}）；已切回固件自动并显示实际读数，不再抢写 100%。"
                    );
                }
                Err(auto_err) => {
                    self.phase = Phase::Fault;
                    self.owner = Owner::Unknown;
                    self.targets.clear();
                    self.telemetry_ok = false;
                    self.last_error = format!(
                        "高温保护期间检测到占空比偏离 100%（{detail}），恢复固件自动失败：{auto_err}；未重复抢写，请立即检查散热并重试恢复。"
                    );
                }
            }
        }
    }

    /// 进入（或维持）高温保护锁存。
    /// `from_software == true` 表示当前由本程序控制：立即写全部通道 100% 并读回。
    pub(super) fn enter_protection(&mut self, at: Instant, from_software: bool) {
        self.protection_latch = true;
        self.floor = FloorBand::High;
        self.floor_valid = true;
        if from_software && self.write_session && self.owner == Owner::Software {
            let targets = vec![100u8; self.fan_count];
            match self.write_all_and_verify(&targets, at) {
                Ok(()) => {
                    self.phase = Phase::Protect;
                    self.owner = Owner::Software;
                    self.targets = targets;
                    self.last_error.clear();
                    self.notice = "最高温度达到 85°C：已立即写入两路 100% 并读回确认。".to_string();
                    return;
                }
                Err(err) => match self.restore_auto_and_confirm(at) {
                    Ok(()) => {
                        self.phase = Phase::Protect;
                        self.owner = Owner::Firmware;
                        self.targets.clear();
                        self.last_error.clear();
                        self.update_latch_from_readings();
                        if !self.protection_latch {
                            self.phase = Phase::Auto;
                            self.notice = format!(
                                "最高温度达到 85°C：两路 100% 写入未确认（{err}），已恢复固件自动并读回确认；读回温度已不满足保护锁存条件，回到只读 AUTO。"
                            );
                        } else {
                            self.notice = format!(
                                "最高温度达到 85°C：两路 100% 写入未确认（{err}），已恢复固件自动并读回确认。"
                            );
                        }
                        return;
                    }
                    Err(auto_err) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Unknown;
                        self.targets.clear();
                        self.telemetry_ok = false;
                        self.last_error = format!(
                            "高温保护：两路 100% 写入未确认（{err}），恢复固件自动也失败（{auto_err}）。请立即关机检查散热。"
                        );
                        return;
                    }
                },
            }
        }
        if self.phase != Phase::Fault {
            self.phase = Phase::Protect;
            self.owner = Owner::Firmware;
            self.targets.clear();
            self.notice =
                "最高温度达到 85°C，进入高温保护；AUTO 模式不写入目标占空比。".to_string();
            self.update_latch_from_readings();
            if !self.protection_latch {
                self.phase = Phase::Auto;
            }
        }
    }

    /// 睡眠/恢复：重新建立安全 AUTO，不能延续之前的软件目标。
    pub(super) fn handle_resume(&mut self, at: Instant) {
        self.notice = "检测到睡眠/恢复，正在重新读取并回到安全的 AUTO 状态。".to_string();
        self.read_failures = 0;
        if !self.write_session {
            match self.backend.read_telemetry() {
                Ok(tel) => {
                    if self.apply_telemetry(tel, at) {
                        self.phase = Phase::Auto;
                        self.owner = Owner::Firmware;
                        self.targets.clear();
                        self.protection_latch = false;
                        self.update_latch_from_readings();
                        if self.protection_latch {
                            self.phase = Phase::Protect;
                        }
                        self.last_error.clear();
                        self.notice =
                            "睡眠恢复后已重新读取；当前为只读模式，由固件管理风扇。".to_string();
                    } else {
                        self.last_error = "睡眠恢复后返回的遥测无效。".to_string();
                    }
                }
                Err(err) => {
                    self.telemetry_ok = false;
                    self.last_error =
                        format!("睡眠恢复后读取遥测失败：{err}；只读模式未执行写入。");
                }
            }
            return;
        }

        match self.restore_auto_and_confirm(at) {
            Ok(()) => {
                self.owner = Owner::Firmware;
                self.targets.clear();
                self.protection_latch = false;
                self.update_latch_from_readings();
                self.last_error.clear();
                if self.protection_latch {
                    self.phase = Phase::Protect;
                    self.notice =
                        "睡眠恢复后已恢复固件自动并读回确认；当前处于高温保护。".to_string();
                } else {
                    self.phase = Phase::Auto;
                    self.notice = "睡眠恢复后已恢复固件自动并读回确认，回到只读 AUTO。".to_string();
                }
            }
            Err(auto_err) => {
                let targets = vec![100u8; self.fan_count];
                match self.write_all_and_verify(&targets, at) {
                    Ok(()) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Software;
                        self.targets = targets;
                        self.update_latch_from_readings();
                        self.last_error = format!(
                            "睡眠恢复后恢复固件自动失败（{auto_err}）；已先将两路设为 100% 并读回确认。控制权未确认，请重试恢复固件自动。"
                        );
                    }
                    Err(err) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Unknown;
                        self.targets.clear();
                        self.telemetry_ok = false;
                        self.last_error = format!(
                            "睡眠恢复后恢复固件自动失败（{auto_err}），两路 100% 回退也未确认（{err}）。请立即检查散热。"
                        );
                    }
                }
            }
        }
    }

    /// 软件控制模式下连续 3 次读取失败的强制回退。
    pub(super) fn handle_software_read_failure(&mut self, at: Instant) {
        match self.restore_auto_and_confirm(at) {
            Ok(()) => {
                self.owner = Owner::Firmware;
                self.targets.clear();
                self.protection_latch = false;
                self.update_latch_from_readings();
                self.last_error.clear();
                if self.protection_latch {
                    self.phase = Phase::Protect;
                    self.notice =
                        "软件控制模式连续 3 次读取失败；已恢复固件自动并读回确认，当前处于高温保护。".to_string();
                } else {
                    self.phase = Phase::Auto;
                    self.notice =
                        "软件控制模式连续 3 次读取失败；已恢复固件自动并读回确认，回到只读 AUTO。"
                            .to_string();
                }
            }
            Err(auto_err) => {
                let targets = vec![100u8; self.fan_count];
                match self.write_all_and_verify(&targets, at) {
                    Ok(()) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Software;
                        self.targets = targets;
                        self.update_latch_from_readings();
                        self.last_error = format!(
                            "软件控制模式连续 3 次读取失败；恢复固件自动失败（{auto_err}），已先将两路设为 100% 并读回确认。控制权未确认，请重试恢复固件自动。"
                        );
                    }
                    Err(err) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Unknown;
                        self.targets.clear();
                        self.telemetry_ok = false;
                        self.last_error = format!(
                            "软件控制模式连续 3 次读取失败；恢复固件自动失败（{auto_err}），两路 100% 回退也未确认（{err}）。请立即关机检查散热。"
                        );
                    }
                }
            }
        }
    }

    /// 0x69 恢复自动并读回确认。已验证协议没有所有者查询，这是最强确认。
    pub(super) fn restore_auto_and_confirm(&mut self, at: Instant) -> Result<(), String> {
        if !self.write_session {
            return Err("只读模式不执行恢复命令".to_string());
        }
        let expected = self.expected_channels();
        if self.fan_count != expected {
            return Err(format!(
                "无法恢复固件自动：当前通道数 {}，期望 {expected}",
                self.fan_count
            ));
        }
        self.backend
            .restore_auto(self.fan_count)
            .map_err(|e| format!("恢复固件自动命令失败：{e}"))?;
        let tel = self
            .backend
            .read_telemetry()
            .map_err(|e| format!("恢复固件自动后读回确认失败：{e}"))?;
        if tel.fan_count != self.fan_count || tel.channels.len() < self.fan_count {
            return Err(format!(
                "恢复自动后读回通道数 {} 与 {} 不一致",
                tel.fan_count, self.fan_count
            ));
        }
        if !self.apply_telemetry(tel, at) {
            return Err("恢复自动后读回遥测无效".to_string());
        }
        Ok(())
    }

    /// 逐通道写入并读回；不重试、不使用批量命令。读回不一致归为 `Mismatch`。
    pub(super) fn write_all_and_verify(
        &mut self,
        targets: &[u8],
        at: Instant,
    ) -> Result<(), WriteFailure> {
        if !self.write_session {
            return Err(WriteFailure::Other(format!(
                "只读模式禁止写入：{}",
                self.read_only_reason
            )));
        }
        let expected = self.expected_channels();
        if self.fan_count != expected || targets.len() != self.fan_count {
            return Err(WriteFailure::Other(format!(
                "写入已禁用：当前通道数 {}，期望 {expected}，目标数 {}",
                self.fan_count,
                targets.len()
            )));
        }
        let raws: Vec<u8> = targets.iter().map(|p| duty_to_raw(*p)).collect();
        for (ch, raw) in raws.iter().enumerate() {
            self.backend.write_channel(ch, *raw).map_err(|e| {
                WriteFailure::Other(format!("通道 {} 写入 {}% 失败：{e}", ch + 1, targets[ch]))
            })?;
        }
        let tel = self
            .backend
            .read_telemetry()
            .map_err(|e| WriteFailure::Other(format!("写入后读回失败：{e}")))?;
        if tel.fan_count != self.fan_count || tel.channels.len() < self.fan_count {
            return Err(WriteFailure::Other(format!(
                "读回通道数 {} 与已确认的 {} 不一致",
                tel.fan_count, self.fan_count
            )));
        }
        if !self.apply_telemetry(tel, at) {
            return Err(WriteFailure::Other("写入后读回的遥测无效".to_string()));
        }
        let readings = self.readings.clone();
        if let Some(detail) = self.duty_mismatch(&readings, targets) {
            return Err(WriteFailure::Mismatch(detail));
        }
        Ok(())
    }

    /// 逐通道比较原始占空比字节，返回差异描述；全部一致返回 `None`。
    pub(super) fn duty_mismatch(
        &self,
        readings: &[ChannelReading],
        targets: &[u8],
    ) -> Option<String> {
        let mut bad: Vec<String> = Vec::new();
        for (i, target) in targets.iter().enumerate() {
            let raw = duty_to_raw(*target);
            match readings.get(i) {
                None => bad.push(format!("通道 {} 缺失读回", i + 1)),
                Some(actual) => {
                    if actual.duty_raw != raw {
                        bad.push(format!(
                            "通道 {} 期望 {}%（raw {raw}），实际 {}%（raw {}）",
                            i + 1,
                            target,
                            actual.duty_percent,
                            actual.duty_raw
                        ));
                    }
                }
            }
        }
        if bad.is_empty() {
            None
        } else {
            Some(bad.join("；"))
        }
    }
}
