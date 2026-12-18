//! 统一品牌资源：唯一 SVG 源及其由 `tools/icon-gen` 生成的派生位图。
//!
//! 主界面左上角、底部状态栏使用 64px RGBA 纹理；系统托盘使用 32px RGBA；
//! 窗口/EXE 图标来自 256px RGBA 与构建脚本嵌入的 ICO。所有图案均源自
//! `assets/logo.svg`，没有任何第二套设计。

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

pub const LOGO_SVG: &str = include_str!("../assets/logo.svg");
pub const LOGO_32_RGBA: &[u8] = include_bytes!("../assets/generated/logo-32.rgba");
pub const LOGO_64_RGBA: &[u8] = include_bytes!("../assets/generated/logo-64.rgba");
pub const LOGO_256_RGBA: &[u8] = include_bytes!("../assets/generated/logo-256.rgba");
pub const LOGO_ICO: &[u8] = include_bytes!("../assets/generated/fan-control.ico");

pub const LOGO_32_SIZE: usize = 32;
pub const LOGO_64_SIZE: usize = 64;
pub const LOGO_256_SIZE: usize = 256;

fn color_image(bytes: &[u8], size: usize) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([size, size], bytes)
}

/// 窗口任务栏图标（由 SVG 生成的 256px 位图）。
pub fn window_icon() -> egui::IconData {
    egui::IconData {
        rgba: LOGO_256_RGBA.to_vec(),
        width: LOGO_256_SIZE as u32,
        height: LOGO_256_SIZE as u32,
    }
}

/// 系统托盘图标（由同一 SVG 生成的 32px RGBA）。
pub fn tray_icon() -> Result<tray_icon::Icon, String> {
    tray_icon::Icon::from_rgba(
        LOGO_32_RGBA.to_vec(),
        LOGO_32_SIZE as u32,
        LOGO_32_SIZE as u32,
    )
    .map_err(|e| format!("无法从统一 SVG 的 RGBA 生成托盘图标：{e}"))
}

/// 加载主界面/状态栏共用的 Logo 纹理。
pub fn load_logo_texture(ctx: &egui::Context) -> TextureHandle {
    ctx.load_texture(
        "fan-control-logo-64",
        color_image(LOGO_64_RGBA, LOGO_64_SIZE),
        TextureOptions::LINEAR,
    )
}

/// 加载小号页脚 Logo 纹理（同为 SVG 的 32px 生成物）。
pub fn load_logo_texture_small(ctx: &egui::Context) -> TextureHandle {
    ctx.load_texture(
        "fan-control-logo-32",
        color_image(LOGO_32_RGBA, LOGO_32_SIZE),
        TextureOptions::LINEAR,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_assets_are_embedded_and_consistent_sizes() {
        assert!(LOGO_SVG.contains("Fan-Control"));
        assert!(LOGO_SVG.contains("风扇控制"));
        assert_eq!(LOGO_32_RGBA.len(), 32 * 32 * 4);
        assert_eq!(LOGO_64_RGBA.len(), 64 * 64 * 4);
        assert_eq!(LOGO_256_RGBA.len(), 256 * 256 * 4);
        assert_eq!(window_icon().width, 256);
        assert!(LOGO_ICO.len() > 1000);
        assert_eq!(&LOGO_ICO[..4], &[0, 0, 1, 0], "ICO 文件头");
        assert!(tray_icon().is_ok());
    }
}
