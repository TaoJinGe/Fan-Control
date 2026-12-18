#requires -Version 5.1
# Fan-Control local checks: version/changelog consistency, brand asset consistency,
# formatting, clippy, unit tests and a lightweight sensitive-token scan.
param([switch]$SkipClippy)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root

$cargoText = Get-Content -LiteralPath 'Cargo.toml' -Raw -Encoding UTF8
if ($cargoText -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'Cannot read package version from Cargo.toml' }
$version = $Matches[1]
if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') { throw "Version '$version' is not SemVer MAJOR.MINOR.PATCH" }
$notes = "docs/releases/v$version/README.md"
if (-not (Test-Path -LiteralPath $notes)) { throw "Missing release notes: $notes" }
Write-Host "Fan-Control version: $version"

Write-Host '[1/6] Brand asset consistency (single assets/logo.svg source)'
cargo run --quiet --manifest-path tools/icon-gen/Cargo.toml -- --check
if ($LASTEXITCODE -ne 0) { throw 'icon-gen --check failed: regenerate assets with tools/icon-gen' }

Write-Host '[2/6] Formatting'
cargo fmt --check
if ($LASTEXITCODE -ne 0) { throw 'cargo fmt --check failed' }

if (-not $SkipClippy) {
    Write-Host '[3/6] Clippy'
    cargo clippy --lib --bins --locked -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw 'cargo clippy failed' }
} else {
    Write-Host '[3/6] Clippy skipped (-SkipClippy)'
}

Write-Host '[4/6] Unit tests'
cargo test --locked
if ($LASTEXITCODE -ne 0) { throw 'cargo test failed' }

Write-Host '[5/6] Sensitive token patterns in project files'
$exclude = '\\(\.git|target|dist|\.tmp|node_modules)\\'
$files = Get-ChildItem -Recurse -Force -File | Where-Object {
    $_.FullName -notmatch $exclude -and
    $_.Extension -notin '.exe', '.ico', '.png', '.rgba', '.zst', '.lock'
}
$pattern = 'ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|AKIA[0-9A-Z]{16}|-----BEGIN (RSA |EC |OPENSSH )?PRIVATE KEY-----'
$hits = @()
foreach ($file in $files) {
    $found = Select-String -LiteralPath $file.FullName -Pattern $pattern -ErrorAction SilentlyContinue
    if ($found) { $hits += $found }
}
if ($hits.Count -gt 0) {
    $hits | ForEach-Object { Write-Host "$($_.Path):$($_.LineNumber)" }
    throw 'Potential secret token pattern found; refusing to continue'
}
Write-Host '  no token pattern hits'

Write-Host '[6/6] Repository scope summary'
$status = @(git status --short)
Write-Host "  git changes: $($status.Count) line(s); version $version; release notes $notes"
Write-Host 'All checks passed.'
