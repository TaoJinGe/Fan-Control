use std::time::Duration;

use super::*;
use crate::hardware::protocol::duty_to_raw;
use crate::safety::{CurvePoint, Owner, Phase};

#[test]
fn three_read_failures_in_manual_restore_auto_and_confirm() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap();
    state.lock().unwrap().fail_reads_remaining = 3;

    let snap = tick_at(&mut engine, t0, 2);
    assert_eq!(snap.phase, Phase::Manual);
    assert_eq!(snap.read_failures, 1);
    assert!(!snap.telemetry_ok);

    let snap = tick_at(&mut engine, t0, 3);
    assert_eq!(snap.read_failures, 2);

    let snap = tick_at(&mut engine, t0, 4);
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.owner, Owner::Firmware);
    assert_eq!(snap.read_failures, 0);
    assert!(snap.telemetry_ok);
    assert!(snap.targets.is_empty());
    assert!(snap.notice.contains("连续 3 次读取失败"));
    let s = state.lock().unwrap();
    assert!(s.restore_calls >= 2, "读失败回退必须发送恢复自动并读回确认");
    assert_eq!(s.duty_raw, vec![duty_to_raw(60); 2]);
}

#[test]
fn three_read_failures_with_restore_error_fall_back_to_full_blast_and_fault() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap();
    {
        let mut s = state.lock().unwrap();
        s.fail_reads_remaining = 3;
        s.fail_restore = true;
    }
    tick_at(&mut engine, t0, 2);
    tick_at(&mut engine, t0, 3);
    let snap = tick_at(&mut engine, t0, 4);
    assert_eq!(snap.phase, Phase::Fault);
    assert_eq!(snap.owner, Owner::Software);
    assert_eq!(snap.targets, vec![100, 100]);
    assert!(snap.error.contains("恢复固件自动失败"));
    assert_eq!(snap.channels[0].duty_percent, 100);
    assert_eq!(state.lock().unwrap().duty_raw, vec![255, 255]);
}

#[test]
fn persistent_read_failure_cannot_confirm_anything_and_stops_writing() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap();
    {
        let mut s = state.lock().unwrap();
        s.fail_reads_remaining = 100;
        s.fail_restore = true;
    }
    tick_at(&mut engine, t0, 2);
    tick_at(&mut engine, t0, 3);
    let snap = tick_at(&mut engine, t0, 4);
    assert_eq!(snap.phase, Phase::Fault);
    assert_eq!(snap.owner, Owner::Unknown);
    assert!(!snap.telemetry_ok);
    assert!(snap.targets.is_empty());
    assert!(snap.error.contains("也未确认"));
    assert!(!snap.can_adjust);
    assert!(snap.can_recover);
    let writes_after_fault = state.lock().unwrap().writes.len();
    // 故障态周期 tick 不再写硬件。
    tick_at(&mut engine, t0, 5);
    tick_at(&mut engine, t0, 6);
    assert_eq!(state.lock().unwrap().writes.len(), writes_after_fault);
}

#[test]
fn three_read_failures_in_curve_mode_fall_back_to_auto() {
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
    engine
        .enable_curve(points, t0 + Duration::from_secs(1))
        .unwrap();
    state.lock().unwrap().fail_reads_remaining = 3;
    tick_at(&mut engine, t0, 2);
    tick_at(&mut engine, t0, 3);
    let snap = tick_at(&mut engine, t0, 4);
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.targets.is_empty());
}

#[test]
fn shutdown_restores_firmware_auto_and_confirms() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[70, 70], t0 + Duration::from_secs(1))
        .unwrap();
    assert_eq!(state.lock().unwrap().duty_raw, vec![duty_to_raw(70); 2]);
    let report = engine.shutdown(t0 + Duration::from_secs(2));
    assert!(report.ok);
    assert!(report.auto_restored);
    assert!(!report.full_blast_attempted);
    assert!(!report.read_only);
    assert_eq!(report.snapshot.phase, Phase::Auto);
    assert_eq!(report.snapshot.owner, Owner::Firmware);
    assert!(report.snapshot.targets.is_empty());
    let s = state.lock().unwrap();
    assert_eq!(s.duty_raw, vec![duty_to_raw(60); 2]);
    assert!(s.restore_calls >= 2);
}

#[test]
fn shutdown_restore_failure_blocks_exit_after_full_blast_confirmation() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[70, 70], t0 + Duration::from_secs(1))
        .unwrap();
    state.lock().unwrap().fail_restore = true;
    let report = engine.shutdown(t0 + Duration::from_secs(2));
    assert!(!report.ok, "恢复自动失败时不得声称安全退出");
    assert!(!report.auto_restored);
    assert!(report.full_blast_attempted);
    assert!(report.full_blast_confirmed);
    assert_eq!(report.snapshot.phase, Phase::Fault);
    assert_eq!(report.snapshot.owner, Owner::Software);
    assert_eq!(report.snapshot.targets, vec![100, 100]);
    assert_eq!(state.lock().unwrap().duty_raw, vec![255, 255]);
    assert!(report.message.contains("窗口不会关闭"));
}

