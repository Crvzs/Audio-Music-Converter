# Generates the winget manifests for a built release.
#
#   powershell -File scripts/winget-manifest.ps1
#
# Reads dist/musicconverter-<version>-setup.exe and writes the three YAML files
# winget needs under packaging/winget/Crvzs.MusicConverter/<version>/. Submit
# them to https://github.com/microsoft/winget-pkgs with a pull request once the
# release asset is public (the URL in the manifest must resolve).
#
# Docs: https://learn.microsoft.com/windows/package-manager/package/repository

[CmdletBinding()]
param(
    [string]$Version = "",
    [string]$Repo = "Crvzs/Audio-Music-Converter",
    [string]$SetupExe = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $Version) {
    $match = Select-String -Path "Cargo.toml" -Pattern '^version = "(.+)"'
    if (-not $match) { throw "Could not read the version from Cargo.toml" }
    $Version = $match.Matches[0].Groups[1].Value
}

if (-not $SetupExe) {
    $SetupExe = Join-Path $root "dist\musicconverter-$Version-setup.exe"
}
if (-not (Test-Path $SetupExe)) {
    throw "Missing $SetupExe - run scripts/build-release.ps1 first."
}

$hash = (Get-FileHash $SetupExe -Algorithm SHA256).Hash
$url = "https://github.com/$Repo/releases/download/v$Version/musicconverter-$Version-setup.exe"
$id = "Crvzs.MusicConverter"
$outDir = Join-Path $root "packaging\winget\$id\$Version"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$versionManifest = @"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.version.1.6.0.schema.json
PackageIdentifier: $id
PackageVersion: $Version
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.6.0
"@

$installerManifest = @"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.installer.1.6.0.schema.json
PackageIdentifier: $id
PackageVersion: $Version
Platform:
  - Windows.Desktop
MinimumOSVersion: 10.0.0.0
InstallerType: inno
Scope: user
InstallModes:
  - interactive
  - silent
  - silentWithProgress
InstallerSwitches:
  Silent: /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
  SilentWithProgress: /SILENT /SUPPRESSMSGBOXES /NORESTART
UpgradeBehavior: install
ReleaseDate: $(Get-Date -Format yyyy-MM-dd)
Installers:
  - Architecture: x64
    InstallerUrl: $url
    InstallerSha256: $hash
ManifestType: installer
ManifestVersion: 1.6.0
"@

$localeManifest = @"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.defaultLocale.1.6.0.schema.json
PackageIdentifier: $id
PackageVersion: $Version
PackageLocale: en-US
Publisher: Crvzs
PublisherUrl: https://github.com/$Repo
PublisherSupportUrl: https://github.com/$Repo/issues
PackageName: MusicConverter
PackageUrl: https://github.com/$Repo
License: MIT
LicenseUrl: https://github.com/$Repo/blob/main/LICENSE
ShortDescription: Batch audio converter with a clean-room dBpoweramp-style naming engine.
Description: >-
  Converts FLAC, MP3, WAV, OGG, AAC, Opus and ALAC in parallel through a bundled
  LGPL FFmpeg, with naming templates, an overwrite policy and a local-only
  design. The interface is styled as Observer OS. FFmpeg is bundled, so no
  separate install is required.
Moniker: musicconverter
Tags:
  - audio
  - converter
  - flac
  - mp3
  - ffmpeg
ManifestType: defaultLocale
ManifestVersion: 1.6.0
"@

Set-Content -Path (Join-Path $outDir "$id.yaml") -Value $versionManifest -Encoding UTF8
Set-Content -Path (Join-Path $outDir "$id.installer.yaml") -Value $installerManifest -Encoding UTF8
Set-Content -Path (Join-Path $outDir "$id.locale.en-US.yaml") -Value $localeManifest -Encoding UTF8

Write-Host "Wrote winget manifests to $outDir"
Write-Host "  installer URL: $url"
Write-Host "  SHA-256:       $hash"
Write-Host ""
Write-Host "Generate these from the setup.exe that was actually published: the hash"
Write-Host "above must match the release asset, so download it and pass -SetupExe"
Write-Host "if this build is not byte-identical to the uploaded one."
Write-Host ""
Write-Host "After the GitHub release is public:"
$first = $id.Substring(0, 1).ToLower()
$manifestPath = "manifests\$first\Crvzs\MusicConverter\$Version"
Write-Host "  1. fork microsoft/winget-pkgs"
Write-Host "  2. copy $id\$Version\ to $manifestPath\"
Write-Host "  3. open a pull request; the validation pipeline checks the hash and URL"