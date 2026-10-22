use crate::kit;
use crate::state::AppState;
use crate::theme;
use crate::widgets;

#[derive(Default)]
pub struct Settings;

impl Settings {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::page(ui, "Settings", "", |_| {});

        kit::section(ui, "Appearance");
        kit::card(ui, |ui| {
            kit::setting(ui, "Colour theme", |ui| {
                let current = theme::current();
                let mut chosen = None;
                egui::ComboBox::from_id_salt("studydesk.theme")
                    .selected_text(current.name)
                    .show_ui(ui, |ui| {
                        for option in &theme::THEMES {
                            if ui
                                .selectable_label(option.id == current.id, option.name)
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
