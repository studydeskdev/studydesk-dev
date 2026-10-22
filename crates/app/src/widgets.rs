//! Buttons in the Vercel manner: a solid ink button for the main action, an
//! outlined one beside it, and plain text for the rest. They brighten a
//! little on hover and press in slightly on click.

use egui::{CornerRadius, Response, Sense, Stroke, Ui, Vec2, Widget, vec2};
use fastframe_fonts::Weight;

use crate::motion::{self, ease_out};
use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Solid ink: the one main action on a page.
    Primary,
    /// Solid accent blue, for starting things.
    Accent,
    /// The surface colour with a hairline outline.
    Secondary,
    /// Text only until hovered.
    Ghost,
    /// Solid red, for deleting.
    Danger,
}

pub struct Pill<'a> {
    text: &'a str,
    style: Style,
    small: bool,
    min_size: Vec2,
}

impl<'a> Pill<'a> {
    pub fn new(text: &'a str, style: Style) -> Self {
        Self {
            text,
            style,
            small: false,
            min_size: Vec2::ZERO,
        }
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn min_size(mut self, size: Vec2) -> Self {
        self.min_size = size;
        self
    }
}

pub fn primary(text: &str) -> Pill<'_> {
    Pill::new(text, Style::Primary)
}

pub fn accent(text: &str) -> Pill<'_> {
    Pill::new(text, Style::Accent)
}

pub fn secondary(text: &str) -> Pill<'_> {
    Pill::new(text, Style::Secondary)
}

pub fn danger(text: &str) -> Pill<'_> {
    Pill::new(text, Style::Danger)
}

pub fn chip(text: &str) -> Pill<'_> {
    Pill::new(text, Style::Ghost).small()
}

impl Widget for Pill<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let enabled = ui.is_enabled();
        let palette = theme::palette();
        let (font_size, padding, height) = if self.small {
            (13.0, vec2(10.0, 0.0), 28.0)
        } else {
            (14.0, vec2(14.0, 0.0), 34.0)
        };
        let text_colour = match self.style {
            Style::Primary => palette.background,
            Style::Accent | Style::Danger => palette.on_accent,
            Style::Secondary => palette.ink,
            Style::Ghost => palette.ink_soft,
        };
        let galley = ui.painter().layout_no_wrap(
            self.text.to_string(),
            theme::font(Weight::Medium, font_size),
            text_colour,
        );
        let size = vec2(galley.size().x + padding.x * 2.0, height).max(self.min_size);

        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(size, sense);
        let id = response.id;

        let hover = motion::tween(
            ui,
            id.with("hover"),
            f32::from(u8::from(enabled && response.hovered())),
            0.15,
            ease_out,
        );
        let press = motion::tween(
            ui,
            id.with("press"),
            f32::from(u8::from(enabled && response.is_pointer_button_down_on())),
            0.12,
            ease_out,
        );
        let scaled =
            egui::Rect::from_center_size(rect.center(), rect.size() * (1.0 - 0.02 * press));
        let radius = CornerRadius::same(theme::RADIUS_SMALL);

        let (fill, stroke) = match self.style {
            Style::Primary => (
                motion::mix(palette.ink, palette.background, 0.15 * hover),
                Stroke::NONE,
            ),
            Style::Accent => (
                motion::mix(palette.accent, palette.accent_deep, 0.35 * hover),
                Stroke::NONE,
            ),
            Style::Secondary => (
                motion::mix(palette.surface, theme::hover_fill(), hover),
                Stroke::new(
                    1.0,
                    motion::mix(palette.outline, palette.ink_soft, 0.5 * hover),
                ),
            ),
            Style::Ghost => (theme::hover_fill().gamma_multiply(hover), Stroke::NONE),
            Style::Danger => (
                motion::mix(palette.danger, palette.ink, 0.15 * hover),
                Stroke::NONE,
            ),
        };
        let fill = if enabled {
            fill
        } else {
            fill.gamma_multiply(0.45)
        };

        let painter = ui.painter();
        painter.rect(scaled, radius, fill, stroke, egui::StrokeKind::Inside);

        let text_pos = scaled.center() - galley.size() / 2.0;
        let text_colour = match (enabled, self.style) {
            (false, _) => text_colour.gamma_multiply(0.45),
            (true, Style::Ghost) => motion::mix(palette.ink_soft, palette.ink, hover),
            (true, _) => text_colour,
        };
        painter.galley_with_override_text_color(text_pos, galley, text_colour);
        response
    }
}
