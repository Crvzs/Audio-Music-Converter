// Observer OS central column: observation deck, output controls, queue and log.

use super::*;
use crate::converter::{ConversionStatus, ConversionTask, Mp3BitrateMode};
use crate::theme;
use crate::{AudioFormat, MusicConverterApp};
use eframe::egui;
use egui::{
    Align, Align2, Color32, CornerRadius, Layout, Margin, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};
use std::path::{Path, PathBuf};

pub fn show(ui: &mut Ui, app: &mut MusicConverterApp) {
    let tasks = app
        .conversions
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let stats = queue_stats(app);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(14.0);

            if !app.ffmpeg_ready {
                ffmpeg_warning(ui, app);
                ui.add_space(14.0);
            }

            let hero_rect = hero(ui, app, &stats);
            scroll_if_requested(ui, app, 0, hero_rect);

            ui.add_space(8.0);
            theme::ticker(ui, 26.0);
            theme::rainbow_rule(ui);
            ui.add_space(16.0);

            let output_rect = output_section(ui, app);
            scroll_if_requested(ui, app, 1, output_rect);
            ui.add_space(30.0);

            let queue_rect = queue_section(ui, app, &tasks, &stats);
            scroll_if_requested(ui, app, 2, queue_rect);
            ui.add_space(30.0);

            let log_rect = log_section(ui, app);
            scroll_if_requested(ui, app, 3, log_rect);
            ui.add_space(26.0);

            ui.horizontal(|ui| {
                theme::micro(ui, "END OF ARCHIVE");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    theme::micro(ui, "LOCAL ONLY / NO TELEMETRY");
                });
            });
            ui.add_space(22.0);

            let footer_rect = super::footer::show(ui, app);
            scroll_if_requested(ui, app, 4, footer_rect);
            ui.add_space(18.0);
        });

    app.nav_request = None;
}

fn scroll_if_requested(ui: &mut Ui, app: &mut MusicConverterApp, target: u8, rect: Rect) {
    if app.nav_request == Some(target) {
        ui.scroll_to_rect(rect.expand2(Vec2::new(0.0, 12.0)), Some(Align::TOP));
    }
}

/// A strip explaining that nothing can convert until FFmpeg is found.
fn ffmpeg_warning(ui: &mut Ui, app: &mut MusicConverterApp) {
    egui::Frame::new()
        .fill(theme::alpha(theme::SODIUM, 14))
        .stroke(Stroke::new(1.0_f32, theme::alpha(theme::SODIUM, 120)))
        .corner_radius(CornerRadius::same(0))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.0, theme::SODIUM);
                ui.label(
                    RichText::new("FFMPEG NOT FOUND / CONVERSION DISABLED")
                        .font(theme::mono(9.0))
                        .color(theme::SODIUM),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::small(ui, "OPEN SETTINGS").clicked() {
                        app.show_settings = true;
                    }
                });
            });

            ui.add_space(3.0);
            // The configured path can be long; elide it rather than letting the
            // strip grow a horizontal scrollbar.
            let path = app.converter.ffmpeg_path.display().to_string();
            ui.add(
                egui::Label::new(
                    RichText::new(format!(
                        "Looked for {}. Install FFmpeg on PATH or point Settings at ffmpeg.exe.",
                        theme::elide(&path, 96)
                    ))
                    .font(theme::ui_font(11.5))
                    .color(theme::BONE_300),
                )
                .wrap(),
            );
        });
}

// ---------------------------------------------------------------------------
// 01 — Observation deck
// ---------------------------------------------------------------------------

