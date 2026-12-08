// Metadata extraction module

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::default::get_probe;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudioMetadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album_artist: Option<String>,
    pub album: Option<String>,
    pub track: Option<u32>,
    pub disc: Option<u32>,
    pub total_tracks: Option<u32>,
    pub total_discs: Option<u32>,
    pub genre: Option<String>,
    pub year: Option<u32>,
    pub composer: Option<String>,
    pub comment: Option<String>,
    pub is_compilation: Option<bool>,
    pub duration: Option<f64>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
    pub bit_depth: Option<u16>,
    pub bitrate: Option<u32>,
    pub codec: Option<String>,
    pub file_path: std::path::PathBuf,
    pub file_size: Option<u64>,
    pub custom_tags: HashMap<String, String>,
}

impl AudioMetadata {
    pub fn new(path: &Path) -> Self {
        let mut meta = Self {
            file_path: path.to_path_buf(),
            ..Self::default()
        };
        if let Ok(metadata) = std::fs::metadata(path) {
            meta.file_size = Some(metadata.len());
        }
        meta
    }
}

/// Read tags and duration from an audio file.
///
/// Audio files are untrusted input: they arrive from downloads, shares and
/// drag-and-drop. Symphonia is fuzzed, but a decoder panic on a malformed file
/// would take the whole queue down on the UI thread, so a panic is contained
/// here and degrades to "file with no tags".
pub fn extract_metadata(path: &Path) -> Result<AudioMetadata> {
    match std::panic::catch_unwind(|| extract_metadata_inner(path)) {
        Ok(result) => result,
        Err(_) => Ok(AudioMetadata::new(path)),
    }
}

fn extract_metadata_inner(path: &Path) -> Result<AudioMetadata> {
    let mut metadata = AudioMetadata::new(path);

    // Use symphonia to extract metadata
    let file = File::open(path).context("Failed to open audio file")?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension() {
        hint.with_extension(ext.to_string_lossy().as_ref());
    }

    let meta_opts = MetadataOptions::default();
    let fmt_opts = FormatOptions::default();

    let probe = get_probe();
    let mut format = probe
        .probe(&hint, mss, fmt_opts, meta_opts)
        .context("Failed to probe audio format")?;

    // Get metadata log
    let mut metadata_log = format.metadata();

    // Skip to the latest metadata revision
    if let Some(revision) = metadata_log.skip_to_latest() {
        // Process media-level (global) tags
        for tag in &revision.media.tags {
            let key = &tag.raw.key;
            let value = tag.raw.value.to_string();
            apply_tag(&mut metadata, key, &value);
        }

        // Process per-track metadata
        for track_meta in &revision.per_track {
            for tag in &track_meta.metadata.tags {
                let key = &tag.raw.key;
                let value = tag.raw.value.to_string();
                apply_tag(&mut metadata, key, &value);
            }
        }
    }

    // Get codec and stream info from tracks
    for track in format.tracks() {
        let params = &track.codec_params;

        // Get audio-specific codec parameters
        if let Some(audio_params) = params.as_ref().and_then(|p| p.audio()) {
            // Codec info
            if metadata.codec.is_none() {
                metadata.codec = Some(audio_params.codec.to_string());
            }
            if metadata.sample_rate.is_none() {
                metadata.sample_rate = audio_params.sample_rate;
            }
            if metadata.channels.is_none() {
                metadata.channels = audio_params.channels.as_ref().map(|c| c.count() as u16);
            }
            if metadata.bit_depth.is_none() {
                metadata.bit_depth = audio_params.bits_per_sample.map(|b| b as u16);
            }
            // Note: bitrate is not directly available in AudioCodecParameters
        }

        // Duration from track's time_base and duration/num_frames
        if metadata.duration.is_none() {
            if let (Some(tb), Some(dur)) = (track.time_base, track.duration) {
                if let Some(seconds) = tb.calc_duration(dur) {
                    metadata.duration = Some(seconds.as_secs_f64());
                }
            } else if let (Some(tb), Some(frames)) = (track.time_base, track.num_frames) {
                metadata.duration =
                    Some(frames as f64 * (tb.numer.get() as f64 / tb.denom.get() as f64));
            }
        }
    }

    Ok(metadata)
}

fn apply_tag(metadata: &mut AudioMetadata, key: &str, value: &str) {
    if value.is_empty() {
        return;
    }

    match key.to_lowercase().as_str() {
        "title" | "tit2" => metadata.title = Some(value.to_string()),
        "artist" | "tpe1" => metadata.artist = Some(value.to_string()),
        "albumartist" | "album artist" | "tpe2" => metadata.album_artist = Some(value.to_string()),
        "album" | "talb" => metadata.album = Some(value.to_string()),
        "track" | "tracknumber" | "trck" => {
            if let Some(track_str) = value.split('/').next() {
                metadata.track = track_str.parse().ok();
            }
        }
        "disc" | "discnumber" | "tpoc" => {
            if let Some(disc_str) = value.split('/').next() {
                metadata.disc = disc_str.parse().ok();
            }
        }
        "totaltracks" => metadata.total_tracks = value.parse().ok(),
        "totaldiscs" => metadata.total_discs = value.parse().ok(),
        "genre" | "tcon" => metadata.genre = Some(value.to_string()),
        "year" | "date" | "tyer" | "tdrl" => {
            if let Ok(year) = value.chars().take(4).collect::<String>().parse::<u32>() {
                metadata.year = Some(year);
            }
        }
        "composer" | "tcom" => metadata.composer = Some(value.to_string()),
        "comment" | "comm" => metadata.comment = Some(value.to_string()),
        "compilation" | "cpil" => metadata.is_compilation = Some(value.parse().unwrap_or(false)),
        _ => {
            metadata
                .custom_tags
                .insert(key.to_string(), value.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_default() {
        let meta = AudioMetadata::default();
        assert!(meta.title.is_none());
        assert!(meta.artist.is_none());
    }
}
