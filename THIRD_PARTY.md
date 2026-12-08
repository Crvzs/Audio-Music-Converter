# Third-party licences

MusicConverter itself is MIT licensed (see [LICENSE](LICENSE)). It is built
from the crates below, each under its own licence. This list is generated
from `Cargo.lock` restricted to the Windows build, so it matches the binary
that is published. Regenerate it after dependency changes:

```powershell
powershell -File scripts/third-party.ps1
```

| Crate | Version | Licence |
|---|---|---|
| `epaint_default_fonts` | 0.32.3 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| `adler2` | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| `ab_glyph` | 0.2.32 | Apache-2.0 |
| `ab_glyph_rasterizer` | 0.1.10 | Apache-2.0 |
| `accesskit_winit` | 0.27.0 | Apache-2.0 |
| `gl_generator` | 0.14.0 | Apache-2.0 |
| `glutin` | 0.32.3 | Apache-2.0 |
| `glutin_egl_sys` | 0.7.1 | Apache-2.0 |
| `glutin_wgl_sys` | 0.6.1 | Apache-2.0 |
| `khronos_api` | 3.1.0 | Apache-2.0 |
| `owned_ttf_parser` | 0.25.1 | Apache-2.0 |
| `winit` | 0.30.13 | Apache-2.0 |
| `dpi` | 0.1.2 | Apache-2.0 AND MIT |
| `autocfg` | 1.5.1 | Apache-2.0 OR MIT |
| `idna_adapter` | 1.2.2 | Apache-2.0 OR MIT |
| `nohash-hasher` | 0.2.0 | Apache-2.0 OR MIT |
| `pin-project-lite` | 0.2.19 | Apache-2.0 OR MIT |
| `utf_types` | 1.0.0 | Apache-2.0 OR MIT |
| `utf8_iter` | 1.1.0 | Apache-2.0 OR MIT |
| `utf8parse` | 0.2.2 | Apache-2.0 OR MIT |
| `zerocopy` | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT |
| `moxcms` | 0.8.1 | BSD-3-Clause OR Apache-2.0 |
| `pxfm` | 0.1.30 | BSD-3-Clause OR Apache-2.0 |
| `clipboard-win` | 5.4.3 | BSL-1.0 |
| `error-code` | 3.4.0 | BSL-1.0 |
| `libloading` | 0.8.9 | ISC |
| `bytes` | 1.12.1 | MIT |
| `cfg_aliases` | 0.2.2 | MIT |
| `extended` | 0.1.0 | MIT |
| `glutin-winit` | 0.5.0 | MIT |
| `memoffset` | 0.9.1 | MIT |
| `mio` | 1.2.4 | MIT |
| `rfd` | 0.15.4 | MIT |
| `simd-adler32` | 0.3.10 | MIT |
| `strsim` | 0.11.1 | MIT |
| `synstructure` | 0.14.0 | MIT |
| `tokio` | 1.54.1 | MIT |
| `tokio-macros` | 2.7.2 | MIT |
| `tracing` | 0.1.44 | MIT |
| `tracing-core` | 0.1.36 | MIT |
| `which` | 8.0.6 | MIT |
| `winnow` | 1.0.5 | MIT |
| `winresource` | 0.1.34 | MIT |
| `xml-rs` | 0.8.29 | MIT |
| `zmij` | 1.0.23 | MIT |
| `accesskit` | 0.19.0 | MIT OR Apache-2.0 |
| `accesskit_consumer` | 0.28.0 | MIT OR Apache-2.0 |
| `accesskit_windows` | 0.27.0 | MIT OR Apache-2.0 |
| `ahash` | 0.8.12 | MIT OR Apache-2.0 |
| `anstream` | 1.0.0 | MIT OR Apache-2.0 |
| `anstyle` | 1.0.14 | MIT OR Apache-2.0 |
| `anstyle-parse` | 1.0.0 | MIT OR Apache-2.0 |
| `anstyle-query` | 1.1.5 | MIT OR Apache-2.0 |
| `anstyle-wincon` | 3.0.11 | MIT OR Apache-2.0 |
| `anyhow` | 1.0.104 | MIT OR Apache-2.0 |
| `arboard` | 3.7.0 | MIT OR Apache-2.0 |
| `bitflags` | 2.13.2 | MIT OR Apache-2.0 |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 |
| `chrono` | 0.4.45 | MIT OR Apache-2.0 |
| `clap` | 4.6.7 | MIT OR Apache-2.0 |
| `clap_builder` | 4.6.7 | MIT OR Apache-2.0 |
| `clap_derive` | 4.6.7 | MIT OR Apache-2.0 |
| `clap_lex` | 1.1.1 | MIT OR Apache-2.0 |
| `colorchoice` | 1.0.5 | MIT OR Apache-2.0 |
| `crc32fast` | 1.5.5 | MIT OR Apache-2.0 |
| `directories` | 5.0.1 | MIT OR Apache-2.0 |
| `dirs-sys` | 0.4.1 | MIT OR Apache-2.0 |
| `displaydoc` | 0.2.7 | MIT OR Apache-2.0 |
| `document-features` | 0.2.12 | MIT OR Apache-2.0 |
| `ecolor` | 0.32.3 | MIT OR Apache-2.0 |
| `eframe` | 0.32.3 | MIT OR Apache-2.0 |
| `egui` | 0.32.3 | MIT OR Apache-2.0 |
| `egui_glow` | 0.32.3 | MIT OR Apache-2.0 |
| `egui-winit` | 0.32.3 | MIT OR Apache-2.0 |
| `emath` | 0.32.3 | MIT OR Apache-2.0 |
| `epaint` | 0.32.3 | MIT OR Apache-2.0 |
| `fdeflate` | 0.3.7 | MIT OR Apache-2.0 |
| `flate2` | 1.1.11 | MIT OR Apache-2.0 |
| `form_urlencoded` | 1.2.3 | MIT OR Apache-2.0 |
| `hashbrown` | 0.15.5 | MIT OR Apache-2.0 |
| `heck` | 0.5.0 | MIT OR Apache-2.0 |
| `idna` | 1.1.0 | MIT OR Apache-2.0 |
| `image` | 0.25.10 | MIT OR Apache-2.0 |
| `is_terminal_polyfill` | 1.70.2 | MIT OR Apache-2.0 |
| `itoa` | 1.0.19 | MIT OR Apache-2.0 |
| `lazy_static` | 1.5.1 | MIT OR Apache-2.0 |
| `litrs` | 1.0.1 | MIT OR Apache-2.0 |
| `lock_api` | 0.4.14 | MIT OR Apache-2.0 |
| `log` | 0.4.35 | MIT OR Apache-2.0 |
| `num_cpus` | 1.17.0 | MIT OR Apache-2.0 |
| `num-complex` | 0.4.6 | MIT OR Apache-2.0 |
| `num-integer` | 0.1.47 | MIT OR Apache-2.0 |
| `num-traits` | 0.2.19 | MIT OR Apache-2.0 |
| `once_cell` | 1.21.4 | MIT OR Apache-2.0 |
| `once_cell_polyfill` | 1.70.2 | MIT OR Apache-2.0 |
| `parking_lot` | 0.12.5 | MIT OR Apache-2.0 |
| `parking_lot_core` | 0.9.12 | MIT OR Apache-2.0 |
| `percent-encoding` | 2.3.2 | MIT OR Apache-2.0 |
| `png` | 0.18.1 | MIT OR Apache-2.0 |
| `primal-check` | 0.3.4 | MIT OR Apache-2.0 |
| `proc-macro2` | 1.0.107 | MIT OR Apache-2.0 |
| `profiling` | 1.0.18 | MIT OR Apache-2.0 |
| `quote` | 1.0.47 | MIT OR Apache-2.0 |
| `regex` | 1.13.1 | MIT OR Apache-2.0 |
| `regex-automata` | 0.4.18 | MIT OR Apache-2.0 |
| `regex-lite` | 0.1.9 | MIT OR Apache-2.0 |
| `regex-syntax` | 0.8.11 | MIT OR Apache-2.0 |
| `rustfft` | 6.4.1 | MIT OR Apache-2.0 |
| `scopeguard` | 1.2.0 | MIT OR Apache-2.0 |
| `serde` | 1.0.229 | MIT OR Apache-2.0 |
| `serde_core` | 1.0.229 | MIT OR Apache-2.0 |
| `serde_derive` | 1.0.229 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 |
| `serde_spanned` | 1.1.3 | MIT OR Apache-2.0 |
| `smallvec` | 1.16.5 | MIT OR Apache-2.0 |
| `smol_str` | 0.2.2 | MIT OR Apache-2.0 |
| `socket2` | 0.6.5 | MIT OR Apache-2.0 |
| `stable_deref_trait` | 1.2.1 | MIT OR Apache-2.0 |
| `static_assertions` | 1.1.0 | MIT OR Apache-2.0 |
| `strength_reduce` | 0.2.4 | MIT OR Apache-2.0 |
| `syn` | 2.0.119 | MIT OR Apache-2.0 |
| `syn` | 3.0.10 | MIT OR Apache-2.0 |
| `toml` | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_datetime` | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_parser` | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| `transpose` | 0.2.3 | MIT OR Apache-2.0 |
| `ttf-parser` | 0.25.1 | MIT OR Apache-2.0 |
| `unicode-segmentation` | 1.13.3 | MIT OR Apache-2.0 |
| `url` | 2.5.9 | MIT OR Apache-2.0 |
| `webbrowser` | 1.2.7 | MIT OR Apache-2.0 |
| `web-time` | 1.1.0 | MIT OR Apache-2.0 |
| `windows` | 0.61.3 | MIT OR Apache-2.0 |
| `windows_x86_64_msvc` | 0.52.6 | MIT OR Apache-2.0 |
| `windows_x86_64_msvc` | 0.48.5 | MIT OR Apache-2.0 |
| `windows-collections` | 0.2.0 | MIT OR Apache-2.0 |
| `windows-core` | 0.61.2 | MIT OR Apache-2.0 |
| `windows-future` | 0.2.1 | MIT OR Apache-2.0 |
| `windows-implement` | 0.60.2 | MIT OR Apache-2.0 |
| `windows-interface` | 0.59.3 | MIT OR Apache-2.0 |
| `windows-link` | 0.1.3 | MIT OR Apache-2.0 |
| `windows-link` | 0.2.1 | MIT OR Apache-2.0 |
| `windows-numerics` | 0.2.0 | MIT OR Apache-2.0 |
| `windows-result` | 0.3.4 | MIT OR Apache-2.0 |
| `windows-strings` | 0.4.2 | MIT OR Apache-2.0 |
| `windows-sys` | 0.59.0 | MIT OR Apache-2.0 |
| `windows-sys` | 0.61.2 | MIT OR Apache-2.0 |
| `windows-sys` | 0.48.0 | MIT OR Apache-2.0 |
| `windows-sys` | 0.52.0 | MIT OR Apache-2.0 |
| `windows-targets` | 0.48.5 | MIT OR Apache-2.0 |
| `windows-targets` | 0.52.6 | MIT OR Apache-2.0 |
| `windows-threading` | 0.1.0 | MIT OR Apache-2.0 |
| `cursor-icon` | 1.2.0 | MIT OR Apache-2.0 OR Zlib |
| `glow` | 0.16.0 | MIT OR Apache-2.0 OR Zlib |
| `raw-window-handle` | 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| `miniz_oxide` | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| `miniz_oxide` | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| `version_check` | 0.9.5 | MIT/Apache-2.0 |
| `winapi` | 0.3.9 | MIT/Apache-2.0 |
| `option-ext` | 0.2.0 | MPL-2.0 |
| `symphonia` | 0.6.1 | MPL-2.0 |
| `symphonia-bundle-flac` | 0.6.1 | MPL-2.0 |
| `symphonia-bundle-mp3` | 0.6.1 | MPL-2.0 |
| `symphonia-codec-aac` | 0.6.1 | MPL-2.0 |
| `symphonia-codec-adpcm` | 0.6.1 | MPL-2.0 |
| `symphonia-codec-pcm` | 0.6.1 | MPL-2.0 |
| `symphonia-codec-vorbis` | 0.6.1 | MPL-2.0 |
| `symphonia-common` | 0.6.1 | MPL-2.0 |
| `symphonia-core` | 0.6.1 | MPL-2.0 |
| `symphonia-format-mkv` | 0.6.1 | MPL-2.0 |
| `symphonia-format-ogg` | 0.6.1 | MPL-2.0 |
| `symphonia-format-riff` | 0.6.1 | MPL-2.0 |
| `symphonia-metadata` | 0.6.1 | MPL-2.0 |
| `icu_collections` | 2.4.0 | Unicode-3.0 |
| `icu_locale_core` | 2.4.0 | Unicode-3.0 |
| `icu_normalizer` | 2.4.0 | Unicode-3.0 |
| `icu_normalizer_data` | 2.4.0 | Unicode-3.0 |
| `icu_properties` | 2.4.0 | Unicode-3.0 |
| `icu_properties_data` | 2.4.0 | Unicode-3.0 |
| `icu_provider` | 2.4.0 | Unicode-3.0 |
| `litemap` | 0.8.3 | Unicode-3.0 |
| `potential_utf` | 0.1.6 | Unicode-3.0 |
| `tinystr` | 0.8.5 | Unicode-3.0 |
| `writeable` | 0.6.4 | Unicode-3.0 |
| `yoke` | 0.8.4 | Unicode-3.0 |
| `yoke-derive` | 0.8.4 | Unicode-3.0 |
| `zerofrom` | 0.1.8 | Unicode-3.0 |
| `zerofrom-derive` | 0.1.8 | Unicode-3.0 |
| `zerotrie` | 0.2.5 | Unicode-3.0 |
| `zerovec` | 0.11.9 | Unicode-3.0 |
| `zerovec-derive` | 0.11.7 | Unicode-3.0 |
| `aho-corasick` | 1.1.5 | Unlicense OR MIT |
| `byteorder-lite` | 0.1.0 | Unlicense OR MIT |
| `memchr` | 2.8.3 | Unlicense OR MIT |
| `winapi-util` | 0.1.11 | Unlicense OR MIT |
| `same-file` | 1.0.6 | Unlicense/MIT |
| `walkdir` | 2.5.0 | Unlicense/MIT |
| `foldhash` | 0.1.5 | Zlib |
| `bytemuck` | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| `bytemuck_derive` | 1.12.1 | Zlib OR Apache-2.0 OR MIT |

## Bundled assets

- `assets/fonts/Fraunces-Display.ttf`, `assets/fonts/Archivo-Regular.ttf`:
  static instances generated from the upstream Fraunces and Archivo variable
  fonts, both under the SIL Open Font License 1.1 (`OFL-*.txt` beside them).
  Neither upstream licence declares a Reserved Font Name.
- `assets/fonts/DepartureMono-Regular.otf`: Departure Mono, MIT licence
  (`LICENSE-DepartureMono.txt`).
- `assets/icon.ico`: generated from the app own mark.

## Bundled programs

The Windows installer and portable zip ship `ffmpeg.exe`, an unmodified
official **LGPL** build of FFmpeg (LGPL-2.1-or-later). MusicConverter runs
it as a separate child process and does not link against it. The full
licence text is in `installer/COPYING.LGPLv2.1`; the version, hashes and
the written source offer are described in [SOURCE-OFFER.md](SOURCE-OFFER.md).
The release build rejects any FFmpeg archive built with `--enable-gpl` or
`--enable-nonfree`.

