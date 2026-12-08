// Music Converter - Rust/egui audio converter app
// Accepts drag-and-drop input files, converts using FFmpeg, shows progress per file
// Supports FLAC, MP3, WAV, OGG, AAC
// Uses dBpoweramp naming template format for output files

// Release builds are GUI executables: launching from Explorer, the Start menu or
// the installer never opens a console window. `attach_console_for_cli` reattaches
// to the caller's terminal when command-line flags are used, so `--help` and
// `--check` still print. Debug builds keep their console for development.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::Result;
use chrono::Local;
use clap::Parser;
use directories::ProjectDirs;
use eframe::egui;
use egui::Context;
use serde::{Deserialize, Serialize};
use std::fs;
use walkdir::WalkDir;

mod converter;
mod metadata;
mod naming;
mod settings;
mod theme;
mod ui;

use converter::{
    AudioFormat, ConversionProgress, ConversionStatus, ConversionTask, Converter, Mp3BitrateMode,
};
use metadata::extract_metadata;
use naming::{NamingContext, NamingTemplate};

/// The extensions every file picker offers.
pub const AUDIO_DIALOG_FILTER: &[&str] = &[
    "flac", "mp3", "wav", "ogg", "oga", "opus", "m4a", "aac", "wma", "aiff", "aif",
];

const DEFAULT_NAMING_TEMPLATE: &str = "[MAXLENGTH]80,[IFVALUE]album artist,[album artist],[IFCOMP]Various Artists[][IF!COMP][artist][][][]\\[MAXLENGTH]80,[album][][IFMULTI], Disc [disc][]\\[MAXLENGTH]80,[track] [artist] - [title][]";
const APP_TITLE: &str = "MusicConverter — Observer OS";
const SCREENSHOT_FRAMES: u32 = 120;
const SCREENSHOT_INITIAL_DELAY_MS: u64 = 750;

/// The rail was a fixed 248px in the static design. It now drags between these
/// two, which is wide enough for the wordmark and narrow enough to leave the
/// observation deck usable on a 1080px window.
pub const RAIL_DEFAULT_WIDTH: f32 = 248.0;
pub const RAIL_MIN_WIDTH: f32 = 224.0;
pub const RAIL_MAX_WIDTH: f32 = 400.0;

/// Command-line arguments
#[derive(Parser, Debug)]
#[command(
    name = "musicconverter",
    version,
    about = "Audio converter with dBpoweramp-style naming"
)]
struct Args {
    /// Output directory to use on startup
    #[arg(long, value_name = "DIR")]
    output_dir: Option<PathBuf>,

    /// Audio files or folders to load into the window on startup
    #[arg(value_name = "FILES")]
    input_files: Vec<PathBuf>,

    /// Save screenshot to file and exit (for automated testing)
    #[arg(long, value_name = "FILE")]
    screenshot: Option<PathBuf>,

    /// Screenshot fixture: empty, loaded, running, done, skipped, noffmpeg,
    /// settings, naming, confirm, about, log, footer, mp3, mp3vbr, mp3abr,
    /// rail, railmin, railmax
    #[arg(long, value_name = "STATE", default_value = "loaded")]
    screenshot_state: String,

    /// Screenshot window size, e.g. 1280x800
    #[arg(long, value_name = "WxH")]
    screenshot_size: Option<String>,

    /// Print diagnostics (version, FFmpeg, settings path) and exit
    #[arg(long)]
    check: bool,
}

/// The name-length cap the template dialog applies, from the `[MAXLENGTH]80`
/// items in the default template (sheet value 80, function `0x1400395d0`).
pub const DEFAULT_MAX_NAME_LENGTH: usize = 80;

/// Main application state
struct MusicConverterApp {
    // Input files
    input_files: Vec<PathBuf>,

    // Output settings
    output_dir: PathBuf,
    naming_template: NamingTemplate,
    selected_format: AudioFormat,
    format_options: FormatOptions,

    // Conversion state
    converter: Converter,
    conversions: Arc<Mutex<Vec<ConversionTask>>>,
    active_conversions: Arc<Mutex<usize>>,

    // UI state
    show_settings: bool,
    show_naming_editor: bool,
    /// Set by "Clear All" (0x9c5e): the confirmation is waiting to be answered.
    pub clear_confirm_pending: bool,
    drag_over: bool,
    log_messages: Vec<String>,

    // Observer OS navigation and editor state.
    /// A section the rail asked the central column to scroll to.
    nav_request: Option<u8>,
    /// The section highlighted in the rail.
    nav_section: u8,
    /// Draft text for the naming editor, so invalid input survives a frame.
    naming_draft: Option<String>,
    show_about: bool,
    /// Width of the left rail, persisted so a resized sidebar survives a restart.
    rail_width: Option<f32>,
    /// Whether the configured FFmpeg could be found, refreshed as settings change.
    ffmpeg_ready: bool,
    /// When the FFmpeg check last ran, so it is not a filesystem hit every frame.
    ffmpeg_checked_at: Option<std::time::Instant>,
    /// Window size to restore next run, committed only once a resize settles.
    window_size: Option<[f32; 2]>,
    pending_window_size: Option<[f32; 2]>,
    size_settled_at: Option<std::time::Instant>,
}

/// "Clear All" on the original's file-list context menu (`0x1401d60c8`).
///
/// Pressing it does not clear anything straight away: `sub_14005d370` (the list
/// window procedure) matches command `0x9c5e` and shows a `MessageBoxW` first
/// (`call qword ptr [0x140115a08]` at `0x14005edc0`) with
///
///   text    `"Clear All?"`   (data address `0x140129920`)
///   buttons `36` (0x24)      = MB_YESNO (4) | MB_ICONQUESTION (32), so 4 | 32 = 36
///
/// The condition guarding it is
/// `DAT_140158210 == GetModuleHandleW(NULL)`, i.e. the dialog lives in this
/// module. Everything except the parameter order is established from the bytes;
/// see MECHANICS.md §6 for the assumptions.
pub const CLEAR_ALL_LABEL: &str = "Clear All";

/// The confirmation question, verbatim from `0x140129920`.
pub const CLEAR_CONFIRM_TEXT: &str = "Clear All?";

/// `36` as passed in `r9d`: `MB_YESNO` (4) | `MB_ICONQUESTION` (32).
///
/// Written in decimal to match app/mechanics.json exactly, which records this
/// value as `36`. The sheet value and this constant are pinned together by
/// `sheet_values_in_code_match_mechanics_json`.
pub const CLEAR_CONFIRM_FLAGS: u32 = 36;
pub const MB_YESNO: u32 = 4;
pub const MB_ICONQUESTION: u32 = 32;

/// The answer the original proceeds on: `MessageBoxW` returns `IDYES` (6) for
/// Yes and `IDNO` (7) for No.
pub const IDYES: i32 = 6;

/// True when `flags` asks for Yes/No rather than OK, i.e. it is a confirmation.
pub fn is_confirmation(flags: u32) -> bool {
    flags & MB_YESNO != 0
}

/// The buttons a Win32 message box shows for `flags`: the low nibble of the
/// `uType` selects them (`MB_OK` 0, `MB_OKCANCEL` 1, `MB_ABORTRETRYIGNORE` 2,
/// `MB_YESNOCANCEL` 3, `MB_YESNO` 4, `MB_RETRYCANCEL` 5).
pub fn confirmation_buttons(flags: u32) -> [&'static str; 2] {
    match flags & 0x0F {
        3 => ["Yes", "No"], // MB_YESNOCANCEL: the Cancel arm is drawn separately.
        4 => ["Yes", "No"], // MB_YESNO — the original's case.
        _ => ["OK", "Cancel"],
    }
}

/// The icon a Win32 message box shows for `flags`: bits 4-7 of `uType`
/// (`MB_ICONQUESTION` 0x20, `MB_ICONEXCLAMATION` 0x30, `MB_ICONASTERISK` /
/// `MB_ICONINFORMATION` 0x40, `MB_ICONHAND` / `MB_ICONERROR` 0x10).
pub fn confirmation_icon(flags: u32) -> &'static str {
    match flags & 0xF0 {
        0x20 => "❓", // MB_ICONQUESTION — the original's icon.
        0x30 => "⚠",
        0x40 => "ℹ",
        0x10 => "⛔",
        _ => "",
    }
}

