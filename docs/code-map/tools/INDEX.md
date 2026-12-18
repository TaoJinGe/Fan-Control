# 代码详细索引 — `tools/icon-gen/`

独立的 Cargo 工程（自带 `[workspace]` 与 `Cargo.lock`），只做品牌资源栅格化，不被打包进主程序。

- `tools/icon-gen/Cargo.toml` — 依赖 resvg 0.45.1（default-features=false）、tiny-skia 0.11.4、png 0.17.14；包名 `fan-control-icon-gen`，独立 workspace。
- `tools/icon-gen/src/main.rs` — `repo_root()` 定位仓库根；`render(svg,size)` 用 resvg 渲染并把预乘 alpha 转为直通 RGBA；`encode_png`；`encode_ico`（PNG 条目 ICO：reserved/type/count + ICONDIRENTRY + 数据）；输出 ICO 九尺寸、`logo-256.png`、`logo-32/64/256.rgba`；`--check` 逐文件与期望字节比对（不一致/缺失返回非零）。调用方式：`cargo run --manifest-path tools/icon-gen/Cargo.toml -- --check`（或省略参数重新生成）。
- `tools/icon-gen/Cargo.lock` — 该工具依赖锁定（生成/非手改）。
