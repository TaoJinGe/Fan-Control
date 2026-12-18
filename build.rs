//! 构建脚本：把统一品牌图标与版本资源嵌入 Windows EXE。
//!
//! 图标资源 `assets/generated/fan-control.ico` 由 `tools/icon-gen` 从唯一
//! 的 `assets/logo.svg` 生成；本脚本不生成图案，只做资源编译。

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/generated/fan-control.ico");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());
    let version4 = format!("{version}.0");

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/generated/fan-control.ico");
    res.set_language(0x0409);
    res.set("ProductName", "Fan-Control");
    res.set("FileDescription", "Fan-Control 风扇控制");
    res.set("CompanyName", "TaoJinGe");
    res.set("LegalCopyright", "Copyright (c) TaoJinGe");
    res.set("OriginalFilename", "Fan-Control.exe");
    res.set("InternalName", "Fan-Control");
    res.set("FileVersion", &version4);
    res.set("ProductVersion", &version4);
    res.compile().expect(
        "嵌入 Windows 图标/版本资源失败：请确认已安装 Windows SDK rc.exe，且 assets/generated/fan-control.ico 已生成",
    );
}
