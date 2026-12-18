//! 显式用户动作与退出恢复：接管、调速、曲线、恢复自动、重试恢复与关闭屏障。

use std::time::Instant;

use super::engine::WriteFailure;
use super::*;

impl Engine {
    fn reject(&mut self, message: impl Into<String>) -> SafetyError {
        let message = message.into();
        self.last_error = message.clone();
        SafetyError::new(message)
    }

    /// 用户动作前的一次新鲜遥测读取；读失败计数，手动/曲线模式累计 3 次触发回退。
    fn read_fresh_for_action(&mut self, at: Instant) -> Result<(), String> {
        match self.backend.read_telemetry() {
            Ok(tel) => {
                let was_failing = self.read_failures > 0;
                if self.apply_telemetry(tel, at) {
                    if was_failing {
                        self.notice = "遥测读取已恢复。".to_string();
                    }
                    Ok(())
                } else {
                    self.record_read_failure();
                    Err("返回的遥测无效".to_string())
                }
            }
            Err(err) => {
                self.record_read_failure();
                if self.phase.is_software() && self.read_failures >= READ_FAILURE_LIMIT {
                    self.handle_software_read_failure(at);
                    return Err("连续 3 次读取失败，已执行故障回退".to_string());
                }
                Err(err.to_string())
            }
        }
    }

    /// 自动/曲线 → 手动：唯一的手动接管入口，绝不自动触发。
    pub fn takeover(
        &mut self,
        percentages: &[u8],
        at: Instant,
    ) -> Result<SafetySnapshot, SafetyError> {
        if !self.initialized {
            return Err(self.reject("控制后台尚未完成初始化"));
        }
        if self.phase == Phase::Protect || self.protection_latch {
            return Err(self.reject("高温保护中，禁止手动接管"));
        }
        if self.phase == Phase::Fault {
            return Err(self.reject("故障回退中，禁止手动接管，请先重试恢复固件自动"));
        }
        if self.phase == Phase::Manual {
            return Err(self.reject("已处于手动模式，可直接调节目标转速"));
        }
        if !self.write_session {
            let reason = self.read_only_reason.clone();
            return Err(self.reject(format!("当前为只读模式，禁止手动接管：{reason}")));
        }
        if percentages.len() != self.fan_count {
            return Err(self.reject(format!(
                "目标数量 {} 与已确认的通道数 {} 不一致",
                percentages.len(),
                self.fan_count
            )));
        }
        if let Err(err) = self.read_fresh_for_action(at) {
            return Err(self.reject(format!("接管前读取遥测失败，未执行写入：{err}")));
        }
        if let Some(max) = self.max_temp() {
            if max >= PROTECT_ENTER_C {
                self.enter_protection(at, self.owner == Owner::Software);
                return Err(self.reject(format!(
                    "最高温度 {max:.0}°C 已达 {}°C，进入高温保护，禁止手动接管",
                    PROTECT_ENTER_C as u8
                )));
            }
        }
        let floor = self.floor.percent();
        let desired: Vec<u8> = percentages
            .iter()
            .map(|p| clamp_to_floor(*p, floor))
            .collect();
        match self.write_all_and_verify(&desired, at) {
            Ok(()) => {
                self.phase = Phase::Manual;
                self.owner = Owner::Software;
                let clamped = desired != percentages;
                self.targets = desired;
                self.protection_latch = false;
                self.last_error.clear();
                self.notice = if clamped {
                    format!(
                        "已接管：请求低于当前安全下限，已按 {} 应用并读回确认。",
                        self.fmt_targets_now()
                    )
                } else {
                    format!("已接管并应用 {}，读回一致。", self.fmt_targets_now())
                };
                Ok(self.snapshot())
            }
            Err(WriteFailure::Mismatch(detail)) => {
                let reason = format!("接管读回与目标不一致，固件/FnKey 可能已重新接管（{detail}）");
                Err(self.auto_fallback(at, &reason, false))
            }
            Err(WriteFailure::Other(err)) => {
                let reason = format!("接管写入未通过读回验证，固件可能拒绝手动模式（{err}）");
                Err(self.auto_fallback(at, &reason, true))
            }
        }
    }

