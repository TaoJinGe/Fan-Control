#requires -Version 5.1
# GitHub Releases publishing workflow (official channel only):
#   https://github.com/TaoJinGe/Fan-Control/releases
#
# SAFETY: publishing is NOT authorized by ordinary development requests.
# Without -Publish this script only builds/validates and never touches git, tags or GitHub.
# With -Publish: requires a clean main branch equal to origin/main, creates annotated tag
# vX.Y.Z, pushes the tag, creates the GitHub Release from docs/releases/vX.Y.Z/README.md
# and uploads installer + portable exe + SHA256SUMS.txt + RELEASE_NOTES-vX.Y.Z.md.
param(
    [string]$Version = '',
    [switch]$Publish,
    [switch]$SkipTests
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root
$repo = 'TaoJinGe/Fan-Control'

$cargoText = Get-Content -LiteralPath 'Cargo.toml' -Raw -Encoding UTF8
if ($cargoText -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'Cannot read version from Cargo.toml' }
$fileVersion = $Matches[1]
if ($Version -and $Version -ne $fileVersion) { throw "Version $Version does not match Cargo.toml version $fileVersion" }
$version = $fileVersion
$tag = "v$version"

if (-not $Publish) {
    Write-Host "PREFLIGHT ONLY for $tag. No tag, push or GitHub Release will be created."
    Write-Host "Publishing requires explicit authorization; re-run with -Publish after it is granted."
    & (Join-Path $PSScriptRoot 'build.ps1') -SkipTests:$SkipTests
    if ($LASTEXITCODE -ne 0 -and $null -ne $LASTEXITCODE) { throw 'build.ps1 failed' }
    Write-Host 'Preflight build complete. Nothing was published.'
    exit 0
}

# ---- Publishing path (explicit -Publish only) ----
$status = @(git status --porcelain)
if ($status.Count -gt 0) { throw 'Working tree is not clean; commit/authorize changes before publishing.' }
$branch = (git rev-parse --abbrev-ref HEAD).Trim()
if ($branch -ne 'main') { throw "Release must be cut from main (current: $branch)" }
git fetch origin --quiet
if ($LASTEXITCODE -ne 0) { throw 'git fetch origin failed' }
$head = (git rev-parse HEAD).Trim()
$remote = (git rev-parse origin/main).Trim()
if ($head -ne $remote) { throw 'Local main is not equal to origin/main; push authorized commits first.' }
$existingTag = git tag --list $tag
if ($existingTag) { throw "Tag $tag already exists; never move a published tag." }
$existingRelease = $null
try { $existingRelease = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/tags/$tag" -Headers @{ 'User-Agent' = 'Fan-Control-release' } } catch { }
if ($existingRelease) { throw "Release $tag already exists; refusing to overwrite." }

& (Join-Path $PSScriptRoot 'build.ps1')
if ($LASTEXITCODE -ne 0 -and $null -ne $LASTEXITCODE) { throw 'build.ps1 failed' }

$notesPath = "docs/releases/$tag/README.md"
# Cast to plain string: Windows PowerShell 5.1 otherwise serializes Get-Content's
# PSObject wrapper instead of a JSON string.
$notes = [string](Get-Content -LiteralPath $notesPath -Raw -Encoding UTF8)
git tag -a $tag -m "Fan-Control $tag"
if ($LASTEXITCODE -ne 0) { throw 'git tag failed' }
git push origin "refs/tags/$tag"
if ($LASTEXITCODE -ne 0) { throw "Failed to push tag $tag; tag kept locally for safe recovery." }

# Token comes from existing git credential store in memory only; never printed or written.
$cred = "protocol=https`nhost=github.com`n`n" | git credential fill 2>$null
$token = ($cred | Where-Object { $_ -match '^password=' }) -replace '^password=',''
if (-not $token) { throw 'No GitHub credential available for release upload.' }
$headers = @{
    'User-Agent' = 'Fan-Control-release'
    'Accept' = 'application/vnd.github+json'
    'Authorization' = "Bearer $token"
    'X-GitHub-Api-Version' = '2022-11-28'
}

# Use curl.exe with a UTF-8 JSON file for the POST body: Windows PowerShell 5.1
# otherwise re-encodes non-ASCII Chinese release notes or wraps them as PSObject.
$payload = @{ tag_name = $tag; name = "Fan-Control $tag"; body = $notes; draft = $false; prerelease = $false } | ConvertTo-Json -Depth 4
$payloadPath = Join-Path ([IO.Path]::GetTempPath()) "fan-control-release-$version.json"
[IO.File]::WriteAllText($payloadPath, $payload, [Text.UTF8Encoding]::new($false))
try {
    $releaseJson = & curl.exe -sS -X POST -H "Authorization: Bearer $token" -H 'Accept: application/vnd.github+json' -H 'X-GitHub-Api-Version: 2022-11-28' -H 'Content-Type: application/json; charset=utf-8' --data-binary "@$payloadPath" "https://api.github.com/repos/$repo/releases"
    if ($LASTEXITCODE -ne 0) { throw 'curl.exe failed to create the GitHub Release' }
    $release = $releaseJson | ConvertFrom-Json
    if (-not $release.id) { throw "GitHub Release create failed: $releaseJson" }
} finally {
    Remove-Item -LiteralPath $payloadPath -ErrorAction SilentlyContinue
}
Write-Host "Release created: $($release.html_url)"

$assets = @(
    "dist\Fan-Control-Setup-$version.exe",
    'dist\Fan-Control.exe',
    'dist\SHA256SUMS.txt',
    "dist\RELEASE_NOTES-v$version.md"
)
foreach ($asset in $assets) {
    $leaf = Split-Path -Leaf $asset
    $assetArg = $asset.Replace('\', '/')
    $uploadUrl = "https://uploads.github.com/repos/$repo/releases/$($release.id)/assets?name=$([uri]::EscapeDataString($leaf))"
    $uploadJson = & curl.exe -sS -X POST -H "Authorization: Bearer $token" -H 'Accept: application/vnd.github+json' -H 'X-GitHub-Api-Version: 2022-11-28' -H 'Content-Type: application/octet-stream' --data-binary "@$assetArg" $uploadUrl
    if ($LASTEXITCODE -ne 0) { throw "curl.exe failed to upload $leaf" }
    $uploaded = $uploadJson | ConvertFrom-Json
    if (-not $uploaded.id) { throw "Asset upload failed for $leaf : $uploadJson" }
    Write-Host "  uploaded $leaf ($($uploaded.size) bytes)"
}

# Remote verification: release, tag and every asset must match the local files.
$check = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/tags/$tag" -Headers $headers
if ($check.tag_name -ne $tag -or $check.draft) { throw 'Remote release verification failed.' }
foreach ($asset in $assets) {
    $leaf = Split-Path -Leaf $asset
    $remoteAsset = $check.assets | Where-Object { $_.name -eq $leaf }
    if (-not $remoteAsset) { throw "Remote release asset missing: $leaf" }
    $localSize = (Get-Item -LiteralPath $asset).Length
    if ([int64]$remoteAsset.size -ne $localSize) { throw "Remote size mismatch for $leaf" }
}
Write-Host "Verified: $tag tag and $($check.assets.Count) assets on $repo."
Write-Host "Release URL: $($check.html_url)"
