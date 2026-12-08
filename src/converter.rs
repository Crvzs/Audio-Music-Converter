// Converter module - FFmpeg subprocess with progress tracking

use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
};

use regex::Regex;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

/// How many trailing FFmpeg stderr lines to keep for a failure message.
const STDERR_TAIL_LINES: usize = 6;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Copy)]
pub enum AudioFormat {
    Flac,
    Mp3,
    Wav,
    Ogg,
    Aac,
    Opus,
    Alac,
}

impl AudioFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            AudioFormat::Flac => "flac",
            AudioFormat::Mp3 => "mp3",
            AudioFormat::Wav => "wav",
            AudioFormat::Ogg => "ogg",
            AudioFormat::Aac => "m4a",
            AudioFormat::Opus => "opus",
            AudioFormat::Alac => "m4a",
        }
    }

    pub fn ffmpeg_codec(&self) -> &'static str {
        match self {
            AudioFormat::Flac => "flac",
            AudioFormat::Mp3 => "libmp3lame",
            AudioFormat::Wav => "pcm_s16le",
            AudioFormat::Ogg => "libvorbis",
            AudioFormat::Aac => "aac",
            AudioFormat::Opus => "libopus",
            AudioFormat::Alac => "alac",
        }
    }

    pub fn all() -> Vec<Self> {
        vec![
            AudioFormat::Flac,
            AudioFormat::Mp3,
            AudioFormat::Wav,
            AudioFormat::Ogg,
            AudioFormat::Aac,
            AudioFormat::Opus,
            AudioFormat::Alac,
        ]
    }
}

impl std::fmt::Display for AudioFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// How libmp3lame is asked to spend its bits.
///
/// CBR is the historical default (and what the app always did before this
/// option existed); VBR targets a quality level instead of a fixed rate; ABR
/// keeps an average rate but lets individual frames vary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Mp3BitrateMode {
    #[default]
    Constant,
    Variable,
    Average,
}

impl Mp3BitrateMode {
    pub fn label(&self) -> &'static str {
        match self {
            Mp3BitrateMode::Constant => "CBR",
            Mp3BitrateMode::Variable => "VBR",
            Mp3BitrateMode::Average => "ABR",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Mp3BitrateMode::Constant => "Constant bitrate",
            Mp3BitrateMode::Variable => "Variable bitrate",
            Mp3BitrateMode::Average => "Average bitrate",
        }
    }
}

impl std::fmt::Display for Mp3BitrateMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// What to do when the output file already exists.
///
/// FFmpeg is invoked with `-y`, so without this check it would silently replace
/// an existing file. The default is the safe one: skip and report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OverwritePolicy {
    #[default]
    Skip,
    Replace,
}

