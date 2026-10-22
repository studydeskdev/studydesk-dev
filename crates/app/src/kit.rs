//! The building blocks every screen shares: page headers, cards, list rows,
//! icon buttons, segmented controls, progress and empty states. Screens are
//! made of these, so they all line up and move the same way.

use chrono::{Datelike, Duration, Local, NaiveDate, NaiveTime, Timelike};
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

/// A card for a list of [`row`]s: less padding, since rows bring their own.
pub fn list_card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    theme::card()
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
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

// ----- dates, times and confirmation -----

/// A field showing a date. Clicking it opens a month calendar; picking a day
/// closes it. Returns true when the date changed.
pub fn date_field(ui: &mut Ui, date: &mut NaiveDate) -> bool {
    let response = field_button(ui, &date.format("%a %-d %b %Y").to_string(), 180.0);
    let popup_id = egui::Popup::default_response_id(&response);
    let mut changed = false;
    egui::Popup::from_toggle_button_response(&response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            if calendar(ui, response.id, date) {
                changed = true;
                egui::Popup::close_id(ui.ctx(), popup_id);
            }
        });
    changed
}

/// A field-shaped button with text in it, for pickers.
fn field_button(ui: &mut Ui, text: &str, width: f32) -> Response {
    let palette = theme::palette();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let hover = motion::tween(
        ui,
        response.id.with("hover"),
        f32::from(u8::from(response.hovered())),
        0.12,
        ease_out,
    );
    ui.painter().rect(
        rect,
        CornerRadius::same(theme::RADIUS_SMALL),
        palette.field,
        Stroke::new(
            1.0,
            motion::mix(palette.outline, palette.ink_soft, 0.6 * hover),
        ),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.left_center() + vec2(10.0, 0.0),
        Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(14.0),
        palette.ink,
    );
    response
}

/// A month of days to pick from, with arrows to change month. Returns true
/// when a day was picked.
fn calendar(ui: &mut Ui, id: Id, date: &mut NaiveDate) -> bool {
    const CELL: f32 = 34.0;
    let palette = theme::palette();
    let month_id = id.with("calendar-month");
    let first_of = |day: NaiveDate| day.with_day(1).unwrap_or(day);
    let mut month: NaiveDate = ui
        .data(|data| data.get_temp(month_id))
        .unwrap_or_else(|| first_of(*date));

    ui.set_width(CELL * 7.0);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(month.format("%B %Y").to_string())
                .font(theme::font(Weight::SemiBold, 14.0)),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, Icon::Right, "Next month").clicked() {
                month = first_of(month + Duration::days(32));
            }
            if icon_button(ui, Icon::Left, "Previous month").clicked() {
                month = first_of(month - Duration::days(1));
            }
        });
    });
    ui.data_mut(|data| data.insert_temp(month_id, month));

    let (heading, _) = ui.allocate_exact_size(vec2(CELL * 7.0, 20.0), Sense::hover());
    for (index, name) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
        ui.painter().text(
            pos2(
                heading.left() + CELL * (index as f32 + 0.5),
                heading.center().y,
            ),
            Align2::CENTER_CENTER,
            *name,
            theme::font(Weight::Medium, 11.0),
            palette.ink_soft,
        );
    }

    let today = Local::now().date_naive();
    let lead = i64::from(month.weekday().num_days_from_monday());
    let start = month - Duration::days(lead);
    let (grid, _) = ui.allocate_exact_size(vec2(CELL * 7.0, CELL * 6.0), Sense::hover());
    let mut picked = false;
    for cell in 0..42 {
        let day = start + Duration::days(cell);
        let (row, column) = (cell / 7, cell % 7);
        let rect = Rect::from_min_size(
            pos2(
                grid.left() + column as f32 * CELL,
                grid.top() + row as f32 * CELL,
            ),
            vec2(CELL, CELL),
        );
        let response = ui.interact(rect, id.with(("calendar-day", cell)), Sense::click());
        let selected = day == *date;
        if selected {
            ui.painter()
                .circle_filled(rect.center(), CELL / 2.0 - 3.0, palette.accent);
        } else if response.hovered() {
            ui.painter()
                .circle_filled(rect.center(), CELL / 2.0 - 3.0, theme::hover_fill());
        }
        let colour = if selected {
            palette.on_accent
        } else if day == today {
            palette.accent
        } else if day.month() != month.month() {
            palette.ink_soft.gamma_multiply(0.5)
        } else {
            palette.ink
        };
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            day.day().to_string(),
            theme::font(Weight::Medium, 13.0),
            colour,
        );
        if response.clicked() {
            *date = day;
            picked = true;
        }
    }
    picked
}

