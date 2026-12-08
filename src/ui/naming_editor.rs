// Naming template editor with a real draft buffer, so invalid text is not
// silently replaced while the user is typing, plus a block palette for building
// a template without memorising the token syntax.

use crate::naming::NamingContext;
use crate::naming::NamingTemplate;
use crate::naming::{
    validate_template, validation_severity, ValidationSeverity, TEMPLATE_VALIDATION_CAPTION,
};
use crate::theme;
use crate::MusicConverterApp;
use eframe::egui;
use egui::{Align, Id, Layout, RichText, TextStyle, Ui};
use std::path::PathBuf;

/// Id of the template text area, so the block palette can insert at its cursor.
const EDITOR_ID: &str = "naming_template_text";

/// A ready-made template the user can start from.
struct Preset {
    label: &'static str,
    template: &'static str,
}

/// A token or structural block the palette can insert.
struct Block {
    label: &'static str,
    insert: &'static str,
    hint: &'static str,
}

const PRESETS: &[Preset] = &[
    Preset {
        label: "ARTIST — TITLE",
        template: "[artist] - [title]",
    },
    Preset {
        label: "NUMBERED",
        template: "[track] [artist] - [title]",
    },
    Preset {
        label: "ALBUM FOLDER",
        template: "[album]\\[track] [artist] - [title]",
    },
    Preset {
        label: "DEFAULT",
        template: crate::DEFAULT_NAMING_TEMPLATE,
    },
];

const TAG_BLOCKS: &[Block] = &[
    Block {
        label: "ARTIST",
        insert: "[artist]",
        hint: "Track artist",
    },
    Block {
        label: "ALBUM ARTIST",
        insert: "[album artist]",
        hint: "Album artist, falling back to the track artist",
    },
    Block {
        label: "ALBUM",
        insert: "[album]",
        hint: "Album title",
    },
    Block {
        label: "TITLE",
        insert: "[title]",
        hint: "Track title",
    },
    Block {
        label: "TRACK",
        insert: "[track]",
        hint: "Track number, zero padded to two digits",
    },
    Block {
        label: "TRACK 1",
        insert: "[track_unpad]",
        hint: "Track number without zero padding",
    },
    Block {
        label: "DISC",
        insert: "[disc]",
        hint: "Disc number, zero padded",
    },
    Block {
        label: "YEAR",
        insert: "[year]",
        hint: "Four-digit year",
    },
    Block {
        label: "GENRE",
        insert: "[genre]",
        hint: "Genre tag",
    },
    Block {
        label: "COMPOSER",
        insert: "[composer]",
        hint: "Composer tag",
    },
];

const STRUCTURE_BLOCKS: &[Block] = &[
    Block {
        label: "FOLDER \\",
        insert: "\\",
        hint: "Start a subfolder. The output folder is created automatically.",
    },
    Block {
        label: "MAXLENGTH",
        insert: "[MAXLENGTH]80,[title][]",
        hint: "Cap the next segment at 80 characters",
    },
    Block {
        label: "IFVALUE",
        insert: "[IFVALUE]album artist,[album artist],[]",
        hint: "Use the album artist when the tag exists, otherwise nothing",
    },
];

