// Naming template parser for dBpoweramp-style dynamic naming
// Format: [tag], [MAXLENGTH]N,[IFVALUE]tag,value,[IFCOMP]value1[]value2[]...
// Based on strings found in dBpoweramp binaries (MusicConverter.exe, dbConfig.exe)
// Key functions: sub_1400395d0 (parser), sub_140038e20 (renderer), sub_140075600, sub_14007a3d0

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Cut text down to at most `units` UTF-16 code units, the way Windows counts a
/// file name.
///
/// Why UTF-16 and not bytes: Windows file names are UTF-16, and the original's
/// `[MAXLENGTH]` number is a Windows-style count. Why not the old
/// `&rendered[..length]`: that sliced by **byte**, so any accented or non-Latin
/// character near the cut either split a character (a Rust panic that would take
/// the whole app down mid-batch) or quietly changed the length.
///
/// A character straddling the cut is kept whole rather than split (Windows
/// cannot store half a character). Cutting is from the end; the start of a name
/// is the part worth keeping.
///
/// The original's own cut is not recovered — see MECHANICS.md — so the
/// straddling case is this rebuild's choice, not a recovered fact.
fn truncate_to_utf16_units(text: &str, units: usize) -> String {
    let mut used = 0;
    for (index, ch) in text.char_indices() {
        let width = ch.len_utf16();
        if used + width > units {
            return text[..index].to_string();
        }
        used += width;
    }
    text.to_string()
}

/// Parsed naming template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamingTemplate {
    pub segments: Vec<TemplateSegment>,
    pub raw: String,
}

impl Default for NamingTemplate {
    fn default() -> Self {
        Self::parse("[artist] - [title]").unwrap()
    }
}

