# 功能地图 — safety（安全状态机）

所有链路由 worker 单线程调用 `Engine`；`SafetySnapshot` 是唯一对 UI 输出。

FLOW_ID：SAFE_START_001
功能名称：启动初始化与安全自动姿态
入口：worker 首次 `engine.tick(now)`（`Engine::initialize`）；`--probe` 不经过 Engine 初始化
触发点：应用启动、`--silent` 启动、升级后首次启动
客户端文件：`src/safety/engine.rs`、`src/worker.rs`
客户端函数或事件：`Engine::initialize`、`restore_auto_and_confirm`、`fallback_after_init_failure`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：读遥测；可写会话发送 0x69；失败尝试 100% 写；更新内存状态 `phase/owner/targets/protection_latch/floor`
状态变化：只读会话→只读 Auto/Protect；可写→0x69+读回成功→Auto/Protect；失败→Fault（Software 100% 或 Unknown）；通道数不符→只读
关联功能：HW_IDENTITY_002、HW_TELEMETRY_003、HW_AUTO_RESTORE_005、SAFE_PROTECT_005、SAFE_FALLBACK_006
风险等级：高（启动不得恢复上次手动目标）
验证方式：单测 `initialize_restores_auto_then_protects_at_high_temp`、`initialize_read_only_never_writes`、`fan_count_mismatch_disables_write_and_stays_read_only`；真机启动 `--probe`/GUI 显示“启动已恢复固件自动并读回确认”；静默/可见启动均验证
状态：已实现，已真机验证（初始化路径）

FLOW_ID：SAFE_TAKEOVER_002
功能名称：手动接管并应用每路独立目标
入口：仪表盘“手动控制”按钮 → `Command::Takeover(Vec<u8>)`
触发点：`Engine::takeover(&percentages, at)`
客户端文件：`src/safety/actions.rs`、`src/safety/engine.rs`、`src/app/dashboard.rs`
客户端函数或事件：`takeover`、`read_fresh_for_action`、`write_all_and_verify`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：按当前温度档位 floor（≥75°C 为 80%）钳制每通道百分比并写 raw；更新 targets/phase/owner/notice；保留高温提示锁存
状态变化：Auto/Curve/Protect（可写、非 Fault）→ Manual；Protect 固件自动高温提示下允许接管；新鲜读数 ≥85°C 只更新提示锁存，不转 Protect、不强制 100%；失败→按写入错误/不一致回退
关联功能：HW_WRITE_004、SAFE_ADJUST_003、SAFE_PROTECT_005、SAFE_FALLBACK_006
风险等级：高（首次写入，须读回验证）
验证方式：单测 `takeover_clamps_to_floor_and_adjusts_channels_independently`、`takeover_is_allowed_when_fresh_reading_reaches_high_temp_threshold`、`takeover_from_firmware_protection_is_allowed_and_can_lower`、`manual_write_error...`；App 单测 `manual_baseline_follows_actual_duty_after_returning_to_auto` 验证手动默认从当前实际占空比起步；本次未真机点击降速
状态：已实现，已单测验证；2026-12-18 起高温提示不再阻止接管；真机手动降速未执行

FLOW_ID：SAFE_ADJUST_003
功能名称：手动调速与安全下限提升
入口：Manual 模式每路滑块松开/键盘调整 → `Command::SetTargets(Vec<u8>)`
触发点：`Engine::set_targets`；周期 `refresh_software`；`set_targets` 内下限提升
客户端文件：`src/safety/actions.rs`、`src/safety/engine.rs`、`src/app/dashboard.rs`
客户端函数或事件：`set_targets`、`refresh_software`、`clamp_to_floor`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：更新每通道目标并 0x04 写、读回 raw 比对；下限升高时把低于下限的通道提升
状态变化：Manual 保持；目标不变时核对读回；读回偏离→外部接管回退；连续 3 次读失败→回退；≥85°C→保护
关联功能：HW_WRITE_004、SAFE_PROTECT_005、SAFE_FALLBACK_006
风险等级：高
验证方式：单测 `manual_floor_rise_raises_only_channels_below_floor`、`set_targets_requires_manual_mode...`、`external_takeover_restores_auto_once_without_fighting`、`manual_high_temp_keeps_control_with_advisory_latch_until_80`；真机未降速实测
状态：已实现，已单测验证；真机未执行降速

