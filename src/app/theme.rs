//! 视觉主题：默认亮色（白天）主题，可在设置中切换深色主题。
//!
//! 两套调色板共享同一组语义色访问器（bg/card/text/accent/...），所有界面
//! 组件只使用访问器，切换主题时即时生效并持久化到设置。

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle, Vec2,
};

use crate::settings::ThemeMode;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub card_hi: Color32,
    pub border: Color32,
    pub border_soft: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub accent_dark: Color32,
    pub warn: Color32,
    pub danger: Color32,
    pub good: Color32,
    pub nav_selected_bg: Color32,
    pub control_bg: Color32,
    pub danger_bg: Color32,
    pub good_bg: Color32,
    pub warn_bg: Color32,
    pub toggle_off: Color32,
    pub knob: Color32,
    pub plot_bg: Color32,
    pub plot_faint: Color32,
    pub extreme_bg: Color32,
    pub accent_text_on: Color32,
    pub is_dark: bool,
}

/// 深色（夜晚）主题。
const DARK: Palette = Palette {
    bg: Color32::from_rgb(7, 15, 21),
    panel: Color32::from_rgb(10, 22, 29),
    card: Color32::from_rgb(13, 30, 39),
    card_hi: Color32::from_rgb(17, 40, 51),
    border: Color32::from_rgb(27, 59, 72),
    border_soft: Color32::from_rgb(20, 44, 55),
    text: Color32::from_rgb(229, 243, 247),
    muted: Color32::from_rgb(132, 160, 172),
    faint: Color32::from_rgb(88, 114, 126),
    accent: Color32::from_rgb(55, 214, 235),
    accent_dark: Color32::from_rgb(17, 92, 109),
    warn: Color32::from_rgb(247, 181, 75),
    danger: Color32::from_rgb(255, 108, 108),
    good: Color32::from_rgb(74, 216, 160),
    nav_selected_bg: Color32::from_rgb(15, 52, 63),
    control_bg: Color32::from_rgb(9, 23, 30),
    danger_bg: Color32::from_rgb(44, 22, 24),
    good_bg: Color32::from_rgb(14, 42, 36),
    warn_bg: Color32::from_rgb(52, 38, 18),
    toggle_off: Color32::from_rgb(33, 58, 68),
    knob: Color32::from_rgb(246, 252, 253),
    plot_bg: Color32::from_rgb(7, 18, 24),
    plot_faint: Color32::from_rgb(14, 34, 43),
    extreme_bg: Color32::from_rgb(5, 12, 16),
    accent_text_on: Color32::from_rgb(7, 15, 21),
    is_dark: true,
};

/// 亮色（白天）主题：浅蓝灰底、白色卡片、深青强调色、暖琥珀警示。
const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(240, 245, 248),
    panel: Color32::from_rgb(255, 255, 255),
    card: Color32::from_rgb(255, 255, 255),
    card_hi: Color32::from_rgb(244, 250, 252),
    border: Color32::from_rgb(200, 217, 226),
    border_soft: Color32::from_rgb(222, 234, 240),
    text: Color32::from_rgb(16, 38, 48),
    muted: Color32::from_rgb(78, 104, 116),
    faint: Color32::from_rgb(118, 142, 153),
    accent: Color32::from_rgb(4, 137, 160),
    accent_dark: Color32::from_rgb(2, 102, 121),
    warn: Color32::from_rgb(176, 104, 6),
    danger: Color32::from_rgb(196, 54, 54),
    good: Color32::from_rgb(18, 130, 86),
    nav_selected_bg: Color32::from_rgb(222, 244, 248),
    control_bg: Color32::from_rgb(240, 247, 250),
    danger_bg: Color32::from_rgb(253, 237, 237),
    good_bg: Color32::from_rgb(231, 247, 241),
    warn_bg: Color32::from_rgb(255, 246, 224),
    toggle_off: Color32::from_rgb(188, 207, 217),
    knob: Color32::from_rgb(255, 255, 255),
    plot_bg: Color32::from_rgb(250, 253, 255),
    plot_faint: Color32::from_rgb(230, 239, 244),
    extreme_bg: Color32::from_rgb(246, 250, 252),
    accent_text_on: Color32::from_rgb(255, 255, 255),
    is_dark: false,
};