fn hero(ui: &mut Ui, app: &mut MusicConverterApp, stats: &QueueStats) -> Rect {
    let top = ui.cursor().min;
    let width = ui.available_width();
    let gap = 20.0;
    let right_w = (width * 0.38).clamp(300.0, 420.0);
    let left_w = (width - right_w - gap).max(320.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(Vec2::new(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.label(
                RichText::new("OBSERVATION DECK / SESSION 001")
                    .font(theme::mono(9.0))
                    .color(theme::SODIUM),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("Signal in.")
                    .font(theme::display(36.0))
                    .color(theme::BONE_100),
            );
            ui.label(
                RichText::new("Archive out.")
                    .font(theme::display(36.0))
                    .color(theme::SODIUM),
            );
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "Batch-convert a folder of audio. One signal path, every take archived.",
                    )
                    .font(theme::ui_font(12.5))
                    .color(theme::BONE_500),
                )
                .wrap(),
            );

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                theme::stat_cell(
                    ui,
                    "INPUTS",
                    &format!("{:02}", stats.total),
                    theme::BONE_100,
                );
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);
                theme::stat_cell(
                    ui,
                    "FORMAT",
                    &format!("{}", app.selected_format),
                    theme::BONE_100,
                );
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);
                theme::stat_cell(
                    ui,
                    "PARALLEL",
                    &format!("{:02}", app.converter.max_parallel),
                    theme::BONE_100,
                );
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);
                let (state, color) = if stats.active > 0 {
                    ("LIVE", theme::SODIUM)
                } else if stats.is_complete() {
                    ("DONE", theme::VERDIGRIS)
                } else if stats.total > 0 {
                    ("READY", theme::BONE_100)
                } else {
                    ("IDLE", theme::BONE_500)
                };
                theme::stat_cell(ui, "STATE", state, color);
            });

            ui.add_space(12.0);
            ui.label(
                RichText::new("DRAG & DROP AUDIO ANYWHERE  ·  FFMPEG / LOCAL ONLY")
                    .font(theme::mono(8.5))
                    .color(theme::BONE_700),
            );
        });

        ui.add_space(gap);

        ui.allocate_ui_with_layout(
            Vec2::new(right_w, 0.0),
            Layout::top_down(Align::Min),
            |ui| deck_card(ui, stats),
        );
    });

    let bottom = ui.cursor().min.y;
    Rect::from_min_size(top, Vec2::new(width, (bottom - top.y).max(0.0)))
}

fn deck_card(ui: &mut Ui, stats: &QueueStats) {
    let response = theme::card_frame()
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;

            ui.horizontal(|ui| {
                let pulse = ((ui.input(|i| i.time) * 3.0).sin() * 0.5 + 0.5) as f32;
                let dot = if stats.active > 0 {
                    theme::alpha(theme::SODIUM, (120.0 + 130.0 * pulse) as u8)
                } else {
                    theme::VERDIGRIS
                };
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.0, dot);
                ui.label(
                    RichText::new(if stats.active > 0 { "LIVE" } else { "STANDBY" })
                        .font(theme::mono(8.5))
                        .color(if stats.active > 0 {
                            theme::SODIUM
                        } else {
                            theme::VERDIGRIS
                        }),
                );
                ui.label(
                    RichText::new("OBSERVATION DECK")
                        .font(theme::mono(8.5))
                        .color(theme::BONE_300),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new("SYS.001")
                            .font(theme::mono(8.0))
                            .color(theme::BONE_700),
                    );
                });
            });

            ui.add_space(5.0);
            theme::hairline(ui);
            ui.add_space(5.0);

            theme::kv_row(
                ui,
                "SIGNAL",
                &format!("{:02} FILES", stats.total),
                theme::BONE_100,
            );
            theme::kv_row(
                ui,
                "ACTIVE",
                &format!("{:02}", stats.active),
                if stats.active > 0 {
                    theme::SODIUM
                } else {
                    theme::BONE_500
                },
            );
            theme::kv_row(
                ui,
                "ARCHIVED",
                &format!("{:02}", stats.completed),
                theme::VERDIGRIS,
            );
            theme::kv_row(
                ui,
                "FAILED",
                &format!("{:02}", stats.failed),
                if stats.failed > 0 {
                    theme::BLOOD
                } else {
                    theme::BONE_500
                },
            );

            ui.add_space(4.0);
            equalizer(ui, stats.active > 0);
            ui.add_space(2.0);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("SIGNAL PATH / 48 KHZ")
                        .font(theme::mono(7.5))
                        .color(theme::BONE_700),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (text, color) = if stats.speed > 0.0 {
                        (format!("{:.1}x", stats.speed), theme::SODIUM)
                    } else if stats.active > 0 {
                        ("LIVE".to_owned(), theme::SODIUM)
                    } else {
                        ("STANDBY".to_owned(), theme::BONE_700)
                    };
                    ui.label(RichText::new(text).font(theme::mono(7.5)).color(color));
                });
            });
        })
        .response;

    theme::scanlines(ui.painter(), response.rect, 3);
    let count = (response.rect.width() * response.rect.height() / 2800.0) as usize;
    theme::grain(ui.painter(), response.rect, 17, count);
}

