//! 监控仪表盘：CPU/GPU 温度、内存、每路风扇卡片与独立滑块、模式控制。

use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, FontId, Layout, RichText, Sense, Stroke,
};

use super::i18n::t;
use super::{channel_label, theme, App};
use crate::fan_model::{ChannelFanModel, RpmBasis};
use crate::safety::{Owner, Phase};
use crate::worker::{Command, RuntimeSnapshot};

/// 返回 (滑动范围, 是否可编辑)。egui 的 `Slider` 在 min==max（如 100..=100）时
/// 会把值映射到轨道中点；因此安全下限为 100% 时使用完整范围并禁用滑动，保证
/// 100% 手柄仍绘在最右端。
pub(super) fn slider_spec(floor: u8, manual_enabled: bool) -> (std::ops::RangeInclusive<u8>, bool) {
    let floor = floor.clamp(1, 100);
    if floor >= 100 {
        (0..=100, false)
    } else {
        (floor..=100, manual_enabled)
    }
}

fn format_rpm(rpm: u32) -> String {
    let digits = rpm.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    grouped
}

/// 滑块只有释放/非拖动变化才提交目标；拖动中的 `changed` 仅更新本地预览。
/// 关键：鼠标释放帧通常 `changed == false` 但 `drag_stopped == true`，必须提交。
pub(super) fn slider_commit_due(changed: bool, dragged: bool, drag_stopped: bool) -> bool {
    drag_stopped || (changed && !dragged)
}

pub(super) fn format_slider_target(model: &ChannelFanModel, duty: u8) -> String {
    let duty = duty.min(100);
    match model.prediction_at(duty) {
        Some(prediction) => {
            format!("{duty}% → ≈{} RPM", format_rpm(prediction.rpm))
        }
        None => format!("{duty}%"),
    }
}

pub(super) fn parse_slider_target(text: &str) -> Option<f64> {
    text.split('%')
        .next()?
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

fn basis_label(lang: crate::settings::Language, basis: RpmBasis) -> &'static str {
    match basis {
        RpmBasis::Measured => t(lang, "实测稳态点", "measured steady"),
        RpmBasis::Interpolated => t(lang, "插值估算", "interpolated"),
        RpmBasis::Extrapolated => t(lang, "外推估算", "extrapolated"),
        RpmBasis::Proportional => t(lang, "粗估", "rough estimate"),
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui, snap: &RuntimeSnapshot) {
    let lang = app.language;
    ui.add_space(2.0);
    hero_row(ui, lang, snap);
    ui.add_space(12.0);
    control_bar(app, ui, snap);
    ui.add_space(10.0);
    if snap.safety.protection_latched || snap.safety.phase == Phase::Fault {
        warning_banner(ui, lang, snap);
        ui.add_space(10.0);
    }
    if snap.safety.channels.is_empty() {
        read_only_card(ui, lang, snap);
    } else {
        fan_cards(app, ui, snap);
    }
    // 关闭实时趋势后整个区域都不创建：既不绘制图表，也不读取/克隆历史样本。
    // worker 同时停止追加样本并释放历史容量（见 Command::SetTrendsEnabled）。
    if app.settings.show_trends {
        ui.add_space(14.0);
        super::charts::show(app, ui, snap);
    }
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn hero_row(ui: &mut egui::Ui, lang: crate::settings::Language, snap: &RuntimeSnapshot) {
    ui.columns(3, |cols| {
        temp_card(
            &mut cols[0],
            lang,
            t(lang, "CPU 温度", "CPU temperature"),
            snap.cpu_temp_c(),
            &snap.identity.cpu_name,
            if !snap.safety.channels.is_empty() {
                t(
                    lang,
                    "来源：Clevo 通道 1（EC · 1°C · 0.5s）",
                    "Source: Clevo channel 1 (EC · 1°C · 0.5s)",
                )
            } else {
                t(
                    lang,
                    "来源：通用 Windows 热区（0.5s）",
                    "Source: generic Windows thermal zone (0.5s)",
                )
            },
        );
        temp_card(
            &mut cols[1],
            lang,
            t(lang, "GPU 温度", "GPU temperature"),
            snap.gpu_temp_c(),
            snap.gpu_name.as_deref().unwrap_or(t(
                lang,
                "未检测到 NVIDIA GPU",
                "No NVIDIA GPU detected",
            )),
            if snap.safety.channels.len() >= 2 {
                t(
                    lang,
                    "来源：Clevo 通道 2（EC · 1°C · 0.5s）",
                    "Source: Clevo channel 2 (EC · 1°C · 0.5s)",
                )
            } else {
                t(
                    lang,
                    "来源：NVIDIA NVML（只读 · 0.5s）",
                    "Source: NVIDIA NVML (read-only · 0.5s)",
                )
            },
        );
        memory_card(&mut cols[2], lang, snap);
    });
}

fn temp_card(
    ui: &mut egui::Ui,
    lang: crate::settings::Language,
    title: &str,
    value: Option<f32>,
    detail: &str,
    source: &str,
) {
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.set_min_height(74.0);
        theme::small_label(ui, title);
        let color = value.map(theme::temp_color).unwrap_or(theme::muted());
        ui.label(
            RichText::new(super::format_signed_temp(value, lang))
                .size(34.0)
                .strong()
                .color(color),
        );
        ui.label(
            RichText::new(format!("{source} · {}", truncate(detail, 44)))
                .size(11.0)
                .color(theme::faint()),
        );
    });
}