impl OverwritePolicy {
    pub fn label(&self) -> &'static str {
        match self {
            OverwritePolicy::Skip => "SKIP",
            OverwritePolicy::Replace => "REPLACE",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            OverwritePolicy::Skip => "Leave an existing file alone and mark the task skipped",
            OverwritePolicy::Replace => "Overwrite an existing file",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ConversionProgress {
    pub percent: f32,
    pub current_time: f64,
    pub total_time: f64,
    pub speed: f64,
    pub eta: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConversionStatus {
    Pending,
    Running,
    Completed,
    Failed(String),
    Cancelled,
    /// The output file already existed and the overwrite policy is "skip".
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionTask {
    pub id: usize,
    pub input_path: PathBuf,
    pub output_path: PathBuf,
    pub format: AudioFormat,
    pub options: crate::FormatOptions,
    pub metadata: crate::metadata::AudioMetadata,
    pub progress: ConversionProgress,
    pub status: ConversionStatus,
}

pub struct Converter {
    pub ffmpeg_path: PathBuf,
    pub max_parallel: usize,
    pub overwrite_policy: OverwritePolicy,
    pub cancel_flag: Arc<AtomicBool>,
    /// The async runtime that actually runs the conversions.
    ///
    /// `main()` is an ordinary synchronous function, so there is no Tokio runtime
    /// in scope when the user presses Start. Calling `tokio::spawn` there panics
    /// with "there is no reactor running", which crashed the app before a single
    /// file was converted. The runtime is therefore created once, on first use,
    /// and owned by the Converter.
    runtime: OnceLock<tokio::runtime::Runtime>,
}

impl Converter {
    /// The conversion runtime, built on demand so it works from a sync `main()`
    /// and stays usable from inside a `#[tokio::test]`.
    fn runtime(&self) -> &tokio::runtime::Runtime {
        self.runtime.get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(self.max_parallel.max(2))
                .enable_all()
                .build()
                .expect("could not create the runtime that runs conversions")
        })
    }
}

impl Converter {
    pub fn new() -> Self {
        // Resolve ffmpeg without assuming anything about the machine or user:
        // 1. an explicit FFMPEG_PATH (documented in .env.example),
        // 2. an ffmpeg bundled next to the executable (installer / portable zip),
        // 3. ffmpeg on PATH,
        // 4. the bare name, which lets the OS try PATH again at spawn time.
        let ffmpeg_path = resolve_ffmpeg(
            std::env::var_os("FFMPEG_PATH").map(std::path::PathBuf::from),
            std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf))
                .as_deref(),
        )
        .or_else(|| which::which("ffmpeg").ok())
        .unwrap_or_else(|| PathBuf::from("ffmpeg"));

        Self {
            ffmpeg_path,
            max_parallel: num_cpus::get().max(1),
            overwrite_policy: OverwritePolicy::default(),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            runtime: OnceLock::new(),
        }
    }

    pub fn cancel_all(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }

    pub fn reset_cancel(&self) {
        self.cancel_flag.store(false, Ordering::SeqCst);
    }

    pub fn start(&self, tasks: Arc<Mutex<Vec<ConversionTask>>>, active_count: Arc<Mutex<usize>>) {
        let ffmpeg_path = self.ffmpeg_path.clone();
        let max_parallel = self.max_parallel;
        let overwrite_policy = self.overwrite_policy;
        let tasks_clone = tasks.clone();
        let active_clone = active_count.clone();
        let cancel_flag = self.cancel_flag.clone();
        self.cancel_flag.store(false, Ordering::SeqCst); // Reset cancel flag on new start

        // Spawn onto the Converter's own runtime. `tokio::spawn` here would panic,
        // because the caller (the egui update loop) is not inside a runtime.
        self.runtime().spawn(async move {
            Self::process_queue(
                ffmpeg_path,
                max_parallel,
                overwrite_policy,
                tasks_clone,
                active_clone,
                cancel_flag,
            )
            .await;
        });
    }

    async fn process_queue(
        ffmpeg_path: PathBuf,
        max_parallel: usize,
        overwrite_policy: OverwritePolicy,
        tasks: Arc<Mutex<Vec<ConversionTask>>>,
        active: Arc<Mutex<usize>>,
        cancel_flag: Arc<AtomicBool>,
    ) {
        let semaphore = Arc::new(tokio::sync::Semaphore::new(max_parallel));
        let mut handles = Vec::new();

        // Get pending tasks
        let pending: Vec<ConversionTask> = {
            let mut tasks_lock = tasks.lock().unwrap_or_else(|e| e.into_inner());
            tasks_lock
                .iter_mut()
                .filter(|t| t.status == ConversionStatus::Pending)
                .map(|t| {
                    t.status = ConversionStatus::Running;
                    t.clone()
                })
                .collect()
        };

        for task in pending {
            // Check cancel flag before starting each task
            if cancel_flag.load(Ordering::SeqCst) {
                break;
            }

            let permit = semaphore.clone().acquire_owned().await.unwrap();
            let ffmpeg_path = ffmpeg_path.clone();
            let tasks = tasks.clone();
            let active = active.clone();
            let cancel_flag = cancel_flag.clone();

            // A poisoned lock must not take the conversion down with it; recover
            // the guard rather than panicking.
            *active.lock().unwrap_or_else(|e| e.into_inner()) += 1;

            let handle = tokio::spawn(async move {
                let result = Self::convert_task(
                    ffmpeg_path,
                    task.clone(),
                    overwrite_policy,
                    tasks.clone(),
                    cancel_flag,
                )
                .await;

                // Update task status
                if let Ok(mut tasks_lock) = tasks.lock() {
                    if let Some(t) = tasks_lock.iter_mut().find(|t| t.id == task.id) {
                        t.status = result;
                    }
                }

                *active.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
                drop(permit);
            });

            handles.push(handle);
        }

        // Wait for all to complete
        for handle in handles {
            let _ = handle.await;
        }
    }