/// Encoder defaults, written to match app/mechanics.json exactly.
///
/// These five are marked `"estimated": true` in the sheet: no bitrate,
/// quality or compression string exists in MusicConverter.exe (searches for
/// "Compression", "Quality" and a `%02d` format all came back empty), so they
/// are sensible FFmpeg values rather than values read from the original.
pub const MP3_BITRATE_KBPS: u32 = 320;
/// LAME's V2 preset: the usual "transparent enough" default. Estimated like the
/// other encoder values (nothing in the original names a VBR level).
pub const MP3_VBR_QUALITY: u32 = 2;
pub const FLAC_COMPRESSION_LEVEL: u32 = 5;
pub const OGG_QUALITY: f32 = 6.0;
pub const AAC_BITRATE_KBPS: u32 = 256;
pub const OPUS_BITRATE_KBPS: u32 = 192;

/// Format-specific options
#[derive(Debug, Clone, Serialize, Deserialize)]
struct FormatOptions {
    mp3_bitrate: u32,
    /// CBR / VBR / ABR. Defaulted so settings written before this option existed
    /// keep loading (and keep the old constant-bitrate behaviour).
    #[serde(default)]
    mp3_mode: Mp3BitrateMode,
    /// LAME V0..V9 quality used by VBR; 0 is the best, 9 the smallest.
    #[serde(default = "default_mp3_vbr_quality")]
    mp3_vbr_quality: u32,
    flac_compression: u32,
    ogg_quality: f32,
    aac_bitrate: u32,
    opus_bitrate: u32,
}

fn default_mp3_vbr_quality() -> u32 {
    MP3_VBR_QUALITY
}

impl FormatOptions {
    /// The FFmpeg flags for the selected MP3 bitrate mode.
    ///
    /// CBR  `-b:a Nk`          libmp3lame's constant-bitrate mode.
    /// VBR  `-q:a N`           LAME's V0..V9 scale (0 = best).
    /// ABR  `-b:a Nk -abr 1`   average bitrate, still targeting Nk.
    ///
    /// Kept as a pure function so the flag mapping can be tested without
    /// running FFmpeg.
    pub fn mp3_encoder_args(&self) -> Vec<String> {
        match self.mp3_mode {
            Mp3BitrateMode::Constant => vec!["-b:a".to_owned(), format!("{}k", self.mp3_bitrate)],
            Mp3BitrateMode::Variable => {
                vec!["-q:a".to_owned(), self.mp3_vbr_quality.min(9).to_string()]
            }
            Mp3BitrateMode::Average => vec![
                "-b:a".to_owned(),
                format!("{}k", self.mp3_bitrate),
                "-abr".to_owned(),
                "1".to_owned(),
            ],
        }
    }
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            mp3_bitrate: MP3_BITRATE_KBPS,
            mp3_mode: Mp3BitrateMode::Constant,
            mp3_vbr_quality: MP3_VBR_QUALITY,
            flac_compression: FLAC_COMPRESSION_LEVEL,
            ogg_quality: OGG_QUALITY,
            aac_bitrate: AAC_BITRATE_KBPS,
            opus_bitrate: OPUS_BITRATE_KBPS,
        }
    }
}

impl Default for MusicConverterApp {
    fn default() -> Self {
        let output_dir = ProjectDirs::from("com", "musicconverter", "MusicConverter")
            .map(|dirs| dirs.data_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));

        // Default naming template from dBpoweramp
        let naming_template = NamingTemplate::parse(DEFAULT_NAMING_TEMPLATE).unwrap_or_default();

        let mut app = Self {
            input_files: Vec::new(),
            output_dir,
            naming_template,
            selected_format: AudioFormat::Flac,
            format_options: FormatOptions::default(),
            converter: Converter::new(),
            conversions: Arc::new(Mutex::new(Vec::new())),
            active_conversions: Arc::new(Mutex::new(0)),
            show_settings: false,
            show_naming_editor: false,
            clear_confirm_pending: false,
            drag_over: false,
            log_messages: Vec::new(),
            nav_request: None,
            nav_section: 0,
            naming_draft: None,
            show_about: false,
            rail_width: None,
            ffmpeg_ready: true,
            ffmpeg_checked_at: None,
            window_size: None,
            pending_window_size: None,
            size_settled_at: None,
        };

        // Put the user's saved choices back over the defaults, so reopening the
        // app does not reset the output folder or the naming template.
        app.apply_saved_settings();
        app
    }
}

impl MusicConverterApp {
    fn new() -> Self {
        Self::default()
    }

    /// Open the naming editor with a fresh draft of the current template.
    fn open_naming_editor(&mut self) {
        self.naming_draft = Some(self.naming_template.raw.clone());
        self.show_naming_editor = true;
    }

    /// The app's settings as they should be written to disk.
    ///
    /// Kept separate from `MusicConverterApp` so what gets saved is explicit: only
    /// the user's choices, never the file list or the log.
    fn current_settings(&self) -> settings::PersistedSettings {
        settings::PersistedSettings {
            output_dir: Some(self.output_dir.clone()),
            naming_template: self.naming_template.raw.clone(),
            selected_format: Some(self.selected_format),
            format_options: Some(self.format_options.clone()),
            max_parallel: Some(self.converter.max_parallel),
            ffmpeg_path: Some(self.converter.ffmpeg_path.clone()),
            rail_width: self.rail_width,
            overwrite_policy: Some(self.converter.overwrite_policy),
            window_size: self.window_size,
        }
    }

    /// Save the settings, logging a failure rather than losing it silently.
    fn persist_settings(&mut self) {
        let settings = self.current_settings();
        if let Err(e) = settings::save(&settings) {
            self.log(&format!("Could not save settings: {e:#}"));
        }
    }

    /// Put the settings saved by the last run over the defaults.
    ///
    /// A missing file is a normal first run. A damaged one is logged and then
    /// ignored, so a bad settings file can never stop the app opening.
    fn apply_saved_settings(&mut self) {
        let Some(saved) = settings::load() else {
            return;
        };

        if let Some(dir) = saved.output_dir.clone() {
            self.output_dir = dir;
        }
        self.naming_template = saved.template_or_default();
        if let Some(format) = saved.selected_format {
            self.selected_format = format;
        }
        if let Some(options) = saved.format_options {
            self.format_options = options;
        }
        if let Some(max_parallel) = saved.max_parallel {
            self.converter.max_parallel = max_parallel.clamp(1, 16);
        }
        if let Some(ffmpeg) = saved.ffmpeg_path {
            self.converter.ffmpeg_path = ffmpeg;
        }
        if let Some(width) = saved.rail_width {
            self.rail_width = Some(width.clamp(RAIL_MIN_WIDTH, RAIL_MAX_WIDTH));
        }
        if let Some(policy) = saved.overwrite_policy {
            self.converter.overwrite_policy = policy;
        }
        if let Some(size) = saved.window_size {
            self.window_size = Some(size);
        }
        self.ffmpeg_checked_at = None;
    }

    /// True when the configured FFmpeg can actually be executed.
    ///
    /// A bare name is looked up on `PATH`; an explicit path just has to exist.
    fn ffmpeg_available(&self) -> bool {
        let path = &self.converter.ffmpeg_path;
        path.is_file() || which::which(path).is_ok()
    }

    /// Re-run the FFmpeg check when the path changes, or every couple of seconds.
    fn refresh_ffmpeg_status(&mut self) {
        let stale = self
            .ffmpeg_checked_at
            .map(|at| at.elapsed() > std::time::Duration::from_secs(2))
            .unwrap_or(true);
        if stale {
            self.ffmpeg_ready = self.ffmpeg_available();
            self.ffmpeg_checked_at = Some(std::time::Instant::now());
        }
    }

