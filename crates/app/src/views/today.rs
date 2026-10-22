//! The day at a glance: what is on now or next, today's classes, focus
//! against the daily goal, what is due soon, and the month's money.

use std::f32::consts::{FRAC_PI_2, TAU};

use chrono::{Duration, Local, NaiveDateTime, Timelike};
use egui::{Align, Id, Layout, Sense, Shape, Stroke, vec2};
use fastframe_fonts::Weight;
use studydesk_core::dates::relative_day;
use studydesk_core::schedule::{self, Occurrence, Source};
use studydesk_core::spending;
use studydesk_core::tasks::{self, Group, Task};

use crate::kit;
use crate::motion;
use crate::state::{AppState, Tab};
use crate::theme;
use crate::widgets;

const EXAM_COLOUR: &str = "#FF453A";
/// How far ahead exams count as due soon.
const EXAMS_AHEAD_DAYS: i64 = 14;

#[derive(Default)]
pub struct Today;

impl Today {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let now = Local::now().naive_local();
        kit::page(
            ui,
            greeting(now),
            &now.format("%A %-d %B").to_string(),
            |_| {},
        );

        let found = schedule::occurrences(&app.cache.classes, &app.cache.one_offs, now.date(), 8);
        ui.columns(2, |columns| {
            let left = &mut columns[0];
            kit::card(left, |ui| next_up(ui, app, &found, now));
            left.add_space(kit::GAP / 2.0);
            kit::card(left, |ui| todays_classes(ui, app, &found, now));

            let right = &mut columns[1];
            kit::card(right, |ui| focus(ui, app));
            right.add_space(kit::GAP / 2.0);
            kit::card(right, |ui| due_soon(ui, app, now));
            right.add_space(kit::GAP / 2.0);
            kit::card(right, |ui| money(ui, app));
        });
    }
}

