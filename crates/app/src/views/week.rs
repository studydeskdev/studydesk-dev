//! A week grid drawn with the painter, in the manner of Apple's Calendar:
//! one column per day, tinted blocks placed by their times and set side by
//! side where they overlap, and a red line at the current time.

use chrono::{Duration, Local, NaiveDate, NaiveDateTime};
use egui::{Align2, Color32, CornerRadius, Rect, Sense, Stroke, pos2, vec2};
use fastframe_fonts::Weight;
use studydesk_core::availability::{Interval, lanes};

use crate::theme;

pub struct Block {
    pub interval: Interval,
    pub colour: Color32,
    pub label: String,
    /// A second line, such as the time and room, shown when there is room.
    pub detail: String,
}

const GUTTER: f32 = 52.0;
const HEADER: f32 = 30.0;
const FOOTER: f32 = 8.0;

/// Draws `days` columns from `first`, between `hours` (start and end hour).
/// `tasks_due` counts open tasks due on a day, shown as a badge in its
/// column.
pub fn draw(
    ui: &mut egui::Ui,
    first: NaiveDate,
    days: i64,
    hours: (u32, u32),
    blocks: &[Block],
    tasks_due: &[(NaiveDate, usize)],
    height: f32,
) {
    let palette = theme::palette();
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(outer);
    let grid = Rect::from_min_max(
        pos2(outer.left() + GUTTER, outer.top() + HEADER),
        pos2(outer.right(), outer.bottom() - FOOTER),
    );
    let column_width = grid.width() / days as f32;
    let now = Local::now().naive_local();
    let today = now.date();
    let (start_hour, end_hour) = hours;
    let line = Stroke::new(1.0, palette.outline);

    for hour in start_hour..=end_hour {
        let y = grid.top()
            + (hour - start_hour) as f32 / (end_hour - start_hour).max(1) as f32 * grid.height();
        painter.line_segment([pos2(grid.left(), y), pos2(grid.right(), y)], line);
        painter.text(
            pos2(outer.left() + GUTTER - 10.0, y),
            Align2::RIGHT_CENTER,
            format!("{hour:02}:00"),
            theme::mono(10.5),
            palette.ink_soft,
        );
    }

    for day in 0..days {
        let date = first + Duration::days(day);
        let Some((day_start, day_end)) = day_bounds(date, hours) else {
            continue;
        };
        let column = Rect::from_min_max(
            pos2(grid.left() + day as f32 * column_width, grid.top()),
            pos2(grid.left() + (day + 1) as f32 * column_width, grid.bottom()),
        );
        day_heading(
            &painter,
            column.center().x,
            outer.top() + 4.0,
            date,
            date == today,
        );
        if let Some((_, count)) = tasks_due.iter().find(|(day, _)| *day == date) {
            task_badge(ui, column, *count);
        }
        if day > 0 {
            painter.line_segment(
                [
                    pos2(column.left(), grid.top()),
                    pos2(column.left(), grid.bottom()),
                ],
                line,
            );
        }

        let span = Interval {
            start: day_start,
            end: day_end,
        };
        let to_y = |time: NaiveDateTime| {
            let total = (day_end - day_start).num_minutes().max(1) as f32;
            let offset = (time - day_start).num_minutes().clamp(0, total as i64) as f32;
            grid.top() + offset / total * grid.height()
        };

        let visible: Vec<(&Block, Interval)> = blocks
            .iter()
            .filter_map(|block| span.overlap(&block.interval).map(|part| (block, part)))
            .collect();
        let placed = lanes(&visible.iter().map(|(_, part)| *part).collect::<Vec<_>>());
        for ((block, part), (lane, lane_count)) in visible.iter().zip(placed) {
            let lane_width = (column.width() - 4.0) / lane_count as f32;
            let left = column.left() + 2.0 + lane as f32 * lane_width;
            let top = to_y(part.start) + 1.0;
            let bottom = (to_y(part.end) - 1.0).max(top + 6.0);
            let rect =
                Rect::from_min_max(pos2(left + 1.0, top), pos2(left + lane_width - 1.0, bottom));
            draw_block(ui, rect, block);
        }

        if date == today && now >= day_start && now <= day_end {
            let y = to_y(now);
            let red = palette.danger;
            painter.line_segment(
                [pos2(column.left(), y), pos2(column.right(), y)],
                Stroke::new(1.5, red),
            );
            painter.circle_filled(pos2(column.left(), y), 4.0, red);
        }
    }
}

