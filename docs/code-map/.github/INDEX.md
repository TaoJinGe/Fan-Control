# 代码详细索引 — `.github/workflows/`

- `.github/workflows/ci.yml` — CI：push main / pull_request / workflow_dispatch；windows-latest；Rust stable（rustfmt+clippy）、`choco install nsis`；icon check、fmt、clippy -D warnings、cargo test --locked、`scripts/build.ps1 -SkipTests`；上传 `dist/` artifact。未实际在 GitHub Actions 上运行（未推送代码）。关联 FLOW_ID：INST_BUILD_004。
- `.github/workflows/release.yml` — 正式发布工作流：仅 push tag `v*`；校验 tag 版本 == Cargo.toml 且 `docs/releases/<tag>/README.md` 存在；全量检查+构建打包；`gh release create` 上传安装包/绿色 exe/SHA256SUMS/RELEASE_NOTES 并校验非 draft/prerelease 与资产。`permissions: contents: write`；触发即发布 → 需独立授权，本次未触发。关联 FLOW_ID：INST_BUILD_004、UPD_CHECK_001。