thread_local! {
    static ACTIVE: std::cell::Cell<Palette> = const { std::cell::Cell::new(LIGHT) };
}

pub fn set_mode(mode: ThemeMode) {
    ACTIVE.with(|cell| {
        cell.set(match mode {
            ThemeMode::Dark => DARK,
            ThemeMode::Light => LIGHT,
        })
    });
}

pub fn palette() -> Palette {
    ACTIVE.with(|cell| cell.get())
}

pub fn is_dark() -> bool {
    palette().is_dark
}
pub fn bg() -> Color32 {
    palette().bg
}
pub fn panel() -> Color32 {
    palette().panel
}
pub fn card() -> Color32 {
    palette().card
}
pub fn card_hi() -> Color32 {
    palette().card_hi
}
pub fn border() -> Color32 {
    palette().border
}
pub fn border_soft() -> Color32 {
    palette().border_soft
}
pub fn text() -> Color32 {
    palette().text
}
pub fn muted() -> Color32 {
    palette().muted
}
pub fn faint() -> Color32 {
    palette().faint
}
pub fn accent() -> Color32 {
    palette().accent
}
pub fn accent_dark() -> Color32 {
    palette().accent_dark
}
pub fn warn() -> Color32 {
    palette().warn
}
pub fn danger() -> Color32 {
    palette().danger
}
pub fn good() -> Color32 {
    palette().good
}
pub fn nav_selected_bg() -> Color32 {
    palette().nav_selected_bg
}
pub fn control_bg() -> Color32 {
    palette().control_bg
}
pub fn danger_bg() -> Color32 {
    palette().danger_bg
}
pub fn good_bg() -> Color32 {
    palette().good_bg
}
pub fn warn_bg() -> Color32 {
    palette().warn_bg
}
pub fn toggle_off() -> Color32 {
    palette().toggle_off
}
pub fn knob() -> Color32 {
    palette().knob
}
pub fn plot_bg() -> Color32 {
    palette().plot_bg
}
pub fn plot_faint() -> Color32 {
    palette().plot_faint
}
pub fn accent_text_on() -> Color32 {
    palette().accent_text_on
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    // 优先使用系统自带中文字体；字体文件只从 Windows 字体目录读取，不打包进程序。
    const CANDIDATES: [&str; 6] = [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyh.ttf",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\Deng.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
        r"C:\Windows\Fonts\segoeui.ttf",
    ];
    for path in CANDIDATES {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk".to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
                family.push("cjk".to_owned());
            }
            if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
                family.push("cjk".to_owned());
            }
            break;
        }
    }
    ctx.set_fonts(fonts);
}

/// 首次启动：安装字体 + 应用指定主题（默认亮色）。
pub fn install(ctx: &egui::Context, mode: ThemeMode) {
    install_fonts(ctx);
    apply(ctx, mode);
}

