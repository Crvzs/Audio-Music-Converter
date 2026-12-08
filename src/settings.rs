//! Saving the user's settings between runs.
//!
//! The original keeps its preferences in the registry under
//! `Software\Illustrate\dBpoweramp` (string at `0x140125910`, written with
//! `RegSetValueExW` / read with `RegQueryValueExW`). This rebuild is portable
//! and has no registry code, so it writes the same kind of thing — the output
//! folder and the naming template — to one JSON file in the user's config
//! folder instead. The choice of storage is ours; the set of settings and their
//! defaults come from the original (see MECHANICS.md).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::converter::AudioFormat;
use crate::naming::NamingTemplate;
use crate::{FormatOptions, DEFAULT_NAMING_TEMPLATE};

/// The original's default template, used when a settings file has no template.
fn default_template() -> String {
    DEFAULT_NAMING_TEMPLATE.to_string()
}

/// The name of the file the settings live in.
pub const SETTINGS_FILE_NAME: &str = "settings.json";

/// Everything that should be remembered from one run to the next.
///
/// Every field has a `#[serde(default)]` so a settings file written by an older
/// build (or hand-edited and missing a key) still loads instead of failing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedSettings {
    /// Where converted files are written. `None` means "use the default", which
    /// is what the app does on first run.
    #[serde(default)]
    pub output_dir: Option<PathBuf>,

    /// The naming template exactly as the user typed it, not the parsed form:
    /// this keeps any text the parser tolerates but normalises, so reopening the
    /// editor shows what was written.
    ///
    /// `default = "default_template"` and not a bare `#[serde(default)]`: on a
    /// `String` that would supply an *empty* template to a settings file that
    /// lacks the key, silently blanking the naming scheme.
    #[serde(default = "default_template")]
    pub naming_template: String,

    #[serde(default)]
    pub selected_format: Option<AudioFormat>,

    #[serde(default)]
    pub format_options: Option<FormatOptions>,

    /// `Converter::max_parallel` — how many files convert at once.
    #[serde(default)]
    pub max_parallel: Option<usize>,

    /// The FFmpeg the app should use. `None` means "find it again at startup".
    #[serde(default)]
    pub ffmpeg_path: Option<PathBuf>,

    /// Width of the left rail in logical pixels. `None` means the design width.
    #[serde(default)]
    pub rail_width: Option<f32>,

    /// What to do when an output file already exists.
    #[serde(default)]
    pub overwrite_policy: Option<crate::converter::OverwritePolicy>,

    /// Last window size in logical pixels, restored on the next run.
    #[serde(default)]
    pub window_size: Option<[f32; 2]>,
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            output_dir: None,
            naming_template: default_template(),
            selected_format: None,
            format_options: None,
            max_parallel: None,
            ffmpeg_path: None,
            rail_width: None,
            overwrite_policy: None,
            window_size: None,
        }
    }
}

impl PersistedSettings {
    /// The template to use, falling back to the original's default when the
    /// saved text does not parse (a corrupted or half-written file must not
    /// stop the app from opening).
    pub fn template_or_default(&self) -> NamingTemplate {
        NamingTemplate::parse(&self.naming_template)
            .or_else(|_| NamingTemplate::parse(DEFAULT_NAMING_TEMPLATE))
            .unwrap_or_default()
    }
}

/// Where the settings file lives: the platform's config folder, e.g.
/// `%APPDATA%\musicconverter\MusicConverter\settings.json` on Windows.
pub fn settings_path() -> Option<PathBuf> {
    directories::ProjectDirs::from("com", "musicconverter", "MusicConverter")
        .map(|dirs| dirs.config_dir().join(SETTINGS_FILE_NAME))
}

/// Read the settings, or `None` when there is no file yet (first run) or it
/// cannot be understood. A broken file is never fatal: the caller gets the
/// defaults and the app still opens.
pub fn load() -> Option<PersistedSettings> {
    settings_path().and_then(|path| load_from(&path).ok().flatten())
}

/// `load` against a chosen file, so tests need not touch the real config folder.
pub fn load_from(path: &Path) -> Result<Option<PersistedSettings>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("could not read {}", path.display())),
    };

    match serde_json::from_str::<PersistedSettings>(&text) {
        Ok(settings) => Ok(Some(settings)),
        // A corrupt file is reported but not fatal; the caller uses defaults.
        Err(e) => Err(e).with_context(|| format!("could not parse {}", path.display())),
    }
}

/// Write the settings, creating the config folder if needed.
///
/// Written to a temporary file and then renamed, so a crash or a full disk
/// mid-write leaves the previous good settings in place rather than a truncated
/// file the next run cannot read.
pub fn save(settings: &PersistedSettings) -> Result<()> {
    let path = settings_path().context("no config folder on this system")?;
    save_to(&path, settings)
}

