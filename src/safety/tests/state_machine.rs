use std::time::{Duration, Instant};

use super::*;
use crate::hardware::protocol::duty_to_raw;
use crate::safety::{
    clamp_to_floor, default_curve, evaluate_curve, CurvePoint, FloorBand, Owner, Phase,
};

#[test]
fn floor_band_hysteresis_and_clamp() {
    assert_eq!(FloorBand::initial(50.0), FloorBand::Low);
    assert_eq!(FloorBand::initial(65.0), FloorBand::Mid);
    assert_eq!(FloorBand::initial(75.0), FloorBand::High);
    assert_eq!(FloorBand::Low.next(true, 65.0), FloorBand::Mid);
    assert_eq!(FloorBand::Low.next(true, 64.9), FloorBand::Low);
    assert_eq!(FloorBand::Mid.next(true, 62.0), FloorBand::Low);
    assert_eq!(FloorBand::Mid.next(true, 62.1), FloorBand::Mid);
    assert_eq!(FloorBand::Mid.next(true, 74.9), FloorBand::Mid);
    assert_eq!(FloorBand::Mid.next(true, 75.0), FloorBand::High);
    assert_eq!(FloorBand::High.next(true, 72.0), FloorBand::Mid);
    assert_eq!(FloorBand::High.next(true, 62.0), FloorBand::Low);
    assert_eq!(FloorBand::High.next(true, 62.1), FloorBand::Mid);
    assert_eq!(FloorBand::High.next(true, 72.1), FloorBand::High);
    assert_eq!(FloorBand::High.next(true, 84.0), FloorBand::High);
    assert_eq!(FloorBand::Low.next(false, 76.0), FloorBand::High);
    assert_eq!(clamp_to_floor(20, 60), 60);
    assert_eq!(clamp_to_floor(80, 60), 80);
    assert_eq!(clamp_to_floor(100, 60), 100);
    assert_eq!(clamp_to_floor(0, 0), 1);
}

#[test]
fn initialize_restores_auto_then_protects_at_high_temp() {
    let (engine, state, _t0) = eligible_engine([90.0, 88.0], 100, 100);
    let snap = engine.snapshot();
    assert!(snap.initialized);
    assert_eq!(snap.phase, Phase::Protect);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.protection_latched);
    assert_eq!(snap.floor_percent, 100);
    assert!(snap.full_blast_confirmed);
    assert_eq!(snap.channels.len(), 2);
    assert_eq!(snap.channels[0].temperature_c, 90.0);
    let s = state.lock().unwrap();
    assert_eq!(s.restore_calls, 1, "启动必须先恢复固件自动并读回确认");
    assert!(s.writes.is_empty(), "自动模式不得写目标占空比");
    drop(s);
}

