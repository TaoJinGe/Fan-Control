# 代码地图总索引

> 覆盖范围：本仓库纳入管理的全部源码、构建/运行配置、脚本、安装器、品牌资源与 CI 配置。`docs/` 下的规则、设计、地图与任务记录不作为业务源码建索引。排除：`.git/`、`target/`、`dist/`（构建产物，`.gitignore` 已忽略）、`.tmp/`（临时文件，已忽略）、`Cargo.lock`/`tools/icon-gen/Cargo.lock`（锁文件，由 Cargo 生成，不手改）。

## 入口与根配置

- `Cargo.toml` — Rust 包清单（版本 0.3.1、依赖、release profile、bin `Fan-Control`）；影响构建、版本与性能配置。
- `build.rs` — 构建脚本：用 winresource 把 ICO 与版本资源嵌入 Windows EXE；影响 EXE 图标/文件属性。
- `.gitignore` — 忽略 target/dist/.tmp 与本地环境文件。
- `README.md` — 对外项目说明、截图、构建/运行/安全边界（文档，非源码）。
- `AGENTS.md`、`LICENSE` — 工作规范入口与 MIT 许可证（文档）。

## 导航（真实目录）

- `src/` → `docs/code-map/src/INDEX.md` — 程序库与二进制入口。
  - `src/fan_model.rs` → `docs/code-map/src/INDEX.md` — 转速最高基线/档位锚点自校准、预测、稳态检测与 `fan_model.json` 存储。
  - `src/app/` → `docs/code-map/src/app/INDEX.md` — egui 界面与主题/更新 UI 状态。
  - `src/hardware/` → `docs/code-map/src/hardware/INDEX.md` — 协议、门禁、适配器与只读监控。
  - `src/safety/` → `docs/code-map/src/safety/INDEX.md` — 安全状态机、曲线与确定性测试。
  - `src/update/` → `docs/code-map/src/update/INDEX.md` — GitHub Releases 更新、校验、下载与安装启动。
- `assets/` → `docs/code-map/assets/INDEX.md` — 唯一品牌 SVG 源与派生生图资源。
- `tools/icon-gen/` → `docs/code-map/tools/INDEX.md` — 品牌资源生成/校验工具（独立 Cargo 工程）。
- `installer/` → `docs/code-map/installer/INDEX.md` — NSIS 图形安装/卸载脚本。
- `scripts/` → `docs/code-map/scripts/INDEX.md` — 检查、可重复构建打包、发布预检/发布脚本。
- `.github/workflows/` → `docs/code-map/.github/INDEX.md` — CI 与 Release 工作流。

## 同步约定

- 新增/更名/删除任何源码、配置、脚本、资源时必须同步本索引及其直接下级索引；涉及行为变化时同步 `docs/flow-map/` 与 `docs/design/`。
- 功能链路编号定义见 `docs/flow-map/INDEX.md`，不在本索引重复定义。