fn equalizer(ui: &mut Ui, live: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
    let bars = 28usize;
    let gap = 3.0;
    let bar_w = ((rect.width() - gap * (bars - 1) as f32) / bars as f32).max(1.0);
    let time = ui.input(|i| i.time) as f32;

    for index in 0..bars {
        let level = if live {
            ((time * 3.1 + index as f32 * 0.55).sin().abs() * 0.65
                + (time * 1.7 + index as f32 * 1.3).sin().abs() * 0.35)
                .clamp(0.0, 1.0)
        } else {
            (((index * 37) % 13) as f32 / 13.0) * 0.35
        };
        let height = 3.0 + level * 27.0;
        let x = rect.left() + index as f32 * (bar_w + gap);
        let color = if live {
            if index % 3 == 0 {
                theme::SODIUM
            } else {
                theme::VERDIGRIS
            }
        } else {
            theme::bone(30)
        };
        ui.painter().rect_filled(
            Rect::from_min_max(
                Pos2::new(x, rect.bottom() - height),
                Pos2::new(x + bar_w, rect.bottom()),
            ),
            CornerRadius::same(0),
            color,
        );
    }

    ui.painter().hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0_f32, theme::bone(20)),
    );
}

// ---------------------------------------------------------------------------
// 02 — Output
// ---------------------------------------------------------------------------

fn output_section(ui: &mut Ui, app: &mut MusicConverterApp) -> Rect {
    let header = theme::section_header(ui, "02", "Output", "ENCODER / NAMING");
    ui.add_space(12.0);

    theme::card_frame().show(ui, |ui| {
        let gap = 26.0;
        let total = ui.available_width();
        let left_w = (total * 0.62).max(360.0).min(total - 300.0);
        let right_w = (total - left_w - gap).max(240.0);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    format_picker(ui, app);
                },
            );

            ui.add_space(gap);

            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    theme::micro(ui, "OUTPUT DIRECTORY");
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        let field_w = (ui.available_width() - 152.0).max(120.0);
                        let mut output = app.output_dir.to_string_lossy().to_string();
                        if theme::mono_edit(ui, &mut output, field_w).changed() {
                            app.output_dir = PathBuf::from(output);
                        }
                        if theme::small(ui, "BROWSE").clicked() {
                            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                app.output_dir = path;
                            }
                        }
                        if theme::small(ui, "OPEN").clicked() {
                            app.open_output_folder();
                        }
                    });

                    ui.add_space(12.0);
                    theme::micro(ui, "NAMING TEMPLATE");
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        let field_w = (ui.available_width() - 62.0).max(120.0);
                        let max_chars = ((field_w - 18.0) / 5.8).max(8.0) as usize;
                        let preview = theme::elide(&app.naming_template.raw, max_chars);
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(field_w, 30.0), Sense::hover());
                        ui.painter().rect(
                            rect,
                            CornerRadius::same(0),
                            theme::INK_950,
                            Stroke::new(1.0_f32, theme::bone(15)),
                            StrokeKind::Inside,
                        );
                        {
                            let painter = ui
                                .painter()
                                .with_clip_rect(rect.shrink2(Vec2::new(8.0, 0.0)));
                            painter.text(
                                Pos2::new(rect.left() + 10.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                preview,
                                theme::mono(9.5),
                                theme::BONE_500,
                            );
                        }
                        if theme::small(ui, "EDIT").clicked() {
                            app.open_naming_editor();
                        }
                    });
                },
            );
        });
    });

    header
}

