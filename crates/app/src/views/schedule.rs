use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use egui::vec2;
use studydesk_core::schedule::{self, Class, Occurrence, OneOff, Source};

use super::week::{self, Block};
use crate::kit::{self, Icon};
use crate::state::AppState;
use crate::theme;
use crate::widgets;

const TIME: &str = "%H:%M";
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const EXAM_COLOUR: &str = "#FF453A";

pub struct Schedule {
    class_open: bool,
    class: Class,
    class_start: String,
    class_end: String,
    exam_open: bool,
    exam: OneOff,
    exam_start: String,
    exam_end: String,
    error: Option<String>,
}

impl Default for Schedule {
    fn default() -> Self {
        let today = Local::now().date_naive();
        Self {
            class_open: false,
            class: blank_class(),
            class_start: "09:00".into(),
            class_end: "10:00".into(),
            exam_open: false,
            exam: blank_exam(today),
            exam_start: format!("{} 09:00", today.format("%Y-%m-%d")),
            exam_end: format!("{} 10:00", today.format("%Y-%m-%d")),
            error: None,
        }
    }
}

fn blank_class() -> Class {
    Class {
        id: None,
        title: String::new(),
        weekday: 0,
        start: NaiveTime::default(),
        end: NaiveTime::default(),
        room: String::new(),
        colour: theme::PALETTE_HEX[0].into(),
    }
}

fn blank_exam(day: NaiveDate) -> OneOff {
    let midnight = day.and_hms_opt(0, 0, 0).unwrap_or_default();
    OneOff {
        id: None,
        title: String::new(),
        start: midnight,
        end: midnight,
        done: false,
    }
}

impl Schedule {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::page(ui, "Schedule", "Classes repeat every week.", |ui| {
            if ui.add(widgets::primary("Add exam")).clicked() {
                self.open_exam();
            }
            if ui.add(widgets::secondary("Add class")).clicked() {
                self.open_class();
            }
        });

        kit::card(ui, |ui| self.week(ui, app));
        ui.add_space(kit::GAP);

        ui.columns(2, |columns| {
            kit::card(&mut columns[0], |ui| self.classes(ui, app));
            kit::card(&mut columns[1], |ui| self.exams(ui, app));
        });

        // Errors from a form show inside it; others show here.
        if let Some(error) = self.error.clone()
            && !self.class_open
            && !self.exam_open
        {
            ui.add_space(8.0);
            ui.colored_label(theme::palette().danger, error);
        }

