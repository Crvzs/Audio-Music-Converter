// Observer OS theme for MusicConverter.
//
// The palette, type scale and line weights are taken from crvzs.xyz. Everything
// here is local: bundled fonts, no network, no telemetry.

use std::sync::Arc;

use eframe::egui;
use egui::{
    Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Layout,
    Margin, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2,
};

// ---------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------

pub const INK_950: Color32 = Color32::from_rgb(0x05, 0x06, 0x05);
pub const INK_900: Color32 = Color32::from_rgb(0x08, 0x0a, 0x08);
pub const INK_850: Color32 = Color32::from_rgb(0x0b, 0x0d, 0x0b);
pub const INK_800: Color32 = Color32::from_rgb(0x0e, 0x11, 0x0e);
pub const INK_700: Color32 = Color32::from_rgb(0x15, 0x19, 0x15);
pub const INK_600: Color32 = Color32::from_rgb(0x1e, 0x23, 0x1e);

pub const BONE_100: Color32 = Color32::from_rgb(0xe9, 0xe3, 0xd3);
pub const BONE_300: Color32 = Color32::from_rgb(0xc9, 0xc1, 0xae);
pub const BONE_500: Color32 = Color32::from_rgb(0x94, 0x8c, 0x7a);
pub const BONE_700: Color32 = Color32::from_rgb(0x8a, 0x82, 0x70);

pub const SODIUM: Color32 = Color32::from_rgb(0xe3, 0xa3, 0x4b);
pub const VERDIGRIS: Color32 = Color32::from_rgb(0x6f, 0x8f, 0x7c);
pub const BLOOD: Color32 = Color32::from_rgb(0xd4, 0x6a, 0x5e);
pub const PAPER: Color32 = Color32::from_rgb(0xe7, 0xdf, 0xc9);
pub const LIME: Color32 = Color32::from_rgb(0xb7, 0xff, 0x3c);
pub const YELLOW: Color32 = Color32::from_rgb(0xff, 0xe4, 0x5c);
pub const CYAN: Color32 = Color32::from_rgb(0x57, 0xe8, 0xe8);
pub const MAGENTA: Color32 = Color32::from_rgb(0xff, 0x5b, 0xd1);
pub const COBALT: Color32 = Color32::from_rgb(0x5b, 0x7c, 0xff);

pub const RAINBOW: [Color32; 8] = [
    LIME, YELLOW, SODIUM, BLOOD, MAGENTA, COBALT, CYAN, VERDIGRIS,
];

/// A translucent version of a colour.
pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

/// Bone at an alpha, used for every hairline in the app.
pub fn bone(a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(0xe9, 0xe3, 0xd3, a)
}

// ---------------------------------------------------------------------------
// Fonts
// ---------------------------------------------------------------------------

pub const DISPLAY_FAMILY: &str = "observer-display";

pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(DISPLAY_FAMILY.into()))
}

pub fn ui_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "observer-archivo".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Archivo-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "observer-fraunces".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Fraunces-Display.ttf"
        ))),
    );
    fonts.font_data.insert(
        "observer-departure".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/DepartureMono-Regular.otf"
        ))),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "observer-archivo".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "observer-departure".to_owned());
    fonts.families.insert(
        FontFamily::Name(DISPLAY_FAMILY.into()),
        vec![
            "observer-fraunces".to_owned(),
            "observer-archivo".to_owned(),
        ],
    );

    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();

    style.text_styles.insert(TextStyle::Heading, display(24.0));
    style.text_styles.insert(TextStyle::Body, ui_font(13.0));
    style.text_styles.insert(TextStyle::Button, ui_font(12.0));
    style.text_styles.insert(TextStyle::Small, ui_font(10.5));
    style.text_styles.insert(TextStyle::Monospace, mono(10.5));

    let mut visuals = egui::Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = Some(BONE_300);
    visuals.weak_text_color = Some(BONE_500);
    visuals.panel_fill = INK_950;
    visuals.window_fill = INK_900;
    visuals.extreme_bg_color = INK_950;
    visuals.text_edit_bg_color = Some(INK_950);
    visuals.faint_bg_color = INK_900;
    visuals.code_bg_color = INK_850;
    visuals.window_stroke = Stroke::new(1.0_f32, bone(40));
    visuals.window_corner_radius = CornerRadius::same(0);
    visuals.menu_corner_radius = CornerRadius::same(0);
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = egui::epaint::Shadow::NONE;
    visuals.selection.bg_fill = SODIUM;
    visuals.selection.stroke = Stroke::new(1.0_f32, INK_950);
    visuals.hyperlink_color = VERDIGRIS;
    visuals.warn_fg_color = SODIUM;
    visuals.error_fg_color = BLOOD;

    let widget = |fill: Color32, stroke: Color32, fg: Color32| egui::style::WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0_f32, stroke),
        corner_radius: CornerRadius::same(0),
        fg_stroke: Stroke::new(1.0_f32, fg),
        expansion: 0.0,
    };

    visuals.widgets.noninteractive = widget(Color32::TRANSPARENT, bone(20), BONE_300);
    visuals.widgets.inactive = widget(INK_800, bone(40), BONE_100);
    visuals.widgets.hovered = widget(INK_700, SODIUM, BONE_100);
    visuals.widgets.active = widget(INK_600, SODIUM, SODIUM);
    visuals.widgets.open = widget(INK_700, SODIUM, BONE_100);
    style.visuals = visuals;

    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.window_margin = Margin::same(0);
    style.spacing.menu_margin = Margin::symmetric(8, 6);
    style.spacing.interact_size = Vec2::new(36.0, 28.0);
    style.spacing.indent = 16.0;
    style.spacing.scroll = {
        let mut scroll = egui::style::ScrollStyle::solid();
        scroll.bar_width = 5.0;
        scroll.bar_inner_margin = 4.0;
        scroll.bar_outer_margin = 2.0;
        scroll.handle_min_length = 24.0;
        scroll
    };
    style.animation_time = 0.14;

    ctx.set_style(style);
}