fn format_picker(ui: &mut Ui, app: &mut MusicConverterApp) {
    theme::micro(ui, "FORMAT");
    ui.add_space(4.0);

    // Seven chips share the row at every rail width, so the picker never wraps
    // onto a second line when the user drags the sidebar wider.
    let count = AudioFormat::all().len() as f32;
    let gap = ui.spacing().item_spacing.x;
    let chip_w = ((ui.available_width() - gap * (count - 1.0)) / count).clamp(54.0, 92.0);
    ui.horizontal(|ui| {
        for format in AudioFormat::all() {
            let label = format!("{:?}", format).to_uppercase();
            let selected = app.selected_format == format;
            if theme::format_chip(ui, &label, format.extension(), selected, chip_w).clicked() {
                app.selected_format = format;
            }
        }
    });

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        theme::micro(ui, "ENCODER");
        match app.selected_format {
            AudioFormat::Mp3 => {
                // CBR / VBR / ABR, then the value that mode actually uses:
                // a bitrate for CBR and ABR, a LAME quality level for VBR.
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

                match app.format_options.mp3_mode {
                    Mp3BitrateMode::Variable => {
                        ui.add(
                            egui::DragValue::new(&mut app.format_options.mp3_vbr_quality)
                                .prefix("V")
                                .range(0..=9),
                        );
                        ui.label(
                            RichText::new("LAME V0 — V9")
                                .font(theme::mono(8.0))
                                .color(theme::BONE_700),
                        );
                    }
                    _ => {
                        ui.add(
                            egui::DragValue::new(&mut app.format_options.mp3_bitrate)
                                .suffix(" kbps")
                                .range(32..=320),
                        );
                        ui.label(
                            RichText::new(
                                if app.format_options.mp3_mode == Mp3BitrateMode::Average {
                                    "AVERAGE BITRATE"
                                } else {
                                    "FIXED BITRATE"
                                },
                            )
                            .font(theme::mono(8.0))
                            .color(theme::BONE_700),
                        );
                    }
                }
            }
            AudioFormat::Flac => {
                ui.add(egui::DragValue::new(&mut app.format_options.flac_compression).range(0..=8));
                ui.label(
                    RichText::new("FFMPEG / FLAC / LEVEL")
                        .font(theme::mono(8.0))
                        .color(theme::BONE_700),
                );
            }
            AudioFormat::Wav => {
                ui.label(
                    RichText::new("PCM_S16LE")
                        .font(theme::mono(9.5))
                        .color(theme::BONE_300),
                );
                ui.label(
                    RichText::new("FFMPEG / UNCOMPRESSED")
                        .font(theme::mono(8.0))
                        .color(theme::BONE_700),
                );
            }
            AudioFormat::Ogg => {
                ui.add(
                    egui::DragValue::new(&mut app.format_options.ogg_quality)
                        .speed(0.5)
                        .range(0.0..=10.0),
                );
                ui.label(
                    RichText::new("FFMPEG / LIBVORBIS")
                        .font(theme::mono(8.0))
                        .color(theme::BONE_700),
                );
            }
            AudioFormat::Aac => {
                ui.add(
                    egui::DragValue::new(&mut app.format_options.aac_bitrate)
                        .suffix(" kbps")
                        .range(32..=512),
                );
                ui.label(
                    RichText::new("FFMPEG / AAC")
                        .font(theme::mono(8.0))
                        .color(theme::BONE_700),
                );
            }
            AudioFormat::Opus => {
                ui.add(
                    egui::DragValue::new(&mut app.format_options.opus_bitrate)
                        .suffix(" kbps")
                        .range(6..=510),
                );
                ui.label(
                    RichText::new("FFMPEG / LIBOPUS")
                        .font(theme::mono(8.0))
                        .color(theme::BONE_700),
                );
            }
            AudioFormat::Alac => {
                ui.label(
                    RichText::new("ALAC")
                        .font(theme::mono(9.5))
                        .color(theme::BONE_300),
                );
                ui.label(
                    RichText::new("FFMPEG / APPLE LOSSLESS")
                        .font(theme::mono(8.0))
                        .color(theme::BONE_700),
                );
            }
        }
    });
}