pub fn show(ui: &mut Ui, app: &mut MusicConverterApp) {
    ui.set_min_width(680.0);

    let mut draft = app
        .naming_draft
        .take()
        .unwrap_or_else(|| app.naming_template.raw.clone());
    let mut dirty = false;

    ui.label(
        RichText::new(
            "Build the output path from blocks, or type it directly. Changes apply live.",
        )
        .font(theme::ui_font(12.0))
        .color(theme::BONE_500),
    );

    ui.add_space(8.0);
    theme::micro(ui, "QUICK PRESETS");
    ui.add_space(5.0);
    ui.horizontal_wrapped(|ui| {
        for preset in PRESETS {
            if theme::small(ui, preset.label)
                .on_hover_text(preset.template)
                .clicked()
            {
                draft = preset.template.to_string();
                dirty = true;
            }
        }
    });

    ui.add_space(10.0);
    theme::micro(ui, "TAGS");
    ui.add_space(5.0);
    ui.horizontal_wrapped(|ui| {
        for block in TAG_BLOCKS {
            if theme::small(ui, block.label)
                .on_hover_text(block.hint)
                .clicked()
            {
                insert_block(ui.ctx(), &mut draft, block.insert);
                dirty = true;
            }
        }
    });

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        for block in STRUCTURE_BLOCKS {
            if theme::small(ui, block.label)
                .on_hover_text(block.hint)
                .clicked()
            {
                insert_block(ui.ctx(), &mut draft, block.insert);
                dirty = true;
            }
        }
    });

    ui.add_space(6.0);
    ui.label(
        RichText::new(
            "SYNTAX: [tag]  ·  FOLDERS WITH \\  ·  [MAXLENGTH]80,text[]  ·  [IFVALUE]tag,true,false[]",
        )
        .font(theme::mono(8.0))
        .color(theme::BONE_700),
    );

    ui.add_space(8.0);
    theme::hairline(ui);
    ui.add_space(8.0);

    let response = ui.add(
        egui::TextEdit::multiline(&mut draft)
            .id(Id::new(EDITOR_ID))
            .font(TextStyle::Monospace)
            .desired_rows(4)
            .desired_width(f32::INFINITY),
    );

    if response.changed() {
        dirty = true;
    }

    // Reparse once per frame, whether the text came from typing or a block.
    if dirty {
        if let Ok(new_template) = NamingTemplate::parse(&draft) {
            app.naming_template = new_template;
        }
    }

    ui.add_space(6.0);

    if let Err(error) = NamingTemplate::parse(&draft) {
        ui.label(
            RichText::new(format!(
                "{TEMPLATE_VALIDATION_CAPTION}: Could not read the template — {error}"
            ))
            .font(theme::mono(8.5))
            .color(theme::BLOOD),
        );
    } else if let Some(message) = validate_template(&draft) {
        let shown = match validation_severity() {
            ValidationSeverity::Warning => {
                format!("⚠ {TEMPLATE_VALIDATION_CAPTION}: {message}")
            }
            ValidationSeverity::Info => {
                format!("ℹ {TEMPLATE_VALIDATION_CAPTION}: {message}")
            }
        };
        ui.label(
            RichText::new(shown)
                .font(theme::mono(8.5))
                .color(theme::SODIUM),
        );
    }

    ui.add_space(10.0);
    theme::hairline(ui);
    ui.add_space(8.0);

    let sample_ctx = sample_context();
    let preview = app.naming_template.render(&sample_ctx);

    let mut comp_ctx = sample_ctx;
    comp_ctx.is_compilation = true;
    comp_ctx.album_artist = Some("Various Artists".to_string());
    let comp_preview = app.naming_template.render(&comp_ctx);

    // Both previews side by side: they are the same shape of information, and
    // stacking them made the sheet too tall for a 680px window.
    let column = ((ui.available_width() - 18.0) * 0.5).max(200.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::Vec2::new(column, 0.0),
            Layout::top_down(Align::Min),
            |ui| {
                theme::micro(ui, "PREVIEW / STANDARD");
                ui.add_space(3.0);
                theme::inset_frame().show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&preview)
                                .font(theme::mono(9.5))
                                .color(theme::VERDIGRIS),
                        )
                        .wrap(),
                    );
                });
            },
        );

        ui.add_space(18.0);

        ui.allocate_ui_with_layout(
            egui::Vec2::new(column, 0.0),
            Layout::top_down(Align::Min),
            |ui| {
                theme::micro(ui, "PREVIEW / COMPILATION");
                ui.add_space(3.0);
                theme::inset_frame().show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&comp_preview)
                                .font(theme::mono(9.5))
                                .color(theme::SODIUM),
                        )
                        .wrap(),
                    );
                });
            },
        );
    });

    ui.add_space(8.0);
    theme::hairline(ui);
    ui.add_space(6.0);
    ui.allocate_ui_with_layout(
        egui::Vec2::new(ui.available_width(), 34.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            if theme::button(ui, "CLOSE", theme::ButtonKind::Secondary, true).clicked() {
                app.show_naming_editor = false;
            }
            ui.label(
                RichText::new("INVALID TEXT IS KEPT IN THE DRAFT")
                    .font(theme::mono(7.8))
                    .color(theme::BONE_700),
            );
        },
    );

    app.naming_draft = Some(draft);
}