fn memory_card(ui: &mut egui::Ui, lang: crate::settings::Language, snap: &RuntimeSnapshot) {
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.set_min_height(74.0);
        theme::small_label(ui, t(lang, "系统内存", "System memory"));
        match snap.memory {
            Some((used, total)) if total > 0 => {
                let frac = used as f32 / total as f32;
                ui.label(
                    RichText::new(format!(
                        "{:.1} / {:.1} GiB",
                        used as f64 / 1_073_741_824.0,
                        total as f64 / 1_073_741_824.0
                    ))
                    .size(26.0)
                    .strong()
                    .color(theme::text()),
                );
                let width = ui.available_width().max(80.0);
                let (rect, _) = ui.allocate_exact_size(vec2(width, 12.0), Sense::hover());
                let radius = egui::CornerRadius::same(6);
                ui.painter().rect_filled(rect, radius, theme::border_soft());
                let mut filled = rect;
                filled.set_width((rect.width() * frac.clamp(0.0, 1.0)).max(0.0));
                if filled.width() > 0.5 {
                    ui.painter().rect_filled(filled, radius, theme::accent());
                }
                ui.label(
                    RichText::new(format!("{:.0}% {}", frac * 100.0, t(lang, "已用", "used")))
                        .size(11.0)
                        .color(theme::faint()),
                );
            }
            _ => {
                ui.label(
                    RichText::new("--")
                        .size(34.0)
                        .strong()
                        .color(theme::muted()),
                );
                ui.label(
                    RichText::new(t(lang, "内存状态不可用", "Memory status unavailable"))
                        .size(11.0)
                        .color(theme::faint()),
                );
            }
        }
    });
}

fn mode_button(ui: &mut egui::Ui, text: &str, selected: bool, enabled: bool) -> egui::Response {
    let button = egui::Button::new(RichText::new(text).size(13.0).strong().color(if selected {
        theme::accent_text_on()
    } else {
        theme::text()
    }))
    .fill(if selected {
        theme::accent()
    } else {
        theme::control_bg()
    })
    .stroke(Stroke::new(
        1.0_f32,
        if selected {
            theme::accent()
        } else {
            theme::border()
        },
    ))
    .corner_radius(egui::CornerRadius::same(9))
    .min_size(vec2(98.0, 30.0));
    ui.add_enabled(enabled, button)
}

