use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

use egui::{Align, Align2, Id, Layout, Pos2, Sense, Shape, Stroke, vec2};
use studydesk_core::pomodoro::{Phase, Settings};

use crate::kit;
use crate::motion;
use crate::state::AppState;
use crate::theme;
use crate::widgets;

const RING: f32 = 280.0;
const RING_WIDTH: f32 = 8.0;
const COLUMN: f32 = 560.0;

#[derive(Default)]
pub struct Pomodoro {
    durations_open: bool,
}

impl Pomodoro {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::page(ui, "Focus", "", |ui| {
            if ui.add(widgets::secondary("Focus settings")).clicked() {
                self.durations_open = true;
            }
        });

        ui.vertical_centered(|ui| {
            ui.set_max_width(COLUMN);
            self.timer(ui, app);
            ui.add_space(kit::GAP * 1.5);
            ui.with_layout(Layout::top_down(Align::Min), |ui| self.stats(ui, app));
        });

        ui.vertical_centered(|ui| {
            ui.set_max_width(COLUMN);
            ui.add_space(kit::GAP);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                kit::card(ui, |ui| heatmap(ui, app));
            });
        });

        self.durations_window(ui, app);
    }

    fn timer(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        // The phase names the ring, then the ring carries the time.
        let (phase, phase_colour) = match app.timer.phase() {
            Phase::Work => ("Focus", theme::palette().accent),
            Phase::ShortBreak => ("Short break", theme::palette().free),
            Phase::LongBreak => ("Long break", theme::palette().free),
        };
        let resting = f32::from(u8::from(app.timer.phase() != Phase::Work));
        let blend = motion::tween(ui, Id::new("pomo.blend"), resting, 0.5, motion::ease_in_out);

        ui.add(
            kit::field(&mut app.subject)
                .hint_text("What are you working on?")
                .horizontal_align(Align::Center)
                .desired_width(320.0),
        );
        subject_chips(ui, app);
        ui.add_space(12.0);

        let (rect, _) = ui.allocate_exact_size(vec2(RING, RING), Sense::hover());
        let centre = rect.center();
        let radius = RING / 2.0 - RING_WIDTH;
        let painter = ui.painter_at(rect);
        let track = theme::hover_fill();
        let ring = motion::mix(theme::palette().accent, theme::palette().free, blend);
        painter.circle_stroke(centre, radius, Stroke::new(RING_WIDTH, track));

        let progress = app.timer.progress();
        if progress > 0.0 {
            let steps = 160;
            let points: Vec<Pos2> = (0..=steps)
                .map(|step| {
                    let angle = -FRAC_PI_2 + TAU * progress * step as f32 / steps as f32;
                    centre + vec2(angle.cos(), angle.sin()) * radius
                })
                .collect();
            painter.add(Shape::line(points, Stroke::new(RING_WIDTH, ring)));
        }

        // Each new phase makes the digits pop and settle.
        let phase_id = Id::new("pomo.phase");
        let last: Option<Phase> = ui.data(|data| data.get_temp(phase_id));
        if last != Some(app.timer.phase()) {
            motion::restart(ui, Id::new("pomo.pop"), 0.4);
            ui.data_mut(|data| data.insert_temp(phase_id, app.timer.phase()));
        }
        let pop = motion::entrance(ui, Id::new("pomo.pop"), motion::ease_out);
        let remaining = app.timer.remaining_secs();
        painter.text(
            centre - vec2(0.0, 8.0),
            Align2::CENTER_CENTER,
            format!("{:02}:{:02}", remaining / 60, remaining % 60),
            theme::mono(56.0 * (1.0 + 0.04 * (1.0 - pop))),
            theme::palette().ink,
        );
        painter.text(
            centre + vec2(0.0, 36.0),
            Align2::CENTER_CENTER,
            phase,
            theme::font(fastframe_fonts::Weight::Medium, 13.0),
            phase_colour,
        );
        ui.add_space(20.0);

        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - 290.0).max(0.0) / 2.0);
            let running = app.timer.running();
            let label = if running { "Pause" } else { "Start" };
            if ui
                .add(widgets::accent(label).min_size(vec2(120.0, 40.0)))
                .clicked()
            {
                app.toggle_timer();
            }
            if ui
                .add(widgets::secondary("Reset").min_size(vec2(80.0, 40.0)))
                .clicked()
            {
                app.reset_phase();
            }
            if ui
                .add(widgets::secondary("Skip").min_size(vec2(80.0, 40.0)))
                .clicked()
            {
                app.skip_phase();
            }
        });
    }

    fn stats(&mut self, ui: &mut egui::Ui, app: &AppState) {
        let today: u32 = app
            .cache
            .today_minutes
            .iter()
            .map(|(_, minutes)| minutes)
            .sum();
        let week: u32 = app
            .cache
            .week_minutes
            .iter()
            .map(|(_, minutes)| minutes)
            .sum();

        kit::card(ui, |ui| {
            ui.horizontal(|ui| {
                let third = (ui.available_width() / 3.0).max(0.0);
                ui.vertical(|ui| {
                    ui.set_width(third);
                    let shown = motion::tween(
                        ui,
                        Id::new("stat.today"),
                        today as f32,
                        0.9,
                        motion::ease_out,
                    );
                    kit::figure(ui, "Today", &format!("{} min", shown.round() as u32));
                });
                ui.vertical(|ui| {
                    ui.set_width(third);
                    let shown =
                        motion::tween(ui, Id::new("stat.week"), week as f32, 0.9, motion::ease_out);
                    kit::figure(ui, "Last 7 days", &format!("{} min", shown.round() as u32));
                });
                ui.vertical(|ui| {
                    let days = app.cache.streak;
                    let text = match days {
                        1 => "1 day".to_string(),
                        days => format!("{days} days"),
                    };
                    kit::figure(ui, "Streak", &text);
                });
            });

            // Today against the daily goal.
            ui.add_space(14.0);
            let goal = app.daily_goal.max(1);
            let tint = if today >= goal {
                theme::palette().free
            } else {
                theme::palette().accent
            };
            kit::bar(
                ui,
                Id::new("stat.goal"),
                today as f32 / goal as f32,
                tint,
                ui.available_width(),
            );
            ui.add_space(2.0);
            let caption = if today >= goal {
                format!("Daily goal of {goal} min reached")
            } else {
                format!("{} min to go to the daily goal of {goal} min", goal - today)
            };
            ui.label(theme::muted(caption).size(12.5));

            if app.cache.week_minutes.is_empty() {
                return;
            }
            ui.add_space(kit::GAP);
            kit::section(ui, "By subject");
            let most = app
                .cache
                .week_minutes
                .iter()
                .map(|(_, m)| *m)
                .max()
                .unwrap_or(1)
                .max(1);
            for (subject, minutes) in &app.cache.week_minutes {
                let name = if subject.is_empty() {
                    "No subject"
                } else {
                    subject.as_str()
                };
                ui.horizontal(|ui| {
                    // A fixed column, so every bar starts at the same place;
                    // long names stop at its edge.
                    let (label, _) = ui.allocate_exact_size(vec2(150.0, 20.0), Sense::hover());
                    ui.painter_at(label.shrink2(vec2(0.0, -4.0))).text(
                        label.left_center(),
                        Align2::LEFT_CENTER,
                        name,
                        egui::FontId::proportional(14.0),
                        theme::palette().ink,
                    );
                    kit::bar(
                        ui,
                        Id::new(("subject", subject.as_str())),
                        *minutes as f32 / most as f32,
                        theme::palette().accent,
                        (ui.available_width() - 70.0).max(60.0),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(theme::muted(format!("{minutes} min")));
                    });
                });
                ui.add_space(6.0);
            }
        });
    }

    fn durations_window(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let mut open = self.durations_open;
        let current = app.pomodoro;
        let mut work = (current.work.as_secs() / 60) as u32;
        let mut short = (current.short_break.as_secs() / 60) as u32;
        let mut long = (current.long_break.as_secs() / 60) as u32;
        let mut cycle = current.cycle;
        let mut changed = false;

        kit::form_window("Focus settings")
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                kit::setting(ui, "Focus", |ui| {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut work)
                                .range(1..=180)
                                .suffix(" min"),
                        )
                        .changed();
                });
                kit::setting(ui, "Short break", |ui| {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut short)
                                .range(1..=60)
                                .suffix(" min"),
                        )
                        .changed();
                });
                kit::setting(ui, "Long break", |ui| {
                    changed |= ui
                        .add(egui::DragValue::new(&mut long).range(1..=90).suffix(" min"))
                        .changed();
                });
                kit::setting(ui, "Focus rounds before a long break", |ui| {
                    changed |= ui
                        .add(egui::DragValue::new(&mut cycle).range(1..=12))
                        .changed();
                });
                kit::setting(ui, "Daily goal", |ui| {
                    let mut goal = app.daily_goal;
                    if ui
                        .add(
                            egui::DragValue::new(&mut goal)
                                .range(10..=600)
                                .speed(1.0)
                                .suffix(" min"),
                        )
                        .changed()
                    {
                        app.set_daily_goal(goal);
                    }
                });
                kit::setting(ui, "Start the next phase automatically", |ui| {
                    let mut auto_start = app.auto_start;
                    if kit::toggle(ui, &mut auto_start).changed() {
                        app.set_auto_start(auto_start);
                    }
                });
            });
        self.durations_open = open;

        if changed {
            app.save_pomodoro_settings(Settings {
                work: Duration::from_secs(u64::from(work) * 60),
                short_break: Duration::from_secs(u64::from(short) * 60),
                long_break: Duration::from_secs(u64::from(long) * 60),
                cycle,
            });
        }
    }
}