fn greeting(now: NaiveDateTime) -> &'static str {
    match now.hour() {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

/// What an occurrence is called, its colour and where it is.
fn describe(app: &AppState, occurrence: &Occurrence) -> (String, egui::Color32, String) {
    match occurrence.source {
        Source::Class(index) => {
            let class = &app.cache.classes[index];
            (
                class.title.clone(),
                theme::colour_from_hex(&class.colour),
                class.room.clone(),
            )
        }
        Source::OneOff(index) => (
            app.cache.one_offs[index].title.clone(),
            theme::colour_from_hex(EXAM_COLOUR),
            String::new(),
        ),
    }
}

/// "Today", "Tomorrow", a weekday within the week, or further out "In 9
/// days".
fn day_name(when: NaiveDateTime, now: NaiveDateTime) -> String {
    let days = (when.date() - now.date()).num_days();
    if (2..7).contains(&days) {
        when.format("%A").to_string()
    } else {
        relative_day(when.date(), now.date())
    }
}

/// "in 45 min", "in 2 h 5 min", "in 3 days".
fn until(from: NaiveDateTime, to: NaiveDateTime) -> String {
    let minutes = (to - from).num_minutes().max(0);
    match minutes {
        0 => "now".into(),
        1..=59 => format!("in {minutes} min"),
        60..=1439 if minutes % 60 == 0 => format!("in {} h", minutes / 60),
        60..=1439 => format!("in {} h {} min", minutes / 60, minutes % 60),
        _ => format!("in {} days", (minutes + 720) / 1440),
    }
}

fn next_up(ui: &mut egui::Ui, app: &AppState, found: &[Occurrence], now: NaiveDateTime) {
    let current = found
        .iter()
        .find(|occurrence| occurrence.interval.start <= now && now < occurrence.interval.end);
    let next = found
        .iter()
        .find(|occurrence| occurrence.interval.start > now);
    let Some((label, occurrence)) = current
        .map(|occurrence| ("Now", occurrence))
        .or(next.map(|occurrence| ("Next", occurrence)))
    else {
        kit::section(ui, "Next up");
        ui.label(theme::muted("Nothing on the calendar this week."));
        return;
    };
    let (title, colour, room) = describe(app, occurrence);
    let interval = occurrence.interval;

    ui.horizontal(|ui| {
        let palette = theme::palette();
        let galley = ui.painter().layout_no_wrap(
            label.to_string(),
            theme::font(Weight::SemiBold, 11.0),
            palette.on_accent,
        );
        let (pill, _) = ui.allocate_exact_size(galley.size() + vec2(14.0, 6.0), Sense::hover());
        let fill = if label == "Now" {
            palette.danger
        } else {
            palette.accent
        };
        ui.painter()
            .rect_filled(pill, egui::CornerRadius::same(10), fill);
        ui.painter().galley(
            pill.center() - galley.size() / 2.0,
            galley,
            palette.on_accent,
        );
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let (bar, _) = ui.allocate_exact_size(vec2(4.0, 26.0), Sense::hover());
        ui.painter()
            .rect_filled(bar, egui::CornerRadius::same(2), colour);
        ui.label(
            egui::RichText::new(title)
                .font(theme::font(Weight::SemiBold, 22.0))
                .color(theme::palette().ink),
        );
    });
    let place = if room.is_empty() {
        String::new()
    } else {
        format!(" · {room}")
    };
    let detail = if label == "Now" {
        format!("Until {}{place}", interval.end.format("%H:%M"))
    } else {
        let at = interval.start.format("%H:%M");
        if interval.start.date() == now.date() {
            // Later today: how long until it starts says the most.
            format!("At {at}{place} · {}", until(now, interval.start))
        } else {
            format!("{} at {at}{place}", day_name(interval.start, now))
        }
    };
    ui.label(theme::muted(detail));
    if label == "Now" {
        ui.add_space(8.0);
        let total = (interval.end - interval.start).num_seconds().max(1) as f32;
        let done = (now - interval.start).num_seconds() as f32 / total;
        kit::bar(ui, Id::new("today.now"), done, colour, ui.available_width());
        // And what comes after it.
        if let Some(then) = next {
            let (title, _, _) = describe(app, then);
            ui.add_space(8.0);
            ui.label(
                theme::muted(format!(
                    "Then {title} · {} at {}",
                    day_name(then.interval.start, now),
                    then.interval.start.format("%H:%M")
                ))
                .size(12.5),
            );
        }
    }
}

fn todays_classes(ui: &mut egui::Ui, app: &AppState, found: &[Occurrence], now: NaiveDateTime) {
    kit::section(ui, "Today");
    let today: Vec<&Occurrence> = found
        .iter()
        .filter(|occurrence| occurrence.interval.start.date() == now.date())
        .collect();
    if today.is_empty() {
        ui.label(theme::muted("No classes today."));
        return;
    }
    for occurrence in today {
        let (title, colour, room) = describe(app, occurrence);
        let past = occurrence.interval.end <= now;
        ui.scope(|ui| {
            if past {
                ui.set_opacity(0.45);
            }
            ui.horizontal(|ui| {
                ui.set_min_height(36.0);
                ui.label(
                    egui::RichText::new(occurrence.interval.start.format("%H:%M").to_string())
                        .font(theme::mono(12.5))
                        .color(theme::palette().ink_soft),
                );
                let (bar, _) = ui.allocate_exact_size(vec2(3.0, 28.0), Sense::hover());
                ui.painter()
                    .rect_filled(bar, egui::CornerRadius::same(2), colour);
                ui.vertical(|ui| {
                    ui.label(title);
                    let place = if room.is_empty() {
                        String::new()
                    } else {
                        format!(" · {room}")
                    };
                    ui.label(
                        theme::muted(format!(
                            "{}–{}{place}",
                            occurrence.interval.start.format("%H:%M"),
                            occurrence.interval.end.format("%H:%M")
                        ))
                        .size(12.0),
                    );
                });
            });
        });
    }
}

fn focus(ui: &mut egui::Ui, app: &mut AppState) {
    kit::section(ui, "Focus");
    let today: u32 = app
        .cache
        .today_minutes
        .iter()
        .map(|(_, minutes)| minutes)
        .sum();
    let goal = app.daily_goal.max(1);
    ui.horizontal(|ui| {
        goal_ring(ui, today as f32 / goal as f32);
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(format!("{today} of {goal} min"))
                    .font(theme::font(Weight::SemiBold, 18.0))
                    .color(theme::palette().ink),
            );
            let streak = match app.cache.streak {
                0 => "No streak yet".to_string(),
                1 => "1 day streak".to_string(),
                days => format!("{days} day streak"),
            };
            ui.label(theme::muted(streak));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let label = if app.timer.running() {
                    "Pause"
                } else {
                    "Start focus"
                };
                if ui.add(widgets::accent(label)).clicked() {
                    app.toggle_timer();
                }
                if ui.add(widgets::chip("Open Focus")).clicked() {
                    app.tab = Tab::Pomodoro;
                }
            });
        });
    });
}

