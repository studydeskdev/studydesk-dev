//! Browser-style tabs that share the whole bar equally. One highlight, the
//! colour of the sheet, slides from tab to tab and joins the sheet below.
//! The others sit on the background and wake up under the pointer.

use egui::{CornerRadius, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::motion::{self, ease_in_out, ease_out_back};
use crate::theme;

pub struct Tab<T> {
    pub value: T,
    pub label: &'static str,
    /// Shows a pulsing dot, for something running in the background.
    pub marked: bool,
}

const GAP: f32 = 4.0;
const HEIGHT: f32 = 40.0;
const DOT: f32 = 10.0;

/// Draws the tabs across the full width of the bar. Returns true when the
/// selection changed.
pub fn strip<T: Copy + PartialEq>(ui: &mut Ui, tabs: &[Tab<T>], current: &mut T) -> bool {
    let font = FontId::proportional(15.0);
    let count = tabs.len().max(1);
    let total = ui.available_width();
    let width = (total - GAP * (count - 1) as f32) / count as f32;

    let (strip, _) = ui.allocate_exact_size(vec2(total, HEIGHT), Sense::hover());
    let lefts: Vec<f32> = (0..count)
        .map(|index| strip.left() + index as f32 * (width + GAP))
        .collect();

    let selected_index = tabs
        .iter()
        .position(|tab| tab.value == *current)
        .unwrap_or(0);
    let slide_id = Id::new("studydesk.tabs.slide");
    let highlight_left = motion::tween(
        ui,
        slide_id.with("x"),
        lefts[selected_index],
        0.5,
        ease_out_back,
    );
    let highlight = Rect::from_min_size(pos2(highlight_left, strip.top()), vec2(width, HEIGHT));

    let painter = ui.painter().clone();
    let mut changed = false;
    let mut responses = Vec::with_capacity(tabs.len());
    for (index, _) in tabs.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(lefts[index], strip.top()), vec2(width, HEIGHT));
        let response = ui.interact(rect, Id::new(("studydesk.tab", index)), Sense::click());
        let selected = index == selected_index;
        let hover = motion::tween(
            ui,
            response.id.with("hover"),
            f32::from(u8::from(response.hovered() && !selected)),
            0.2,
            ease_in_out,
        );
        if hover > 0.0 {
            painter.rect_filled(
                rect.shrink(2.0),
                CornerRadius::same(12),
                theme::palette().accent_soft.gamma_multiply(hover * 0.6),
            );
        }
        responses.push(response);
    }

    painter.rect_filled(
        highlight,
        CornerRadius {
            nw: 14,
            ne: 14,
            sw: 0,
            se: 0,
        },
        theme::palette().surface,
    );
    painter.rect_stroke(
        highlight,
        CornerRadius {
            nw: 14,
            ne: 14,
            sw: 0,
            se: 0,
        },
        Stroke::new(1.0, theme::palette().outline),
        StrokeKind::Inside,
    );

    for (index, tab) in tabs.iter().enumerate() {
        let selected = index == selected_index;
        let emphasis = motion::tween(
            ui,
            responses[index].id.with("emphasis"),
            f32::from(u8::from(selected)),
            0.36,
            ease_in_out,
        );
        let colour = motion::mix(
            theme::palette().ink_soft,
            theme::palette().accent_deep,
            emphasis,
        );
        let galley = ui
            .painter()
            .layout_no_wrap(tab.label.to_string(), font.clone(), colour);

        // Centre the label, and the dot after it, within the tab.
        let dot_space = if tab.marked { DOT + 6.0 } else { 0.0 };
        let content = galley.size().x + dot_space;
        let start_x = lefts[index] + (width - content) / 2.0;
        let text_pos = pos2(start_x, strip.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley.clone(), colour);

        if tab.marked {
            let time = ui.input(|input| input.time) as f32;
            let pulse = 0.5 + 0.5 * (time * 3.0).sin();
            // A gentle pulse needs ~20 frames a second, not every frame.
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(50));
            let centre = pos2(start_x + galley.size().x + 8.0, strip.center().y);
            ui.painter().circle_filled(
                centre,
                3.5 + pulse * 1.2,
                theme::palette().accent.gamma_multiply(0.6 + 0.4 * pulse),
            );
        }

        if responses[index].clicked() && !selected {
            *current = tab.value;
            changed = true;
        }
    }
    changed
}
