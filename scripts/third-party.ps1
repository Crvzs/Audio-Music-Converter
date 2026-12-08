# Regenerates THIRD_PARTY.md from the crates that actually ship in the Windows
# build. Run from the repository root:
#
#   powershell -File scripts/third-party.ps1

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$wanted = @{}
& cargo tree --target x86_64-pc-windows-msvc -e normal,build --prefix none 2>$null |
    ForEach-Object {
        $parts = $_ -split '\s+'
        if ($parts.Count -ge 2) {
            # cargo tree prints "name vX.Y.Z"
            $wanted["$($parts[0]) $($parts[1].TrimStart('v'))"] = $true
        }
    }

$lock = Get-Content 'Cargo.lock' -Raw
$blocks = [regex]::Matches($lock, '(?ms)^\[\[package\]\]\s*(.*?)(?=^\[\[package\]\]|\z)')
$registry = Join-Path $env:USERPROFILE '.cargo\registry\src'
$dirs = Get-ChildItem $registry -Directory -ErrorAction SilentlyContinue
$rows = @()

foreach ($block in $blocks) {
    $body = $block.Groups[1].Value
    $name = [regex]::Match($body, 'name = "([^"]+)"').Groups[1].Value
    $version = [regex]::Match($body, 'version = "([^"]+)"').Groups[1].Value
    if (-not $name) { continue }
    # Local/workspace packages have no `source` line; they are not third-party.
    if ($body -notmatch 'source = ') { continue }
    if (-not $wanted.ContainsKey("$name $version")) { continue }

    $manifest = $null
    foreach ($dir in $dirs) {
        $candidate = Join-Path $dir.FullName "$name-$version\Cargo.toml"
        if (Test-Path $candidate) { $manifest = $candidate; break }
    }

    $license = 'see crates.io'
    if ($manifest) {
        $text = Get-Content $manifest -Raw
        $match = [regex]::Match($text, '(?m)^license = "([^"]+)"')
        if ($match.Success) {
            $license = $match.Groups[1].Value
        } else {
            $file = [regex]::Match($text, '(?m)^license-file = "([^"]+)"')
            if ($file.Success) { $license = 'file: ' + $file.Groups[1].Value }
        }
    }

    $rows += [pscustomobject]@{ Name = $name; Version = $version; License = $license }
}

$rows = $rows | Sort-Object License, Name

$tick = [char]96

$out = New-Object System.Collections.Generic.List[string]
$out.Add('# Third-party licences')
$out.Add('')
$out.Add('MusicConverter itself is MIT licensed (see [LICENSE](LICENSE)). It is built')
$out.Add('from the crates below, each under its own licence. This list is generated')
$out.Add('from `Cargo.lock` restricted to the Windows build, so it matches the binary')
$out.Add('that is published. Regenerate it after dependency changes:')
$out.Add('')
$out.Add('```powershell')
$out.Add('powershell -File scripts/third-party.ps1')
$out.Add('```')
$out.Add('')
$out.Add('| Crate | Version | Licence |')
$out.Add('|---|---|---|')
foreach ($row in $rows) {
    $out.Add('| ' + $tick + $row.Name + $tick + ' | ' + $row.Version + ' | ' + $row.License + ' |')
}
$out.Add('')
$out.Add('## Bundled assets')
$out.Add('')
$out.Add('- `assets/fonts/Fraunces-Display.ttf`, `assets/fonts/Archivo-Regular.ttf`:')
$out.Add('  static instances generated from the upstream Fraunces and Archivo variable')
$out.Add('  fonts, both under the SIL Open Font License 1.1 (`OFL-*.txt` beside them).')
$out.Add('  Neither upstream licence declares a Reserved Font Name.')
$out.Add('- `assets/fonts/DepartureMono-Regular.otf`: Departure Mono, MIT licence')
$out.Add('  (`LICENSE-DepartureMono.txt`).')
$out.Add('- `assets/icon.ico`: generated from the app own mark.')
$out.Add('')
$out.Add('## Bundled programs')
$out.Add('')
$out.Add('The Windows installer and portable zip ship `ffmpeg.exe`, an unmodified')
$out.Add('official **LGPL** build of FFmpeg (LGPL-2.1-or-later). MusicConverter runs')
$out.Add('it as a separate child process and does not link against it. The full')
$out.Add('licence text is in `installer/COPYING.LGPLv2.1`; the version, hashes and')
$out.Add('the written source offer are described in [SOURCE-OFFER.md](SOURCE-OFFER.md).')
$out.Add('The release build rejects any FFmpeg archive built with `--enable-gpl` or')
$out.Add('`--enable-nonfree`.')
$out.Add('')

[System.IO.File]::WriteAllLines((Join-Path $root 'THIRD_PARTY.md'), $out)
Write-Output ('wrote THIRD_PARTY.md with ' + $rows.Count + ' crates')
