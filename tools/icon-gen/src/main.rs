//! 从唯一品牌源 `assets/logo.svg` 生成所有位图资源。
//!
//! 用法（仓库根目录）：
//!   cargo run --manifest-path tools/icon-gen/Cargo.toml -- --check   # 校验已生成产物
//!   cargo run --manifest-path tools/icon-gen/Cargo.toml               # 重新生成
//!
//! 不维护第二套图案：PNG、RGBA 与 ICO 都只从这一个 SVG 栅格化而来。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const SVG_PATH: &str = "assets/logo.svg";
const GENERATED_DIR: &str = "assets/generated";
const ICO_SIZES: &[u32] = &[16, 20, 24, 32, 40, 48, 64, 128, 256];
const RGBA_SIZES: &[u32] = &[32, 64, 256];

fn repo_root() -> PathBuf {
    // 该工具位于 <root>/tools/icon-gen；从其 Cargo.toml 位置向上一级即仓库根。
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("tools/icon-gen 应位于仓库 tools/ 下")
        .to_path_buf()
}

fn render(svg: &str, size: u32) -> Vec<u8> {
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default())
        .expect("assets/logo.svg 必须能被解析");
    let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("有效尺寸");
    let scale = size as f32 / 256.0;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut straight = pixmap.data().to_vec();
    // tiny-skia 输出预乘 alpha；PNG / 托盘 / eGUI 纹理都需要非预乘 RGBA。
    for px in straight.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            px[0] = ((px[0] as u32 * 255 + a / 2) / a).min(255) as u8;
            px[1] = ((px[1] as u32 * 255 + a / 2) / a).min(255) as u8;
            px[2] = ((px[2] as u32 * 255 + a / 2) / a).min(255) as u8;
        }
    }
    straight
}

fn encode_png(rgba: &[u8], size: u32) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, size, size);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("PNG header");
        writer.write_image_data(rgba).expect("PNG data");
    }
    out
}

fn encode_ico(svg: &str) -> Vec<u8> {
    let images: Vec<(u32, Vec<u8>)> = ICO_SIZES
        .iter()
        .map(|&size| (size, encode_png(&render(svg, size), size)))
        .collect();
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type: icon
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let dir_size = 6 + 16 * images.len();
    let mut offset = dir_size as u32;
    for (size, png) in &images {
        let dim = if *size >= 256 { 0 } else { *size as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0); // palette
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bit count
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for (_, png) in &images {
        out.extend_from_slice(png);
    }
    out
}

fn expected_files(svg: &str) -> Vec<(PathBuf, Vec<u8>)> {
    let dir = repo_root().join(GENERATED_DIR);
    let mut files = vec![
        (dir.join("fan-control.ico"), encode_ico(svg)),
        (dir.join("logo-256.png"), encode_png(&render(svg, 256), 256)),
    ];
    for &size in RGBA_SIZES {
        files.push((
            dir.join(format!("logo-{size}.rgba")),
            render(svg, size),
        ));
    }
    files
}

fn main() -> ExitCode {
    let check = std::env::args().any(|a| a == "--check");
    let root = repo_root();
    let svg_path = root.join(SVG_PATH);
    let svg = match fs::read_to_string(&svg_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("无法读取 {}: {e}", svg_path.display());
            return ExitCode::FAILURE;
        }
    };
    let files = expected_files(&svg);
    if check {
        let mut ok = true;
        for (path, expected) in &files {
            match fs::read(path) {
                Ok(actual) if actual == *expected => {
                    println!("OK  {} ({} bytes)", path.display(), actual.len());
                }
                Ok(actual) => {
                    println!(
                        "MISMATCH {}：现有 {} 字节，重新生成应为 {} 字节",
                        path.display(),
                        actual.len(),
                        expected.len()
                    );
                    ok = false;
                }
                Err(e) => {
                    println!("MISSING {}: {e}", path.display());
                    ok = false;
                }
            }
        }
        return if ok {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    if let Err(e) = fs::create_dir_all(root.join(GENERATED_DIR)) {
        eprintln!("创建生成目录失败：{e}");
        return ExitCode::FAILURE;
    }
    for (path, bytes) in &files {
        if let Err(e) = fs::write(path, bytes) {
            eprintln!("写入 {} 失败：{e}", path.display());
            return ExitCode::FAILURE;
        }
        println!("WROTE {} ({} bytes)", path.display(), bytes.len());
    }
    ExitCode::SUCCESS
}
