<#
.SYNOPSIS
  Builds a Windows DragonCode release and publishes it to GitHub Releases with the `latest.json`
  updater manifest the app polls (`https://github.com/<owner>/<repo>/releases/latest/download/latest.json`).

.DESCRIPTION
  Product identity and updater are baked at compile time: a release build MUST set
  OPENCODE_RUNE_BUILD_CHANNEL=stable and OPENCODE_RUNE_VERSION=<version> (see docs/build.md).
  `-SkipBuild` reuses the staged bundle in `dist/rune`, and `-DryRun` stops after writing the
  manifests locally.

.EXAMPLE
  pwsh script/release-dragoncode.ps1 -Version 2.68.0

.EXAMPLE
  pwsh script/release-dragoncode.ps1 -Version 2.68.0 -SkipBuild -DryRun
#>
param(
  [Parameter(Mandatory = $true)][string]$Version,
  [string]$Profile = "release-thin",
  [switch]$SkipWeb,
  [switch]$SkipCli,
  [switch]$SkipBuild,
  [switch]$DryRun
)
$ErrorActionPreference = "Stop"

if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Version must be semver X.Y.Z (got '$Version')" }

$root = (Resolve-Path (Split-Path $PSScriptRoot -Parent)).Path
$repoRoot = (Resolve-Path (Join-Path $root "..")).Path
$owner = if ($env:DRAGONCODE_REPO_OWNER) { $env:DRAGONCODE_REPO_OWNER } else { "SirusInsano" }
$repo = if ($env:DRAGONCODE_REPO_NAME) { $env:DRAGONCODE_REPO_NAME } else { "DragonCode" }
$tag = "v$Version"
$releaseDir = Join-Path $root "dist\release-$Version\publish"
$runeDir = Join-Path $root "dist\rune"
$zip = Join-Path $releaseDir "opencode-rune-win-x64.zip"
$manifest = Join-Path $repoRoot "release\opencode\desktop-rune\latest.json"
$yml = Join-Path $repoRoot "latest-rune.yml"

# Build metadata read by build.rs / web.ps1 / script/build-rune.ts.
$env:OPENCODE_CHANNEL = "latest"
$env:OPENCODE_VERSION = $Version
$env:OPENCODE_RUNE_BUILD_CHANNEL = "stable"
$env:OPENCODE_RUNE_VERSION = $Version
# A local proxy env breaks Zig/ghostty-vt fetches on Windows builders.
Remove-Item Env:HTTP_PROXY, Env:HTTPS_PROXY, Env:NO_PROXY -ErrorAction SilentlyContinue

if (-not $SkipBuild -and -not $SkipWeb) {
  Write-Host "[release] building web UI (wasm32)"
  # Inline profile values: Windows PowerShell 5.1 strips the TOML quotes web.ps1 would pass
  # through --config otherwise, and cargo rejects the unquoted value.
  if (-not $env:CARGO_PROFILE_RELEASE_OPT_LEVEL) { $env:CARGO_PROFILE_RELEASE_OPT_LEVEL = "z" }
  if (-not $env:CARGO_PROFILE_RELEASE_LTO) { $env:CARGO_PROFILE_RELEASE_LTO = "thin" }
  if (-not $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS) { $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "16" }
  if (-not $env:CARGO_PROFILE_RELEASE_DEBUG) { $env:CARGO_PROFILE_RELEASE_DEBUG = "0" }
  if (-not $env:CARGO_PROFILE_RELEASE_STRIP) { $env:CARGO_PROFILE_RELEASE_STRIP = "debuginfo" }
  if (-not $env:CARGO_PROFILE_RELEASE_INCREMENTAL) { $env:CARGO_PROFILE_RELEASE_INCREMENTAL = "false" }
  $web = Join-Path $root "packages\desktop\scripts\web.ps1"
  & powershell -NoProfile -ExecutionPolicy Bypass -File $web -NoServe -FastRelease
  if ($LASTEXITCODE) { throw "web UI build failed" }
}

if (-not $SkipBuild -and -not $SkipCli) {
  Write-Host "[release] building CLI $Version"
  Push-Location (Join-Path $root "packages\cli")
  try { & bun run build --single --baseline; if ($LASTEXITCODE) { throw "CLI build failed" } } finally { Pop-Location }
}

if (-not $SkipBuild) {
  Write-Host "[release] building Rune desktop $Version (channel stable)"
  & bun run (Join-Path $root "script\build-rune.ts") --profile $Profile --out dist/rune --release
  if ($LASTEXITCODE) { throw "Rune build failed" }
}

if (-not (Test-Path (Join-Path $runeDir "opencode-desktop.exe"))) {
  throw "missing $runeDir\opencode-desktop.exe; build first or drop -SkipBuild"
}

New-Item -ItemType Directory -Force -Path $releaseDir | Out-Null
Remove-Item $zip -ErrorAction SilentlyContinue
Write-Host "[release] packing $zip"
& tar.exe -a -c -f $zip -C $runeDir .
if ($LASTEXITCODE -or -not (Test-Path $zip)) { throw "failed to pack $zip" }

Write-Host "[release] generating updater manifests"
& bun run (Join-Path $root "script\publish-rune-manifest.ts") --version $Version --dir $releaseDir --targets win-x64 --root $repoRoot
if ($LASTEXITCODE) { throw "manifest generation failed" }

if ($DryRun) {
  Write-Host "[release] dry run: assets ready in $releaseDir, manifest at $manifest"
  exit 0
}

if (-not (Get-Command gh -ErrorAction SilentlyContinue)) { throw "gh CLI not found; install GitHub CLI or rerun with -DryRun" }

$ghRepo = "$owner/$repo"
# Windows PowerShell 5.1 turns native stderr into a terminating error under ErrorActionPreference=Stop.
$prevEap = $ErrorActionPreference
$ErrorActionPreference = "Continue"
& gh release view $tag --repo $ghRepo *> $null
$releaseExists = $LASTEXITCODE -eq 0
$ErrorActionPreference = $prevEap
if ($releaseExists) {
  Write-Host "[release] uploading assets to existing release $tag"
  & gh release upload $tag $zip $manifest $yml --repo $ghRepo --clobber
} else {
  Write-Host "[release] creating release $tag on $ghRepo"
  & gh release create $tag $zip $manifest $yml --repo $ghRepo --title "DragonCode $Version" --generate-notes
}
if ($LASTEXITCODE) { throw "gh release publish failed" }

Write-Host ""
Write-Host "[release] published $ghRepo $tag"
Write-Host "  feed: https://github.com/$ghRepo/releases/latest/download/latest.json"
Write-Host "  commit the regenerated latest-rune.yml and release/opencode/desktop-rune/latest.json."
