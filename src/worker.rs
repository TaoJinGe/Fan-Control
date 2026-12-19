//! 唯一控制线程：串行处理命令，可见时 0.5 秒刷新，更新共享快照与 120 秒趋势历史。
//!
//! UI 线程只读取 `RuntimeSnapshot` 并通过 mpsc 发送命令；它从不直接触碰
//! 硬件或安全引擎。关闭/退出通过 `Shutdown` 命令同步等待安全报告。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::fan_model::{FanModelStore, FanSpeedModel, RpmStabilityTracker};
use crate::hardware::clevo::open_clevo_backend;
use crate::hardware::generic::{memory_status, GenericMonitor};
use crate::hardware::identity::{self, SystemIdentity};
use crate::hardware::nvml::NvmlMonitor;
use crate::hardware::{FanBackend, HardwareError, Telemetry};
use crate::safety::{CurvePoint, Engine, SafetyError, SafetySnapshot, ShutdownReport};

/// 安全引擎与隐藏软件控制/只读会话的基准轮询间隔（同时决定 4 秒睡眠恢复检测）。
pub const POLL_INTERVAL: Duration = Duration::from_secs(1);
/// 窗口可见时提高遥测刷新到 0.5 秒；只提高采样频率，不改变硬件分辨率。
pub const VISIBLE_POLL_INTERVAL: Duration = Duration::from_millis(500);
/// 窗口隐藏在托盘且固件自动/保护（非软件控制）时降低遥测轮询频率，降低后台 CPU 占用；
/// 隐藏时手动/曲线控制仍维持 1 秒安全轮询。趋势图保持每 1 秒采样一次。
pub const HIDDEN_POLL_INTERVAL: Duration = Duration::from_secs(3);
pub const HISTORY_CAPACITY: usize = 120;
pub const TREND_SAMPLE_INTERVAL: Duration = Duration::from_secs(1);

fn history_sample_due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|last| now.saturating_duration_since(last) >= TREND_SAMPLE_INTERVAL)
}

fn push_history_sample(history: &mut Vec<Sample>, enabled: bool, sample: Sample) {
    if !enabled {
        return;
    }
    history.push(sample);
    if history.len() > HISTORY_CAPACITY {
        let excess = history.len() - HISTORY_CAPACITY;
        history.drain(0..excess);
    }
}

fn apply_trends_enabled(history: &mut Vec<Sample>, current: &mut bool, enabled: bool) {
    *current = enabled;
    if !enabled {
        // 释放历史样本容量；关闭期间 tick 不再追加，快照也不携带趋势数据。
        *history = Vec::new();
    }
}

#[derive(Clone, Debug)]
pub struct Sample {
    /// 自 worker 启动起的秒数，用于趋势图横轴。
    pub t: f64,
    pub cpu_temp_c: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub rpms: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct RuntimeSnapshot {
    pub started_at: Instant,
    pub safety: SafetySnapshot,
    pub identity: SystemIdentity,
    /// 是否检测到可通过安全门禁读写的 Clevo 适配器（不是“通过写入校验”）。
    pub adapter_available: bool,
    pub unavailable_reason: Option<String>,
    /// 每路 100% 实测最高 RPM 基线与稳态占空比→RPM 学习点（`fan_model.json`）。
    pub fan_model: FanSpeedModel,
    pub gpu_name: Option<String>,
    pub nvml_temp_c: Option<f32>,
    pub generic_cpu_temp_c: Option<(String, f32)>,
    pub memory: Option<(u64, u64)>,
    pub history: Vec<Sample>,
    /// 最近一次用户动作返回的错误（成功动作会清除）。
    pub action_error: Option<String>,
    pub worker_alive: bool,
    pub tick_count: u64,
}

impl RuntimeSnapshot {
    pub fn cpu_temp_c(&self) -> Option<f32> {
        self.safety
            .channels
            .first()
            .map(|c| c.temperature_c)
            .or_else(|| self.generic_cpu_temp_c.as_ref().map(|(_, t)| *t))
    }