#[test]
fn high_temp_latch_releases_only_at_80_and_never_writes_in_auto() {
    let (mut engine, state, t0) = eligible_engine([85.0, 60.0], 100, 100);
    assert_eq!(engine.snapshot().phase, Phase::Protect);
    set_temps(&state, [81.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 1);
    assert_eq!(snap.phase, Phase::Protect, "80 < T < 85 必须保持锁存");
    set_temps(&state, [80.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 2);
    assert_eq!(snap.phase, Phase::Auto);
    assert!(!snap.protection_latched);
    assert!(state.lock().unwrap().writes.is_empty());
}

#[test]
fn initialize_read_only_never_writes_and_rejects_actions() {
    let (mut engine, state, t0) = read_only_engine([50.0, 55.0], 60);
    let snap = engine.snapshot();
    assert!(snap.initialized);
    assert_eq!(snap.phase, Phase::Auto);
    assert!(!snap.write_eligible);
    assert_eq!(snap.channels.len(), 2);
    assert_eq!(snap.channels[1].temperature_c, 55.0);
    assert_eq!(snap.channels[0].duty_percent, 60);
    assert!(!snap.can_takeover);
    assert!(!snap.can_curve);

    let err = engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap_err();
    assert!(err.message.contains("只读"));
    let err = engine
        .enable_curve(default_curve(), t0 + Duration::from_secs(1))
        .unwrap_err();
    assert!(err.message.contains("只读"));
    let report = engine.shutdown(t0 + Duration::from_secs(1));
    assert!(report.ok);
    assert!(report.read_only);
    assert!(!report.auto_restored);
    let s = state.lock().unwrap();
    assert_eq!(s.restore_calls, 0);
    assert!(s.writes.is_empty());
}

#[test]
fn takeover_clamps_to_floor_and_adjusts_channels_independently() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    assert_eq!(state.lock().unwrap().restore_calls, 1);
    let snap = engine
        .takeover(&[30, 55], t0 + Duration::from_secs(1))
        .unwrap();
    assert_eq!(snap.phase, Phase::Manual);
    assert_eq!(snap.owner, Owner::Software);
    assert_eq!(snap.targets, vec![40, 55], "低于 40% 下限的请求必须被提升");
    assert!(snap.can_adjust);
    assert!(snap.can_return_auto);
    assert!(!snap.can_takeover);
    assert_eq!(
        state.lock().unwrap().writes,
        vec![(0, duty_to_raw(40)), (1, duty_to_raw(55))]
    );

    let snap = engine
        .set_targets(&[50, 80], t0 + Duration::from_secs(2))
        .unwrap();
    assert_eq!(snap.targets, vec![50, 80]);
    assert_eq!(snap.channels[0].duty_percent, 50);
    assert_eq!(snap.channels[1].duty_percent, 80);
    assert_eq!(state.lock().unwrap().writes.len(), 4);
}

#[test]
fn manual_floor_rise_raises_only_channels_below_floor() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[45, 50], t0 + Duration::from_secs(1))
        .unwrap();
    assert_eq!(engine.snapshot().targets, vec![45, 50]);

    set_temps(&state, [70.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 2);
    assert_eq!(snap.floor_percent, 60);
    assert_eq!(snap.targets, vec![60, 60]);
    assert_eq!(snap.phase, Phase::Manual);
    let writes = state.lock().unwrap().writes.clone();
    assert_eq!(writes.len(), 4);
    assert_eq!(&writes[2..], &[(0, duty_to_raw(60)), (1, duty_to_raw(60))]);
    assert!(snap.notice.contains("安全下限"));
}

#[test]
fn external_takeover_restores_auto_once_without_fighting() {
    let (mut engine, state, t0) = eligible_engine([60.0, 58.0], 60, 70);
    engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap();
    let writes_after_takeover = state.lock().unwrap().writes.len();
    let restores_before = state.lock().unwrap().restore_calls;
    // 模拟固件/FnKey 重新接管：占空比被外部改为 100%。
    state.lock().unwrap().duty_raw = vec![255, 255];

    let snap = tick_at(&mut engine, t0, 2);
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.targets.is_empty());
    assert!(snap.notice.contains("重新接管"));
    let s = state.lock().unwrap();
    assert_eq!(s.restore_calls, restores_before + 1);
    assert_eq!(s.writes.len(), writes_after_takeover, "外部接管不得再抢写");
    assert_eq!(s.duty_raw, vec![duty_to_raw(70); 2]);
}

