use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use egui::{Id, vec2};
use studydesk_core::dates::relative_day;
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

/// Something waiting for the person to confirm its deletion.
enum Pending {
    Class(i64, String),
    Exam(i64, String),
}

pub struct Schedule {
    /// Weeks from this one that the grid shows.
    week_offset: i64,
    class_open: bool,
    class: Class,
    exam_open: bool,
    exam: OneOff,
    show_past: bool,
    pending: Option<Pending>,
    error: Option<String>,
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            week_offset: 0,
            class_open: false,
            class: blank_class(),
            exam_open: false,
            exam: blank_exam(Local::now().date_naive()),
            show_past: false,
            pending: None,
            error: None,
        }
    }
}

fn at(hour: u32, minute: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, minute, 0).unwrap_or_default()
}

fn blank_class() -> Class {
    Class {
        id: None,
        title: String::new(),
        weekday: Local::now().weekday().num_days_from_monday() as u8,
        start: at(9, 0),
        end: at(10, 0),
        room: String::new(),
        colour: theme::PALETTE_HEX[0].into(),
    }
}

fn blank_exam(day: NaiveDate) -> OneOff {
    OneOff {
        id: None,
        title: String::new(),
        start: day.and_time(at(9, 0)),
        end: day.and_time(at(10, 0)),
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
        self.confirm_delete(ui.ctx(), app);
    }

    pub fn open_class(&mut self) {
        self.class = blank_class();
        self.class_open = true;
        self.error = None;
    }

    fn open_exam(&mut self) {
        self.exam = blank_exam(Local::now().date_naive());
        self.exam_open = true;
        self.error = None;
    }

    fn week(&mut self, ui: &mut egui::Ui, app: &AppState) {
        let today = Local::now().date_naive();
        let this_monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
        let monday = this_monday + Duration::weeks(self.week_offset);

        ui.horizontal(|ui| {
            let title = match self.week_offset {
                0 => "This week".to_string(),
                1 => "Next week".to_string(),
                -1 => "Last week".to_string(),
                _ => format!("Week of {}", monday.format("%-d %b")),
            };
            kit::section(ui, &title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if kit::icon_button(ui, Icon::Right, "Next week").clicked() {
                    self.week_offset += 1;
                }
                if kit::icon_button(ui, Icon::Left, "Previous week").clicked() {
                    self.week_offset -= 1;
                }
                if self.week_offset != 0 && ui.add(widgets::chip("Today")).clicked() {
                    self.week_offset = 0;
                }
            });
        });
        ui.add_space(4.0);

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
        let mut tasks_due: Vec<(NaiveDate, usize)> = Vec::new();
        for due in app
            .cache
            .tasks
            .iter()
            .filter(|task| !task.done)
            .filter_map(|task| task.due)
            .filter(|due| *due >= monday && *due < monday + Duration::days(7))
        {
            match tasks_due.iter_mut().find(|(day, _)| *day == due) {
                Some((_, count)) => *count += 1,
                None => tasks_due.push((due, 1)),
            }
        }
        week::draw(
            ui,
            monday,
            7,
            schedule_hours(&found),
            &blocks,
            &tasks_due,
            480.0,
        );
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
                    4.5,
                    theme::colour_from_hex(&class.colour),
                );
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.label(&class.title);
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
                        self.pending = Some(Pending::Class(id, class.title.clone()));
                    }
                    if kit::icon_button(ui, Icon::Pencil, "Edit").clicked() {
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
        let now = Local::now().naive_local();
        let (upcoming, mut past): (Vec<OneOff>, Vec<OneOff>) = app
            .cache
            .one_offs
            .iter()
            .cloned()
            .partition(|item| !item.done && item.end >= now);
        past.reverse();

        if upcoming.is_empty() {
            ui.label(theme::muted("Nothing coming up."));
        }
        for item in upcoming {
            self.exam_row(ui, app, item);
        }
        if !past.is_empty() {
            ui.add_space(4.0);
            let label = if self.show_past {
                "Hide past".to_string()
            } else {
                format!("Show past ({})", past.len())
            };
            if ui.add(widgets::chip(&label)).clicked() {
                self.show_past = !self.show_past;
            }
            if self.show_past {
                for item in past {
                    self.exam_row(ui, app, item);
                }
            }
        }
    }

    fn exam_row(&mut self, ui: &mut egui::Ui, app: &mut AppState, mut item: OneOff) {
        let today = Local::now().date_naive();
        kit::row(ui, |ui| {
            let before = item.done;
            ui.checkbox(&mut item.done, "");
            ui.vertical(|ui| {
                let title = egui::RichText::new(&item.title);
                let title = if item.done {
                    title.color(theme::palette().ink_soft).strikethrough()
                } else {
                    title
                };
                ui.label(title);
                ui.label(
                    theme::muted(format!(
                        "{} · {} {}–{}",
                        relative_day(item.start.date(), today),
                        item.start.format("%a %-d %b"),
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
                    self.pending = Some(Pending::Exam(id, item.title.clone()));
                }
                if kit::icon_button(ui, Icon::Pencil, "Edit").clicked() {
                    self.exam = item.clone();
                    self.exam_open = true;
                    self.error = None;
                }
            });
            if item.done != before {
                match schedule::save_one_off(&app.db, &mut item) {
                    Ok(()) => app.reload_schedule(),
                    Err(error) => self.error = Some(format!("Could not save: {error}")),
                }
            }
        });
    }

    fn confirm_delete(&mut self, ctx: &egui::Context, app: &mut AppState) {
        let Some(pending) = &self.pending else {
            return;
        };
        let (what, title) = match pending {
            Pending::Class(_, title) => ("class", title),
            Pending::Exam(_, title) => ("exam or deadline", title),
        };
        let choice = kit::confirm(
            ctx,
            Id::new("schedule.confirm-delete"),
            &format!("Delete {title}?"),
            &format!("The {what} is removed for good."),
            "Delete",
        );
        match choice {
            Some(true) => {
                let result = match pending {
                    Pending::Class(id, _) => schedule::delete_class(&app.db, *id),
                    Pending::Exam(id, _) => schedule::delete_one_off(&app.db, *id),
                };
                match result {
                    Ok(()) => app.reload_schedule(),
                    Err(error) => self.error = Some(format!("Could not delete: {error}")),
                }
                self.pending = None;
            }
            Some(false) => self.pending = None,
            None => {}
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
                ui.add_space(8.0);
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
                kit::setting(ui, "Time", |ui| {
                    // Right to left: the end goes in first.
                    kit::time_field(ui, &mut self.class.end);
                    ui.label(theme::muted("to"));
                    kit::time_field(ui, &mut self.class.start);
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
        let title = if self.exam.id.is_some() {
            "Edit exam or deadline"
        } else {
            "New exam or deadline"
        };

        let (mut start_day, mut start_time) = (self.exam.start.date(), self.exam.start.time());
        let (mut end_day, mut end_time) = (self.exam.end.date(), self.exam.end.time());
        kit::form_window(title)
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                ui.add(
                    kit::field(&mut self.exam.title)
                        .hint_text("Chemistry exam")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(8.0);
                kit::setting(ui, "Starts", |ui| {
                    kit::time_field(ui, &mut start_time);
                    if kit::date_field(ui, &mut start_day) && end_day < start_day {
                        // Moving the start past the end takes the end along.
                        end_day = start_day;
                    }
                });
                kit::setting(ui, "Ends", |ui| {
                    kit::time_field(ui, &mut end_time);
                    kit::date_field(ui, &mut end_day);
                });
                kit::form_error(ui, self.error.as_deref());
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    let label = if self.exam.id.is_some() {
                        "Save"
                    } else {
                        "Add"
                    };
                    if ui.add(widgets::primary(label)).clicked() {
                        save = true;
                    }
                    if ui.add(widgets::secondary("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        self.exam.start = start_day.and_time(start_time);
        self.exam.end = end_day.and_time(end_time);
        self.exam_open = open && !cancel;

        if save {
            self.save_exam(app);
        }
    }

    fn save_class(&mut self, app: &mut AppState) {
        if self.class.title.trim().is_empty() {
            self.error = Some("A class needs a title".into());
            return;
        }
        if self.class.end <= self.class.start {
            self.error = Some("The class must end after it starts".into());
            return;
        }
        self.class.title = self.class.title.trim().to_string();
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
        if self.exam.title.trim().is_empty() {
            self.error = Some("Give it a title".into());
            return;
        }
        if self.exam.end <= self.exam.start {
            self.error = Some("It must end after it starts".into());
            return;
        }
        self.exam.title = self.exam.title.trim().to_string();
        match schedule::save_one_off(&app.db, &mut self.exam) {
            Ok(()) => {
                self.error = None;
                self.exam_open = false;
                app.reload_schedule();
            }
            Err(error) => self.error = Some(format!("Could not save: {error}")),
        }
    }
}

/// The hours the week grid covers: at least 07:00 to 22:00, stretched to
/// include everything on it.
fn schedule_hours(found: &[Occurrence]) -> (u32, u32) {
    let mut first = 7;
    let mut last = 22;
    for occurrence in found {
        let (start, end): (NaiveDateTime, NaiveDateTime) =
            (occurrence.interval.start, occurrence.interval.end);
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
