// Paper footer: large wordmark and the Crvzs credit line.
//
// It sits at the end of the central scroll column, like the site footer, so the
// working area above it keeps every pixel of height.

use super::*;
use crate::theme;
use crate::MusicConverterApp;
use eframe::egui;
use egui::{Align2, CornerRadius, Pos2, Rect, Sense, Ui, Vec2};

const FOOTER_HEIGHT: f32 = 76.0;

pub fn show(ui: &mut Ui, app: &mut MusicConverterApp) -> Rect {
    let stats = queue_stats(app);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), FOOTER_HEIGHT),
        Sense::hover(),
    );
    let painter = ui.painter();

    painter.rect_filled(rect, CornerRadius::same(0), theme::PAPER);

    // Rainbow rule across the top edge of the paper.
    let rule = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 5.0));
    let count = theme::RAINBOW.len() as f32;
    let width = rule.width() / count;
    for (index, color) in theme::RAINBOW.iter().enumerate() {
        let left = rule.left() + index as f32 * width;
        let right = if index + 1 == theme::RAINBOW.len() {
            rule.right()
        } else {
            left + width
        };
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(left, rule.top()), Pos2::new(right, rule.bottom())),
            CornerRadius::same(0),
            *color,
        );
    }

    let pad = 22.0;
    let top = rect.top() + 18.0;

    painter.text(
        Pos2::new(rect.left() + pad, top),
        Align2::LEFT_TOP,
        "MusicConverter",
        theme::display(26.0),
        theme::INK_950,
    );
    painter.text(
        Pos2::new(rect.left() + pad, top + 33.0),
        Align2::LEFT_TOP,
        "OBSERVER OS / AUDIO",
        theme::mono(7.8),
        theme::alpha(theme::INK_950, 150),
    );

    let blocks = [
        ("BUILD", "0.1.0 / LOCAL".to_owned()),
        ("SOURCE", "crvzs.xyz ↗".to_owned()),
        ("KEPT BY", "CRVZS".to_owned()),
        (
            "SESSION",
            format!("{:02} FILES / {:02} DONE", stats.total, stats.finished()),
        ),
    ];

    let mut right = rect.right() - pad;
    for (index, (label, value)) in blocks.iter().enumerate() {
        let value_width = ui
            .fonts(|f| f.layout_no_wrap(value.clone(), theme::mono(9.5), theme::INK_950))
            .size()
            .x;
        let label_width = ui
            .fonts(|f| f.layout_no_wrap((*label).to_owned(), theme::mono(7.5), theme::INK_950))
            .size()
            .x;
        let width = value_width.max(label_width).max(44.0);
        let left = right - width;

        painter.text(
            Pos2::new(left, top),
            Align2::LEFT_TOP,
            *label,
            theme::mono(7.5),
            theme::alpha(theme::INK_950, 140),
        );
        painter.text(
            Pos2::new(left, top + 14.0),
            Align2::LEFT_TOP,
            value,
            theme::mono(9.5),
            theme::INK_950,
        );

        if *label == "SOURCE" {
            let hit = Rect::from_min_size(Pos2::new(left, top + 10.0), Vec2::new(width, 20.0));
            let response = ui
                .interact(hit, ui.id().with("crvzs_link"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if response.clicked() {
                ui.ctx()
                    .open_url(egui::OpenUrl::new_tab("https://crvzs.xyz"));
            }
        }

        right = left - if index + 1 == blocks.len() { 0.0 } else { 24.0 };
    }

    rect
}
