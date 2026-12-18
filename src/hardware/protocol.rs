//! 已验证的 Insyde DCHU 风扇协议纯编解码。
//!
//! 该模块不接触硬件，只负责把厂商 DLL 返回的缓冲区转换为读数，
//! 以及把控制请求编码为已真机验证过的命令负载。所有公式均来自
//! `clevo-fan-control` 既有验证记录（命令 0x0D / 0x0C / 0x04 / 0x69）。

use super::{ChannelReading, HardwareError};

pub const CMD_READ_FAN_COUNT: u32 = 0x0D;
pub const CMD_READ_FAN_DATA: u32 = 0x0C;
pub const CMD_WRITE_CHANNEL: u32 = 0x04;
pub const CMD_RESTORE_AUTO: u32 = 0x69;
pub const MAX_FAN_CHANNELS: usize = 8;
pub const READ_BUFFER_SIZE: usize = 4096;
pub const WRITE_BUFFER_SIZE: usize = 256;
pub const READ_SENTINEL: u8 = 0xA5;

fn protocol_err(message: impl Into<String>) -> HardwareError {
    HardwareError::new(format!(
        "硬件返回的数据不符合已验证协议：{}",
        message.into()
    ))
}

/// 命令 13：`buffer[12]` 给出风扇通道数。
pub fn decode_fan_count(buf: &[u8]) -> Result<usize, HardwareError> {
    if buf.len() < 13 {
        return Err(protocol_err(format!(
            "命令 13 缓冲区过短（{} 字节）",
            buf.len()
        )));
    }
    let count = buf[12] as usize;
    if !(1..=MAX_FAN_CHANNELS).contains(&count) {
        return Err(protocol_err(format!("风扇数量 {count} 超出范围")));
    }
    Ok(count)
}

/// 命令 12：解码全部通道。
///
/// - 通道 i 的温度：`buf[18 + 3*i]`（1..=125 °C）
/// - 通道 i 的原始占空比：`buf[16 + 3*i]`
/// - 通道 i 的转速计数：`buf[2 + 2*i] << 8 | buf[3 + 2*i]`
pub fn decode_telemetry(
    buf: &[u8],
    fan_count: usize,
) -> Result<Vec<ChannelReading>, HardwareError> {
    if !(1..=MAX_FAN_CHANNELS).contains(&fan_count) {
        return Err(protocol_err(format!("风扇数量 {fan_count} 无效")));
    }
    let need = 18 + 3 * fan_count;
    if buf.len() < need {
        return Err(protocol_err(format!(
            "命令 12 缓冲区过短（{} < {need}）",
            buf.len()
        )));
    }
    let mut channels = Vec::with_capacity(fan_count);
    for i in 0..fan_count {
        let temperature = buf[18 + 3 * i];
        if temperature == 0 || temperature > 125 {
            return Err(protocol_err(format!(
                "通道 {} 温度 {temperature} 无效",
                i + 1
            )));
        }
        let raw = buf[16 + 3 * i];
        let counter = u16::from_be_bytes([buf[2 + 2 * i], buf[3 + 2 * i]]);
        channels.push(ChannelReading {
            index: i,
            temperature_c: f32::from(temperature),
            duty_raw: raw,
            duty_percent: raw_to_duty(raw),
            counter,
            rpm: decode_rpm(counter),
        });
    }
    Ok(channels)
}

/// `percent = round(raw * 100 / 255)`。
pub fn raw_to_duty(raw: u8) -> u8 {
    ((u32::from(raw) * 100 + 127) / 255) as u8
}

/// `raw = round(percent * 255 / 100)`，百分比限制在 0..=100。
pub fn duty_to_raw(percent: u8) -> u8 {
    let pct = percent.min(100) as u32;
    ((pct * 255 + 50) / 100) as u8
}

/// `rpm = round(2_156_250 / counter)`；计数为 0 表示风扇停转，是合法读数。
pub fn decode_rpm(counter: u16) -> u32 {
    if counter == 0 {
        0
    } else {
        (2_156_250 + u32::from(counter) / 2) / u32::from(counter)
    }
}

/// 单通道写入负载：清零 256 字节，`[0]=1`、`[1]=通道号(1 起)`、`[2]=raw`、`[6]=0xC1`。
/// 不使用未经验证的 0x68 批量写命令。
pub fn encode_write_channel(
    channel: usize,
    raw: u8,
) -> Result<[u8; WRITE_BUFFER_SIZE], HardwareError> {
    if channel >= MAX_FAN_CHANNELS {
        return Err(protocol_err(format!("写入通道 {channel} 超出范围")));
    }
    let mut buf = [0u8; WRITE_BUFFER_SIZE];
    buf[0] = 1;
    buf[1] = (channel + 1) as u8;
    buf[2] = raw;
    buf[6] = 0xC1;
    Ok(buf)
}

