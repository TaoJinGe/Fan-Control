//! 实时趋势：最近 120 秒的温度与转速曲线（egui_plot）。

use eframe::egui::{self, RichText};
use egui_plot::{Legend, Line, Plot, PlotPoints, Points};

use super::theme;
use crate::app::i18n::t;
use crate::worker::RuntimeSnapshot;

fn series_points(
    history: &[crate::worker::Sample],
    pick: impl Fn(&crate::worker::Sample) -> Option<f32>,
) -> Vec<[f64; 2]> {
    history
        .iter()
        .filter_map(|s| pick(s).map(|v| [s.t, f64::from(v)]))
        .collect()
}

fn add_line(
    plot_ui: &mut egui_plot::PlotUi<'_>,
    pts: Vec<[f64; 2]>,
    name: &str,
    color: egui::Color32,
    width: f32,
) {
    if pts.len() >= 2 {
        plot_ui.line(
            Line::new(PlotPoints::from(pts))
                .name(name)
                .color(color)
                .width(width),
        );
    }
}

fn add_points(plot_ui: &mut egui_plot::PlotUi<'_>, pts: Vec<[f64; 2]>, color: egui::Color32) {
    if pts.is_empty() {
        return;
    }
    // 不给散点设置 name，避免在图例中与同名折线重复出现。
    plot_ui.points(
        Points::new(PlotPoints::from(pts))
            .color(color)
            .radius(2.0_f32),
    );
}

pub fn show(app: &mut crate::app::App, ui: &mut egui::Ui, snap: &RuntimeSnapshot) {
    let lang = app.language;
    // egui_plot 的网格/图例底色取自 ui.visuals()；跟随当前明暗主题。
    ui.visuals_mut().extreme_bg_color = theme::plot_bg();
    ui.visuals_mut().faint_bg_color = theme::plot_faint();
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(t(
                    lang,
                    "实时趋势 · 最近 120 秒",
                    "Live trends · last 120 seconds",
                ))
                .size(15.0)
                .strong()
                .color(theme::text()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(t(
                        lang,
                        "每 1 秒采样一次 · 数据来自真实硬件读数",
                        "Sampled every second · real hardware readings only",
                    ))
                    .size(11.0)
                    .color(theme::faint()),
                );
            });
        });
        ui.add_space(4.0);

        if snap.history.is_empty() {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 150.0),
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    ui.label(
                        RichText::new(t(
                            lang,
                            "等待真实硬件读数…",
                            "Waiting for real hardware readings…",
                        ))
                        .size(13.0)
                        .color(theme::muted()),
                    );
                },
            );
            return;
        }

        let t_max = snap.history.last().map(|s| s.t).unwrap_or(0.0);
        let right = t_max.max(60.0);
        let left = (right - 120.0).max(0.0);
        let history = snap.history.clone();
        let lang_channel = lang;

        // 温度图：CPU 青色、GPU 琥珀色
        let cpu_pts = series_points(&history, |s| s.cpu_temp_c);
        let gpu_pts = series_points(&history, |s| s.gpu_temp_c);
        let temp_plot = Plot::new("fc_trend_temperature")
            .height(132.0)
            .legend(Legend::default().position(egui_plot::Corner::LeftTop))
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .include_x(left)
            .include_x(right)
            .include_y(20.0)
            .include_y(100.0)
            .show_axes([false, true])
            .show_grid([true, true])
            .x_axis_label(t(lang, "时间（秒）", "time (s)"))
            .y_axis_label(t(lang, "温度 °C", "temp °C"));
        temp_plot.show(ui, |plot_ui| {
            add_line(
                plot_ui,
                cpu_pts.clone(),
                &format!("{} °C", t(lang, "CPU 温度", "CPU temp")),
                theme::accent(),
                2.2,
            );
            add_line(
                plot_ui,
                gpu_pts.clone(),
                &format!("{} °C", t(lang, "GPU 温度", "GPU temp")),
                theme::warn(),
                2.2,
            );
            add_points(plot_ui, cpu_pts, theme::accent());
            add_points(plot_ui, gpu_pts, theme::warn());
        });

        ui.add_space(2.0);

        // 转速图：每路风扇一条线
        let max_fans = history
            .iter()
            .map(|s| s.rpms.len())
            .max()
            .unwrap_or(0)
            .min(8);
        let colors = [
            theme::accent(),
            theme::warn(),
            theme::good(),
            theme::danger(),
            egui::Color32::from_rgb(122, 96, 205),
            egui::Color32::from_rgb(48, 126, 196),
            egui::Color32::from_rgb(198, 84, 142),
            egui::Color32::from_rgb(82, 148, 62),
        ];
        let mut max_rpm: f32 = 3000.0;
        for i in 0..max_fans {
            for s in &history {
                if let Some(r) = s.rpms.get(i) {
                    max_rpm = max_rpm.max(*r as f32);
                }
            }
        }
        let y_max = ((max_rpm * 1.15) / 500.0).ceil() * 500.0;
        let rpm_plot = Plot::new("fc_trend_rpm")
            .height(118.0)
            .legend(Legend::default().position(egui_plot::Corner::LeftTop))
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .include_x(left)
            .include_x(right)
            .include_y(0.0)
            .include_y(y_max)
            .show_axes([true, true])
            .show_grid([true, true])
            .x_axis_label(t(lang, "时间（秒）", "time (s)"))
            .y_axis_label(t(lang, "转速 RPM", "speed RPM"));
        rpm_plot.show(ui, |plot_ui| {
            for i in 0..max_fans {
                let pts: Vec<[f64; 2]> = history
                    .iter()
                    .filter_map(|s| s.rpms.get(i).map(|r| [s.t, f64::from(*r)]))
                    .collect();
                let name = format!(
                    "{} {}",
                    crate::app::channel_label(lang_channel, i),
                    t(lang_channel, "转速", "RPM")
                );
                let color = colors[i % colors.len()];
                add_line(plot_ui, pts.clone(), &name, color, 2.0);
                add_points(plot_ui, pts, color);
            }
            if max_fans == 0 {
                // 无风扇通道（只读监控）时不显示虚构曲线。
            }
        });
        if max_fans == 0 {
            ui.label(
                RichText::new(t(
                    lang,
                    "当前设备没有可读取的转速通道；仅显示温度趋势。",
                    "No fan tachometer channels are available; only temperature trends are shown.",
                ))
                .size(11.5)
                .color(theme::muted()),
            );
        }
    });
}
