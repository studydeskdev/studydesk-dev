//! The building blocks every screen shares: page headers, cards, list rows,
//! icon buttons, segmented controls, progress and empty states. Screens are
//! made of these, so they all line up and move the same way.

use egui::{
    Align, Align2, Color32, CornerRadius, Id, Layout, Rect, Response, Sense, Stroke, Ui, pos2, vec2,
};
use fastframe_fonts::Weight;

use crate::motion::{self, ease_out};
use crate::theme;

/// Vertical rhythm between blocks on a page.
pub const GAP: f32 = 24.0;
/// Height of rows in lists and of single-line controls.
pub const ROW: f32 = 44.0;
/// The widest the page content gets; wider windows centre it.
pub const CONTENT_WIDTH: f32 = 1040.0;

/// Lays `add` out centred, no wider than `max_width`.
pub fn centred<R>(ui: &mut Ui, max_width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let full = ui.available_rect_before_wrap();
    let width = full.width().min(max_width);
    let rect = Rect::from_min_size(
        pos2(full.center().x - width / 2.0, full.top()),
        vec2(width, full.height()),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_width(width);
            add(ui)
        },
    )
    .inner
}

/// The page title, a one-line description, and actions on the right.
pub fn page(ui: &mut Ui, title: &str, subtitle: &str, actions: impl FnOnce(&mut Ui)) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(title)
                    .font(theme::font(Weight::SemiBold, 28.0))
                    .color(theme::palette().ink),
            );
            if !subtitle.is_empty() {
                ui.label(theme::muted(subtitle).size(14.0));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), actions);
    });
    ui.add_space(GAP);
}

/// A single-line text field as tall as the buttons beside it.
pub fn field(text: &mut dyn egui::TextBuffer) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).margin(egui::Margin::symmetric(10, 8))
}

/// A small label above a group of related things.
pub fn section(ui: &mut Ui, title: &str) {
    ui.label(
        egui::RichText::new(title)
            .font(theme::font(Weight::SemiBold, 14.0))
            .color(theme::palette().ink),
    );
    ui.add_space(4.0);
}

/// A card with comfortable padding, as wide as the space it is placed in.
pub fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

/// A list row with a soft hover highlight. The row is as wide as the space
/// it is placed in.
pub fn row(ui: &mut Ui, add: impl FnOnce(&mut Ui)) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
    let hover = motion::tween(
        ui,
        response.id.with("row-hover"),
        f32::from(u8::from(response.hovered())),
        0.12,
        ease_out,
    );
    if hover > 0.0 {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(theme::RADIUS_SMALL),
            theme::hover_fill().gamma_multiply(hover),
        );
    }
    let inner = rect.shrink2(vec2(10.0, 0.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
    );
    add(&mut child);
    response
}

/// A thin hairline between list rows.
pub fn divider(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 0.0, theme::palette().outline);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Close,
    Pencil,
    Left,
    Right,
    Settings,
    Plus,
}

/// A square button with a drawn icon. It gets a soft fill on hover.
pub fn icon_button(ui: &mut Ui, icon: Icon, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    let response = response.on_hover_text(tooltip);
    let hover = motion::tween(
        ui,
        response.id.with("icon-hover"),
        f32::from(u8::from(response.hovered())),
        0.12,
        ease_out,
    );
    if hover > 0.0 {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(theme::RADIUS_SMALL),
            theme::hover_fill().gamma_multiply(hover),
        );
    }
    let colour = motion::mix(theme::palette().ink_soft, theme::palette().ink, hover);
    draw_icon(ui, rect.center(), icon, colour);
    response
}

pub fn draw_icon(ui: &Ui, c: egui::Pos2, icon: Icon, colour: Color32) {
    let stroke = Stroke::new(1.5, colour);
    let painter = ui.painter();
    let s = 5.0;
    match icon {
        Icon::Close => {
            painter.line_segment([c - vec2(s, s), c + vec2(s, s)], stroke);
            painter.line_segment([c - vec2(s, -s), c + vec2(s, -s)], stroke);
        }
        Icon::Pencil => {
            // A diagonal stroke with a short tip at the bottom left.
            painter.line_segment([c + vec2(s, -s), c + vec2(-s * 0.4, s * 0.4)], stroke);
            painter.line_segment([c + vec2(-s * 0.4, s * 0.4), c + vec2(-s, s)], stroke);
        }
        Icon::Left => {
            painter.line_segment([c + vec2(s * 0.5, -s), c + vec2(-s * 0.5, 0.0)], stroke);
            painter.line_segment([c + vec2(-s * 0.5, 0.0), c + vec2(s * 0.5, s)], stroke);
        }
        Icon::Right => {
            painter.line_segment([c + vec2(-s * 0.5, -s), c + vec2(s * 0.5, 0.0)], stroke);
            painter.line_segment([c + vec2(s * 0.5, 0.0), c + vec2(-s * 0.5, s)], stroke);
        }
        Icon::Settings => {
            // Three sliders, each knob at a different place.
            for (row, knob) in [(-4.5, 2.5), (0.0, -3.0), (4.5, 1.0)] {
                painter.line_segment([c + vec2(-7.0, row), c + vec2(7.0, row)], stroke);
                painter.circle_filled(c + vec2(knob, row), 2.2, colour);
            }
        }
        Icon::Plus => {
            painter.line_segment([c - vec2(s, 0.0), c + vec2(s, 0.0)], stroke);
            painter.line_segment([c - vec2(0.0, s), c + vec2(0.0, s)], stroke);
        }
    }
}