    pub fn gpu_temp_c(&self) -> Option<f32> {
        self.safety
            .channels
            .get(1)
            .map(|c| c.temperature_c)
            .or(self.nvml_temp_c)
    }
}

pub enum Command {
    Takeover(Vec<u8>),
    SetTargets(Vec<u8>),
    EnableCurve(Vec<CurvePoint>),
    SetCurve(Vec<CurvePoint>),
    /// 开启/关闭实时趋势历史采样；关闭时立即释放已保存的趋势样本。
    SetTrendsEnabled(bool),
    /// 清除已学习的最高 RPM/稳态映射并停止当前稳定窗口；重新采样从零学习。
    ResetFanModel,
    ReturnAuto,
    Recover,
    /// 立即执行一次轮询（窗口从托盘显示时调用，避免等待慢速后台间隔）。
    Refresh,
    Shutdown(Sender<ShutdownReport>),
}

pub struct WorkerHandle {
    shared: Arc<Mutex<RuntimeSnapshot>>,
    tx: Sender<Command>,
    join: Option<JoinHandle<()>>,
    visible: Arc<AtomicBool>,
}

impl WorkerHandle {
    /// 启动唯一控制线程。启动时立即执行一次安全初始化（恢复固件自动）。
    pub fn spawn(curve: Vec<CurvePoint>, trends_enabled: bool) -> Self {
        let started_at = Instant::now();
        let identity = identity::read_system_identity();
        let initial = RuntimeSnapshot {
            started_at,
            safety: SafetySnapshot::empty(Some(started_at)),
            identity,
            adapter_available: false,
            unavailable_reason: None,
            fan_model: FanSpeedModel::default(),
            gpu_name: None,
            nvml_temp_c: None,
            generic_cpu_temp_c: None,
            memory: memory_status(),
            history: Vec::new(),
            action_error: None,
            worker_alive: true,
            tick_count: 0,
        };
        let shared = Arc::new(Mutex::new(initial));
        let visible = Arc::new(AtomicBool::new(true));
        let (tx, rx) = mpsc::channel();
        let shared_for_thread = Arc::clone(&shared);
        let visible_for_thread = Arc::clone(&visible);
        let join = std::thread::Builder::new()
            .name("fan-control-worker".to_string())
            .spawn(move || {
                run_worker(
                    rx,
                    shared_for_thread,
                    visible_for_thread,
                    curve,
                    trends_enabled,
                )
            })
            .expect("无法启动控制线程");
        Self {
            shared,
            tx,
            join: Some(join),
            visible,
        }
    }

    pub fn snapshot(&self) -> RuntimeSnapshot {
        self.shared
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn send(&self, command: Command) -> bool {
        self.tx.send(command).is_ok()
    }

    /// 告知后台窗口是否可见；隐藏且非软件控制时轮询降为每 3 秒一次。
    pub fn set_visible(&self, visible: bool) {
        self.visible.store(visible, Ordering::Relaxed);
    }

    pub fn is_alive(&self) -> bool {
        self.join
            .as_ref()
            .map(|j| !j.is_finished())
            .unwrap_or(false)
    }

    /// 同步请求安全退出：worker 恢复固件自动并读回确认后才回报。
    /// 超时或线程已不存在时返回 ok=false，调用方必须阻止退出。
    pub fn shutdown(&mut self) -> ShutdownReport {
        let timeout = Duration::from_secs(8);
        let (reply_tx, reply_rx) = mpsc::channel();
        if self.tx.send(Command::Shutdown(reply_tx)).is_ok() {
            if let Ok(report) = reply_rx.recv_timeout(timeout) {
                if report.ok {
                    // worker 只有在确认安全恢复后才退出线程；失败时它继续存活以允许重试。
                    if let Some(join) = self.join.take() {
                        let _ = join.join();
                    }
                }
                return report;
            }
        }
        let snap = self.snapshot();
        let mut fallback = snap.safety.clone();
        let message =
            "控制线程未在限定时间内确认安全退出；无法确认风扇已恢复固件自动。".to_string();
        fallback.error = message.clone();
        ShutdownReport {
            ok: false,
            auto_restored: false,
            full_blast_attempted: false,
            full_blast_confirmed: false,
            read_only: false,
            message,
            snapshot: fallback,
        }
    }
}

impl Drop for WorkerHandle {
    fn drop(&mut self) {
        if self.join.is_none() {
            return;
        }
        // 兜底：UI 意外销毁（例如 panic 展开）时仍要求 worker 恢复固件自动。
        let (reply_tx, reply_rx) = mpsc::channel();
        if self.tx.send(Command::Shutdown(reply_tx)).is_ok() {
            if let Ok(report) = reply_rx.recv_timeout(Duration::from_secs(6)) {
                if report.ok {
                    if let Some(join) = self.join.take() {
                        let _ = join.join();
                    }
                }
            }
        }
    }
}

/// 未检测到受支持适配器时注入引擎的只读替身：所有读写都返回明确错误。
struct MonitorOnlyBackend {
    identity: SystemIdentity,
}

impl FanBackend for MonitorOnlyBackend {
    fn identity(&self) -> &SystemIdentity {
        &self.identity
    }

