//! system tray：左键显示主窗口，右键菜单“打开主界面 / 设置 / 退出（恢复自动）”。
//!
//! 托盘回调只设置原子标志并请求 egui 重绘；真正的窗口显示与安全退出统一在
//! UI 线程处理（退出必须先由 worker 确认已恢复固件自动）。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use eframe::egui;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::brand;
use crate::settings::Language;

#[derive(Default)]
pub struct TraySignals {
    pub show: AtomicBool,
    pub settings: AtomicBool,
    pub exit: AtomicBool,
}

impl TraySignals {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn take_show(&self) -> bool {
        self.show.swap(false, Ordering::SeqCst)
    }

    pub fn take_settings(&self) -> bool {
        self.settings.swap(false, Ordering::SeqCst)
    }

    pub fn take_exit(&self) -> bool {
        self.exit.swap(false, Ordering::SeqCst)
    }
}

pub struct TrayController {
    _tray: TrayIcon,
    pub signals: Arc<TraySignals>,
}

fn labels(language: Language) -> (&'static str, &'static str, &'static str, &'static str) {
    match language {
        Language::ZhCn => (
            "Fan-Control 风扇控制",
            "打开主界面",
            "设置…",
            "退出（恢复自动）",
        ),
        Language::EnUs => (
            "Fan-Control",
            "Open main window",
            "Settings…",
            "Exit (restore auto)",
        ),
    }
}

/// 创建托盘图标与全局菜单/点击事件处理。只能在主线程、egui 初始化后调用一次。
pub fn create(ctx: &egui::Context, language: Language) -> Result<TrayController, String> {
    let (tooltip, show_label, settings_label, exit_label) = labels(language);

    let show = MenuItem::with_id("fan-control.show", show_label, true, None);
    let settings = MenuItem::with_id("fan-control.settings", settings_label, true, None);
    let exit = MenuItem::with_id("fan-control.exit", exit_label, true, None);
    let separator = PredefinedMenuItem::separator();
    let menu = Menu::new();
    menu.append_items(&[&show, &separator, &settings, &exit])
        .map_err(|e| format!("构建托盘菜单失败：{e}"))?;

    let signals = TraySignals::new();

    let show_id = show.id().clone();
    let settings_id = settings.id().clone();
    let exit_id = exit.id().clone();
    let menu_signals = Arc::clone(&signals);
    let menu_ctx = ctx.clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == show_id {
            menu_signals.show.store(true, Ordering::SeqCst);
            menu_ctx.request_repaint();
            crate::app::wake_hidden_window();
        } else if event.id == settings_id {
            menu_signals.settings.store(true, Ordering::SeqCst);
            menu_ctx.request_repaint();
            crate::app::wake_hidden_window();
        } else if event.id == exit_id {
            menu_signals.exit.store(true, Ordering::SeqCst);
            menu_ctx.request_repaint();
            crate::app::wake_hidden_window();
        }
    }));

    let tray_signals = Arc::clone(&signals);
    let tray_ctx = ctx.clone();
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        let is_left_click = matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
        );
        if is_left_click {
            tray_signals.show.store(true, Ordering::SeqCst);
            tray_ctx.request_repaint();
            crate::app::wake_hidden_window();
        }
    }));

    let tray = TrayIconBuilder::new()
        .with_tooltip(tooltip)
        .with_icon(brand::tray_icon()?)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()
        .map_err(|e| format!("创建系统托盘图标失败：{e}"))?;

    Ok(TrayController {
        _tray: tray,
        signals,
    })
}