FLOW_ID：SAFE_CURVE_004
功能名称：温度曲线求值与启用/更新曲线控制
入口：顶部导航“温度曲线”页的“启用/更新并应用曲线” → `Command::EnableCurve(Vec<CurvePoint>)`；保存→`SetCurve`
触发点：`Engine::enable_curve`、`set_curve_points`、`refresh_software`（Curve）
客户端文件：`src/safety/actions.rs`、`src/safety/engine.rs`、`src/safety/curve.rs`、`src/app/curve_view.rs`、`src/settings.rs`
客户端函数或事件：`enable_curve`、`validate_curve`、`normalize_curve`、`evaluate_curve`、`set_curve_points`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：curve_points 保存到 settings.json（`curve`）；Curve 模式每 tick 按 max temp 求值，目标变化才写；写读回校验
状态变化：Auto/Manual/Curve/Protect（可写非 Fault）→ Curve；≥85°C 仅更新提示锁存，不拒绝启用/更新；安全下限、读回校验与故障/只读约束保留；失效回退
关联功能：UI_CURVE_002、UI_SETTINGS_003、HW_WRITE_004、SAFE_PROTECT_005、SAFE_FALLBACK_006
风险等级：高（自动写入转速）
验证方式：4 个 curve 单测（默认、插值/边界/舍入、非法拒绝、归一化）；状态机 `curve_mode_recomputes_and_high_temp_keeps_curve_with_latch`、`curve_output_is_clamped_to_safety_floor`、`curve_enable_is_allowed_during_protection_with_floor`、`curve_update_while_active_reapplies_points`、`invalid_curve_is_rejected_without_touching_hardware`、`curve_external_takeover_falls_back_without_rewriting`、`three_read_failures_in_curve_mode_fall_back_to_auto`；本次未真机启用曲线
状态：已实现，已单测验证；真机未启用曲线控制

FLOW_ID：SAFE_PROTECT_005
功能名称：≥85°C 高温保护提示（仅提示、≤80°C 解除）
入口：周期 `refresh_*`、动作前新鲜读取、`enter_protection`
触发点：`Engine::update_latch_from_readings`、`enter_protection`、`refresh_protect`
客户端文件：`src/safety/engine.rs`、`src/app/dashboard.rs`
客户端函数或事件：`update_latch_from_readings`、`enter_protection`、`refresh_protect`；UI `warning_banner`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：只更新 `protection_latched`/`notice`，不改软件目标、不强制写 100%；安全下限按温度档位（≥75°C 80%）；固件自动 `enter_protection` 只置提示并清 targets；≤80°C 清除锁存；`full_blast_confirmed` 仅作实际读数观测
状态变化：Auto/固件高温→Protect（仅提示，不写）；Manual/Curve 高温→保持原 phase/owner/targets，仅 latch=true 与提示；≤80°C→清除 latch（Manual/Curve 保持，Protect→Auto）
关联功能：HW_WRITE_004、HW_AUTO_RESTORE_005、SAFE_FALLBACK_006、SAFE_SHUTDOWN_008
风险等级：高（过热风险）
验证方式：单测 `initialize_restores_auto_then_protects_at_high_temp`、`high_temp_latch_releases_only_at_80_and_never_writes_in_auto`、`manual_high_temp_keeps_control_with_advisory_latch_until_80`、`curve_mode_recomputes_and_high_temp_keeps_curve_with_latch`、`takeover_from_firmware_protection_is_allowed_and_can_lower`、`return_auto_from_manual_high_temp_keeps_latch_until_released`；旧版 v0.1.0 在 87–90°C 真机进入 Protect 仅监测不写；**新版高温提示与手动/曲线允许逻辑未在真机运行**
状态：已实现；旧版自动态提示真机可见，本次新语义仅单测验证（未真机点击/降速）