fn control_bar(app: &mut App, ui: &mut egui::Ui, snap: &RuntimeSnapshot) {
    let lang = app.language;
    let safety = &snap.safety;
    let mut action: Option<Command> = None;

    theme::inset_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(t(lang, "控制模式", "Control mode"))
                    .size(12.5)
                    .color(theme::muted()),
            );
            ui.add_space(4.0);

            let auto_selected = safety.phase == Phase::Auto
                || (safety.phase == Phase::Protect && safety.owner != Owner::Software);
            let auto_enabled = auto_selected || safety.can_return_auto;
            if mode_button(
                ui,
                t(lang, "硬件自动", "Firmware auto"),
                auto_selected,
                auto_enabled,
            )
            .clicked()
                && safety.can_return_auto
                && !auto_selected
            {
                action = Some(Command::ReturnAuto);
            }

            let manual_selected = safety.phase == Phase::Manual;
            let manual_enabled = manual_selected || safety.can_takeover;
            if mode_button(
                ui,
                t(lang, "手动控制", "Manual"),
                manual_selected,
                manual_enabled,
            )
            .clicked()
                && !manual_selected
            {
                let floor = safety.floor_percent.max(1);
                let targets: Vec<u8> = app.manual_targets.iter().map(|v| (*v).max(floor)).collect();
                action = Some(Command::Takeover(targets));
            }

            // 温度曲线统一由顶部导航进入；控制条不再放同名“激活/打开”二义按钮。
            if safety.phase == Phase::Curve {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(t(
                        lang,
                        "当前：温度曲线（在顶部“温度曲线”页调整）",
                        "Active: Fan curve (edit on the Fan curve page above)",
                    ))
                    .size(11.5)
                    .color(theme::muted()),
                );
            }

            if safety.can_recover {
                ui.add_space(6.0);
                if ui
                    .add(theme::action_button(
                        t(lang, "重试恢复固件自动", "Retry auto restore"),
                        false,
                    ))
                    .clicked()
                {
                    action = Some(Command::Recover);
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} {:.0}%",
                        t(lang, "安全下限", "Safety floor"),
                        safety.floor_percent
                    ))
                    .size(11.5)
                    .color(theme::muted()),
                );
            });
        });
        ui.add_space(4.0);

        let error_text = snap.action_error.clone().or_else(|| {
            if safety.error.is_empty() {
                None
            } else {
                Some(safety.error.clone())
            }
        });
        let (text, color) = if let Some(err) = error_text {
            (err, theme::danger())
        } else if !safety.notice.is_empty() {
            (safety.notice.clone(), theme::muted())
        } else {
            (
                t(lang, "等待控制状态…", "Waiting for control state…").to_string(),
                theme::faint(),
            )
        };
        ui.add(
            egui::Label::new(RichText::new(text).size(12.0).color(color))
                .wrap()
                .selectable(false),
        );
    });

    if let Some(command) = action {
        app.worker.send(command);
    }
}

fn warning_banner(ui: &mut egui::Ui, lang: crate::settings::Language, snap: &RuntimeSnapshot) {
    let safety = &snap.safety;
    let (title, body, color, fill) = if safety.phase == Phase::Fault {
        (
            t(
                lang,
                "故障回退：已停止写入",
                "Fault fallback: writes stopped",
            ),
            if safety.error.is_empty() {
                t(
                    lang,
                    "控制状态未确认，请重试恢复固件自动或退出恢复。",
                    "Control is unconfirmed. Retry restoring firmware auto or exit to recover.",
                )
                .to_string()
            } else {
                safety.error.clone()
            },
            theme::danger(),
            theme::danger_bg(),
        )
    } else {
        // 高温保护只作提示：不阻止进入 Manual/Curve，也不强制把用户目标改成 100%。
        (
            t(lang, "高温保护提示：最高通道温度达到 85°C", "High-temperature notice: a channel reached 85°C"),
            t(
                lang,
                "温度降到 80°C 或以下后提示解除。请降低负载并检查散热。此提示不会阻止切换“手动控制”或“温度曲线”；调速仍受温度档位安全下限与读回校验约束。",
                "This notice clears at 80°C or below. Reduce load and check cooling. It does not block Manual or Fan curve control; safety floors and read-back checks still apply.",
            )
            .to_string(),
            theme::warn(),
            theme::warn_bg(),
        )
    };
    theme::inset_frame()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, color))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(title).size(14.0).strong().color(color));
            ui.add(
                egui::Label::new(RichText::new(body).size(12.0).color(theme::text()))
                    .wrap()
                    .selectable(false),
            );
        });
}

