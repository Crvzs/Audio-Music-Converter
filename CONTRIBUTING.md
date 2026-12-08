# Contributing

Thanks for taking a look. This is a small, single-binary desktop app, so the
bar for a change is "it makes the converter better without making it bigger".

## Before you start

- Rust **1.85** or newer; the project is Windows-first but the code builds
  elsewhere, it just has no window icon there.
- FFmpeg on your `PATH` (or `FFMPEG_PATH` set) if you want to run the
  conversion tests. Without it those tests skip.
- Read [`MECHANICS.md`](MECHANICS.md) before touching the naming engine. It
  records which behaviours are recovered from the original product and which
  are estimates; a change that contradicts it needs new evidence, not a
  preference.

## The checks CI runs

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release --bins
cargo build --release
```

All four must pass. `cargo fmt` is not optional: run `cargo fmt` before
committing.

## What to keep out of a pull request

- No new runtime dependencies without a sentence in the PR explaining why the
  standard library or an existing crate cannot do the job.
- No network calls, telemetry, auto-update or analytics. The app is local-only
  and that is a feature, not a stage.
- No decompiled or copied assets from dBpoweramp, and no code copied from
  anywhere without a compatible licence. See [`NOTICE`](NOTICE).
- No generated files: `target/`, `settings.json`, screenshots you took while
  poking at the UI (put those in the PR description instead).

## Commit style

Short imperative subject lines ("Fix the rail divider at wide widths"), a body
only when the *why* is not obvious. One topic per commit.

## Behaviour changes

If a change alters what the app writes to disk, what it passes to FFmpeg, or
what a recovered string says, say so in the PR and update `MECHANICS.md` or the
tests in the same change. The recovered strings are pinned by tests on purpose:
`Clear All`, `Clear All?`, the flag value `36`, the 61 validator strings and the
default template should not drift silently.

## Adding a screenshot fixture

`--screenshot-state` has one fixture per UI state so layout changes can be
reviewed without clicking through the app. If you add a surface, add a fixture
(`src/main.rs`, `setup_screenshot_state`) and list it in the README.

## Cutting a release

1. Bump `version` in `Cargo.toml` and add a CHANGELOG entry.
2. Build the artifacts locally to check them:

   ```powershell
   powershell -File scripts/build-release.ps1
   ```

   This needs Inno Setup 6 and downloads an LGPL FFmpeg build on first use
   (cached in `target/ffmpeg-cache`). It refuses to package a GPL build.
3. Tag and push: `git tag v0.1.1 && git push origin v0.1.1`. The release
   workflow repeats the same build, checks that the tag matches `Cargo.toml`,
   and attaches the installer, portable zip and checksums to a draft release.
4. Publish the draft, then optionally generate a winget submission. Download the
   published `setup.exe` and pass it explicitly so the manifest hash matches the
   asset (the generated files are gitignored):

   ```powershell
   powershell -File scripts/winget-manifest.ps1 `
     -SetupExe .\musicconverter-0.1.1-setup.exe
   ```

   Then open a PR against `microsoft/winget-pkgs` with the generated folder.

Never commit `dist/` or a downloaded `ffmpeg.exe`: the release job records the
exact FFmpeg version and hashes in `licenses/FFMPEG-BUILD.txt` instead.

## Licence of contributions

By opening a pull request you agree that your contribution is licensed under
the MIT licence used by this repository (see [`LICENSE`](LICENSE)).