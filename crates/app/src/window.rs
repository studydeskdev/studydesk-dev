//! The window: a top bar with the app name, the running timer and the
//! settings button, section tabs under it, and the selected page below,
//! centred. Its state lives in `AppState`, which the shell keeps across
//! window closes.

use std::time::Duration;

use egui::{
    Align, Align2, Frame, Id, Key, Layout, Margin, Modifiers, Sense, ViewportCommand, vec2,
};
use fastframe_fonts::Weight;
use fastframe_shell::Held;
use studydesk_core::pomodoro::Phase;

use crate::kit::{self, Icon};
use crate::motion::{self, ease_out};
use crate::state::{AppState, Tab, ToastKind};
use crate::tabs::{self, Tab as TabItem};
use crate::theme;
use crate::views::{notes, pomodoro, schedule, settings, spending, tasks, today};

const REPAINT_WHILE_BUSY: Duration = Duration::from_millis(250);
const PAGE_IN: f32 = 0.25;
const TOAST_IN: f32 = 0.25;
/// How long a message that is not an error stays up.
const INFO_TOAST_SECS: f64 = 4.0;

#[derive(Default)]
struct Views {
    notes: notes::Notes,
    pomodoro: pomodoro::Pomodoro,
    schedule: schedule::Schedule,
    spending: spending::Spending,
    settings: settings::Settings,
    tasks: tasks::Tasks,
    today: today::Today,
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
const TOAST_TEXT: &str = "studydesk.toast-text";
const TOAST_AT: &str = "studydesk.toast-at";

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        theme::animate(&ctx);
        let app: &mut AppState = &mut self.app;
        let views = &mut self.views;

        app.window_open = true;
        app.tick();
        if std::mem::take(&mut app.restored) {
            // Forms and open notes belong to the data before the restore.
            *views = Views::default();
        }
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
        shortcuts(&ctx, app, views);

        // A new page fades and rises into place.
        let shown_id = Id::new(SHOWN_TAB);
        let shown: Option<Tab> = ui.data(|data| data.get_temp(shown_id));
        if shown != Some(app.tab) {
            motion::restart(ui, Id::new("studydesk.page"), PAGE_IN);
            ui.data_mut(|data| data.insert_temp(shown_id, app.tab));
            if shown.is_some() {
                app.remember_tab();
            }
        }

        egui::Panel::top("bar")
            .frame(
                Frame::NONE
                    .fill(theme::palette().surface)
                    .inner_margin(Margin {
                        left: 24,
                        right: 24,
                        top: 10,
                        bottom: 0,
                    }),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(36.0);
                    wordmark(ui);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if kit::icon_button(ui, Icon::Settings, "Settings (Ctrl+,)").clicked() {
                            app.tab = Tab::Settings;
                        }
                        ui.add_space(4.0);
                        timer_pill(ui, app);
                    });
                });
                let items = Tab::BAR.map(|tab| TabItem {
                    value: tab,
                    label: tab.label(),
                });
                ui.horizontal(|ui| {
                    // Line the first label up with the wordmark.
                    ui.add_space(-12.0);
                    tabs::strip(ui, &items, &mut app.tab);
                });
            });

        toast(&ctx, ui, app);

        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(theme::palette().background)
                    .inner_margin(Margin::symmetric(24, 0)),
            )
            .show(ui, |ui| {
                let p = motion::entrance(ui, Id::new("studydesk.page"), ease_out);
                let rise = (1.0 - p) * 8.0;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        kit::centred(ui, kit::CONTENT_WIDTH, |ui| {
                            ui.set_opacity(p.clamp(0.0, 1.0));
                            ui.add_space(24.0 + rise);
                            match app.tab {
                                Tab::Today => views.today.show(ui, app),
                                Tab::Schedule => views.schedule.show(ui, app),
                                Tab::Tasks => views.tasks.show(ui, app),
                                Tab::Pomodoro => views.pomodoro.show(ui, app),
                                Tab::Spending => views.spending.show(ui, app),
                                Tab::Notes => views.notes.show(ui, app),
                                Tab::Settings => views.settings.show(ui, app),
                            }
                            ui.add_space(32.0);
                        });
                    });
            });
    }
}