/// `save` to a chosen file, so tests need not touch the real config folder.
pub fn save_to(path: &Path, settings: &PersistedSettings) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("could not create {}", parent.display()))?;
    }

    let json = serde_json::to_string_pretty(settings).context("could not encode the settings")?;

    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, json).with_context(|| format!("could not write {}", temp.display()))?;
    std::fs::rename(&temp, path)
        .with_context(|| format!("could not replace {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mc_settings_test_{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    /// The whole point of the feature: what was written comes back unchanged.
    #[test]
    fn output_dir_and_template_survive_a_save_and_reload() {
        let dir = temp_dir("roundtrip");
        let path = dir.join(SETTINGS_FILE_NAME);

        let written = PersistedSettings {
            output_dir: Some(PathBuf::from(r"D:\Music\Converted")),
            naming_template: r"[MAXLENGTH]60,[track] [artist] - [title][]".to_string(),
            selected_format: Some(AudioFormat::Mp3),
            format_options: None,
            max_parallel: Some(4),
            ffmpeg_path: Some(PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe")),
            rail_width: Some(296.0),
            overwrite_policy: Some(crate::converter::OverwritePolicy::Replace),
            window_size: Some([1440.0, 900.0]),
        };

        save_to(&path, &written).expect("save");
        let read = load_from(&path).expect("load").expect("a file was written");

        assert_eq!(read.output_dir, written.output_dir);
        assert_eq!(read.naming_template, written.naming_template);
        assert_eq!(read.selected_format, Some(AudioFormat::Mp3));
        assert_eq!(read.max_parallel, Some(4));
        assert_eq!(read.ffmpeg_path, written.ffmpeg_path);
        assert_eq!(read.rail_width, Some(296.0));
        assert_eq!(
            read.overwrite_policy,
            Some(crate::converter::OverwritePolicy::Replace)
        );
        assert_eq!(read.window_size, Some([1440.0, 900.0]));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Reopening must not silently revert to the original's default template.
    #[test]
    fn a_custom_template_is_not_replaced_by_the_default() {
        let dir = temp_dir("custom_template");
        let path = dir.join(SETTINGS_FILE_NAME);
        let custom = r"[MAXLENGTH]60,[track] [artist] - [title][]";

        let written = PersistedSettings {
            naming_template: custom.to_string(),
            ..Default::default()
        };
        save_to(&path, &written).expect("save");
        let read = load_from(&path).expect("load").expect("file");

        assert_eq!(read.naming_template, custom);
        assert_ne!(read.naming_template, DEFAULT_NAMING_TEMPLATE);
        assert_eq!(read.template_or_default().raw, custom);

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// No file yet is a normal first run, not an error.
    #[test]
    fn a_missing_file_loads_as_none() {
        let dir = temp_dir("missing");
        let path = dir.join(SETTINGS_FILE_NAME);
        assert!(load_from(&path).expect("load").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A damaged file must not stop the app opening; it falls back to defaults.
    #[test]
    fn a_corrupt_file_is_reported_and_falls_back_to_the_default_template() {
        let dir = temp_dir("corrupt");
        let path = dir.join(SETTINGS_FILE_NAME);
        std::fs::write(&path, "{ this is not json").expect("write");

        assert!(load_from(&path).is_err());

        // Whatever happens, a usable template is still available.
        let fallback = PersistedSettings::default().template_or_default();
        assert_eq!(fallback.raw, DEFAULT_NAMING_TEMPLATE);

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An older settings file with a key missing still loads, keeping the rest.
    #[test]
    fn a_partial_file_keeps_the_keys_it_has() {
        let dir = temp_dir("partial");
        let path = dir.join(SETTINGS_FILE_NAME);
        std::fs::write(&path, r#"{"output_dir":"D:\\Out"}"#).expect("write");

        let read = load_from(&path).expect("load").expect("file");
        assert_eq!(read.output_dir, Some(PathBuf::from(r"D:\Out")));
        assert_eq!(read.naming_template, DEFAULT_NAMING_TEMPLATE);
        assert_eq!(read.max_parallel, None);
        assert_eq!(read.rail_width, None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Settings written before the MP3 bitrate mode existed must keep loading and
    /// keep doing exactly what they used to: constant bitrate.
    #[test]
    fn old_format_options_default_to_constant_bitrate() {
        use crate::converter::Mp3BitrateMode;

        let dir = temp_dir("old_format_options");
        let path = dir.join(SETTINGS_FILE_NAME);
        std::fs::write(
            &path,
            r#"{
                "format_options": {
                    "mp3_bitrate": 192,
                    "flac_compression": 5,
                    "ogg_quality": 6.0,
                    "aac_bitrate": 256,
                    "opus_bitrate": 192
                }
            }"#,
        )
        .expect("write");

        let read = load_from(&path).expect("load").expect("file");
        let options = read.format_options.expect("options survive");
        assert_eq!(options.mp3_mode, Mp3BitrateMode::Constant);
        assert_eq!(options.mp3_bitrate, 192);
        assert_eq!(options.mp3_vbr_quality, crate::MP3_VBR_QUALITY);
        assert_eq!(options.mp3_encoder_args().join(" "), "-b:a 192k");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The mode and quality must survive a round trip, not just the bitrate.
    #[test]
    fn the_mp3_mode_survives_a_save_and_reload() {
        use crate::converter::Mp3BitrateMode;

        let dir = temp_dir("mp3_mode");
        let path = dir.join(SETTINGS_FILE_NAME);
        let options = crate::FormatOptions {
            mp3_mode: Mp3BitrateMode::Variable,
            mp3_vbr_quality: 0,
            ..Default::default()
        };

        let written = PersistedSettings {
            format_options: Some(options),
            ..Default::default()
        };
        save_to(&path, &written).expect("save");

        let read = load_from(&path).expect("load").expect("file");
        let options = read.format_options.expect("options");
        assert_eq!(options.mp3_mode, Mp3BitrateMode::Variable);
        assert_eq!(options.mp3_vbr_quality, 0);

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Saving twice leaves one file, not a leftover temporary beside it.
    #[test]
    fn saving_leaves_no_temporary_file_behind() {
        let dir = temp_dir("no_temp");
        let path = dir.join(SETTINGS_FILE_NAME);

        save_to(&path, &PersistedSettings::default()).expect("first save");
        save_to(&path, &PersistedSettings::default()).expect("second save");

        assert!(path.exists());
        assert!(!path.with_extension("json.tmp").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The settings file has a home on every supported platform.
    #[test]
    fn the_settings_file_has_a_location() {
        let path = settings_path().expect("a config folder");
        assert!(path.ends_with(SETTINGS_FILE_NAME));
    }
}