    /// 已处于手动模式时的独立目标调整。会应用当前安全下限并在失败时回退。
    pub fn set_targets(
        &mut self,
        percentages: &[u8],
        at: Instant,
    ) -> Result<SafetySnapshot, SafetyError> {
        if !self.initialized {
            return Err(self.reject("控制后台尚未完成初始化"));
        }
        if self.phase == Phase::Protect {
            return Err(self.reject("高温保护中，禁止手动调速"));
        }
        if self.phase == Phase::Auto {
            return Err(self.reject("当前为固件自动模式，请先点击“手动控制”接管"));
        }
        if self.phase == Phase::Curve {
            return Err(self.reject("当前为温度曲线模式，请先切换到手动控制"));
        }
        if self.phase == Phase::Fault {
            return Err(self.reject("故障回退中，禁止调速，请先重试恢复固件自动"));
        }
        if !self.write_session {
            let reason = self.read_only_reason.clone();
            return Err(self.reject(format!("当前为只读模式，禁止手动调速：{reason}")));
        }
        if percentages.len() != self.fan_count {
            return Err(self.reject(format!(
                "目标数量 {} 与已确认的通道数 {} 不一致",
                percentages.len(),
                self.fan_count
            )));
        }
        if let Err(err) = self.read_fresh_for_action(at) {
            return Err(self.reject(format!("调速前读取遥测失败，未执行写入：{err}")));
        }
        if self.phase != Phase::Manual {
            return Err(self.reject("控制状态已变化，请按操作前的状态重试"));
        }
        if let Some(max) = self.max_temp() {
            if max >= PROTECT_ENTER_C {
                self.enter_protection(at, true);
                return Err(self.reject(format!(
                    "最高温度 {max:.0}°C 已达 {}°C，已触发高温保护并禁止手动调速",
                    PROTECT_ENTER_C as u8
                )));
            }
        }
        let floor = self.floor.percent();
        let desired: Vec<u8> = percentages
            .iter()
            .map(|p| clamp_to_floor(*p, floor))
            .collect();
        if desired == self.targets {
            let readings = self.readings.clone();
            let targets = self.targets.clone();
            if let Some(detail) = self.duty_mismatch(&readings, &targets) {
                let reason =
                    format!("检测到固件/FnKey 重新接管，读回占空比与目标不一致（{detail}）");
                return Err(self.auto_fallback(at, &reason, false));
            }
            self.last_error.clear();
            self.notice = format!("手动目标保持 {}，读回一致。", self.fmt_targets_now());
            return Ok(self.snapshot());
        }
        let old = self.targets.clone();
        match self.write_all_and_verify(&desired, at) {
            Ok(()) => {
                self.owner = Owner::Software;
                let clamped = desired != percentages;
                self.targets = desired;
                self.last_error.clear();
                self.notice = if clamped {
                    format!(
                        "请求 {} 低于当前安全下限，目标已调整为 {}（原目标 {}）并读回确认。",
                        self.fmt_targets(
                            &percentages
                                .iter()
                                .map(|p| clamp_to_floor(*p, floor))
                                .collect::<Vec<_>>()
                        ),
                        self.fmt_targets_now(),
                        self.fmt_targets(&old)
                    )
                } else {
                    format!(
                        "目标已设为 {}（原目标 {}），读回一致。",
                        self.fmt_targets_now(),
                        self.fmt_targets(&old)
                    )
                };
                Ok(self.snapshot())
            }
            Err(WriteFailure::Mismatch(detail)) => {
                let reason =
                    format!("检测到固件/FnKey 重新接管，读回占空比与目标不一致（{detail}）");
                Err(self.auto_fallback(at, &reason, false))
            }
            Err(WriteFailure::Other(err)) => {
                let reason = format!("手动目标写入或写入后读回失败（{err}）");
                Err(self.auto_fallback(at, &reason, true))
            }
        }
    }