// ---------------------------------------------------------------------------
// Frames
// ---------------------------------------------------------------------------

pub fn top_strip_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(INK_900)
        .inner_margin(Margin::symmetric(14, 0))
}

pub fn rail_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(INK_900)
        .inner_margin(Margin::symmetric(RAIL_SIDE_MARGIN, 0))
}

/// The rail's horizontal padding. Also used to place the divider on the panel's
/// outer edge: inside the body the available rect already excludes it, so a line
/// drawn at `max_rect().right()` would sit 16px short and the right-aligned
/// values in the session readout would butt against it.
pub const RAIL_SIDE_MARGIN: i8 = 16;

pub fn central_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(INK_950)
        .inner_margin(Margin::symmetric(28, 0))
}

pub fn action_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(INK_900)
        .inner_margin(Margin::symmetric(20, 0))
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(INK_900)
        .stroke(Stroke::new(1.0_f32, bone(30)))
        .corner_radius(CornerRadius::same(0))
        .inner_margin(Margin::same(16))
}

pub fn inset_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(INK_950)
        .stroke(Stroke::new(1.0_f32, bone(15)))
        .corner_radius(CornerRadius::same(0))
        .inner_margin(Margin::same(12))
}

pub fn window_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(INK_900)
        .stroke(Stroke::new(1.0_f32, bone(40)))
        .corner_radius(CornerRadius::same(0))
        .inner_margin(Margin::same(18))
        .shadow(egui::epaint::Shadow::NONE)
}

// ---------------------------------------------------------------------------
// Small type helpers
// ---------------------------------------------------------------------------

pub fn micro(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(mono(8.5)).color(BONE_500));
}

pub fn hairline(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0_f32, bone(20)),
    );
}

pub fn mono_edit(ui: &mut Ui, text: &mut String, width: f32) -> Response {
    ui.add(
        egui::TextEdit::singleline(text)
            .font(TextStyle::Monospace)
            .desired_width(width),
    )
}

pub fn elide(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_owned()
    } else {
        let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Danger,
}

/// Draw the keyboard-focus ring around a widget that has focus.
///
/// The widgets in this app are painted by hand, so egui cannot show its own
/// focus style; this is the visible half of keyboard navigation.
pub fn focus_ring(ui: &Ui, rect: Rect, focused: bool) {
    if focused {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(0),
            Stroke::new(1.0_f32, SODIUM),
            StrokeKind::Outside,
        );
    }
}