    fn expected_channels(&self) -> usize {
        0
    }

    fn is_write_eligible(&self) -> bool {
        false
    }

    fn read_telemetry(&mut self) -> Result<Telemetry, HardwareError> {
        Err(HardwareError::new("未检测到可安全控制的风扇适配器"))
    }

    fn write_channel(&mut self, _channel: usize, _raw: u8) -> Result<(), HardwareError> {
        Err(HardwareError::new(
            "未检测到可安全控制的风扇适配器，拒绝写入",
        ))
    }

    fn restore_auto(&mut self, _fan_count: usize) -> Result<(), HardwareError> {
        Err(HardwareError::new(
            "未检测到可安全控制的风扇适配器，无法恢复自动",
        ))
    }
}

struct WorkerLoop {
    engine: Engine,
    generic: GenericMonitor,
    nvml: Option<NvmlMonitor>,
    gpu_name: Option<String>,
    nvml_temp_c: Option<f32>,
    generic_cpu_temp_c: Option<(String, f32)>,
    memory: Option<(u64, u64)>,
    history: Vec<Sample>,
    last_history_at: Option<Instant>,
    fan_model: FanSpeedModel,
    fan_model_store: FanModelStore,
    fan_model_dirty: bool,
    rpm_stability: RpmStabilityTracker,
    started_at: Instant,
    tick_count: u64,
    action_error: Option<String>,
    adapter_available: bool,
    unavailable_reason: Option<String>,
    visible: Arc<AtomicBool>,
    trends_enabled: bool,
}

impl WorkerLoop {
    fn snapshot(&self) -> RuntimeSnapshot {
        RuntimeSnapshot {
            started_at: self.started_at,
            safety: self.engine.snapshot(),
            identity: self.engine.identity().clone(),
            adapter_available: self.adapter_available,
            unavailable_reason: self.unavailable_reason.clone(),
            gpu_name: self.gpu_name.clone(),
            nvml_temp_c: self.nvml_temp_c,
            generic_cpu_temp_c: self.generic_cpu_temp_c.clone(),
            memory: self.memory,
            history: self.history.clone(),
            fan_model: self.fan_model.clone(),
            action_error: self.action_error.clone(),
            worker_alive: true,
            tick_count: self.tick_count,
        }
    }

    fn publish(&self, shared: &Arc<Mutex<RuntimeSnapshot>>) {
        let snapshot = self.snapshot();
        if let Ok(mut guard) = shared.lock() {
            *guard = snapshot;
        }
    }

