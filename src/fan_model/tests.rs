use super::*;

#[test]
fn learns_max_baseline_only_at_full_duty_and_never_decreases() {
    let mut model = FanSpeedModel::default();
    assert!(model.learn_stable(0, 80, 4700), "非 100% 档位只学习映射点");
    assert_eq!(model.channel(0).unwrap().max_rpm, None);
    assert!(model.learn_stable(0, 100, 5234));
    assert_eq!(model.channel(0).unwrap().max_rpm, Some(5234));
    assert!(!model.learn_stable(0, 100, 5200));
    assert!(model.learn_stable(0, 100, 5515));
    assert_eq!(model.channel(0).unwrap().max_rpm, Some(5515));
    let ch = model.channel(0).unwrap();
    assert_eq!(ch.anchors.len(), 1);
    assert_eq!(
        ch.anchors[0],
        RpmAnchor {
            duty_percent: 80,
            rpm: 4700
        }
    );
}

#[test]
fn prediction_interpolates_extrapolates_and_reports_basis() {
    let ch = ChannelFanModel {
        max_rpm: Some(5500),
        anchors: vec![
            RpmAnchor {
                duty_percent: 80,
                rpm: 4500,
            },
            RpmAnchor {
                duty_percent: 90,
                rpm: 5000,
            },
        ],
    };
    assert_eq!(
        ch.prediction_at(100),
        Some(RpmPrediction {
            rpm: 5500,
            basis: RpmBasis::Measured
        })
    );
    assert_eq!(
        ch.prediction_at(90),
        Some(RpmPrediction {
            rpm: 5000,
            basis: RpmBasis::Measured
        })
    );
    assert_eq!(
        ch.prediction_at(95),
        Some(RpmPrediction {
            rpm: 5250,
            basis: RpmBasis::Interpolated
        })
    );
    assert_eq!(
        ch.prediction_at(75),
        Some(RpmPrediction {
            rpm: 4250,
            basis: RpmBasis::Extrapolated
        })
    );
    assert_eq!(
        ch.prediction_at(0),
        Some(RpmPrediction {
            rpm: 0,
            basis: RpmBasis::Proportional
        })
    );
    assert_eq!(ch.speed_percent(5000), Some(5000.0 * 100.0 / 5500.0));
    let only_max = ChannelFanModel {
        max_rpm: Some(5500),
        anchors: Vec::new(),
    };
    assert_eq!(
        only_max.prediction_at(90),
        Some(RpmPrediction {
            rpm: 4950,
            basis: RpmBasis::Proportional
        })
    );
    assert_eq!(ChannelFanModel::default().prediction_at(90), None);
}

#[test]
fn stability_requires_four_seconds_at_same_duty_and_rpm_window() {
    let mut tracker = RpmStabilityTracker::new();
    let t0 = Instant::now();
    assert_eq!(tracker.observe(0, 90, 5000, t0), None);
    assert_eq!(
        tracker.observe(0, 90, 5020, t0 + Duration::from_secs(2)),
        None
    );
    assert_eq!(
        tracker.observe(0, 90, 5010, t0 + Duration::from_secs(3)),
        None
    );
    assert_eq!(
        tracker.observe(0, 90, 4990, t0 + Duration::from_secs(4)),
        Some(5005)
    );
    // 换档后需重新计时。
    assert_eq!(
        tracker.observe(0, 80, 4500, t0 + Duration::from_secs(5)),
        None
    );
    assert_eq!(
        tracker.observe(0, 80, 4500, t0 + Duration::from_secs(7)),
        None
    );
    // RPM 明显漂移（超出容差）会重置稳定窗口。
    assert_eq!(
        tracker.observe(0, 80, 4600, t0 + Duration::from_secs(8)),
        None
    );
    assert_eq!(
        tracker.observe(0, 80, 4590, t0 + Duration::from_secs(10)),
        None
    );
    // 睡眠/长时间无观测后也重新计时。
    assert_eq!(
        tracker.observe(0, 80, 4590, t0 + Duration::from_secs(30)),
        None
    );
}

#[test]
fn store_round_trips_atomically_and_corrupt_file_falls_back() {
    let dir = tempfile::tempdir().unwrap();
    let store = FanModelStore::new(dir.path().join(FAN_MODEL_FILE));
    let mut model = FanSpeedModel::default();
    assert!(model.learn_stable(0, 100, 5515));
    assert!(model.learn_stable(0, 90, 5000));
    assert!(model.learn_stable(1, 80, 4800));
    store.save(&model).unwrap();
    assert!(!dir.path().join("fan_model.json.tmp").exists());
    assert_eq!(store.load(), model);
    store.save(&model).unwrap();
    fs::write(store.path(), b"{ not json").unwrap();
    assert_eq!(store.load(), FanSpeedModel::default());
    assert_eq!(fs::read(store.path()).unwrap(), b"{ not json");
    store.clear().unwrap();
    assert!(!store.path().exists());
    assert!(store.clear().is_ok());
}

#[test]
fn sanitize_drops_invalid_values_and_folds_full_duty_anchor() {
    let mut model = FanSpeedModel {
        schema_version: 0,
        channels: vec![ChannelFanModel {
            max_rpm: Some(0),
            anchors: vec![
                RpmAnchor {
                    duty_percent: 90,
                    rpm: 5000,
                },
                RpmAnchor {
                    duty_percent: 100,
                    rpm: 5600,
                },
                RpmAnchor {
                    duty_percent: 0,
                    rpm: 1,
                },
                RpmAnchor {
                    duty_percent: 90,
                    rpm: 5100,
                },
                RpmAnchor {
                    duty_percent: 80,
                    rpm: 999_999,
                },
            ],
        }],
    };
    model.sanitize();
    assert_eq!(model.schema_version, FAN_MODEL_SCHEMA_VERSION);
    let ch = model.channel(0).unwrap();
    assert_eq!(ch.max_rpm, Some(5600));
    assert_eq!(
        ch.anchors,
        vec![RpmAnchor {
            duty_percent: 90,
            rpm: 5100
        }]
    );
}
