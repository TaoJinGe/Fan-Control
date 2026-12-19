# 代码详细索引 — `src/safety/`（安全状态机）

测试子目录仅 `#[cfg(test)]` 编译，不进入生产二进制。

- `src/safety/mod.rs` — 阈值/下限常量（85/80°C、75/72、65/62、40/60/80%；已移除保护 100% 下限常量）、`Phase`、`Owner`、`FloorBand`（含滞回 `next`）、`clamp_to_floor`、`ChannelState`、`SafetySnapshot`、`ShutdownReport`、`SafetyError`、re-export；`pub mod tests`。高影响：状态机公共契约/UI 快照。
- `src/safety/curve.rs` — `CurvePoint`、`default_curve`、`validate_curve`（2..=12、严格递增、范围）、`normalize_curve`（排序/去重/截断）、`evaluate_curve`（线性插值/边界钳制/四舍五入）；4 个测试。关联 FLOW_ID：SAFE_CURVE_004、UI_CURVE_002。
- `src/safety/engine.rs` — `Engine` 字段、`new/with_poll_interval`、`snapshot()`（`can_takeover/can_curve` 含 Protect，提示锁存不清空软件目标）、`apply_telemetry`（首次发现通道数、之后拒变）、`update_latch_from_readings`（85°C 锁存/80°C 解除提示）、`record_read_failure`、`tick`（resume gap 4×间隔）、`initialize`（启动恢复自动/回退）、`refresh_auto/software/protect/fault`（软件控制高温保持原 phase/目标；固件自动 Protect 只读提示）、`enter_protection`（仅固件自动提示）、`handle_resume`、`handle_software_read_failure`、`restore_auto_and_confirm`、`write_all_and_verify`、`duty_mismatch`、`fmt_targets`、`identity/poll_interval` 访问器。关联 FLOW_ID：SAFE_START_001、SAFE_PROTECT_005、SAFE_FALLBACK_006、SAFE_SHUTDOWN_008。
- `src/safety/actions.rs` — 用户动作：`takeover`（Auto/Curve/Protect→Manual，保留高温提示）、`set_targets`（Manual 高温锁存仍可调）、`enable_curve`（高温仍可启用）、`set_curve_points`、`return_auto`（保留锁存到 ≤80°C）、`recover`、`shutdown`、`auto_fallback`、`fallback_after_init_failure`、`read_fresh_for_action`、内部 `reject`；已移除 `fallback_after_release_failure`。关联 FLOW_ID：SAFE_TAKEOVER_002、SAFE_ADJUST_003、SAFE_CURVE_004、SAFE_RETURN_007、SAFE_SHUTDOWN_008、SAFE_FALLBACK_006。
- `src/safety/tests/mod.rs` — 仅测试：确定性 `MockBackend`/`MockState`（可控 temps/duty、读写失败注入、restore 行为、writes/restore 调用记录、ignore_writes 外部接管模拟）与 helper（eligible_engine/read_only_engine/tick_at/set_temps）。
- `src/safety/tests/state_machine.rs` — 16 个状态机/曲线测试（档位滞回、启动姿态、只读、独立目标、下限升档、外部接管、80°C 自动解除、曲线模式/更新/外部接管、通道数不符、写入错误回退等）。
- `src/safety/tests/high_temp.rs` — 4 个高温提示回归测试（手动高温保持且不强制 100%/80°C 解除、固件 Protect 接管并降低、新鲜读数 85°C 仍允许接管、曲线在 Protect 可启用并按下限 80%）。
- `src/safety/tests/recovery.rs` — 12 个恢复/退出测试（连续 3 次读失败、持续读失败 Fault、曲线读失败、shutdown 成功/两种失败、resume、recover、高温锁存释放、return_auto 锁存）。