fn read_only_card(ui: &mut egui::Ui, lang: crate::settings::Language, snap: &RuntimeSnapshot) {
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(t(
                lang,
                "未检测到可安全控制的风扇适配器",
                "No safely controllable fan adapter detected",
            ))
            .size(19.0)
            .strong(),
        );
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                RichText::new(t(
                    lang,
                    "当前以只读监控运行：只显示可获得的真实温度读数，绝不会写入未知的硬件接口。",
                    "Running read-only: only available real temperature readings are shown; unknown hardware interfaces are never written.",
                ))
                .size(13.0)
                .color(theme::muted()),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        let detail = snap
            .unavailable_reason
            .clone()
            .unwrap_or_else(|| snap.identity.write_block_reason.clone());
        if !detail.is_empty() {
            ui.label(
                RichText::new(detail)
                    .size(12.0)
                    .color(theme::warn())
                    .family(egui::FontFamily::Monospace),
            );
        }
        if let Some(gpu) = &snap.gpu_name {
            ui.label(
                RichText::new(format!(
                    "{}: {}",
                    t(lang, "已检测到 GPU", "Detected GPU"),
                    gpu
                ))
                .size(12.0)
                .color(theme::muted()),
            );
        }
    });
}

fn fan_cards(app: &mut App, ui: &mut egui::Ui, snap: &RuntimeSnapshot) {
    let n = snap.safety.channels.len();
    let mut index = 0usize;
    // 每行最多两张卡；用等宽 columns 避免 wrapping 导致的垂直错位。
    while index < n {
        let count = (n - index).min(2);
        let row_start = index;
        ui.columns(count, |cols| {
            for (j, col) in cols.iter_mut().enumerate() {
                let card_w = col.available_width();
                fan_card(app, col, snap, row_start + j, card_w);
            }
        });
        index += count;
        if index < n {
            ui.add_space(10.0);
        }
    }
}

