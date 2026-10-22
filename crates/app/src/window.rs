//! The window: browser-style tabs across the top, the selected view on the
//! sheet below. Its state lives in `AppState`, which the shell keeps across
//! window closes.

use std::time::Duration;

use egui::{Frame, Id, Margin, ViewportCommand};
use fastframe_shell::Held;

use crate::motion::{self, ease_out_back};
use crate::state::{AppState, Tab, ToastKind};
use crate::tabs::{self, Tab as TabItem};
use crate::theme;
use crate::views::{notes, pomodoro, schedule, settings, spending};

const REPAINT_WHILE_BUSY: Duration = Duration::from_millis(250);
const PAGE_IN: f32 = 0.55;
const TOAST_IN: f32 = 0.5;

#[derive(Default)]
struct Views {
    notes: notes::Notes,
    pomodoro: pomodoro::Pomodoro,
    schedule: schedule::Schedule,
    spending: spending::Spending,
    settings: settings::Settings,
}

pub struct Window {
    app: Held<AppState>,
    views: Views,
}

impl Window {
    pub fn new(app: Held<AppState>) -> Self {
        Self {
            app,
            views: Views::default(),
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // Keep whatever was typed, even if the window closes mid-edit.
        self.views.notes.flush(&mut self.app);
    }
}

const SHOWN_TAB: &str = "studydesk.shown-tab";
const TOAST_SHOWN: &str = "studydesk.toast-shown";

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        theme::animate(&ctx);
        let app: &mut AppState = &mut self.app;
        let views = &mut self.views;

        app.window_open = true;
        app.tick();
        if app.take_hide() || app.quit {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if app.take_show() {
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
        // Save a note's edits even after switching away from Notes.
        views.notes.autosave_if_due(app);
        if app.timer.running() || views.notes.is_dirty() {
            ctx.request_repaint_after(REPAINT_WHILE_BUSY);
        }

        // A new tab slides its page in.
        let shown_id = Id::new(SHOWN_TAB);
        let shown: Option<Tab> = ui.data(|data| data.get_temp(shown_id));
        if shown != Some(app.tab) {
            motion::restart(ui, Id::new("studydesk.page"), PAGE_IN);
            ui.data_mut(|data| data.insert_temp(shown_id, app.tab));
        }

        egui::Panel::top("tabs")
            .frame(
                Frame::NONE
                    .fill(theme::palette().background)
                    .inner_margin(Margin {
                        left: 18,
                        right: 18,
                        top: 12,
                        bottom: 0,
                    }),
            )
            .show(ui, |ui| {
                let running = app.timer.running();
                let items = Tab::ALL.map(|tab| TabItem {
                    value: tab,
                    label: tab.label(),
                    marked: running && tab == Tab::Pomodoro,
                });
                tabs::strip(ui, &items, &mut app.tab);
            });

        // The status message springs in from below, and stays until dismissed.
        let toast_id = Id::new(TOAST_SHOWN);
        let had_toast: bool = ui.data(|data| data.get_temp(toast_id)).unwrap_or(false);
        let has_toast = app.toast.is_some();
        if has_toast && !had_toast {
            motion::restart(ui, Id::new("studydesk.toast"), TOAST_IN);
        }
        ui.data_mut(|data| data.insert_temp(toast_id, has_toast));

        if let Some(toast) = app.toast.clone() {
            let p = motion::entrance(ui, Id::new("studydesk.toast"), ease_out_back);
            let lift = ((1.0 - p) * 18.0).max(0.0);
            egui::Panel::bottom("status")
                .frame(
                    Frame::NONE
                        .fill(theme::palette().background)
                        .inner_margin(Margin {
                            left: 18,
                            right: 18,
                            top: 8 + lift as i8,
                            bottom: 8,
                        }),
                )
                .show(ui, |ui| {
                    ui.set_opacity(p.clamp(0.0, 1.0));
                    ui.horizontal(|ui| {
                        let colour = match toast.kind {
                            ToastKind::Info => theme::palette().ink,
                            ToastKind::Error => theme::palette().danger,
                        };
                        ui.colored_label(colour, toast.text);
                        if ui.add(crate::widgets::chip("Dismiss")).clicked() {
                            app.toast = None;
                        }
                    });
                });
        }

        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(theme::palette().background)
                    .inner_margin(Margin {
                        left: 18,
                        right: 18,
                        top: 0,
                        bottom: 18,
                    }),
            )
            .show(ui, |ui| {
                let p = motion::entrance(ui, Id::new("studydesk.page"), ease_out_back);
                let fade = p.clamp(0.0, 1.0);
                let rise = ((1.0 - p) * 18.0).max(0.0);
                theme::sheet().show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    ui.set_opacity(fade);
                    ui.add_space(rise);
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| match app.tab {
                            Tab::Schedule => views.schedule.show(ui, app),
                            Tab::Pomodoro => views.pomodoro.show(ui, app),
                            Tab::Spending => views.spending.show(ui, app),
                            Tab::Notes => views.notes.show(ui, app),
                            Tab::Settings => views.settings.show(ui, app),
                        });
                });
            });
    }
}