#[test]
fn manual_high_temp_full_blasts_then_releases_to_auto() {
    let (mut engine, state, t0) = eligible_engine([60.0, 60.0], 60, 60);
    engine
        .takeover(&[50, 50], t0 + Duration::from_secs(1))
        .unwrap();
    set_temps(&state, [86.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 2);
    assert_eq!(snap.phase, Phase::Protect);
    assert_eq!(snap.owner, Owner::Software);
    assert_eq!(snap.targets, vec![100, 100]);
    assert!(snap.protection_latched);
    assert!(snap.full_blast_confirmed);
    assert!(!snap.can_adjust);
    assert!(!snap.can_takeover);
    let writes = state.lock().unwrap().writes.clone();
    assert_eq!(&writes[writes.len() - 2..], &[(0, 255), (1, 255)]);
    let write_count = writes.len();

    // 温度仍在 80°C 以上：保持锁存，不重复写。
    tick_at(&mut engine, t0, 3);
    assert_eq!(state.lock().unwrap().writes.len(), write_count);

    set_temps(&state, [80.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 4);
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(!snap.protection_latched);
    assert!(snap.targets.is_empty());
    let restores = state.lock().unwrap().restore_calls;
    assert!(restores >= 2, "解除保护前必须恢复固件自动并读回确认");
}

#[test]
fn curve_mode_applies_curve_recomputes_and_enters_protection() {
    let (mut engine, state, t0) = eligible_engine([50.0, 50.0], 60, 60);
    let points = vec![
        CurvePoint {
            temperature_c: 40.0,
            percent: 40.0,
        },
        CurvePoint {
            temperature_c: 70.0,
            percent: 100.0,
        },
    ];
    let snap = engine
        .enable_curve(points.clone(), t0 + Duration::from_secs(1))
        .unwrap();
    assert_eq!(snap.phase, Phase::Curve);
    assert_eq!(snap.owner, Owner::Software);
    assert_eq!(evaluate_curve(&points, 50.0), 60);
    assert_eq!(snap.targets, vec![60, 60]);
    assert_eq!(
        state.lock().unwrap().writes,
        vec![(0, duty_to_raw(60)), (1, duty_to_raw(60))]
    );

    set_temps(&state, [60.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 2);
    assert_eq!(snap.targets, vec![80, 80]);
    assert_eq!(snap.phase, Phase::Curve);

    set_temps(&state, [80.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 3);
    assert_eq!(snap.targets, vec![100, 100]);
    assert_eq!(snap.phase, Phase::Curve, "保护锁存未触发前仍为曲线模式");

    set_temps(&state, [86.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 4);
    assert_eq!(snap.phase, Phase::Protect);
    assert_eq!(snap.owner, Owner::Software);
    assert_eq!(snap.targets, vec![100, 100]);
    assert!(snap.full_blast_confirmed);
}

#[test]
fn curve_output_is_clamped_to_safety_floor() {
    let (mut engine, _state, t0) = eligible_engine([50.0, 50.0], 60, 60);
    let points = vec![
        CurvePoint {
            temperature_c: 40.0,
            percent: 10.0,
        },
        CurvePoint {
            temperature_c: 60.0,
            percent: 20.0,
        },
    ];
    assert_eq!(evaluate_curve(&points, 50.0), 15);
    let snap = engine
        .enable_curve(points, t0 + Duration::from_secs(1))
        .unwrap();
    assert_eq!(snap.phase, Phase::Curve);
    assert_eq!(
        snap.targets,
        vec![40, 40],
        "曲线请求 15% 必须被 40% 下限提升"
    );
}

#[test]
fn curve_enable_is_rejected_during_protection() {
    let (mut engine, state, t0) = eligible_engine([90.0, 88.0], 100, 100);
    let err = engine
        .enable_curve(default_curve(), t0 + Duration::from_secs(1))
        .unwrap_err();
    assert!(err.message.contains("高温保护"));
    assert!(state.lock().unwrap().writes.is_empty());
}

#[test]
fn curve_external_takeover_falls_back_without_rewriting() {
    let (mut engine, state, t0) = eligible_engine([50.0, 50.0], 60, 70);
    let points = vec![
        CurvePoint {
            temperature_c: 40.0,
            percent: 40.0,
        },
        CurvePoint {
            temperature_c: 70.0,
            percent: 100.0,
        },
    ];
    engine
        .enable_curve(points, t0 + Duration::from_secs(1))
        .unwrap();
    let writes_before = state.lock().unwrap().writes.len();
    let restores_before = state.lock().unwrap().restore_calls;
    state.lock().unwrap().duty_raw = vec![255, 255];
    let snap = tick_at(&mut engine, t0, 2);
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.targets.is_empty());
    let s = state.lock().unwrap();
    assert_eq!(s.writes.len(), writes_before);
    assert_eq!(s.restore_calls, restores_before + 1);
    assert_eq!(s.duty_raw, vec![duty_to_raw(70); 2]);
}

#[test]
fn fan_count_mismatch_disables_write_and_stays_read_only() {
    let (backend, state) = MockBackend::eligible([50.0, 55.0], 60, 60);
    {
        let mut s = state.lock().unwrap();
        s.fan_count = 1;
        s.duty_raw.truncate(1);
    }
    let mut engine = Engine::new(Box::new(backend));
    let t0 = Instant::now();
    let snap = engine.tick(t0);
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.fan_count, 1);
    assert!(!snap.write_eligible);
    assert!(snap.read_only_reason.contains("1 路"));
    let s = state.lock().unwrap();
    assert_eq!(s.restore_calls, 0, "通道数与白名单不一致时不得盲写");
    assert!(s.writes.is_empty());
    drop(s);
    assert!(engine.takeover(&[60], t0 + Duration::from_secs(1)).is_err());
}

#[test]
fn set_targets_requires_manual_mode_and_return_auto_releases() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    let err = engine
        .set_targets(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap_err();
    assert!(err.message.contains("固件自动"));
    engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap();
    let restores_before = state.lock().unwrap().restore_calls;
    let snap = engine.return_auto(t0 + Duration::from_secs(2)).unwrap();
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.targets.is_empty());
    assert_eq!(state.lock().unwrap().restore_calls, restores_before + 1);
    // 自动模式下的 return_auto 是幂等空操作。
    let again = engine.return_auto(t0 + Duration::from_secs(3)).unwrap();
    assert_eq!(again.phase, Phase::Auto);
    assert_eq!(state.lock().unwrap().restore_calls, restores_before + 1);
}

#[test]
fn takeover_is_rejected_when_temperature_already_at_protect_threshold() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    // 绕过周期 tick，直接把遥测温度改到 85°C 后尝试接管：动作前的新鲜读取应拦截。
    set_temps(&state, [85.0, 60.0]);
    let err = engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap_err();
    assert!(err.message.contains("高温保护"));
    assert_eq!(engine.snapshot().phase, Phase::Protect);
    assert!(engine.snapshot().protection_latched);
    assert!(state.lock().unwrap().writes.is_empty());
}

#[test]
fn curve_update_while_active_reapplies_points() {
    let (mut engine, state, t0) = eligible_engine([50.0, 50.0], 60, 60);
    let first = vec![
        CurvePoint {
            temperature_c: 40.0,
            percent: 40.0,
        },
        CurvePoint {
            temperature_c: 70.0,
            percent: 100.0,
        },
    ];
    engine
        .enable_curve(first, t0 + Duration::from_secs(1))
        .unwrap();
    let second = vec![
        CurvePoint {
            temperature_c: 40.0,
            percent: 50.0,
        },
        CurvePoint {
            temperature_c: 70.0,
            percent: 90.0,
        },
    ];
    let snap = engine
        .enable_curve(second, t0 + Duration::from_secs(2))
        .unwrap();
    assert_eq!(snap.phase, Phase::Curve);
    assert_eq!(snap.curve_points.len(), 2);
    // 50°C: 50 + (90-50)*(10/30) = 63.33 -> 63。
    assert_eq!(snap.targets, vec![63, 63]);
    assert_eq!(state.lock().unwrap().writes.len(), 4);
}

#[test]
fn invalid_curve_is_rejected_without_touching_hardware() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    let bad = vec![
        CurvePoint {
            temperature_c: 70.0,
            percent: 100.0,
        },
        CurvePoint {
            temperature_c: 40.0,
            percent: 40.0,
        },
    ];
    assert!(engine
        .enable_curve(bad, t0 + Duration::from_secs(1))
        .is_err());
    assert!(state.lock().unwrap().writes.is_empty());
}

