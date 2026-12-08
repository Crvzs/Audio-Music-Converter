// Left rail: identity, numbered sections and archive tools.

use super::*;
use crate::theme;
use eframe::egui;
use egui::{Align2, Pos2, Rect, Response, RichText, Sense, Stroke, Ui, Vec2};

/// Height reserved at the bottom of the rail for the session readout.
const RAIL_SESSION_HEIGHT: f32 = 120.0;

pub fn show(ui: &mut Ui, app: &mut MusicConverterApp) {
    // The rail's *content* rect, i.e. inside its 16px side margins.
    let area = ui.available_rect_before_wrap();

    // Divider on the panel's outer right edge, not the content edge.
    let border_x = area.right() + theme::RAIL_SIDE_MARGIN as f32 - 0.5;
    ui.painter().vline(
        border_x,
        area.y_range(),
        Stroke::new(1.0_f32, theme::bone(24)),
    );

    let session_height = RAIL_SESSION_HEIGHT.min(area.height() * 0.6);
    let split = area.bottom() - session_height;
    let scroll_rect = Rect::from_min_max(area.min, Pos2::new(area.right(), split));
    let session_rect = Rect::from_min_max(Pos2::new(area.left(), split), area.max);

    // Sections and tools scroll when the window is shorter than they are, so a
    // 680px-tall window never has them collide with the pinned readout.
    ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_rect), |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                rail_content(ui, app);
            });
    });

    let stats = queue_stats(app);
    ui.scope_builder(egui::UiBuilder::new().max_rect(session_rect), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(2.0);
        theme::rainbow_rule(ui);
        ui.add_space(4.0);
        theme::micro(ui, "SESSION");
        ui.add_space(2.0);
        theme::kv_row(ui, "FILES", &format!("{:02}", stats.total), theme::BONE_100);
        theme::kv_row(
            ui,
            "FORMAT",
            &format!("{}", app.selected_format),
            theme::BONE_100,
        );
        theme::kv_row(
            ui,
            "WORKERS",
            &format!("{:02}", app.converter.max_parallel),
            theme::BONE_100,
        );
        theme::kv_row(
            ui,
            "STATE",
            if stats.active > 0 {
                "LIVE"
            } else if stats.total == 0 {
                "IDLE"
            } else if stats.is_complete() {
                "DONE"
            } else {
                "READY"
            },
            if stats.active > 0 {
                theme::SODIUM
            } else if stats.is_complete() {
                theme::VERDIGRIS
            } else {
                theme::BONE_500
            },
        );
        ui.add_space(2.0);
        ui.label(
            RichText::new("CRVZS / OBSERVER OS")
                .font(theme::mono(7.2))
                .color(theme::BONE_700),
        );
    });
}

fn rail_content(ui: &mut Ui, app: &mut MusicConverterApp) {
    // Tight rows: the rail's own hairlines already separate the tools, and the
    // compact pitch keeps everything visible at the 680px minimum height.
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.add_space(18.0);

    // Monogram + wordmark. The logo tile is drawn by the theme so the window
    // icon and the rail mark stay the same design.
    ui.horizontal(|ui| {
        theme::logo(ui, 36.0);

        ui.add_space(2.0);
        ui.vertical(|ui| {
            // The rail is resizable, so the wordmark is elided rather than
            // allowed to push past the edge at the narrow end of the range.
            let room = ui.available_width() - 4.0;
            let max_chars = ((room / 9.0).max(4.0)) as usize;
            ui.label(
                RichText::new(theme::elide("MusicConverter", max_chars))
                    .font(theme::display(19.0))
                    .color(theme::BONE_100),
            );
            ui.label(
                RichText::new("OBSERVER OS / AUDIO")
                    .font(theme::mono(7.8))
                    .color(theme::SODIUM),
            );
        });
    });

    ui.add_space(16.0);
    theme::hairline(ui);
    ui.add_space(12.0);

    theme::micro(ui, "SECTIONS");
    ui.add_space(4.0);
    nav_item(ui, app, "01", "Overview", "DECK", 0);
    nav_item(ui, app, "02", "Output", "PATH", 1);
    nav_item(ui, app, "03", "Queue", "FILES", 2);
    nav_item(ui, app, "04", "Log", "SYS", 3);

    ui.add_space(16.0);
    theme::hairline(ui);
    ui.add_space(12.0);

    theme::micro(ui, "ARCHIVE TOOLS");
    ui.add_space(4.0);

    if tool(ui, "+  Add signal", true).clicked() {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("Audio Files", crate::AUDIO_DIALOG_FILTER)
            .pick_files()
        {
            app.add_files(paths);
        }
    }
    if tool(ui, "+  Add folder", true).clicked() {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            app.add_files(vec![path]);
        }
    }
    if tool(ui, "Settings", true).clicked() {
        app.show_settings = true;
    }

    ui.add_space(18.0);
}

fn nav_item(
    ui: &mut Ui,
    app: &mut MusicConverterApp,
    number: &str,
    title: &str,
    meta: &str,
    target: u8,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
    let active = app.nav_section == target;
    let hovered = response.hovered();

    if active {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(0), theme::INK_800);
        ui.painter().rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(2.0, rect.height())),
            egui::CornerRadius::same(0),
            theme::SODIUM,
        );
    } else if hovered {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(0), theme::INK_850);
    }

    ui.painter().text(
        Pos2::new(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        number,
        theme::mono(8.5),
        if active {
            theme::SODIUM
        } else {
            theme::BONE_700
        },
    );
    ui.painter().text(
        Pos2::new(rect.left() + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        theme::ui_font(11.5),
        if active || hovered {
            theme::BONE_100
        } else {
            theme::BONE_300
        },
    );
    ui.painter().text(
        Pos2::new(rect.right() - 4.0, rect.center().y),
        Align2::RIGHT_CENTER,
        meta,
        theme::mono(7.5),
        theme::BONE_700,
    );

    if response.clicked() {
        app.nav_section = target;
        app.nav_request = Some(target);
    }

    theme::focus_ring(ui, rect, response.has_focus());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));

    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn tool(ui: &mut Ui, label: &str, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), sense);
    let hovered = enabled && response.hovered();

    if hovered {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(0), theme::INK_800);
    }

    ui.painter().text(
        Pos2::new(rect.left() + 4.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::mono(9.5),
        if enabled {
            if hovered {
                theme::BONE_100
            } else {
                theme::BONE_300
            }
        } else {
            theme::BONE_700
        },
    );
    ui.painter().text(
        Pos2::new(rect.right() - 4.0, rect.center().y),
        Align2::RIGHT_CENTER,
        if hovered { "→" } else { "↗" },
        theme::mono(9.0),
        if hovered {
            theme::SODIUM
        } else {
            theme::BONE_700
        },
    );
    ui.painter().hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0_f32, theme::bone(10)),
    );

    theme::focus_ring(ui, rect, response.has_focus());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));

    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}
