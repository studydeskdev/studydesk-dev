//! A week grid drawn with the painter: one column per day, blocks placed by
//! their times. Used by the schedule.

use chrono::{Duration, NaiveDate, NaiveDateTime};
use egui::{Align2, Color32, FontId, Rect, Sense, Stroke, pos2, vec2};
use studydesk_core::availability::{Interval, intersect};

use crate::theme;

pub struct Block {
    pub interval: Interval,
    pub colour: Color32,
    pub label: String,
}

const GUTTER: f32 = 48.0;
const HEADER: f32 = 24.0;

/// Draws `days` columns from `first`, between `hours` (start and end hour).
/// `free` is shaded green behind the blocks.
pub fn draw(
    ui: &mut egui::Ui,
    first: NaiveDate,
    days: i64,
    hours: (u32, u32),
    blocks: &[Block],
    free: &[Interval],
    height: f32,
) {
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(outer);
    let grid = Rect::from_min_max(pos2(outer.left() + GUTTER, outer.top() + HEADER), outer.max);
    let column_width = grid.width() / days as f32;
    let today = chrono::Local::now().date_naive();
    let (start_hour, end_hour) = hours;
    let line = Stroke::new(1.0, theme::palette().outline);

    for hour in start_hour..=end_hour {
        let y = grid.top()
            + (hour - start_hour) as f32 / (end_hour - start_hour).max(1) as f32 * grid.height();
        painter.line_segment([pos2(grid.left(), y), pos2(grid.right(), y)], line);
        painter.text(
            pos2(outer.left() + GUTTER - 8.0, y),
            Align2::RIGHT_CENTER,
            format!("{hour:02}:00"),
            FontId::proportional(11.0),
            theme::palette().ink_soft,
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
        let heading_colour = if date == today {
            theme::palette().accent
        } else {
            theme::palette().ink_soft
        };
        painter.text(
            pos2(column.center().x, outer.top() + 4.0),
            Align2::CENTER_TOP,
            date.format("%a %d").to_string(),
            FontId::proportional(12.0),
            heading_colour,
        );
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

        for slot in free {
            if let Some(visible) = intersect(&[span], &[*slot]).first() {
                painter.rect_filled(
                    Rect::from_min_max(
                        pos2(column.left() + 1.0, to_y(visible.start)),
                        pos2(column.right() - 1.0, to_y(visible.end)),
                    ),
                    4.0,
                    theme::palette().free.gamma_multiply(0.28),
                );
            }
        }

        for block in blocks {
            let Some(visible) = intersect(&[span], &[block.interval]).first().copied() else {
                continue;
            };
            let rect = Rect::from_min_max(
                pos2(column.left() + 3.0, to_y(visible.start)),
                pos2(
                    column.right() - 3.0,
                    to_y(visible.end).max(to_y(visible.start) + 4.0),
                ),
            );
            painter.rect_filled(rect, 8.0, block.colour.gamma_multiply(0.75));
            if rect.height() >= 16.0 {
                painter.text(
                    rect.left_top() + vec2(6.0, 4.0),
                    Align2::LEFT_TOP,
                    &block.label,
                    FontId::proportional(11.0),
                    theme::palette().ink,
                );
            }
        }
    }
}

fn day_bounds(date: NaiveDate, (start, end): (u32, u32)) -> Option<(NaiveDateTime, NaiveDateTime)> {
    Some((date.and_hms_opt(start, 0, 0)?, date.and_hms_opt(end, 0, 0)?))
}
