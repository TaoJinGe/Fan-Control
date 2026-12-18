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
use crate::safety::{CurvePoint, Owner, Phase};
use crate::settings::{self, Language, Settings, SettingsStore, ThemeMode};
use crate::tray::{self, TrayController};
use crate::worker::{Command, RuntimeSnapshot, WorkerHandle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Dashboard,
    Curve,
    Settings,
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
        let worker = WorkerHandle::spawn(settings.curve.clone());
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
        let safety = &snap.safety;
        if safety.channels.is_empty() {
            self.manual_targets.clear();
            self.last_phase = safety.phase;
            return;
        }
        let n = safety.channels.len();
        if self.manual_targets.len() != n {
            self.manual_targets = safety
                .channels
                .iter()
                .map(|c| c.duty_percent.clamp(40, 100))
                .collect();
        }
        if safety.phase == Phase::Manual
            && self.last_phase != Phase::Manual
            && safety.targets.len() == n
        {
            self.manual_targets = safety.targets.clone();
        }
        let floor = safety.floor_percent.max(1);
        for target in &mut self.manual_targets {
            if *target < floor {
                *target = floor;
            } else if *target > 100 {
                *target = 100;
            }
        }
        self.last_phase = safety.phase;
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
                        "后台每 1 秒轮询 · 隐藏时不重绘界面",
                        "1 s background polling · no UI repaint while hidden",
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
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.view {
                        View::Dashboard => dashboard::show(self, ui, &snap),
                        View::Curve => curve_view::show(self, ui, &snap),
                        View::Settings => settings_page::show(self, ui, &snap),
                    });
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