/// 应用主题视觉效果（不重装字体），可在运行中切换。
pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
    set_mode(mode);
    let p = palette();
    ctx.set_theme(if p.is_dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    let mut v = if p.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.override_text_color = Some(p.text);
    v.panel_fill = p.bg;
    v.window_fill = p.panel;
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.extreme_bg_color = p.extreme_bg;
    v.faint_bg_color = p.plot_faint;
    v.selection.bg_fill = if p.is_dark {
        Color32::from_rgb(16, 78, 95)
    } else {
        Color32::from_rgb(196, 235, 241)
    };
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);
    v.hyperlink_color = p.accent;
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);

    v.widgets.noninteractive.bg_fill = p.panel;
    v.widgets.noninteractive.weak_bg_fill = p.panel;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_soft);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    v.widgets.inactive.bg_fill = p.control_bg;
    v.widgets.inactive.weak_bg_fill = p.control_bg;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.inactive.corner_radius = CornerRadius::same(9);

    v.widgets.hovered.bg_fill = p.nav_selected_bg;
    v.widgets.hovered.weak_bg_fill = p.nav_selected_bg;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_dark);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.hovered.corner_radius = CornerRadius::same(9);

    // 注意：egui 的 `RichText::strong()` 使用 widgets.active.fg_stroke 作为强文本颜色，
    // 因此 active 的前景必须是普通正文色；强调填充按钮（如主按钮）显式设置自身文字颜色。
    v.widgets.active.bg_fill = p.nav_selected_bg;
    v.widgets.active.weak_bg_fill = p.nav_selected_bg;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.active.corner_radius = CornerRadius::same(9);

    v.widgets.open.bg_fill = p.nav_selected_bg;
    // eframe 会根据系统主题切换 egui 的当前主题；把自定义调色板同时写入
    // Light 与 Dark 两个槽位，确保无论系统处于哪种模式，界面都只跟随应用设置。
    ctx.set_visuals_of(egui::Theme::Light, v.clone());
    ctx.set_visuals_of(egui::Theme::Dark, v);

    ctx.style_mut(|style| {
        style.spacing.item_spacing = Vec2::new(10.0, 9.0);
        style.spacing.button_padding = Vec2::new(14.0, 8.0);
        style.spacing.interact_size.y = 32.0;
        style.spacing.slider_width = 220.0;
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating = true;
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(22.0, FontFamily::Proportional),
        );
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(14.5, FontFamily::Proportional));
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        );
    });
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(card())
        .stroke(Stroke::new(1.0_f32, border_soft()))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(18))
}

pub fn inset_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(control_bg())
        .stroke(Stroke::new(1.0_f32, border_soft()))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
}

/// 自绘滑动开关；返回是否改变。
pub fn toggle(ui: &mut egui::Ui, value: &mut bool) -> bool {
    let desired = egui::vec2(46.0, 26.0);
    let (rect, mut response) = ui.allocate_exact_size(desired, egui::Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool_with_time(response.id, *value, 0.10);
        let bg = lerp_color(toggle_off(), accent(), t);
        ui.painter().rect_filled(rect, CornerRadius::same(13), bg);
        let knob_x = egui::lerp((rect.left() + 13.0)..=(rect.right() - 13.0), t);
        ui.painter()
            .circle_filled(egui::pos2(knob_x, rect.center().y), 9.0, knob());
        if response.hovered() {
            ui.painter().circle_stroke(
                egui::pos2(knob_x, rect.center().y),
                11.0,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(128, 150, 160, 90)),
            );
        }
    }
    response.changed()
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn temp_color(temp: f32) -> Color32 {
    let p = palette();
    if temp >= 85.0 {
        p.danger
    } else if temp >= 75.0 {
        p.warn
    } else if temp >= 65.0 {
        if p.is_dark {
            Color32::from_rgb(241, 200, 118)
        } else {
            Color32::from_rgb(155, 106, 6)
        }
    } else {
        p.accent
    }
}

pub fn small_label(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        egui::RichText::new(text)
            .size(11.5)
            .color(muted())
            .extra_letter_spacing(0.4),
    );
}

pub fn pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        FontId::new(12.0, FontFamily::Proportional),
        color,
    );
    let size = galley.size() + Vec2::new(18.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(11),
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 26),
    );
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(11),
        Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 90),
        ),
        egui::StrokeKind::Inside,
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
}

/// 统一的按钮构造：`primary` 使用强调色；文字颜色按主题自动选择以保证对比度。
pub fn action_button(label: &str, primary: bool) -> egui::Button<'static> {
    let text_color = if primary { accent_text_on() } else { text() };
    let mut button = egui::Button::new(
        egui::RichText::new(label.to_string())
            .size(14.0)
            .strong()
            .color(text_color),
    );
    if primary {
        button = button.fill(accent()).stroke(Stroke::NONE);
    }
    button
        .min_size(Vec2::new(118.0, 34.0))
        .corner_radius(CornerRadius::same(10))
}