/// 恢复自动：`mask = (1 << count) - 1` 的小端 4 字节。
pub fn encode_restore_auto(fan_count: usize) -> Result<[u8; 4], HardwareError> {
    if !(1..=MAX_FAN_CHANNELS).contains(&fan_count) {
        return Err(protocol_err(format!("恢复自动的风扇数量 {fan_count} 无效")));
    }
    let mask: u32 = (1u32 << fan_count) - 1;
    Ok(mask.to_le_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fan_data(counters: [u16; 2], raws: [u8; 2], temps: [u8; 2]) -> [u8; WRITE_BUFFER_SIZE] {
        let mut buf = [0u8; WRITE_BUFFER_SIZE];
        for i in 0..2 {
            buf[2 + 2 * i..4 + 2 * i].copy_from_slice(&counters[i].to_be_bytes());
            buf[16 + 3 * i] = raws[i];
            buf[18 + 3 * i] = temps[i];
        }
        buf
    }

    #[test]
    fn decodes_reported_machine_readings() {
        let buf = fan_data([411, 389], [255, 255], [88, 94]);
        let ch = decode_telemetry(&buf, 2).unwrap();
        assert_eq!(ch.len(), 2);
        assert_eq!(ch[0].temperature_c, 88.0);
        assert_eq!(ch[0].duty_raw, 255);
        assert_eq!(ch[0].duty_percent, 100);
        assert_eq!(ch[0].counter, 411);
        assert_eq!(ch[0].rpm, 5246);
        assert_eq!(ch[1].temperature_c, 94.0);
        assert_eq!(ch[1].rpm, 5543);
    }

    #[test]
    fn zero_counter_is_valid_stopped_fan() {
        let buf = fan_data([0, 389], [102, 0], [55, 56]);
        let ch = decode_telemetry(&buf, 2).unwrap();
        assert_eq!(ch[0].rpm, 0);
        assert_eq!(ch[0].counter, 0);
        assert_eq!(ch[0].duty_percent, raw_to_duty(102));
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert!(decode_telemetry(&[0u8; 10], 2).is_err());
        assert!(decode_telemetry(&[0u8; 23], 2).is_err());
        assert!(decode_telemetry(&[0u8; 32], 0).is_err());
        assert!(decode_telemetry(&[0u8; 64], 9).is_err());
        let zero_temp = fan_data([1, 1], [1, 1], [0, 40]);
        assert!(decode_telemetry(&zero_temp, 2).is_err());
        let high_temp = fan_data([1, 1], [1, 1], [40, 126]);
        assert!(decode_telemetry(&high_temp, 2).is_err());
    }

    #[test]
    fn decodes_fan_count_with_bounds() {
        let mut buf = [0u8; WRITE_BUFFER_SIZE];
        buf[12] = 2;
        assert_eq!(decode_fan_count(&buf).unwrap(), 2);
        for bad in [0u8, 9, 255] {
            buf[12] = bad;
            assert!(decode_fan_count(&buf).is_err(), "count={bad}");
        }
        assert!(decode_fan_count(&[0u8; 12]).is_err());
        assert_eq!(decode_fan_count(&[0u8; 13]).is_err(), true);
    }

    #[test]
    fn duty_round_trips_every_integer_percent() {
        assert_eq!(raw_to_duty(0), 0);
        assert_eq!(raw_to_duty(255), 100);
        assert_eq!(raw_to_duty(128), 50);
        for p in 0..=100u8 {
            let raw = duty_to_raw(p);
            assert_eq!(raw_to_duty(raw), p, "percent {p} -> raw {raw}");
        }
        assert_eq!(duty_to_raw(101), 255);
    }

    #[test]
    fn rpm_formula_edges() {
        assert_eq!(decode_rpm(0), 0);
        assert_eq!(decode_rpm(1), 2_156_250);
        assert_eq!(decode_rpm(65535), 33);
        assert_eq!(decode_rpm(411), 5246);
    }

    #[test]
    fn encodes_verified_write_payload() {
        let buf = encode_write_channel(1, 204).unwrap();
        assert_eq!(buf.len(), 256);
        assert_eq!((buf[0], buf[1], buf[2], buf[6]), (1, 2, 204, 0xC1));
        assert!(buf[3..6].iter().all(|b| *b == 0));
        assert!(buf[7..].iter().all(|b| *b == 0));
        assert!(encode_write_channel(8, 1).is_err());
    }

    #[test]
    fn encodes_restore_auto_mask() {
        assert_eq!(encode_restore_auto(1).unwrap(), [1, 0, 0, 0]);
        assert_eq!(encode_restore_auto(2).unwrap(), [3, 0, 0, 0]);
        assert_eq!(encode_restore_auto(8).unwrap(), [255, 0, 0, 0]);
        assert!(encode_restore_auto(0).is_err());
        assert!(encode_restore_auto(9).is_err());
    }
}