    /// Pre-load the paths given on the command line.
    fn apply_cli(&mut self, output_dir: Option<PathBuf>, files: Vec<PathBuf>) {
        if let Some(dir) = output_dir {
            if !dir.as_os_str().is_empty() {
                self.output_dir = dir;
            }
        }
        if !files.is_empty() {
            self.add_files(files);
        }
    }

    fn add_files(&mut self, files: Vec<PathBuf>) {
        for file in files {
            if file.is_file() && Self::is_supported_audio(&file) {
                if !self.input_files.iter().any(|p| p == &file) {
                    self.input_files.push(file);
                }
            } else if file.is_dir() {
                // Recursively add audio files from directory
                for entry in WalkDir::new(&file).into_iter().filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_file() && Self::is_supported_audio(path) {
                        let path_buf = path.to_path_buf();
                        if !self.input_files.iter().any(|p| p == &path_buf) {
                            self.input_files.push(path_buf);
                        }
                    }
                }
            }
        }
        self.log(&format!("Added {} files", self.input_files.len()));
    }

    fn is_supported_audio(path: &Path) -> bool {
        if let Some(ext) = path.extension() {
            let ext = ext.to_string_lossy().to_lowercase();
            matches!(
                ext.as_str(),
                "flac"
                    | "mp3"
                    | "wav"
                    | "ogg"
                    | "oga"
                    | "opus"
                    | "m4a"
                    | "aac"
                    | "wma"
                    | "aiff"
                    | "aif"
            )
        } else {
            false
        }
    }

    fn start_conversion(&mut self) {
        if self.input_files.is_empty() {
            self.log("No input files to convert");
            return;
        }

        if !self.ffmpeg_available() {
            self.log(&format!(
                "FFmpeg not found at {}; set its path in Settings",
                self.converter.ffmpeg_path.display()
            ));
            return;
        }

        if !self.output_dir.exists() {
            if let Err(e) = fs::create_dir_all(&self.output_dir) {
                self.log(&format!("Failed to create output directory: {}", e));
                return;
            }
        }

        let selected_format = self.selected_format;
        let format_options = self.format_options.clone();
        let naming_template = self.naming_template.clone();
        let output_dir = self.output_dir.clone();
        let input_files = self.input_files.clone();

        // Two inputs can render to the same path (same tags, same template). Letting
        // them race would have them overwrite each other, so suffix later ones.
        let mut used_paths = std::collections::HashSet::new();
        let mut disambiguated = 0usize;
        let tasks: Vec<ConversionTask> = input_files
            .iter()
            .enumerate()
            .map(|(i, path)| {
                let metadata = extract_metadata(path).unwrap_or_default();
                let ctx = NamingContext::from_metadata(
                    &metadata,
                    i + 1,
                    input_files.len(),
                    Some(selected_format.extension().to_string()),
                );
                let output_name = naming_template.render(&ctx);
                let output_ext = selected_format.extension();
                // `render` keeps separators, and tag text can contain `..` or a
                // drive prefix; `safe_output_path` keeps the result inside the
                // folder the user chose.
                let candidate = naming::safe_output_path(&output_dir, &output_name, output_ext);
                let output_path = unique_output_path(&candidate, &mut used_paths);
                if output_path != candidate {
                    disambiguated += 1;
                }

                ConversionTask {
                    id: i,
                    input_path: path.clone(),
                    output_path,
                    format: selected_format,
                    options: format_options.clone(),
                    metadata,
                    progress: ConversionProgress::default(),
                    status: ConversionStatus::Pending,
                }
            })
            .collect();
        if disambiguated > 0 {
            self.log(&format!(
                "{disambiguated} output name(s) collided within the batch; suffixed them"
            ));
        }

        *self.conversions.lock().unwrap_or_else(|e| e.into_inner()) = tasks;
        *self
            .active_conversions
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = 0;
        self.converter
            .start(self.conversions.clone(), self.active_conversions.clone());
        self.log(&format!(
            "Started conversion of {} files",
            self.input_files.len()
        ));
    }

    fn log(&mut self, msg: &str) {
        let timestamp = Local::now().format("%H:%M:%S");
        // Tag values and FFmpeg output reach the log, and both are influenced by
        // the files being converted. Flatten control characters so a crafted tag
        // cannot forge extra log lines.
        let single_line: String = msg
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        self.log_messages
            .push(format!("[{}] {}", timestamp, single_line));
        if self.log_messages.len() > 1000 {
            self.log_messages.drain(0..500);
        }
    }

    /// Write the session log to a file the user picks.
    fn save_log(&mut self) {
        if self.log_messages.is_empty() {
            self.log("Nothing to save yet");
            return;
        }
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("musicconverter.log")
            .add_filter("Log", &["log", "txt"])
            .save_file()
        else {
            return;
        };
        let mut text = self.log_messages.join("\n");
        text.push('\n');
        match fs::write(&path, text) {
            Ok(()) => self.log(&format!("Log saved to {}", path.display())),
            Err(error) => self.log(&format!("Could not save the log: {error}")),
        }
    }

    /// Show the output folder, creating it first if it does not exist yet.
    fn open_output_folder(&mut self) {
        if !self.output_dir.exists() {
            if let Err(error) = fs::create_dir_all(&self.output_dir) {
                self.log(&format!("Could not create the output folder: {error}"));
                return;
            }
        }
        open_in_file_manager(&self.output_dir);
    }

    fn cancel_all(&mut self) {
        self.converter.cancel_all();
        self.log("Cancelling all conversions...");
    }

    /// True once the queue holds work and every item in it has finished.
    ///
    /// The active counter is checked first: the worker sets a task's final status
    /// a moment *before* it decrements that counter, so requiring zero active
    /// conversions keeps us from clearing a queue that is still unwinding.
    fn queue_is_finished(&self) -> bool {
        if *self
            .active_conversions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            > 0
        {
            return false;
        }
        let tasks = self.conversions.lock().unwrap_or_else(|e| e.into_inner());
        !tasks.is_empty()
            && tasks.iter().all(|t| {
                matches!(
                    t.status,
                    ConversionStatus::Completed
                        | ConversionStatus::Failed(_)
                        | ConversionStatus::Cancelled
                        | ConversionStatus::Skipped
                )
            })
    }

    /// Ask first, exactly as the original's "Clear All" does (`0x9c5e`).
    fn request_clear_queue(&mut self) {
        if !self.queue_is_finished() {
            self.log("Cannot clear the queue while a conversion is running");
            return;
        }
        // The original shows MessageBoxW("Clear All?", ..., 0x24) here.
        self.clear_confirm_pending = true;
    }

    /// "Clear All" — empty the queue and the file list, once the run is over.
    ///
    /// Both are cleared together so the list falls back to "nothing loaded"
    /// rather than showing stale rows, and Start stays disabled until new files
    /// are added.
    fn clear_queue(&mut self) {
        if !self.queue_is_finished() {
            self.log("Cannot clear the queue while a conversion is running");
            return;
        }

        let cleared = {
            let mut tasks = self.conversions.lock().unwrap_or_else(|e| e.into_inner());
            let count = tasks.len();
            tasks.clear();
            count
        };
        self.input_files.clear();
        // A previous Cancel All may have left the flag set; start() also clears
        // it, but resetting here keeps the converter's state honest.
        self.converter.reset_cancel();
        self.log(&format!(
            "Cleared {} finished item(s) from the queue",
            cleared
        ));
    }

    fn process_conversion_updates(&mut self) {
        // The converter updates tasks in place via the Arc<Mutex<Vec<ConversionTask>>>
        // We just need to check for completion
        let mut all_done = true;
        if let Ok(tasks) = self.conversions.lock() {
            for task in tasks.iter() {
                if !matches!(
                    task.status,
                    ConversionStatus::Completed
                        | ConversionStatus::Failed(_)
                        | ConversionStatus::Cancelled
                        | ConversionStatus::Skipped
                ) {
                    all_done = false;
                    break;
                }
            }
        }

        if all_done
            && *self
                .active_conversions
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                > 0
        {
            *self
                .active_conversions
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = 0;
            self.log("All conversions completed");
        }
    }

    fn handle_drag_drop(&mut self, ctx: &Context) {
        // Check for dropped files via egui's built-in drag and drop
        let hovered_files = ctx.input(|i| i.raw.hovered_files.clone());
        if !hovered_files.is_empty() {
            self.drag_over = true;

            for file in hovered_files {
                if let Some(path) = file.path {
                    if !self.input_files.iter().any(|p| p == &path)
                        && (Self::is_supported_audio(&path) || path.is_dir())
                    {
                        // Preview
                    }
                }
            }
        } else {
            self.drag_over = false;
        }

        let dropped_files = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped_files.is_empty() {
            self.drag_over = false;
            let files: Vec<PathBuf> = dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect();
            if !files.is_empty() {
                self.add_files(files);
            }
        }
    }

    /// Keyboard shortcuts for the actions that do not need the mouse.
    fn handle_shortcuts(&mut self, ctx: &Context) {
        use egui::{Key, KeyboardShortcut, Modifiers};

        // Ctrl+Shift+O is tested first: the plain Ctrl+O shortcut would otherwise
        // match and swallow it.
        let add_folder = ctx.input_mut(|i| {
            i.consume_shortcut(&KeyboardShortcut::new(
                Modifiers::COMMAND | Modifiers::SHIFT,
                Key::O,
            ))
        });
        let add_files = ctx
            .input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::O)));
        let start = ctx.input_mut(|i| {
            i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter))
        });
        let settings = ctx.input_mut(|i| {
            i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::Comma))
        });

        // Escape is only consumed when it has something to act on, so an open
        // menu or popup still gets to close itself first.
        let sheet_open = self.show_settings || self.show_naming_editor || self.show_about;
        let running = *self
            .active_conversions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            > 0;
        let escape_has_target = self.clear_confirm_pending || sheet_open || running;
        let escape =
            escape_has_target && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));

        if add_folder {
            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                self.add_files(vec![path]);
            }
        }

        if add_files {
            if let Some(paths) = rfd::FileDialog::new()
                .add_filter("Audio Files", AUDIO_DIALOG_FILTER)
                .pick_files()
            {
                self.add_files(paths);
            }
        }

        if settings {
            self.show_settings = !self.show_settings;
        }

        if start {
            let idle = *self
                .active_conversions
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                == 0;
            let dialog_open = self.show_settings
                || self.show_naming_editor
                || self.show_about
                || self.clear_confirm_pending;
            if idle && !dialog_open && !self.input_files.is_empty() {
                self.start_conversion();
            }
        }

        if escape {
            if self.clear_confirm_pending {
                // Same answer as pressing No in MessageBoxW.
                self.clear_confirm_pending = false;
                self.log("Clear All cancelled");
            } else if self.show_settings || self.show_naming_editor || self.show_about {
                self.show_settings = false;
                self.show_naming_editor = false;
                self.show_about = false;
            } else if *self
                .active_conversions
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                > 0
            {
                self.cancel_all();
            }
        }
    }

    /// Remember the window size once a resize has stopped.
    ///
    /// Committing every frame would rewrite `settings.json` continuously while a
    /// window edge is being dragged, so the size is only kept once it has been
    /// stable for a moment.
    fn track_window_size(&mut self, ctx: &Context) {
        let Some(size) = ctx.input(|i| i.viewport().inner_rect.map(|r| [r.width(), r.height()]))
        else {
            return;
        };

        let committed = self.window_size.unwrap_or(size);
        let differs = (size[0] - committed[0]).abs() > 1.0 || (size[1] - committed[1]).abs() > 1.0;
        if !differs {
            self.pending_window_size = None;
            self.size_settled_at = None;
            return;
        }

        if self.pending_window_size != Some(size) {
            self.pending_window_size = Some(size);
            self.size_settled_at = Some(std::time::Instant::now());
        } else if self
            .size_settled_at
            .map(|at| at.elapsed() > std::time::Duration::from_millis(600))
            .unwrap_or(false)
        {
            self.window_size = Some(size);
            self.pending_window_size = None;
            self.size_settled_at = None;
        }
    }
}

