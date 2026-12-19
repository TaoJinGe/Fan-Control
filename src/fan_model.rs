//! 风扇转速自校准模型：从真实遥测学习每路风扇的 100% 稳态基线与
//! 占空比→稳态 RPM 映射，用于预测目标转速并计算实测转速占比。
//!
//! 厂商协议只提供当前 RPM 与占空比原始字节，没有“额定最高转速”寄存器，
//! 因此基线取实测 100% 稳态读数的最大值，其他档位通过稳态观测自适应学习。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::hardware::protocol::MAX_FAN_CHANNELS;

pub const FAN_MODEL_SCHEMA_VERSION: u32 = 1;
pub const FAN_MODEL_FILE: &str = "fan_model.json";
pub const MAX_VALID_RPM: u32 = 30_000;
/// 同一占空比下 RPM 连续稳定这么久才作为学习样本；避免把升/降速过渡值当稳态。
pub const SETTLE_WINDOW: Duration = Duration::from_secs(4);
/// 相邻两次观测间隔超过此值（睡眠/卡顿）则重新开始稳定窗口。
const MAX_OBSERVATION_GAP: Duration = Duration::from_secs(8);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RpmAnchor {
    pub duty_percent: u8,
    pub rpm: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelFanModel {
    /// 100% 占空比下观测到的最高稳态 RPM。协议无额定转速寄存器，这是实测参考上限。
    pub max_rpm: Option<u32>,
    /// 非 100% 档位的稳态实测点；100% 点由 `max_rpm` 表示，避免重复。
    pub anchors: Vec<RpmAnchor>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FanSpeedModel {
    pub schema_version: u32,
    pub channels: Vec<ChannelFanModel>,
}

impl Default for FanSpeedModel {
    fn default() -> Self {
        Self {
            schema_version: FAN_MODEL_SCHEMA_VERSION,
            channels: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RpmBasis {
    /// 该占空比有稳态实测点（含 100% 基线）。
    Measured,
    /// 位于两个已测稳态点之间，线性插值。
    Interpolated,
    /// 位于已测范围之外，用最近两点线性外推。
    Extrapolated,
    /// 只有一个已知点，按与占空比成正比粗估。
    Proportional,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RpmPrediction {
    pub rpm: u32,
    pub basis: RpmBasis,
}

fn valid_rpm(rpm: u32) -> bool {
    (1..=MAX_VALID_RPM).contains(&rpm)
}

fn rpm_tolerance(base: u32) -> u32 {
    (base / 150).max(12)
}

impl ChannelFanModel {
    /// 占空比→稳态 RPM 预测。没有任何校准点时返回 None，不编造转速。
    pub fn prediction_at(&self, duty_percent: u8) -> Option<RpmPrediction> {
        let duty = duty_percent.min(100);
        let mut points: Vec<(u8, u32)> = self
            .anchors
            .iter()
            .filter(|a| a.duty_percent >= 1 && a.duty_percent < 100 && valid_rpm(a.rpm))
            .map(|a| (a.duty_percent, a.rpm))
            .collect();
        points.sort_unstable_by_key(|p| p.0);
        points.dedup_by_key(|p| p.0);
        if let Some(max_rpm) = self.max_rpm.filter(|r| valid_rpm(*r)) {
            points.push((100, max_rpm));
        }
        if points.is_empty() {
            return None;
        }
        if duty == 0 {
            return Some(RpmPrediction {
                rpm: 0,
                basis: RpmBasis::Proportional,
            });
        }
        if let Some((_, rpm)) = points.iter().find(|(d, _)| *d == duty) {
            return Some(RpmPrediction {
                rpm: *rpm,
                basis: RpmBasis::Measured,
            });
        }
        if points.len() == 1 {
            let (d, rpm) = points[0];
            let scaled = (u64::from(rpm) * u64::from(duty) + u64::from(d) / 2) / u64::from(d);
            return Some(RpmPrediction {
                rpm: scaled.min(u64::from(MAX_VALID_RPM)) as u32,
                basis: RpmBasis::Proportional,
            });
        }
        let first = points[0];
        let last = points[points.len() - 1];
        let (a, b, basis) = if duty < first.0 {
            (first, points[1], RpmBasis::Extrapolated)
        } else if duty > last.0 {
            (points[points.len() - 2], last, RpmBasis::Extrapolated)
        } else {
            let pair = points.windows(2).find(|w| w[0].0 < duty && duty < w[1].0)?;
            (pair[0], pair[1], RpmBasis::Interpolated)
        };
        let span = f64::from(b.0 - a.0);
        let raw = f64::from(a.1) + (f64::from(duty) - f64::from(a.0)) * f64::from(b.1 - a.1) / span;
        let mut rpm = raw.round().clamp(0.0, f64::from(MAX_VALID_RPM)) as u32;
        if let Some(max_rpm) = self.max_rpm.filter(|r| valid_rpm(*r)) {
            rpm = rpm.min(max_rpm);
        }
        Some(RpmPrediction { rpm, basis })
    }

    /// 给定转速占实测 100% 基线的百分比；未获得 100% 基线时返回 None。
    pub fn speed_percent(&self, rpm: u32) -> Option<f32> {
        self.max_rpm
            .filter(|max| *max > 0)
            .map(|max| rpm as f32 * 100.0 / max as f32)
    }
}

impl FanSpeedModel {
    pub fn channel(&self, index: usize) -> Option<&ChannelFanModel> {
        self.channels.get(index)
    }

    /// 记录一个已经稳定在 `duty_percent` 的 RPM 样本；返回模型内容是否发生实质更新。
    pub fn learn_stable(&mut self, channel: usize, duty_percent: u8, rpm: u32) -> bool {
        if channel >= MAX_FAN_CHANNELS || duty_percent == 0 || !valid_rpm(rpm) {
            return false;
        }
        if self.channels.len() <= channel {
            self.channels
                .resize_with(channel + 1, ChannelFanModel::default);
        }
        let entry = &mut self.channels[channel];
        if duty_percent >= 100 {
            if entry.max_rpm.is_none_or(|old| rpm > old) {
                entry.max_rpm = Some(rpm);
                return true;
            }
            return false;
        }
        if let Some(anchor) = entry
            .anchors
            .iter_mut()
            .find(|a| a.duty_percent == duty_percent)
        {
            let tolerance = (anchor.rpm / 16).max(50);
            if rpm.abs_diff(anchor.rpm) > tolerance {
                anchor.rpm = rpm;
                return true;
            }
            return false;
        }
        entry.anchors.push(RpmAnchor { duty_percent, rpm });
        entry.anchors.sort_unstable_by_key(|a| a.duty_percent);
        true
    }

    /// 清理磁盘读入的数据：丢弃无法物理成立的 RPM/档位，按档位排序去重。
    pub fn sanitize(&mut self) {
        self.schema_version = FAN_MODEL_SCHEMA_VERSION;
        self.channels.truncate(MAX_FAN_CHANNELS);
        for channel in &mut self.channels {
            channel.max_rpm = channel.max_rpm.filter(|r| valid_rpm(*r));
            let mut anchors = BTreeMap::new();
            for anchor in channel.anchors.drain(..) {
                if !(1..=100).contains(&anchor.duty_percent) || !valid_rpm(anchor.rpm) {
                    continue;
                }
                if anchor.duty_percent == 100 {
                    channel.max_rpm = Some(channel.max_rpm.unwrap_or(0).max(anchor.rpm));
                } else {
                    let value = anchors.entry(anchor.duty_percent).or_insert(anchor.rpm);
                    *value = (*value).max(anchor.rpm);
                }
            }
            channel.anchors = anchors
                .into_iter()
                .map(|(duty_percent, rpm)| RpmAnchor { duty_percent, rpm })
                .collect();
        }
    }
}

#[derive(Debug)]
pub struct FanModelStore {
    path: PathBuf,
}

impl FanModelStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn default_location() -> Self {
        Self::new(crate::settings::data_dir().join(FAN_MODEL_FILE))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> FanSpeedModel {
        let Ok(bytes) = fs::read(&self.path) else {
            return FanSpeedModel::default();
        };
        match serde_json::from_slice::<FanSpeedModel>(&bytes) {
            Ok(mut model) => {
                model.sanitize();
                model
            }
            Err(_) => FanSpeedModel::default(),
        }
    }

    pub fn save(&self, model: &FanSpeedModel) -> Result<(), String> {
        let dir = self
            .path
            .parent()
            .ok_or_else(|| "转速模型路径没有父目录".to_string())?;
        fs::create_dir_all(dir).map_err(|e| format!("创建转速模型目录失败：{e}"))?;
        let mut clean = model.clone();
        clean.sanitize();
        let json =
            serde_json::to_vec_pretty(&clean).map_err(|e| format!("序列化转速模型失败：{e}"))?;
        let tmp = self.path.with_extension("json.tmp");
        {
            use std::io::Write;
            let mut file =
                fs::File::create(&tmp).map_err(|e| format!("创建转速模型临时文件失败：{e}"))?;
            file.write_all(&json)
                .map_err(|e| format!("写入转速模型临时文件失败：{e}"))?;
            file.sync_all()
                .map_err(|e| format!("同步转速模型临时文件失败：{e}"))?;
        }
        if let Err(err) = fs::rename(&tmp, &self.path) {
            let _ = fs::remove_file(&tmp);
            return Err(format!("替换转速模型文件失败：{err}"));
        }
        Ok(())
    }

    pub fn clear(&self) -> Result<(), String> {
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("删除转速模型文件失败：{err}")),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct ChannelStability {
    duty_percent: Option<u8>,
    last_at: Option<Instant>,
    window_start: Option<Instant>,
    base_rpm: u32,
    sum_rpm: u64,
    samples: u32,
}

impl ChannelStability {
    fn clear(&mut self) {
        *self = Self::default();
    }
}

/// 每路独立的稳态检测器：占空比不变、RPM 在量化误差范围内且持续
/// `SETTLE_WINDOW` 才输出平均 RPM；换挡或 RPM 明显变化会重新计时。
#[derive(Clone, Debug, Default)]
pub struct RpmStabilityTracker {
    channels: Vec<ChannelStability>,
}

impl RpmStabilityTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.channels.clear();
    }

    pub fn observe(
        &mut self,
        channel: usize,
        duty_percent: u8,
        rpm: u32,
        at: Instant,
    ) -> Option<u32> {
        if channel >= MAX_FAN_CHANNELS {
            return None;
        }
        if self.channels.len() <= channel {
            self.channels
                .resize_with(channel + 1, ChannelStability::default);
        }
        let state = &mut self.channels[channel];
        if duty_percent == 0 || duty_percent > 100 || rpm == 0 || !valid_rpm(rpm) {
            state.clear();
            return None;
        }
        let gap_too_long = state
            .last_at
            .is_some_and(|last| at.saturating_duration_since(last) > MAX_OBSERVATION_GAP);
        let restart = gap_too_long
            || state.duty_percent != Some(duty_percent)
            || state.window_start.is_none()
            || rpm.abs_diff(state.base_rpm) > rpm_tolerance(state.base_rpm);
        state.last_at = Some(at);
        if restart {
            state.duty_percent = Some(duty_percent);
            state.window_start = Some(at);
            state.base_rpm = rpm;
            state.sum_rpm = u64::from(rpm);
            state.samples = 1;
            return None;
        }
        state.sum_rpm = state.sum_rpm.saturating_add(u64::from(rpm));
        state.samples = state.samples.saturating_add(1);
        let start = state.window_start?;
        if at.saturating_duration_since(start) < SETTLE_WINDOW {
            return None;
        }
        let mean = (state.sum_rpm + u64::from(state.samples) / 2) / u64::from(state.samples);
        Some(mean.min(u64::from(MAX_VALID_RPM)) as u32)
    }
}

#[cfg(test)]
mod tests;
