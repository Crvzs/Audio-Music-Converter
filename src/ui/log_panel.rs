// Terminal log card. Rendered inside section 04 of the central column.

use super::*;
use crate::theme;
use eframe::egui;
use egui::{Align, Layout, RichText, Sense, Stroke, Ui, Vec2};

pub fn show(ui: &mut Ui, app: &mut MusicConverterApp) {
    let response = egui::Frame::new()
        .fill(theme::INK_950)
        .stroke(Stroke::new(1.0_f32, theme::bone(30)))
        .corner_radius(egui::CornerRadius::same(0))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter()
                    .circle_filled(dot.center(), 2.5, theme::VERDIGRIS);
                ui.label(
                    RichText::new("SYSTEM LOG")
                        .font(theme::mono(8.5))
                        .color(theme::BONE_300),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::small(ui, "CLEAR").clicked() {
                        app.log_messages.clear();
                    }
                    if theme::small(ui, "SAVE").clicked() {
                        app.save_log();
                    }
                    ui.label(
                        RichText::new(format!("{:03} LINES", app.log_messages.len()))
                            .font(theme::mono(7.8))
                            .color(theme::BONE_700),
                    );
                });
            });

            ui.add_space(7.0);
            theme::hairline(ui);
            ui.add_space(6.0);

            let width = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(width, 150.0),
                Layout::top_down(Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if app.log_messages.is_empty() {
                                ui.label(
                                    RichText::new("> awaiting signal...")
                                        .font(theme::mono(9.8))
                                        .color(theme::BONE_700),
                                );
                            } else {
                                for message in &app.log_messages {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!("> {message}"))
                                                .font(theme::mono(9.8))
                                                .color(line_color(message)),
                                        )
                                        .wrap(),
                                    );
                                }
                            }
                        });
                },
            );
        })
        .response;

    theme::scanlines(ui.painter(), response.rect, 3);
}

fn line_color(message: &str) -> egui::Color32 {
    let lower = message.to_lowercase();
    if lower.contains("fail")
        || lower.contains("error")
        || lower.contains("could not")
        || lower.contains("cannot")
    {
        theme::BLOOD
    } else if lower.contains("completed") || lower.contains("cleared") {
        theme::VERDIGRIS
    } else if lower.contains("started") || lower.contains("cancelling") {
        theme::SODIUM
    } else {
        theme::BONE_300
    }
}