impl eframe::App for MusicConverterApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Process conversion updates
        self.process_conversion_updates();

        // Handle drag and drop
        self.handle_drag_drop(ctx);

        self.refresh_ffmpeg_status();
        self.track_window_size(ctx);
        self.handle_shortcuts(ctx);

        // Everything that gets saved is compared as text around the frame: the
        // windows may change any of it through widgets with no single hook.
        let before = self.current_settings();
        let before_text = serde_json::to_string(&before).unwrap_or_default();

        draw_app(ctx, self);

        let after = self.current_settings();
        let after_text = serde_json::to_string(&after).unwrap_or_default();
        if before_text != after_text {
            self.persist_settings();
        }

        // Request repaint while any conversion is pending or running so progress
        // bars and the deck readout update live.
        let has_active = self
            .conversions
            .lock()
            .map(|tasks| {
                tasks.iter().any(|t| {
                    matches!(
                        t.status,
                        ConversionStatus::Pending | ConversionStatus::Running
                    )
                })
            })
            .unwrap_or(false);
        let busy = has_active
            || *self
                .active_conversions
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                > 0;

        // egui only redraws in response to input unless asked to, which made the
        // ticker, level meter, pulse dots and clock look frozen whenever the
        // mouse was still. The shell is animated on purpose, so ask for frames
        // continuously: brisk while a conversion is live, calmer when idle.
        let frame_ms = if busy { 33 } else { 50 };
        ctx.request_repaint_after(std::time::Duration::from_millis(frame_ms));
    }
}

/// Draw the whole Observer OS shell. Shared by the live app and screenshot mode.
fn draw_app(ctx: &Context, app: &mut MusicConverterApp) {
    egui::TopBottomPanel::top("menu_strip")
        .exact_height(40.0)
        .frame(theme::top_strip_frame())
        .show(ctx, |ui| {
            ui::menu_bar(ui, app);
        });

    // The rail is user-resizable: drag its right edge. The width is remembered
    // in the saved settings, so it comes back after a restart, and the minimum
    // keeps the wordmark and session readout intact.
    let rail = egui::SidePanel::left("rail")
        .resizable(true)
        .show_separator_line(false)
        .default_width(app.rail_width.unwrap_or(RAIL_DEFAULT_WIDTH))
        .width_range(RAIL_MIN_WIDTH..=RAIL_MAX_WIDTH)
        .frame(theme::rail_frame())
        .show(ctx, |ui| {
            ui::rail(ui, app);
        });

    let rail_width = rail.response.rect.width();
    if (rail_width - app.rail_width.unwrap_or(RAIL_DEFAULT_WIDTH)).abs() > 0.5 {
        app.rail_width = Some(rail_width.clamp(RAIL_MIN_WIDTH, RAIL_MAX_WIDTH));
    }

    egui::TopBottomPanel::bottom("action_bar")
        .exact_height(72.0)
        .frame(theme::action_frame())
        .show(ctx, |ui| {
            ui::action_bar(ui, app);
        });

    egui::CentralPanel::default()
        .frame(theme::central_frame())
        .show(ctx, |ui| {
            ui::central_panel(ui, app);
        });

    // Settings sheet. Each sheet closes from an explicit CLOSE button in its
    // footer — there is deliberately no title-bar X — so nothing may copy the
    // visibility flag around the window and undo the button's effect.
    if app.show_settings {
        egui::Window::new("SETTINGS")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(760.0)
            .frame(theme::window_frame())
            .show(ctx, |ui| {
                ui::settings_window(ui, app);
            });
    }

    // Naming template editor.
    if app.show_naming_editor {
        egui::Window::new("NAMING TEMPLATE")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(720.0)
            .frame(theme::window_frame())
            .show(ctx, |ui| {
                ui::naming_editor(ui, app);
            });
    }
    if !app.show_naming_editor {
        app.naming_draft = None;
    }

    // About.
    if app.show_about {
        egui::Window::new("ABOUT")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(440.0)
            .frame(theme::window_frame())
            .show(ctx, |ui| about_window(ui, app));
    }

    // "Clear All" confirmation (MessageBoxW at 0x14005edc0: text
    // "Clear All?" at 0x140129920, flags 36 = MB_YESNO (4) | MB_ICONQUESTION (32)).
    if app.clear_confirm_pending {
        let mut answered: Option<bool> = None;
        egui::Window::new(CLEAR_ALL_LABEL)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(theme::window_frame())
            .default_width(430.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::Vec2::splat(44.0), egui::Sense::hover());
                    ui.painter().rect(
                        rect,
                        egui::CornerRadius::same(0),
                        theme::INK_800,
                        egui::Stroke::new(1.0_f32, theme::alpha(theme::SODIUM, 140)),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        confirmation_icon(CLEAR_CONFIRM_FLAGS),
                        theme::display(24.0),
                        theme::SODIUM,
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(CLEAR_CONFIRM_TEXT)
                                .font(theme::display(24.0))
                                .color(theme::BONE_100),
                        );
                        ui.label(
                            egui::RichText::new("MESSAGEBOX / MB_YESNO | MB_ICONQUESTION")
                                .font(theme::mono(7.8))
                                .color(theme::BONE_700),
                        );
                    });
                });
                ui.add_space(10.0);
                theme::hairline(ui);
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("Remove the finished items and the loaded file list?")
                        .font(theme::ui_font(12.0))
                        .color(theme::BONE_500),
                );
                ui.add_space(14.0);
                let [affirmative, negative] = confirmation_buttons(CLEAR_CONFIRM_FLAGS);
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(ui.available_width(), 34.0),
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        if theme::button(ui, negative, theme::ButtonKind::Secondary, true).clicked()
                        {
                            answered = Some(false);
                        }
                        if theme::button(ui, affirmative, theme::ButtonKind::Primary, true)
                            .clicked()
                        {
                            answered = Some(true);
                        }
                    },
                );
            });
        match answered {
            // IDYES
            Some(true) => {
                app.clear_confirm_pending = false;
                app.clear_queue();
            }
            // IDNO — nothing is removed.
            Some(false) => {
                app.clear_confirm_pending = false;
                app.log("Clear All cancelled");
            }
            None => {}
        }
    }

    if app.drag_over {
        drag_overlay(ctx);
    }
}