FLOW_ID：SAFE_FALLBACK_006
功能名称：异常回退——外部接管、写入失败、连续 3 次读取失败、Fault 锁定
入口：`refresh_software`/`read_fresh_for_action`
触发点：`auto_fallback`、`handle_software_read_failure`、`fallback_after_init_failure`
客户端文件：`src/safety/actions.rs`、`src/safety/engine.rs`
客户端函数或事件：`auto_fallback`、`handle_software_read_failure`、`refresh_fault`、`fallback_after_init_failure`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：尝试 0x69+读回；仅读写故障且允许时尝试一次两路 100%；进入 Fault 后停止写；保留/更新高温锁存与 last_error/notice
状态变化：Manual/Curve→（Mismatch）恢复自动一次（不抢写 100%）；Other→尝试 100%/Fault；3 次读失败→恢复自动或 100%/Fault；Fault 只读
关联功能：SAFE_PROTECT_005、SAFE_RETURN_007、HW_AUTO_RESTORE_005、HW_WRITE_004
风险等级：高
验证方式：单测：外部接管不抢写、手动写入错误回退、写读回 Mismatch 回 Auto、3 次读失败回 Auto、回退失败 100%+Fault、持续读失败 Fault Unknown 后停止写、曲线外部接管/读失败、退出恢复失败确认；真机未复现故障路径
状态：已实现，已单测验证；真机异常未复现

FLOW_ID：SAFE_RETURN_007
功能名称：显式恢复固件自动与故障后重试
入口：控制条“硬件自动”/“重试恢复固件自动”，模态“重试恢复固件自动”
触发点：`Command::ReturnAuto` → `Engine::return_auto`；`Command::Recover` → `Engine::recover`
客户端文件：`src/safety/actions.rs`、`src/app/dashboard.rs`、`src/app/mod.rs`
客户端函数或事件：`return_auto`、`recover`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：0x69+读回确认；成功清 targets、owner=Firmware，保留锁存并按新读数更新；失败尝试 100% 并进入 Fault/保持 Fault
状态变化：Manual/Curve→Auto 或 Protect(Firmware)（保留提示）；Fault→Auto/Protect；Auto/Protect(Firmware) 幂等
关联功能：HW_AUTO_RESTORE_005、SAFE_FALLBACK_006、SAFE_SHUTDOWN_008
风险等级：高
验证方式：单测 `return_auto_from_manual_high_temp_keeps_latch_until_released`、`takeover_from_firmware_protection_is_allowed_and_can_lower`、`recover_from_fault_restores_auto_and_confirms`、`recover_keeps_protection_latch_while_temperature_is_high`、`set_targets_requires_manual_mode_and_return_auto_releases`；真机在 Auto 下未点返回（已是 Auto）；未真机测 Fault 重试
状态：已实现，已单测验证

FLOW_ID：SAFE_SHUTDOWN_008
功能名称：安全退出屏障与睡眠/恢复处理
入口：窗口关闭、托盘退出、安装器退出事件 → `WorkerHandle::shutdown`；tick 的 resume gap 检测
触发点：`Engine::shutdown(at)`、`handle_resume(at)`；`App::attempt_exit`
客户端文件：`src/safety/actions.rs`、`src/safety/engine.rs`、`src/worker.rs`、`src/app/mod.rs`
客户端函数或事件：`shutdown`、`handle_resume`、`attempt_exit`、`WorkerHandle::shutdown`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：0x69+读回；失败尝试 100% 写+读回；返回 `ShutdownReport{ok,auto_restored,full_blast_attempted,full_blast_confirmed,read_only,message,snapshot}`；不写文件
状态变化：成功→Auto、窗口关闭；失败→Fault、窗口保持打开并显示模态；resume（>4×间隔）→重新恢复自动并丢弃软件目标
关联功能：HW_AUTO_RESTORE_005、HW_WRITE_004、UI_CLOSE_005、SYS_EXIT_EVENT_008、INST_UPGRADE_002
风险等级：高
验证方式：单测 shutdown 成功/恢复失败/确认失败、resume 可写与只读、3 次读失败回退；真机：可见窗口 WM_CLOSE 退出→--probe 正常；隐藏进程退出事件 3s 内退出；运行中升级 2.1s 安全退出；运行中卸载退出；退出失败模态路径未真机复现
状态：已实现，已真机验证（正常/升级/卸载退出）；异常失败模态仅单测覆盖