/// Insert a block at the text area's cursor, replacing any selection.
///
/// Without a cursor (first frame, or the editor never focused) the block goes to
/// the end, which is what a left-to-right builder expects anyway.
fn insert_block(ctx: &egui::Context, text: &mut String, block: &str) {
    let id = Id::new(EDITOR_ID);
    let state = egui::widgets::text_edit::TextEditState::load(ctx, id);

    let char_count = text.chars().count();
    let (start, end) = match state.as_ref().and_then(|state| state.cursor.char_range()) {
        Some(range) => (
            range.primary.index.min(range.secondary.index),
            range.primary.index.max(range.secondary.index),
        ),
        None => (char_count, char_count),
    };
    let start = start.min(char_count);
    let end = end.min(char_count);

    let start_byte = byte_index(text, start);
    let end_byte = byte_index(text, end);
    text.replace_range(start_byte..end_byte, block);

    if let Some(mut state) = state {
        let after = start + block.chars().count();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(
                egui::text::CCursor::new(after),
            )));
        state.store(ctx, id);
    }
    // Keep typing in the template rather than in the chip that was clicked.
    ctx.memory_mut(|memory| memory.request_focus(id));
}

fn byte_index(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map(|(byte, _)| byte)
        .unwrap_or(text.len())
}

fn sample_context() -> NamingContext {
    NamingContext {
        // Fixed clock for the preview: a live one would tick every second
        // inside [time] and make the sample hard to read.
        recording_time: chrono::NaiveDate::from_ymd_opt(2024, 5, 17)
            .and_then(|d| d.and_hms_opt(14, 5, 9)),
        title: Some("Song Title".to_string()),
        artist: Some("Artist Name".to_string()),
        album_artist: Some("Album Artist".to_string()),
        album: Some("Album Name".to_string()),
        track: Some(5),
        disc: Some(1),
        total_tracks: Some(12),
        total_discs: Some(1),
        genre: Some("Rock".to_string()),
        year: Some(2024),
        composer: Some("Composer".to_string()),
        comment: Some(String::new()),
        is_compilation: false,
        orig_path: Some(PathBuf::from("C:\\Music\\Artist\\Album")),
        orig_filename: Some("05 Song Title".to_string()),
        orig_drive: Some("C:".to_string()),
        output_extension: Some("mp3".to_string()),
        custom_tags: std::collections::HashMap::new(),
        file_index: 1,
        total_files: 10,
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// With no cursor (fresh window, palette used before the text area was
    /// focused) a block goes to the end, which builds the template left to right.
    #[test]
    fn a_block_is_appended_when_there_is_no_cursor() {
        let ctx = egui::Context::default();
        let mut text = String::from("[artist] - ");
        insert_block(&ctx, &mut text, "[title]");
        assert_eq!(text, "[artist] - [title]");
    }

    /// Insertion must be indexed by character, not byte, or a template with a
    /// non-ASCII folder name would be cut mid-codepoint.
    #[test]
    fn byte_index_counts_characters_not_bytes() {
        let text = "aé[title]";
        assert_eq!(byte_index(text, 0), 0);
        assert_eq!(byte_index(text, 2), 3);
        assert_eq!(byte_index(text, text.chars().count()), text.len());
    }
}