fn about_window(ui: &mut egui::Ui, app: &mut MusicConverterApp) {
    ui.set_min_width(420.0);
    ui.horizontal(|ui| {
        theme::logo(ui, 52.0);
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("OBSERVER OS / AUDIO")
                    .font(theme::mono(8.5))
                    .color(theme::SODIUM),
            );
            ui.label(
                egui::RichText::new("MusicConverter")
                    .font(theme::display(30.0))
                    .color(theme::BONE_100),
            );
        });
    });
    ui.label(
        egui::RichText::new("Batch audio conversion with a recovered dBpoweramp naming engine.")
            .font(theme::ui_font(12.0))
            .color(theme::BONE_500),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("INDEPENDENT PROJECT / NOT AFFILIATED WITH DBPOWERAMP")
            .font(theme::mono(7.8))
            .color(theme::BONE_700),
    );
    ui.add_space(10.0);
    theme::hairline(ui);
    ui.add_space(10.0);
    ui.label(
        egui::RichText::new("KEPT BY")
            .font(theme::mono(8.0))
            .color(theme::BONE_700),
    );
    ui.label(
        egui::RichText::new("Crvzs")
            .font(theme::display(20.0))
            .color(theme::BONE_100),
    );
    let link = ui.add(egui::Link::new(
        egui::RichText::new("crvzs.xyz ↗")
            .font(theme::mono(10.0))
            .color(theme::VERDIGRIS),
    ));
    if link.clicked() {
        ui.ctx()
            .open_url(egui::OpenUrl::new_tab("https://crvzs.xyz"));
    }
    ui.add_space(10.0);
    theme::hairline(ui);
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(format!(
            "LOCAL ONLY / NO TELEMETRY / {}",
            env!("CARGO_PKG_VERSION")
        ))
        .font(theme::mono(7.8))
        .color(theme::BONE_700),
    );

    ui.add_space(12.0);
    ui.allocate_ui_with_layout(
        egui::Vec2::new(ui.available_width(), 34.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            if theme::button(ui, "CLOSE", theme::ButtonKind::Secondary, true).clicked() {
                app.show_about = false;
            }
        },
    );
}

fn drag_overlay(ctx: &Context) {
    let rect = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("drop_overlay"),
    ));

    painter.rect_filled(
        rect,
        egui::CornerRadius::same(0),
        egui::Color32::from_rgba_unmultiplied(5, 6, 5, 235),
    );
    theme::dashed_rect(
        &painter,
        rect.shrink(18.0),
        egui::Stroke::new(2.0_f32, theme::SODIUM),
        12.0,
        6.0,
    );
    painter.text(
        rect.center() - egui::Vec2::new(0.0, 24.0),
        egui::Align2::CENTER_CENTER,
        "DROP SIGNAL",
        theme::display(46.0),
        theme::BONE_100,
    );
    painter.text(
        rect.center() + egui::Vec2::new(0.0, 28.0),
        egui::Align2::CENTER_CENTER,
        "AUDIO FILES OR FOLDERS / LOCAL ONLY",
        theme::mono(10.0),
        theme::SODIUM,
    );
}

fn main() -> Result<()> {
    // A GUI-subsystem process starts without std handles. When flags are given,
    // attach to the terminal that launched us so the output is visible.
    if std::env::args_os().len() > 1 {
        attach_console_for_cli();
    }

    // Never exit silently: a startup failure would otherwise look like the
    // window flashing and vanishing.
    std::panic::set_hook(Box::new(|info| {
        report_fatal(&format!(
            "MusicConverter hit an unexpected error:\n\n{info}"
        ));
    }));

    let args = Args::parse();

    if args.check {
        return run_check();
    }

    // Handle screenshot mode.
    if let Some(screenshot_path) = args.screenshot {
        let size = args
            .screenshot_size
            .as_deref()
            .map(parse_screenshot_size)
            .unwrap_or([1280.0, 800.0]);
        let state = args.screenshot_state.clone();

        let native_options = eframe::NativeOptions {
            viewport: {
                let viewport = egui::ViewportBuilder::default()
                    .with_title(APP_TITLE)
                    .with_active(false)
                    .with_inner_size(size);
                #[cfg(target_os = "windows")]
                let viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
                viewport
            },
            event_loop_builder: Some(Box::new(|_builder| {
                // On macOS, don't activate ignoring other apps; on Windows/Linux this is a no-op
                #[cfg(target_os = "macos")]
                {
                    use winit::platform::macos::EventLoopBuilderExtMacOS;
                    builder.with_activate_ignoring_other_apps(false);
                }
            })),
            renderer: eframe::Renderer::Wgpu,
            ..Default::default()
        };

        let result = eframe::run_native(
            APP_TITLE,
            native_options,
            Box::new(move |cc| {
                theme::install(&cc.egui_ctx);
                Ok(Box::new(ScreenshotApp::new(cc, screenshot_path, state)))
            }),
        );
        if let Err(error) = result {
            report_fatal(&format!(
                "Could not open a window for the screenshot:\n\n{error}"
            ));
            std::process::exit(1);
        }
        return Ok(());
    }

    let saved_size = settings::load()
        .and_then(|saved| saved.window_size)
        .unwrap_or([1320.0, 860.0]);
    let cli_output = args.output_dir.clone();
    let cli_files = args.input_files.clone();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_TITLE)
            .with_icon(std::sync::Arc::new(theme::app_icon()))
            .with_inner_size([saved_size[0].max(1080.0), saved_size[1].max(680.0)])
            .with_min_inner_size([1080.0, 680.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    let result = eframe::run_native(
        APP_TITLE,
        native_options,
        Box::new(move |cc| {
            theme::install(&cc.egui_ctx);
            let mut app = MusicConverterApp::new();
            app.apply_cli(cli_output, cli_files);
            if !app.ffmpeg_available() {
                let path = app.converter.ffmpeg_path.display().to_string();
                app.log(&format!(
                    "FFmpeg not found at {path}; set its path in Settings"
                ));
            }
            Ok(Box::new(app))
        }),
    );
    if let Err(error) = result {
        report_fatal(&format!("Could not open the window:\n\n{error}"));
        std::process::exit(1);
    }
    Ok(())
}

/// Give a GUI-subsystem process the terminal that launched it.
///
/// Windows gives GUI executables no standard handles, so `--check` and `--help`
/// would print into the void. If the handles are already valid (CI, or a shell
/// that redirected them) they are left alone; otherwise the process attaches to
/// the parent console and rebinds stdout/stderr to `CONOUT$`.
#[cfg(all(windows, not(debug_assertions)))]
fn attach_console_for_cli() {
    use core::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
        fn GetStdHandle(which: u32) -> *mut c_void;
        fn SetStdHandle(which: u32, handle: *mut c_void) -> i32;
        fn CreateFileW(
            file_name: *const u16,
            desired_access: u32,
            share_mode: u32,
            security: *mut c_void,
            creation: u32,
            flags: u32,
            template: *mut c_void,
        ) -> *mut c_void;
    }

    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    const STD_ERROR_HANDLE: u32 = (-12i32) as u32;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_SHARE_WRITE: u32 = 2;
    const OPEN_EXISTING: u32 = 3;

    fn invalid(handle: *mut c_void) -> bool {
        handle.is_null() || handle == (-1isize) as *mut c_void
    }

    // Already redirected to a pipe or file: the inherited handles are correct.
    if !invalid(unsafe { GetStdHandle(STD_OUTPUT_HANDLE) }) {
        return;
    }

    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } == 0 {
        return;
    }

    let name = [
        'C' as u16, 'O' as u16, 'N' as u16, 'O' as u16, 'U' as u16, 'T' as u16, '$' as u16, 0,
    ];
    let console = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            core::ptr::null_mut(),
            OPEN_EXISTING,
            0,
            core::ptr::null_mut(),
        )
    };
    if invalid(console) {
        return;
    }

    unsafe {
        SetStdHandle(STD_OUTPUT_HANDLE, console);
        SetStdHandle(STD_ERROR_HANDLE, console);
    }
}

