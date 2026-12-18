# 代码详细索引 — `.github/workflows/`

- `.github/workflows/ci.yml` — CI：push main / pull_request / workflow_dispatch；windows-latest；Rust stable（rustfmt+clippy）、`choco install nsis`；icon check、fmt、clippy -D warnings、cargo test --locked、`scripts/build.ps1 -SkipTests`；上传 `dist/` artifact。2026-12-18 已实际运行成功（push main，run `50215613065`）。关联 FLOW_ID：INST_BUILD_004。
- `.github/workflows/release.yml` — 正式发布工作流：仅 push tag `v*`；校验 tag 版本 == Cargo.toml 且 `docs/releases/<tag>/README.md` 存在；全量检查+构建打包；`gh release create` 上传安装包/绿色 exe/SHA256SUMS/RELEASE_NOTES 并校验非 draft/prerelease 与资产。`permissions: contents: write`；触发即发布 → 需独立授权。2026-12-18 由 tag `v0.1.0` 触发并成功（run `50215734920`），创建了正式 Release 及其 4 个资产。关联 FLOW_ID：INST_BUILD_004、UPD_CHECK_001。
