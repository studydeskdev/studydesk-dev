//! The to-do list: a quick-add bar on top, then open tasks grouped by when
//! they are due, and the done ones folded away at the bottom.

use chrono::{Duration, Local, NaiveDate};
use egui::{Id, Key};
use fastframe_fonts::Weight;
use studydesk_core::dates::relative_day;
use studydesk_core::tasks::{self, Group, Task};

use crate::kit::{self, Icon};
use crate::state::AppState;
use crate::theme;
use crate::widgets;

const DUE_CHOICES: [&str; 4] = ["No date", "Today", "Tomorrow", "Pick a day"];

pub struct Tasks {
    draft: String,
    draft_subject: String,
    /// An index into [`DUE_CHOICES`].
    draft_due: usize,
    draft_day: NaiveDate,
    /// Set by Ctrl+N: put the cursor in the quick-add field next frame.
    focus_draft: bool,
    /// Show only this subject's tasks.
    filter: Option<String>,
    show_done: bool,
    editing: Option<Task>,
    error: Option<String>,
}

impl Default for Tasks {
    fn default() -> Self {
        Self {
            draft: String::new(),
            draft_subject: String::new(),
            draft_due: 0,
            draft_day: Local::now().date_naive() + Duration::days(2),
            focus_draft: false,
            filter: None,
            show_done: false,
            editing: None,
            error: None,
        }
    }
}

/// What a click on a row asks for, done after the list is drawn.
enum Action {
    Done(Task, bool),
    Edit(Task),
    Delete(i64),
}

impl Tasks {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let open = app.cache.tasks.iter().filter(|task| !task.done).count();
        let subtitle = match open {
            0 => "Nothing to do.".to_string(),
            1 => "1 open task".to_string(),
            open => format!("{open} open tasks"),
        };
        kit::page(ui, "Tasks", &subtitle, |_| {});

        kit::card(ui, |ui| self.quick_add(ui, app));
        ui.add_space(kit::GAP / 2.0);
        self.filters(ui, app);
        ui.add_space(8.0);

        let today = Local::now().date_naive();
        let mut actions = Vec::new();
        let shown: Vec<&Task> = app
            .cache
            .tasks
            .iter()
            .filter(|task| {
                self.filter
                    .as_ref()
                    .is_none_or(|subject| &task.subject == subject)
            })
            .collect();
        if shown.is_empty() {
            kit::card(ui, |ui| {
                kit::empty(ui, "No tasks", "Type one above and press Enter.");
            });
        }
        for group in Group::ALL {
            let in_group: Vec<&Task> = shown
                .iter()
                .copied()
                .filter(|task| Group::of(task, today) == group)
                .collect();
            if in_group.is_empty() {
                continue;
            }
            if group == Group::Done {
                let label = if self.show_done {
                    "Hide done".to_string()
                } else {
                    format!("Show done ({})", in_group.len())
                };
                if ui.add(widgets::chip(&label)).clicked() {
                    self.show_done = !self.show_done;
                }
                if !self.show_done {
                    continue;
                }
                ui.add_space(4.0);
            }
            group_heading(ui, group, in_group.len());
            kit::list_card(ui, |ui| {
                for task in in_group {
                    if let Some(action) = task_row(ui, task, today) {
                        actions.push(action);
                    }
                }
            });
            ui.add_space(kit::GAP / 2.0);
        }

