//! 温度曲线页：egui_plot 预览 + 节点数值编辑 + 保存/启用控制。

use eframe::egui::{self, Align, Layout, RichText, Stroke};
use egui_plot::{Legend, Line, Plot, PlotPoints, Points};

use super::i18n::t;
use super::{theme, App};
use crate::safety::curve::{
    default_curve, evaluate_curve, normalize_curve, CurvePoint, MAX_POINTS,
};
use crate::worker::{Command, RuntimeSnapshot};

pub fn show(app: &mut App, ui: &mut egui::Ui, snap: &RuntimeSnapshot) {
    let lang = app.language;
    let safety = &snap.safety;

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(t(lang, "温度曲线", "Fan curve"))
                .size(21.0)
                .strong(),
        );
        ui.add_space(8.0);
        let (_, phase_color) = super::phase_label(lang, snap);
        ui.label(
            RichText::new(format!(
                "{} · {}",
                t(lang, "曲线控制", "curve control"),
                t(
                    lang,
                    if safety.phase == crate::safety::Phase::Curve {
                        "当前生效"
                    } else {
                        "未启用"
                    },
                    if safety.phase == crate::safety::Phase::Curve {
                        "active"
                    } else {
                        "not active"
                    }
                )
            ))
            .size(12.0)
            .color(phase_color),
        );
    });
    ui.label(
        RichText::new(t(
            lang,
            "按最高通道温度查询折线得到目标转速；结果仍受 40/60/80% 温度档安全下限约束。85°C 以上会显示高温提示，但不会阻止启用或更新曲线。",
            "The highest channel temperature is mapped through this polyline to a target duty; temperature-band safety floors (40/60/80%) still apply. At 85°C or above a high-temperature notice is shown, but it does not block enabling or updating the curve.",
        ))
        .size(12.5)
        .color(theme::muted()),
    );
    ui.add_space(6.0);

    if let Some((message, is_error)) = app.curve_message.clone() {
        let color = if is_error {
            theme::danger()
        } else {
            theme::good()
        };
        egui::Frame::NONE
            .fill(if is_error {
                theme::danger_bg()
            } else {
                theme::good_bg()
            })
            .stroke(Stroke::new(1.0_f32, color))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(message).size(12.5).color(color));
            });
        ui.add_space(8.0);
    }

    let max_temp = safety
        .channels
        .iter()
        .map(|c| c.temperature_c)
        .fold(None, |acc: Option<f32>, t| {
            Some(acc.map_or(t, |a| a.max(t)))
        });
    let points_for_plot = app.curve_points.clone();

    ui.columns(2, |cols| {
        // 左：曲线预览
        let left = &mut cols[0];
        theme::card_frame().show(left, |ui| {
            ui.set_min_width(ui.available_width());
            let eval_now = max_temp.map(|t| evaluate_curve(&points_for_plot, t));
            ui.horizontal(|ui| {
                ui.label(RichText::new(t(lang, "曲线预览", "Curve preview")).size(14.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let (Some(temp), Some(eval)) = (max_temp, eval_now) {
                        ui.label(
                            RichText::new(format!(
                                "{temp:.0}°C → {}% → {} {:.0}%",
                                eval,
                                t(lang, "实际目标", "applied target"),
                                safety.targets.first().copied().unwrap_or(eval).max(safety.floor_percent)
                            ))
                            .size(11.5)
                            .color(theme::accent()),
                        );
                    } else {
                        ui.label(RichText::new(t(lang, "暂无实时温度", "no live temperature")).size(11.5).color(theme::muted()));
                    }
                });
            });
            ui.add_space(4.0);
            let mut samples: Vec<[f64; 2]> = Vec::new();
            let mut x = 20.0f32;
            while x <= 95.0 {
                samples.push([f64::from(x), f64::from(evaluate_curve(&points_for_plot, x))]);
                x += 1.0;
            }
            let nodes: Vec<[f64; 2]> = points_for_plot
                .iter()
                .map(|p| [f64::from(p.temperature_c), f64::from(p.percent)])
                .collect();
            let plot = Plot::new("fc_curve_editor_plot")
                .height(340.0)
                .legend(Legend::default().position(egui_plot::Corner::LeftTop))
                .allow_drag(false)
                .allow_zoom(false)
                .allow_scroll(false)
                .allow_boxed_zoom(false)
                .include_x(20.0)
                .include_x(95.0)
                .include_y(0.0)
                .include_y(100.0)
                .show_axes([true, true])
                .show_grid([true, true])
                .x_axis_label(t(lang, "温度 °C", "temperature °C"))
                .y_axis_label(t(lang, "风扇转速 %", "fan duty %"));
            plot.show(ui, |plot_ui| {
                plot_ui.line(
                    Line::new(PlotPoints::from(samples))
                        .name(t(lang, "曲线", "curve"))
                        .color(theme::accent())
                        .width(2.5_f32),
                );
                plot_ui.points(
                    Points::new(PlotPoints::from(nodes.clone()))
                        .name(t(lang, "节点", "nodes"))
                        .color(theme::warn())
                        .radius(5.5_f32),
                );
                if let Some(temp) = max_temp {
                    let x = f64::from(temp);
                    plot_ui.line(
                        Line::new(PlotPoints::from(vec![[x, 0.0], [x, 100.0]]))
                            .name(t(lang, "当前最高温", "current max"))
                            .color(theme::faint())
                            .width(1.0_f32),
                    );
                    plot_ui.points(
                        Points::new(PlotPoints::from(vec![[
                            x,
                            f64::from(evaluate_curve(&points_for_plot, temp)),
                        ]]))
                        .name(t(lang, "当前求值", "current value"))
                        .color(theme::danger())
                        .radius(6.0_f32),
                    );
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{} {} → {} {}",
                    t(lang, "安全下限", "safety floor"),
                    safety.floor_percent,
                    t(lang, "当前模式", "mode"),
                    super::phase_label(lang, snap).0
                ))
                .size(11.5)
                .color(theme::muted()),
            );
        });

        // 右：节点编辑
        let right = &mut cols[1];
        theme::card_frame().show(right, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(t(lang, "节点编辑", "Edit points")).size(14.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(format!("{}/{}", app.curve_points.len(), MAX_POINTS)).size(11.5).color(theme::muted()));
                });
            });
            ui.add_space(4.0);
            let mut changed = false;
            let mut remove: Option<usize> = None;
            let len = app.curve_points.len();
            egui::Grid::new("fc_curve_points_grid")
                .num_columns(4)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    theme::small_label(ui, "#");
                    theme::small_label(ui, t(lang, "温度 °C", "temp °C"));
                    theme::small_label(ui, t(lang, "转速 %", "duty %"));
                    theme::small_label(ui, "");
                    ui.end_row();
                    for (i, point) in app.curve_points.iter_mut().enumerate() {
                        ui.label(RichText::new(format!("{:02}", i + 1)).size(11.5).color(theme::faint()).monospace());
                        let r1 = ui.add(
                            egui::DragValue::new(&mut point.temperature_c)
                                .speed(0.5)
                                .range(20.0..=95.0)
                                .suffix(" °C"),
                        );
                        let r2 = ui.add(
                            egui::DragValue::new(&mut point.percent)
                                .speed(1.0)
                                .range(0.0..=100.0)
                                .suffix(" %"),
                        );
                        if r1.changed() || r2.changed() {
                            changed = true;
                        }
                        let remove_enabled = len > 2;
                        if ui
                            .add_enabled(
                                remove_enabled,
                                egui::Button::new(RichText::new("×").size(16.0))
                                    .fill(egui::Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                            )
                            .on_hover_text(t(lang, "删除节点", "Remove point"))
                            .clicked()
                        {
                            remove = Some(i);
                        }
                        ui.end_row();
                    }
                });
            if let Some(i) = remove {
                if app.curve_points.len() > 2 {
                    app.curve_points.remove(i);
                    changed = true;
                }
            }
            if changed {
                if let Ok(sorted) = normalize_curve(&app.curve_points) {
                    app.curve_points = sorted;
                }
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        app.curve_points.len() < MAX_POINTS,
                        egui::Button::new(t(lang, "＋ 添加节点", "＋ Add point")),
                    )
                    .clicked()
                {
                    // 在最大温度间隙中插入一个中点，保持曲线平滑。
                    if let Some(win) = app
                        .curve_points
                        .windows(2)
                        .max_by(|a, b| {
                            (a[1].temperature_c - a[0].temperature_c)
                                .partial_cmp(&(b[1].temperature_c - b[0].temperature_c))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .map(|w| (w[0], w[1]))
                    {
                        app.curve_points.push(CurvePoint {
                            temperature_c: (win.0.temperature_c + win.1.temperature_c) / 2.0,
                            percent: (win.0.percent + win.1.percent) / 2.0,
                        });
                        if let Ok(sorted) = normalize_curve(&app.curve_points) {
                            app.curve_points = sorted;
                        }
                    }
                }
                if ui.button(t(lang, "恢复默认", "Reset default")).clicked() {
                    app.curve_points = default_curve();
                    app.curve_message = Some((
                        t(lang, "已恢复默认曲线（尚未应用）", "Default curve restored (not applied yet)").to_string(),
                        false,
                    ));
                }
            });
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(
                    RichText::new(t(
                        lang,
                        "提示：温度必须严格递增；拖动数值改变节点，节点会自动排序。",
                        "Tip: temperatures must be strictly increasing; edited points are normalized automatically.",
                    ))
                    .size(11.0)
                    .color(theme::faint()),
                )
                .wrap(),
            );
        });
    });

    ui.add_space(12.0);
    theme::inset_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let save_only = ui
                .add(theme::action_button(t(lang, "仅保存曲线", "Save curve only"), false))
                .on_hover_text(t(
                    lang,
                    "保存到设置；如果当前已在曲线模式，下一次轮询会按新曲线调整",
                    "Persist to settings; when curve mode is active the next tick applies it",
                ));
            if save_only.clicked() {
                match normalize_curve(&app.curve_points) {
                    Ok(points) => {
                        app.curve_points = points.clone();
                        app.settings.curve = points.clone();
                        match app.settings_store.save(&app.settings) {
                            Ok(()) => {
                                app.worker.send(Command::SetCurve(points));
                                app.curve_message = Some((
                                    t(lang, "曲线已保存", "Curve saved").to_string(),
                                    false,
                                ));
                            }
                            Err(err) => {
                                app.curve_message = Some((format!("{}：{err}", t(lang, "保存失败", "Save failed")), true));
                            }
                        }
                    }
                    Err(err) => {
                        app.curve_message = Some((format!("{}：{err}", t(lang, "曲线无效", "Invalid curve")), true));
                    }
                }
            }

            let apply_enabled = safety.can_curve;
            let apply_label = if safety.phase == crate::safety::Phase::Curve {
                t(lang, "更新并应用曲线", "Update & apply curve")
            } else {
                t(lang, "启用温度曲线", "Enable fan curve")
            };
            if ui
                .add_enabled(apply_enabled, theme::action_button(apply_label, true))
                .on_disabled_hover_text(t(
                    lang,
                    "当前不可启用：需要写入门禁通过、遥测正常且不处于故障回退",
                    "Unavailable: requires an eligible write gate, healthy telemetry, and no fault fallback",
                ))
                .clicked()
            {
                match normalize_curve(&app.curve_points) {
                    Ok(points) => {
                        app.curve_points = points.clone();
                        app.settings.curve = points.clone();
                        if let Err(err) = app.settings_store.save(&app.settings) {
                            app.curve_message = Some((format!("{}：{err}", t(lang, "保存失败", "Save failed")), true));
                        } else {
                            app.worker.send(Command::EnableCurve(points));
                            app.curve_message = Some((
                                t(lang, "已提交曲线控制请求，结果将显示在监控页状态行", "Curve request sent; the result will appear on the monitor page").to_string(),
                                false,
                            ));
                        }
                    }
                    Err(err) => {
                        app.curve_message = Some((format!("{}：{err}", t(lang, "曲线无效", "Invalid curve")), true));
                    }
                }
            }

            if !safety.can_curve {
                ui.label(
                    RichText::new(t(
                        lang,
                        "当前不可启用曲线控制：请查看监控页的安全状态。",
                        "Curve control is currently unavailable; see the safety status on the monitor page.",
                    ))
                    .size(12.0)
                    .color(theme::warn()),
                );
            }
        });
    });
}