pub fn button(ui: &mut Ui, label: &str, kind: ButtonKind, enabled: bool) -> Response {
    let font = ui_font(11.5);
    let measure = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font.clone(), BONE_100));
    let min_width = match kind {
        ButtonKind::Primary => 136.0,
        _ => 88.0,
    };
    let size = Vec2::new((measure.size().x + 30.0).max(min_width), 34.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let hovered = enabled && response.hovered();

    let (fill, border, fg) = match (kind, enabled, hovered) {
        (_, false, _) => (INK_850, bone(15), BONE_700),
        (ButtonKind::Primary, true, false) => (SODIUM, SODIUM, INK_950),
        (ButtonKind::Primary, true, true) => (Color32::from_rgb(0xf2, 0xb4, 0x5c), YELLOW, INK_950),
        (ButtonKind::Secondary, true, false) => (INK_800, bone(60), BONE_100),
        (ButtonKind::Secondary, true, true) => (INK_700, SODIUM, SODIUM),
        (ButtonKind::Danger, true, false) => (INK_800, alpha(BLOOD, 140), BLOOD),
        (ButtonKind::Danger, true, true) => (BLOOD, BLOOD, INK_950),
    };

    ui.painter().rect(
        rect,
        CornerRadius::same(0),
        fill,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );

    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, fg));
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, fg);

    focus_ring(ui, rect, response.has_focus());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));

    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

pub fn small(ui: &mut Ui, label: &str) -> Response {
    let font = mono(9.5);
    let measure = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font.clone(), BONE_300));
    let size = Vec2::new(measure.size().x + 18.0, 26.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hovered = response.hovered();
    let (fill, border, fg) = if hovered {
        (INK_700, SODIUM, SODIUM)
    } else {
        (INK_850, bone(30), BONE_300)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(0),
        fill,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, fg));
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, fg);
    focus_ring(ui, rect, response.has_focus());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A compact selectable chip, used for the MP3 bitrate mode row.
///
/// Same silhouette as [`small`], but the selected one is sodium-filled so the
/// current mode reads at a glance instead of looking like a plain button.
pub fn mode_chip(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let font = mono(9.0);
    let measure = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font.clone(), BONE_300));
    let size = Vec2::new(measure.size().x + 14.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hovered = response.hovered();
    let (fill, border, fg) = if selected {
        (SODIUM, SODIUM, INK_950)
    } else if hovered {
        (INK_700, SODIUM, SODIUM)
    } else {
        (INK_850, bone(30), BONE_300)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(0),
        fill,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, fg));
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, fg);
    focus_ring(ui, rect, response.has_focus());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, label)
    });
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ---------------------------------------------------------------------------
// Painted components
// ---------------------------------------------------------------------------

pub fn section_header(ui: &mut Ui, number: &str, title: &str, meta: &str) -> Rect {
    let top = ui.cursor().min;
    ui.horizontal(|ui| {
        ui.add_space(2.0);
        ui.label(RichText::new(number).font(mono(10.0)).color(SODIUM));
        ui.add_space(8.0);
        ui.label(RichText::new(title).font(display(24.0)).color(BONE_100));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if !meta.is_empty() {
                ui.label(RichText::new(meta).font(mono(9.0)).color(BONE_500));
            }
        });
    });
    ui.add_space(7.0);

    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0_f32, bone(30)),
    );
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(rect.left(), rect.top() - 1.0),
            Vec2::new(30.0, 2.0),
        ),
        CornerRadius::same(0),
        SODIUM,
    );

    Rect::from_min_size(top, Vec2::new(width, (rect.bottom() - top.y).max(0.0)))
}

pub fn stat_cell(ui: &mut Ui, label: &str, value: &str, accent: Color32) -> Response {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).font(mono(8.0)).color(BONE_500));
        ui.label(RichText::new(value).font(display(19.0)).color(accent));
    })
    .response
}

pub fn kv_row(ui: &mut Ui, label: &str, value: &str, accent: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 19.0), Sense::hover());
    let painter = ui.painter();
    painter.text(
        Pos2::new(rect.left(), rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        mono(8.5),
        BONE_500,
    );
    painter.text(
        Pos2::new(rect.right(), rect.center().y),
        egui::Align2::RIGHT_CENTER,
        value,
        mono(10.5),
        accent,
    );
}

