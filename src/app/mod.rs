//! eframe 应用外壳：视图切换、托盘信号、关闭/退出屏障与子页面装配。

pub mod charts;
pub mod curve_view;
pub mod dashboard;
pub mod i18n;
pub mod settings_page;
pub mod theme;
pub mod update_ui;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Align2, Layout, Margin, RichText, ViewportCommand};

use crate::brand;
use crate::safety::{CurvePoint, Owner, Phase, SafetySnapshot};
use crate::settings::{self, Language, Settings, SettingsStore, ThemeMode};
use crate::tray::{self, TrayController};
use crate::worker::{Command, RuntimeSnapshot, WorkerHandle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Dashboard,
    Curve,
    Settings,
}

/// 关闭实时趋势后首页应在默认窗口内完整显示，不创建纵向 ScrollArea（否则即使
/// 内容只超出/贴边少量像素，也会出现右侧滚动条与轻微上下滚动）。仅当窗口被
/// 缩到不足以容纳首屏卡片时才回退到可滚动布局。
pub(super) const DASHBOARD_NO_TRENDS_MIN_HEIGHT: f32 = 650.0;

pub(super) fn content_needs_scroll_area(
    view: View,
    show_trends: bool,
    available_height: f32,
) -> bool {
    if view == View::Dashboard && !show_trends {
        available_height < DASHBOARD_NO_TRENDS_MIN_HEIGHT
    } else {
        true
    }
}

/// 安装器/卸载器请求安全退出的命名事件。设置事件后，即使主窗口隐藏在托盘，
/// 后台监视线程也会唤醒 egui 并走与托盘退出相同的安全恢复流程。
pub const EXIT_EVENT_NAME: &str = r"Local\Fan-Control.RequestExit";

/// 唤醒隐藏的主窗口：winit 对隐藏窗口的 request_redraw 不产生 RedrawRequested，
/// 因此先把顶层窗口显示出来（不激活），让事件循环处理一次 update。
/// 仅用于已请求显示主界面或安全退出时；正常托盘驻留不会调用。
pub fn wake_hidden_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, ShowWindow, SW_SHOWNOACTIVATE};
    let title: Vec<u16> = "Fan-Control"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
    }
}

/// 监听外部退出事件；收到信号后设置标志并唤醒 UI 线程（隐藏时也可被唤醒）。
fn spawn_exit_event_watcher(ctx: egui::Context, flag: Arc<AtomicBool>) {
    let _ = std::thread::Builder::new()
        .name("fan-control-exit-event".to_string())
        .spawn(move || {
            use windows_sys::Win32::Foundation::CloseHandle;
            use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
            let name: Vec<u16> = EXIT_EVENT_NAME
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let handle = unsafe { CreateEventW(std::ptr::null(), 1, 0, name.as_ptr()) };
            if handle.is_null() {
                if std::env::var_os("FAN_CONTROL_DEBUG").is_some() {
                    eprintln!(
                        "[exit-event] CreateEventW failed: {}",
                        std::io::Error::last_os_error()
                    );
                }
                return;
            }
            if std::env::var_os("FAN_CONTROL_DEBUG").is_some() {
                eprintln!("[exit-event] watcher waiting");
            }
            let waited = unsafe { WaitForSingleObject(handle, u32::MAX) };
            if std::env::var_os("FAN_CONTROL_DEBUG").is_some() {
                eprintln!("[exit-event] WaitForSingleObject returned {waited}");
            }
            if waited == 0 {
                flag.store(true, Ordering::SeqCst);
                ctx.request_repaint();
                // winit 在窗口隐藏时不会处理 request_redraw；短暂显示窗口可触发
                // 一次重绘/update，让退出事件进入正常的安全退出屏障。
                wake_hidden_window();
            }
            unsafe {
                CloseHandle(handle);
            }
        });
}

pub struct App {
    pub language: Language,
    pub theme_mode: ThemeMode,
    pub settings_store: SettingsStore,
    pub settings: Settings,
    pub worker: WorkerHandle,
    pub view: View,
    pub logo: egui::TextureHandle,
    pub logo_small: egui::TextureHandle,
    pub tray: Option<TrayController>,
    pub visible: bool,
    pub allow_close: bool,
    pub exiting: bool,
    pub shutdown_error: Option<String>,
    pub settings_message: Option<(String, bool)>,
    pub settings_warning: Option<String>,
    pub manual_targets: Vec<u8>,
    pub curve_points: Vec<CurvePoint>,
    pub curve_message: Option<(String, bool)>,
    pub update: update_ui::UpdateUi,
    pub initial_hidden: bool,
    pub exe_path: PathBuf,
    pub last_phase: Phase,
    pub started_at: Instant,
    pub external_exit: Arc<AtomicBool>,
    /// 自动化视觉验收：`FAN_CONTROL_SCREENSHOT_PATH` 指定的 PNG 路径（仅本地开发/测试使用）。
    screenshot_path: Option<PathBuf>,
    screenshot_due: Option<Instant>,
    screenshot_requested: bool,
}