/// Options side by side in a grey track, with a raised thumb that slides to
/// the chosen one, like Apple's segmented control. Returns true when the
/// choice changed.
pub fn segmented(ui: &mut Ui, id: Id, labels: &[&str], selected: &mut usize) -> bool {
    let palette = theme::palette();
    let font = theme::font(Weight::Medium, 13.0);
    let widths: Vec<f32> = labels
        .iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(label.to_string(), font.clone(), palette.ink)
                .size()
                .x
                + 28.0
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 4.0;
    let (track, _) = ui.allocate_exact_size(vec2(total, 32.0), Sense::hover());
    ui.painter().rect_filled(
        track,
        CornerRadius::same(theme::RADIUS_SMALL),
        theme::hover_fill(),
    );

    let mut lefts = Vec::with_capacity(labels.len());
    let mut x = track.left() + 2.0;
    for width in &widths {
        lefts.push(x);
        x += width;
    }
    let thumb_left = motion::tween(ui, id.with("thumb-x"), lefts[*selected], 0.22, ease_out);
    let thumb_width = motion::tween(ui, id.with("thumb-w"), widths[*selected], 0.22, ease_out);
    let thumb =
        egui::Rect::from_min_size(pos2(thumb_left, track.top() + 2.0), vec2(thumb_width, 28.0));
    let radius = CornerRadius::same(theme::RADIUS_SMALL - 2);
    ui.painter().add(egui::epaint::RectShape::filled(
        thumb,
        radius,
        palette.surface,
    ));
    ui.painter().rect_stroke(
        thumb,
        radius,
        Stroke::new(1.0, palette.outline),
        egui::StrokeKind::Inside,
    );

    let mut changed = false;
    for (index, label) in labels.iter().enumerate() {
        let rect =
            egui::Rect::from_min_size(pos2(lefts[index], track.top()), vec2(widths[index], 32.0));
        let response = ui.interact(rect, id.with(index), Sense::click());
        let emphasis = motion::tween(
            ui,
            id.with(("emphasis", index)),
            f32::from(u8::from(index == *selected || response.hovered())),
            0.15,
            ease_out,
        );
        let colour = motion::mix(palette.ink_soft, palette.ink, emphasis);
        let galley = ui
            .painter()
            .layout_no_wrap(label.to_string(), font.clone(), colour);
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, colour);
        if response.clicked() && index != *selected {
            *selected = index;
            changed = true;
        }
    }
    changed
}

/// A thin animated bar showing a fraction, with a tint.
pub fn bar(ui: &mut Ui, id: Id, fraction: f32, tint: Color32, width: f32) {
    let shown = motion::tween(ui, id, fraction.clamp(0.0, 1.0), 0.6, ease_out);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(3), theme::hover_fill());
    let filled = egui::Rect::from_min_size(rect.min, vec2(rect.width() * shown, rect.height()));
    ui.painter()
        .rect_filled(filled, CornerRadius::same(3), tint);
}

/// A centred message for a screen with nothing on it yet.
pub fn empty(ui: &mut Ui, title: &str, body: &str) {
    ui.add_space(28.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(theme::RADIUS_SMALL),
            theme::hover_fill(),
        );
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(theme::RADIUS_SMALL),
            Stroke::new(1.0, theme::palette().outline),
            egui::StrokeKind::Inside,
        );
        draw_icon(ui, rect.center(), Icon::Plus, theme::palette().ink_soft);
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new(title)
                .font(theme::font(Weight::SemiBold, 15.0))
                .color(theme::palette().ink),
        );
        ui.label(theme::muted(body).size(13.5));
    });
    ui.add_space(28.0);
}

/// A label on the left and a control on the right, as in a settings list.
pub fn setting(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(ROW);
        ui.label(egui::RichText::new(label).size(14.0));
        ui.with_layout(Layout::right_to_left(Align::Center), add);
    });
}

/// A big number with its caption, for summaries.
pub fn figure(ui: &mut Ui, caption: &str, value: &str) {
    figure_tinted(ui, caption, value, theme::palette().ink);
}

/// A [`figure`] whose number is in `colour`, such as red when overspent.
pub fn figure_tinted(ui: &mut Ui, caption: &str, value: &str, colour: Color32) {
    ui.vertical(|ui| {
        ui.label(theme::muted(caption).size(13.0));
        ui.label(
            egui::RichText::new(value)
                .font(theme::font(Weight::SemiBold, 26.0))
                .color(colour),
        );
    });
}

/// Why a form could not be saved, shown inside the form itself.
pub fn form_error(ui: &mut Ui, error: Option<&str>) {
    if let Some(error) = error {
        ui.add_space(8.0);
        ui.colored_label(theme::palette().danger, error);
    }
}

/// A floating form, centred over the window.
pub fn form_window(title: &str) -> egui::Window<'_> {
    egui::Window::new(egui::RichText::new(title).font(theme::font(Weight::SemiBold, 16.0)))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .default_width(380.0)
}

/// `part` as a fraction of `whole`, or zero when there is no whole.
pub fn ratio(part: f64, whole: f64) -> f32 {
    if whole <= 0.0 {
        0.0
    } else {
        (part / whole) as f32
    }
}