// ---------------------------------------------------------------------------
// 03 — Queue
// ---------------------------------------------------------------------------

fn queue_section(
    ui: &mut Ui,
    app: &mut MusicConverterApp,
    tasks: &[ConversionTask],
    stats: &QueueStats,
) -> Rect {
    let meta = format!("{:02} FILES / {:02} ACTIVE", stats.total, stats.active);
    let header = theme::section_header(ui, "03", "Queue", &meta);
    ui.add_space(10.0);

    if tasks.is_empty() && app.input_files.is_empty() {
        empty_state(ui, app);
    } else {
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
        table_header(ui.painter(), rect);

        if tasks.is_empty() {
            for (index, path) in app.input_files.iter().enumerate() {
                input_row(ui, index, path);
            }
        } else {
            for (index, task) in tasks.iter().enumerate() {
                task_row(ui, index, task);
            }
        }
    }

    header
}

fn table_header(painter: &egui::Painter, rect: Rect) {
    let cols = columns(rect);
    let y = rect.center().y;
    let labels = [
        (cols.idx_x, "#"),
        (cols.input_x, "INPUT"),
        (cols.output_x, "OUTPUT"),
        (cols.bar_x, "PROGRESS"),
        (cols.pct_x, "%"),
        (cols.status_x, "STATUS"),
        (cols.speed_x, "SPEED"),
    ];
    for (x, label) in labels {
        painter.text(
            Pos2::new(x, y),
            Align2::LEFT_CENTER,
            label,
            theme::mono(7.8),
            theme::BONE_700,
        );
    }
    painter.hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0_f32, theme::bone(15)),
    );
}

fn input_row(ui: &mut Ui, index: usize, path: &Path) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::hover());
    paint_row_background(ui.painter(), rect, index, false);
    let cols = columns(rect);
    let y = rect.center().y;

    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    ui.painter().text(
        Pos2::new(cols.idx_x, y),
        Align2::LEFT_CENTER,
        format!("{:02}", index + 1),
        theme::mono(9.0),
        theme::BONE_500,
    );
    ui.painter().text(
        Pos2::new(cols.input_x, y),
        Align2::LEFT_CENTER,
        theme::elide(&name, (cols.name_w / 6.2) as usize),
        theme::mono(10.0),
        theme::BONE_100,
    );
    ui.painter().text(
        Pos2::new(cols.output_x, y),
        Align2::LEFT_CENTER,
        "(on start)",
        theme::mono(9.5),
        theme::BONE_700,
    );
    theme::paint_segmented(
        ui.painter(),
        Rect::from_min_size(Pos2::new(cols.bar_x, y - 5.0), Vec2::new(cols.bar_w, 10.0)),
        0.0,
        theme::BONE_700,
    );
    ui.painter().text(
        Pos2::new(cols.pct_x, y),
        Align2::LEFT_CENTER,
        "—",
        theme::mono(9.0),
        theme::BONE_700,
    );
    theme::paint_tag(
        ui.painter(),
        Rect::from_min_size(
            Pos2::new(cols.status_x, y - 10.0),
            Vec2::new(cols.status_w, 20.0),
        ),
        "PENDING",
        theme::BONE_500,
        theme::INK_800,
        theme::bone(15),
    );
    ui.painter().text(
        Pos2::new(cols.speed_x, y),
        Align2::LEFT_CENTER,
        "—",
        theme::mono(9.5),
        theme::BONE_700,
    );

    response.on_hover_text(path.display().to_string());
}