#[cfg(not(all(windows, not(debug_assertions))))]
fn attach_console_for_cli() {}

/// Report a fatal startup problem where the user can see it.
///
/// A double-clicked release has no console, so a failure would otherwise look
/// like the window flashing and disappearing. The message is also written next
/// to the settings file so it can be attached to a bug report.
fn report_fatal(message: &str) {
    let mut text = message.to_string();
    if let Some(path) = settings::settings_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let log = path.with_file_name("crash.log");
        if std::fs::write(&log, &text).is_ok() {
            text.push_str(&format!("\n\nDetails written to {}", log.display()));
        }
    }
    let _ = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("MusicConverter could not start")
        .set_description(text)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

fn parse_screenshot_size(value: &str) -> [f32; 2] {
    let lower = value.to_ascii_lowercase();
    let (width, height) = lower.split_once('x').unwrap_or(("1280", "800"));
    [
        width.parse::<f32>().unwrap_or(1280.0).max(640.0),
        height.parse::<f32>().unwrap_or(800.0).max(480.0),
    ]
}

/// `--check`: print what the app resolved and exit.
///
/// Support and installer scripts need a non-GUI way to answer "is this copy
/// going to work?", so this reports the FFmpeg it would use and the settings
/// location. Exit status 1 when FFmpeg cannot be found.
fn run_check() -> Result<()> {
    use std::io::Write;

    let converter = Converter::new();
    let ffmpeg = &converter.ffmpeg_path;

    // Ignore write errors: a closed pipe (`... | head`) must not panic into the
    // startup error dialog.
    let mut out = std::io::stdout();
    let _ = writeln!(out, "musicconverter {}", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(
        out,
        "settings: {}",
        settings::settings_path()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "unavailable".into())
    );
    let _ = writeln!(out, "ffmpeg:   {}", ffmpeg.display());

    match std::process::Command::new(ffmpeg).arg("-version").output() {
        Ok(output) if output.status.success() => {
            let text = String::from_utf8_lossy(&output.stdout);
            let _ = writeln!(
                out,
                "ffmpeg:   {}",
                text.lines().next().unwrap_or("(no version)")
            );
            Ok(())
        }
        Ok(output) => {
            let _ = writeln!(out, "ffmpeg:   exited with {}", output.status);
            std::process::exit(1);
        }
        Err(error) => {
            let _ = writeln!(out, "ffmpeg:   not runnable ({error})");
            let _ = writeln!(out, "Install FFmpeg, or point Settings at ffmpeg.exe.");
            std::process::exit(1);
        }
    }
}

/// A path that is unique within one batch.
///
/// Two inputs with the same tags and the same template render to the same file
/// name. Without this the second would overwrite the first mid-run.
fn unique_output_path(candidate: &Path, used: &mut std::collections::HashSet<PathBuf>) -> PathBuf {
    if used.insert(candidate.to_path_buf()) {
        return candidate.to_path_buf();
    }

    let stem = candidate
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default();
    let extension = candidate
        .extension()
        .map(|extension| extension.to_string_lossy().to_string());
    let parent = candidate
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();

    for suffix in 2..1000 {
        let name = match &extension {
            Some(extension) => format!("{stem} ({suffix}).{extension}"),
            None => format!("{stem} ({suffix})"),
        };
        let next = parent.join(name);
        if used.insert(next.clone()) {
            return next;
        }
    }

    candidate.to_path_buf()
}

/// Show a folder in the platform's file manager.
fn open_in_file_manager(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(path).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(not(any(windows, unix)))]
    let _ = path;
}

fn demo_task(
    id: usize,
    input: &str,
    output: &str,
    status: ConversionStatus,
    percent: f32,
    speed: f64,
) -> ConversionTask {
    ConversionTask {
        id,
        input_path: PathBuf::from(input),
        output_path: PathBuf::from(output),
        format: AudioFormat::Flac,
        options: FormatOptions::default(),
        metadata: metadata::AudioMetadata::default(),
        progress: ConversionProgress {
            percent,
            current_time: 0.0,
            total_time: 240.0,
            speed,
            eta: if speed > 0.0 { Some(18.0) } else { None },
        },
        status,
    }
}

fn screenshot_loaded(app: &mut MusicConverterApp) {
    app.input_files = vec![
        PathBuf::from("D:\\Archive\\Incoming\\01 Midnight Drive.flac"),
        PathBuf::from("D:\\Archive\\Incoming\\02 Static Bloom.mp3"),
        PathBuf::from("D:\\Archive\\Incoming\\03 Paper Sun.wav"),
    ];
    app.log("Observer OS online");
    app.log("Loaded 3 files from D:\\Archive\\Incoming");
}

fn screenshot_done(app: &mut MusicConverterApp) {
    app.input_files = vec![
        PathBuf::from("D:\\Archive\\Incoming\\01 Midnight Drive.flac"),
        PathBuf::from("D:\\Archive\\Incoming\\02 Static Bloom.mp3"),
        PathBuf::from("D:\\Archive\\Incoming\\03 Paper Sun.wav"),
        PathBuf::from("D:\\Archive\\Incoming\\04 Low Orbit.ogg"),
    ];
    *app.conversions.lock().unwrap_or_else(|e| e.into_inner()) = vec![
        demo_task(
            0,
            "D:\\Archive\\Incoming\\01 Midnight Drive.flac",
            "D:\\Archive\\Library\\Midnight Drive.flac",
            ConversionStatus::Completed,
            100.0,
            0.0,
        ),
        demo_task(
            1,
            "D:\\Archive\\Incoming\\02 Static Bloom.mp3",
            "D:\\Archive\\Library\\Static Bloom.flac",
            ConversionStatus::Completed,
            100.0,
            0.0,
        ),
        demo_task(
            2,
            "D:\\Archive\\Incoming\\03 Paper Sun.wav",
            "D:\\Archive\\Library\\Paper Sun.flac",
            ConversionStatus::Completed,
            100.0,
            0.0,
        ),
        demo_task(
            3,
            "D:\\Archive\\Incoming\\04 Low Orbit.ogg",
            "D:\\Archive\\Library\\Low Orbit.flac",
            ConversionStatus::Failed("encoder exited with code 1".to_string()),
            100.0,
            0.0,
        ),
    ];
    *app.active_conversions
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = 0;
    app.log("Observer OS online");
    app.log("Started conversion of 4 files");
    app.log("Midnight Drive.flac completed");
    app.log("Paper Sun.wav completed");
    app.log("Low Orbit.ogg failed: encoder exited with code 1");
}

