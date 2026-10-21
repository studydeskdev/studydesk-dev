use crate::google::Job;
use crate::kit;
use crate::state::AppState;
use crate::theme;
use crate::widgets;

#[derive(Default)]
pub struct Settings;

impl Settings {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::page(ui, "Settings", "", |_| {});

        kit::section(ui, "Google account");
        kit::card(ui, |ui| {
            if let Some(email) = app.google_view.email.clone() {
                kit::setting(ui, "Signed in as", |ui| {
                    if ui
                        .add_enabled(!app.google_view.busy, widgets::secondary("Sign out"))
                        .clicked()
                    {
                        app.send_google(Job::SignOut);
                    }
                    ui.label(theme::muted(email).size(13.0));
                });
            } else if app.google_configured {
                kit::setting(ui, "Groups need Google", |ui| {
                    if ui
                        .add_enabled(!app.google_view.busy, widgets::primary("Connect Google"))
                        .clicked()
                    {
                        app.google_view.status =
                            "Finish signing in to Google in your web browser. This window will update when you're done."
                                .into();
                        app.send_google(Job::SignIn);
                    }
                });
                ui.label(
                    theme::muted("Only busy times are shared with your group, never event titles.")
                        .size(12.5),
                );
            } else {
                ui.label("Google sign-in isn’t set up yet.");
                ui.add_space(4.0);
                ui.label(
                    theme::muted(format!(
                        "Save a Desktop app OAuth client as JSON in {}",
                        app.dirs.config.join("google.json").display()
                    ))
                    .size(12.5),
                );
                ui.label(
                    theme::muted(r#"Format: {"client_id": "...", "client_secret": "..."}"#)
                        .size(12.5),
                );
            }
            if !app.google_view.status.is_empty() {
                ui.add_space(8.0);
                ui.label(theme::muted(app.google_view.status.as_str()).size(12.5));
            }
        });
        ui.add_space(kit::GAP);

        kit::section(ui, "Working hours");
        kit::card(ui, |ui| {
            let (mut start, mut end) = app.day_hours;
            let mut changed = false;
            kit::setting(ui, "Starts", |ui| {
                changed |= ui
                    .add(egui::DragValue::new(&mut start).range(0..=22).suffix(":00"))
                    .changed();
            });
            kit::setting(ui, "Ends", |ui| {
                changed |= ui
                    .add(egui::DragValue::new(&mut end).range(1..=23).suffix(":00"))
                    .changed();
            });
            ui.label(
                theme::muted("Shared free time is only offered between these hours.").size(12.5),
            );
            if changed {
                if end <= start {
                    app.report("Working hours", "the day must end after it starts");
                } else {
                    app.save_day_hours(start, end);
                }
            }
        });
        ui.add_space(kit::GAP);

        kit::section(ui, "Your data");
        kit::card(ui, |ui| {
            ui.label("Stored on this computer");
            ui.label(
                theme::muted(app.dirs.state.display().to_string())
                    .size(12.0)
                    .monospace(),
            );
            ui.label(
                theme::muted("Notes, schedule, spending and focus history never leave it.")
                    .size(12.5),
            );
        });
        ui.add_space(kit::GAP);

        kit::section(ui, "Studydesk");
        kit::card(ui, |ui| {
            kit::setting(ui, "Quit Studydesk", |ui| {
                if ui.add(widgets::secondary("Quit")).clicked() {
                    app.quit = true;
                }
            });
        });
    }
}