fn task_row(ui: &mut Ui, index: usize, task: &ConversionTask) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::hover());
    let running = matches!(task.status, ConversionStatus::Running);
    paint_row_background(ui.painter(), rect, index, running);
    let cols = columns(rect);
    let y = rect.center().y;

    let input_name = task
        .input_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let output_name = task
        .output_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let percent = match &task.status {
        ConversionStatus::Completed | ConversionStatus::Failed(_) | ConversionStatus::Cancelled => {
            100.0
        }
        _ => task.progress.percent.clamp(0.0, 100.0),
    };
    let (tag, fg, bg, border, bar) = status_visual(&task.status);

    ui.painter().text(
        Pos2::new(cols.idx_x, y),
        Align2::LEFT_CENTER,
        format!("{:02}", index + 1),
        theme::mono(9.0),
        theme::BONE_500,
    );
    ui.painter().text(
        Pos2::new(cols.input_x, y),
        Align2::LEFT_CENTER,
        theme::elide(&input_name, (cols.name_w / 6.2) as usize),
        theme::mono(10.0),
        theme::BONE_100,
    );
    ui.painter().text(
        Pos2::new(cols.output_x, y),
        Align2::LEFT_CENTER,
        theme::elide(&output_name, (cols.name_w / 6.0) as usize),
        theme::mono(9.5),
        theme::BONE_500,
    );
    theme::paint_segmented(
        ui.painter(),
        Rect::from_min_size(Pos2::new(cols.bar_x, y - 5.0), Vec2::new(cols.bar_w, 10.0)),
        percent / 100.0,
        bar,
    );
    ui.painter().text(
        Pos2::new(cols.pct_x, y),
        Align2::LEFT_CENTER,
        if matches!(task.status, ConversionStatus::Pending) {
            "—".to_owned()
        } else {
            format!("{:>3.0}%", percent)
        },
        theme::mono(9.0),
        theme::BONE_500,
    );
    theme::paint_tag(
        ui.painter(),
        Rect::from_min_size(
            Pos2::new(cols.status_x, y - 10.0),
            Vec2::new(cols.status_w, 20.0),
        ),
        tag,
        fg,
        bg,
        border,
    );
    ui.painter().text(
        Pos2::new(cols.speed_x, y),
        Align2::LEFT_CENTER,
        if running && task.progress.speed > 0.0 {
            format!("{:.1}x", task.progress.speed)
        } else {
            "—".to_owned()
        },
        theme::mono(9.5),
        theme::BONE_500,
    );

    let mut tooltip = format!(
        "{}\n→ {}",
        task.input_path.display(),
        task.output_path.display()
    );
    if let ConversionStatus::Failed(reason) = &task.status {
        tooltip.push_str(&format!("\n\nFAILED: {reason}"));
    }
    response.on_hover_text(tooltip);
}

fn paint_row_background(painter: &egui::Painter, rect: Rect, index: usize, running: bool) {
    let fill = if index % 2 == 0 {
        theme::INK_950
    } else {
        theme::INK_900
    };
    painter.rect_filled(rect, CornerRadius::same(0), fill);
    if running {
        painter.rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(2.0, rect.height())),
            CornerRadius::same(0),
            theme::SODIUM,
        );
    }
    painter.hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0_f32, theme::bone(12)),
    );
}