#[test]
fn shutdown_failure_with_failed_readback_reports_unconfirmed() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[70, 70], t0 + Duration::from_secs(1))
        .unwrap();
    {
        let mut s = state.lock().unwrap();
        s.fail_restore = true;
        s.fail_reads_remaining = 100;
    }
    let report = engine.shutdown(t0 + Duration::from_secs(2));
    assert!(!report.ok);
    assert!(report.full_blast_attempted);
    assert!(!report.full_blast_confirmed);
    assert_eq!(report.snapshot.phase, Phase::Fault);
    assert_eq!(report.snapshot.owner, Owner::Unknown);
    assert!(!report.snapshot.telemetry_ok);
}

#[test]
fn resume_gap_restores_auto_and_drops_software_targets() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[70, 70], t0 + Duration::from_secs(1))
        .unwrap();
    let restores_before = state.lock().unwrap().restore_calls;
    let snap = engine.tick(t0 + Duration::from_secs(10));
    assert!(snap.notice.contains("睡眠"));
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.targets.is_empty());
    let s = state.lock().unwrap();
    assert_eq!(s.restore_calls, restores_before + 1);
    assert_eq!(s.duty_raw, vec![duty_to_raw(60); 2]);
}

#[test]
fn resume_in_read_only_mode_never_writes() {
    let (mut engine, state, t0) = read_only_engine([50.0, 55.0], 60);
    let snap = engine.tick(t0 + Duration::from_secs(10));
    assert_eq!(snap.phase, Phase::Auto);
    assert!(snap.notice.contains("只读"));
    assert!(state.lock().unwrap().writes.is_empty());
    assert_eq!(state.lock().unwrap().restore_calls, 0);
}

#[test]
fn recover_from_fault_restores_auto_and_confirms() {
    let (mut engine, state, t0) = eligible_engine([50.0, 55.0], 60, 60);
    engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap();
    state.lock().unwrap().fail_restore = true;
    let _ = engine.return_auto(t0 + Duration::from_secs(2)).unwrap_err();
    assert_eq!(engine.snapshot().phase, Phase::Fault);
    assert_eq!(engine.snapshot().targets, vec![100, 100]);

    state.lock().unwrap().fail_restore = false;
    let snap = engine.recover(t0 + Duration::from_secs(3)).unwrap();
    assert_eq!(snap.phase, Phase::Auto);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.targets.is_empty());
    assert_eq!(state.lock().unwrap().duty_raw, vec![duty_to_raw(60); 2]);
}

#[test]
fn recover_keeps_protection_latch_while_temperature_is_high() {
    let (mut engine, state, t0) = eligible_engine([60.0, 60.0], 60, 60);
    engine
        .takeover(&[60, 60], t0 + Duration::from_secs(1))
        .unwrap();
    {
        let mut s = state.lock().unwrap();
        s.fail_restore = true;
        s.temps = vec![90.0, 60.0];
    }
    let _ = engine.return_auto(t0 + Duration::from_secs(2)).unwrap_err();
    assert_eq!(engine.snapshot().phase, Phase::Fault);

    state.lock().unwrap().fail_restore = false;
    let snap = engine.recover(t0 + Duration::from_secs(3)).unwrap();
    assert_eq!(snap.phase, Phase::Protect);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.protection_latched);

    set_temps(&state, [80.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 4);
    assert_eq!(snap.phase, Phase::Auto);
    assert!(!snap.protection_latched);
}

#[test]
fn return_auto_from_manual_high_temp_keeps_latch_until_released() {
    let (mut engine, state, t0) = eligible_engine([60.0, 60.0], 60, 60);
    engine
        .takeover(&[80, 80], t0 + Duration::from_secs(1))
        .unwrap();
    set_temps(&state, [86.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 2);
    assert_eq!(snap.phase, Phase::Manual);
    assert_eq!(snap.owner, Owner::Software);
    assert!(snap.protection_latched);
    assert!(snap.can_adjust);

    let snap = engine.return_auto(t0 + Duration::from_secs(3)).unwrap();
    assert_eq!(snap.phase, Phase::Protect);
    assert_eq!(snap.owner, Owner::Firmware);
    assert!(snap.targets.is_empty());
    assert!(snap.protection_latched);

    set_temps(&state, [84.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 4);
    assert_eq!(snap.phase, Phase::Protect);
    set_temps(&state, [80.0, 60.0]);
    let snap = tick_at(&mut engine, t0, 5);
    assert_eq!(snap.phase, Phase::Auto);
}
