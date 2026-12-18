//! Fan-Control 进程入口：CLI 分派、单实例、设置加载与 eframe 启动。

use std::os::windows::ffi::OsStrExt;
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;

use windows_sys::Win32::System::Console::{GetConsoleProcessList, GetConsoleWindow};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, ShowWindow, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, SW_HIDE,
};

use fan_control::app::App;
use fan_control::brand;
use fan_control::cli;
use fan_control::settings::{self, SettingsStore};
use fan_control::single_instance::{SingleInstance, SINGLE_INSTANCE_NAME};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn show_info_box(title: &str, text: &str) {
    let title_w = wide(title);
    let text_w = wide(text);
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text_w.as_ptr(),
            title_w.as_ptr(),
            MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND,
        );
    }
}

/// 双击启动时隐藏仅属于本进程的控制台窗口；从终端启动时不隐藏调用者终端。
fn hide_console_if_owned() {
    unsafe {
        let hwnd = GetConsoleWindow();
        if hwnd.is_null() {
            return;
        }
        let mut pids = [0u32; 4];
        let count = GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32);
        if count == 1 {
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => {
            println!("{}", cli::version_line());
            return;
        }
        Some("--help") | Some("-h") => {
            println!("{}", cli::help_text());
            return;
        }
        Some("--probe") => std::process::exit(cli::probe()),
        Some("--write-test") => std::process::exit(cli::write_test()),
        Some("--update-check") => std::process::exit(cli::update_check()),
        _ => {}
    }
    std::process::exit(run_gui(&args));
}

fn run_gui(args: &[String]) -> i32 {
    // 单实例：在读取设置、创建 worker 与任何硬件访问之前获取命名互斥体。
    let _instance = match SingleInstance::acquire(SINGLE_INSTANCE_NAME) {
        Ok(instance) => instance,
        Err(err) => {
            if err.contains("已在运行") {
                show_info_box(
                    "Fan-Control",
                    "Fan-Control 已在运行。\n\n请在系统托盘中找到并打开它。\n\nFan-Control is already running. Look for it in the system tray.",
                );
            } else {
                eprintln!("{err}");
                show_info_box("Fan-Control", &format!("无法创建单实例互斥体：\n{err}"));
            }
            return 0;
        }
    };

    let store = SettingsStore::default_location();
    let (settings, warning) = store.load();
    let language = settings::effective_language(settings.language);
    let hidden = settings.silent_start || args.iter().any(|a| a == "--silent");
    let exe_path = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("Fan-Control.exe"));

    hide_console_if_owned();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 820.0])
            .with_min_inner_size([1024.0, 700.0])
            .with_icon(brand::window_icon())
            .with_title("Fan-Control")
            .with_visible(!hidden),
        renderer: eframe::Renderer::Glow,
        vsync: true,
        centered: true,
        ..Default::default()
    };

    let result = std::panic::catch_unwind(AssertUnwindSafe(move || {
        eframe::run_native(
            "Fan-Control",
            options,
            Box::new(move |cc| {
                Ok(Box::new(App::new(
                    cc, store, settings, language, hidden, exe_path, warning,
                )) as Box<dyn eframe::App>)
            }),
        )
    }));

    match result {
        Ok(Ok(())) => 0,
        Ok(Err(err)) => {
            eprintln!("Fan-Control 界面启动失败：{err}");
            show_info_box(
                "Fan-Control",
                &format!("界面启动失败：\n{err}\n\n请检查显卡驱动是否支持 OpenGL/glow。"),
            );
            1
        }
        Err(_) => {
            // 展开过程中 App 被 drop，WorkerHandle 的 Drop 会同步请求 worker 恢复固件自动。
            eprintln!("Fan-Control 遇到未预期错误并已安全终止。");
            1
        }
    }
}

#[allow(dead_code)]
fn _keep_imports_used() {
    let _ = std::ffi::OsStr::new("x").encode_wide();
}
