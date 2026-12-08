// Slim Observer OS menu strip: File / Edit / Convert / Help on the left,
// system status on the right.

use super::*;
use crate::theme;
use crate::CLEAR_ALL_LABEL;
use eframe::egui;
use egui::{Align, Layout, RichText, Stroke, Ui};

pub fn show(ui: &mut Ui, app: &mut MusicConverterApp) {
    let rect = ui.max_rect();

    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
        ui.add_space(2.0);

        menu(ui, "FILE", |ui| {
            if ui.button("Add Files...").clicked() {
                if let Some(paths) = rfd::FileDialog::new()
                    .add_filter("Audio Files", crate::AUDIO_DIALOG_FILTER)
                    .pick_files()
                {
                    app.add_files(paths);
                }
                ui.close();
            }

            if ui.button("Add Folder...").clicked() {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    app.add_files(vec![path]);
                }
                ui.close();
            }

            ui.separator();

            if ui.button("Clear List").clicked() {
                app.input_files.clear();
                app.log("Cleared file list");
                ui.close();
            }

            ui.separator();

            if ui.button("Exit").clicked() {
                std::process::exit(0);
            }
        });

        menu(ui, "EDIT", |ui| {
            if ui.button("Settings").clicked() {
                app.show_settings = true;
                ui.close();
            }

            if ui.button("Naming Template").clicked() {
                app.open_naming_editor();
                ui.close();
            }
        });

        menu(ui, "CONVERT", |ui| {
            let can_convert = !app.input_files.is_empty()
                && *app
                    .active_conversions
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    == 0
                && app.ffmpeg_ready;
            ui.add_enabled_ui(can_convert, |ui| {
                if ui.button("Start Conversion").clicked() {
                    app.start_conversion();
                    ui.close();
                }
            });

            let has_active = *app
                .active_conversions
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                > 0;
            ui.add_enabled_ui(has_active, |ui| {
                if ui.button("Cancel All").clicked() {
                    app.cancel_all();
                    ui.close();
                }
            });

            ui.separator();
            ui.add_enabled_ui(app.queue_is_finished(), |ui| {
                if ui.button(CLEAR_ALL_LABEL).clicked() {
                    app.request_clear_queue();
                    ui.close();
                }
            });
        });

        menu(ui, "HELP", |ui| {
            if ui.button("About").clicked() {
                app.show_about = true;
                ui.close();
            }
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(chrono::Local::now().format("%H:%M:%S").to_string())
                    .font(theme::mono(9.0))
                    .color(theme::BONE_500),
            );
            ui.add_space(10.0);

            let stats = queue_stats(app);
            let (label, dot, fg) = if stats.active > 0 {
                (
                    format!("CONVERTING {:02}", stats.active),
                    theme::SODIUM,
                    theme::SODIUM,
                )
            } else if stats.total > 0 && stats.is_complete() {
                (
                    "ARCHIVE COMPLETE".to_owned(),
                    theme::VERDIGRIS,
                    theme::VERDIGRIS,
                )
            } else if stats.total > 0 {
                (
                    format!("READY / {:02} FILES", stats.total),
                    theme::VERDIGRIS,
                    theme::BONE_300,
                )
            } else {
                ("NO SIGNAL".to_owned(), theme::BONE_700, theme::BONE_500)
            };

            let dot = if stats.active > 0 {
                let pulse = ((ui.input(|i| i.time) * 4.0).sin() * 0.5 + 0.5) as f32;
                theme::alpha(theme::SODIUM, (130.0 + 125.0 * pulse) as u8)
            } else {
                dot
            };
            theme::status_pill(ui, &label, dot, fg);

            ui.add_space(20.0);
            ui.label(
                RichText::new("OBSERVER OS / AUDIO")
                    .font(theme::mono(8.0))
                    .color(theme::BONE_700),
            );
        });
    });

    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0_f32, theme::bone(24)),
    );
}

fn menu(ui: &mut Ui, label: &str, add_contents: impl FnOnce(&mut Ui)) {
    ui.menu_button(
        RichText::new(label)
            .font(theme::mono(9.5))
            .color(theme::BONE_300),
        add_contents,
    );
}
