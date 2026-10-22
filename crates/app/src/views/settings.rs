use std::path::PathBuf;

use egui::Id;
use studydesk_core::backup::Backup;

use crate::kit;
use crate::state::AppState;
use crate::theme;
use crate::widgets;

/// The name of the choice that follows the system's light or dark mode.
const SYSTEM_NAME: &str = "Match system";

/// How many backups the list shows.
const BACKUPS_SHOWN: usize = 8;

#[derive(Default)]
pub struct Settings {
    /// A backup waiting for the person to confirm restoring it.
    pending_restore: Option<Backup>,
    /// Waiting for the person to confirm importing over everything.
    confirm_import: bool,
}

impl Settings {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::page(ui, "Settings", "", |_| {});

        kit::section(ui, "Appearance");
        kit::card(ui, |ui| {
            kit::setting(ui, "Colour theme", |ui| {
                let current = theme::chosen_id();
                let name_of = |id: &str| {
                    theme::THEMES
                        .iter()
                        .find(|option| option.id == id)
                        .map_or(SYSTEM_NAME, |option| option.name)
                };
                let mut chosen = None;
                egui::ComboBox::from_id_salt("studydesk.theme")
                    .selected_text(name_of(current))
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(current == theme::SYSTEM, SYSTEM_NAME)
                            .clicked()
                        {
                            chosen = Some(theme::SYSTEM);
                        }
                        ui.separator();
                        for option in &theme::THEMES {
                            if ui
                                .selectable_label(option.id == current, option.name)
                                .clicked()
                            {
                                chosen = Some(option.id);
                            }
                        }
                    });
                if let Some(id) = chosen {
                    app.set_theme(ui.ctx(), id);
                }
            });
        });
        ui.add_space(kit::GAP);

        kit::section(ui, "Notifications");
        kit::card(ui, |ui| {
            let mut preferences = app.reminders;
            let mut changed = false;
            kit::setting(ui, "Before each class", |ui| {
                let mut minutes = preferences.class_minutes;
                let response = ui.add(
                    egui::DragValue::new(&mut minutes)
                        .range(0..=60)
                        .custom_formatter(|value, _| match value as i64 {
                            0 => "Off".to_string(),
                            minutes => format!("{minutes} min"),
                        }),
                );
                if response.changed() {
                    preferences.class_minutes = minutes;
                    changed = true;
                }
            });
            kit::setting(ui, "A day and an hour before exams and deadlines", |ui| {
                changed |= kit::toggle(ui, &mut preferences.exams).changed();
            });
            kit::setting(ui, "Tasks due today, at 9:00", |ui| {
                changed |= kit::toggle(ui, &mut preferences.tasks).changed();
            });
            if changed {
                app.set_reminders(preferences);
            }
        });
        ui.add_space(kit::GAP);

        kit::section(ui, "Your data");
        kit::card(ui, |ui| {
            let folder = app.dirs.state.clone();
            kit::setting(ui, "Stored on this computer", |ui| {
                if ui.add(widgets::secondary("Open folder").small()).clicked() {
                    app.open_folder(&folder);
                }
            });
            ui.label(
                theme::muted(folder.display().to_string())
                    .size(12.0)
                    .monospace(),
            );
            ui.label(
                theme::muted(
                    "Your schedule, tasks, spending, notes and focus history never leave it.",
                )
                .size(12.5),
            );
            ui.add_space(12.0);
            kit::divider(ui);

            kit::setting(ui, "Backups", |ui| {
                if ui.add(widgets::secondary("Back up now").small()).clicked() {
                    app.back_up_now();
                }
            });
            ui.label(
                theme::muted("A copy is also made each day; the last seven are kept.").size(12.5),
            );
            ui.add_space(4.0);
            for backup in app.cache.backups.iter().take(BACKUPS_SHOWN) {
                kit::row(ui, |ui| {
                    let name = if backup.daily {
                        format!("Daily · {}", backup.made.format("%a %-d %b %Y"))
                    } else {
                        format!("By hand · {}", backup.made.format("%a %-d %b %Y, %H:%M"))
                    };
                    ui.label(name);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(widgets::chip("Restore")).clicked() {
                            self.pending_restore = Some(backup.clone());
                        }
                    });
                });
            }
            ui.add_space(12.0);
            kit::divider(ui);

            kit::setting(ui, "Move to or from the phone", |ui| {
                if ui.add(widgets::secondary("Import data").small()).clicked() {
                    self.confirm_import = true;
                }
                if ui.add(widgets::secondary("Export data").small()).clicked() {
                    app.export_data();
                }
            });
            ui.label(
                theme::muted(
                    "Export makes a file to import in the phone app's Settings. Import replaces what is here with a file from it.",
                )
                .size(12.5),
            );
            ui.add_space(12.0);
            kit::divider(ui);

            kit::setting(ui, "Calendar file", |ui| {
                if ui.add(widgets::secondary("Export .ics").small()).clicked() {
                    app.export_calendar();
                }
            });
            ui.label(
                theme::muted(
                    "Classes, exams and dated tasks, to import into a phone or web calendar.",
                )
                .size(12.5),
            );
        });
        ui.add_space(kit::GAP);

        self.confirm_restore(ui.ctx(), app);
        self.confirm_import(ui.ctx(), app);

        kit::section(ui, "Studydesk");
        kit::card(ui, |ui| {
            kit::setting(ui, "Quit Studydesk", |ui| {
                if ui.add(widgets::secondary("Quit")).clicked() {
                    app.quit = true;
                }
            });
        });
    }

    fn confirm_import(&mut self, ctx: &egui::Context, app: &mut AppState) {
        if !self.confirm_import {
            return;
        }
        match kit::confirm(
            ctx,
            Id::new("settings.confirm-import"),
            "Import data?",
            "Everything here is replaced with the file you pick. What is here now is backed up first.",
            "Choose file",
        ) {
            Some(true) => {
                self.confirm_import = false;
                if let Some(path) = app.pick_import() {
                    app.restore(&path);
                }
            }
            Some(false) => self.confirm_import = false,
            None => {}
        }
    }

    fn confirm_restore(&mut self, ctx: &egui::Context, app: &mut AppState) {
        let Some(backup) = self.pending_restore.clone() else {
            return;
        };
        let body = format!(
            "Everything is replaced with the backup from {}. What is here now is backed up first.",
            backup.made.format("%a %-d %b %Y, %H:%M")
        );
        match kit::confirm(
            ctx,
            Id::new("settings.confirm-restore"),
            "Restore this backup?",
            &body,
            "Restore",
        ) {
            Some(true) => {
                self.pending_restore = None;
                let path: PathBuf = backup.path;
                app.restore(&path);
            }
            Some(false) => self.pending_restore = None,
            None => {}
        }
    }
}
