# Security policy

## What this application does with your machine

- It reads the audio files you add and writes converted files to the folder you
  choose.
- It runs **one external program**: the `ffmpeg` binary you configure. Nothing
  else is executed, and arguments are passed as a list (never through a shell).
- It stores your preferences in a single JSON file under your user config
  directory (on Windows, `%APPDATA%\musicconverter\MusicConverter\config\settings.json`).
- It makes **no network connections** and sends **no telemetry**. There is no
  auto-update, no crash reporting and no analytics.

## Reporting a vulnerability

Please open a private security advisory on the GitHub repository
("Security" â†’ "Report a vulnerability") rather than a public issue, and include:

- the version (`musicconverter --version`),
- what you did, and what happened,
- the smallest input that reproduces it, if the problem is in parsing or file
  handling.

You can expect an acknowledgement within a few days. Because this is a
single-author hobby project, there is no formal SLA and no bug bounty.

## Scope

In scope: memory-safety-adjacent panics, path traversal or file writes outside
the chosen output folder, command injection into the FFmpeg invocation, and
settings-file handling that could execute code.

Out of scope: vulnerabilities in FFmpeg itself (report those upstream), and
anything that requires an attacker to already control the user's account or
filesystem.

## Trust boundaries, by design

- **Audio metadata is untrusted input.** Tag text is used to build file names,
  so it is scrubbed of invalid filename characters and every rendered path is
  rebuilt by `naming::safe_output_path`, which drops `.`/`..`, drive and UNC
  prefixes and refuses to return a path outside the selected output directory.
- **FFmpeg is invoked without a shell**, with each argument passed separately;
  no tag or filename is ever concatenated into a command string.
- **Settings are read from the user's own profile only**, parsed with
  `serde_json`, and a malformed file is ignored rather than fatal. Nothing in
  settings is executed.
- **No network stack is linked.** The only outbound action is opening the
  credit link (`https://crvzs.xyz`) in the browser when the user clicks it.

## Dependency advisories

`cargo audit` is part of the release checklist and reports no vulnerabilities.
It does report a few `unmaintained` warnings for transitive crates (`paste`,
`ttf-parser`, Linux-only `zbus`/`zvariant`) and `chrono`; none has an advisory
with a reachable effect in this application.

## Supported versions

Only the latest release is supported. Fixes are published as a new tagged
release; there are no backports to older versions.