pub fn status_pill(ui: &mut Ui, label: &str, dot: Color32, fg: Color32) -> Response {
    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), mono(9.0), fg));
    let size = Vec2::new(galley.size().x + 32.0, 22.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect(
        rect,
        CornerRadius::same(2),
        INK_850,
        Stroke::new(1.0_f32, bone(30)),
        StrokeKind::Inside,
    );
    ui.painter()
        .circle_filled(Pos2::new(rect.left() + 10.0, rect.center().y), 3.0, dot);
    ui.painter().galley(
        Pos2::new(rect.left() + 19.0, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
    response
}

pub fn paint_tag(
    painter: &egui::Painter,
    rect: Rect,
    text: &str,
    fg: Color32,
    bg: Color32,
    border: Color32,
) {
    painter.rect(
        rect,
        CornerRadius::same(2),
        bg,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
    painter.text(rect.center(), Align2::CENTER_CENTER, text, mono(8.5), fg);
}

pub fn format_chip(ui: &mut Ui, label: &str, ext: &str, selected: bool, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 46.0), Sense::click());
    let hovered = response.hovered();
    let (fill, border) = if selected {
        (SODIUM, SODIUM)
    } else if hovered {
        (INK_700, bone(60))
    } else {
        (INK_850, bone(24))
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(0),
        fill,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );

    let (label_color, ext_color) = if selected {
        (INK_950, alpha(INK_950, 160))
    } else {
        (BONE_100, BONE_500)
    };

    ui.painter().text(
        Pos2::new(rect.left() + 10.0, rect.top() + 14.0),
        Align2::LEFT_CENTER,
        label,
        ui_font(11.5),
        label_color,
    );
    ui.painter().text(
        Pos2::new(rect.left() + 10.0, rect.top() + 32.0),
        Align2::LEFT_CENTER,
        format!(".{ext}"),
        mono(8.5),
        ext_color,
    );

    if selected {
        ui.painter().circle_filled(
            Pos2::new(rect.right() - 10.0, rect.top() + 10.0),
            2.5,
            INK_950,
        );
    }

    focus_ring(ui, rect, response.has_focus());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, label)
    });
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The MusicConverter mark: a Fraunces M/C monogram on an ink tile with the
/// Observer rainbow strip along the bottom edge.
pub fn logo(ui: &mut Ui, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_logo(ui.painter(), rect);
    response
}

pub fn paint_logo(painter: &egui::Painter, rect: Rect) {
    painter.rect(
        rect,
        CornerRadius::same(0),
        INK_850,
        Stroke::new(1.0_f32, bone(55)),
        StrokeKind::Inside,
    );

    // Rainbow strip, inset just inside the border so the tile still reads as a
    // square at small sizes.
    let strip_h = (rect.height() * 0.07).max(2.0);
    let strip = Rect::from_min_max(
        Pos2::new(rect.left() + 1.0, rect.bottom() - 1.0 - strip_h),
        Pos2::new(rect.right() - 1.0, rect.bottom() - 1.0),
    );
    let count = RAINBOW.len() as f32;
    for (index, color) in RAINBOW.iter().enumerate() {
        let left = strip.left() + index as f32 * strip.width() / count;
        let right = if index + 1 == RAINBOW.len() {
            strip.right()
        } else {
            strip.left() + (index + 1) as f32 * strip.width() / count
        };
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(left, strip.top()),
                Pos2::new(right, strip.bottom()),
            ),
            CornerRadius::same(0),
            *color,
        );
    }

    // Monogram, centred in the space above the strip. Fraunces at 44% of the
    // tile keeps the M and C just clear of each other at every size.
    let glyph = rect.height() * 0.44;
    let center_y = (rect.top() + strip.top()) * 0.5;
    painter.text(
        Pos2::new(rect.left() + rect.width() * 0.34, center_y),
        Align2::CENTER_CENTER,
        "M",
        display(glyph),
        BONE_100,
    );
    painter.text(
        Pos2::new(rect.left() + rect.width() * 0.66, center_y),
        Align2::CENTER_CENTER,
        "C",
        display(glyph),
        SODIUM,
    );
}

// ---------------------------------------------------------------------------
// App icon
// ---------------------------------------------------------------------------