    async fn convert_task(
        ffmpeg_path: PathBuf,
        task: ConversionTask,
        overwrite_policy: OverwritePolicy,
        tasks: Arc<Mutex<Vec<ConversionTask>>>,
        cancel_flag: Arc<AtomicBool>,
    ) -> ConversionStatus {
        // Decide about an existing output before doing any work. FFmpeg runs with
        // `-y`, so without this it would replace the file without asking.
        if task.output_path.exists() {
            match overwrite_policy {
                OverwritePolicy::Skip => return ConversionStatus::Skipped,
                OverwritePolicy::Replace => {}
            }
        }

        // Build FFmpeg command
        let mut cmd = Command::new(&ffmpeg_path);

        // The naming template contains path separators, so the file lands in a
        // subfolder; FFmpeg will not create it, so make it here.
        if let Some(parent) = task.output_path.parent() {
            if !parent.as_os_str().is_empty() {
                if let Err(error) = std::fs::create_dir_all(parent) {
                    return ConversionStatus::Failed(format!(
                        "Could not create output folder {}: {}",
                        parent.display(),
                        error
                    ));
                }
            }
        }

        cmd.arg("-y") // Overwrite output
            .arg("-i")
            .arg(&task.input_path)
            .arg("-vn") // No video
            .arg("-c:a")
            .arg(task.format.ffmpeg_codec());

        // Format-specific options
        match task.format {
            AudioFormat::Mp3 => {
                // CBR / VBR / ABR is chosen per run; see FormatOptions::mp3_encoder_args.
                for arg in task.options.mp3_encoder_args() {
                    cmd.arg(arg);
                }
            }
            AudioFormat::Flac => {
                cmd.arg("-compression_level")
                    .arg(task.options.flac_compression.to_string());
            }
            AudioFormat::Ogg => {
                cmd.arg("-q:a").arg(task.options.ogg_quality.to_string());
            }
            AudioFormat::Aac => {
                cmd.arg("-b:a")
                    .arg(format!("{}k", task.options.aac_bitrate));
            }
            AudioFormat::Opus => {
                cmd.arg("-b:a")
                    .arg(format!("{}k", task.options.opus_bitrate));
            }
            AudioFormat::Alac => {
                // ALAC is lossless, no bitrate needed
            }
            AudioFormat::Wav => {
                // WAV is uncompressed
            }
        }

        // Progress output
        cmd.arg("-progress")
            .arg("pipe:1")
            .arg("-nostats")
            .arg(&task.output_path);

        // Spawn process with both stdout and stderr piped
        let mut child = match cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
            Ok(child) => child,
            Err(e) => {
                return ConversionStatus::Failed(format!("Failed to spawn ffmpeg: {}", e));
            }
        };

        // Read progress from stdout
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let tasks_for_stdout = tasks.clone();
        let cancel_flag_stdout = cancel_flag.clone();
        let task_id = task.id;
        // FFmpeg prints "Duration:" on stderr, but progress comes on stdout, so seed the
        // total from the metadata we already read. Without this the percentage never moves.
        let known_duration_us = task.metadata.duration.map(|seconds| seconds * 1_000_000.0);

