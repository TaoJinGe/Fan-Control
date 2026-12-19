//! 设置页：开机自启动、静默启动、语言、主题、实时趋势、版本更新与硬件安全信息。

use eframe::egui::{self, Align, Layout, RichText, Stroke};

use super::i18n::t;
use super::update_ui::UpdateState;
use super::{theme, App};
use crate::fan_model::FAN_MODEL_FILE;
use crate::settings::{self, Language, ThemeMode};
use crate::update::{CheckOutcome, SignatureStatus};
use crate::worker::{Command, RuntimeSnapshot};

pub fn show(app: &mut App, ui: &mut egui::Ui, snap: &RuntimeSnapshot) {
    let lang = app.language;
    ui.label(
        RichText::new(t(lang, "设置", "Settings"))
            .size(21.0)
            .strong(),
    );
    ui.add_space(4.0);

    if let Some((message, is_error)) = app.settings_message.clone() {
        message_banner(ui, &message, is_error);
        ui.add_space(8.0);
    }

    // 1. 启动行为
    let mut auto_changed: Option<bool> = None;
    let mut silent_changed: Option<bool> = None;
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        section_title(ui, lang, "启动行为", "Startup");
        ui.add_space(4.0);
        let mut auto = app.settings.auto_start;
        if switch_row(
            ui,
            lang,
            "开机自启动",
            "Start with Windows",
            "登录 Windows 时自动启动 Fan-Control（当前用户注册表 Run 项）",
            "Launch Fan-Control when signing in to Windows (current-user Run entry)",
            &mut auto,
        ) {
            auto_changed = Some(auto);
        }
        ui.separator();
        let mut silent = app.settings.silent_start;
        if switch_row(
            ui,
            lang,
            "静默启动",
            "Silent start",
            "启动时不显示主窗口，直接进入系统托盘并继续后台监控与控制",
            "Start without showing the window; go straight to the tray and keep monitoring",
            &mut silent,
        ) {
            silent_changed = Some(silent);
        }
        ui.add_space(2.0);
        ui.label(
            RichText::new(t(
                lang,
                "两项设置彼此独立并立即持久化到 settings.json；关闭窗口会安全退出并恢复固件自动，托盘“收起”按钮可隐藏到后台。",
                "The two options are independent and persisted to settings.json immediately. Closing the window exits safely and restores firmware auto; use “Hide to tray” for background mode.",
            ))
            .size(11.5)
            .color(theme::faint()),
        );
    });
    if let Some(enabled) = auto_changed {
        app.set_auto_start(enabled);
    }
    if let Some(enabled) = silent_changed {
        app.set_silent_start(enabled);
    }
    ui.add_space(12.0);

    // 2. 语言
    let mut new_language: Option<Language> = None;
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        section_title(ui, lang, "界面语言", "Language");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for option in [Language::ZhCn, Language::EnUs] {
                let selected = app.language == option;
                let button = egui::Button::new(
                    RichText::new(option.native_name())
                        .size(13.5)
                        .color(if selected { theme::accent_text_on() } else { theme::text() })
                        .strong(),
                )
                .fill(if selected { theme::accent() } else { theme::control_bg() })
                .stroke(Stroke::new(1.0_f32, if selected { theme::accent() } else { theme::border() }))
                .corner_radius(egui::CornerRadius::same(9))
                .min_size(egui::vec2(112.0, 32.0));
                if ui.add(button).clicked() && !selected {
                    new_language = Some(option);
                }
            }
        });
        ui.label(
            RichText::new(t(
                lang,
                "安装程序选择的语言会写入首次启动界面；之后以这里保存的选择为准。",
                "The installer language is applied on first launch; afterwards the choice saved here is used.",
            ))
            .size(11.5)
            .color(theme::faint()),
        );
    });
    if let Some(language) = new_language {
        app.set_language(language);
    }
    ui.add_space(12.0);

    // 3. 外观主题（默认亮色 / 白天主题，可切换深色 / 夜晚）
    let mut new_theme: Option<ThemeMode> = None;
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        section_title(ui, lang, "外观主题", "Appearance");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for (mode, zh, en) in [
                (ThemeMode::Light, "浅色 · 白天", "Light · daytime"),
                (ThemeMode::Dark, "深色 · 夜晚", "Dark · night"),
            ] {
                let selected = app.theme_mode == mode;
                let button = egui::Button::new(
                    RichText::new(t(lang, zh, en))
                        .size(13.5)
                        .color(if selected {
                            theme::accent_text_on()
                        } else {
                            theme::text()
                        })
                        .strong(),
                )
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
                .min_size(egui::vec2(146.0, 32.0));
                if ui.add(button).clicked() && !selected {
                    new_theme = Some(mode);
                }
            }
        });
        ui.label(
            RichText::new(t(
                lang,
                "默认使用亮色（白天）主题；可随时切换为深色（夜晚）主题，选择立即生效并保存到设置。",
                "The light (daytime) theme is the default; switch between light and dark at any time — changes apply immediately and persist.",
            ))
            .size(11.5)
            .color(theme::faint()),
        );
    });
    if let Some(mode) = new_theme {
        let ctx = ui.ctx().clone();
        app.set_theme(&ctx, mode);
    }
    ui.add_space(12.0);

    // 4. 仪表盘显示：实时趋势（关闭后停止绘制和历史采样）
    let mut trends_changed: Option<bool> = None;
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        section_title(ui, lang, "仪表盘显示", "Dashboard display");
        ui.add_space(4.0);
        let mut show_trends = app.settings.show_trends;
        if switch_row(
            ui,
            lang,
            "实时趋势",
            "Live trends",
            "在监控页显示最近 120 秒温度与 RPM 曲线；关闭后不绘制趋势区域，后台也停止历史采样并释放样本，降低资源占用",
            "Show the latest 120 seconds of temperature and RPM charts on the monitor page; when off, the chart area is not drawn and background history sampling stops",
            &mut show_trends,
        ) {
            trends_changed = Some(show_trends);
        }
        ui.label(
            RichText::new(t(
                lang,
                "默认开启。关闭后监控页只保留温度、内存、控制模式与风扇滑块等核心内容；重新开启后从新的真实读数开始采样。",
                "Enabled by default. When off, the monitor keeps core readings, controls and fan sliders; re-enabling starts sampling again from fresh real readings.",
            ))
            .size(11.5)
            .color(theme::faint()),
        );
    });
    if let Some(enabled) = trends_changed {
        app.set_show_trends(enabled);
    }
    ui.add_space(12.0);

    // 5. 版本与更新
    let mut do_check = false;
    let mut do_install = false;
    let mut do_retry_install = false;
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        section_title(ui, lang, "版本与更新", "Version & updates");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let current = env!("CARGO_PKG_VERSION");
            ui.label(RichText::new(format!("{}  v{current}", t(lang, "当前版本", "Current version"))).size(14.0).color(theme::text()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if matches!(app.update.state, UpdateState::Checking) {
                    t(lang, "正在检测…", "Checking…")
                } else {
                    t(lang, "检测更新", "Check for updates")
                };
                if ui
                    .add_enabled(!app.update.is_busy(), theme::action_button(label, false))
                    .on_hover_text(t(
                        lang,
                        "从 GitHub Releases 读取最新正式版本（仅查询，不自动下载）",
                        "Read the latest stable release from GitHub Releases (query only, no automatic download)",
                    ))
                    .clicked()
                {
                    do_check = true;
                }
            });
        });
        ui.add_space(4.0);
        match &app.update.state {
            UpdateState::Idle => {
                hint(
                    ui,
                    t(
                        lang,
                        "唯一官方更新渠道：https://github.com/TaoJinGe/Fan-Control/releases 。点击“检测更新”查看最新正式版本。",
                        "Official update channel: https://github.com/TaoJinGe/Fan-Control/releases . Click “Check for updates” to query the latest stable release.",
                    ),
                );
            }
            UpdateState::Checking => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(t(lang, "正在连接 GitHub Releases…", "Contacting GitHub Releases…")).size(12.5).color(theme::muted()));
                });
            }
            UpdateState::NoRelease => {
                hint(
                    ui,
                    t(
                        lang,
                        "GitHub Releases 上还没有正式发布的版本；当前为开发版本。发布后即可在这里检测并安装更新。",
                        "No stable release has been published on GitHub Releases yet; this is a development build.",
                    ),
                );
            }
            UpdateState::UpToDate { latest } => {
                ui.label(
                    RichText::new(format!(
                        "✓ {} — {} v{latest}",
                        t(lang, "已是最新版本", "You are up to date"),
                        t(lang, "最新正式版本", "latest stable")
                    ))
                    .size(13.0)
                    .color(theme::good()),
                );
            }
            UpdateState::Available(outcome) => {
                show_release(ui, lang, outcome);
                ui.add_space(6.0);
                if outcome.installable {
                    if ui
                        .add(theme::action_button(
                            &format!(
                                "{} v{}",
                                t(lang, "安装更新", "Install update"),
                                outcome.latest.version
                            ),
                            true,
                        ))
                        .on_hover_text(t(
                            lang,
                            "点击即表示同意：下载安装程序 → 显示进度 → 校验 → 自动弹出安装向导",
                            "Clicking consents to: download installer → show progress → verify → launch installer wizard",
                        ))
                        .clicked()
                    {
                        do_install = true;
                    }
                } else {
                    hint(
                        ui,
                        t(
                            lang,
                            "该 Release 未同时提供 Fan-Control-Setup-<版本>.exe 与 SHA256SUMS.txt，无法自动安装；请查看发布说明。",
                            "This release does not include both Fan-Control-Setup-<version>.exe and SHA256SUMS.txt, so automatic installation is unavailable; see the release notes.",
                        ),
                    );
                }
            }
            UpdateState::Downloading { outcome, received, total } => {
                ui.label(
                    RichText::new(format!(
                        "{} v{} — {}",
                        t(lang, "正在下载更新", "Downloading update"),
                        outcome.latest.version,
                        t(lang, "请保持网络连接", "keep the connection open")
                    ))
                    .size(13.0)
                    .color(theme::text()),
                );
                let frac = if *total > 0 { (*received as f32 / *total as f32).clamp(0.0, 1.0) } else { 0.0 };
                ui.add(
                    egui::ProgressBar::new(frac)
                        .desired_width(420.0)
                        .fill(theme::accent_dark())
                        .show_percentage(),
                );
                ui.label(
                    RichText::new(format!(
                        "{:.2} MiB / {:.2} MiB",
                        *received as f64 / 1_048_576.0,
                        *total as f64 / 1_048_576.0
                    ))
                    .size(11.5)
                    .color(theme::muted()),
                );
            }
            UpdateState::Verifying(outcome) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        RichText::new(format!(
                            "v{} — {}",
                            outcome.latest.version,
                            t(lang, "正在校验大小、SHA-256、来源与签名状态…", "Verifying size, SHA-256, source and signature status…")
                        ))
                        .size(12.5)
                        .color(theme::muted()),
                    );
                });
            }
            UpdateState::InstallerLaunched { version, signature } => {
                ui.label(
                    RichText::new(format!(
                        "✓ {} v{version} {}",
                        t(lang, "已通过校验并启动安装向导", "verified and installer wizard launched for"),
                        ""
                    ))
                    .size(13.5)
                    .color(theme::good()),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(signature_note(lang, *signature))
                            .size(12.0)
                            .color(theme::muted()),
                    )
                    .wrap(),
                );
            }
            UpdateState::Failed { message } => {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("✕ {}：{message}", t(lang, "更新失败", "Update failed")))
                            .size(12.5)
                            .color(theme::danger()),
                    )
                    .wrap(),
                );
                hint(
                    ui,
                    t(
                        lang,
                        "下载、校验或启动失败时不会执行安装程序。可重新检测更新后再试。",
                        "The installer is never executed when download, verification or launch fails. Check again and retry.",
                    ),
                );
                if app
                    .update
                    .last_outcome
                    .as_ref()
                    .map(|o| o.available && o.installable)
                    .unwrap_or(false)
                    && ui
                        .add(theme::action_button(t(lang, "重新下载并校验", "Retry download & verify"), false))
                        .clicked()
                {
                    do_retry_install = true;
                }
            }
        }
        ui.add_space(4.0);
        hint(
            ui,
            t(
                lang,
                "可信性说明：仅接受 github.com/TaoJinGe/Fan-Control 官方 Release 的 HTTPS 资产，并与同一 Release 的 SHA256SUMS.txt 和文件大小核对；安装包若带 Authenticode 签名则必须验证通过，无签名构建会如实标注为未数字签名。下载期间显示真实进度，校验通过前不会执行任何安装程序。",
                "Trust model: only HTTPS assets from github.com/TaoJinGe/Fan-Control official releases are accepted, matched against the same release's SHA256SUMS.txt and asset size. If an installer carries an Authenticode signature it must validate; unsigned builds are disclosed as such. Real progress is shown and nothing is executed before verification passes.",
            ),
        );
    });
    if do_check {
        app.update.start_check();
        ui.ctx().request_repaint();
    }
    if do_install || do_retry_install {
        if let Some(outcome) = app.update.last_outcome.clone() {
            let dir = settings::data_dir()
                .join("updates")
                .join(format!("v{}", outcome.latest.version));
            app.update.start_install(dir);
            ui.ctx().request_repaint();
        }
    }
    ui.add_space(12.0);

    // 4. 硬件与安全信息
    let mut reset_fan_model = false;
    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        section_title(ui, lang, "硬件与安全", "Hardware & safety");
        ui.add_space(4.0);
        let id = &snap.identity;
        let safety = &snap.safety;
        info_row(ui, lang, "适配器", "Adapter", &id.adapter);
        info_row(
            ui,
            lang,
            "机型",
            "Model",
            &format!("{} · {} · BIOS {}", id.manufacturer, id.model, id.bios_version),
        );
        info_row(ui, lang, "操作系统", "OS", &id.os);
        info_row(ui, lang, "CPU", "CPU", &id.cpu_name);
        let gpu = snap
            .gpu_name
            .clone()
            .unwrap_or_else(|| t(lang, "未检测到 NVIDIA GPU", "No NVIDIA GPU detected").to_string());
        info_row(ui, lang, "GPU", "GPU", &gpu);
        if !id.dll_sha256.is_empty() {
            info_row(ui, lang, "DLL SHA-256", "DLL SHA-256", &id.dll_sha256);
        }
        ui.add_space(4.0);
        let (write_text, write_color) = if safety.write_eligible {
            (
                t(lang, "写入门禁通过：厂商 / 机型 / BIOS / DLL 哈希与导出函数匹配", "Write gate passed: vendor, model, BIOS, DLL hash and exports match").to_string(),
                theme::good(),
            )
        } else if !safety.read_only_reason.is_empty() {
            (safety.read_only_reason.clone(), theme::warn())
        } else if !id.write_block_reason.is_empty() {
            (id.write_block_reason.clone(), theme::warn())
        } else {
            (t(lang, "写入门禁未通过，只读监控", "Write gate not passed; read-only monitoring").to_string(), theme::warn())
        };
        ui.add(
            egui::Label::new(RichText::new(format!("{}：{write_text}", t(lang, "写入校验", "Write gate"))).size(12.5).color(write_color))
                .wrap(),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "{}: {}",
                t(lang, "设置文件", "Settings file"),
                app.settings_store.path().display()
            ))
            .size(11.0)
            .color(theme::faint())
            .family(egui::FontFamily::Monospace),
        );
        let calibration_text = if safety.channels.is_empty() {
            t(
                lang,
                "不适用（未检测到可控风扇通道）",
                "Not applicable (no controllable fan channels)",
            )
            .to_string()
        } else {
            (0..safety.channels.len())
                .map(|i| {
                    let model = snap.fan_model.channel(i);
                    let max_rpm = model
                        .and_then(|m| m.max_rpm)
                        .map(|r| format!("{} {r} RPM", t(lang, "最高", "max")))
                        .unwrap_or_else(|| t(lang, "最高待校准", "max pending").to_string());
                    let anchors = model.map_or(0, |m| m.anchors.len());
                    format!(
                        "{} {} {max_rpm} · {} {anchors}",
                        t(lang, "通道", "CH"),
                        i + 1,
                        t(lang, "稳态点", "steady pts")
                    )
                })
                .collect::<Vec<_>>()
                .join("；")
        };
        info_row(ui, lang, "转速校准", "RPM calibration", &calibration_text);
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(theme::action_button(
                    t(lang, "重置转速校准", "Reset RPM calibration"),
                    false,
                ))
                .clicked()
            {
                reset_fan_model = true;
            }
            ui.label(
                RichText::new(format!(
                    "{}: {}",
                    t(lang, "转速模型文件", "RPM model file"),
                    settings::data_dir().join(FAN_MODEL_FILE).display()
                ))
                .size(11.0)
                .color(theme::faint()),
            );
        });
        ui.label(
            RichText::new(t(
                lang,
                "最高基线取实测 100% 稳态的最高 RPM（不是厂商额定值）；其他档位在稳定保持约 4 秒后自动学习，越用越准。",
                "Max baseline is the highest measured stable RPM at 100% (not a vendor rating); other duty points are learned after about 4 s at steady state.",
            ))
            .size(11.5)
            .color(theme::muted()),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(t(
                lang,
                "安全边界：写入门禁未通过时不写入未知硬件接口；手动目标不会在重启后恢复；关闭、托盘退出与睡眠恢复都会先恢复固件自动并读回确认。85°C 高温保护仅作提示（80°C 以下解除），不阻止手动/曲线控制，但仍受安全下限与读回校验约束。",
                "Safety boundary: unknown hardware is never written; manual targets never survive a restart; close, tray exit and resume all restore firmware auto and read back. The 85°C high-temperature notice (clears at 80°C) does not block Manual or Fan curve control, but safety floors and read-back checks still apply.",
            ))
            .size(11.5)
            .color(theme::faint()),
        );
    });
    if reset_fan_model {
        app.worker.send(Command::ResetFanModel);
        app.settings_message = Some((
            t(
                lang,
                "已请求重置转速校准；手动设为 100% 并保持约 4 秒可重新建立最高基线。",
                "RPM calibration reset requested; hold Manual 100% for about 4 s to learn a new max baseline.",
            )
            .to_string(),
            false,
        ));
    }
}

