//! Browser-style tabs. One highlight, the colour of the sheet, slides and
//! stretches from tab to tab and joins the sheet underneath. The others sit
//! on the background and wake up under the pointer.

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
const PAD: f32 = 18.0;
const HEIGHT: f32 = 40.0;
const DOT: f32 = 10.0;

/// Draws the tabs in a row. Returns true when the selection changed.
pub fn strip<T: Copy + PartialEq>(ui: &mut Ui, tabs: &[Tab<T>], current: &mut T) -> bool {
    let font = FontId::proportional(15.0);
    let galleys: Vec<_> = tabs
        .iter()
        .map(|tab| {
            ui.painter()
                .layout_no_wrap(tab.label.to_string(), font.clone(), theme::INK)
        })
        .collect();
    let widths: Vec<f32> = tabs
        .iter()
        .zip(&galleys)
        .map(|(tab, galley)| galley.size().x + PAD * 2.0 + if tab.marked { DOT + 6.0 } else { 0.0 })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + GAP * (tabs.len().saturating_sub(1)) as f32;

    let (strip, _) = ui.allocate_exact_size(vec2(total, HEIGHT), Sense::hover());
    let mut lefts = Vec::with_capacity(tabs.len());
    let mut x = strip.left();
    for width in &widths {
        lefts.push(x);
        x += width + GAP;
    }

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
    let highlight_width = motion::tween(
        ui,
        slide_id.with("w"),
        widths[selected_index],
        0.42,
        ease_in_out,
    );
    let highlight = Rect::from_min_size(
        pos2(highlight_left, strip.top()),
        vec2(highlight_width, HEIGHT),
    );

    let painter = ui.painter().clone();
    let mut changed = false;
    let mut responses = Vec::with_capacity(tabs.len());
    for index in 0..tabs.len() {
        let rect =
            Rect::from_min_size(pos2(lefts[index], strip.top()), vec2(widths[index], HEIGHT));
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
                theme::ROSE_SOFT.gamma_multiply(hover * 0.6),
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
        theme::SURFACE,
    );
    painter.rect_stroke(
        highlight,
        CornerRadius {
            nw: 14,
            ne: 14,
            sw: 0,
            se: 0,
        },
        Stroke::new(1.0, theme::OUTLINE),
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
        let colour = motion::mix(theme::INK_SOFT, theme::ROSE_DEEP, emphasis);
        let galley = ui
            .painter()
            .layout_no_wrap(tab.label.to_string(), font.clone(), colour);
        let text_left = lefts[index] + PAD;
        let text_pos = pos2(text_left, strip.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley.clone(), colour);

        if tab.marked {
            let time = ui.input(|input| input.time) as f32;
            let pulse = 0.5 + 0.5 * (time * 3.0).sin();
            ui.ctx().request_repaint();
            let centre = pos2(text_left + galley.size().x + 8.0, strip.center().y);
            ui.painter().circle_filled(
                centre,
                3.5 + pulse * 1.2,
                theme::ROSE.gamma_multiply(0.6 + 0.4 * pulse),
            );
        }

        if responses[index].clicked() && !selected {
            *current = tab.value;
            changed = true;
        }
    }
    changed
}