fn status_visual(status: &ConversionStatus) -> (&'static str, Color32, Color32, Color32, Color32) {
    match status {
        ConversionStatus::Pending => (
            "PENDING",
            theme::BONE_500,
            theme::INK_800,
            theme::bone(15),
            theme::BONE_700,
        ),
        ConversionStatus::Running => (
            "RUNNING",
            theme::SODIUM,
            theme::alpha(theme::SODIUM, 26),
            theme::alpha(theme::SODIUM, 90),
            theme::SODIUM,
        ),
        ConversionStatus::Completed => (
            "DONE",
            theme::VERDIGRIS,
            theme::alpha(theme::VERDIGRIS, 26),
            theme::alpha(theme::VERDIGRIS, 90),
            theme::VERDIGRIS,
        ),
        ConversionStatus::Failed(_) => (
            "FAILED",
            theme::BLOOD,
            theme::alpha(theme::BLOOD, 26),
            theme::alpha(theme::BLOOD, 90),
            theme::BLOOD,
        ),
        ConversionStatus::Cancelled => (
            "CANCELLED",
            theme::BONE_500,
            theme::INK_800,
            theme::bone(30),
            theme::BONE_700,
        ),
        ConversionStatus::Skipped => (
            "SKIPPED",
            theme::YELLOW,
            theme::alpha(theme::YELLOW, 20),
            theme::alpha(theme::YELLOW, 80),
            theme::BONE_700,
        ),
    }
}

fn empty_state(ui: &mut Ui, app: &mut MusicConverterApp) {
    let response = egui::Frame::new()
        .fill(theme::INK_900)
        .inner_margin(Margin::same(24))
        .show(ui, |ui| {
            ui.set_min_height(150.0);
            ui.vertical_centered(|ui| {
                ui.add_space(14.0);
                ui.label(
                    RichText::new("NO SIGNAL")
                        .font(theme::display(30.0))
                        .color(theme::BONE_100),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Drop audio files here, or add them from the rail.")
                        .font(theme::ui_font(12.0))
                        .color(theme::BONE_500),
                );
                ui.add_space(14.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(300.0, 34.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        if theme::button(ui, "ADD FILES", theme::ButtonKind::Primary, true)
                            .clicked()
                        {
                            if let Some(paths) = rfd::FileDialog::new()
                                .add_filter("Audio Files", crate::AUDIO_DIALOG_FILTER)
                                .pick_files()
                            {
                                app.add_files(paths);
                            }
                        }
                        if theme::button(ui, "ADD FOLDER", theme::ButtonKind::Secondary, true)
                            .clicked()
                        {
                            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                app.add_files(vec![path]);
                            }
                        }
                    },
                );
            });
        })
        .response;

    theme::dashed_rect(
        ui.painter(),
        response.rect,
        Stroke::new(1.0_f32, theme::bone(40)),
        7.0,
        4.0,
    );
    theme::grain(
        ui.painter(),
        response.rect,
        29,
        (response.rect.width() * response.rect.height() / 3200.0) as usize,
    );
}

// ---------------------------------------------------------------------------
// 04 — Log
// ---------------------------------------------------------------------------

fn log_section(ui: &mut Ui, app: &mut MusicConverterApp) -> Rect {
    let header = theme::section_header(ui, "04", "Log", "SYSTEM / LOCAL");
    ui.add_space(12.0);
    super::log_panel(ui, app);
    ui.add_space(30.0);
    header
}

// ---------------------------------------------------------------------------
// Layout maths
// ---------------------------------------------------------------------------

struct Columns {
    idx_x: f32,
    input_x: f32,
    output_x: f32,
    bar_x: f32,
    pct_x: f32,
    status_x: f32,
    speed_x: f32,
    name_w: f32,
    bar_w: f32,
    status_w: f32,
}

fn columns(rect: Rect) -> Columns {
    let idx_w = 28.0;
    let status_w = 78.0;
    let pct_w = 36.0;
    let bar_w = (rect.width() * 0.17).clamp(100.0, 160.0);
    let fixed = 262.0 + bar_w;
    let name_w = ((rect.width() - fixed) / 2.0).max(60.0);

    let idx_x = rect.left() + 8.0;
    let input_x = idx_x + idx_w;
    let output_x = input_x + name_w + 12.0;
    let bar_x = output_x + name_w + 12.0;
    let pct_x = bar_x + bar_w + 8.0;
    let status_x = pct_x + pct_w + 12.0;
    let speed_x = status_x + status_w + 10.0;

    Columns {
        idx_x,
        input_x,
        output_x,
        bar_x,
        pct_x,
        status_x,
        speed_x,
        name_w,
        bar_w,
        status_w,
    }
}
