//! Buttons that move: they lift a little on hover, press in on click, and
//! spring back when released.

use egui::{CornerRadius, FontId, Response, Sense, Stroke, Ui, Vec2, Widget, vec2};

use crate::motion::{self, ease_in_out, ease_out_back};
use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Filled with the accent colour.
    Primary,
    /// Soft tonal fill with a hairline outline.
    Secondary,
    /// Text only until hovered.
    Ghost,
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

pub fn secondary(text: &str) -> Pill<'_> {
    Pill::new(text, Style::Secondary)
}

pub fn chip(text: &str) -> Pill<'_> {
    Pill::new(text, Style::Ghost).small()
}

impl Widget for Pill<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let enabled = ui.is_enabled();
        let (font_size, padding) = if self.small {
            (13.0, vec2(10.0, 4.0))
        } else {
            (14.5, vec2(18.0, 8.0))
        };
        let text_colour = match self.style {
            Style::Primary => theme::palette().on_accent,
            Style::Secondary => theme::palette().accent_deep,
            Style::Ghost => theme::palette().ink_soft,
        };
        let galley = ui.painter().layout_no_wrap(
            self.text.to_string(),
            FontId::proportional(font_size),
            text_colour,
        );
        let size = (galley.size() + padding * 2.0).max(self.min_size);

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
            0.22,
            ease_in_out,
        );
        // Easing back with an overshoot is what makes the release spring.
        let press = motion::tween(
            ui,
            id.with("press"),
            f32::from(u8::from(enabled && response.is_pointer_button_down_on())),
            0.22,
            ease_out_back,
        );
        let scale = 1.0 + 0.025 * hover - 0.05 * press;
        let scaled = egui::Rect::from_center_size(rect.center(), rect.size() * scale);
        let radius = CornerRadius::same(if self.small { 12 } else { 14 });

        let (fill, stroke) = match self.style {
            Style::Primary => (
                motion::mix(
                    theme::palette().accent,
                    theme::palette().accent_deep,
                    hover * 0.3,
                ),
                Stroke::NONE,
            ),
            Style::Secondary => (
                motion::mix(
                    theme::palette().accent_soft.gamma_multiply(0.55),
                    theme::palette().accent_soft,
                    hover,
                ),
                Stroke::new(
                    1.0,
                    motion::mix(theme::palette().outline, theme::palette().accent, hover),
                ),
            ),
            Style::Ghost => (
                theme::palette().accent_soft.gamma_multiply(hover * 0.75),
                Stroke::NONE,
            ),
        };
        let fill = if enabled {
            fill
        } else {
            fill.gamma_multiply(0.45)
        };

        let painter = ui.painter();
        if self.style == Style::Primary && enabled {
            // A soft lift under the filled buttons, deeper on hover.
            let lift = 2.0 + 3.0 * hover;
            painter.rect_filled(
                scaled.translate(vec2(0.0, lift)).expand(1.0),
                radius,
                theme::palette().accent.gamma_multiply(0.18 + 0.12 * hover),
            );
        }
        painter.rect(scaled, radius, fill, stroke, egui::StrokeKind::Inside);

        let text_pos = scaled.center() - galley.size() / 2.0;
        let text_colour = if enabled {
            text_colour
        } else {
            text_colour.gamma_multiply(0.45)
        };
        painter.galley(text_pos, galley, text_colour);
        response
    }
}