        for action in actions {
            match action {
                Action::Done(mut task, done) => {
                    if let Err(error) = tasks::set_done(&app.db, &mut task, done) {
                        app.report("Could not save the task", error);
                    }
                    app.reload_tasks();
                }
                Action::Edit(task) => {
                    self.error = None;
                    self.editing = Some(task);
                }
                Action::Delete(id) => {
                    if let Err(error) = tasks::delete(&app.db, id) {
                        app.report("Could not delete the task", error);
                    }
                    app.reload_tasks();
                }
            }
        }
        self.edit_window(ui, app);
    }

    /// Puts the cursor in the quick-add field.
    pub fn focus_add(&mut self) {
        self.focus_draft = true;
    }

    fn quick_add(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let mut add = false;
        ui.horizontal(|ui| {
            let field = ui.add(
                kit::field(&mut self.draft)
                    .hint_text("Add a task, then press Enter")
                    .desired_width((ui.available_width() - 70.0).max(120.0)),
            );
            if std::mem::take(&mut self.focus_draft) {
                field.request_focus();
            }
            if field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                add = true;
                // Keep typing the next one.
                field.request_focus();
            }
            if ui.add(widgets::primary("Add")).clicked() {
                add = true;
            }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(theme::muted("Subject"));
            subject_picker(
                ui,
                "task-draft-subject",
                &mut self.draft_subject,
                &app.cache.subjects,
            );
            ui.add_space(12.0);
            ui.label(theme::muted("Due"));
            kit::segmented(ui, Id::new("task-due"), &DUE_CHOICES, &mut self.draft_due);
            if self.draft_due == 3 {
                kit::date_field(ui, &mut self.draft_day);
            }
        });
        if add {
            self.add(app);
        }
    }

    fn add(&mut self, app: &mut AppState) {
        let title = self.draft.trim();
        if title.is_empty() {
            return;
        }
        let today = Local::now().date_naive();
        let mut task = Task::new(title);
        task.subject = self.draft_subject.clone();
        task.due = match self.draft_due {
            1 => Some(today),
            2 => Some(today + Duration::days(1)),
            3 => Some(self.draft_day),
            _ => None,
        };
        match tasks::save(&app.db, &mut task) {
            Ok(()) => {
                self.draft.clear();
                app.reload_tasks();
            }
            Err(error) => app.report("Could not add the task", error),
        }
    }

    /// "All" and one chip per subject with open tasks.
    fn filters(&mut self, ui: &mut egui::Ui, app: &AppState) {
        let mut subjects: Vec<&str> = Vec::new();
        for task in app.cache.tasks.iter().filter(|task| !task.done) {
            if !task.subject.is_empty() && !subjects.contains(&task.subject.as_str()) {
                subjects.push(&task.subject);
            }
        }
        if subjects.is_empty() {
            self.filter = None;
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let chip = |ui: &mut egui::Ui, label: &str, selected: bool| {
                let pill = if selected {
                    widgets::secondary(label).small()
                } else {
                    widgets::chip(label)
                };
                ui.add(pill).clicked()
            };
            if chip(ui, "All", self.filter.is_none()) {
                self.filter = None;
            }
            for subject in subjects {
                let selected = self.filter.as_deref() == Some(subject);
                if chip(ui, subject, selected) {
                    self.filter = Some(subject.to_string());
                }
            }
        });
    }

    fn edit_window(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let Some(mut task) = self.editing.take() else {
            return;
        };
        let mut open = true;
        let mut save = false;
        let mut cancel = false;
        let mut has_due = task.due.is_some();
        let mut due = task
            .due
            .unwrap_or_else(|| Local::now().date_naive() + Duration::days(1));
        kit::form_window("Edit task")
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                ui.add(kit::field(&mut task.title).desired_width(f32::INFINITY));
                ui.add_space(8.0);
                kit::setting(ui, "Subject", |ui| {
                    subject_picker(
                        ui,
                        "task-edit-subject",
                        &mut task.subject,
                        &app.cache.subjects,
                    );
                });
                kit::setting(ui, "Due", |ui| {
                    if has_due {
                        kit::date_field(ui, &mut due);
                    }
                    ui.checkbox(&mut has_due, "");
                });
                kit::form_error(ui, self.error.as_deref());
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui.add(widgets::primary("Save")).clicked() {
                        save = true;
                    }
                    if ui.add(widgets::secondary("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        task.due = has_due.then_some(due);
        if !open || cancel {
            return;
        }
        if save {
            task.title = task.title.trim().to_string();
            if task.title.is_empty() {
                self.error = Some("A task needs a title".into());
            } else {
                match tasks::save(&app.db, &mut task) {
                    Ok(()) => {
                        app.reload_tasks();
                        return;
                    }
                    Err(error) => self.error = Some(format!("Could not save: {error}")),
                }
            }
        }
        // Still open: keep editing it next frame.
        self.editing = Some(task);
    }
}

fn group_heading(ui: &mut egui::Ui, group: Group, count: usize) {
    let (title, colour) = match group {
        Group::Overdue => ("Overdue", theme::palette().danger),
        Group::Today => ("Today", theme::palette().ink),
        Group::Upcoming => ("Upcoming", theme::palette().ink),
        Group::NoDate => ("No date", theme::palette().ink),
        Group::Done => ("Done", theme::palette().ink_soft),
    };
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(title)
                .font(theme::font(Weight::SemiBold, 14.0))
                .color(colour),
        );
        ui.label(theme::muted(count.to_string()).size(12.5));
    });
    ui.add_space(4.0);
}

/// One task: a box to tick, its title, and its subject and due day.
fn task_row(ui: &mut egui::Ui, task: &Task, today: NaiveDate) -> Option<Action> {
    let mut action = None;
    kit::row(ui, |ui| {
        let mut done = task.done;
        if ui.checkbox(&mut done, "").changed() {
            action = Some(Action::Done(task.clone(), done));
        }
        ui.vertical(|ui| {
            let title = egui::RichText::new(&task.title);
            let title = if task.done {
                title.color(theme::palette().ink_soft).strikethrough()
            } else {
                title
            };
            ui.label(title);
            let mut meta = Vec::new();
            if !task.subject.is_empty() {
                meta.push(task.subject.clone());
            }
            if let Some(due) = task.due {
                meta.push(relative_day(due, today));
            }
            if !meta.is_empty() {
                let overdue = !task.done && task.due.is_some_and(|due| due < today);
                let colour = if overdue {
                    theme::palette().danger
                } else {
                    theme::palette().ink_soft
                };
                ui.label(
                    egui::RichText::new(meta.join(" · "))
                        .size(12.5)
                        .color(colour),
                );
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(id) = task.id
                && kit::icon_button(ui, Icon::Close, "Delete").clicked()
            {
                action = Some(Action::Delete(id));
            }
            if kit::icon_button(ui, Icon::Pencil, "Edit").clicked() {
                action = Some(Action::Edit(task.clone()));
            }
        });
    });
    action
}

/// A drop-down of known subjects, with "None" first.
fn subject_picker(ui: &mut egui::Ui, id: &str, subject: &mut String, known: &[String]) {
    let shown = if subject.is_empty() {
        "None"
    } else {
        subject.as_str()
    };
    egui::ComboBox::from_id_salt(id)
        .selected_text(shown)
        .width(170.0)
        .show_ui(ui, |ui| {
            if ui.selectable_label(subject.is_empty(), "None").clicked() {
                subject.clear();
            }
            for name in known {
                if ui.selectable_label(subject == name, name).clicked() {
                    *subject = name.clone();
                }
            }
        });
}