/// The window/taskbar icon: the same mark as [`paint_logo`], rasterised.
///
/// egui wants raw RGBA, and drawing the monogram from live text here would mean
/// rasterising a font by hand, so the icon uses geometric M/C strokes in the
/// same palette. It is supersampled 4x and box-filtered, which is what makes the
/// arcs and diagonals look clean at 16px in the taskbar.
pub fn app_icon() -> egui::IconData {
    const SIZE: u32 = 256;
    const SS: u32 = 4;
    let big = SIZE * SS;
    let mut buf = vec![0u8; (big * big * 3) as usize];

    let ink = (INK_850.r(), INK_850.g(), INK_850.b());
    let border = (0x3a_u8, 0x38_u8, 0x31_u8);
    let bone = (BONE_100.r(), BONE_100.g(), BONE_100.b());
    let sodium = (SODIUM.r(), SODIUM.g(), SODIUM.b());

    let mut put = |x: u32, y: u32, color: (u8, u8, u8)| {
        let index = ((y * big + x) * 3) as usize;
        buf[index] = color.0;
        buf[index + 1] = color.1;
        buf[index + 2] = color.2;
    };

    // Tile and its hairline border.
    for y in 0..big {
        for x in 0..big {
            let edge = x < SS || y < SS || x >= big - SS || y >= big - SS;
            put(x, y, if edge { border } else { ink });
        }
    }

    // Rainbow strip along the bottom edge, inset by the border.
    let strip_top = (big as f32 * 0.885) as u32;
    let strip_bottom = (big as f32 * 0.925) as u32;
    for y in strip_top..strip_bottom {
        for x in SS..big - SS {
            let band = ((x - SS) as f32 / (big - 2 * SS) as f32 * RAINBOW.len() as f32)
                .floor()
                .min(RAINBOW.len() as f32 - 1.0) as usize;
            let color = RAINBOW[band];
            put(x, y, (color.r(), color.g(), color.b()));
        }
    }

    // M — four strokes, round caps.
    let stroke = 0.058_f32;
    let m_points = [
        (0.155_f32, 0.62_f32),
        (0.155, 0.33),
        (0.275, 0.52),
        (0.395, 0.33),
        (0.395, 0.62),
    ];
    for pair in m_points.windows(2) {
        paint_stroke(&mut put, big, pair[0], pair[1], stroke, bone);
    }

    // C — an arc opening to the right, matched to the M's cap height.
    let (cx, cy, radius) = (0.665_f32, 0.475_f32, 0.170_f32);
    let edge = radius + stroke;
    let box_min = |v: f32| (((v - edge) * big as f32).floor().max(0.0)) as u32;
    let box_max = |v: f32| ((((v + edge) * big as f32).ceil()) as u32).min(big - 1);
    for y in box_min(cy)..=box_max(cy) {
        for x in box_min(cx)..=box_max(cx) {
            let nx = (x as f32 + 0.5) / big as f32;
            let ny = (y as f32 + 0.5) / big as f32;
            let dx = nx - cx;
            let dy = ny - cy;
            let distance = (dx * dx + dy * dy).sqrt();
            if (distance - radius).abs() > stroke * 0.5 {
                continue;
            }
            let angle = dy.atan2(dx).to_degrees();
            if angle.abs() < 52.0 {
                continue; // the mouth of the C
            }
            put(x, y, sodium);
        }
    }

    // Box-filter down to the final size.
    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    let samples = SS * SS;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let mut sum = [0u32; 3];
            for sy in 0..SS {
                for sx in 0..SS {
                    let index = (((y * SS + sy) * big + (x * SS + sx)) * 3) as usize;
                    sum[0] += buf[index] as u32;
                    sum[1] += buf[index + 1] as u32;
                    sum[2] += buf[index + 2] as u32;
                }
            }
            rgba.extend_from_slice(&[
                (sum[0] / samples) as u8,
                (sum[1] / samples) as u8,
                (sum[2] / samples) as u8,
                255,
            ]);
        }
    }

    egui::IconData {
        rgba,
        width: SIZE,
        height: SIZE,
    }
}

/// Distance-based line drawing, so the icon's strokes get round caps instead of
/// the square ends a naive Bresenham line would leave.
fn paint_stroke(
    put: &mut impl FnMut(u32, u32, (u8, u8, u8)),
    big: u32,
    from: (f32, f32),
    to: (f32, f32),
    thickness: f32,
    color: (u8, u8, u8),
) {
    let (ax, ay) = from;
    let (bx, by) = to;
    let half = thickness * 0.5;
    let min_x = ((ax.min(bx) - half) * big as f32).floor().max(0.0) as u32;
    let max_x = (((ax.max(bx) + half) * big as f32).ceil() as u32).min(big - 1);
    let min_y = ((ay.min(by) - half) * big as f32).floor().max(0.0) as u32;
    let max_y = (((ay.max(by) + half) * big as f32).ceil() as u32).min(big - 1);
    let vx = bx - ax;
    let vy = by - ay;
    let length2 = vx * vx + vy * vy;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = (x as f32 + 0.5) / big as f32;
            let py = (y as f32 + 0.5) / big as f32;
            let t = if length2 <= f32::EPSILON {
                0.0
            } else {
                (((px - ax) * vx + (py - ay) * vy) / length2).clamp(0.0, 1.0)
            };
            let dx = px - (ax + t * vx);
            let dy = py - (ay + t * vy);
            if (dx * dx + dy * dy).sqrt() <= half {
                put(x, y, color);
            }
        }
    }
}

