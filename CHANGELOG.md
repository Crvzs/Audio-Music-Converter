# Changelog

All notable changes are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[semantic versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.4] - 2026-12-08

### Changed

- Launching MusicConverter from Explorer, the Start menu or the installer no
  longer opens a console window. The release executable is now a GUI-subsystem
  binary. Command-line flags still print when the app is started from a terminal,
  and the release scripts capture `--check` output through redirected handles.

## [0.1.3] - 2026-12-08

### Fixed

- The app now starts on systems whose graphics driver only offers OpenGL 1.1:
  fresh virtual machines, Remote Desktop sessions and software-only adapters.
  Rendering goes through wgpu/Direct3D 12, which falls back to the Windows WARP
  software adapter. Those systems previously showed a console window that closed
  immediately, because the OpenGL context could not be created.
- A startup failure now shows an error dialog and writes a `crash.log` next to
  the settings file instead of the window flashing and disappearing.

### Changed

- The console window no longer stays open behind the app when it is launched
  from Explorer or the Start menu; command-line flags still work from a
  terminal.

## [0.1.2] - 2026-12-08

### Fixed

- The app and the installer no longer require the **Microsoft Visual C++
  2015-2022 Redistributable**. The MSVC C runtime is linked statically, so a
  clean Windows 10/11 installation can run MusicConverter with no prerequisite.
  Previously it failed to start with "VCRUNTIME140.dll was not found" on
  systems that had never installed another MSVC-built program.

## [0.1.1] - 2026-12-08

Dependency and tooling refresh. No user-facing behaviour changes.

### Changed

- `directories` 5.0.1 -> 6.0.0. The settings location is unchanged
  (`%APPDATA%\musicconverter\MusicConverter\config\settings.json`), verified by
  building the app with the new major and running `--check`.
- `walkdir` 2.5.1, `anyhow` 1.0.105, `regex` 1.13.2, `which` 8.0.7.
- CI: `actions/checkout` v7 and `softprops/action-gh-release` v3.

## [0.1.0] - 2026-12-07

First public release. A batch audio converter in the Observer OS skin, with a
clean-room reimplementation of dBpoweramp's naming-template language.

### Added

- Converts FLAC, MP3, WAV, OGG, AAC, Opus and ALAC through an external FFmpeg,
  several files at a time, with per-file progress and a cancellable queue.
- MP3 bitrate strategy per run: constant (CBR), variable (VBR, LAME V0–V9) or
  average (ABR).
- Overwrite policy for existing output files, defaulting to *skip* and reporting
  those files instead of replacing them.
- An FFmpeg preflight check: the window explains what is missing instead of
  failing every file one by one.
- Duplicate output paths inside one batch are suffixed rather than silently
  overwriting each other.
- Failures carry the last lines of FFmpeg's own error output.
- Naming templates with the recovered token set, a draft buffer that keeps
  invalid text, and live standard/compilation previews. The editor also has a
  block palette — quick presets plus click-to-insert tags, folder separators and
  `[MAXLENGTH]` / `[IFVALUE]` wrappers — so a template can be built without
  memorising the syntax.
- Drag and drop for files and folders, a session log you can save, an "open
  output folder" shortcut, and keyboard shortcuts (`Ctrl+O`, `Ctrl+Shift+O`,
  `Ctrl+Enter`, `Esc`, `Ctrl+,`).
- A resizable rail (224–400px), remembered window size, and per-user settings in
  one atomically written JSON file.
- A per-user Windows installer (Inno Setup, no administrator rights) and a
  portable zip, each bundling an LGPL FFmpeg so there is nothing else to
  install. The release job refuses to package a GPL FFmpeg build.
- `musicconverter.exe --check` reports the version, settings file and the exact
  FFmpeg it resolved, and exits non-zero when FFmpeg cannot run. The release
  build uses it to prove the staged app sees the bundled binary.
- The app looks for `ffmpeg.exe` beside its own executable before falling back
  to `PATH`, so the installed and portable builds work without touching the
  environment.
- Command-line startup: positional files/folders and `--output-dir` pre-load the
  window.
- Screenshot fixtures for every UI state (`--screenshot-state`), used to review
  layout changes without clicking through the app.
- Sheets (Settings, Naming template, About) close from a CLOSE button in their
  footer; there is no second title-bar X to lose track of.

### Changed

- Removed duplicate controls: the queue no longer repeats the rail's add-file
  buttons, and the rail no longer repeats Clear All or the naming-template
  entry, which live in the action bar and the output card respectively.
- Embedded Windows icon and version metadata, plus a multi-size `assets/icon.ico`.
- Release scaffolding: MIT licence, notices, third-party licence list, security
  and contributing guides, CI, dependabot and a tagged-release workflow.

### Notes

- Windows 10/11 is the supported platform. FFmpeg is required and is not
  bundled.
- No network access, telemetry or auto-update of any kind.
- This is an independent project. It is not affiliated with dBpoweramp or
  Illustrate; see [NOTICE](NOTICE).

### Security

- Converted output paths are now constrained to the chosen output folder. Tag
  text containing `..`, a drive prefix or an absolute path can no longer make a
  conversion write elsewhere (path traversal through crafted audio metadata).
  This is enforced in `naming::safe_output_path` and covered by tests.
- Log entries flatten control characters from tags and FFmpeg output, so a
  crafted value cannot forge extra lines in the session log.
- `serde_json` and `url` were updated for RUSTSEC-2026-0649/0650 and
  RUSTSEC-2026-0592; `cargo audit` reports no vulnerabilities.
- Removed seven unused direct dependencies, including the raw Win32 bindings.