/// 非 Manual 阶段始终把手动滑块基准重置为当前实际占空比（按安全下限钳制），
/// 因此“手动→硬件自动→手动”不会恢复上一次的手动目标；首次进入 Manual 时
/// 再以引擎确认的 `targets` 为准。
fn reconcile_manual_targets(
    manual_targets: &mut Vec<u8>,
    last_phase: &mut Phase,
    safety: &SafetySnapshot,
) {
    let n = safety.channels.len();
    if n == 0 {
        manual_targets.clear();
        *last_phase = safety.phase;
        return;
    }
    let entering_manual = safety.phase == Phase::Manual && *last_phase != Phase::Manual;
    if entering_manual && safety.targets.len() == n {
        *manual_targets = safety.targets.clone();
    } else if safety.phase != Phase::Manual || manual_targets.len() != n {
        *manual_targets = safety
            .channels
            .iter()
            .map(|channel| channel.duty_percent.min(100))
            .collect();
    }
    let floor = safety.floor_percent.max(1);
    for target in manual_targets.iter_mut() {
        if *target < floor {
            *target = floor;
        } else if *target > 100 {
            *target = 100;
        }
    }
    *last_phase = safety.phase;
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        settings_store: SettingsStore,
        mut settings: Settings,
        language: Language,
        initial_hidden: bool,
        exe_path: PathBuf,
        settings_warning: Option<String>,
    ) -> Self {
        theme::install(&cc.egui_ctx, settings.theme);
        let logo = brand::load_logo_texture(&cc.egui_ctx);
        let logo_small = brand::load_logo_texture_small(&cc.egui_ctx);
        let worker = WorkerHandle::spawn(settings.curve.clone(), settings.show_trends);
        let mut warnings = settings_warning;
        let tray = match tray::create(&cc.egui_ctx, language) {
            Ok(tray) => Some(tray),
            Err(err) => {
                let msg = format!(
                    "{}：{err}",
                    i18n::t(
                        language,
                        "系统托盘初始化失败",
                        "System tray initialization failed"
                    )
                );
                warnings = Some(match warnings {
                    Some(prev) => format!("{prev}\n{msg}"),
                    None => msg,
                });
                None
            }
        };
        // 静默启动但托盘不可用：显示窗口，避免用户无法再访问应用。
        let mut visible = !initial_hidden;
        if initial_hidden && tray.is_none() {
            visible = true;
        }
        worker.set_visible(visible);
        if initial_hidden && tray.is_some() {
            // eframe 会在首帧渲染后无条件把窗口设为可见；在首帧的 viewport 命令中
            // 再次请求隐藏，确保静默启动不会停留在可见的空白窗口。
            cc.egui_ctx
                .send_viewport_cmd(ViewportCommand::Visible(false));
        }
        if settings.auto_start {
            // 启动时同步自启动项的 exe 路径（升级/移动后仍然指向当前程序）。
            let _ = settings::set_autostart(true, &exe_path);
        }
        if settings.language.is_none() {
            // 把首次决定（安装器/系统语言）记录到内存；用户保存设置时才落盘。
            settings.language = Some(language);
        }
        let curve_points = settings.curve.clone();
        let external_exit = Arc::new(AtomicBool::new(false));
        spawn_exit_event_watcher(cc.egui_ctx.clone(), Arc::clone(&external_exit));
        let screenshot_path = std::env::var_os("FAN_CONTROL_SCREENSHOT_PATH").map(PathBuf::from);
        let screenshot_delay_ms: u64 = std::env::var("FAN_CONTROL_SCREENSHOT_DELAY_MS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(1300);
        let screenshot_due = screenshot_path
            .as_ref()
            .map(|_| Instant::now() + Duration::from_millis(screenshot_delay_ms));
        let start_view = match std::env::var("FAN_CONTROL_START_VIEW")
            .unwrap_or_default()
            .as_str()
        {
            "curve" => View::Curve,
            "settings" => View::Settings,
            _ => View::Dashboard,
        };
        Self {
            language,
            theme_mode: settings.theme,
            settings_store,
            settings,
            worker,
            view: start_view,
            logo,
            logo_small,
            tray,
            visible,
            allow_close: false,
            exiting: false,
            shutdown_error: None,
            settings_message: None,
            settings_warning: warnings,
            manual_targets: Vec::new(),
            curve_points,
            curve_message: None,
            update: update_ui::UpdateUi::new(),
            initial_hidden,
            exe_path,
            last_phase: Phase::Auto,
            started_at: Instant::now(),
            external_exit,
            screenshot_path,
            screenshot_due,
            screenshot_requested: false,
        }
    }

    fn save_settings(&mut self) -> Result<(), String> {
        self.settings.curve = self.curve_points.clone();
        self.settings_store.save(&self.settings)
    }

    pub fn set_auto_start(&mut self, enabled: bool) {
        let previous = self.settings.auto_start;
        match settings::set_autostart(enabled, &self.exe_path) {
            Ok(()) => {
                self.settings.auto_start = enabled;
                if let Err(err) = self.save_settings() {
                    self.settings.auto_start = previous;
                    let _ = settings::set_autostart(previous, &self.exe_path);
                    self.settings_message = Some((
                        format!(
                            "{}：{err}",
                            i18n::t(self.language, "保存设置失败", "Failed to save settings")
                        ),
                        true,
                    ));
                } else {
                    self.settings_message = Some((
                        i18n::t(
                            self.language,
                            if enabled {
                                "已开启开机自启动"
                            } else {
                                "已关闭开机自启动"
                            },
                            if enabled {
                                "Start with Windows enabled"
                            } else {
                                "Start with Windows disabled"
                            },
                        )
                        .to_string(),
                        false,
                    ));
                }
            }
            Err(err) => self.settings_message = Some((err, true)),
        }
    }

    pub fn set_silent_start(&mut self, enabled: bool) {
        let previous = self.settings.silent_start;
        self.settings.silent_start = enabled;
        if let Err(err) = self.save_settings() {
            self.settings.silent_start = previous;
            self.settings_message = Some((
                format!(
                    "{}：{err}",
                    i18n::t(self.language, "保存设置失败", "Failed to save settings")
                ),
                true,
            ));
        } else {
            self.settings_message = Some((
                i18n::t(
                    self.language,
                    if enabled {
                        "已开启静默启动；下次启动将直接进入系统托盘"
                    } else {
                        "已关闭静默启动；下次启动显示主窗口"
                    },
                    if enabled {
                        "Silent start enabled; next launch goes to the tray"
                    } else {
                        "Silent start disabled; next launch shows the window"
                    },
                )
                .to_string(),
                false,
            ));
        }
    }

    pub fn set_language(&mut self, language: Language) {
        self.language = language;
        self.settings.language = Some(language);
        if let Err(err) = self.save_settings() {
            self.settings_message = Some((err, true));
        }
    }

    /// 切换实时趋势显示并持久化；关闭后通知 worker 停止采样并释放已保存趋势。
    pub fn set_show_trends(&mut self, enabled: bool) {
        if self.settings.show_trends == enabled {
            return;
        }
        let previous = self.settings.show_trends;
        self.settings.show_trends = enabled;
        if let Err(err) = self.save_settings() {
            self.settings.show_trends = previous;
            self.settings_message = Some((
                format!(
                    "{}：{err}",
                    i18n::t(self.language, "保存设置失败", "Failed to save settings")
                ),
                true,
            ));
            return;
        }
        self.worker.send(Command::SetTrendsEnabled(enabled));
        self.settings_message = Some((
            i18n::t(
                self.language,
                if enabled {
                    "已开启实时趋势：监控页将显示最近 120 秒趋势"
                } else {
                    "已关闭实时趋势：监控页不再绘制趋势，后台也已停止历史采样"
                },
                if enabled {
                    "Live trends enabled: the monitor page will show the latest 120 seconds"
                } else {
                    "Live trends disabled: charts are hidden and background history sampling has stopped"
                },
            )
            .to_string(),
            false,
        ));
    }

    /// 切换明暗主题（亮色为默认/白天主题），即时生效并持久化。
    pub fn set_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        if self.theme_mode == mode {
            return;
        }
        self.theme_mode = mode;
        self.settings.theme = mode;
        theme::apply(ctx, mode);
        ctx.request_repaint();
        if let Err(err) = self.save_settings() {
            self.settings_message = Some((err, true));
        }
    }

    pub fn show_window(&mut self, ctx: &egui::Context, view: Option<View>) {
        if let Some(view) = view {
            self.view = view;
        }
        if !self.visible {
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            self.visible = true;
            self.worker.set_visible(true);
            // 从隐藏状态恢复时立即刷新一次遥测。
            self.worker.send(Command::Refresh);
        } else if view.is_some() {
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
        ctx.request_repaint();
    }

    pub fn hide_to_tray(&mut self, ctx: &egui::Context) {
        if self.tray.is_some() {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            self.visible = false;
            self.worker.set_visible(false);
        }
    }

    /// 请求安全退出：先由 worker 恢复固件自动并读回确认；失败则保持窗口并显示错误。
    pub fn attempt_exit(&mut self, ctx: &egui::Context) {
        if self.exiting {
            return;
        }
        if std::env::var_os("FAN_CONTROL_DEBUG").is_some() {
            eprintln!("[app] attempt_exit: requesting worker shutdown");
        }
        let report = self.worker.shutdown();
        if std::env::var_os("FAN_CONTROL_DEBUG").is_some() {
            eprintln!(
                "[app] attempt_exit: worker report ok={} msg={}",
                report.ok, report.message
            );
        }
        if report.ok {
            self.exiting = true;
            self.allow_close = true;
            self.shutdown_error = None;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else {
            self.shutdown_error = Some(report.message);
            self.show_window(ctx, None);
        }
    }

    fn handle_close_request(&mut self, ctx: &egui::Context) {
        let requested = ctx.input(|i| i.viewport().close_requested());
        if requested && !self.allow_close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.attempt_exit(ctx);
        }
    }

    fn handle_tray_signals(&mut self, ctx: &egui::Context) {
        let (show, settings_clicked, exit) = match &self.tray {
            Some(tray) => (
                tray.signals.take_show(),
                tray.signals.take_settings(),
                tray.signals.take_exit(),
            ),
            None => (false, false, false),
        };
        if show {
            self.show_window(ctx, None);
        }
        if settings_clicked {
            self.show_window(ctx, Some(View::Settings));
        }
        if exit {
            self.attempt_exit(ctx);
        }
    }

    fn sync_manual_targets(&mut self, snap: &RuntimeSnapshot) {
        reconcile_manual_targets(&mut self.manual_targets, &mut self.last_phase, &snap.safety);
    }

    fn header_ui(&mut self, ui: &mut egui::Ui, snap: &RuntimeSnapshot) {
        let lang = self.language;
        ui.horizontal(|ui| {
            ui.add(
                egui::Image::new((self.logo.id(), egui::vec2(38.0, 38.0)))
                    .fit_to_exact_size(egui::vec2(38.0, 38.0)),
            );
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Fan-Control")
                        .size(21.0)
                        .strong()
                        .color(theme::text()),
                );
                ui.label(
                    RichText::new(i18n::t(
                        lang,
                        "风扇控制 · 硬件监控",
                        "Fan control · Hardware monitor",
                    ))
                    .size(11.5)
                    .color(theme::muted()),
                );
            });
            ui.add_space(14.0);
            let (phase_text, phase_color) = phase_label(lang, snap);
            theme::pill(ui, &phase_text, phase_color);

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let hide_label = i18n::t(lang, "收起到托盘", "Hide to tray");
                if self.tray.is_some()
                    && ui
                        .add(
                            egui::Button::new(
                                RichText::new(hide_label).size(12.5).color(theme::muted()),
                            )
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(egui::Stroke::new(1.0_f32, theme::border_soft())),
                        )
                        .on_hover_text(i18n::t(
                            lang,
                            "隐藏主窗口，继续在系统托盘后台监控",
                            "Hide the window and keep monitoring in the tray",
                        ))
                        .clicked()
                {
                    self.hide_to_tray(ui.ctx());
                }
                ui.add_space(6.0);
                for (view, zh, en) in [
                    (View::Settings, "设置", "Settings"),
                    (View::Curve, "温度曲线", "Fan curve"),
                    (View::Dashboard, "监控", "Monitor"),
                ] {
                    if nav_button(ui, i18n::t(lang, zh, en), self.view == view).clicked() {
                        self.view = view;
                    }
                }
            });
        });
    }

    fn footer_ui(&mut self, ui: &mut egui::Ui, snap: &RuntimeSnapshot) {
        let lang = self.language;
        ui.horizontal(|ui| {
            ui.add(
                egui::Image::new((self.logo_small.id(), egui::vec2(20.0, 20.0)))
                    .fit_to_exact_size(egui::vec2(20.0, 20.0)),
            );
            ui.label(
                RichText::new(format!("Fan-Control v{}", env!("CARGO_PKG_VERSION")))
                    .size(11.5)
                    .color(theme::muted()),
            );
            ui.label(RichText::new("·").color(theme::faint()));
            let (dot, status) = if !snap.safety.write_eligible {
                (
                    theme::warn(),
                    i18n::t(lang, "只读监控", "Read-only monitor"),
                )
            } else if snap.safety.telemetry_ok {
                (theme::good(), i18n::t(lang, "遥测正常", "Telemetry OK"))
            } else {
                (
                    theme::warn(),
                    i18n::t(lang, "遥测读取异常", "Telemetry read issue"),
                )
            };
            ui.label(RichText::new("●").size(10.0).color(dot));
            ui.label(RichText::new(status).size(11.5).color(theme::muted()));
            ui.label(RichText::new("·").color(theme::faint()));
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    snap.identity.adapter, snap.identity.model
                ))
                .size(11.5)
                .color(theme::muted()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(i18n::t(
                        lang,
                        "可见时每 0.5 秒采样 · 隐藏时不重绘界面",
                        "0.5 s sampling while visible · no UI repaint while hidden",
                    ))
                    .size(11.0)
                    .color(theme::faint()),
                );
            });
        });
    }

    fn shutdown_modal(&mut self, ctx: &egui::Context) {
        let Some(message) = self.shutdown_error.clone() else {
            return;
        };
        let lang = self.language;
        let mut retry_recover = false;
        let mut retry_exit = false;
        let mut dismiss = false;
        egui::Window::new(i18n::t(
            lang,
            "无法安全退出：安全恢复未确认",
            "Cannot exit safely: restore not confirmed",
        ))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .min_width(420.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(i18n::t(
                    lang,
                    "窗口保持打开，避免在未能恢复硬件自动控制时退出。请先重试恢复固件自动，确认实际读数后再次退出。",
                    "The window stays open so the process does not exit while firmware auto control is unconfirmed. Retry restoring firmware auto and check the readings before exiting again.",
                ))
                .size(13.0)
                .color(theme::warn()),
            );
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(
                    RichText::new(&message)
                        .size(12.5)
                        .color(theme::text())
                        .family(egui::FontFamily::Monospace),
                )
                .wrap(),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .add(theme::action_button(
                        i18n::t(lang, "重试恢复固件自动", "Retry restore firmware auto"),
                        true,
                    ))
                    .clicked()
                {
                    retry_recover = true;
                }
                if ui
                    .add(theme::action_button(
                        i18n::t(lang, "再次尝试退出", "Try exit again"),
                        false,
                    ))
                    .clicked()
                {
                    retry_exit = true;
                }
                if ui
                    .add(theme::action_button(i18n::t(lang, "关闭提示", "Dismiss"), false))
                    .clicked()
                {
                    dismiss = true;
                }
            });
        });
        if retry_recover {
            self.worker.send(Command::Recover);
            ctx.request_repaint();
        }
        if dismiss {
            self.shutdown_error = None;
        }
        if retry_exit {
            self.attempt_exit(ctx);
        }
    }

    /// 本地视觉验收用的应用内截图：不依赖前台窗口或屏幕捕获。
    /// 启用方式：环境变量 `FAN_CONTROL_SCREENSHOT_PATH=<png>`（可选 DELAY_MS）。
    /// 截图保存后自动走正常的安全退出屏障。普通用户运行不会触发。
    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        if self.screenshot_path.is_none() {
            return;
        }
        let shot = ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = shot {
            if let Some(path) = self.screenshot_path.take() {
                if let Err(err) = write_screenshot_png(&path, &image) {
                    eprintln!("[screenshot] 保存失败：{err}");
                }
            }
            if std::env::var_os("FAN_CONTROL_SCREENSHOT_KEEP_OPEN").is_none() {
                self.attempt_exit(ctx);
            }
            return;
        }
        if !self.screenshot_requested {
            if let Some(due) = self.screenshot_due {
                if Instant::now() >= due {
                    self.screenshot_requested = true;
                    ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
                    ctx.request_repaint();
                }
            }
        }
    }

    fn warning_banner(&mut self, ui: &mut egui::Ui) {
        let Some(warning) = self.settings_warning.clone() else {
            return;
        };
        theme::inset_frame()
            .fill(theme::warn_bg())
            .stroke(egui::Stroke::new(1.0_f32, theme::warn()))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "⚠ {}",
                            i18n::t(self.language, "启动提示", "Startup notice")
                        ))
                        .color(theme::warn())
                        .strong(),
                    );
                    ui.label(RichText::new(&warning).size(12.5).color(theme::text()));
                    if ui
                        .small_button(i18n::t(self.language, "知道了", "Dismiss"))
                        .clicked()
                    {
                        self.settings_warning = None;
                    }
                });
            });
        ui.add_space(8.0);
    }
}

