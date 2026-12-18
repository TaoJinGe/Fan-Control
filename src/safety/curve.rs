//! 温度 → 转速自定义曲线：验证、归一化与分段线性插值。
//!
//! 曲线输出只是“请求值”，引擎仍会套用安全下限、读回校验与 85°C 高温保护。
//! 任何非法点列都会被拒绝，不静默使用错误数据。

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub temperature_c: f32,
    pub percent: f32,
}

pub const MIN_POINTS: usize = 2;
pub const MAX_POINTS: usize = 12;
pub const MIN_TEMP_C: f32 = 0.0;
pub const MAX_TEMP_C: f32 = 100.0;

/// 默认曲线：低温安静、随温度平滑上升、85°C 时 100%。
pub fn default_curve() -> Vec<CurvePoint> {
    [
        (40.0, 40.0),
        (55.0, 46.0),
        (65.0, 58.0),
        (75.0, 76.0),
        (82.0, 92.0),
        (85.0, 100.0),
    ]
    .into_iter()
    .map(|(temperature_c, percent)| CurvePoint {
        temperature_c,
        percent,
    })
    .collect()
}

fn point_ok(p: &CurvePoint) -> bool {
    p.temperature_c.is_finite()
        && p.percent.is_finite()
        && (MIN_TEMP_C..=MAX_TEMP_C).contains(&p.temperature_c)
        && (0.0..=100.0).contains(&p.percent)
}

/// 严格验证：点数量 2..=12、有限且在范围内、温度严格递增。
pub fn validate_curve(points: &[CurvePoint]) -> Result<(), String> {
    if !(MIN_POINTS..=MAX_POINTS).contains(&points.len()) {
        return Err(format!(
            "曲线需要 {MIN_POINTS}–{MAX_POINTS} 个节点（当前 {} 个）",
            points.len()
        ));
    }
    let mut last = f32::NEG_INFINITY;
    for (i, p) in points.iter().enumerate() {
        if !point_ok(p) {
            return Err(format!("第 {} 个节点超出有效范围", i + 1));
        }
        if p.temperature_c <= last {
            return Err("曲线节点温度必须严格递增".to_string());
        }
        last = p.temperature_c;
    }
    Ok(())
}

/// 排序、去重（同温度保留后者）并限制数量；仍非法时返回错误。
pub fn normalize_curve(points: &[CurvePoint]) -> Result<Vec<CurvePoint>, String> {
    if points.len() < MIN_POINTS {
        return Err("曲线至少需要 2 个节点".to_string());
    }
    let mut sorted: Vec<CurvePoint> = points.iter().copied().filter(point_ok).collect();
    sorted.sort_by(|a, b| {
        a.temperature_c
            .partial_cmp(&b.temperature_c)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut out: Vec<CurvePoint> = Vec::new();
    for p in sorted {
        if let Some(last) = out.last_mut() {
            if (last.temperature_c - p.temperature_c).abs() < 0.01 {
                *last = p;
                continue;
            }
        }
        out.push(p);
    }
    if out.len() > MAX_POINTS {
        out.truncate(MAX_POINTS);
    }
    validate_curve(&out)?;
    Ok(out)
}

/// 分段线性插值；温度低于首点取首点值，高于末点取末点值。
/// 返回四舍五入后的整数百分比（0..=100）。
pub fn evaluate_curve(points: &[CurvePoint], temp_c: f32) -> u8 {
    if points.is_empty() {
        return 0;
    }
    let value = if temp_c <= points[0].temperature_c {
        points[0].percent
    } else if let Some(last) = points.last() {
        if temp_c >= last.temperature_c {
            last.percent
        } else {
            let mut value = last.percent;
            for pair in points.windows(2) {
                let (a, b) = (&pair[0], &pair[1]);
                if temp_c >= a.temperature_c && temp_c <= b.temperature_c {
                    let span = (b.temperature_c - a.temperature_c).max(f32::EPSILON);
                    let t = ((temp_c - a.temperature_c) / span).clamp(0.0, 1.0);
                    value = a.percent + (b.percent - a.percent) * t;
                    break;
                }
            }
            value
        }
    } else {
        points[0].percent
    };
    value.round().clamp(0.0, 100.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pts(pairs: &[(f32, f32)]) -> Vec<CurvePoint> {
        pairs
            .iter()
            .map(|&(temperature_c, percent)| CurvePoint {
                temperature_c,
                percent,
            })
            .collect()
    }

    #[test]
    fn default_curve_is_valid_and_reaches_full_speed_at_85() {
        let c = default_curve();
        validate_curve(&c).unwrap();
        assert_eq!(evaluate_curve(&c, 85.0), 100);
        assert_eq!(evaluate_curve(&c, 40.0), 40);
        assert_eq!(evaluate_curve(&c, 0.0), 40);
        assert_eq!(evaluate_curve(&c, 120.0), 100);
    }

    #[test]
    fn interpolates_linearly_and_rounds() {
        let c = pts(&[(40.0, 40.0), (60.0, 80.0)]);
        assert_eq!(evaluate_curve(&c, 50.0), 60);
        assert_eq!(evaluate_curve(&c, 41.0), 42);
        assert_eq!(evaluate_curve(&c, 59.0), 78);
    }

    #[test]
    fn rejects_bad_curves() {
        assert!(validate_curve(&pts(&[(40.0, 40.0)])).is_err());
        assert!(validate_curve(&pts(&[(40.0, 40.0), (40.0, 60.0)])).is_err());
        assert!(validate_curve(&pts(&[(40.0, 40.0), (50.0, 101.0)])).is_err());
        assert!(validate_curve(&pts(&[(40.0, -1.0), (50.0, 50.0)])).is_err());
        assert!(validate_curve(&[
            CurvePoint {
                temperature_c: f32::NAN,
                percent: 50.0
            },
            CurvePoint {
                temperature_c: 60.0,
                percent: 50.0
            }
        ])
        .is_err());
        let many: Vec<CurvePoint> = (0..13)
            .map(|i| CurvePoint {
                temperature_c: i as f32,
                percent: 50.0,
            })
            .collect();
        assert!(validate_curve(&many).is_err());
    }

    #[test]
    fn normalize_sorts_and_dedups() {
        let out = normalize_curve(&pts(&[(60.0, 70.0), (40.0, 40.0), (60.0, 80.0)])).unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].percent, 40.0);
        assert_eq!(out[1].percent, 80.0);
        assert!(normalize_curve(&pts(&[(40.0, 40.0), (60.0, 200.0)])).is_err());
    }
}