/// The app's name with a small blue mark, as in the tray.
fn wordmark(ui: &mut egui::Ui) {
    let (dot, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
    ui.painter()
        .circle_filled(dot.center(), 8.0, theme::palette().accent);
    ui.add_space(2.0);
    ui.label(
        egui::RichText::new("Studydesk")
            .font(theme::font(Weight::SemiBold, 15.0))
            .color(theme::palette().ink),
    );
}

/// The time left while a focus session or break is under way. Clicking it
/// opens Focus.
fn timer_pill(ui: &mut egui::Ui, app: &mut AppState) {
    let running = app.timer.running();
    if !running && app.timer.elapsed_secs() == 0 {
        return;
    }
    let palette = theme::palette();
    let remaining = app.timer.remaining_secs();
    let text = format!("{:02}:{:02}", remaining / 60, remaining % 60);
    let galley = ui
        .painter()
        .layout_no_wrap(text, theme::mono(13.0), palette.ink);
    let size = vec2(galley.size().x + 36.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_text(if running { "Focus" } else { "Focus (paused)" });
    let hover = motion::tween(
        ui,
        response.id.with("hover"),
        f32::from(u8::from(response.hovered())),
        0.12,
        ease_out,
    );
    let fill = motion::mix(theme::hover_fill(), palette.outline, hover);
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(14), fill);

    let dot_colour = match app.timer.phase() {
        Phase::Work => palette.accent,
        Phase::ShortBreak | Phase::LongBreak => palette.free,
    };
    let dot_colour = if running {
        dot_colour
    } else {
        dot_colour.gamma_multiply(0.4)
    };
    ui.painter()
        .circle_filled(rect.left_center() + vec2(14.0, 0.0), 4.0, dot_colour);
    let text_colour = if running {
        palette.ink
    } else {
        palette.ink_soft
    };
    ui.painter().galley_with_override_text_color(
        rect.left_center() + vec2(24.0, -galley.size().y / 2.0),
        galley,
        text_colour,
    );
    if response.clicked() {
        app.tab = Tab::Pomodoro;
    }
}

/// A message card that rises in at the bottom centre. Errors stay until
/// dismissed; other messages leave on their own.
fn toast(ctx: &egui::Context, ui: &mut egui::Ui, app: &mut AppState) {
    let now = ui.input(|input| input.time);
    let text_id = Id::new(TOAST_TEXT);
    let at_id = Id::new(TOAST_AT);
    let Some(toast) = app.toast.clone() else {
        ui.data_mut(|data| data.remove::<String>(text_id));
        return;
    };
    let last: Option<String> = ui.data(|data| data.get_temp(text_id));
    if last.as_deref() != Some(toast.text.as_str()) {
        motion::restart(ui, Id::new("studydesk.toast"), TOAST_IN);
        ui.data_mut(|data| {
            data.insert_temp(text_id, toast.text.clone());
            data.insert_temp(at_id, now);
        });
    }
    if toast.kind == ToastKind::Info {
        let since: f64 = ui.data(|data| data.get_temp(at_id)).unwrap_or(now);
        if now - since >= INFO_TOAST_SECS {
            app.toast = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_secs_f64(INFO_TOAST_SECS - (now - since)));
    }

    let p = motion::entrance(ui, Id::new("studydesk.toast"), ease_out);
    let palette = theme::palette();
    egui::Area::new(Id::new("studydesk.toast-area"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -24.0 + (1.0 - p) * 12.0))
        .show(ctx, |ui| {
            ui.set_opacity(p.clamp(0.0, 1.0));
            Frame::NONE
                .fill(palette.surface)
                .stroke(egui::Stroke::new(1.0, palette.outline))
                .corner_radius(theme::RADIUS)
                .shadow(ui.visuals().popup_shadow)
                .inner_margin(Margin {
                    left: 16,
                    right: 8,
                    top: 8,
                    bottom: 8,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let colour = match toast.kind {
                            ToastKind::Info => palette.free,
                            ToastKind::Error => palette.danger,
                        };
                        let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 4.0, colour);
                        ui.label(egui::RichText::new(&toast.text).color(palette.ink));
                        ui.add_space(8.0);
                        if ui.add(crate::widgets::chip("Dismiss")).clicked() {
                            app.toast = None;
                        }
                    });
                });
        });
}

/// Ctrl+1… picks a tab, Ctrl+, opens Settings, Ctrl+N adds on the current
/// page, Ctrl+F searches notes, and Space starts or pauses the timer on
/// Focus.
fn shortcuts(ctx: &egui::Context, app: &mut AppState, views: &mut Views) {
    const NUMBERS: [Key; 9] = [
        Key::Num1,
        Key::Num2,
        Key::Num3,
        Key::Num4,
        Key::Num5,
        Key::Num6,
        Key::Num7,
        Key::Num8,
        Key::Num9,
    ];
    let (picked, settings, new, find) = ctx.input_mut(|input| {
        let picked = Tab::BAR
            .iter()
            .zip(NUMBERS)
            .find(|(_, key)| input.consume_key(Modifiers::COMMAND, *key))
            .map(|(tab, _)| *tab);
        let settings = input.consume_key(Modifiers::COMMAND, Key::Comma);
        let new = input.consume_key(Modifiers::COMMAND, Key::N);
        let find = app.tab == Tab::Notes && input.consume_key(Modifiers::COMMAND, Key::F);
        (picked, settings, new, find)
    });
    if find {
        views.notes.focus_search();
    }
    if let Some(tab) = picked {
        app.tab = tab;
    }
    if settings {
        app.tab = Tab::Settings;
    }
    if new {
        match app.tab {
            Tab::Notes => views.notes.new_note(app),
            Tab::Spending => views.spending.open_expense(app),
            Tab::Schedule => views.schedule.open_class(),
            Tab::Tasks => views.tasks.focus_add(),
            Tab::Today | Tab::Pomodoro | Tab::Settings => {}
        }
    }
    let typing = ctx.egui_wants_keyboard_input();
    if app.tab == Tab::Pomodoro
        && !typing
        && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Space))
    {
        app.toggle_timer();
    }
}