fn fan_card(app: &mut App, ui: &mut egui::Ui, snap: &RuntimeSnapshot, index: usize, card_w: f32) {
    let lang = app.language;
    let safety = &snap.safety;
    let Some(channel) = safety.channels.get(index) else {
        return;
    };
    let phase = safety.phase;
    let floor = safety.floor_percent.max(1);
    let manual_enabled = phase == Phase::Manual && safety.can_adjust;
    // 防止 Slider 范围退化为 floor..=100 且 floor==100（单点范围会让手柄画在轨道中点）。
    let (slider_range, slider_editable) = slider_spec(floor, manual_enabled);
    let fan_model = snap.fan_model.channel(index);
    let max_rpm = fan_model.and_then(|m| m.max_rpm);
    let actual_percent = fan_model.and_then(|m| m.speed_percent(channel.rpm));
    let slider_model = fan_model.cloned().unwrap_or_default();

    theme::card_frame().show(ui, |ui| {
        ui.set_min_width((card_w - 36.0).max(120.0));
        ui.set_min_height(172.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    theme::small_label(ui, format!("{} {}", t(lang, "通道", "Channel"), index + 1));
                    if !channel.valid {
                        theme::pill(ui, t(lang, "旧读数", "stale"), theme::warn());
                    }
                });
                ui.label(
                    RichText::new(channel_label(lang, index))
                        .size(19.0)
                        .strong()
                        .color(theme::text()),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!("{:.0}°C", channel.temperature_c))
                        .size(30.0)
                        .strong()
                        .color(theme::temp_color(channel.temperature_c)),
                );
                theme::small_label(ui, t(lang, "通道温度", "Channel temperature"));
            });
            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(102.0, 102.0), Sense::hover());
                let color = match phase {
                    Phase::Fault => theme::muted(),
                    Phase::Protect => theme::danger(),
                    _ => theme::accent(),
                };
                draw_gauge(
                    ui.painter(),
                    rect,
                    actual_percent.map(|percent| percent / 100.0),
                    channel.rpm,
                    color,
                    lang,
                );
            });
        });

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format_rpm(channel.rpm))
                    .size(25.0)
                    .strong()
                    .color(theme::text()),
            );
            ui.label(RichText::new("RPM").size(12.0).color(theme::muted()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} {:.0}%",
                        t(lang, "实际占空比", "Duty"),
                        channel.duty_percent
                    ))
                    .size(12.0)
                    .color(theme::muted()),
                );
            });
        });

        let (rpm_ratio_text, rpm_ratio_color) = match (actual_percent, max_rpm) {
            (Some(percent), Some(baseline)) => (
                format!(
                    "{} {:.1}% · {} {} RPM",
                    t(lang, "实测占最高", "Measured of max"),
                    percent.clamp(0.0, 100.0),
                    t(lang, "基线", "baseline"),
                    format_rpm(baseline)
                ),
                theme::accent(),
            ),
            _ => (
                t(
                    lang,
                    "最高转速基线待校准：手动设为 100% 并保持约 4 秒",
                    "Max speed baseline pending: set Manual 100% for about 4 s",
                )
                .to_string(),
                theme::warn(),
            ),
        };
        ui.label(
            RichText::new(rpm_ratio_text)
                .size(11.5)
                .color(rpm_ratio_color),
        );

        ui.add_space(4.0);
        let mut value = if manual_enabled {
            app.manual_targets
                .get(index)
                .copied()
                .unwrap_or(channel.duty_percent)
        } else {
            safety
                .targets
                .get(index)
                .copied()
                .unwrap_or(channel.duty_percent)
        };
        value = value.clamp(floor, 100);

        ui.add_enabled_ui(slider_editable, |ui| {
            let response = ui.add(
                egui::Slider::new(&mut value, slider_range)
                    .integer()
                    .show_value(true)
                    .custom_formatter(move |n, _| {
                        format_slider_target(&slider_model, n.round().clamp(0.0, 100.0) as u8)
                    })
                    .custom_parser(parse_slider_target)
                    .trailing_fill(true),
            );
            let changed = response.changed();
            let commit_due =
                slider_commit_due(changed, response.dragged(), response.drag_stopped());
            if slider_editable && changed {
                if let Some(target) = app.manual_targets.get_mut(index) {
                    *target = value;
                }
            }
            if slider_editable && commit_due {
                let targets = app.manual_targets.clone();
                app.worker.send(Command::SetTargets(targets));
            }
        });

        let role = if matches!(phase, Phase::Manual | Phase::Curve) {
            t(lang, "目标", "Target")
        } else {
            t(lang, "占空比", "Duty")
        };
        let prediction_text = match fan_model.and_then(|m| m.prediction_at(value)) {
            Some(prediction) => {
                let basis = basis_label(lang, prediction.basis);
                if let Some(percent) = fan_model.and_then(|m| m.speed_percent(prediction.rpm)) {
                    format!(
                        "{} {}% → {} {} RPM · {} {:.1}%（{}）",
                        role,
                        value,
                        t(lang, "预计", "est."),
                        format_rpm(prediction.rpm),
                        t(lang, "最高", "of max"),
                        percent.clamp(0.0, 100.0),
                        basis
                    )
                } else {
                    format!(
                        "{} {}% → {} {} RPM（{}，{}）",
                        role,
                        value,
                        t(lang, "预计", "est."),
                        format_rpm(prediction.rpm),
                        basis,
                        t(lang, "最高基线待校准", "max baseline pending")
                    )
                }
            }
            None => format!(
                "{} {}% · {}",
                role,
                value,
                t(
                    lang,
                    "尚无稳态校准点；设为 100% 保持约 4 秒可学习最高基线",
                    "No stable calibration yet; hold 100% for about 4 s to learn the max baseline"
                )
            ),
        };
        ui.label(
            RichText::new(prediction_text)
                .size(12.0)
                .strong()
                .color(theme::accent()),
        );

        let hint = match phase {
            Phase::Manual if safety.protection_latched => format!(
                "{} {}% · {} · {}",
                t(
                    lang,
                    "高温提示不阻止手动调速",
                    "High-temp notice does not block manual adjustment"
                ),
                t(lang, "安全下限", "Safety floor"),
                floor,
                t(
                    lang,
                    "松开滑块后写入并读回校验",
                    "release to write and verify"
                )
            ),
            Phase::Manual => format!(
                "{} {}% · {}",
                t(lang, "安全下限", "Safety floor"),
                floor,
                t(
                    lang,
                    "松开滑块后写入并读回校验",
                    "release to write and verify"
                )
            ),
            Phase::Curve => format!(
                "{} {}% · {}",
                t(lang, "曲线目标", "Curve target"),
                safety
                    .targets
                    .get(index)
                    .copied()
                    .unwrap_or(channel.duty_percent),
                t(
                    lang,
                    "由最高通道温度计算",
                    "computed from max channel temperature"
                )
            ),
            Phase::Protect => t(
                lang,
                "高温提示：固件自动控制中；点击“手动控制”可接管调速",
                "High-temp notice: firmware auto is active; click Manual to take control",
            )
            .to_string(),
            Phase::Fault => t(
                lang,
                "故障回退：禁止写入，请先重试恢复固件自动",
                "Fault fallback: writes blocked; retry firmware auto first",
            )
            .to_string(),
            Phase::Auto => t(
                lang,
                "硬件自动控制中；切换到“手动控制”后可独立调速",
                "Firmware auto is active; switch to Manual to adjust this fan",
            )
            .to_string(),
        };
        ui.label(RichText::new(hint).size(11.0).color(theme::faint()));
    });
}