fn write_screenshot_png(path: &std::path::Path, image: &egui::ColorImage) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let [width, height] = image.size;
    let mut rgba = Vec::with_capacity(width * height * 4);
    for pixel in &image.pixels {
        rgba.extend_from_slice(&[pixel.r(), pixel.g(), pixel.b(), pixel.a()]);
    }
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(std::io::Error::other)?;
    writer
        .write_image_data(&rgba)
        .map_err(std::io::Error::other)?;
    Ok(())
}

fn nav_button(ui: &mut egui::Ui, text: &str, selected: bool) -> egui::Response {
    let mut button = egui::Button::new(
        RichText::new(text)
            .size(14.0)
            .color(if selected {
                theme::accent()
            } else {
                theme::muted()
            })
            .strong(),
    )
    .fill(if selected {
        theme::nav_selected_bg()
    } else {
        egui::Color32::TRANSPARENT
    })
    .stroke(if selected {
        egui::Stroke::new(1.0_f32, theme::accent_dark())
    } else {
        egui::Stroke::new(1.0_f32, egui::Color32::TRANSPARENT)
    })
    .corner_radius(egui::CornerRadius::same(9));
    button = button.min_size(egui::vec2(74.0, 32.0));
    ui.add(button)
}

pub fn phase_label(lang: Language, snap: &RuntimeSnapshot) -> (String, egui::Color32) {
    let s = &snap.safety;
    match s.phase {
        Phase::Auto => {
            if s.protection_latched {
                (
                    i18n::t(lang, "高温保护", "Thermal protection").to_string(),
                    theme::danger(),
                )
            } else {
                (
                    i18n::t(lang, "硬件自动", "Firmware auto").to_string(),
                    theme::accent(),
                )
            }
        }
        Phase::Manual => (
            i18n::t(lang, "手动控制", "Manual control").to_string(),
            theme::warn(),
        ),
        Phase::Curve => (
            i18n::t(lang, "温度曲线", "Fan curve").to_string(),
            theme::accent(),
        ),
        Phase::Protect => (
            i18n::t(lang, "高温保护", "Thermal protection").to_string(),
            theme::danger(),
        ),
        Phase::Fault => (
            i18n::t(lang, "故障回退", "Fault fallback").to_string(),
            theme::danger(),
        ),
    }
}