impl NamingTemplate {
    /// Parse a dBpoweramp-style naming template string
    pub fn parse(template: &str) -> Result<Self, String> {
        let mut segments = Vec::new();
        let mut chars = template.chars().peekable();
        let mut current_literal = String::new();

        while let Some(&c) = chars.peek() {
            if c == '[' {
                // Flush any pending literal
                if !current_literal.is_empty() {
                    segments.push(TemplateSegment::Literal(current_literal.clone()));
                    current_literal.clear();
                }

                // Parse bracketed segment
                chars.next(); // consume '['
                let mut segment_content = String::new();
                let mut nested = 1;

                while let Some(&c) = chars.peek() {
                    if c == '[' {
                        nested += 1;
                    } else if c == ']' {
                        nested -= 1;
                        if nested == 0 {
                            chars.next(); // consume ']'
                            break;
                        }
                    }
                    segment_content.push(chars.next().unwrap());
                }

                if nested != 0 {
                    return Err("Unmatched brackets in template".to_string());
                }

                if segment_content.eq_ignore_ascii_case("MAXLENGTH") {
                    // The original's own spelling of this token, at 0x1401276d8,
                    // is "[MAXLENGTH]maxlength,string[]": a count, a comma, then
                    // the text to limit, then an empty [] to close it. The first
                    // token of the default template is exactly this.
                    let mut digits = String::new();
                    while let Some(&c) = chars.peek() {
                        if c.is_ascii_digit() {
                            digits.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    if chars.peek() == Some(&',') {
                        chars.next();
                    }
                    // Collect the limited text up to the closing "[]".
                    let mut inner = String::new();
                    while let Some(&c) = chars.peek() {
                        if c == '[' && chars.clone().nth(1) == Some(']') {
                            chars.next();
                            chars.next();
                            break;
                        }
                        inner.push(chars.next().unwrap());
                    }
                    if let Ok(length) = digits.parse::<usize>() {
                        segments.push(TemplateSegment::MaxLength {
                            length,
                            content: Box::new(NamingTemplate::parse(&inner)?),
                        });
                    }
                    // No number after the token: leave the text unlimited rather
                    // than guess a width.
                    continue;
                }

                if let Some(segment) = TemplateSegment::parse(&segment_content) {
                    segments.push(segment);
                }
            } else {
                current_literal.push(chars.next().unwrap());
            }
        }

        if !current_literal.is_empty() {
            segments.push(TemplateSegment::Literal(current_literal));
        }

        Ok(Self {
            segments,
            raw: template.to_string(),
        })
    }

    /// Render the template with a naming context
    pub fn render(&self, ctx: &NamingContext) -> String {
        let mut result = String::new();
        let mut conditional_stack: Vec<bool> = Vec::new(); // Track IF conditions

        for segment in &self.segments {
            match segment {
                TemplateSegment::Literal(s) => {
                    if conditional_stack.iter().all(|&v| v) {
                        result.push_str(s);
                    }
                }
                TemplateSegment::Tag(tag) => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(value) = ctx.get_tag(tag) {
                            result.push_str(&value);
                        }
                    }
                }
                TemplateSegment::MaxLength { length, content } => {
                    if conditional_stack.iter().all(|&v| v) {
                        let rendered = content.render(ctx);
                        if rendered.chars().count() > *length {
                            result.push_str(&truncate_to_utf16_units(&rendered, *length));
                        } else {
                            result.push_str(&rendered);
                        }
                    }
                }
                TemplateSegment::IfValue {
                    tag,
                    true_content,
                    false_content,
                } => {
                    if conditional_stack.iter().all(|&v| v) {
                        let has_value = ctx.get_tag(tag).map(|v| !v.is_empty()).unwrap_or(false);
                        conditional_stack.push(true);
                        let chosen = if has_value {
                            true_content
                        } else {
                            false_content
                        };
                        result.push_str(&chosen.render(ctx));
                        conditional_stack.pop();
                    }
                }
                TemplateSegment::IfNotValue {
                    tag,
                    true_content,
                    false_content,
                } => {
                    if conditional_stack.iter().all(|&v| v) {
                        let has_value = ctx.get_tag(tag).map(|v| !v.is_empty()).unwrap_or(false);
                        conditional_stack.push(true);
                        let chosen = if !has_value {
                            true_content
                        } else {
                            false_content
                        };
                        result.push_str(&chosen.render(ctx));
                        conditional_stack.pop();
                    }
                }
                TemplateSegment::IfComp {
                    true_content,
                    false_content,
                } => {
                    if conditional_stack.iter().all(|&v| v) {
                        let is_compilation = ctx.is_compilation;
                        conditional_stack.push(true);
                        let chosen = if is_compilation {
                            true_content
                        } else {
                            false_content
                        };
                        result.push_str(&chosen.render(ctx));
                        conditional_stack.pop();
                    }
                }
                TemplateSegment::IfNotComp {
                    true_content,
                    false_content,
                } => {
                    if conditional_stack.iter().all(|&v| v) {
                        let is_compilation = ctx.is_compilation;
                        conditional_stack.push(true);
                        let chosen = if !is_compilation {
                            true_content
                        } else {
                            false_content
                        };
                        result.push_str(&chosen.render(ctx));
                        conditional_stack.pop();
                    }
                }
                TemplateSegment::IfMulti {
                    true_content,
                    false_content,
                } => {
                    if conditional_stack.iter().all(|&v| v) {
                        let is_multi = ctx.total_discs.unwrap_or(1) > 1;
                        conditional_stack.push(true);
                        let chosen = if is_multi {
                            true_content
                        } else {
                            false_content
                        };
                        result.push_str(&chosen.render(ctx));
                        conditional_stack.pop();
                    }
                }
                TemplateSegment::IfNotMulti {
                    true_content,
                    false_content,
                } => {
                    if conditional_stack.iter().all(|&v| v) {
                        let is_multi = ctx.total_discs.unwrap_or(1) > 1;
                        conditional_stack.push(true);
                        let chosen = if !is_multi {
                            true_content
                        } else {
                            false_content
                        };
                        result.push_str(&chosen.render(ctx));
                        conditional_stack.pop();
                    }
                }
                TemplateSegment::TrimFirstFolder { count, content } => {
                    if conditional_stack.iter().all(|&v| v) {
                        let rendered = content.render(ctx);
                        let parts: Vec<&str> = rendered.split(['\\', '/']).collect();
                        if parts.len() > *count as usize {
                            result.push_str(&parts[*count as usize..].join("\\"));
                        }
                    }
                }
                TemplateSegment::TrimLastFolder { count, content } => {
                    if conditional_stack.iter().all(|&v| v) {
                        let rendered = content.render(ctx);
                        let parts: Vec<&str> = rendered.split(['\\', '/']).collect();
                        if parts.len() > *count as usize {
                            result.push_str(&parts[..parts.len() - *count as usize].join("\\"));
                        }
                    }
                }
                TemplateSegment::Grab {
                    count,
                    tag,
                    content,
                } => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(value) = ctx.get_tag(tag) {
                            let chars: Vec<char> = value.chars().collect();
                            let grab_len = (*count as usize).min(chars.len());
                            let grabbed: String = chars.into_iter().take(grab_len).collect();
                            let mut temp_ctx = ctx.clone();
                            temp_ctx.custom_tags.insert("grab".to_string(), grabbed);
                            result.push_str(&content.render(&temp_ctx));
                        }
                    }
                }
                TemplateSegment::Group {
                    count,
                    tag,
                    content,
                } => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(value) = ctx.get_tag(tag) {
                            let chars: Vec<char> = value.chars().collect();
                            let group_len = (*count as usize).min(chars.len());
                            let grouped: String = chars.into_iter().take(group_len).collect();
                            let mut temp_ctx = ctx.clone();
                            temp_ctx.custom_tags.insert("group".to_string(), grouped);
                            result.push_str(&content.render(&temp_ctx));
                        }
                    }
                }
                TemplateSegment::OrigPath => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(path) = &ctx.orig_path {
                            result.push_str(&path.to_string_lossy());
                        }
                    }
                }
                TemplateSegment::OrigFilename => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(name) = &ctx.orig_filename {
                            result.push_str(name);
                        }
                    }
                }
                TemplateSegment::OrigDrive => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(drive) = &ctx.orig_drive {
                            result.push_str(drive);
                        }
                    }
                }
                TemplateSegment::SubPath => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(path) = &ctx.orig_path {
                            // Subpath is the relative path from the root music folder
                            result.push_str(&path.to_string_lossy());
                        }
                    }
                }
                TemplateSegment::DiscUnique => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(disc) = ctx.disc {
                            result.push_str(&format!("{:02}", disc));
                        }
                    }
                }
                TemplateSegment::TrackUnpad => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(track) = ctx.track {
                            result.push_str(&track.to_string());
                        }
                    }
                }
                TemplateSegment::Extension => {
                    if conditional_stack.iter().all(|&v| v) {
                        if let Some(ext) = &ctx.output_extension {
                            result.push_str(ext);
                        }
                    }
                }
            }
        }

        // Sanitize filename - remove invalid characters
        sanitize_filename(&result)
    }
}

