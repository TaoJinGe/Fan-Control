//! 设置页“检测更新 / 下载并安装更新”的 UI 状态与后台线程协调。
//!
//! 网络与校验在后台线程执行；只有用户点击“安装更新”才会开始下载，
//! 下载完成并通过 SHA-256/来源/签名状态检查后立即弹出安装向导。

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use crate::update::{
    self, CheckOutcome, SemVer, SignatureStatus, UpdateClient, UpdateError, VerifiedInstaller,
};

pub enum UpdateEvent {
    CheckDone(Result<CheckOutcome, UpdateError>),
    Progress { received: u64, total: u64 },
    Downloaded(Result<VerifiedInstaller, UpdateError>),
}

pub enum UpdateState {
    Idle,
    Checking,
    NoRelease,
    UpToDate {
        latest: SemVer,
    },
    Available(CheckOutcome),
    Downloading {
        outcome: CheckOutcome,
        received: u64,
        total: u64,
    },
    Verifying(CheckOutcome),
    InstallerLaunched {
        version: SemVer,
        signature: SignatureStatus,
    },
    Failed {
        message: String,
    },
}

pub struct UpdateUi {
    pub state: UpdateState,
    rx: Option<Receiver<UpdateEvent>>,
    pub last_outcome: Option<CheckOutcome>,
}

impl Default for UpdateUi {
    fn default() -> Self {
        Self::new()
    }
}

impl UpdateUi {
    pub fn new() -> Self {
        Self {
            state: UpdateState::Idle,
            rx: None,
            last_outcome: None,
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self.state,
            UpdateState::Checking | UpdateState::Downloading { .. } | UpdateState::Verifying(_)
        )
    }

    pub fn can_install(&self) -> bool {
        matches!(self.state, UpdateState::Available(_))
            && self
                .last_outcome
                .as_ref()
                .map(|o| o.available && o.installable)
                .unwrap_or(false)
    }

    /// 开始一次 GitHub Releases 检测（后台线程）。
    pub fn start_check(&mut self) {
        if self.is_busy() {
            return;
        }
        self.state = UpdateState::Checking;
        self.last_outcome = None;
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let result = UpdateClient::default().check();
            let _ = tx.send(UpdateEvent::CheckDone(result));
        });
    }

    /// 用户点击“安装更新”后调用：下载 → 校验 → 启动安装向导。
    pub fn start_install(&mut self, dest_dir: PathBuf) {
        if !self.can_install() {
            return;
        }
        let Some(outcome) = self.last_outcome.clone() else {
            return;
        };
        let total = outcome
            .latest
            .installer
            .as_ref()
            .map(|a| a.size)
            .unwrap_or(0);
        self.state = UpdateState::Downloading {
            outcome: outcome.clone(),
            received: 0,
            total,
        };
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let release = outcome.latest.clone();
            let progress_tx = tx.clone();
            let mut last_sent = Instant::now();
            let mut last_received = 0u64;
            let mut progress = move |received: u64, total: u64| {
                let significant = received == total
                    || received.saturating_sub(last_received) >= 256 * 1024
                    || last_sent.elapsed() >= Duration::from_millis(120);
                if significant {
                    let _ = progress_tx.send(UpdateEvent::Progress { received, total });
                    last_sent = Instant::now();
                    last_received = received;
                }
            };
            let result = update::download_and_verify(&release, &dest_dir, &mut progress);
            let _ = tx.send(UpdateEvent::Downloaded(result));
        });
    }

    /// 在 UI 线程轮询后台事件。返回是否有状态变化（可用于立即重绘）。
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        loop {
            let event = match self.rx.as_ref() {
                None => break,
                Some(rx) => match rx.try_recv() {
                    Ok(event) => Some(event),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => {
                        self.rx = None;
                        None
                    }
                },
            };
            let Some(event) = event else { break };
            changed = true;
            match event {
                UpdateEvent::Progress { received, total } => {
                    if let UpdateState::Downloading {
                        received: r,
                        total: t,
                        ..
                    } = &mut self.state
                    {
                        *r = received;
                        if total > 0 {
                            *t = total;
                        }
                    }
                }
                UpdateEvent::CheckDone(result) => {
                    self.rx = None;
                    self.state = match result {
                        Ok(outcome) => {
                            let available = outcome.available;
                            let latest = outcome.latest.version;
                            self.last_outcome = Some(outcome.clone());
                            if available {
                                UpdateState::Available(outcome)
                            } else {
                                UpdateState::UpToDate { latest }
                            }
                        }
                        Err(UpdateError::NoRelease) => UpdateState::NoRelease,
                        Err(err) => UpdateState::Failed {
                            message: err.to_string(),
                        },
                    };
                }
                UpdateEvent::Downloaded(result) => {
                    self.rx = None;
                    match result {
                        Ok(installer) => {
                            self.state = UpdateState::Verifying(
                                self.last_outcome
                                    .clone()
                                    .expect("download implies an update outcome"),
                            );
                            match update::launch_installer(&installer) {
                                Ok(()) => {
                                    self.state = UpdateState::InstallerLaunched {
                                        version: installer.version,
                                        signature: installer.signature,
                                    };
                                }
                                Err(err) => {
                                    self.state = UpdateState::Failed {
                                        message: err.to_string(),
                                    };
                                }
                            }
                        }
                        Err(err) => {
                            self.state = UpdateState::Failed {
                                message: err.to_string(),
                            };
                        }
                    }
                }
            }
        }
        changed
    }
}
