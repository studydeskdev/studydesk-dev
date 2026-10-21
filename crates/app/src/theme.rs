//! Soft pink and beige, with Material-style surfaces: a tonal palette, rounded
//! containers with an outline, and state layers on hover.

use egui::{Color32, CornerRadius, Frame, Margin, Stroke, Visuals};

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// The window background: warm beige, behind the tabs.
pub const BACKGROUND: Color32 = rgb(0xF5E9E2);
/// The content sheet the selected tab merges into.
pub const SURFACE: Color32 = rgb(0xFFFBF8);
/// Cards on the sheet.
pub const CARD: Color32 = rgb(0xFBF1EE);
/// Input fields and the unselected tab hover.
pub const FIELD: Color32 = rgb(0xFFF8F5);
/// Outlines and dividers.
pub const OUTLINE: Color32 = rgb(0xE6D3CB);
/// The main accent: dusty rose.
pub const ROSE: Color32 = rgb(0xC46A84);
/// Tonal container behind the accent: soft pink.
pub const ROSE_SOFT: Color32 = rgb(0xF7DAE2);
/// Text on the rose containers.
pub const ROSE_DEEP: Color32 = rgb(0x6E2F45);
/// Body text: warm plum-brown.
pub const INK: Color32 = rgb(0x4A373D);
/// Secondary text.
pub const INK_SOFT: Color32 = rgb(0x8C7880);
/// Shared free time, a soft sage green.
pub const FREE: Color32 = rgb(0x9CC4A6);
/// Errors, a muted red that sits well with the palette.
pub const DANGER: Color32 = rgb(0xB0474F);

/// Colours for classes, sessions and group members.
pub const PALETTE: [Color32; 6] = [
    rgb(0xD98BA0),
    rgb(0xE7B89A),
    rgb(0xB7C9A8),
    rgb(0xC7B3D6),
    rgb(0xA9C4D9),
    rgb(0xE3C78F),
];
/// The same palette as hex, for storing a class colour.
pub const PALETTE_HEX: [&str; 6] = [
    "#D98BA0", "#E7B89A", "#B7C9A8", "#C7B3D6", "#A9C4D9", "#E3C78F",
];

pub const RADIUS: u8 = 16;
pub const RADIUS_SMALL: u8 = 10;

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Light);
    ctx.set_visuals_of(egui::Theme::Light, visuals());
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 7.0);
        style.spacing.interact_size.y = 30.0;
        style.scroll_animation =
            egui::style::ScrollAnimation::new(2200.0, egui::Rangef::new(0.18, 0.45));
    });
}

fn visuals() -> Visuals {
    let mut visuals = Visuals::light();
    let radius = CornerRadius::same(RADIUS_SMALL);

    visuals.override_text_color = Some(INK);
    visuals.window_fill = SURFACE;
    visuals.panel_fill = BACKGROUND;
    visuals.extreme_bg_color = FIELD;
    visuals.faint_bg_color = CARD;
    visuals.hyperlink_color = ROSE;
    visuals.warn_fg_color = rgb(0xB7793F);
    visuals.error_fg_color = DANGER;
    visuals.selection.bg_fill = ROSE_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, ROSE_DEEP);
    visuals.window_corner_radius = CornerRadius::same(RADIUS);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_SMALL);

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = CARD;
    widgets.noninteractive.weak_bg_fill = CARD;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, OUTLINE);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
    widgets.noninteractive.corner_radius = radius;

    widgets.inactive.bg_fill = ROSE_SOFT.gamma_multiply(0.55);
    widgets.inactive.weak_bg_fill = ROSE_SOFT.gamma_multiply(0.55);
    widgets.inactive.bg_stroke = Stroke::new(1.0, OUTLINE);
    widgets.inactive.fg_stroke = Stroke::new(1.0, ROSE_DEEP);
    widgets.inactive.corner_radius = radius;

    widgets.hovered.bg_fill = ROSE_SOFT;
    widgets.hovered.weak_bg_fill = ROSE_SOFT;
    widgets.hovered.bg_stroke = Stroke::new(1.0, ROSE);
    widgets.hovered.fg_stroke = Stroke::new(1.5, ROSE_DEEP);
    widgets.hovered.corner_radius = radius;
    widgets.hovered.expansion = 1.0;

    widgets.active.bg_fill = rgb(0xEFC3D1);
    widgets.active.weak_bg_fill = rgb(0xEFC3D1);
    widgets.active.bg_stroke = Stroke::new(1.0, ROSE);
    widgets.active.fg_stroke = Stroke::new(1.5, ROSE_DEEP);
    widgets.active.corner_radius = radius;

    widgets.open = widgets.hovered;
    visuals
}

/// The sheet under the tabs. It is square on top so the selected tab can
/// join it, and rounded everywhere else.
pub fn sheet() -> Frame {
    Frame::NONE
        .shadow(soft_shadow(14, 22))
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, OUTLINE))
        .corner_radius(CornerRadius {
            nw: 0,
            ne: RADIUS,
            sw: RADIUS,
            se: RADIUS,
        })
        .inner_margin(Margin::same(24))
}

/// A rounded group of related controls on the sheet.
pub fn card() -> Frame {
    Frame::NONE
        .shadow(soft_shadow(6, 10))
        .fill(CARD)
        .stroke(Stroke::new(1.0, OUTLINE))
        .corner_radius(RADIUS)
        .inner_margin(Margin::same(16))
}

/// A diffuse shadow in the warm tone of the palette: the lift that makes
/// cards feel like they float above the sheet.
fn soft_shadow(blur: u8, alpha: u8) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, 4],
        blur,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(110, 60, 75, alpha),
    }
}

pub fn muted(text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text).color(INK_SOFT)
}

/// A row of colour swatches to pick from. Returns true when one is chosen.
/// The chosen one springs up a little.
pub fn swatches(ui: &mut egui::Ui, chosen: &mut String) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        for (index, (colour, hex)) in PALETTE.iter().zip(PALETTE_HEX).enumerate() {
            let selected = chosen.eq_ignore_ascii_case(hex);
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::click());
            let grow = crate::motion::tween(
                ui,
                egui::Id::new(("studydesk.swatch", index)),
                f32::from(u8::from(selected)),
                0.4,
                crate::motion::ease_out_back,
            );
            let hover = crate::motion::tween(
                ui,
                response.id.with("hover"),
                f32::from(u8::from(response.hovered())),
                0.2,
                crate::motion::ease_in_out,
            );
            let radius = 10.0 + 1.5 * hover + 1.0 * grow.clamp(0.0, 1.2);
            ui.painter().circle_filled(rect.center(), radius, *colour);
            if grow > 0.01 {
                ui.painter().circle_stroke(
                    rect.center(),
                    radius + 3.0 * grow.clamp(0.0, 1.0),
                    Stroke::new(1.5, ROSE_DEEP.gamma_multiply(grow.clamp(0.0, 1.0))),
                );
            }
            if response.clicked() {
                *chosen = hex.to_string();
                changed = true;
            }
        }
    });
    changed
}

/// Parses `#rrggbb`, with grey for anything else.
pub fn colour_from_hex(hex: &str) -> Color32 {
    let digits = hex.trim_start_matches('#');
    let channel = |range: std::ops::Range<usize>| {
        digits
            .get(range)
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
    };
    match (channel(0..2), channel(2..4), channel(4..6)) {
        (Some(r), Some(g), Some(b)) => Color32::from_rgb(r, g, b),
        _ => Color32::GRAY,
    }
}