/// Individual segment of a template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TemplateSegment {
    Literal(String),
    Tag(String),
    MaxLength {
        length: usize,
        content: Box<NamingTemplate>,
    },
    IfValue {
        tag: String,
        true_content: Box<NamingTemplate>,
        false_content: Box<NamingTemplate>,
    },
    IfNotValue {
        tag: String,
        true_content: Box<NamingTemplate>,
        false_content: Box<NamingTemplate>,
    },
    IfComp {
        true_content: Box<NamingTemplate>,
        false_content: Box<NamingTemplate>,
    },
    IfNotComp {
        true_content: Box<NamingTemplate>,
        false_content: Box<NamingTemplate>,
    },
    IfMulti {
        true_content: Box<NamingTemplate>,
        false_content: Box<NamingTemplate>,
    },
    IfNotMulti {
        true_content: Box<NamingTemplate>,
        false_content: Box<NamingTemplate>,
    },
    TrimFirstFolder {
        count: u32,
        content: Box<NamingTemplate>,
    },
    TrimLastFolder {
        count: u32,
        content: Box<NamingTemplate>,
    },
    Grab {
        count: u32,
        tag: String,
        content: Box<NamingTemplate>,
    },
    Group {
        count: u32,
        tag: String,
        content: Box<NamingTemplate>,
    },
    OrigPath,
    OrigFilename,
    OrigDrive,
    SubPath,
    DiscUnique,
    TrackUnpad,
    Extension,
}

impl TemplateSegment {
    fn parse(content: &str) -> Option<Self> {
        // Check for special tags first
        if content.eq_ignore_ascii_case("origpath") {
            return Some(Self::OrigPath);
        }
        if content.eq_ignore_ascii_case("origfilename") {
            return Some(Self::OrigFilename);
        }
        if content.eq_ignore_ascii_case("origdrive") {
            return Some(Self::OrigDrive);
        }
        if content.eq_ignore_ascii_case("subpath") {
            return Some(Self::SubPath);
        }
        if content.eq_ignore_ascii_case("discunique") {
            return Some(Self::DiscUnique);
        }
        if content.eq_ignore_ascii_case("track_unpad") {
            return Some(Self::TrackUnpad);
        }
        if content.eq_ignore_ascii_case("extension") {
            return Some(Self::Extension);
        }

        // MAXLENGTH in its documented "[MAXLENGTH]maxlength,string[]" form is
        // parsed by the main parser, which can see the text after the bracket.
        // The branch below can only be reached by a doubly-bracketed spelling and
        // is left unreachable for the normal form.
        if let Some(rest) = content.strip_prefix("MAXLENGTH]") {
            if let Ok(len) = rest.parse::<usize>() {
                // In dBpoweramp, MAXLENGTH applies to the next segment
                // We need to parse what follows as a nested template
                // For now, we'll handle this in the main parser by looking ahead
                return Some(Self::MaxLength {
                    length: len,
                    content: Box::new(NamingTemplate::default()),
                });
            }
        }

        // IFVALUE
        if let Some(_rest) = content.strip_prefix("IFVALUE]") {
            // Format: IFVALUE]tag,true_part,false_part
            // This requires special handling in the main parser for nested brackets
            return None; // Handled in main parser
        }

        // IF!VALUE
        if let Some(_rest) = content.strip_prefix("IF!VALUE]") {
            return None; // Handled in main parser
        }

        // IFCOMP
        if content.eq_ignore_ascii_case("IFCOMP") {
            return None; // Handled in main parser
        }

        // IF!COMP
        if content.eq_ignore_ascii_case("IF!COMP") {
            return None; // Handled in main parser
        }

        // IFMULTI
        if content.eq_ignore_ascii_case("IFMULTI") {
            return None; // Handled in main parser
        }

        // IF!MULTI
        if content.eq_ignore_ascii_case("IF!MULTI") {
            return None; // Handled in main parser
        }

        // TRIMFIRSTFOLDER
        if let Some(_rest) = content.strip_prefix("TRIMFIRSTFOLDER") {
            // let _count = _rest.parse::<u32>().unwrap_or(1);
            return None; // Handled in main parser
        }

        // TRIMLASTFOLDER
        if let Some(_rest) = content.strip_prefix("TRIMLASTFOLDER") {
            // let _count = _rest.parse::<u32>().unwrap_or(1);
            return None; // Handled in main parser
        }

        // GRAB
        if let Some(_rest) = content.strip_prefix("GRAB]") {
            return None; // Handled in main parser
        }

        // GROUP
        if let Some(_rest) = content.strip_prefix("GROUP]") {
            return None; // Handled in main parser
        }

        // Regular tag
        Some(Self::Tag(content.to_string()))
    }
}

/// Context for rendering naming templates
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NamingContext {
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
    pub is_compilation: bool,
    pub orig_path: Option<std::path::PathBuf>,
    pub orig_filename: Option<String>,
    pub orig_drive: Option<String>,
    pub output_extension: Option<String>,
    pub custom_tags: HashMap<String, String>,
    pub file_index: usize,
    pub total_files: usize,
    /// When the file was converted, used by `[date]`, `[time]`,
    /// `[day_of_week]` and `[now_year]`. `sub_140081f30` reads the clock
    /// itself, so these tags mean "now", not the recording date.
    pub recording_time: Option<chrono::NaiveDateTime>,
}