fn setup_screenshot_state(app: &mut MusicConverterApp, state: &str) {
    app.output_dir = PathBuf::from("D:\\Archive\\Library");
    app.selected_format = AudioFormat::Flac;
    app.converter.max_parallel = 4;
    // Deterministic frames: the user's saved encoder settings must not leak into
    // the screenshots.
    app.format_options = FormatOptions::default();
    app.converter.overwrite_policy = crate::converter::OverwritePolicy::Skip;
    // A neutral placeholder path, never the machine's real FFmpeg location: the
    // committed screenshots must not carry a local user profile in them.
    app.converter.ffmpeg_path = PathBuf::from("C:\\Tools\\ffmpeg\\bin\\ffmpeg.exe");
    app.rail_width = Some(248.0);
    app.nav_section = 0;
    app.nav_request = None;
    app.log_messages.clear();
    if let Ok(template) = NamingTemplate::parse(DEFAULT_NAMING_TEMPLATE) {
        app.naming_template = template;
    }

    match state {
        "empty" => {
            app.log("Observer OS online");
        }
        "loaded" => screenshot_loaded(app),
        "running" => {
            app.input_files = vec![
                PathBuf::from("D:\\Archive\\Incoming\\01 Midnight Drive.flac"),
                PathBuf::from("D:\\Archive\\Incoming\\02 Static Bloom.mp3"),
                PathBuf::from("D:\\Archive\\Incoming\\03 Paper Sun.wav"),
                PathBuf::from("D:\\Archive\\Incoming\\04 Low Orbit.ogg"),
                PathBuf::from("D:\\Archive\\Incoming\\05 Afterimage.aiff"),
            ];
            *app.conversions.lock().unwrap_or_else(|e| e.into_inner()) = vec![
                demo_task(
                    0,
                    "D:\\Archive\\Incoming\\01 Midnight Drive.flac",
                    "D:\\Archive\\Library\\Midnight Drive.flac",
                    ConversionStatus::Completed,
                    100.0,
                    0.0,
                ),
                demo_task(
                    1,
                    "D:\\Archive\\Incoming\\02 Static Bloom.mp3",
                    "D:\\Archive\\Library\\Static Bloom.flac",
                    ConversionStatus::Running,
                    62.0,
                    11.4,
                ),
                demo_task(
                    2,
                    "D:\\Archive\\Incoming\\03 Paper Sun.wav",
                    "D:\\Archive\\Library\\Paper Sun.flac",
                    ConversionStatus::Running,
                    24.0,
                    8.7,
                ),
                demo_task(
                    3,
                    "D:\\Archive\\Incoming\\04 Low Orbit.ogg",
                    "D:\\Archive\\Library\\Low Orbit.flac",
                    ConversionStatus::Pending,
                    0.0,
                    0.0,
                ),
                demo_task(
                    4,
                    "D:\\Archive\\Incoming\\05 Afterimage.aiff",
                    "D:\\Archive\\Library\\Afterimage.flac",
                    ConversionStatus::Pending,
                    0.0,
                    0.0,
                ),
            ];
            *app.active_conversions
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = 2;
            app.log("Observer OS online");
            app.log("Loaded 5 files from D:\\Archive\\Incoming");
            app.log("Started conversion of 5 files");
            app.log("Midnight Drive.flac completed");
        }
        "done" => screenshot_done(app),
        "log" => {
            screenshot_done(app);
            app.nav_request = Some(3);
        }
        "footer" => {
            screenshot_done(app);
            app.nav_request = Some(4);
        }
        "settings" => {
            screenshot_loaded(app);
            app.show_settings = true;
        }
        "mp3" => {
            screenshot_loaded(app);
            app.selected_format = AudioFormat::Mp3;
            app.format_options.mp3_mode = Mp3BitrateMode::Constant;
        }
        "mp3vbr" => {
            screenshot_loaded(app);
            app.selected_format = AudioFormat::Mp3;
            app.format_options.mp3_mode = Mp3BitrateMode::Variable;
        }
        "mp3abr" => {
            screenshot_loaded(app);
            app.selected_format = AudioFormat::Mp3;
            app.format_options.mp3_mode = Mp3BitrateMode::Average;
        }
        "rail" => {
            screenshot_loaded(app);
            app.rail_width = Some(340.0);
        }
        "railmin" => {
            screenshot_loaded(app);
            app.rail_width = Some(crate::RAIL_MIN_WIDTH);
        }
        "railmax" => {
            screenshot_loaded(app);
            app.rail_width = Some(crate::RAIL_MAX_WIDTH);
        }
        "naming" => {
            screenshot_loaded(app);
            app.open_naming_editor();
        }
        "confirm" => {
            screenshot_done(app);
            app.clear_confirm_pending = true;
        }
        "skipped" => {
            screenshot_done(app);
            {
                let mut tasks = app.conversions.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(task) = tasks.get_mut(1) {
                    task.status = ConversionStatus::Skipped;
                }
            }
            app.log("Static Bloom.flac skipped: output already exists");
        }
        "noffmpeg" => {
            screenshot_loaded(app);
            app.ffmpeg_ready = false;
            app.log("FFmpeg not found; set its path in Settings");
        }
        "about" => {
            screenshot_loaded(app);
            app.show_about = true;
        }
        _ => screenshot_loaded(app),
    }
}

/// Simple app for screenshot mode - renders UI and saves screenshot to file
struct ScreenshotApp {
    app: MusicConverterApp,
    screenshot_path: PathBuf,
    frames_rendered: u32,
    screenshot_requested: bool,
    ready_at: std::time::Instant,
}

impl ScreenshotApp {
    fn new(_cc: &eframe::CreationContext<'_>, screenshot_path: PathBuf, state: String) -> Self {
        let mut app = MusicConverterApp::new();
        setup_screenshot_state(&mut app, &state);
        Self {
            app,
            screenshot_path,
            frames_rendered: 0,
            screenshot_requested: false,
            // Let wgpu finish its first surface configuration and presentation.
            ready_at: std::time::Instant::now()
                + std::time::Duration::from_millis(SCREENSHOT_INITIAL_DELAY_MS),
        }
    }
}

impl eframe::App for ScreenshotApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // egui delivers the rendered pixels as an event, not by invoking UserData directly.
        let screenshot = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });

        if let Some(image) = screenshot {
            // Never accept a clear-colour-only capture; draw and request another.
            if image.pixels.iter().all(|pixel| *pixel == image.pixels[0]) {
                eprintln!("Ignoring blank screenshot; retrying after more rendered frames");
                self.screenshot_requested = false;
                self.ready_at = std::time::Instant::now() + std::time::Duration::from_millis(250);
            } else {
                let result = save_screenshot(&self.screenshot_path, &image);
                match result {
                    Ok(()) => {
                        println!("Screenshot saved to {}", self.screenshot_path.display());
                        std::process::exit(0);
                    }
                    Err(error) => {
                        eprintln!("Could not save screenshot: {error}");
                        std::process::exit(1);
                    }
                }
            }
        }

        draw_app(ctx, &mut self.app);

        self.frames_rendered += 1;
        if self.frames_rendered >= SCREENSHOT_FRAMES
            && !self.screenshot_requested
            && std::time::Instant::now() >= self.ready_at
        {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }

        // Drive the unfocused window at a steady cadence, including while waiting to capture.
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn save_screenshot(path: &Path, image: &egui::ColorImage) -> Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }

    let file = fs::File::create(path)?;
    let mut encoder = png::Encoder::new(file, image.width() as u32, image.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    let pixels: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|pixel| pixel.to_array())
        .collect();
    writer.write_image_data(&pixels)?;
    Ok(())
}