#[test]
fn manual_write_failure_falls_back_via_auto_then_full_blast() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap();
    state.lock().unwrap().ignore_writes = true;
    // 读回仍是 60%，而目标改为 75% → 写入后读回不一致（Mismatch）。
    let err = engine
        .set_targets(&[75, 75], t0 + Duration::from_secs(2))
        .unwrap_err();
    assert!(!err.message.is_empty());
    let snap = engine.snapshot();
    assert_eq!(snap.phase, Phase::Auto, "外部接管/读回不一致应回到固件自动");
    assert_eq!(snap.owner, Owner::Firmware);
}

#[test]
fn manual_write_error_falls_back_to_full_blast_and_fault_when_auto_fails() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap();
    state.lock().unwrap().fail_write = true;
    state.lock().unwrap().fail_restore = true;
    // 写入错误 → 尝试恢复自动（失败）→ 尝试两路 100%（写入仍失败）。
    let err = engine
        .set_targets(&[80, 80], t0 + Duration::from_secs(2))
        .unwrap_err();
    assert!(!err.message.is_empty());
    let snap = engine.snapshot();
    assert_eq!(snap.phase, Phase::Fault);
    assert_eq!(snap.owner, Owner::Unknown);
    assert!(!snap.telemetry_ok);
    assert!(snap.error.contains("恢复固件自动失败"));
}