impl NamingContext {
    pub fn from_metadata(
        metadata: &crate::metadata::AudioMetadata,
        file_index: usize,
        total_files: usize,
        output_extension: Option<String>,
    ) -> Self {
        let mut ctx = Self {
            // `sub_140081f30` stamps [date]/[time] from the wall clock at
            // conversion time, so capture "now" once, here.
            recording_time: Some(chrono::Local::now().naive_local()),
            title: metadata.title.clone(),
            artist: metadata.artist.clone(),
            album_artist: metadata.album_artist.clone(),
            album: metadata.album.clone(),
            track: metadata.track,
            disc: metadata.disc,
            total_tracks: metadata.total_tracks,
            total_discs: metadata.total_discs,
            genre: metadata.genre.clone(),
            year: metadata.year,
            composer: metadata.composer.clone(),
            comment: metadata.comment.clone(),
            is_compilation: metadata.is_compilation.unwrap_or(false),
            orig_path: metadata.file_path.parent().map(|p| p.to_path_buf()),
            orig_filename: metadata
                .file_path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string()),
            orig_drive: metadata
                .file_path
                .components()
                .next()
                .map(|c| c.as_os_str().to_string_lossy().to_string()),
            output_extension,
            custom_tags: HashMap::new(),
            file_index,
            total_files,
        };

        // Fallback: use artist as album_artist if not set
        if ctx.album_artist.is_none() {
            ctx.album_artist = ctx.artist.clone();
        }

        ctx
    }

    /// Resolve one naming token to its text.
    ///
    /// Token names and padding rules come from the registry `sub_140075600`;
    /// `[time]`/`[date]`/`[day_of_week]`/`[now_year]` come from
    /// `sub_140081f30`. Tokens needing data this rebuild does not read
    /// (bitrate, frequency, encoder version, sort tags) return `None` rather
    /// than a guessed value, so a template using them renders an empty string
    /// instead of something invented.
    pub fn get_tag(&self, tag: &str) -> Option<String> {
        let key = tag.to_lowercase();
        // Padding is decided by the token text, not the tag name.
        let padded = TRUE_ZERO_PADDED.contains(&key.as_str());
        let number = |value: u32| {
            if padded {
                pad2(value)
            } else {
                value.to_string()
            }
        };

        match key.as_str() {
            "title" => self.title.clone(),
            "artist" => self.artist.clone(),
            "albumartist" | "album artist" => self.album_artist.clone(),
            "album" => self.album.clone(),
            "genre" => self.genre.clone(),
            "year" => self.year.map(|y| y.to_string()),
            "composer" => self.composer.clone(),
            "comment" => self.comment.clone(),

            // The `*_unpad` forms differ from their padded twin only here.
            "track" => self.track.map(number),
            "track_unpad" => self.track.map(|t| t.to_string()),
            "track2" => self.track.map(|t| t.to_string()),
            "track_total" => self.total_tracks.map(number),
            "track_total_unpad" => self.total_tracks.map(|t| t.to_string()),
            "disc" => self.disc.map(number),
            "disc_unpad" => self.disc.map(|d| d.to_string()),
            "disc2" => self.disc.map(|d| d.to_string()),
            "disc_total" => self.total_discs.map(number),
            "totaltracks" => self.total_tracks.map(|t| t.to_string()),
            "totaldiscs" => self.total_discs.map(|d| d.to_string()),

            // Clock items, built the way `sub_140081f30` builds them.
            "time" => self.recording_time.map(format_time),
            "date" => self.recording_time.map(format_date),
            "day_of_week" => self.recording_time.map(|t| {
                chrono::Datelike::weekday(&t)
                    .num_days_from_sunday()
                    .to_string()
            }),
            "now_year" => self
                .recording_time
                .map(|t| chrono::Datelike::year(&t).to_string())
                .or_else(|| self.year.map(|y| y.to_string())),

            "origfilename" => self.orig_filename.clone(),
            "origdrive" => self.orig_drive.clone(),
            "extension" => self.output_extension.clone(),

            "grab" => self.custom_tags.get("grab").cloned(),
            "group" => self.custom_tags.get("group").cloned(),
            _ => self.custom_tags.get(&key).cloned(),
        }
    }
}

/// Characters MusicConverter scrubs out of a file name.
///
/// Observed at 0x140128e60, loaded by 0x14004e100 through the config key
/// `FileNameChrReplace`, which falls back to the literal `"'>»<«?¿:;\-/-*-|-`.
///
/// Deliberately NOT scrubbed: `-` and `/`. That literal set repeats `-` several
/// times, which reads more like a field separator inside the config value than a
/// character to strip — and dBpoweramp's own default template writes " - " between
/// track, artist and title, so stripping `-` would make every default name
/// "___". `/` is left alone because the template uses path separators.
const INVALID_NAME_CHARS: &[char] = &['"', '\'', '>', '»', '<', '«', '?', '¿', ':', ';', '*', '|'];