fn section_title(ui: &mut egui::Ui, lang: Language, zh: &str, en: &str) {
    ui.label(
        RichText::new(t(lang, zh, en))
            .size(15.0)
            .strong()
            .color(theme::text()),
    );
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(11.5).color(theme::faint())).wrap());
}

fn message_banner(ui: &mut egui::Ui, message: &str, is_error: bool) {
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
            ui.add(egui::Label::new(RichText::new(message).size(12.5).color(color)).wrap());
        });
}

#[allow(clippy::too_many_arguments)]
fn switch_row(
    ui: &mut egui::Ui,
    lang: Language,
    zh: &str,
    en: &str,
    desc_zh: &str,
    desc_en: &str,
    value: &mut bool,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(t(lang, zh, en))
                    .size(14.0)
                    .strong()
                    .color(theme::text()),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(t(lang, desc_zh, desc_en))
                        .size(11.5)
                        .color(theme::muted()),
                )
                .wrap(),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::toggle(ui, value) {
                changed = true;
            }
        });
    });
    changed
}

fn info_row(ui: &mut egui::Ui, lang: Language, zh: &str, en: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [110.0, 18.0],
            egui::Label::new(
                RichText::new(t(lang, zh, en))
                    .size(12.0)
                    .color(theme::muted()),
            ),
        );
        ui.add(
            egui::Label::new(RichText::new(value).size(12.0).color(theme::text()))
                .wrap()
                .selectable(true),
        );
    });
}

