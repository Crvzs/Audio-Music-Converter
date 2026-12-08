# MusicConverter

A batch audio file converter for Windows, written in Rust and dressed as
**Observer OS** - a rail, an observation deck, a terminal log and a paper
footer. Pick a folder of audio, choose a format, and it converts in parallel
with progress, a per-file log and a cancellable queue.

![The loaded window](docs/loaded.png)

![The naming-template palette](docs/naming.png)

It reproduces the naming-template behaviour of dBpoweramp's Music Converter.
The rules it follows - the token language, the invalid-character set, the
confirmation dialogs - were recovered by observation and are documented, with
their evidence, in [`MECHANICS.md`](MECHANICS.md) and
[`mechanics.json`](mechanics.json). Anything that could **not** be recovered is
marked as an estimate rather than presented as fact.

> **Independence.** This is a clean-room project. It is not affiliated with,
> endorsed by or connected to dBpoweramp or Illustrate, and contains none of
> their code or assets. See [`NOTICE`](NOTICE).

## Features

- Reads tags and duration from MP3, FLAC, WAV, OGG/Vorbis and AAC through
  [symphonia](https://crates.io/crates/symphonia).
- Converts with an external FFmpeg process, several files at a time.
- Outputs FLAC, MP3, WAV, OGG, AAC, Opus and ALAC.
- **MP3 bitrate strategy**: constant (CBR), variable (VBR, LAME V0-V9) or
  average (ABR), chosen per run.
- **Overwrite policy**: keep an existing file and mark it *skipped* (default),
  or replace it.
- Naming templates with the original's token set, e.g.
  `[MAXLENGTH]80,[track] [artist] - [title][]`, with a live preview and a
  block palette: four quick presets, click-to-insert tags, folder separators and
  `[MAXLENGTH]` / `[IFVALUE]` wrappers.
- Warns instead of failing silently when a template has no dynamic token.
- Duplicate output names within one batch are suffixed rather than overwritten.
- Failure messages carry the last few lines of FFmpeg's own error output.
- Drag and drop, per-file status, a session log you can save, and an
  "open output folder" shortcut.
- The rail is resizable and the window remembers its size.
- A per-user Windows installer and a portable zip, each bundling an LGPL
  FFmpeg, so there is nothing else to install.

## Requirements

- **Windows 10/11, 64-bit.** The UI and the settings location assume Windows;
  the code builds elsewhere but is not tested there.
- **FFmpeg.** The packaged installer and portable zip bundle an LGPL build, so
  nothing else is needed. Running from source, or using your own copy, means
  FFmpeg must be on `PATH` or pointed at in Settings:

  ```powershell
  winget install Gyan.FFmpeg
  ```

- Nothing else: no runtime, no service, no network access, and no Visual C++
  redistributable to install (the C runtime is linked statically).

## Install (recommended)

Download from the [Releases page](https://github.com/Crvzs/Audio-Music-Converter/releases):

- **`musicconverter-<version>-setup.exe`** - per-user installer, no
  administrator rights. Installs to `%LOCALAPPDATA%\Programs\MusicConverter`,
  adds Start Menu (and optional desktop) shortcuts, and bundles everything
  needed, **FFmpeg included**. No network access, no PATH changes.
- **`musicconverter-<version>-portable-x64.zip`** - unzip anywhere and run
  `musicconverter.exe`. Same contents, no installer.

The Windows builds are unsigned, so SmartScreen may show "Windows protected your
PC" on first launch. That is expected for a hobby project: choose
**More info -> Run anyway**, or use the portable zip. Downloads can be verified
against the `SHA256SUMS.txt` published with each release.

Uninstalling asks whether to keep your settings; they live in your own
`%APPDATA%` either way.

## Run from source

```powershell
cargo run --release
```

Building from source needs FFmpeg on `PATH` (or `FFMPEG_PATH`); the packaged
releases already carry it.

### Command line

```powershell
musicconverter.exe --output-dir D:\Library song.flac album\
```

Positional paths (files or folders) are loaded into the app, and
`--output-dir` sets the destination. The window still opens.

`musicconverter.exe --check` prints the version, the settings file and the
FFmpeg it resolved, then exits (status 1 if FFmpeg is missing). It is useful for
support and for the release smoke test.

`--screenshot <file> --screenshot-state <state>` renders one deterministic frame
and exits, which is how the images in this README were produced.

### Keyboard

| Shortcut | Action |
|---|---|
| `Ctrl+O` | Add files |
| `Ctrl+Shift+O` | Add folder |
| `Ctrl+Enter` | Start conversion |
| `Esc` | Cancel the run, or close the open sheet |
| `Ctrl+,` | Settings |
| `Tab` / `Shift+Tab` | Move between controls |

## Configuration

![Settings](docs/settings.png)

Everything lives in one JSON file, written atomically:

- Windows: `%APPDATA%\musicconverter\MusicConverter\config\settings.json`

It holds the output folder, naming template, default format, encoder options,
overwrite policy, worker count, FFmpeg path, rail width and window size. Delete
it to return to defaults. A damaged file is logged and ignored, never fatal.

`FFMPEG_PATH` in the process environment is honoured on first run, which is
useful for portable setups. There is no `.env` loading and no other environment
variable.

## Privacy

Local only. No telemetry, no analytics, no update check, no network calls of any
kind. The only external program executed is the bundled or configured FFmpeg.
See [`SECURITY.md`](SECURITY.md).

## Format support and limits

| Input | Extension |
|---|---|
| FLAC, MP3, WAV, OGG/Vorbis, AAC | `.flac` `.mp3` `.wav` `.ogg` `.oga` `.m4a` `.aac` |
| Also accepted (tags may be empty) | `.opus` `.wma` `.aiff` `.aif` |

- `wma` and `aiff` convert correctly but their tags are not read, so template
  tokens such as `[artist]` fall back to defaults for those files.
- Paths longer than the Windows 260-character limit are not handled specially.
- A conversion that fails leaves no partial file behind beyond whatever FFmpeg
  had written before exiting.

## Development

```powershell
cargo test --release --bins
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo audit
```

Tests that convert real audio use `test_input.*`. When those files are missing
the suite synthesises a short tone with FFmpeg instead, so a bare checkout still
exercises the conversion path; without FFmpeg at all those tests skip. The
committed samples are five-second FFmpeg-generated tones - no third-party
recordings - and `scripts/make-test-media.ps1` regenerates them.

Visual states can be captured without clicking through the app:

```powershell
cargo run -- --screenshot docs/loaded.png --screenshot-state loaded
cargo run -- --screenshot docs/settings.png --screenshot-state settings
```

States: `empty`, `loaded`, `running`, `done`, `skipped`, `noffmpeg`, `settings`,
`naming`, `confirm`, `about`, `log`, `footer`, `mp3`, `mp3vbr`, `mp3abr`,
`rail`, `railmin`, `railmax`.

### Building the release artifacts

```powershell
powershell -File scripts/build-release.ps1
```

This builds the app, downloads a pinned **LGPL** FFmpeg build (refusing a GPL
one), stages the licence texts, compiles the installer with Inno Setup and
writes `dist/` with:

- `musicconverter-<version>-setup.exe` (per-user installer)
- `musicconverter-<version>-portable-x64.zip`
- `SHA256SUMS.txt`

Inno Setup 6 must be installed (`winget install JRSoftware.InnoSetup`). The
downloaded FFmpeg is cached under `dist/cache`, which is ignored by git.

```
Audio-Music-Converter/
|-- src/
|   |-- main.rs               app state, per-frame update loop, startup
|   |-- converter.rs          FFmpeg process management, queue, progress
|   |-- naming.rs             template parser, token set, path sanitising
|   |-- metadata.rs           tag and duration extraction
|   |-- settings.rs           settings persistence
|   |-- theme.rs              palette, fonts, widget painters, app icon
|   `-- ui/                   menu strip, rail, panels, windows, footer
|-- assets/fonts/             bundled Fraunces, Archivo and Departure Mono
|-- docs/                     screenshots used by this README
|-- installer/                Inno Setup script and licence texts
|-- scripts/                  release build, test media, third-party list
|-- build.rs                  embeds the Windows icon and version metadata
|-- MECHANICS.md              recovered behaviour, with addresses and evidence
|-- NOTICE                    provenance, trademarks, font and design credits
|-- SOURCE-OFFER.md           source offer for the bundled FFmpeg
|-- THIRD_PARTY.md            every crate in the shipped binary, with licences
`-- mechanics.json            the recovered values in machine-readable form
```

## Legal

- Code: MIT, see [`LICENSE`](LICENSE).
- Bundled FFmpeg (LGPL) and its source offer: [`SOURCE-OFFER.md`](SOURCE-OFFER.md).
- Provenance, trademarks and bundled-asset licences: [`NOTICE`](NOTICE).
- Crates: [`THIRD_PARTY.md`](THIRD_PARTY.md).
- The interface is a pastiche of [crvzs.xyz](https://crvzs.xyz), credited in the
  app's rail and footer.

Contributions are welcome; read [`CONTRIBUTING.md`](CONTRIBUTING.md) first.
Found a security problem? [`SECURITY.md`](SECURITY.md) explains how to report it
privately.