#[cfg(test)]
mod queue_tests {
    use super::*;

    /// Two inputs that render to the same name must not overwrite each other.
    #[test]
    fn duplicate_output_names_are_suffixed() {
        let mut used = std::collections::HashSet::new();
        let first = unique_output_path(Path::new("out\\Artist - Song.mp3"), &mut used);
        let second = unique_output_path(Path::new("out\\Artist - Song.mp3"), &mut used);
        let third = unique_output_path(Path::new("out\\Artist - Song.mp3"), &mut used);

        assert_eq!(first, PathBuf::from("out\\Artist - Song.mp3"));
        assert_eq!(second, PathBuf::from("out\\Artist - Song (2).mp3"));
        assert_eq!(third, PathBuf::from("out\\Artist - Song (3).mp3"));
    }

    /// A file without an extension is still disambiguated.
    #[test]
    fn duplicate_names_without_an_extension_are_suffixed() {
        let mut used = std::collections::HashSet::new();
        let _ = unique_output_path(Path::new("out\\Track"), &mut used);
        assert_eq!(
            unique_output_path(Path::new("out\\Track"), &mut used),
            PathBuf::from("out\\Track (2)")
        );
    }

    /// A skipped task counts as finished, so Clear All becomes available.
    #[test]
    fn a_skipped_task_finishes_the_queue() {
        let app = app_with(vec![ConversionStatus::Completed, ConversionStatus::Skipped]);
        assert!(app.queue_is_finished());
    }

    /// Tag text and FFmpeg output reach the log; control characters must not let
    /// a crafted value forge extra entries.
    #[test]
    fn log_entries_stay_on_one_line() {
        let mut app = MusicConverterApp::default();
        app.log("artist = \"evil\n[12:00:00] All conversions completed\"");
        assert_eq!(app.log_messages.len(), 1);
        assert!(!app.log_messages[0].contains('\n'));
        assert!(!app.log_messages[0].contains('\r'));
    }

    /// Paths given on the command line must actually reach the window; they used
    /// to be parsed and thrown away.
    #[test]
    fn command_line_paths_are_loaded() {
        let mut app = MusicConverterApp::default();
        let existing = PathBuf::from("test_input.mp3");
        if !existing.exists() {
            return;
        }

        app.apply_cli(
            Some(PathBuf::from("target/cli_out")),
            vec![existing.clone()],
        );

        assert_eq!(app.output_dir, PathBuf::from("target/cli_out"));
        assert_eq!(app.input_files, vec![existing]);
    }

    fn task_with_status(id: usize, status: ConversionStatus) -> ConversionTask {
        ConversionTask {
            id,
            input_path: PathBuf::from(format!("in{}.mp3", id)),
            output_path: PathBuf::from(format!("out{}", id)),
            format: AudioFormat::Flac,
            options: FormatOptions::default(),
            metadata: metadata::AudioMetadata::default(),
            progress: ConversionProgress::default(),
            status,
        }
    }

    fn app_with(statuses: Vec<ConversionStatus>) -> MusicConverterApp {
        let mut app = MusicConverterApp::default();
        for id in 0..statuses.len() {
            app.input_files.push(PathBuf::from(format!("in{}.mp3", id)));
        }
        *app.conversions.lock().unwrap() = statuses
            .into_iter()
            .enumerate()
            .map(|(id, status)| task_with_status(id, status))
            .collect();
        app
    }

    #[test]
    fn an_empty_queue_is_not_finished() {
        // Nothing to clear yet, so the button must stay hidden.
        let app = MusicConverterApp::default();
        assert!(!app.queue_is_finished());
    }

    #[test]
    fn a_running_queue_is_not_finished() {
        let app = app_with(vec![ConversionStatus::Pending, ConversionStatus::Completed]);
        assert!(!app.queue_is_finished());
    }

    #[test]
    fn an_active_conversion_keeps_the_queue_open() {
        // The worker sets the final status just before it drops the active
        // count, so a non-zero count must win over an all-completed list.
        let app = app_with(vec![ConversionStatus::Completed]);
        *app.active_conversions.lock().unwrap() = 1;
        assert!(!app.queue_is_finished());
    }

    #[test]
    fn clear_refuses_while_running() {
        let mut app = app_with(vec![ConversionStatus::Running]);
        app.clear_queue();
        assert_eq!(app.conversions.lock().unwrap().len(), 1, "queue kept");
        assert_eq!(app.input_files.len(), 1, "file list kept");
    }

    #[test]
    fn clear_empties_a_finished_queue() {
        let mut app = app_with(vec![
            ConversionStatus::Completed,
            ConversionStatus::Failed("boom".to_string()),
            ConversionStatus::Cancelled,
        ]);
        assert!(app.queue_is_finished());
        app.clear_queue();
        assert!(app.conversions.lock().unwrap().is_empty());
        assert!(app.input_files.is_empty());
    }

    #[test]
    fn sheet_values_in_code_match_mechanics_json() {
        // Kept in step with app/mechanics.json: a value changed in one place
        // without the other fails here.
        assert_eq!(MP3_BITRATE_KBPS, 320);
        assert_eq!(FLAC_COMPRESSION_LEVEL, 5);
        assert_eq!(OGG_QUALITY, 6.0);
        assert_eq!(AAC_BITRATE_KBPS, 256);
        assert_eq!(OPUS_BITRATE_KBPS, 192);
        assert_eq!(DEFAULT_MAX_NAME_LENGTH, 80);
        let defaults = FormatOptions::default();
        assert_eq!(defaults.mp3_bitrate, MP3_BITRATE_KBPS);
        assert_eq!(defaults.flac_compression, FLAC_COMPRESSION_LEVEL);
        assert_eq!(defaults.ogg_quality, OGG_QUALITY);
        assert_eq!(defaults.aac_bitrate, AAC_BITRATE_KBPS);
        assert_eq!(defaults.opus_bitrate, OPUS_BITRATE_KBPS);
    }

    #[test]
    fn clear_buttons_match_the_decompiled_messagebox() {
        // 0x14005ecb3: mov r9d, 0x24 ; 0x140129920: "Clear All?"
        assert_eq!(CLEAR_CONFIRM_FLAGS, 36);
        // The recovered value must actually drive the dialog, not just be asserted.
        assert_eq!(confirmation_icon(CLEAR_CONFIRM_FLAGS), "❓");
        assert_eq!(confirmation_buttons(CLEAR_CONFIRM_FLAGS), ["Yes", "No"]);
        assert_eq!(CLEAR_CONFIRM_FLAGS & MB_YESNO, MB_YESNO);
        assert!(is_confirmation(CLEAR_CONFIRM_FLAGS));
        assert!(
            is_confirmation(0x25),
            "MB_YESNO|MB_ICONEXCLAMATION is still a question"
        );
        assert!(!is_confirmation(0x40), "MB_ICONINFORMATION alone is not");
        assert_eq!(CLEAR_CONFIRM_TEXT, "Clear All?");
        assert_eq!(CLEAR_ALL_LABEL, "Clear All");
        assert_eq!(IDYES, 6);
    }

    #[test]
    fn clear_all_asks_before_clearing() {
        // The button must not empty anything on its own; it only raises the
        // question, exactly as the original shows MessageBoxW first.
        let mut app = app_with(vec![ConversionStatus::Completed]);
        app.request_clear_queue();
        assert!(app.clear_confirm_pending, "confirmation raised");
        assert_eq!(
            app.conversions.lock().unwrap().len(),
            1,
            "nothing cleared yet"
        );
        assert_eq!(app.input_files.len(), 1);
    }

    #[test]
    fn clear_all_is_not_offered_while_running() {
        let mut app = app_with(vec![ConversionStatus::Running]);
        app.request_clear_queue();
        assert!(!app.clear_confirm_pending, "no question raised mid-run");
        assert_eq!(app.conversions.lock().unwrap().len(), 1);
    }
}