        // Spawn a task to read stdout for progress
        let stdout_handle = tokio::spawn(async move {
            if let Some(stdout) = stdout {
                let reader = BufReader::new(stdout);
                let mut lines = reader.lines();

                // Regex to parse progress output
                let duration_re = Regex::new(r"Duration: (\d+):(\d+):(\d+\.\d+)").unwrap();
                let time_re = Regex::new(r"out_time_us=(\d+)").unwrap();
                let speed_re = Regex::new(r"speed=([\d.]+)x").unwrap();
                let progress_re = Regex::new(r"progress=(\w+)").unwrap();

                let mut total_duration_us: Option<f64> = known_duration_us;

                while let Ok(Some(line)) = lines.next_line().await {
                    // Check cancel flag
                    if cancel_flag_stdout.load(Ordering::SeqCst) {
                        return;
                    }

                    // Parse duration
                    if let Some(caps) = duration_re.captures(&line) {
                        let hours: f64 = caps[1].parse().unwrap_or(0.0);
                        let mins: f64 = caps[2].parse().unwrap_or(0.0);
                        let secs: f64 = caps[3].parse().unwrap_or(0.0);
                        total_duration_us =
                            Some((hours * 3600.0 + mins * 60.0 + secs) * 1_000_000.0);
                    }

                    // Parse current time
                    if let Some(caps) = time_re.captures(&line) {
                        if let Ok(current_us) = caps[1].parse::<f64>() {
                            if let Ok(mut tasks_lock) = tasks_for_stdout.lock() {
                                if let Some(t) = tasks_lock.iter_mut().find(|t| t.id == task_id) {
                                    // Prefer the duration seeded from metadata or read from stderr.
                                    let total = if t.progress.total_time > 0.0 {
                                        t.progress.total_time * 1_000_000.0
                                    } else {
                                        total_duration_us.unwrap_or(0.0)
                                    };
                                    if total > 0.0 {
                                        t.progress.percent =
                                            ((current_us / total * 100.0).min(100.0)) as f32;
                                        t.progress.current_time = current_us / 1_000_000.0;
                                        t.progress.total_time = total / 1_000_000.0;
                                    }
                                }
                            }
                        }
                    }

                    // Parse speed
                    if let Some(caps) = speed_re.captures(&line) {
                        if let Ok(speed) = caps[1].parse::<f64>() {
                            if let Ok(mut tasks_lock) = tasks_for_stdout.lock() {
                                if let Some(t) = tasks_lock.iter_mut().find(|t| t.id == task_id) {
                                    t.progress.speed = speed;
                                    if speed > 0.0
                                        && t.progress.total_time > t.progress.current_time
                                    {
                                        t.progress.eta = Some(
                                            (t.progress.total_time - t.progress.current_time)
                                                / speed,
                                        );
                                    }
                                }
                            }
                        }
                    }

                    // Check for completion
                    if let Some(caps) = progress_re.captures(&line) {
                        if &caps[1] == "end" {
                            break;
                        }
                    }
                }
            }
        });