/// Sanitise one path component (not a whole path).
fn sanitize_component(component: &str) -> String {
    let cleaned: String = component
        .chars()
        .map(|c| match c {
            c if INVALID_NAME_CHARS.contains(&c) => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    // A component that is empty, or only dots, is not a usable folder or file name.
    if cleaned.is_empty() || cleaned.chars().all(|c| c == '.') {
        "_".to_string()
    } else {
        cleaned
    }
}

/// Sanitise a rendered template, keeping the `\` separators the template
/// produces so the output still nests into folders.
fn sanitize_filename(rendered: &str) -> String {
    rendered
        .split('\\')
        .map(sanitize_component)
        .collect::<Vec<_>>()
        .join("\\")
}

/// Build the output path for one converted file, guaranteed to stay inside
/// `output_dir`.
///
/// [`NamingTemplate::render`] scrubs invalid filename characters but deliberately
/// keeps path separators, and tag values come from the file being converted. A
/// crafted audio file could therefore carry an artist tag of `..\..\Windows` or
/// `C:\Windows`, and `output_dir.join(rendered)` would resolve outside the folder
/// the user picked. This is the last point before a path is trusted, so every
/// component is checked here: empty, `.`, `..` and drive/UNC prefixes are
/// dropped, and the result is verified to start with the output folder.
pub fn safe_output_path(output_dir: &Path, rendered: &str, extension: &str) -> PathBuf {
    let base = if output_dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        output_dir
    };

    let mut parts: Vec<&str> = Vec::new();
    for raw in rendered.split(['\\', '/']) {
        let component = raw.trim();
        if component.is_empty() || component == "." || component == ".." {
            continue;
        }

        // "C:" is a drive prefix, not a folder name; dropping it keeps
        // `C:\Windows\x` inside the output folder instead of overwriting it.
        let is_drive = component
            .strip_suffix(':')
            .map(|stem| stem.len() == 1 && stem.chars().all(|c| c.is_ascii_alphabetic()))
            .unwrap_or(false);
        if is_drive {
            continue;
        }

        // Windows strips trailing dots and spaces from a component itself; doing
        // it here keeps the path we report and the path on disk identical.
        let component = component.trim_end_matches(['.', ' ']);
        if component.is_empty() || component == "." || component == ".." {
            continue;
        }
        parts.push(component);
    }

    // Nothing usable was rendered (e.g. a template of only separators).
    let file_name = match parts.pop() {
        Some(name) => format!("{name}.{extension}"),
        None => format!("converted.{extension}"),
    };

    let mut path = base.to_path_buf();
    for part in &parts {
        path.push(part);
    }
    path.push(file_name);

    if path.starts_with(base) {
        path
    } else {
        // Unreachable given the checks above, kept as a belt-and-braces guard so
        // a future change here can never write outside the chosen folder.
        base.join(format!("converted.{extension}"))
    }
}

// ---------------------------------------------------------------------------
// Template validation, recovered from MusicConverter.exe
// ---------------------------------------------------------------------------
/// Message shown when a template would give every track the same file name.
///
/// **Observed** verbatim in function `0x140038e20`.
pub const TEMPLATE_VALIDATION_MESSAGE: &str = "Naming has to be formed using dynamic items (such as [title] or [track]) otherwise every track will have the same filename.";

/// Caption of that message. **Observed** as `L"dBpoweramp"` in `0x140038e20`.
pub const TEMPLATE_VALIDATION_CAPTION: &str = "dBpoweramp";

/// Icon code the original passes to `MessageBoxW` in `0x140038e20`.
///
/// **Observed** as the literal `0x40` = `MB_ICONINFORMATION` (decimal 64). The
/// original is a native Win32 dialog; this rebuild paints its own UI, so the code
/// is mirrored onto the closest egui severity below rather than passed to Win32.
pub const TEMPLATE_VALIDATION_MSG_ICON: u32 = 64;

/// Every token `[name]` the original registers as a naming item.
///
/// Recovered from `sub_140075600` (the token registry), which pairs each label
/// string with its internal tag name. This is the **display and rendering**
/// vocabulary: the naming help menu (`sub_14007a3d0`) offers every one of them,
/// so they are all real.
pub const DYNAMIC_TOKENS: &[&str] = &[
    // --- metadata tags ----------------------------------------------------
    "artist",
    "album",
    "album artist",
    "title",
    "genre",
    "year",
    "track",
    "disc",
    "composer",
    "conductor",
    "band",
    "isrc",
    "label",
    "mood",
    "style",
    "tempo",
    "compilation",
    "orchestra",
    "soloists",
    "instrument",
    "period",
    "chorus",
    "catalog #",
    "work",
    "movement name",
    "movement count",
    "movement number",
    "upc",
    "rating",
    "copyright",
    "subtitle",
    "cddb_id",
    "track_unpad",
    "track_total",
    "track_total_unpad",
    "disc_total",
    // --- sort tags (registered at 0x1401266e0 and neighbours) -------------
    "title sort",
    "artist sort",
    "album artist sort",
    "album sort",
    "soloistssort",
    "composersort",
    "conductorsort",
    // --- technical and derived items --------------------------------------
    "audio_quality",
    "bitrate",
    "k_bitrate",
    "bits_per_sample",
    "bytes_per_sample",
    "channels",
    "channels_subone",
    "encoder",
    "encoder+",
    "extension",
    "origext",
    "frequency",
    "gapless",
    "id_tag",
    "length",
    "length_seconds",
    "length_mmss",
    "length_hhmmss",
    "protected",
    // --- clock items, filled by `sub_140081f30` ---------------------------
    "time",
    "date",
    "day_of_week",
    "now_year",
    "source_date",
    // --- file identity ----------------------------------------------------
    "origdrive",
    "origfilename",
    "origpath",
    "subpath",
    "unique",
    "discunique",
    "tag",
    "batchname",
    "batchid",
    // --- structural / conditional items -----------------------------------
    "ifvalue",
    "ifequals",
    "if!equals",
    "multitag",
    "tags",
    "IFCOMP",
    "IF!COMP",
    "IFMULTI",
    "IF!MULTI",
    "UPPER",
    "LOWER",
    "RIGHT",
    "GRAB",
    "TRIM",
    "DEL",
    "SETLEN",
    "TRIMFIRSTFOLDER",
    "TRIMLASTFOLDER",
    "MAXLENGTH",
    "FRONTFOLDER",
    "BACKFOLDER",
    "REPLACE",
    "WORD",
    "GROUP",
    "SPLIT",
];

/// The narrower set `sub_14007fbb0` searches for when deciding whether a
/// template holds a *dynamic item*.
///
/// The original has **two** vocabularies. These 61 are enough to satisfy the
/// validator, but `[title sort]`, `[date]`, `[time]`, `[cddb_id]`,
/// `[day_of_week]`, `[now_year]`, `[batchname]` and `[batchid]` are **not** in
/// `sub_14007fbb0`'s search. A template made only of `[date]` is therefore
/// registered and offered in the help menu, yet the validator still refuses it.
/// Keeping the two lists apart is what reproduces that behaviour.
pub const VALIDATION_TOKENS: &[&str] = &[
    "artist",
    "album",
    "album artist",
    "composer",
    "conductor",
    "title",
    "genre",
    "year",
    "track",
    "tag",
    "track_unpad",
    "track_total_unpad",
    "track_total",
    "disc",
    "disc_total",
    "band",
    "rating",
    "tempo",
    "label",
    "isrc",
    "upc",
    "compilation",
    "mood",
    "style",
    "copyright",
    "subtitle",
    "length",
    "orchestra",
    "soloists",
    "instrument",
    "period",
    "chorus",
    "catalog #",
    "work",
    "movement name",
    "movement count",
    "movement number",
    "length_seconds",
    "length_mmss",
    "length_hhmmss",
    "id_tag",
    "audio_quality",
    "protected",
    "gapless",
    "frequency",
    "channels",
    "channels_subone",
    "bits_per_sample",
    "bytes_per_sample",
    "bitrate",
    "k_bitrate",
    "ifequals",
    "ifvalue",
    "if!equals",
    "tags",
    "ifcomp",
    "if!comp",
    "ifmulti",
    "if!multi",
    "encoder",
    "encoder+",
];

/// Which tags the original renders zero-padded.
///
/// `sub_140075600` pairs `[track]`, `[track_unpad]`, `[track_total]` and
/// `[track_total_unpad]` with the **same** internal tag name `track`
/// (0x14012b900 holds "track", "disc", "band", "rating", "tempo"), so the
/// padded/unpadded choice is made from the token text, not from the tag. Only
/// the names below keep zero padding; the `*_unpad` forms do not. The **width**
/// is 2 — the universal track-number width, and what the rebuild already used.
pub const TRUE_ZERO_PADDED: &[&str] = &["track", "disc"];

/// Zero-pad a number to two digits, the width `[track]` and `[disc]` use.
fn pad2(value: u32) -> String {
    format!("{:02}", value)
}

/// `[time]`, exactly as the original formats it.
///
/// `sub_140081f30` passes the literal format `hh':'mm':'ss tt` to
/// `GetTimeFormatW`, so the colons are forced literals and `tt` is the locale's
/// AM/PM designator. The tag means *now*: the original reads the wall clock, not
/// any recording date.
fn format_time(when: chrono::NaiveDateTime) -> String {
    when.format("%I:%M:%S %p").to_string()
}

/// `[date]`, as the original formats it.
///
/// `sub_140081f30` calls `GetDateFormatW(LOCALE_USER_DEFAULT, 0, ...)`: no
/// `DATE_*` flags at all, which makes it the user's **short date** pattern.
/// Reproducing that needs the OS locale, which Rust's standard formatting does
/// not expose, so this keeps the same month/day/year shape and is marked
/// estimated in the mechanics sheet.
fn format_date(when: chrono::NaiveDateTime) -> String {
    when.format("%m/%d/%Y").to_string()
}

/// True when `tag` is one of the tokens the original searches for.
#[allow(dead_code)]
pub fn is_known_tag(tag: &str) -> bool {
    let lowered = tag.trim().to_ascii_lowercase();
    DYNAMIC_TOKENS
        .iter()
        .any(|known| known.eq_ignore_ascii_case(&lowered))
}

/// Does this template text contain at least one dynamic item?
///
/// This mirrors `0x14007fbb0`: a **literal, case-insensitive search of the raw
/// template text** for each bracket token in `DYNAMIC_TOKENS`. The original does
/// not parse the template first and does not merely look for a `[`, so neither
/// does this. Note this is a wider test than "known tag": file-identity and
/// conditional items count too, which is what the original's vocabulary covers.
pub fn template_has_dynamic_items(template_text: &str) -> bool {
    let haystack = template_text.to_ascii_lowercase();
    VALIDATION_TOKENS.iter().any(|token| {
        let needle = format!("[{}]", token.to_ascii_lowercase());
        haystack.contains(&needle)
    })
}

/// Validate a template the way `0x140038e20` does before accepting the dialog.
///
/// Returns `None` when the template is acceptable, or `Some(message)` — the
/// original's own wording — when it would be refused.
pub fn validate_template(template_text: &str) -> Option<&'static str> {
    if template_has_dynamic_items(template_text) {
        None
    } else {
        Some(TEMPLATE_VALIDATION_MESSAGE)
    }
}

