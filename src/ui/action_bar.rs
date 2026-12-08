// Persistent bottom action bar: overall progress and the three run controls.

use super::*;
use crate::theme;
use crate::{MusicConverterApp, CLEAR_ALL_LABEL};
use eframe::egui;
use egui::{Align, Layout, RichText, Stroke, Ui};

pub fn show(ui: &mut Ui, app: &mut MusicConverterApp) {
    let rect = ui.max_rect();
    let stats = queue_stats(app);

    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
        ui.vertical(|ui| {
            theme::micro(ui, "ARCHIVE PROGRESS");
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                let color = if stats.active > 0 {
                    theme::SODIUM
                } else if stats.is_complete() {
                    theme::VERDIGRIS
                } else {
                    theme::BONE_500
                };
                theme::segmented_bar(ui, 220.0, stats.progress, color);
                ui.label(
                    RichText::new(format!(
                        "{:02} / {:02}  ·  {:>3.0}%",
                        stats.finished(),
                        stats.total,
                        stats.progress * 100.0
                    ))
                    .font(theme::mono(9.0))
                    .color(theme::BONE_500),
                );
            });
        });

        ui.add_space(24.0);

        ui.vertical(|ui| {
            theme::micro(ui, "STATE");
            ui.add_space(3.0);
            let (text, color) = if stats.active > 0 {
                (
                    format!("CONVERTING / {:02} WORKERS", stats.active),
                    theme::SODIUM,
                )
            } else if stats.total == 0 {
                ("NO SIGNAL / ADD AUDIO".to_owned(), theme::BONE_500)
            } else if stats.is_complete() {
                if stats.failed > 0 {
                    (
                        format!(
                            "ARCHIVE COMPLETE / {:02} FAILED / {:02} SKIPPED",
                            stats.failed, stats.skipped
                        ),
                        theme::BLOOD,
                    )
                } else if stats.skipped > 0 {
                    (
                        format!("ARCHIVE COMPLETE / {:02} SKIPPED", stats.skipped),
                        theme::YELLOW,
                    )
                } else {
                    ("ARCHIVE COMPLETE".to_owned(), theme::VERDIGRIS)
                }
            } else {
                (
                    format!("READY / {:02} FILES STAGED", stats.total),
                    theme::BONE_100,
                )
            };
            ui.label(RichText::new(text).font(theme::mono(10.0)).color(color));
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let can_start = !app.input_files.is_empty() && stats.active == 0 && app.ffmpeg_ready;
            if theme::button(
                ui,
                "START CONVERSION",
                theme::ButtonKind::Primary,
                can_start,
            )
            .clicked()
            {
                app.start_conversion();
            }

            if stats.active > 0
                && theme::button(ui, "CANCEL ALL", theme::ButtonKind::Danger, true).clicked()
            {
                app.cancel_all();
            }

            if app.queue_is_finished()
                && theme::button(ui, CLEAR_ALL_LABEL, theme::ButtonKind::Secondary, true).clicked()
            {
                app.request_clear_queue();
            }
        });
    });

    ui.painter().hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0_f32, theme::bone(24)),
    );
}