    /// 启用或更新温度曲线控制。曲线输出仍需通过安全下限、读回校验与保护。
    pub fn enable_curve(
        &mut self,
        points: Vec<CurvePoint>,
        at: Instant,
    ) -> Result<SafetySnapshot, SafetyError> {
        if let Err(err) = validate_curve(&points) {
            return Err(self.reject(format!("温度曲线无效：{err}")));
        }
        if !self.initialized {
            return Err(self.reject("控制后台尚未完成初始化"));
        }
        if self.phase == Phase::Protect || self.protection_latch {
            return Err(self.reject("高温保护中，禁止启用温度曲线"));
        }
        if self.phase == Phase::Fault {
            return Err(self.reject("故障回退中，禁止启用温度曲线，请先重试恢复固件自动"));
        }
        if !self.write_session {
            let reason = self.read_only_reason.clone();
            return Err(self.reject(format!("当前为只读模式，禁止启用温度曲线：{reason}")));
        }
        if let Err(err) = self.read_fresh_for_action(at) {
            return Err(self.reject(format!("启用曲线前读取遥测失败，未执行写入：{err}")));
        }
        if self.phase == Phase::Fault {
            return Err(self.reject("读取遥测后已进入故障回退，禁止启用温度曲线"));
        }
        let Some(max) = self.max_temp() else {
            return Err(self.reject("没有可用的温度读数，禁止启用温度曲线"));
        };
        if max >= PROTECT_ENTER_C {
            self.enter_protection(at, self.owner == Owner::Software);
            return Err(self.reject(format!(
                "最高温度 {max:.0}°C 已达 {}°C，进入高温保护，禁止启用温度曲线",
                PROTECT_ENTER_C as u8
            )));
        }
        let floor = self.floor.percent();
        let requested = evaluate_curve(&points, max);
        let target = clamp_to_floor(requested, floor);
        let desired = vec![target; self.fan_count];
        match self.write_all_and_verify(&desired, at) {
            Ok(()) => {
                let old = self.targets.clone();
                self.curve_points = points;
                self.phase = Phase::Curve;
                self.owner = Owner::Software;
                self.targets = desired;
                self.protection_latch = false;
                self.last_error.clear();
                self.notice = if old.is_empty() {
                    format!(
                        "已启用温度曲线：最高温度 {max:.0}°C，曲线请求 {requested}%，安全下限 {floor}%，实际目标 {}，读回一致。",
                        self.fmt_targets_now()
                    )
                } else {
                    format!(
                        "温度曲线已更新：最高温度 {max:.0}°C，实际目标 {}（原 {}），读回一致。",
                        self.fmt_targets_now(),
                        self.fmt_targets(&old)
                    )
                };
                Ok(self.snapshot())
            }
            Err(WriteFailure::Mismatch(detail)) => {
                let reason = format!(
                    "曲线控制写入后读回与目标不一致，固件/FnKey 可能已重新接管（{detail}）"
                );
                Err(self.auto_fallback(at, &reason, false))
            }
            Err(WriteFailure::Other(err)) => {
                let reason = format!("曲线控制目标写入或读回失败（{err}）");
                Err(self.auto_fallback(at, &reason, true))
            }
        }
    }

    /// 只更新已保存的曲线节点（例如启动时从设置载入），不触碰硬件。
    pub fn set_curve_points(&mut self, points: Vec<CurvePoint>) -> Result<(), SafetyError> {
        validate_curve(&points).map_err(|e| SafetyError::new(format!("温度曲线无效：{e}")))?;
        self.curve_points = points;
        Ok(())
    }