    /// 一次完整轮询：安全引擎 tick → 只读监控 → 趋势采样。
    fn tick(&mut self, now: Instant) {
        let safety = self.engine.tick(now);
        self.tick_count = self.tick_count.wrapping_add(1);

        if safety.telemetry_ok && !safety.channels.is_empty() {
            for channel in &safety.channels {
                if let Some(stable_rpm) = self.rpm_stability.observe(
                    channel.index,
                    channel.duty_percent,
                    channel.rpm,
                    now,
                ) {
                    if self
                        .fan_model
                        .learn_stable(channel.index, channel.duty_percent, stable_rpm)
                    {
                        self.fan_model_dirty = true;
                    }
                }
            }
        } else {
            self.rpm_stability.reset();
        }
        if self.fan_model_dirty {
            match self.fan_model_store.save(&self.fan_model) {
                Ok(()) => self.fan_model_dirty = false,
                Err(err) => {
                    if std::env::var_os("FAN_CONTROL_DEBUG").is_some() {
                        eprintln!("[fan-model] {err}");
                    }
                }
            }
        }

        let has_channels = !safety.channels.is_empty();
        if has_channels {
            // Clevo 通道已提供 CPU/GPU 温度（EC 来源）；此时不再每秒做 sysinfo/WMI 查询，
            // 也不重复读取 NVML，显著降低后台驻留时的 CPU 占用。
            self.generic_cpu_temp_c = None;
            self.nvml_temp_c = None;
        } else {
            self.generic_cpu_temp_c = self.generic.read_cpu_temperature();
            self.nvml_temp_c = self.nvml.as_ref().and_then(|nvml| nvml.read_temperature());
        }
        self.memory = memory_status();

        let mut cpu = safety.channels.first().map(|c| c.temperature_c);
        let mut gpu = safety.channels.get(1).map(|c| c.temperature_c);
        if cpu.is_none() {
            cpu = self.generic_cpu_temp_c.as_ref().map(|(_, t)| *t);
        }
        if gpu.is_none() {
            gpu = self.nvml_temp_c;
        }
        let rpms: Vec<u32> = safety.channels.iter().map(|c| c.rpm).collect();
        // 只读监控无通道时，只要拿到了通用温度也算新鲜；Clevo 读取失败时保留旧读数但不追加曲线点。
        let fresh = if safety.channels.is_empty() {
            cpu.is_some() || gpu.is_some()
        } else {
            safety.telemetry_ok
        };
        if fresh
            && self.trends_enabled
            && (cpu.is_some() || gpu.is_some() || !rpms.is_empty())
            && history_sample_due(self.last_history_at, now)
        {
            push_history_sample(
                &mut self.history,
                true,
                Sample {
                    t: now.saturating_duration_since(self.started_at).as_secs_f64(),
                    cpu_temp_c: cpu,
                    gpu_temp_c: gpu,
                    rpms,
                },
            );
            self.last_history_at = Some(now);
        }
    }

    fn apply_action(&mut self, result: Result<SafetySnapshot, SafetyError>) {
        match result {
            Ok(_) => self.action_error = None,
            Err(err) => self.action_error = Some(err.message),
        }
    }

    /// 处理除 Shutdown 之外的命令。
    fn handle_command(&mut self, command: Command, now: Instant) {
        match command {
            Command::Takeover(targets) => {
                let result = self.engine.takeover(&targets, now);
                self.apply_action(result);
            }
            Command::SetTargets(targets) => {
                let result = self.engine.set_targets(&targets, now);
                self.apply_action(result);
            }
            Command::EnableCurve(points) => {
                let result = self.engine.enable_curve(points, now);
                self.apply_action(result);
            }
            Command::SetCurve(points) => {
                let result = self
                    .engine
                    .set_curve_points(points)
                    .map(|()| self.engine.snapshot());
                self.apply_action(result);
            }
            Command::SetTrendsEnabled(enabled) => {
                apply_trends_enabled(&mut self.history, &mut self.trends_enabled, enabled);
                self.last_history_at = None;
            }
            Command::ResetFanModel => {
                self.fan_model = FanSpeedModel::default();
                self.rpm_stability.reset();
                self.fan_model_dirty = true;
                match self.fan_model_store.clear() {
                    Ok(()) => {
                        self.action_error = None;
                    }
                    Err(err) => {
                        self.action_error = Some(err);
                    }
                }
            }
            Command::ReturnAuto => {
                let result = self.engine.return_auto(now);
                self.apply_action(result);
            }
            Command::Recover => {
                let result = self.engine.recover(now);
                self.apply_action(result);
            }
            Command::Refresh => {}
            Command::Shutdown(_) => {}
        }
    }

