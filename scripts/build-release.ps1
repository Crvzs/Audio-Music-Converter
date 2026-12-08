# Builds the release artifacts: the per-user installer, the portable zip, and
# their checksums.
#
#   powershell -File scripts/build-release.ps1
#
# What it does:
#   1. builds musicconverter.exe (cargo, release, locked)
#   2. obtains an FFmpeg **LGPL** build and refuses to package a GPL one
#   3. stages app + ffmpeg + all licence texts
#   4. runs Inno Setup to produce dist\musicconverter-<version>-setup.exe
#   5. zips the same staging folder as a portable build
#   6. writes dist\SHA256SUMS.txt
#
# The FFmpeg download is cached in dist\cache so repeat builds are offline; CI
# starts with an empty cache and records the hash of what it shipped.

[CmdletBinding()]
param(
    # Override the version (defaults to the `version` field in Cargo.toml).
    [string]$Version = "",

    # FFmpeg archive. The default is the up-to-date LGPL Windows build.
    [string]$FfmpegUrl = "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-lgpl.zip",

    # Use an already-extracted ffmpeg.exe instead of downloading.
    [string]$FfmpegExe = "",

    # Skip `cargo build` (useful when CI built it already).
    [switch]$SkipBuild,

    # Path to ISCC.exe; auto-detected when omitted.
    [string]$InnoCompiler = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Fail($message) {
    Write-Error $message
    exit 1
}

if (-not $Version) {
    $match = Select-String -Path "Cargo.toml" -Pattern '^version = "(.+)"'
    if (-not $match) { Fail "Could not read the version from Cargo.toml" }
    $Version = $match.Matches[0].Groups[1].Value
}
if ($Version -notmatch '^\d+\.\d+\.\d+$') {
    Fail "Version '$Version' is not a three-part number; Inno Setup needs one."
}

$dist = Join-Path $root "dist"
$stage = Join-Path $dist "stage"
# Kept outside dist so a rebuild reuses the download instead of fetching 180 MB
# again. It lives under target/, which is already ignored by git.
$cache = Join-Path $root "target\ffmpeg-cache"
$licenses = Join-Path $stage "licenses"

Remove-Item $dist -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $stage, $licenses, $cache | Out-Null

# ---------------------------------------------------------------------------
# 1. The application
# ---------------------------------------------------------------------------
if (-not $SkipBuild) {
    Write-Host "Building musicconverter $Version..."
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { Fail "cargo build failed" }
}

$appExe = Join-Path $root "target\release\musicconverter.exe"
if (-not (Test-Path $appExe)) { Fail "Missing $appExe" }
Copy-Item $appExe (Join-Path $stage "musicconverter.exe")

# A dynamic-CRT build cannot start on a clean Windows install (it needs the
# Visual C++ Redistributable). The static CRT is configured in
# .cargo/config.toml; refuse to package a binary that still imports it.
$appText = [System.Text.Encoding]::ASCII.GetString(
    [System.IO.File]::ReadAllBytes((Join-Path $stage "musicconverter.exe")))
if ($appText -match "vcruntime140|msvcp140") {
    Fail "musicconverter.exe still imports the Visual C++ runtime; build with the static CRT (.cargo/config.toml)."
}

# ---------------------------------------------------------------------------
# 2. FFmpeg (LGPL only)
# ---------------------------------------------------------------------------
$zipHash = "not downloaded"
if ($FfmpegExe) {
    $ffmpegSource = $FfmpegExe
    $ffmpegOrigin = "supplied with -FfmpegExe"
} else {
    $zip = Join-Path $cache "ffmpeg-lgpl.zip"
    if (-not (Test-Path $zip)) {
        Write-Host "Downloading the FFmpeg LGPL build (~180 MB, cached afterwards)..."
        Invoke-WebRequest -Uri $FfmpegUrl -OutFile $zip -UseBasicParsing
    }
    $zipHash = (Get-FileHash $zip -Algorithm SHA256).Hash

    $extract = Join-Path $cache "ffmpeg"
    if (Test-Path $extract) { Remove-Item $extract -Recurse -Force }
    Expand-Archive -Path $zip -DestinationPath $extract -Force

    $found = Get-ChildItem $extract -Recurse -Filter "ffmpeg.exe" |
        Sort-Object FullName |
        Select-Object -First 1 -ExpandProperty FullName
    if (-not $found) { Fail "No ffmpeg.exe inside $zip" }
    $ffmpegSource = $found
    $ffmpegOrigin = $FfmpegUrl
}
Copy-Item $ffmpegSource (Join-Path $stage "ffmpeg.exe")

# Never ship a GPL build: it would drag the whole installer into GPL source
# obligations for a program that only needs audio encoders.
$ffmpegExe = Join-Path $stage "ffmpeg.exe"
$versionOutput = (& $ffmpegExe -version 2>&1) -join "`n"
if ($LASTEXITCODE -ne 0 -or $versionOutput -notmatch "ffmpeg version") {
    Fail "The bundled ffmpeg.exe does not run: $versionOutput"
}
if ($versionOutput -match "--enable-gpl" -or $versionOutput -match "--enable-nonfree") {
    Fail "That FFmpeg build is GPL/non-free. Ship the LGPL build instead."
}

$ffmpegVersionLine = (($versionOutput -split "`n")[0]).Trim()
$ffmpegExeHash = (Get-FileHash $ffmpegExe -Algorithm SHA256).Hash

# Prove the staged app resolves the ffmpeg beside it, not something on PATH.
# The exe is a GUI-subsystem binary, so it must be started with redirected
# handles and -Wait: `&` returns immediately and captures nothing.
Write-Host "Checking the staged app against the bundled FFmpeg..."
$checkOut = Join-Path $cache "check.out.txt"
$checkErr = Join-Path $cache "check.err.txt"
$check = Start-Process -FilePath (Join-Path $stage "musicconverter.exe") -ArgumentList "--check" -RedirectStandardOutput $checkOut -RedirectStandardError $checkErr -Wait -PassThru
$checkOutput = ((Get-Content $checkOut -Raw -ErrorAction SilentlyContinue) + "`n" + (Get-Content $checkErr -Raw -ErrorAction SilentlyContinue))
if ($check.ExitCode -ne 0) {
    Fail "The staged app cannot run the bundled FFmpeg (exit $($check.ExitCode)):`n$checkOutput"
}
if ($checkOutput -notmatch [regex]::Escape($ffmpegExe)) {
    Fail "The staged app did not resolve the bundled ffmpeg at $ffmpegExe`n$checkOutput"
}

# ---------------------------------------------------------------------------
# 3. Licences
# ---------------------------------------------------------------------------
Copy-Item "LICENSE", "NOTICE", "THIRD_PARTY.md" $licenses
Copy-Item "installer\COPYING.LGPLv2.1" $licenses

$buildInfo = @"
FFmpeg bundled with MusicConverter $Version
===========================================

Version : $ffmpegVersionLine
Origin  : $ffmpegOrigin
Archive : SHA-256 $zipHash
Binary  : SHA-256 $ffmpegExeHash

This is the LGPL build of FFmpeg (LGPL-2.1-or-later). It contains no GPL-only
components: the build was checked for --enable-gpl and --enable-nonfree before
packaging. FFmpeg is a separate program; MusicConverter starts it as a child
process and does not link against it.

Licence text: COPYING.LGPLv2.1 (installed beside this file).
Corresponding source: FFMPEG-SOURCE-OFFER.txt.
"@
Set-Content -Path (Join-Path $licenses "FFMPEG-BUILD.txt") -Value $buildInfo -Encoding UTF8

$sourceOffer = @"
Source code offer for the bundled FFmpeg
========================================

MusicConverter is MIT licensed, but the FFmpeg binary it installs is not: it is
distributed under the GNU Lesser General Public License, version 2.1 or later.

Shipped binary
    $ffmpegVersionLine
    SHA-256 $ffmpegExeHash

Where the source comes from
    The binary is an unmodified official build of FFmpeg. Its source is the
    FFmpeg project's own source tree at the revision named in the version
    string above. The build recipes used for the Windows binaries are published
    at:
        https://github.com/FFmpeg-Builds/FFmpeg-Builds
    Upstream source releases are published at:
        https://ffmpeg.org/download.html#get-sources

Written offer
    For three years from the release date of this version, the distributor of
    this package will provide the complete corresponding source code for the
    FFmpeg binary above, on request, for no more than the cost of physically
    performing the source distribution. Requests can be opened at:
        https://github.com/Crvzs/Audio-Music-Converter/issues

    The same release page carries the driver script and the recorded SHA-256
    of the exact archive the binary was extracted from, so the build can be
    reproduced.

No warranty is given for FFmpeg beyond what its own licence states.
"@
Set-Content -Path (Join-Path $licenses "FFMPEG-SOURCE-OFFER.txt") -Value $sourceOffer -Encoding UTF8

# ---------------------------------------------------------------------------
# 4. Installer
# ---------------------------------------------------------------------------
if (-not $InnoCompiler) {
    $candidates = @(
        "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
        "C:\Program Files\Inno Setup 6\ISCC.exe",
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe")
    )
    $InnoCompiler = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $InnoCompiler) {
    Fail "Inno Setup 6 not found. Install it (winget install JRSoftware.InnoSetup) or pass -InnoCompiler."
}

Write-Host "Compiling the installer..."
& $InnoCompiler "/DMyAppVersion=$Version" "/DStageDir=$stage" "/DOutputDir=$dist" "installer\musicconverter.iss"
if ($LASTEXITCODE -ne 0) { Fail "Inno Setup failed" }

$setupExe = Join-Path $dist "musicconverter-$Version-setup.exe"
if (-not (Test-Path $setupExe)) { Fail "Inno Setup did not produce $setupExe" }

# ---------------------------------------------------------------------------
# 5. Portable zip + checksums
# ---------------------------------------------------------------------------
$portable = Join-Path $dist "musicconverter-$Version-portable-x64.zip"
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $portable

$lines = foreach ($file in @($setupExe, $portable)) {
    $hash = (Get-FileHash $file -Algorithm SHA256).Hash
    "$hash  $(Split-Path -Leaf $file)"
}
Set-Content -Path (Join-Path $dist "SHA256SUMS.txt") -Value $lines -Encoding ASCII

Write-Host ""
Write-Host "Built:"
Write-Host "  $setupExe"
Write-Host "  $portable"
Write-Host "  $(Join-Path $dist 'SHA256SUMS.txt')"
Write-Host ""
Write-Host "FFmpeg: $ffmpegVersionLine"
Write-Host "        SHA-256 $ffmpegExeHash"