/// A small ring that fills as the day's focus nears the goal.
fn goal_ring(ui: &mut egui::Ui, fraction: f32) {
    const SIZE: f32 = 76.0;
    const WIDTH: f32 = 7.0;
    let palette = theme::palette();
    let shown = motion::tween(
        ui,
        Id::new("today.ring"),
        fraction.clamp(0.0, 1.0),
        0.8,
        motion::ease_out,
    );
    let (rect, _) = ui.allocate_exact_size(vec2(SIZE, SIZE), Sense::hover());
    let centre = rect.center();
    let radius = SIZE / 2.0 - WIDTH;
    ui.painter()
        .circle_stroke(centre, radius, Stroke::new(WIDTH, theme::hover_fill()));
    if shown > 0.0 {
        let colour = if fraction >= 1.0 {
            palette.free
        } else {
            palette.accent
        };
        let steps = 90;
        let points: Vec<egui::Pos2> = (0..=steps)
            .map(|step| {
                let angle = -FRAC_PI_2 + TAU * shown * step as f32 / steps as f32;
                centre + vec2(angle.cos(), angle.sin()) * radius
            })
            .collect();
        ui.painter()
            .add(Shape::line(points, Stroke::new(WIDTH, colour)));
    }
    ui.painter().text(
        centre,
        egui::Align2::CENTER_CENTER,
        format!("{}%", (fraction * 100.0).round() as u32),
        theme::mono(13.0),
        palette.ink,
    );
}

fn due_soon(ui: &mut egui::Ui, app: &mut AppState, now: NaiveDateTime) {
    ui.horizontal(|ui| {
        kit::section(ui, "Due soon");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add(widgets::chip("All tasks")).clicked() {
                app.tab = Tab::Tasks;
            }
        });
    });
    let today = now.date();
    let tasks: Vec<Task> = app
        .cache
        .tasks
        .iter()
        .filter(|task| matches!(Group::of(task, today), Group::Overdue | Group::Today))
        .cloned()
        .collect();
    let exams: Vec<_> = app
        .cache
        .one_offs
        .iter()
        .filter(|item| {
            !item.done && item.end >= now && item.start <= now + Duration::days(EXAMS_AHEAD_DAYS)
        })
        .cloned()
        .collect();
    if tasks.is_empty() && exams.is_empty() {
        ui.label(theme::muted("Nothing due soon."));
        return;
    }

    let mut ticked = None;
    for task in &tasks {
        ui.horizontal(|ui| {
            let mut done = task.done;
            if kit::check(ui, &mut done).changed() {
                ticked = Some((task.clone(), done));
            }
            ui.label(&task.title);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let overdue = task.due.is_some_and(|due| due < today);
                let text = task
                    .due
                    .map_or(String::new(), |due| relative_day(due, today));
                let colour = if overdue {
                    theme::palette().danger
                } else {
                    theme::palette().ink_soft
                };
                ui.label(egui::RichText::new(text).size(12.5).color(colour));
            });
        });
    }
    for item in &exams {
        ui.horizontal(|ui| {
            // As wide as a checkbox, so titles line up with the tasks above.
            let (dot, _) = ui.allocate_exact_size(vec2(32.0, 18.0), Sense::hover());
            ui.painter()
                .circle_filled(dot.center(), 4.0, theme::colour_from_hex(EXAM_COLOUR));
            ui.label(&item.title);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    theme::muted(format!(
                        "{} {}",
                        relative_day(item.start.date(), today),
                        item.start.format("%H:%M")
                    ))
                    .size(12.5),
                );
            });
        });
    }
    if let Some((mut task, done)) = ticked {
        if let Err(error) = tasks::set_done(&app.db, &mut task, done) {
            app.report("Could not save the task", error);
        }
        app.reload_tasks();
    }
}

fn money(ui: &mut egui::Ui, app: &mut AppState) {
    ui.horizontal(|ui| {
        kit::section(ui, "This month");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add(widgets::chip("Open Spending")).clicked() {
                app.tab = Tab::Spending;
            }
        });
    });
    let spent: i64 = app
        .cache
        .this_month
        .iter()
        .map(|total| total.spent_cents)
        .sum();
    let budget: i64 = app
        .cache
        .this_month
        .iter()
        .filter_map(|total| total.budget_cents)
        .sum();
    kit::figure(ui, "Spent", &spending::format_cents(spent));
    if budget <= 0 {
        ui.label(theme::muted("Set budgets in Spending to see what is left.").size(12.5));
        return;
    }
    ui.add_space(8.0);
    let over = spent > budget;
    let tint = if over {
        theme::palette().danger
    } else {
        theme::palette().accent
    };
    kit::bar(
        ui,
        Id::new("today.budget"),
        kit::ratio(spent as f64, budget as f64),
        tint,
        ui.available_width(),
    );
    ui.add_space(2.0);
    let caption = if over {
        format!("{} over budget", spending::format_cents(spent - budget))
    } else {
        format!(
            "{} left of {}",
            spending::format_cents(budget - spent),
            spending::format_cents(budget)
        )
    };
    let colour = if over {
        theme::palette().danger
    } else {
        theme::palette().ink_soft
    };
    ui.label(egui::RichText::new(caption).size(12.5).color(colour));
}