        // Read stderr for the "Duration:" line (FFmpeg writes it there) so a file whose
        // metadata had no duration still gets a moving progress bar. The stream is drained
        // fully, which also prevents FFmpeg blocking on a full pipe. The last few lines
        // are kept so a failure can report what FFmpeg actually said.
        let tasks_for_stderr = tasks.clone();
        let stderr_tail: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let stderr_tail_writer = stderr_tail.clone();
        let _stderr_handle = tokio::spawn(async move {
            if let Some(stderr) = stderr {
                let reader = BufReader::new(stderr);
                let mut lines = reader.lines();
                let duration_re = Regex::new(r"Duration: (\d+):(\d+):(\d+\.?\d*)").unwrap();
                while let Ok(Some(line)) = lines.next_line().await {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        if let Ok(mut tail) = stderr_tail_writer.lock() {
                            tail.push(trimmed.to_owned());
                            let excess = tail.len().saturating_sub(STDERR_TAIL_LINES);
                            if excess > 0 {
                                tail.drain(0..excess);
                            }
                        }
                    }
                    if let Some(caps) = duration_re.captures(&line) {
                        let hours: f64 = caps[1].parse().unwrap_or(0.0);
                        let mins: f64 = caps[2].parse().unwrap_or(0.0);
                        let secs: f64 = caps[3].parse().unwrap_or(0.0);
                        let total_seconds = hours * 3600.0 + mins * 60.0 + secs;
                        if total_seconds > 0.0 {
                            if let Ok(mut tasks_lock) = tasks_for_stderr.lock() {
                                if let Some(t) = tasks_lock.iter_mut().find(|t| t.id == task_id) {
                                    if t.progress.total_time <= 0.0 {
                                        t.progress.total_time = total_seconds;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        // Wait for stdout reader to finish (process closes stdout on exit)
        let _ = stdout_handle.await;

        // Check cancel flag after reading progress
        if cancel_flag.load(Ordering::SeqCst) {
            let _ = child.kill().await;
            return ConversionStatus::Cancelled;
        }

        // Wait for process to complete
        match child.wait().await {
            Ok(status) => {
                if status.success() {
                    ConversionStatus::Completed
                } else {
                    let tail = stderr_tail
                        .lock()
                        .map(|lines| lines.join(" / "))
                        .unwrap_or_default();
                    let code = status
                        .code()
                        .map(|code| code.to_string())
                        .unwrap_or_else(|| "a signal".to_owned());
                    if tail.is_empty() {
                        ConversionStatus::Failed(format!("FFmpeg exited with {code}"))
                    } else {
                        ConversionStatus::Failed(format!("FFmpeg exited with {code}: {tail}"))
                    }
                }
            }
            Err(e) => ConversionStatus::Failed(format!("Process error: {}", e)),
        }
    }
}

impl Default for Converter {
    fn default() -> Self {
        Self::new()
    }
}

/// Pick the FFmpeg to run, without touching the filesystem beyond existence checks.
///
/// Search order: an explicit `FFMPEG_PATH`, then the copy the installer places
/// next to the executable (`ffmpeg.exe` or `bin\ffmpeg.exe`). Returning `None`
/// lets the caller fall back to `PATH`. Kept pure so the precedence is testable
/// without depending on where the test binary lives.
fn resolve_ffmpeg(env_path: Option<PathBuf>, exe_dir: Option<&std::path::Path>) -> Option<PathBuf> {
    if let Some(path) = env_path.as_deref().filter(|path| path.is_file()) {
        return Some(path.to_path_buf());
    }

    let dir = exe_dir?;
    [dir.join("ffmpeg.exe"), dir.join("bin").join("ffmpeg.exe")]
        .into_iter()
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// The sample MP3 the conversion tests work on.
    ///
    /// The repository ships `test_input.mp3`; if it is missing, FFmpeg synthesises
    /// a three-second tone into `target/` instead. That keeps the conversion path
    /// covered on a bare checkout or in CI rather than silently skipping.
    fn sample_input() -> Option<std::path::PathBuf> {
        let committed = std::path::PathBuf::from("test_input.mp3");
        if committed.exists() {
            return Some(committed);
        }

        let generated = std::path::PathBuf::from("target/generated_test.mp3");
        if generated.exists() {
            return Some(generated);
        }

        std::fs::create_dir_all("target").ok()?;
        let converter = Converter::new();
        let status = std::process::Command::new(&converter.ffmpeg_path)
            .args([
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=3",
                "-c:a",
                "libmp3lame",
                "-b:a",
                "128k",
            ])
            .arg(&generated)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .ok()?;

        (status.success() && generated.exists()).then_some(generated)
    }

    /// The default template starts with a folder separator, so the output lands in a
    /// subfolder the app must create before FFmpeg writes into it.
    #[tokio::test(flavor = "multi_thread")]
    async fn conversion_creates_nested_output_folders() {
        let Some(input) = sample_input() else {
            eprintln!("skipping: no ffmpeg available to synthesise test audio");
            return;
        };

        let metadata = crate::metadata::extract_metadata(&input).unwrap_or_default();
        let output = std::path::PathBuf::from("target/nested_test/artist/album/nested_out.flac");
        let converter = Converter::new();
        let task = ConversionTask {
            id: 0,
            input_path: input,
            output_path: output.clone(),
            format: AudioFormat::Flac,
            options: crate::FormatOptions::default(),
            metadata,
            progress: ConversionProgress::default(),
            status: ConversionStatus::Running,
        };

        let tasks = Arc::new(Mutex::new(vec![task.clone()]));
        let status = Converter::convert_task(
            converter.ffmpeg_path.clone(),
            task,
            OverwritePolicy::Replace,
            tasks.clone(),
            converter.cancel_flag.clone(),
        )
        .await;

        assert_eq!(
            status,
            ConversionStatus::Completed,
            "conversion should succeed"
        );
        assert!(
            output.exists(),
            "output should exist inside the created folders"
        );
    }

    /// Regression: `start()` used to call `tokio::spawn` from the sync `main()` /
    /// egui thread, which panics with "there is no reactor running" and crashed the
    /// app before anything converted. This is a plain `#[test]` with NO runtime, so
    /// it fails the same way the app did if `start()` regresses.
    #[test]
    fn start_works_without_an_ambient_runtime() {
        let Some(input) = sample_input() else {
            eprintln!("skipping: no ffmpeg available to synthesise test audio");
            return;
        };

        let output = std::path::PathBuf::from("target/start_test/artist/album/start_out.flac");
        let _ = std::fs::remove_file(&output);

        let metadata = crate::metadata::extract_metadata(&input).unwrap_or_default();
        let task = ConversionTask {
            id: 0,
            input_path: input,
            output_path: output.clone(),
            format: AudioFormat::Flac,
            options: crate::FormatOptions::default(),
            metadata,
            progress: ConversionProgress::default(),
            status: ConversionStatus::Pending,
        };

        let tasks = Arc::new(Mutex::new(vec![task]));
        let active = Arc::new(Mutex::new(0usize));

        let converter = Converter::new();
        // This is the exact call the Start button makes. It must not panic.
        converter.start(tasks.clone(), active.clone());

        // Wait for the background runtime to finish the work.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        loop {
            let done = tasks.lock().unwrap().iter().all(|t| {
                matches!(
                    t.status,
                    ConversionStatus::Completed | ConversionStatus::Failed(_)
                )
            });
            if done || std::time::Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }

        let status = tasks.lock().unwrap_or_else(|e| e.into_inner())[0]
            .status
            .clone();
        assert_eq!(
            status,
            ConversionStatus::Completed,
            "conversion should complete"
        );
        assert!(
            output.exists(),
            "the converted file should exist in the chosen folder"
        );
    }

    #[test]
    fn test_format_extension() {
        assert_eq!(AudioFormat::Flac.extension(), "flac");
        assert_eq!(AudioFormat::Mp3.extension(), "mp3");
        assert_eq!(AudioFormat::Wav.extension(), "wav");
        assert_eq!(AudioFormat::Ogg.extension(), "ogg");
        assert_eq!(AudioFormat::Aac.extension(), "m4a");
    }

    /// The three MP3 bitrate modes must turn into the FFmpeg flags libmp3lame
    /// actually understands: `-b:a` for CBR, `-q:a` for VBR, and `-b:a` plus
    /// `-abr 1` for ABR.
    #[test]
    fn mp3_modes_map_to_their_ffmpeg_flags() {
        let mut options = crate::FormatOptions {
            mp3_bitrate: 192,
            ..Default::default()
        };

        options.mp3_mode = Mp3BitrateMode::Constant;
        assert_eq!(options.mp3_encoder_args().join(" "), "-b:a 192k");

        options.mp3_mode = Mp3BitrateMode::Variable;
        options.mp3_vbr_quality = 2;
        assert_eq!(options.mp3_encoder_args().join(" "), "-q:a 2");

        options.mp3_mode = Mp3BitrateMode::Average;
        assert_eq!(options.mp3_encoder_args().join(" "), "-b:a 192k -abr 1");
    }

    /// LAME only has V0..V9; an out-of-range value must not be passed through.
    #[test]
    fn mp3_vbr_quality_is_clamped_to_the_lame_scale() {
        let options = crate::FormatOptions {
            mp3_mode: Mp3BitrateMode::Variable,
            mp3_vbr_quality: 99,
            ..Default::default()
        };
        assert_eq!(options.mp3_encoder_args().join(" "), "-q:a 9");
    }

    /// The installer puts ffmpeg next to the exe; that copy must win over an
    /// unrelated ffmpeg on PATH, but never over an explicit FFMPEG_PATH.
    #[test]
    fn a_bundled_ffmpeg_is_found_next_to_the_executable() {
        let dir = std::path::PathBuf::from("target/bundled_ffmpeg_test");
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).expect("create test folder");
        let flat = dir.join("ffmpeg.exe");
        let nested = bin.join("ffmpeg.exe");
        std::fs::write(&flat, b"").expect("write placeholder");
        std::fs::write(&nested, b"").expect("write placeholder");

        assert_eq!(
            super::resolve_ffmpeg(None, Some(&dir)),
            Some(flat.clone()),
            "ffmpeg beside the exe is used first"
        );

        // An explicit path always wins, even when a bundled copy exists.
        assert_eq!(
            super::resolve_ffmpeg(Some(flat.clone()), Some(&dir)),
            Some(flat.clone()),
            "FFMPEG_PATH overrides the bundled copy"
        );

        std::fs::remove_file(&flat).expect("remove placeholder");
        assert_eq!(
            super::resolve_ffmpeg(None, Some(&dir)),
            Some(nested),
            "bin\\ffmpeg.exe is the fallback layout"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// No bundled copy and no explicit path means "let PATH decide".
    #[test]
    fn resolve_ffmpeg_returns_none_without_a_bundled_copy() {
        let dir = std::path::PathBuf::from("target/empty_ffmpeg_test");
        std::fs::create_dir_all(&dir).expect("create test folder");
        assert_eq!(super::resolve_ffmpeg(None, Some(&dir)), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// End to end: each mode must actually be accepted by libmp3lame and write
    /// a playable file, not just look right as a flag string.
    #[tokio::test(flavor = "multi_thread")]
    async fn every_mp3_bitrate_mode_encodes_a_file() {
        let Some(input) = sample_input() else {
            eprintln!("skipping: no ffmpeg available to synthesise test audio");
            return;
        };

        let converter = Converter::new();
        let metadata = crate::metadata::extract_metadata(&input).unwrap_or_default();

        for (mode, name) in [
            (Mp3BitrateMode::Constant, "cbr"),
            (Mp3BitrateMode::Variable, "vbr"),
            (Mp3BitrateMode::Average, "abr"),
        ] {
            let options = crate::FormatOptions {
                mp3_bitrate: 128,
                mp3_mode: mode,
                mp3_vbr_quality: 2,
                ..Default::default()
            };

            let output = std::path::PathBuf::from(format!("target/mp3_mode_{name}.mp3"));
            let _ = std::fs::remove_file(&output);

            let task = ConversionTask {
                id: 0,
                input_path: input.clone(),
                output_path: output.clone(),
                format: AudioFormat::Mp3,
                options,
                metadata: metadata.clone(),
                progress: ConversionProgress::default(),
                status: ConversionStatus::Running,
            };

            let tasks = Arc::new(Mutex::new(vec![task.clone()]));
            let status = Converter::convert_task(
                converter.ffmpeg_path.clone(),
                task,
                OverwritePolicy::Replace,
                tasks.clone(),
                converter.cancel_flag.clone(),
            )
            .await;

            assert_eq!(
                status,
                ConversionStatus::Completed,
                "{} encode should succeed",
                mode.label()
            );
            let size = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
            assert!(size > 0, "{} encode should write audio", mode.label());
        }
    }

    /// Converts a real file end to end and checks the progress bar actually moved.
    /// Regression: "Duration:" is on stderr, so progress used to stay at 0%.
    #[tokio::test(flavor = "multi_thread")]
    async fn conversion_reports_progress_and_completes() {
        let Some(input) = sample_input() else {
            eprintln!("skipping: no ffmpeg available to synthesise test audio");
            return;
        };

        let metadata = crate::metadata::extract_metadata(&input).unwrap_or_default();
        assert!(
            metadata.duration.unwrap_or(0.0) > 0.0,
            "symphonia should give the duration that seeds the progress total"
        );

        let output = std::path::PathBuf::from("target/progress_test_out.flac");
        let converter = Converter::new();
        let task = ConversionTask {
            id: 0,
            input_path: input,
            output_path: output.clone(),
            format: AudioFormat::Flac,
            options: crate::FormatOptions::default(),
            metadata,
            progress: ConversionProgress::default(),
            status: ConversionStatus::Running,
        };

        let tasks = Arc::new(Mutex::new(vec![task.clone()]));
        let status = Converter::convert_task(
            converter.ffmpeg_path.clone(),
            task,
            OverwritePolicy::Replace,
            tasks.clone(),
            converter.cancel_flag.clone(),
        )
        .await;

        assert_eq!(
            status,
            ConversionStatus::Completed,
            "conversion should succeed"
        );
        assert!(output.exists(), "output file should exist");

        let recorded = tasks.lock().unwrap_or_else(|e| e.into_inner());
        let progress = &recorded[0].progress;
        assert!(progress.total_time > 0.0, "total time should be known");
        assert!(progress.current_time > 0.0, "current time should advance");
        assert!(progress.percent > 0.0, "progress percent should move");
    }

    /// The default policy must leave an existing file alone and say so, rather
    /// than letting `ffmpeg -y` replace it silently.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_existing_output_is_skipped_by_default() {
        let Some(input) = sample_input() else {
            eprintln!("skipping: no ffmpeg available to synthesise test audio");
            return;
        };

        let output = std::path::PathBuf::from("target/skip_policy_out.flac");
        std::fs::write(&output, b"do not touch me").expect("write the sentinel file");

        let converter = Converter::new();
        assert_eq!(
            converter.overwrite_policy,
            OverwritePolicy::Skip,
            "the default policy is the safe one; a regression here would delete files"
        );

        let metadata = crate::metadata::extract_metadata(&input).unwrap_or_default();
        let task = ConversionTask {
            id: 0,
            input_path: input,
            output_path: output.clone(),
            format: AudioFormat::Flac,
            options: crate::FormatOptions::default(),
            metadata,
            progress: ConversionProgress::default(),
            status: ConversionStatus::Running,
        };

        let tasks = Arc::new(Mutex::new(vec![task.clone()]));
        let status = Converter::convert_task(
            converter.ffmpeg_path.clone(),
            task,
            converter.overwrite_policy,
            tasks.clone(),
            converter.cancel_flag.clone(),
        )
        .await;

        assert_eq!(status, ConversionStatus::Skipped);
        let contents = std::fs::read(&output).expect("read the sentinel file");
        assert_eq!(contents, b"do not touch me", "the file must be untouched");
        let _ = std::fs::remove_file(&output);
    }
}
