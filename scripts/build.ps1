#requires -Version 5.1
# Reproducible local build:
#   checks (unless -SkipTests) -> release exe -> NSIS installer -> SHA256SUMS.txt
# Usage: .\scripts\build.ps1            (full checks + build)
#        .\scripts\build.ps1 -SkipTests  (build/package only; still checks brand assets)
param([switch]$SkipTests)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root

$cargoText = Get-Content -LiteralPath 'Cargo.toml' -Raw -Encoding UTF8
if ($cargoText -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'Cannot read package version from Cargo.toml' }
$version = $Matches[1]
if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') { throw "Version '$version' is not SemVer" }
$notesPath = "docs/releases/v$version/README.md"
if (-not (Test-Path -LiteralPath $notesPath)) { throw "Missing release notes: $notesPath" }

if (-not $SkipTests) {
    & (Join-Path $PSScriptRoot 'check.ps1')
    if ($LASTEXITCODE -ne 0 -and $null -ne $LASTEXITCODE) { throw 'check.ps1 failed' }
} else {
    Write-Host 'Skipping tests as requested; checking brand assets only.'
    cargo run --quiet --manifest-path tools/icon-gen/Cargo.toml -- --check
    if ($LASTEXITCODE -ne 0) { throw 'icon-gen --check failed' }
}

Write-Host "Building Fan-Control v$version (release)"
cargo build --release --locked --bin Fan-Control
if ($LASTEXITCODE -ne 0) { throw 'cargo build --release failed' }

New-Item -ItemType Directory -Force -Path 'dist' | Out-Null
Copy-Item -LiteralPath 'target\release\Fan-Control.exe' -Destination 'dist\Fan-Control.exe' -Force

# Locate makensis: PATH -> NSIS_DIR -> default install locations.
$makensis = $null
$cmd = Get-Command makensis -ErrorAction SilentlyContinue
if ($cmd) { $makensis = $cmd.Source }
if (-not $makensis -and $env:NSIS_DIR) {
    $candidate = Join-Path $env:NSIS_DIR 'makensis.exe'
    if (Test-Path -LiteralPath $candidate) { $makensis = $candidate }
}
if (-not $makensis) {
    foreach ($candidate in @(
        (Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe'),
        (Join-Path $env:ProgramFiles 'NSIS\makensis.exe'),
        'C:\Program Files (x86)\NSIS\makensis.exe'
    )) {
        if ($candidate -and (Test-Path -LiteralPath $candidate)) { $makensis = $candidate; break }
    }
}
if (-not $makensis) { throw 'makensis.exe not found. Install NSIS 3.x or set NSIS_DIR.' }

Write-Host "NSIS: $makensis"
& $makensis "/DVERSION=$version" 'installer\Fan-Control.nsi'
if ($LASTEXITCODE -ne 0) { throw 'makensis failed' }
$setup = "dist\Fan-Control-Setup-$version.exe"
if (-not (Test-Path -LiteralPath $setup)) { throw "Installer was not produced: $setup" }

# Checksum manifest: lowercase SHA-256 + two spaces + filename (sha256sum format).
$assets = @('dist\Fan-Control.exe', $setup)
$lines = foreach ($asset in $assets) {
    $hash = (Get-FileHash -LiteralPath $asset -Algorithm SHA256).Hash.ToLowerInvariant()
    $name = Split-Path -Leaf $asset
    "$hash  $name"
}
[IO.File]::WriteAllText((Join-Path $root 'dist\SHA256SUMS.txt'), ($lines -join "`n") + "`n", [Text.UTF8Encoding]::new($false))
Copy-Item -LiteralPath $notesPath -Destination "dist\RELEASE_NOTES-v$version.md" -Force

Write-Host ''
Write-Host 'Build artifacts:'
Get-ChildItem -LiteralPath 'dist' -File | Sort-Object Name | ForEach-Object {
    Write-Host ("  {0,-32} {1,10:N0} bytes" -f $_.Name, $_.Length)
}
Write-Host ''
Write-Host 'SHA256SUMS.txt:'
$lines | ForEach-Object { Write-Host "  $_" }
Write-Host ''
Write-Host "Build complete: v$version"
