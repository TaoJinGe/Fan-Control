# 代码详细索引 — `assets/`（统一品牌资源）

- `assets/logo.svg` — **唯一原创 SVG 品牌源**（256×256 viewBox）：深色圆角徽章、五叶青色涡轮、气环与琥珀温度弧；被 `src/brand.rs`（界面/窗口/托盘引用）与 `tools/icon-gen` 使用。修改后必须重新运行 icon-gen 生成全部派生资源。
- `assets/generated/fan-control.ico` — 由 SVG 生成的 9 尺寸 ICO（16/20/24/32/40/48/64/128/256，PNG 压缩条目）；由 `build.rs` 嵌入 EXE/卸载器图标，`installer/Fan-Control.nsi` 用作安装/卸载程序图标；桌面/开始菜单快捷方式继承 exe 图标。
- `assets/generated/logo-32.rgba` — 32×32 非预乘 RGBA（托盘图标与页脚纹理，由 icon-gen 从 SVG 生成）。
- `assets/generated/logo-64.rgba` — 64×64 非预乘 RGBA（主界面左上角 Logo 纹理）。
- `assets/generated/logo-256.rgba` — 256×256 非预乘 RGBA（窗口任务栏图标）。
- `assets/generated/logo-256.png` — 256px PNG 预览/文档用图（由 icon-gen 生成）。
- 以上全部为 `tools/icon-gen` 派生；`--check` 验证现有生成物与唯一 SVG 源当前内容逐字节一致。
