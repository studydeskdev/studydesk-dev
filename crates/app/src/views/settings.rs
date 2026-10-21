use crate::kit;
use crate::state::AppState;
use crate::theme;
use crate::widgets;

#[derive(Default)]
pub struct Settings;

impl Settings {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::page(ui, "Settings", "", |_| {});

        kit::section(ui, "Your data");
        kit::card(ui, |ui| {
            ui.label("Stored on this computer");
            ui.label(
                theme::muted(app.dirs.state.display().to_string())
                    .size(12.0)
                    .monospace(),
            );
            ui.label(
                theme::muted("Schedule, spending, notes and focus history never leave it.")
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
