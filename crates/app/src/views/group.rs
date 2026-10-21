use chrono::{Duration, Local};
use studydesk_core::availability::Interval;

use super::week;
use crate::google::Job;
use crate::kit::{self, Icon};
use crate::state::{AppState, MAX_BOOKING_HOURS, Tab};
use crate::theme;
use crate::widgets;

#[derive(Default)]
pub struct Group {
    invite_text: String,
    create_open: bool,
    new_name: String,
    invite: String,
    title: String,
}

impl Group {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        if app.google_view.email.is_none() {
            self.signed_out(ui, app);
            return;
        }

        let selected_name = app
            .google_view
            .selected
            .as_ref()
            .and_then(|id| {
                app.google_view
                    .groups
                    .iter()
                    .find(|group| &group.calendar_id == id)
            })
            .map(|group| group.name.clone());
        let subtitle = selected_name
            .clone()
            .unwrap_or_else(|| "No group selected".to_string());

        kit::page(ui, "Groups", &subtitle, |ui| {
            if ui.add(widgets::secondary("Create group")).clicked() {
                self.create_open = true;
            }
            let idle = !app.google_view.busy;
            let has_group = app.google_view.selected.is_some();
            if ui
                .add_enabled(idle && has_group, widgets::primary("Share my availability"))
                .clicked()
            {
                app.publish_now();
            }
            if app.google_view.busy {
                ui.spinner();
            }
        });

        if app.google_view.groups.is_empty() {
            kit::card(ui, |ui| {
                kit::empty(
                    ui,
                    "No group yet",
                    "Create one and invite the people you study with. You will see when everyone is free.",
                );
                ui.vertical_centered(|ui| {
                    if ui.add(widgets::primary("Create a group")).clicked() {
                        self.create_open = true;
                    }
                });
            });
            self.create_window(ui, app);
            return;
        }

        self.group_picker(ui, app);
        if !app.google_view.status.is_empty() {
            ui.add_space(6.0);
            ui.label(theme::muted(app.google_view.status.as_str()).size(12.5));
        }
        ui.add_space(kit::GAP);

        let Some(overlay) = app.google_view.overlay.clone() else {
            kit::card(ui, |ui| {
                ui.label(theme::muted("Loading the group…"));
            });
            self.create_window(ui, app);
            return;
        };
        let (start_hour, end_hour) = app.day_hours;