/// Up to five earlier subjects and classes to pick with one click. While
/// typing, only the ones that start with what is typed.
fn subject_chips(ui: &mut egui::Ui, app: &mut AppState) {
    let typed = app.subject.trim().to_lowercase();
    let picks: Vec<String> = app
        .cache
        .subjects
        .iter()
        .filter(|subject| {
            let lower = subject.to_lowercase();
            lower != typed && lower.starts_with(&typed)
        })
        .take(5)
        .cloned()
        .collect();
    if picks.is_empty() {
        return;
    }
    ui.add_space(6.0);
    // Measure the row first so it can be centred.
    let widths: f32 = picks
        .iter()
        .map(|subject| {
            ui.painter()
                .layout_no_wrap(
                    subject.clone(),
                    egui::FontId::proportional(13.0),
                    theme::palette().ink,
                )
                .size()
                .x
                + 20.0
                + ui.spacing().item_spacing.x
        })
        .sum();
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - widths) / 2.0).max(0.0));
        for subject in picks {
            if ui.add(widgets::secondary(&subject).small()).clicked() {
                app.subject = subject;
            }
        }
    });
}

/// Focus per day for the last half year, one column per week, Monday at the
/// top. Darker squares are more minutes; a full one met the daily goal.
fn heatmap(ui: &mut egui::Ui, app: &AppState) {
    use crate::state::{HEATMAP_WEEKS, heatmap_start};
    use chrono::{Datelike, Duration as Days, Local};

    const CELL: f32 = 13.0;
    const GAP: f32 = 3.0;
    const LABELS: f32 = 28.0;
    let palette = theme::palette();
    let today = Local::now().date_naive();
    let start = heatmap_start(today);
    let total: u32 = app
        .cache
        .day_minutes
        .iter()
        .map(|(_, minutes)| minutes)
        .sum();

    ui.horizontal(|ui| {
        kit::section(ui, "Last six months");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(theme::muted(format!("{} h in all", total / 60)).size(12.5));
        });
    });
    ui.add_space(4.0);

    let width = LABELS + HEATMAP_WEEKS as f32 * (CELL + GAP);
    let height = 16.0 + 7.0 * (CELL + GAP);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let area = egui::Rect::from_min_size(
        egui::pos2(row.center().x - width / 2.0, row.top()),
        vec2(width, height),
    );
    let grid_top = area.top() + 16.0;
    let painter = ui.painter_at(area);
    for (row, name) in [(0, "Mon"), (2, "Wed"), (4, "Fri")] {
        painter.text(
            egui::pos2(
                area.left(),
                grid_top + row as f32 * (CELL + GAP) + CELL / 2.0,
            ),
            Align2::LEFT_CENTER,
            name,
            egui::FontId::proportional(10.5),
            palette.ink_soft,
        );
    }

    let goal = app.daily_goal.max(1);
    let empty = crate::motion::mix(palette.card, palette.ink, 0.07);
    let mut last_label_x = f32::NEG_INFINITY;
    for week in 0..HEATMAP_WEEKS {
        let x = area.left() + LABELS + week as f32 * (CELL + GAP);
        let monday = start + Days::weeks(week);
        // Name each month above the week its first Monday falls in, unless
        // that would run into the name before it.
        if monday.day() <= 7 && x - last_label_x >= 3.0 * (CELL + GAP) {
            last_label_x = x;
            painter.text(
                egui::pos2(x, area.top()),
                Align2::LEFT_TOP,
                monday.format("%b").to_string(),
                egui::FontId::proportional(10.5),
                palette.ink_soft,
            );
        }
        for row in 0..7 {
            let day = monday + Days::days(row);
            if day > today {
                break;
            }
            let minutes = app
                .cache
                .day_minutes
                .iter()
                .find(|(date, _)| *date == day)
                .map_or(0, |(_, minutes)| *minutes);
            let rect = egui::Rect::from_min_size(
                egui::pos2(x, grid_top + row as f32 * (CELL + GAP)),
                vec2(CELL, CELL),
            );
            let level = minutes as f32 / goal as f32;
            let fill = if minutes == 0 {
                empty
            } else {
                // Four steps, from a quarter of the goal to all of it.
                let step = (level * 4.0).ceil().clamp(1.0, 4.0);
                palette.accent.gamma_multiply(0.25 * step)
            };
            painter.rect_filled(rect, egui::CornerRadius::same(3), fill);
            if day == today {
                painter.rect_stroke(
                    rect,
                    egui::CornerRadius::same(3),
                    Stroke::new(1.0, palette.ink_soft),
                    egui::StrokeKind::Outside,
                );
            }
            let response = ui.interact(rect, Id::new(("heat", week, row)), Sense::hover());
            response.on_hover_text(format!("{} · {minutes} min", day.format("%a %-d %b")));
        }
    }
}