    /// 可见时 0.5 秒刷新；隐藏且为固件自动/保护时降到 3 秒；隐藏软件控制维持 1 秒。
    fn poll_interval(&self) -> Duration {
        if self.visible.load(Ordering::Relaxed) {
            VISIBLE_POLL_INTERVAL
        } else if self.engine.snapshot().owner != crate::safety::Owner::Software {
            HIDDEN_POLL_INTERVAL
        } else {
            POLL_INTERVAL
        }
    }

    fn emergency_shutdown(&mut self, shared: &Arc<Mutex<RuntimeSnapshot>>) {
        let report = self.engine.shutdown(Instant::now());
        let mut snapshot = self.snapshot();
        snapshot.safety = report.snapshot.clone();
        snapshot.action_error = Some(report.message.clone());
        snapshot.worker_alive = false;
        if let Ok(mut guard) = shared.lock() {
            *guard = snapshot;
        }
    }
}

fn run_worker(
    rx: Receiver<Command>,
    shared: Arc<Mutex<RuntimeSnapshot>>,
    visible: Arc<AtomicBool>,
    curve: Vec<CurvePoint>,
    trends_enabled: bool,
) {
    let started_at = Instant::now();
    let outcome = open_clevo_backend();
    let (engine, adapter_available, unavailable_reason) = match outcome.backend {
        Some(backend) => (
            Engine::with_poll_interval(Box::new(backend), POLL_INTERVAL),
            true,
            None,
        ),
        None => {
            let mut identity = outcome.identity;
            let reason = outcome
                .unavailable_reason
                .clone()
                .unwrap_or_else(|| "未检测到可安全控制的风扇适配器".to_string());
            identity.adapter = "通用只读监控".to_string();
            identity.write_eligible = false;
            identity.write_block_reason =
                format!("写入已禁用：未检测到可安全控制的风扇适配器（{reason}）");
            (
                Engine::with_poll_interval(
                    Box::new(MonitorOnlyBackend { identity }),
                    POLL_INTERVAL,
                ),
                false,
                Some(reason),
            )
        }
    };
    let fan_model_store = FanModelStore::default_location();
    let fan_model = fan_model_store.load();
    let mut worker = WorkerLoop {
        engine,
        generic: GenericMonitor::new(),
        nvml: NvmlMonitor::open(),
        gpu_name: None,
        nvml_temp_c: None,
        generic_cpu_temp_c: None,
        memory: memory_status(),
        history: Vec::new(),
        last_history_at: None,
        fan_model,
        fan_model_store,
        fan_model_dirty: false,
        rpm_stability: RpmStabilityTracker::new(),
        started_at,
        tick_count: 0,
        action_error: None,
        adapter_available,
        unavailable_reason,
        visible,
        trends_enabled,
    };
    worker.gpu_name = worker.nvml.as_ref().map(|n| n.name().to_string());
    let _ = worker.engine.set_curve_points(curve);

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        worker_loop(&mut worker, rx, &shared)
    }));
    if result.is_err() {
        // worker 内发生未预期 panic：尽力恢复固件自动后再退出，避免跳过恢复。
        worker.emergency_shutdown(&shared);
    } else {
        if let Ok(mut guard) = shared.lock() {
            guard.worker_alive = false;
        }
    }
}