        kit::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (index, email) in overlay.members.iter().enumerate() {
                    let colour = theme::PALETTE[index % theme::PALETTE.len()];
                    let you = app.google_view.email.as_deref() == Some(email.as_str());
                    let name = if you {
                        format!("{email} (you)")
                    } else {
                        email.clone()
                    };
                    ui.colored_label(colour, "●");
                    ui.label(egui::RichText::new(name).size(13.0));
                    ui.add_space(14.0);
                }
            });
            ui.add_space(12.0);
            let today = Local::now().date_naive();
            week::draw(
                ui,
                today,
                7,
                (start_hour, end_hour),
                &overlay.blocks,
                &overlay.free,
                380.0,
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let (swatch, _) =
                    ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    swatch,
                    egui::CornerRadius::same(3),
                    theme::FREE.gamma_multiply(0.5),
                );
                ui.label(theme::muted("Everyone is free").size(12.5));
            });
        });
        ui.add_space(kit::GAP);

        ui.columns(2, |columns| {
            kit::card(&mut columns[0], |ui| {
                self.free_times(ui, app, &overlay.slots)
            });
            kit::card(&mut columns[1], |ui| {
                kit::section(ui, "Booked sessions");
                if overlay.sessions.is_empty() {
                    ui.label(theme::muted("Nothing booked yet."));
                }
                for session in &overlay.sessions {
                    kit::row(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(&session.title).strong());
                            ui.label(
                                theme::muted(format!(
                                    "{} · {}",
                                    session.interval.start.format("%a %d %b %H:%M"),
                                    short_name(&session.owner)
                                ))
                                .size(12.5),
                            );
                        });
                    });
                }
            });
        });

        ui.add_space(kit::GAP);
        self.invite_card(ui, app);
        self.create_window(ui, app);
    }

    fn signed_out(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::page(ui, "Groups", "Share when you are free", |_| {});
        kit::card(ui, |ui| {
            kit::empty(
                ui,
                "Connect Google to start",
                "Groups use a shared Google calendar. Only busy times are shared, never event titles.",
            );
            ui.vertical_centered(|ui| {
                if ui.add(widgets::primary("Go to Settings")).clicked() {
                    app.tab = Tab::Settings;
                }
            });
            if !app.google_view.status.is_empty() {
                ui.add_space(8.0);
                ui.vertical_centered(|ui| ui.label(theme::muted(app.google_view.status.as_str())));
            }
        });
    }

    fn invite_card(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let Some(calendar_id) = app.google_view.selected.clone() else {
            return;
        };
        kit::card(ui, |ui| {
            kit::section(ui, "Invite people");
            ui.label(
                theme::muted(
                    "Type their Google email addresses, separated by commas. They will get access \
                     to this group's calendar, and the group appears for them once they sign in to Studydesk.",
                )
                .size(12.5),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.invite_text)
                        .hint_text("friend@gmail.com, classmate@gmail.com")
                        .desired_width(ui.available_width() - 130.0),
                );
                let emails = parse_emails(&self.invite_text);
                let ready = !emails.is_empty() && !app.google_view.busy;
                if ui
                    .add_enabled(ready, widgets::primary("Send invites"))
                    .clicked()
                {
                    self.invite_text.clear();
                    app.send_google(Job::Invite {
                        calendar_id,
                        emails,
                    });
                }
            });
        });
    }

    fn group_picker(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let groups = app.google_view.groups.clone();
        let selected_name = app
            .google_view
            .selected
            .as_ref()
            .and_then(|id| groups.iter().find(|group| &group.calendar_id == id))
            .map_or("Choose a group", |group| group.name.as_str())
            .to_string();
        let mut chosen = None;
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("group-picker")
                .selected_text(selected_name)
                .width(240.0)
                .show_ui(ui, |ui| {
                    for group in &groups {
                        let is_selected =
                            app.google_view.selected.as_deref() == Some(group.calendar_id.as_str());
                        if ui.selectable_label(is_selected, &group.name).clicked() {
                            chosen = Some(group.calendar_id.clone());
                        }
                    }
                });
            if kit::icon_button(ui, Icon::Plus, "Create group").clicked() {
                self.create_open = true;
            }
            if let Some(id) = app.google_view.selected.clone()
                && ui
                    .add_enabled(!app.google_view.busy, widgets::secondary("Refresh"))
                    .clicked()
            {
                app.send_google(Job::Load { calendar_id: id });
            }
        });
        if let Some(id) = chosen {
            app.google_view.selected = Some(id.clone());
            app.google_view.overlay = None;
            app.send_google(Job::Load { calendar_id: id });
        }
    }

    fn free_times(&mut self, ui: &mut egui::Ui, app: &mut AppState, slots: &[Interval]) {
        kit::section(ui, "Free together");
        if slots.is_empty() {
            kit::empty(
                ui,
                "No shared free time",
                "Nothing in the next two weeks fits everyone.",
            );
            return;
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.title)
                .hint_text("Session title, e.g. Exam prep")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(8.0);
        egui::ScrollArea::vertical()
            .id_salt("free-times")
            .max_height(300.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for slot in slots.iter().take(60) {
                    kit::row(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(slot.start.format("%a %d %b").to_string())
                                    .strong(),
                            );
                            ui.label(
                                theme::muted(format!(
                                    "{}–{}",
                                    slot.start.format("%H:%M"),
                                    slot.end.format("%H:%M")
                                ))
                                .size(12.5),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(widgets::primary("Book").small()).clicked() {
                                self.book(app, *slot);
                            }
                        });
                    });
                }
            });
    }

    fn book(&mut self, app: &mut AppState, slot: Interval) {
        let Some(calendar_id) = app.google_view.selected.clone() else {
            return;
        };
        let end = slot
            .end
            .min(slot.start + Duration::hours(MAX_BOOKING_HOURS));
        let title = match self.title.trim() {
            "" => "Study session".to_string(),
            typed => typed.to_string(),
        };
        if let Some(interval) = Interval::new(slot.start, end) {
            app.send_google(Job::Book {
                calendar_id,
                title,
                interval,
            });
        }
    }

    fn create_window(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let mut open = self.create_open;
        let mut create = false;
        kit::form_window("New group")
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_name)
                        .hint_text("Group name")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(8.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.invite)
                        .hint_text("Emails to invite, separated by commas")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.label(
                    theme::muted(
                        "Each person needs a Google account. Invites are added as editors.",
                    )
                    .size(12.0),
                );
                ui.add_space(14.0);
                let name = self.new_name.trim().to_string();
                let ready = !name.is_empty() && !app.google_view.busy;
                if ui
                    .add_enabled(ready, widgets::primary("Create group"))
                    .clicked()
                {
                    create = true;
                }
            });
        self.create_open = open;

        if create {
            let invite = parse_emails(&self.invite);
            let name = std::mem::take(&mut self.new_name);
            self.invite.clear();
            self.create_open = false;
            app.send_google(Job::CreateGroup {
                name: name.trim().to_string(),
                invite,
            });
        }
    }
}

/// Splits a comma-separated list into lowercase email addresses, dropping
/// anything that does not contain an '@'.
fn parse_emails(text: &str) -> Vec<String> {
    text.split(',')
        .map(|email| email.trim().to_lowercase())
        .filter(|email| email.contains('@'))
        .collect()
}

fn short_name(email: &str) -> String {
    email.split('@').next().unwrap_or(email).to_string()
}