        self.class_window(ui, app);
        self.exam_window(ui, app);
    }

    pub fn open_class(&mut self) {
        self.class = blank_class();
        self.class_start = "09:00".into();
        self.class_end = "10:00".into();
        self.class_open = true;
        self.error = None;
    }

    fn open_exam(&mut self) {
        let today = Local::now().date_naive();
        self.exam = blank_exam(today);
        self.exam_start = format!("{} 09:00", today.format("%Y-%m-%d"));
        self.exam_end = format!("{} 10:00", today.format("%Y-%m-%d"));
        self.exam_open = true;
        self.error = None;
    }

    fn classes(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::section(ui, "Classes");
        if app.cache.classes.is_empty() {
            kit::empty(ui, "No classes yet", "Add the classes you go to each week.");
            return;
        }
        let classes = app.cache.classes.clone();
        for class in classes {
            kit::row(ui, |ui| {
                let (dot, _) = ui.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
                ui.painter().circle_filled(
                    dot.center(),
                    5.0,
                    theme::colour_from_hex(&class.colour),
                );
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(&class.title).strong());
                    let place = if class.room.is_empty() {
                        String::new()
                    } else {
                        format!(" · {}", class.room)
                    };
                    ui.label(
                        theme::muted(format!(
                            "{} {}–{}{}",
                            &WEEKDAYS[class.weekday as usize][..3],
                            class.start.format(TIME),
                            class.end.format(TIME),
                            place
                        ))
                        .size(12.5),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(id) = class.id
                        && kit::icon_button(ui, Icon::Close, "Delete").clicked()
                    {
                        self.delete_class(app, id);
                    }
                    if kit::icon_button(ui, Icon::Pencil, "Edit").clicked() {
                        self.class_start = class.start.format(TIME).to_string();
                        self.class_end = class.end.format(TIME).to_string();
                        self.class = class.clone();
                        self.class_open = true;
                        self.error = None;
                    }
                });
            });
        }
    }

    fn exams(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::section(ui, "Exams and deadlines");
        if app.cache.one_offs.is_empty() {
            kit::empty(ui, "Nothing coming up", "Exams and deadlines show up here.");
            return;
        }
        let items = app.cache.one_offs.clone();
        for mut item in items {
            kit::row(ui, |ui| {
                let before = item.done;
                ui.checkbox(&mut item.done, "");
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    let title = egui::RichText::new(&item.title).strong();
                    let title = if item.done {
                        title.color(theme::palette().ink_soft).strikethrough()
                    } else {
                        title
                    };
                    ui.label(title);
                    ui.label(
                        theme::muted(format!(
                            "{} {}–{}",
                            item.start.format("%a %d %b"),
                            item.start.format(TIME),
                            item.end.format(TIME)
                        ))
                        .size(12.5),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(id) = item.id
                        && kit::icon_button(ui, Icon::Close, "Delete").clicked()
                    {
                        self.delete_exam(app, id);
                    }
                });
                if item.done != before {
                    match schedule::save_one_off(&app.db, &mut item) {
                        Ok(()) => {
                            app.reload_schedule();
                        }
                        Err(error) => self.error = Some(format!("Could not save: {error}")),
                    }
                }
            });
        }
    }

    fn delete_class(&mut self, app: &mut AppState, id: i64) {
        match schedule::delete_class(&app.db, id) {
            Ok(()) => {
                app.reload_schedule();
            }
            Err(error) => self.error = Some(format!("Could not delete: {error}")),
        }
    }

    fn delete_exam(&mut self, app: &mut AppState, id: i64) {
        match schedule::delete_one_off(&app.db, id) {
            Ok(()) => {
                app.reload_schedule();
            }
            Err(error) => self.error = Some(format!("Could not delete: {error}")),
        }
    }

    fn class_window(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let mut open = self.class_open;
        let mut save = false;
        let mut cancel = false;
        let title = if self.class.id.is_some() {
            "Edit class"
        } else {
            "New class"
        };

        kit::form_window(title)
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                ui.add(
                    kit::field(&mut self.class.title)
                        .hint_text("Algebra II")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(10.0);
                kit::setting(ui, "Day", |ui| {
                    egui::ComboBox::from_id_salt("class-day")
                        .selected_text(WEEKDAYS[self.class.weekday as usize])
                        .width(170.0)
                        .show_ui(ui, |ui| {
                            for (index, name) in WEEKDAYS.iter().enumerate() {
                                ui.selectable_value(&mut self.class.weekday, index as u8, *name);
                            }
                        });
                });
                kit::setting(ui, "From", |ui| {
                    ui.add(kit::field(&mut self.class_start).desired_width(70.0));
                    ui.label("to");
                    ui.add(kit::field(&mut self.class_end).desired_width(70.0));
                });
                kit::setting(ui, "Room", |ui| {
                    ui.add(kit::field(&mut self.class.room).desired_width(170.0));
                });
                ui.add_space(8.0);
                theme::swatches(ui, &mut self.class.colour);
                kit::form_error(ui, self.error.as_deref());
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui.add(widgets::primary("Save class")).clicked() {
                        save = true;
                    }
                    if ui.add(widgets::secondary("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        self.class_open = open && !cancel;

        if save {
            self.save_class(app);
        }
    }

    fn exam_window(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let mut open = self.exam_open;
        let mut save = false;
        let mut cancel = false;

        kit::form_window("New exam or deadline")
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                ui.add(
                    kit::field(&mut self.exam.title)
                        .hint_text("Chemistry exam")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(10.0);
                kit::setting(ui, "Starts", |ui| {
                    ui.add(
                        kit::field(&mut self.exam_start)
                            .hint_text("2026-10-24 09:00")
                            .desired_width(170.0),
                    );
                });
                kit::setting(ui, "Ends", |ui| {
                    ui.add(
                        kit::field(&mut self.exam_end)
                            .hint_text("2026-10-24 11:00")
                            .desired_width(170.0),
                    );
                });
                kit::form_error(ui, self.error.as_deref());
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui.add(widgets::primary("Add")).clicked() {
                        save = true;
                    }
                    if ui.add(widgets::secondary("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        self.exam_open = open && !cancel;

        if save {
            self.save_exam(app);
        }
    }

    fn save_class(&mut self, app: &mut AppState) {
        let (Ok(start), Ok(end)) = (
            NaiveTime::parse_from_str(self.class_start.trim(), TIME),
            NaiveTime::parse_from_str(self.class_end.trim(), TIME),
        ) else {
            self.error = Some("Times look like 09:30".into());
            return;
        };
        if self.class.title.trim().is_empty() {
            self.error = Some("A class needs a title".into());
            return;
        }
        if end <= start {
            self.error = Some("The class must end after it starts".into());
            return;
        }
        self.class.start = start;
        self.class.end = end;
        match schedule::save_class(&app.db, &mut self.class) {
            Ok(()) => {
                self.error = None;
                self.class_open = false;
                app.reload_schedule();
            }
            Err(error) => self.error = Some(format!("Could not save: {error}")),
        }
    }

    fn save_exam(&mut self, app: &mut AppState) {
        const DATE_TIME: &str = "%Y-%m-%d %H:%M";
        let parse = |text: &str| NaiveDateTime::parse_from_str(text.trim(), DATE_TIME).ok();
        let (Some(start), Some(end)) = (parse(&self.exam_start), parse(&self.exam_end)) else {
            self.error = Some("Dates look like 2026-10-24 09:00".into());
            return;
        };
        if self.exam.title.trim().is_empty() {
            self.error = Some("Give it a title".into());
            return;
        }
        if end <= start {
            self.error = Some("It must end after it starts".into());
            return;
        }
        self.exam.start = start;
        self.exam.end = end;
        match schedule::save_one_off(&app.db, &mut self.exam) {
            Ok(()) => {
                self.error = None;
                self.exam_open = false;
                app.reload_schedule();
            }
            Err(error) => self.error = Some(format!("Could not save: {error}")),
        }
    }

    fn week(&mut self, ui: &mut egui::Ui, app: &AppState) {
        let today = Local::now().date_naive();
        let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
        let found = schedule::occurrences(&app.cache.classes, &app.cache.one_offs, monday, 7);
        let blocks: Vec<Block> = found
            .iter()
            .map(|occurrence| {
                let time = format!(
                    "{}–{}",
                    occurrence.interval.start.format(TIME),
                    occurrence.interval.end.format(TIME)
                );
                match occurrence.source {
                    Source::Class(index) => {
                        let class = &app.cache.classes[index];
                        let detail = if class.room.is_empty() {
                            time
                        } else {
                            format!("{time} · {}", class.room)
                        };
                        Block {
                            interval: occurrence.interval,
                            colour: theme::colour_from_hex(&class.colour),
                            label: class.title.clone(),
                            detail,
                        }
                    }
                    Source::OneOff(index) => Block {
                        interval: occurrence.interval,
                        colour: theme::colour_from_hex(EXAM_COLOUR),
                        label: app.cache.one_offs[index].title.clone(),
                        detail: time,
                    },
                }
            })
            .collect();

        kit::section(ui, "This week");
        ui.add_space(4.0);
        let hours = schedule_hours(&found);
        week::draw(ui, monday, 7, hours, &blocks, 480.0);
    }
}

/// The hours the week grid covers: at least 07:00 to 22:00, stretched to
/// include everything on it.
fn schedule_hours(found: &[Occurrence]) -> (u32, u32) {
    let mut first = 7;
    let mut last = 22;
    for occurrence in found {
        let (start, end) = (occurrence.interval.start, occurrence.interval.end);
        if start.date() == end.date() {
            first = first.min(start.hour());
            last = last.max(end.hour() + u32::from(end.minute() > 0));
        } else {
            // Runs past midnight: the whole day is needed.
            first = 0;
            last = 24;
        }
    }
    (first, last.clamp(first + 1, 24))
}