pub fn channel_label(lang: Language, index: usize) -> String {
    match index {
        0 => i18n::t(lang, "CPU 风扇", "CPU fan").to_string(),
        1 => i18n::t(lang, "GPU 风扇", "GPU fan").to_string(),
        other => format!("{} {}", i18n::t(lang, "风扇", "Fan"), other + 1),
    }
}

pub fn owner_is_software(owner: Owner) -> bool {
    owner == Owner::Software
}

pub fn open_settings_from_message(_lang: Language) -> &'static str {
    "settings"
}

pub fn format_signed_temp(temp: Option<f32>, lang: Language) -> String {
    match temp {
        Some(v) => format!("{v:.0}°C"),
        None => i18n::t(lang, "--°C", "--°C").to_string(),
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_close_request(ctx);
        self.handle_tray_signals(ctx);
        if self.external_exit.swap(false, Ordering::SeqCst) {
            if std::env::var_os("FAN_CONTROL_DEBUG").is_some() {
                eprintln!("[app] update saw external exit flag");
            }
            self.attempt_exit(ctx);
        }
        if self.update.poll() {
            ctx.request_repaint();
        }
        if self.exiting {
            return;
        }
        if !self.visible {
            return;
        }

        let snap = self.worker.snapshot();
        self.sync_manual_targets(&snap);

        egui::TopBottomPanel::top("fc_header")
            .frame(
                egui::Frame::NONE
                    .fill(theme::panel())
                    .inner_margin(Margin {
                        left: 22,
                        right: 22,
                        top: 12,
                        bottom: 10,
                    })
                    .stroke(egui::Stroke::new(1.0_f32, theme::border_soft())),
            )
            .show(ctx, |ui| self.header_ui(ui, &snap));

        egui::TopBottomPanel::bottom("fc_footer")
            .frame(
                egui::Frame::NONE
                    .fill(theme::panel())
                    .inner_margin(Margin {
                        left: 20,
                        right: 20,
                        top: 6,
                        bottom: 6,
                    })
                    .stroke(egui::Stroke::new(1.0_f32, theme::border_soft())),
            )
            .show(ctx, |ui| self.footer_ui(ui, &snap));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(theme::bg())
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                self.warning_banner(ui);
                if content_needs_scroll_area(
                    self.view,
                    self.settings.show_trends,
                    ui.available_height(),
                ) {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| match self.view {
                            View::Dashboard => dashboard::show(self, ui, &snap),
                            View::Curve => curve_view::show(self, ui, &snap),
                            View::Settings => settings_page::show(self, ui, &snap),
                        });
                } else {
                    // 关闭趋势的首页：无 ScrollArea、无右侧滚动条、无轻微上下滚动。
                    dashboard::show(self, ui, &snap);
                }
            });

        self.shutdown_modal(ctx);
        self.handle_screenshot(ctx);

        if self.visible && !self.exiting {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // 正常关闭路径已由 attempt_exit 完成；这里仅作额外兜底（worker 已退出时为空操作）。
        if !self.exiting {
            let _ = self.worker.shutdown();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fan_model::{ChannelFanModel, RpmAnchor};
    use crate::safety::ChannelState;

    fn safety_with(phase: Phase, duty: [u8; 2], targets: Vec<u8>) -> SafetySnapshot {
        let mut safety = SafetySnapshot::empty(Some(Instant::now()));
        safety.phase = phase;
        safety.floor_percent = 80;
        safety.targets = targets;
        safety.channels = duty
            .into_iter()
            .enumerate()
            .map(|(index, duty_percent)| ChannelState {
                index,
                temperature_c: 88.0,
                duty_percent,
                rpm: 5000,
                valid: true,
            })
            .collect();
        safety
    }

    #[test]
    fn manual_baseline_follows_actual_duty_after_returning_to_auto() {
        let mut targets = vec![80, 80];
        let mut last = Phase::Manual;
        let safety = safety_with(Phase::Auto, [100, 100], Vec::new());
        reconcile_manual_targets(&mut targets, &mut last, &safety);
        assert_eq!(targets, vec![100, 100], "回到自动后必须丢弃旧的手动目标");
        assert_eq!(last, Phase::Auto);

        let safety = safety_with(Phase::Protect, [95, 90], Vec::new());
        reconcile_manual_targets(&mut targets, &mut last, &safety);
        assert_eq!(targets, vec![95, 90]);

        // 再次接管时提交当前实际占空比，而不是之前调低的 80%。
        let safety = safety_with(Phase::Manual, [95, 90], vec![95, 90]);
        reconcile_manual_targets(&mut targets, &mut last, &safety);
        assert_eq!(targets, vec![95, 90]);
    }

    #[test]
    fn manual_drag_value_is_kept_while_manual() {
        let mut targets = vec![90, 90];
        let mut last = Phase::Manual;
        let safety = safety_with(Phase::Manual, [100, 100], vec![100, 100]);
        reconcile_manual_targets(&mut targets, &mut last, &safety);
        assert_eq!(
            targets,
            vec![90, 90],
            "Manual 阶段不能用旧快照覆盖正在调节的值"
        );
        targets[0] = 70;
        reconcile_manual_targets(&mut targets, &mut last, &safety);
        assert_eq!(targets, vec![80, 90], "低于当前安全下限的目标仍需钳制");
    }

    #[test]
    fn slider_range_never_collapses_at_100_floor() {
        let (range, editable) = dashboard::slider_spec(80, true);
        assert_eq!(range, 80..=100);
        assert!(editable, "80% 档位的手动滑块可编辑");

        let (range, editable) = dashboard::slider_spec(100, true);
        assert_eq!(range, 0..=100, "不能生成 100..=100 的单点范围");
        assert!(!editable, "下限为 100% 时不可拖动");

        let (range, editable) = dashboard::slider_spec(100, false);
        assert_eq!(range, 0..=100);
        assert!(!editable);
    }

    #[test]
    fn slider_label_shows_predicted_rpm_and_still_parses_duty() {
        let model = ChannelFanModel {
            max_rpm: Some(5500),
            anchors: vec![RpmAnchor {
                duty_percent: 90,
                rpm: 5000,
            }],
        };
        assert_eq!(
            dashboard::format_slider_target(&model, 90),
            "90% → ≈5,000 RPM"
        );
        assert_eq!(
            dashboard::format_slider_target(&model, 95),
            "95% → ≈5,250 RPM"
        );
        assert_eq!(
            dashboard::parse_slider_target("95% → ≈5,250 RPM"),
            Some(95.0)
        );
        assert_eq!(
            dashboard::format_slider_target(&ChannelFanModel::default(), 80),
            "80%"
        );
        assert_eq!(dashboard::parse_slider_target("invalid"), None);
    }

    #[test]
    fn slider_release_commits_after_drag_even_when_changed_is_false() {
        // 鼠标拖动中：仅本地预览，不能每个拖动帧都写硬件。
        assert!(!dashboard::slider_commit_due(true, true, false));
        // 释放帧：egui 的 drag_stopped=true，但通常 value 未变，changed=false；
        // v0.3.0 把发送包在 changed 内，导致鼠标拖动永远不提交 SetTargets。
        assert!(dashboard::slider_commit_due(false, false, true));
        // 释放与最后一次值变化同帧。
        assert!(dashboard::slider_commit_due(true, false, true));
        // 键盘/直接输入：非拖动状态下的值变化立即提交。
        assert!(dashboard::slider_commit_due(true, false, false));
        // 空闲帧不应发送任何命令。
        assert!(!dashboard::slider_commit_due(false, false, false));
    }

    #[test]
    fn egui_slider_pointer_drag_reports_drag_stopped_on_release() {
        use egui::{vec2, Event, PointerButton, Pos2, RawInput, Rect};

        let ctx = egui::Context::default();
        let mut value = 100u8;
        let mut rect = Rect::NOTHING;
        let mut flags = Vec::new();
        let mut commits = 0usize;
        fn frame(
            ctx: &egui::Context,
            value: &mut u8,
            rect: &mut Rect,
            flags: &mut Vec<(bool, bool, bool)>,
            commits: &mut usize,
            events: Vec<Event>,
        ) {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let response = ui.add(
                        egui::Slider::new(value, 80..=100)
                            .integer()
                            .show_value(false),
                    );
                    *rect = response.rect;
                    let changed = response.changed();
                    let dragged = response.dragged();
                    let stopped = response.drag_stopped();
                    flags.push((changed, dragged, stopped));
                    if dashboard::slider_commit_due(changed, dragged, stopped) {
                        *commits += 1;
                    }
                });
            });
        }
        frame(
            &ctx,
            &mut value,
            &mut rect,
            &mut flags,
            &mut commits,
            Vec::new(),
        );
        let start = rect.center();
        let target = egui::pos2(rect.left() + rect.width() * 0.35, rect.center().y);
        frame(
            &ctx,
            &mut value,
            &mut rect,
            &mut flags,
            &mut commits,
            vec![
                Event::PointerMoved(start),
                Event::PointerButton {
                    pos: start,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        frame(
            &ctx,
            &mut value,
            &mut rect,
            &mut flags,
            &mut commits,
            vec![Event::PointerMoved(target)],
        );
        frame(
            &ctx,
            &mut value,
            &mut rect,
            &mut flags,
            &mut commits,
            vec![Event::PointerButton {
                pos: target,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert!(
            value < 100,
            "拖动应改变滑块值（flags={flags:?} rect={rect:?} target={target:?}）"
        );
        assert!(
            flags
                .iter()
                .any(|&(_, dragged, stopped)| !dragged && stopped),
            "egui 释放帧应报告 drag_stopped 且非 dragged（flags={flags:?}）"
        );
        assert!(commits >= 1, "释放后必须提交 SetTargets（flags={flags:?}）");
    }

    #[test]
    fn dashboard_without_trends_has_no_scroll_area_when_first_screen_fits() {
        // 默认窗口可用内容高度约665px：关闭实时趋势时首屏完整显示，不创建 ScrollArea。
        assert!(!content_needs_scroll_area(View::Dashboard, false, 667.0));
        assert!(!content_needs_scroll_area(View::Dashboard, false, 650.0));
        // 窗口被缩小到不足以容纳卡片时才允许滚动，避免内容被裁掉。
        assert!(content_needs_scroll_area(View::Dashboard, false, 649.0));
        assert!(content_needs_scroll_area(View::Dashboard, false, 545.0));
        // 开启实时趋势后首页（含两张图）始终可上下滚动。
        assert!(content_needs_scroll_area(View::Dashboard, true, 667.0));
        assert!(content_needs_scroll_area(View::Dashboard, true, 545.0));
        // 设置/曲线页面不受首页趋势开关影响，始终可滚动。
        assert!(content_needs_scroll_area(View::Settings, false, 667.0));
        assert!(content_needs_scroll_area(View::Curve, false, 667.0));
    }
}
