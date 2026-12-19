use std::time::Duration;

use super::*;
use crate::hardware::protocol::duty_to_raw;
use crate::safety::{CurvePoint, Owner, Phase};

#[test]
fn manual_high_temp_keeps_control_with_advisory_latch_until_80() {
    let (mut engine, state, t0) = eligible_engine([60.0, 60.0], 60, 60);
    engine
        .takeover(&[80, 80], t0 + Duration::from_secs(1))
        .unwrap();
    set_temps(&state, [86.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 2);
    assert_eq!(
        snap.phase,
        Phase::Manual,
        "软件控制下高温只提示，不转回固件 Protect"
    );
    assert_eq!(snap.owner, Owner::Software);
    assert_eq!(snap.floor_percent, 80);
    assert_eq!(snap.targets, vec![80, 80], "不得强制改成 100%");
    assert!(snap.protection_latched);
    assert!(snap.can_adjust, "锁存期间仍可手动调速");
    assert!(snap.can_curve);
    assert!(!snap.can_takeover);
    let write_count = state.lock().unwrap().writes.len();
    assert_eq!(
        &state.lock().unwrap().writes[..],
        &[(0, duty_to_raw(80)), (1, duty_to_raw(80)),],
        "接管写入 80%，不是保护强制 100%"
    );

    // 锁存期间可以继续独立调速（仍在 80% 下限以上），不需要先解除提示。
    let snap = engine
        .set_targets(&[70, 90], t0 + Duration::from_secs(2))
        .unwrap();
    assert_eq!(snap.phase, Phase::Manual);
    assert_eq!(
        snap.targets,
        vec![80, 90],
        "70% 被 80% 下限钳制，90% 独立生效"
    );
    assert!(snap.protection_latched);
    assert_eq!(state.lock().unwrap().writes.len(), write_count + 2);

    // 温度 81°C（高于解除阈值）：仍为 Manual 且提示锁存。
    set_temps(&state, [81.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 3);
    assert_eq!(snap.phase, Phase::Manual);
    assert!(snap.protection_latched);
    assert_eq!(snap.targets, vec![80, 90]);

    // 到 80°C 才解除提示，但用户控制模式仍是 Manual。
    set_temps(&state, [80.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 4);
    assert_eq!(snap.phase, Phase::Manual, "解除提示不应偷偷切回自动");
    assert_eq!(snap.owner, Owner::Software);
    assert!(!snap.protection_latched);
    assert_eq!(snap.targets, vec![80, 90]);
}

#[test]
fn curve_enable_is_allowed_during_protection_with_floor() {
    let (mut engine, state, t0) = eligible_engine([90.0, 88.0], 100, 100);
    assert_eq!(engine.snapshot().phase, Phase::Protect);
    // 曲线输出 40%，但 ≥75°C 安全下限是 80%；证明可启用且不被强制 100%。
    let points = vec![
        CurvePoint {
            temperature_c: 40.0,
            percent: 40.0,
        },
        CurvePoint {
            temperature_c: 60.0,
            percent: 40.0,
        },
    ];
    let snap = engine
        .enable_curve(points, t0 + Duration::from_secs(1))
        .unwrap();
    assert_eq!(snap.phase, Phase::Curve);
    assert_eq!(snap.owner, Owner::Software);
    assert!(snap.protection_latched);
    assert_eq!(snap.floor_percent, 80);
    assert_eq!(snap.targets, vec![80, 80]);
    assert_eq!(
        state.lock().unwrap().writes,
        vec![(0, duty_to_raw(80)), (1, duty_to_raw(80))]
    );
}

#[test]
fn takeover_is_allowed_when_fresh_reading_reaches_high_temp_threshold() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    // 绕过周期 tick，把遥测温度改到 85°C 后直接接管：仍应允许，并保留高温提示。
    set_temps(&state, [85.0, 60.0]);
    let snap = engine
        .takeover(&[100, 80], t0 + Duration::from_secs(1))
        .unwrap();
    assert_eq!(snap.phase, Phase::Manual);
    assert_eq!(snap.owner, Owner::Software);
    assert!(snap.protection_latched);
    assert_eq!(snap.floor_percent, 80);
    assert_eq!(snap.targets, vec![100, 80]);
    assert!(snap.can_adjust);
    assert_eq!(
        state.lock().unwrap().writes,
        vec![(0, duty_to_raw(100)), (1, duty_to_raw(80))]
    );
}

#[test]
fn takeover_from_firmware_protection_is_allowed_and_can_lower() {
    let (mut engine, state, t0) = eligible_engine([90.0, 88.0], 100, 100);
    let initial = engine.snapshot();
    assert_eq!(initial.phase, Phase::Protect);
    assert!(initial.can_takeover);
    assert!(initial.can_curve);

    let snap = engine
        .takeover(&[80, 80], t0 + Duration::from_secs(1))
        .unwrap();
    assert_eq!(snap.phase, Phase::Manual);
    assert_eq!(snap.owner, Owner::Software);
    assert!(snap.protection_latched, "进入手动不提前解除高温提示");
    assert_eq!(snap.targets, vec![80, 80]);
    assert!(snap.can_adjust);
    assert!(!snap.can_takeover);

    let snap = engine
        .set_targets(&[80, 90], t0 + Duration::from_secs(2))
        .unwrap();
    assert_eq!(snap.phase, Phase::Manual);
    assert_eq!(snap.targets, vec![80, 90]);
    assert!(snap.protection_latched);
    let writes = state.lock().unwrap().writes.clone();
    assert_eq!(
        &writes[..],
        &[
            (0, duty_to_raw(80)),
            (1, duty_to_raw(80)),
            (0, duty_to_raw(80)),
            (1, duty_to_raw(90))
        ]
    );

    // 回到硬件自动后提示仍在；再切换手动由调用方以当前实际占空比作为新目标。
    let snap = engine.return_auto(t0 + Duration::from_secs(3)).unwrap();
    assert_eq!(snap.phase, Phase::Protect);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.protection_latched);
    assert!(snap.targets.is_empty());
    assert!(snap.can_takeover);
}

#[test]
fn takeover_waits_for_delayed_ec_duty_readback_without_rewriting() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    {
        let mut s = state.lock().unwrap();
        s.write_visibility_delay_reads = 3;
    }
    let reads_before = state.lock().unwrap().read_calls;
    let snap = engine
        .takeover(&[70, 65], t0 + Duration::from_secs(1))
        .unwrap();
    assert_eq!(snap.phase, Phase::Manual);
    assert_eq!(snap.targets, vec![70, 65]);
    assert_eq!(snap.channels[0].duty_percent, 70);
    assert_eq!(snap.channels[1].duty_percent, 65);
    let s = state.lock().unwrap();
    assert_eq!(s.writes, vec![(0, duty_to_raw(70)), (1, duty_to_raw(65))]);
    assert!(
        s.read_calls.saturating_sub(reads_before) >= 4,
        "应在不重写命令的前提下轮询等待 EC 延迟更新占空比"
    );
}

#[test]
fn return_auto_waits_for_delayed_ec_release_and_observes_duty_change() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 80, 60);
    engine
        .takeover(&[80, 80], t0 + Duration::from_secs(1))
        .unwrap();
    {
        let mut s = state.lock().unwrap();
        s.restore_visibility_delay_reads = 3;
    }
    let reads_before = state.lock().unwrap().read_calls;
    let snap = engine.return_auto(t0 + Duration::from_secs(2)).unwrap();
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.targets.is_empty());
    assert_eq!(snap.channels[0].duty_percent, 60, "恢复后的实际固件占空比");
    let s = state.lock().unwrap();
    assert_eq!(s.restore_calls, 2);
    assert!(
        s.read_calls.saturating_sub(reads_before) >= 4,
        "恢复自动需等待 EC 真正离开旧手动占空比，而非只看 0x69 返回码"
    );
}