/// Severity to show, derived from the recovered icon code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationSeverity {
    Info,
    Warning,
}

/// Map the recovered Win32 icon code onto a severity this UI can paint.
pub fn validation_severity() -> ValidationSeverity {
    const MB_ICONERROR: u32 = 0x10;
    const MB_ICONWARNING: u32 = 0x30;
    match TEMPLATE_VALIDATION_MSG_ICON {
        MB_ICONERROR | MB_ICONWARNING => ValidationSeverity::Warning,
        _ => ValidationSeverity::Info,
    }
}

#[cfg(test)]
mod validation_tests {
    use super::*;

    #[test]
    fn icon_and_message_match_the_decompiled_function() {
        // 0x140038e20 passes 0x40 to MessageBoxW, and this exact sentence.
        assert_eq!(TEMPLATE_VALIDATION_MSG_ICON, 64);
        assert_eq!(TEMPLATE_VALIDATION_CAPTION, "dBpoweramp");
        assert!(
            TEMPLATE_VALIDATION_MESSAGE.starts_with("Naming has to be formed using dynamic items")
        );
        assert_eq!(validation_severity(), ValidationSeverity::Info);
    }

    #[test]
    fn literal_only_template_is_refused() {
        assert_eq!(
            validate_template("My Music"),
            Some(TEMPLATE_VALIDATION_MESSAGE)
        );
    }

