//! 安全状态机测试支撑：确定性测试替身与可控时钟。
//!
//! 这些替身仅用于单元测试，绝不编译进生产构建；生产路径只注入真实适配器。

mod high_temp;
mod recovery;
mod state_machine;

use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::hardware::identity::SystemIdentity;
use crate::hardware::protocol::{duty_to_raw, raw_to_duty};
use crate::hardware::{ChannelReading, FanBackend, HardwareError, Telemetry};

use super::Engine;

#[derive(Debug, Default)]
pub(super) struct MockState {
    pub temps: Vec<f32>,
    pub duty_raw: Vec<u8>,
    pub fan_count: usize,
    pub fail_reads_remaining: u32,
    pub fail_restore: bool,
    pub fail_write: bool,
    pub ignore_writes: bool,
    pub restore_to_raw: Vec<u8>,
    pub write_visibility_delay_reads: u32,
    pub restore_visibility_delay_reads: u32,
    pub stale_write_reads_remaining: u32,
    pub stale_restore_reads_remaining: u32,
    pub visible_duty_raw: Vec<u8>,
    pub writes: Vec<(usize, u8)>,
    pub restore_calls: usize,
    pub read_calls: usize,
    pub expected_channels: usize,
}

pub(super) struct MockBackend {
    state: Arc<Mutex<MockState>>,
    identity: SystemIdentity,
}

impl MockBackend {
    fn new(
        temps: [f32; 2],
        duty_percent: u8,
        restore_percent: u8,
        write_eligible: bool,
    ) -> (Self, Arc<Mutex<MockState>>) {
        let raw = duty_to_raw(duty_percent);
        let initial_raw = vec![raw; 2];
        let state = Arc::new(Mutex::new(MockState {
            temps: temps.to_vec(),
            duty_raw: initial_raw.clone(),
            visible_duty_raw: initial_raw,
            fan_count: 2,
            restore_to_raw: vec![duty_to_raw(restore_percent); 2],
            expected_channels: 2,
            ..Default::default()
        }));
        let mut identity = SystemIdentity::fixture();
        if !write_eligible {
            identity.write_eligible = false;
            identity.write_block_reason = "测试：写入门禁未通过".to_string();
        }
        (
            Self {
                state: Arc::clone(&state),
                identity,
            },
            state,
        )
    }

    pub(super) fn eligible(
        temps: [f32; 2],
        duty_percent: u8,
        restore_percent: u8,
    ) -> (Self, Arc<Mutex<MockState>>) {
        Self::new(temps, duty_percent, restore_percent, true)
    }

    pub(super) fn read_only(temps: [f32; 2], duty_percent: u8) -> (Self, Arc<Mutex<MockState>>) {
        Self::new(temps, duty_percent, duty_percent, false)
    }
}

impl FanBackend for MockBackend {
    fn identity(&self) -> &SystemIdentity {
        &self.identity
    }

    fn expected_channels(&self) -> usize {
        self.state.lock().unwrap().expected_channels
    }

    fn is_write_eligible(&self) -> bool {
        self.identity.write_eligible
    }

    fn read_telemetry(&mut self) -> Result<Telemetry, HardwareError> {
        let mut state = self.state.lock().unwrap();
        state.read_calls += 1;
        if state.fail_reads_remaining > 0 {
            state.fail_reads_remaining -= 1;
            return Err(HardwareError::new("模拟读取失败"));
        }
        let stale = if state.stale_write_reads_remaining > 0 {
            state.stale_write_reads_remaining -= 1;
            true
        } else if state.stale_restore_reads_remaining > 0 {
            state.stale_restore_reads_remaining -= 1;
            true
        } else {
            state.visible_duty_raw = state.duty_raw.clone();
            false
        };
        let raw_source = if stale {
            state.visible_duty_raw.clone()
        } else {
            state.duty_raw.clone()
        };
        let channels = (0..state.fan_count)
            .map(|i| {
                let raw = raw_source[i % raw_source.len()];
                ChannelReading {
                    index: i,
                    temperature_c: state.temps[i % state.temps.len()],
                    duty_raw: raw,
                    duty_percent: raw_to_duty(raw),
                    counter: 411,
                    rpm: 5246,
                }
            })
            .collect();
        Ok(Telemetry {
            fan_count: state.fan_count,
            channels,
            read_at: Instant::now(),
        })
    }

    fn write_channel(&mut self, channel: usize, raw: u8) -> Result<(), HardwareError> {
        let mut state = self.state.lock().unwrap();
        state.writes.push((channel, raw));
        if state.fail_write {
            return Err(HardwareError::new("模拟写入失败"));
        }
        if !state.ignore_writes {
            if state.write_visibility_delay_reads > 0 && state.stale_write_reads_remaining == 0 {
                state.visible_duty_raw = state.duty_raw.clone();
                state.stale_write_reads_remaining = state.write_visibility_delay_reads;
            }
            state.duty_raw[channel] = raw;
        }
        Ok(())
    }

    fn restore_auto(&mut self, fan_count: usize) -> Result<(), HardwareError> {
        let mut state = self.state.lock().unwrap();
        state.restore_calls += 1;
        if state.fail_restore {
            return Err(HardwareError::new("模拟恢复自动失败"));
        }
        if state.restore_visibility_delay_reads > 0 && state.stale_restore_reads_remaining == 0 {
            state.visible_duty_raw = state.duty_raw.clone();
            state.stale_restore_reads_remaining = state.restore_visibility_delay_reads;
        }
        state.duty_raw = state
            .restore_to_raw
            .iter()
            .copied()
            .take(fan_count)
            .collect();
        while state.duty_raw.len() < fan_count {
            state.duty_raw.push(0);
        }
        Ok(())
    }
}

/// 启动一个可写引擎并完成初始化 tick（会自动发送 0x69 + 读回确认）。
pub(super) fn eligible_engine(
    temps: [f32; 2],
    duty_percent: u8,
    restore_percent: u8,
) -> (Engine, Arc<Mutex<MockState>>, Instant) {
    let (backend, state) = MockBackend::eligible(temps, duty_percent, restore_percent);
    let mut engine = Engine::new(Box::new(backend));
    let t0 = Instant::now();
    let _ = engine.tick(t0);
    (engine, state, t0)
}

pub(super) fn read_only_engine(
    temps: [f32; 2],
    duty_percent: u8,
) -> (Engine, Arc<Mutex<MockState>>, Instant) {
    let (backend, state) = MockBackend::read_only(temps, duty_percent);
    let mut engine = Engine::new(Box::new(backend));
    let t0 = Instant::now();
    let _ = engine.tick(t0);
    (engine, state, t0)
}

pub(super) fn tick_at(engine: &mut Engine, t0: Instant, secs: u64) -> super::SafetySnapshot {
    engine.tick(t0 + std::time::Duration::from_secs(secs))
}

pub(super) fn set_temps(state: &Arc<Mutex<MockState>>, temps: [f32; 2]) {
    state.lock().unwrap().temps = temps.to_vec();
}