pub fn segmented_bar(ui: &mut Ui, width: f32, progress: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 10.0), Sense::hover());
    paint_segmented(ui.painter(), rect, progress, color);
    response
}

pub fn paint_segmented(painter: &egui::Painter, rect: Rect, progress: f32, color: Color32) {
    let cells = 10usize;
    let gap = 2.0;
    let cell_w = (rect.width() - gap * (cells - 1) as f32) / cells as f32;
    let filled = progress.clamp(0.0, 1.0) * cells as f32;

    for i in 0..cells {
        let x = rect.left() + i as f32 * (cell_w + gap);
        let cell = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(cell_w, rect.height()));
        painter.rect_filled(cell, CornerRadius::same(0), INK_700);

        let fraction = (filled - i as f32).clamp(0.0, 1.0);
        if fraction > 0.0 {
            let fill = Rect::from_min_size(cell.min, Vec2::new(cell_w * fraction, cell.height()));
            painter.rect_filled(fill, CornerRadius::same(0), color);
        }
    }
}

pub fn ticker(ui: &mut Ui, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());

    ui.painter()
        .rect_filled(rect, CornerRadius::same(0), INK_900);
    ui.painter()
        .hline(rect.x_range(), rect.top(), Stroke::new(1.0_f32, bone(15)));
    ui.painter().hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0_f32, bone(15)),
    );

    let text = "SIGNAL IN  ✦  ARCHIVE OUT  ✦  FLAC  ✦  MP3  ✦  WAV  ✦  OGG  ✦  AAC  ✦  OPUS  ✦  ALAC  ✦  KEEP WHAT HUMS  ✦  ";
    let galley = ui.fonts(|f| f.layout_no_wrap(text.repeat(3), mono(10.0), BONE_500));
    let cycle = galley.size().x / 3.0;
    let time = ui.input(|i| i.time) as f32;
    let offset = (time * 18.0) % cycle.max(1.0);

    let painter = ui.painter().with_clip_rect(rect);
    painter.galley(
        Pos2::new(
            rect.left() - offset,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        BONE_500,
    );
}

pub fn rainbow_rule(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 5.0), Sense::hover());
    let count = RAINBOW.len() as f32;
    let width = rect.width() / count;
    for (index, color) in RAINBOW.iter().enumerate() {
        let left = rect.left() + index as f32 * width;
        let right = if index + 1 == RAINBOW.len() {
            rect.right()
        } else {
            left + width
        };
        ui.painter().rect_filled(
            Rect::from_min_max(Pos2::new(left, rect.top()), Pos2::new(right, rect.bottom())),
            CornerRadius::same(0),
            *color,
        );
    }
}

pub fn scanlines(painter: &egui::Painter, rect: Rect, alpha: u8) {
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.hline(
            rect.x_range(),
            y,
            Stroke::new(1.0_f32, Color32::from_white_alpha(alpha)),
        );
        y += 3.0;
    }
}

pub fn grain(painter: &egui::Painter, rect: Rect, seed: u32, count: usize) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let mut state = seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let max = count.clamp(20, 420);
    for _ in 0..max {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let x = rect.left() + (state as f32 / u32::MAX as f32) * rect.width();
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let y = rect.top() + (state as f32 / u32::MAX as f32) * rect.height();
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(x, y), Vec2::splat(1.0)),
            CornerRadius::same(0),
            bone(12),
        );
    }
}

pub fn dashed_rect(
    painter: &egui::Painter,
    rect: Rect,
    stroke: Stroke,
    dash_length: f32,
    gap_length: f32,
) {
    let r = rect.shrink(0.5);
    let corners = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    for pair in corners.windows(2) {
        painter.extend(egui::Shape::dashed_line(
            &[pair[0], pair[1]],
            stroke,
            dash_length,
            gap_length,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window icon is handed to the OS as raw RGBA: a wrong length or a
    /// fully transparent pixel would show up as a blank taskbar tile.
    #[test]
    fn the_app_icon_is_a_square_opaque_rgba_image() {
        let icon = app_icon();
        assert_eq!(icon.width, 256);
        assert_eq!(icon.height, 256);
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        assert!(icon.rgba.chunks_exact(4).all(|pixel| pixel[3] == 255));
        // Not a blank tile: the monogram and rainbow strip leave many colours.
        let distinct: std::collections::HashSet<&[u8]> = icon.rgba.chunks_exact(4).collect();
        assert!(distinct.len() > 20, "icon should carry the mark");
    }
}
