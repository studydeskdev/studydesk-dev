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
                let half = (ui.available_width() / 2.0).max(0.0);
                ui.vertical(|ui| {
                    ui.set_width(half);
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
                    let shown =
                        motion::tween(ui, Id::new("stat.week"), week as f32, 0.9, motion::ease_out);
                    kit::figure(ui, "Last 7 days", &format!("{} min", shown.round() as u32));
                });
            });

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
                    ui.allocate_ui_with_layout(
                        vec2(150.0, 20.0),
                        Layout::left_to_right(Align::Center),
                        |ui| ui.label(name),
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
                kit::setting(ui, "Start the next phase automatically", |ui| {
                    let mut auto_start = app.auto_start;
                    if ui.checkbox(&mut auto_start, "").changed() {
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
            if ui.add(widgets::chip(&subject)).clicked() {
                app.subject = subject;
            }
        }
    });
}