/// Hours and minutes side by side, dragged or typed. Returns true when the
/// time changed.
pub fn time_field(ui: &mut Ui, time: &mut NaiveTime) -> bool {
    let mut hour = time.hour();
    let mut minute = time.minute();
    let two_digits = |value: f64, _| format!("{:02}", value as u32);
    // Always hours then minutes, even inside a right-to-left row.
    let changed = ui
        .allocate_ui_with_layout(
            vec2(92.0, 34.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let hours = ui.add(
                    egui::DragValue::new(&mut hour)
                        .range(0..=23)
                        .speed(0.1)
                        .custom_formatter(two_digits),
                );
                ui.label(theme::muted(":"));
                let minutes = ui.add(
                    egui::DragValue::new(&mut minute)
                        .range(0..=59)
                        .speed(0.25)
                        .custom_formatter(two_digits),
                );
                hours.changed() || minutes.changed()
            },
        )
        .inner;
    if changed && let Some(new) = NaiveTime::from_hms_opt(hour, minute, 0) {
        *time = new;
    }
    changed
}

/// A centred dialog over a dimmed window that asks before something cannot
/// be undone. `Some(true)` when confirmed, `Some(false)` when cancelled
/// (also by Escape or clicking outside), `None` while it is still open.
pub fn confirm(ctx: &egui::Context, id: Id, title: &str, body: &str, action: &str) -> Option<bool> {
    let palette = theme::palette();
    let mut choice = None;
    let modal = egui::Modal::new(id)
        .backdrop_color(Color32::from_black_alpha(if palette.dark {
            140
        } else {
            70
        }))
        .frame(
            egui::Frame::NONE
                .fill(palette.surface)
                .stroke(Stroke::new(1.0, palette.outline))
                .corner_radius(theme::RADIUS)
                .shadow(ctx.global_style().visuals.window_shadow)
                .inner_margin(egui::Margin::same(24)),
        )
        .show(ctx, |ui| {
            ui.set_width(340.0);
            ui.label(
                egui::RichText::new(title)
                    .font(theme::font(Weight::SemiBold, 16.0))
                    .color(palette.ink),
            );
            ui.add_space(4.0);
            ui.label(theme::muted(body));
            ui.add_space(20.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(crate::widgets::danger(action)).clicked() {
                    choice = Some(true);
                }
                if ui.add(crate::widgets::secondary("Cancel")).clicked() {
                    choice = Some(false);
                }
            });
        });
    if choice.is_none() && modal.should_close() {
        choice = Some(false);
    }
    choice
}

/// An on/off switch, as in Apple's settings. Returns its response, changed
/// when flipped.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let palette = theme::palette();
    let (rect, mut response) = ui.allocate_exact_size(vec2(38.0, 22.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = motion::tween(
        ui,
        response.id.with("toggle"),
        f32::from(u8::from(*on)),
        0.18,
        ease_out,
    );
    let off = motion::mix(palette.card, palette.ink, 0.16);
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(11),
        motion::mix(off, palette.accent, t),
    );
    let x = rect.left() + 11.0 + (rect.width() - 22.0) * t;
    let knob = pos2(x, rect.center().y);
    ui.painter()
        .circle_filled(knob + vec2(0.0, 1.0), 9.0, Color32::from_black_alpha(30));
    ui.painter().circle_filled(knob, 9.0, Color32::WHITE);
    response
}

/// A round box to tick something off, as in Apple's Reminders. Returns its
/// response, changed when ticked or unticked.
pub fn check(ui: &mut Ui, done: &mut bool) -> Response {
    let palette = theme::palette();
    let (rect, mut response) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    if response.clicked() {
        *done = !*done;
        response.mark_changed();
    }
    let t = motion::tween(
        ui,
        response.id.with("check"),
        f32::from(u8::from(*done)),
        0.15,
        ease_out,
    );
    let centre = rect.center();
    let ring = if response.hovered() {
        palette.ink
    } else {
        palette.ink_soft
    };
    if t < 1.0 {
        ui.painter()
            .circle_stroke(centre, 9.0, Stroke::new(1.5, ring.gamma_multiply(1.0 - t)));
    }
    if t > 0.0 {
        ui.painter()
            .circle_filled(centre, 9.5, palette.accent.gamma_multiply(t));
        let tick = Stroke::new(1.8, Color32::WHITE.gamma_multiply(t));
        ui.painter()
            .line_segment([centre + vec2(-4.0, 0.2), centre + vec2(-1.2, 3.0)], tick);
        ui.painter()
            .line_segment([centre + vec2(-1.2, 3.0), centre + vec2(4.2, -3.2)], tick);
    }
    response
}