    /// 显式恢复固件自动：释放手动或曲线控制。
    pub fn return_auto(&mut self, at: Instant) -> Result<SafetySnapshot, SafetyError> {
        if !self.initialized {
            return Err(self.reject("控制后台尚未完成初始化"));
        }
        if self.phase == Phase::Auto
            || (self.phase == Phase::Protect && self.owner != Owner::Software)
        {
            return Ok(self.snapshot());
        }
        if self.phase == Phase::Fault {
            return Err(self.reject("故障回退中，请点击“重试恢复固件自动”"));
        }
        if !self.write_session {
            let reason = self.read_only_reason.clone();
            return Err(self.reject(format!("当前为只读模式，不执行写入：{reason}")));
        }
        if self.owner != Owner::Software {
            return Ok(self.snapshot());
        }
        let was_protect = self.phase == Phase::Protect;
        match self.restore_auto_and_confirm(at) {
            Ok(()) => {
                self.protection_latch = was_protect;
                self.update_latch_from_readings();
                self.owner = Owner::Firmware;
                self.targets.clear();
                self.last_error.clear();
                if self.protection_latch {
                    self.phase = Phase::Protect;
                    self.notice = "已恢复固件自动并读回确认；当前仍处于高温保护。".to_string();
                } else {
                    self.phase = Phase::Auto;
                    self.notice = "已恢复固件自动并读回确认，回到只读 AUTO。".to_string();
                }
                Ok(self.snapshot())
            }
            Err(auto_err) => {
                let targets = vec![100u8; self.fan_count];
                match self.write_all_and_verify(&targets, at) {
                    Ok(()) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Software;
                        self.targets = targets;
                        self.update_latch_from_readings();
                        self.last_error = format!(
                            "恢复固件自动失败（{auto_err}）；已先将两路设为 100% 并读回确认。控制权未确认，请重试恢复固件自动。"
                        );
                        Err(SafetyError::new(self.last_error.clone()))
                    }
                    Err(err) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Unknown;
                        self.targets.clear();
                        self.telemetry_ok = false;
                        self.last_error = format!(
                            "恢复固件自动失败（{auto_err}），两路 100% 回退也未确认（{err}）。请立即检查散热并重试恢复。"
                        );
                        Err(SafetyError::new(self.last_error.clone()))
                    }
                }
            }
        }
    }

    /// 仅故障态可用的显式重试：再次尝试 0x69 并读回确认。
    pub fn recover(&mut self, at: Instant) -> Result<SafetySnapshot, SafetyError> {
        if !self.initialized {
            return Err(self.reject("控制后台尚未完成初始化"));
        }
        if self.phase != Phase::Fault {
            return Ok(self.snapshot());
        }
        if !self.write_session {
            let reason = self.read_only_reason.clone();
            return Err(self.reject(format!("只读模式禁止写入：{reason}")));
        }
        let was_latch = self.protection_latch;
        match self.restore_auto_and_confirm(at) {
            Ok(()) => {
                self.protection_latch = was_latch;
                self.update_latch_from_readings();
                self.owner = Owner::Firmware;
                self.targets.clear();
                self.last_error.clear();
                if self.protection_latch {
                    self.phase = Phase::Protect;
                    self.notice = "已重试恢复固件自动并读回确认；当前仍处于高温保护。".to_string();
                } else {
                    self.phase = Phase::Auto;
                    self.notice = "已重试恢复固件自动并读回确认，回到只读 AUTO。".to_string();
                }
                Ok(self.snapshot())
            }
            Err(auto_err) => {
                let targets = vec![100u8; self.fan_count];
                match self.write_all_and_verify(&targets, at) {
                    Ok(()) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Software;
                        self.targets = targets;
                        self.update_latch_from_readings();
                        self.last_error = format!(
                            "重试恢复固件自动失败（{auto_err}）；已保持/回退两路 100% 并读回确认。控制权未确认，请再次重试。"
                        );
                        Err(SafetyError::new(self.last_error.clone()))
                    }
                    Err(err) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Unknown;
                        self.targets.clear();
                        self.telemetry_ok = false;
                        self.last_error = format!(
                            "重试恢复固件自动失败（{auto_err}），两路 100% 回退也未确认（{err}）。请立即关机检查散热。"
                        );
                        Err(SafetyError::new(self.last_error.clone()))
                    }
                }
            }
        }
    }

    /// 退出屏障：必须恢复固件自动并读回确认；失败则尝试 100% 且返回 ok=false，
    /// 由 UI 保持窗口打开并显示错误。
    pub fn shutdown(&mut self, at: Instant) -> ShutdownReport {
        if !self.initialized {
            return ShutdownReport {
                ok: true,
                auto_restored: false,
                full_blast_attempted: false,
                full_blast_confirmed: false,
                read_only: true,
                message: "控制后台未初始化，本次会话未执行任何写入。".to_string(),
                snapshot: self.snapshot(),
            };
        }
        if !self.write_session {
            let mut message = "当前会话为只读模式，未执行任何写入；无需恢复固件自动。".to_string();
            if !self.read_only_reason.is_empty() {
                message.push_str(&format!("（{}）", self.read_only_reason));
            }
            return ShutdownReport {
                ok: true,
                auto_restored: false,
                full_blast_attempted: false,
                full_blast_confirmed: false,
                read_only: true,
                message,
                snapshot: self.snapshot(),
            };
        }
        match self.restore_auto_and_confirm(at) {
            Ok(()) => {
                self.phase = Phase::Auto;
                self.owner = Owner::Firmware;
                self.targets.clear();
                self.protection_latch = false;
                self.last_error.clear();
                self.notice = "退出前已恢复固件自动并读回确认。".to_string();
                ShutdownReport {
                    ok: true,
                    auto_restored: true,
                    full_blast_attempted: false,
                    full_blast_confirmed: false,
                    read_only: false,
                    message: "退出前已恢复固件自动并读回确认。".to_string(),
                    snapshot: self.snapshot(),
                }
            }
            Err(auto_err) => {
                let targets = vec![100u8; self.fan_count];
                match self.write_all_and_verify(&targets, at) {
                    Ok(()) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Software;
                        self.targets = targets;
                        self.update_latch_from_readings();
                        self.last_error = format!(
                            "退出前恢复固件自动失败（{auto_err}）；已先将两路设为 100% 并读回确认。控制权未能确认，窗口不会关闭；请重试恢复固件自动。"
                        );
                        ShutdownReport {
                            ok: false,
                            auto_restored: false,
                            full_blast_attempted: true,
                            full_blast_confirmed: true,
                            read_only: false,
                            message: self.last_error.clone(),
                            snapshot: self.snapshot(),
                        }
                    }
                    Err(err) => {
                        self.phase = Phase::Fault;
                        self.owner = Owner::Unknown;
                        self.targets.clear();
                        self.telemetry_ok = false;
                        self.last_error = format!(
                            "退出前恢复固件自动失败（{auto_err}），两路 100% 回退也未确认（{err}）。窗口不会关闭；请立即检查散热并重试恢复固件自动。"
                        );
                        ShutdownReport {
                            ok: false,
                            auto_restored: false,
                            full_blast_attempted: true,
                            full_blast_confirmed: false,
                            read_only: false,
                            message: self.last_error.clone(),
                            snapshot: self.snapshot(),
                        }
                    }
                }
            }
        }
    }

    /// 回退到固件自动一次并确认；`try_full` 只在读/写故障时允许一次 100% 回退。
    /// 读回不一致（外部接管）必须传 `false`，绝不与固件抢写。
    pub(super) fn auto_fallback(
        &mut self,
        at: Instant,
        reason: &str,
        try_full: bool,
    ) -> SafetyError {
        let auto_err = match self.restore_auto_and_confirm(at) {
            Ok(()) => {
                self.owner = Owner::Firmware;
                self.targets.clear();
                self.protection_latch = false;
                self.update_latch_from_readings();
                self.last_error.clear();
                if self.protection_latch {
                    self.phase = Phase::Protect;
                    self.notice = format!("{reason}；已切回固件自动并读回确认，当前处于高温保护。");
                } else {
                    self.phase = Phase::Auto;
                    self.notice = format!("{reason}；已切回固件自动并读回确认，当前显示实际读数。");
                }
                return SafetyError::new(format!("{reason}；已切回固件自动并读回确认"));
            }
            Err(err) => err,
        };
        if try_full {
            let targets = vec![100u8; self.fan_count];
            if self.write_all_and_verify(&targets, at).is_ok() {
                self.phase = Phase::Fault;
                self.owner = Owner::Software;
                self.targets = targets;
                self.update_latch_from_readings();
                self.last_error = format!(
                    "{reason}；恢复固件自动失败（{auto_err}），已先将两路设为 100% 并读回确认。控制权未确认，请重试恢复固件自动。"
                );
                return SafetyError::new(format!(
                    "{reason}；恢复固件自动失败（{auto_err}），已回退两路 100% 并读回确认，但控制权未确认"
                ));
            }
        }
        self.phase = Phase::Fault;
        self.owner = Owner::Unknown;
        self.targets.clear();
        self.telemetry_ok = false;
        self.last_error = format!(
            "{reason}；恢复固件自动失败（{auto_err}）。未再重复写入，请检查实际读数并重试恢复固件自动。"
        );
        SafetyError::new(format!(
            "{reason}；恢复固件自动失败（{auto_err}），已停止重复写入"
        ))
    }

    pub(super) fn fallback_after_init_failure(&mut self, at: Instant, reason: &str) {
        let targets = vec![100u8; self.fan_count];
        match self.write_all_and_verify(&targets, at) {
            Ok(()) => {
                self.phase = Phase::Fault;
                self.owner = Owner::Software;
                self.targets = targets;
                self.update_latch_from_readings();
                self.last_error = format!(
                    "{reason}；已先将两路设为 100% 并读回确认。控制权未确认，请重试恢复固件自动。"
                );
            }
            Err(err) => {
                self.phase = Phase::Fault;
                self.owner = Owner::Unknown;
                self.targets.clear();
                self.telemetry_ok = false;
                self.last_error = format!(
                    "{reason}；两路 100% 回退也未确认（{err}）。请立即检查散热并重试恢复。"
                );
            }
        }
    }

    pub(super) fn fallback_after_release_failure(&mut self, at: Instant, auto_err: &str) {
        let targets = vec![100u8; self.fan_count];
        match self.write_all_and_verify(&targets, at) {
            Ok(()) => {
                self.phase = Phase::Fault;
                self.owner = Owner::Software;
                self.targets = targets;
                self.update_latch_from_readings();
                self.last_error = format!(
                    "高温保护解除时恢复固件自动失败（{auto_err}），已先将两路设为 100% 并读回确认。控制权未确认，请重试恢复固件自动。"
                );
            }
            Err(err) => {
                self.phase = Phase::Fault;
                self.owner = Owner::Unknown;
                self.targets.clear();
                self.telemetry_ok = false;
                self.last_error = format!(
                    "高温保护解除时恢复固件自动失败（{auto_err}），两路 100% 回退也未确认（{err}）。请立即检查散热。"
                );
            }
        }
    }

    fn fmt_targets_now(&self) -> String {
        self.fmt_targets(&self.targets)
    }
}
