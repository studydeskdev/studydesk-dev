//! Tabs in the Vercel manner: plain labels sized to their text, a soft fill
//! under the pointer, and a thin ink underline that slides to the selected
//! one and stretches to its width.

use egui::{CornerRadius, Id, Rect, Sense, Ui, pos2, vec2};
use fastframe_fonts::Weight;

use crate::motion::{self, ease_out};
use crate::theme;

pub struct Tab<T> {
    pub value: T,
    pub label: &'static str,
}

const HEIGHT: f32 = 40.0;
const PADDING: f32 = 12.0;
const UNDERLINE: f32 = 2.0;

/// Draws the tabs left to right. Returns true when the selection changed.
/// When `current` is not one of the tabs, none is underlined.
pub fn strip<T: Copy + PartialEq>(ui: &mut Ui, tabs: &[Tab<T>], current: &mut T) -> bool {
    let palette = theme::palette();
    let font = theme::font(Weight::Medium, 14.0);
    let galleys: Vec<_> = tabs
        .iter()
        .map(|tab| {
            ui.painter()
                .layout_no_wrap(tab.label.to_string(), font.clone(), palette.ink)
        })
        .collect();
    let widths: Vec<f32> = galleys
        .iter()
        .map(|galley| galley.size().x + PADDING * 2.0)
        .collect();
    let total: f32 = widths.iter().sum();
    let (strip, _) = ui.allocate_exact_size(vec2(total, HEIGHT), Sense::hover());

    let mut lefts = Vec::with_capacity(tabs.len());
    let mut x = strip.left();
    for width in &widths {
        lefts.push(x);
        x += width;
    }

    let selected = tabs.iter().position(|tab| tab.value == *current);
    let slide_id = Id::new("studydesk.tabs.underline");
    // With nothing selected the underline shrinks away where it was.
    let last_id = slide_id.with("last-centre");
    let (target_left, target_width) = match selected {
        Some(index) => {
            let centre = lefts[index] + widths[index] / 2.0;
            ui.data_mut(|data| data.insert_temp(last_id, centre));
            (lefts[index] + PADDING, widths[index] - PADDING * 2.0)
        }
        None => {
            let centre = ui
                .data(|data| data.get_temp::<f32>(last_id))
                .unwrap_or(strip.left());
            (centre, 0.0)
        }
    };
    let underline_left = motion::tween(ui, slide_id.with("x"), target_left, 0.25, ease_out);
    let underline_width = motion::tween(ui, slide_id.with("w"), target_width, 0.25, ease_out);

    let mut changed = false;
    for (index, tab) in tabs.iter().enumerate() {
        let rect =
            Rect::from_min_size(pos2(lefts[index], strip.top()), vec2(widths[index], HEIGHT));
        let response = ui.interact(rect, Id::new(("studydesk.tab", index)), Sense::click());
        let is_selected = selected == Some(index);
        let hover = motion::tween(
            ui,
            response.id.with("hover"),
            f32::from(u8::from(response.hovered())),
            0.12,
            ease_out,
        );
        if hover > 0.0 {
            ui.painter().rect_filled(
                rect.shrink2(vec2(2.0, 6.0)),
                CornerRadius::same(theme::RADIUS_SMALL - 2),
                theme::hover_fill().gamma_multiply(hover),
            );
        }
        let emphasis = motion::tween(
            ui,
            response.id.with("emphasis"),
            f32::from(u8::from(is_selected)).max(hover),
            0.15,
            ease_out,
        );
        let colour = motion::mix(palette.ink_soft, palette.ink, emphasis);
        let galley = galleys[index].clone();
        let pos = rect.center() - galley.size() / 2.0;
        ui.painter()
            .galley_with_override_text_color(pos, galley, colour);

        if response.clicked() && !is_selected {
            *current = tab.value;
            changed = true;
        }
    }

    if underline_width > 0.5 {
        let underline = Rect::from_min_size(
            pos2(underline_left, strip.bottom() - UNDERLINE),
            vec2(underline_width, UNDERLINE),
        );
        ui.painter()
            .rect_filled(underline, CornerRadius::same(1), palette.ink);
    }
    changed
}