    #[test]
    fn template_with_a_real_tag_is_accepted() {
        assert_eq!(validate_template("[artist] - [title]"), None);
    }

    #[test]
    fn the_real_default_template_is_accepted() {
        assert_eq!(validate_template(crate::DEFAULT_NAMING_TEMPLATE), None);
    }

    #[test]
    fn separator_items_alone_do_not_count_as_dynamic() {
        // 0x14007fbb0 matches whole "[token]" strings only, so [MAXLENGTH]
        // wrapping literal text leaves no dynamic item and must be refused.
        assert!(validate_template("[MAXLENGTH]80,My Music").is_some());
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn the_default_templates_own_maxlength_wrappers_behave() {
        // The verbatim default template starts "[MAXLENGTH]80,[album]". Before
        // this was wired up, that rendered as a literal "80," in the file name.
        let mut ctx = NamingContext::default();
        ctx.album = Some("A".repeat(100));
        ctx.artist = Some("Band".to_string());
        ctx.title = Some("Song".to_string());
        let t = NamingTemplate::parse(crate::DEFAULT_NAMING_TEMPLATE).unwrap();
        let out = t.render(&ctx);
        assert!(
            !out.contains("80,"),
            "[MAXLENGTH]'s own number leaked into the name: {out}"
        );
        // The album is limited to 80 characters.
        assert!(out.contains(&"A".repeat(80)));
        assert!(!out.contains(&"A".repeat(81)));
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn maxlength_counts_characters_not_bytes_and_never_splits_one() {
        // The old code did `&rendered[..len]`, a byte slice: with "Björk" and a
        // limit of 3 that panicked ("byte index 3 is not a char boundary"), which
        // would take the app down mid-conversion.
        let mut ctx = NamingContext::default();
        ctx.artist = Some("Björk".to_string());
        let t = NamingTemplate::parse("[MAXLENGTH]3,[artist]").unwrap();
        assert_eq!(t.render(&ctx), "Bjö");

        // Exactly at the limit: nothing is cut.
        let t = NamingTemplate::parse("[MAXLENGTH]5,[artist]").unwrap();
        assert_eq!(t.render(&ctx), "Björk");

        // A character straddling the cut is kept whole, never split in half.
        let t = NamingTemplate::parse("[MAXLENGTH]4,[artist]").unwrap();
        assert_eq!(t.render(&ctx), "Björ");

        // A character outside the Basic Multilingual Plane (one musical symbol)
        // is two UTF-16 units wide, as Windows counts it.
        ctx.artist = Some("\u{1D11E}ab".to_string());
        let t = NamingTemplate::parse("[MAXLENGTH]2,[artist]").unwrap();
        assert_eq!(t.render(&ctx), "\u{1D11E}");
    }

    #[test]
    fn token_match_is_case_insensitive_like_the_literal_search() {
        assert_eq!(validate_template("[ARTIST] - x"), None);
    }

    #[test]
    fn the_validator_accepts_exactly_the_61_recovered_strings() {
        // 0x14007fbb0 searches for these; every one must satisfy validation.
        for token in VALIDATION_TOKENS {
            assert!(
                template_has_dynamic_items(&format!("prefix[{}]suffix", token)),
                "token [{}] is searched by sub_14007fbb0 and must validate",
                token
            );
        }
        assert_eq!(VALIDATION_TOKENS.len(), 61);
    }

    #[test]
    fn rendering_tokens_that_do_not_validate_are_still_registered() {
        // The original has two vocabularies. These are registered by
        // sub_140075600 and offered in the help menu, yet absent from
        // sub_14007fbb0's search, so a template built only from them is
        // refused. This is the original's behaviour, not a gap in the rebuild.
        for token in [
            "date",
            "time",
            "cddb_id",
            "title sort",
            "day_of_week",
            "now_year",
        ] {
            assert!(
                DYNAMIC_TOKENS.contains(&token),
                "[{}] should be a registered token",
                token
            );
            assert!(
                !template_has_dynamic_items(&format!("[{}] only", token)),
                "[{}] must not satisfy the dynamic-item test",
                token
            );
        }
    }

    #[test]
    fn track_is_zero_padded_and_track_unpad_is_not() {
        // sub_140075600 pairs [track] and [track_unpad] with the same tag
        // "track" (0x14012b900), so the padding difference lives in the token
        // text, not the tag.
        let ctx = NamingContext {
            recording_time: None,
            title: Some("Song".to_string()),
            artist: Some("Band".to_string()),
            album_artist: None,
            album: Some("Album".to_string()),
            track: Some(3),
            disc: Some(1),
            total_tracks: Some(12),
            total_discs: Some(1),
            genre: None,
            year: None,
            composer: None,
            comment: None,
            is_compilation: false,
            orig_path: None,
            orig_filename: None,
            orig_drive: None,
            output_extension: Some("mp3".to_string()),
            custom_tags: std::collections::HashMap::new(),
            file_index: 0,
            total_files: 1,
        };
        let render = |t: &str| NamingTemplate::parse(t).unwrap().render(&ctx);
        assert_eq!(render("[track]"), "03");
        assert_eq!(render("[track_unpad]"), "3");
        assert_eq!(render("[disc]"), "01");
        assert_eq!(render("[track_total]"), "12");
    }

    #[test]
    fn time_uses_the_originals_forced_colon_format() {
        // sub_140081f30 passes "hh':'mm':'ss tt" to GetTimeFormatW.
        let when = chrono::NaiveDate::from_ymd_opt(2024, 5, 17)
            .and_then(|d| d.and_hms_opt(14, 5, 9))
            .unwrap();
        assert_eq!(format_time(when), "02:05:09 PM");
        assert_eq!(format_date(when), "05/17/2024");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default template is the verbatim string from 0x140127980. Rendering it
    /// must keep its `\` folder separators and its " - " separators, and must not
    /// let a scrubber turn them into underscores.
    #[test]
    fn default_template_keeps_separators() {
        let template = NamingTemplate::parse(crate::DEFAULT_NAMING_TEMPLATE).unwrap();
        let ctx = NamingContext {
            title: Some("Song".into()),
            artist: Some("Band".into()),
            album: Some("Record".into()),
            track: Some(3),
            is_compilation: false,
            ..Default::default()
        };

        let rendered = template.render(&ctx);

        assert!(
            rendered.contains('\\'),
            "folder separators must survive sanitising, got {rendered:?}"
        );
        assert!(
            rendered.contains(" - "),
            "the ' - ' separator must survive, got {rendered:?}"
        );
        assert!(
            rendered.contains("03 Band - Song"),
            "track is zero padded and joined by ' - ', got {rendered:?}"
        );
    }

    #[test]
    fn invalid_characters_are_scrubbed_but_hyphen_is_not() {
        assert_eq!(sanitize_component("a:b"), "a_b");
        assert_eq!(sanitize_component("a?b"), "a_b");
        assert_eq!(sanitize_component("a»b"), "a_b");
        assert_eq!(sanitize_component("Band - Song"), "Band - Song");
    }

    #[test]
    fn sanitize_keeps_folder_structure() {
        assert_eq!(
            sanitize_filename("Album\\03 Band - Song"),
            "Album\\03 Band - Song"
        );
        assert_eq!(sanitize_filename("Al:bum\\03 Band"), "Al_bum\\03 Band");
    }
}

#[cfg(test)]
mod path_safety_tests {
    use super::safe_output_path;
    use std::path::{Path, PathBuf};

    /// A tag value is attacker-controlled text in an audio file. It must not be
    /// able to make the converter write outside the chosen output folder.
    #[test]
    fn rendered_paths_cannot_escape_the_output_folder() {
        let base = Path::new("out");

        assert_eq!(
            safe_output_path(base, "..\\..\\Windows\\evil", "mp3"),
            PathBuf::from("out\\Windows\\evil.mp3")
        );
        assert_eq!(
            safe_output_path(base, "C:\\Windows\\evil", "mp3"),
            PathBuf::from("out\\Windows\\evil.mp3")
        );
        assert_eq!(
            safe_output_path(base, "\\\\server\\share\\evil", "mp3"),
            PathBuf::from("out\\server\\share\\evil.mp3")
        );
    }

    /// Every produced path must still be under the folder it was given, including
    /// the degenerate templates.
    #[test]
    fn every_output_path_stays_under_the_output_folder() {
        let base = Path::new("C:\\Music\\Out");
        for rendered in [
            "Album\\05 Band - Song",
            "..\\escaped",
            "C:\\Windows\\System32\\evil",
            "\\\\server\\share\\evil",
            "..",
            ".",
            "",
            "\\",
            "folder\\..\\..\\..\\x",
        ] {
            let path = safe_output_path(base, rendered, "flac");
            assert!(
                path.starts_with(base),
                "{rendered:?} produced {path:?}, which is outside the output folder"
            );
        }
    }

    /// Normal templates are untouched.
    #[test]
    fn ordinary_names_keep_their_folder_structure() {
        assert_eq!(
            safe_output_path(Path::new("out"), "Album\\05 Band - Song", "flac"),
            PathBuf::from("out\\Album\\05 Band - Song.flac")
        );
        assert_eq!(
            safe_output_path(Path::new("out"), "Track", "mp3"),
            PathBuf::from("out\\Track.mp3")
        );
    }

    /// End to end: a tag inside the audio file reaches the filename, and the path
    /// builder must contain it. This is the attack path an untrusted file would
    /// take: crafted `artist` tag + a template that uses it.
    #[test]
    fn a_crafted_tag_cannot_escape_the_output_folder() {
        use crate::naming::{NamingContext, NamingTemplate};

        let ctx = NamingContext {
            artist: Some("..\\..\\..\\Windows\\System32".to_string()),
            title: Some("evil".to_string()),
            ..Default::default()
        };

        let template = NamingTemplate::parse("[artist]\\[title]").expect("template parses");
        let rendered = template.render(&ctx);
        let path = safe_output_path(Path::new("C:\\Music\\Out"), &rendered, "mp3");

        assert!(
            path.starts_with(Path::new("C:\\Music\\Out")),
            "tag text escaped the output folder: {path:?}"
        );
        assert!(
            !path.to_string_lossy().contains(".."),
            "no parent-directory component may survive: {path:?}"
        );
    }

    /// A name that sanitises to nothing still produces a usable file.
    #[test]
    fn an_empty_name_falls_back_to_converted() {
        assert_eq!(
            safe_output_path(Path::new("out"), "..", "mp3"),
            PathBuf::from("out\\converted.mp3")
        );
    }
}