fn show_release(ui: &mut egui::Ui, lang: Language, outcome: &CheckOutcome) {
    let release = &outcome.latest;
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!(
                "{} v{}",
                t(lang, "发现新版本", "Update available"),
                release.version
            ))
            .size(16.0)
            .strong()
            .color(theme::accent()),
        );
        ui.label(
            RichText::new(format!(
                "{} v{} → v{}",
                t(lang, "当前", "current"),
                outcome.current,
                release.version
            ))
            .size(12.0)
            .color(theme::muted()),
        );
        if !release.published_at.is_empty() {
            ui.label(
                RichText::new(&release.published_at)
                    .size(11.0)
                    .color(theme::faint()),
            );
        }
    });
    if !release.notes.trim().is_empty() {
        ui.add_space(4.0);
        theme::inset_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            theme::small_label(ui, t(lang, "更新内容", "Release notes"));
            egui::ScrollArea::vertical()
                .id_salt("fc_release_notes_scroll")
                .max_height(130.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&release.notes)
                                .size(12.0)
                                .color(theme::text()),
                        )
                        .wrap()
                        .selectable(true),
                    );
                });
        });
    }
    if let Some(installer) = &release.installer {
        ui.label(
            RichText::new(format!(
                "{}: {}  ({:.2} MiB)",
                t(lang, "安装包", "Installer"),
                installer.name,
                installer.size as f64 / 1_048_576.0
            ))
            .size(11.5)
            .color(theme::muted()),
        );
    }
}

fn signature_note(lang: Language, signature: SignatureStatus) -> &'static str {
    match signature {
        SignatureStatus::Valid => t(
            lang,
            "安装包已通过 Authenticode 数字签名验证、官方 Release 来源与 SHA-256 校验。",
            "The installer passed Authenticode signature verification, official release source checks and SHA-256 verification.",
        ),
        SignatureStatus::Unsigned => t(
            lang,
            "安装包已通过官方 Release 来源、文件大小与 SHA-256 校验；该构建没有数字签名（未签名状态已如实标注）。",
            "The installer passed official release source, file size and SHA-256 verification. This build is not digitally signed (disclosed as unsigned).",
        ),
        SignatureStatus::Invalid(_) => t(
            lang,
            "安装包签名无效，已拒绝执行。",
            "Installer signature is invalid; execution was refused.",
        ),
    }
}