fn draw_gauge(
    painter: &egui::Painter,
    rect: egui::Rect,
    fraction: Option<f32>,
    rpm: u32,
    color: Color32,
    lang: crate::settings::Language,
) {
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.5 - 9.0;
    let start = 135f32.to_radians();
    let sweep = 270f32.to_radians();
    let steps = 64usize;
    let point_at = |frac: f32| -> egui::Pos2 {
        let angle = start + sweep * frac;
        pos2(
            center.x + angle.cos() * radius,
            center.y + angle.sin() * radius,
        )
    };
    let bg: Vec<egui::Pos2> = (0..=steps)
        .map(|i| point_at(i as f32 / steps as f32))
        .collect();
    painter.add(egui::Shape::line(
        bg,
        Stroke::new(7.0_f32, theme::border_soft()),
    ));
    if let Some(fraction) = fraction {
        let fraction = fraction.clamp(0.0, 1.0);
        let filled = (fraction * steps as f32).round() as usize;
        if filled >= 1 {
            let pts: Vec<egui::Pos2> = (0..=filled)
                .map(|i| point_at(i as f32 / steps as f32))
                .collect();
            painter.add(egui::Shape::line(pts, Stroke::new(7.0_f32, color)));
        }
    }
    let value_text = format_rpm(rpm);
    let label_text = t(lang, "RPM · 实时", "RPM · live");
    painter.text(
        center + vec2(0.0, -3.0),
        Align2::CENTER_CENTER,
        value_text,
        FontId::new(18.0, egui::FontFamily::Proportional),
        theme::text(),
    );
    painter.text(
        center + vec2(0.0, 17.0),
        Align2::CENTER_CENTER,
        label_text,
        FontId::new(9.0, egui::FontFamily::Proportional),
        theme::faint(),
    );
}