/// "Mon 19" over its column; today's number sits in an accent circle.
fn day_heading(painter: &egui::Painter, x: f32, top: f32, date: NaiveDate, today: bool) {
    let palette = theme::palette();
    let name = date.format("%a").to_string();
    let number = date.format("%-d").to_string();
    let font = theme::font(Weight::Medium, 12.0);
    let name_galley = painter.layout_no_wrap(name, font.clone(), palette.ink_soft);
    let number_galley = painter.layout_no_wrap(
        number,
        theme::font(Weight::SemiBold, 12.0),
        if today {
            palette.on_accent
        } else {
            palette.ink
        },
    );
    let gap = 6.0;
    let total = name_galley.size().x + gap + number_galley.size().x.max(18.0);
    let left = x - total / 2.0;
    let centre_y = top + 10.0;
    painter.galley(
        pos2(left, centre_y - name_galley.size().y / 2.0),
        name_galley.clone(),
        palette.ink_soft,
    );
    let number_centre = pos2(
        left + name_galley.size().x + gap + number_galley.size().x.max(18.0) / 2.0,
        centre_y,
    );
    if today {
        painter.circle_filled(number_centre, 10.0, palette.accent);
    }
    painter.galley(
        number_centre - number_galley.size() / 2.0,
        number_galley,
        palette.ink,
    );
}

/// A small pill at the top of a column saying how many tasks are due.
fn task_badge(ui: &egui::Ui, column: Rect, count: usize) {
    let palette = theme::palette();
    let text = if count == 1 {
        "1 task".to_string()
    } else {
        format!("{count} tasks")
    };
    let galley =
        ui.painter()
            .layout_no_wrap(text, theme::font(Weight::Medium, 10.0), palette.accent_deep);
    let size = galley.size() + vec2(10.0, 4.0);
    let rect = Rect::from_min_size(
        pos2(column.center().x - size.x / 2.0, column.top() + 3.0),
        size,
    );
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), palette.accent_soft);
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        palette.accent_deep,
    );
}

/// A tinted block with a solid bar down its left side, its title, and its
/// detail when it is tall enough.
fn draw_block(ui: &egui::Ui, rect: Rect, block: &Block) {
    let palette = theme::palette();
    let painter = ui.painter_at(rect);
    let radius = CornerRadius::same(6);
    let tint = if palette.dark { 0.28 } else { 0.16 };
    painter.rect_filled(rect, radius, block.colour.gamma_multiply(tint));
    painter.rect_filled(
        Rect::from_min_size(rect.min, vec2(3.0, rect.height())),
        CornerRadius {
            nw: 6,
            sw: 6,
            ne: 0,
            se: 0,
        },
        block.colour,
    );
    if rect.height() < 14.0 {
        return;
    }
    let text_left = rect.left() + 8.0;
    painter.text(
        pos2(text_left, rect.top() + 3.0),
        Align2::LEFT_TOP,
        &block.label,
        theme::font(Weight::SemiBold, 11.5),
        palette.ink,
    );
    if rect.height() >= 34.0 && !block.detail.is_empty() {
        painter.text(
            pos2(text_left, rect.top() + 18.0),
            Align2::LEFT_TOP,
            &block.detail,
            theme::font(Weight::Regular, 10.5),
            palette.ink_soft,
        );
    }
}

/// The first and last moment a column shows. An end hour of 24 is the next
/// midnight.
fn day_bounds(date: NaiveDate, (start, end): (u32, u32)) -> Option<(NaiveDateTime, NaiveDateTime)> {
    let last = if end >= 24 {
        date.succ_opt()?.and_hms_opt(0, 0, 0)?
    } else {
        date.and_hms_opt(end, 0, 0)?
    };
    Some((date.and_hms_opt(start, 0, 0)?, last))
}
