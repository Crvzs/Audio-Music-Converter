// Settings window, restyled to the Observer OS system sheet.

use crate::converter::{Mp3BitrateMode, OverwritePolicy};
use crate::theme;
use crate::{AudioFormat, MusicConverterApp};
use eframe::egui;
use egui::{Align, Layout, RichText, Ui, Vec2};
use std::path::PathBuf;

/// Two columns rather than one tall sheet: the settings then fit above the
/// action bar even at the 680px minimum window height.
pub fn show(ui: &mut Ui, app: &mut MusicConverterApp) {
    ui.set_min_width(720.0);

    ui.label(
        RichText::new("ARCHIVE PREFERENCES / DEFAULTS FOR EVERY NEW RUN")
            .font(theme::mono(8.5))
            .color(theme::SODIUM),
    );

    ui.add_space(6.0);
    theme::hairline(ui);
    ui.add_space(10.0);

    ui.horizontal_top(|ui| {
        // Left column: where things go and how hard the machine works.
        ui.allocate_ui_with_layout(Vec2::new(360.0, 0.0), Layout::top_down(Align::Min), |ui| {
            path_row(ui, app, "OUTPUT DIRECTORY", PathKind::Folder);
            ui.add_space(10.0);
            path_row(ui, app, "FFMPEG PATH", PathKind::Executable);

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::micro(ui, "DEFAULT FORMAT");
                    ui.add_space(3.0);
                    egui::ComboBox::from_id_salt("default_format")
                        .width(150.0)
                        .selected_text(format!("{:?}", app.selected_format))
                        .show_ui(ui, |ui| {
                            for format in AudioFormat::all() {
                                ui.selectable_value(
                                    &mut app.selected_format,
                                    format,
                                    format!("{:?}", format),
                                );
                            }
                        });
                });

                ui.add_space(18.0);

                ui.vertical(|ui| {
                    theme::micro(ui, "PARALLEL CONVERSIONS");
                    ui.add_space(3.0);
                    ui.add(egui::DragValue::new(&mut app.converter.max_parallel).range(1..=16));
                });
            });

            ui.add_space(10.0);
            theme::micro(ui, "IF THE OUTPUT FILE EXISTS");
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                for policy in [OverwritePolicy::Skip, OverwritePolicy::Replace] {
                    let selected = app.converter.overwrite_policy == policy;
                    if theme::mode_chip(ui, policy.label(), selected)
                        .on_hover_text(policy.description())
                        .clicked()
                    {
                        app.converter.overwrite_policy = policy;
                    }
                }
                ui.label(
                    RichText::new("SKIP KEEPS THE EXISTING FILE")
                        .font(theme::mono(7.8))
                        .color(theme::BONE_700),
                );
            });
        });

        ui.add_space(26.0);

        // Right column: the per-format encoder defaults.
        ui.allocate_ui_with_layout(Vec2::new(300.0, 0.0), Layout::top_down(Align::Min), |ui| {
            theme::micro(ui, "FORMAT-SPECIFIC DEFAULTS");
            ui.add_space(6.0);
            ui.spacing_mut().interact_size.y = 24.0;
            egui::Grid::new("settings_format_defaults")
                .num_columns(2)
                .spacing([18.0, 4.0])
                .show(ui, |ui| {
                    row_label(ui, "MP3 MODE");
                    ui.horizontal(|ui| {
                        for mode in [
                            Mp3BitrateMode::Constant,
                            Mp3BitrateMode::Variable,
                            Mp3BitrateMode::Average,
                        ] {
                            let selected = app.format_options.mp3_mode == mode;
                            if theme::mode_chip(ui, mode.label(), selected)
                                .on_hover_text(mode.description())
                                .clicked()
                            {
                                app.format_options.mp3_mode = mode;
                            }
                        }
                    });
                    ui.end_row();

                    row_label(ui, "MP3 BITRATE");
                    ui.add(
                        egui::DragValue::new(&mut app.format_options.mp3_bitrate)
                            .suffix(" kbps")
                            .range(32..=320),
                    );
                    ui.end_row();

                    row_label(ui, "MP3 VBR QUALITY");
                    ui.add(
                        egui::DragValue::new(&mut app.format_options.mp3_vbr_quality)
                            .prefix("V")
                            .range(0..=9),
                    );
                    ui.end_row();

                    row_label(ui, "FLAC COMPRESSION");
                    ui.add(
                        egui::DragValue::new(&mut app.format_options.flac_compression).range(0..=8),
                    );
                    ui.end_row();

                    row_label(ui, "OGG QUALITY");
                    ui.add(
                        egui::DragValue::new(&mut app.format_options.ogg_quality)
                            .speed(0.5)
                            .range(0.0..=10.0),
                    );
                    ui.end_row();

                    row_label(ui, "AAC BITRATE");
                    ui.add(
                        egui::DragValue::new(&mut app.format_options.aac_bitrate)
                            .suffix(" kbps")
                            .range(32..=512),
                    );
                    ui.end_row();

                    row_label(ui, "OPUS BITRATE");
                    ui.add(
                        egui::DragValue::new(&mut app.format_options.opus_bitrate)
                            .suffix(" kbps")
                            .range(6..=510),
                    );
                    ui.end_row();
                });
        });
    });

    ui.add_space(12.0);
    theme::hairline(ui);
    ui.add_space(10.0);
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 34.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            if theme::button(ui, "CLOSE", theme::ButtonKind::Secondary, true).clicked() {
                app.show_settings = false;
            }
            ui.label(
                RichText::new("CHANGES ARE SAVED AUTOMATICALLY")
                    .font(theme::mono(7.8))
                    .color(theme::BONE_700),
            );
        },
    );
}

/// Which picker a path row opens.
enum PathKind {
    Folder,
    Executable,
}

/// A labelled path field with its browse button, wired to the right picker.
fn path_row(ui: &mut Ui, app: &mut MusicConverterApp, label: &str, kind: PathKind) {
    theme::micro(ui, label);
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        let field_w = (ui.available_width() - 92.0).max(180.0);
        let mut text = match kind {
            PathKind::Folder => app.output_dir.to_string_lossy().to_string(),
            PathKind::Executable => app.converter.ffmpeg_path.to_string_lossy().to_string(),
        };
        if theme::mono_edit(ui, &mut text, field_w).changed() {
            match kind {
                PathKind::Folder => app.output_dir = PathBuf::from(text),
                PathKind::Executable => app.converter.ffmpeg_path = PathBuf::from(text),
            }
        }

        if theme::small(ui, "BROWSE").clicked() {
            match kind {
                PathKind::Folder => {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        app.output_dir = path;
                    }
                }
                PathKind::Executable => {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Executable", &["exe"])
                        .pick_file()
                    {
                        app.converter.ffmpeg_path = path;
                    }
                }
            }
        }
    });
}

fn row_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::mono(9.0))
            .color(theme::BONE_500),
    );
}