fn worker_loop(
    worker: &mut WorkerLoop,
    rx: Receiver<Command>,
    shared: &Arc<Mutex<RuntimeSnapshot>>,
) {
    let mut last_tick = Instant::now();
    worker.tick(last_tick);
    worker.publish(shared);

    loop {
        let interval = worker.poll_interval();
        let deadline = last_tick + interval;
        let timeout = deadline
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(5));
        match rx.recv_timeout(timeout) {
            Ok(Command::Shutdown(reply)) => {
                let report = worker.engine.shutdown(Instant::now());
                let ok = report.ok;
                let mut snapshot = worker.snapshot();
                snapshot.safety = report.snapshot.clone();
                snapshot.action_error = Some(report.message.clone());
                snapshot.worker_alive = !ok;
                if let Ok(mut guard) = shared.lock() {
                    *guard = snapshot;
                }
                let _ = reply.send(report);
                if ok {
                    return;
                }
                // 恢复未确认：保持线程存活，允许用户“重试恢复固件自动”后再次安全退出。
                last_tick = Instant::now();
            }
            Ok(Command::Refresh) => {
                // 窗口从托盘恢复时立即取一次新鲜遥测，不必等隐藏状态下的慢速间隔。
                let now = Instant::now();
                last_tick = now;
                worker.tick(now);
                worker.publish(shared);
            }
            Ok(command) => {
                let now = Instant::now();
                worker.handle_command(command, now);
                worker.publish(shared);
            }
            Err(RecvTimeoutError::Timeout) => {
                let now = Instant::now();
                last_tick = now;
                if std::env::var_os("FAN_CONTROL_DEBUG").is_some() {
                    let started = Instant::now();
                    worker.tick(now);
                    eprintln!("[worker] tick took {:?}", started.elapsed());
                } else {
                    worker.tick(now);
                }
                worker.publish(shared);
            }
            Err(RecvTimeoutError::Disconnected) => {
                // UI 已消失：兜底恢复固件自动后结束线程。
                let report = worker.engine.shutdown(Instant::now());
                let mut snapshot = worker.snapshot();
                snapshot.safety = report.snapshot.clone();
                snapshot.worker_alive = false;
                if let Ok(mut guard) = shared.lock() {
                    *guard = snapshot;
                }
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(t: f64) -> Sample {
        Sample {
            t,
            cpu_temp_c: Some(50.0),
            gpu_temp_c: Some(55.0),
            rpms: vec![3000],
        }
    }

    #[test]
    fn trends_disabled_skips_history_and_enabling_keeps_capacity_in_bounds() {
        let mut history = Vec::new();
        let mut enabled = false;
        push_history_sample(&mut history, enabled, sample(1.0));
        assert!(history.is_empty(), "关闭实时趋势后不得再追加历史样本");

        apply_trends_enabled(&mut history, &mut enabled, true);
        assert!(enabled);
        for i in 0..(HISTORY_CAPACITY + 3) {
            push_history_sample(&mut history, enabled, sample(i as f64));
        }
        assert_eq!(history.len(), HISTORY_CAPACITY);
        assert_eq!(history.first().unwrap().t, 3.0);
        assert_eq!(history.last().unwrap().t, (HISTORY_CAPACITY + 2) as f64);
    }

    #[test]
    fn disabling_trends_releases_buffered_history_immediately() {
        let mut history = vec![sample(1.0), sample(2.0)];
        let mut enabled = true;
        apply_trends_enabled(&mut history, &mut enabled, false);
        assert!(!enabled);
        assert!(history.is_empty());
        assert_eq!(history.capacity(), 0, "Vec::new 释放已保存的趋势样本容量");
    }

    #[test]
    fn visible_half_second_polling_keeps_trend_history_at_one_hz() {
        let t0 = Instant::now();
        assert_eq!(VISIBLE_POLL_INTERVAL, Duration::from_millis(500));
        assert!(POLL_INTERVAL >= TREND_SAMPLE_INTERVAL);
        assert!(history_sample_due(None, t0));
        assert!(!history_sample_due(
            Some(t0),
            t0 + Duration::from_millis(500)
        ));
        assert!(history_sample_due(Some(t0), t0 + Duration::from_secs(1)));
    }
}
