use std::time::{Duration, Instant};

use egui::{Align, Id, Layout, Sense, vec2};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use studydesk_core::notes::{self, Note};

use crate::kit::{self, Icon};
use crate::motion;
use crate::state::AppState;
use crate::theme;
use crate::widgets;

/// How long after the last keystroke a note is saved.
const AUTOSAVE_AFTER: Duration = Duration::from_millis(800);
const LIST_WIDTH: f32 = 270.0;
const ROW_HEIGHT: f32 = 62.0;

#[derive(Default)]
pub struct Notes {
    open: Option<Note>,
    dirty_since: Option<Instant>,
    search: String,
    /// Set by Ctrl+F: put the cursor in the search field next frame.
    focus_search: bool,
    /// The open note is waiting for the person to confirm its deletion.
    confirm_delete: bool,
    preview: usize,
    cache: CommonMarkCache,
}

impl Notes {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::page(ui, "Notes", "", |ui| {
            if ui.add(widgets::primary("New note")).clicked() {
                self.new_note(app);
            }
        });

        // Fill the window below the page header.
        let height = (ui.ctx().content_rect().height() - 260.0).max(420.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(LIST_WIDTH);
                kit::card(ui, |ui| {
                    ui.set_min_height(height);
                    self.list(ui, app, height - 60.0);
                });
            });
            ui.add_space(kit::GAP / 2.0);
            ui.vertical(|ui| {
                ui.set_min_width(ui.available_width());
                kit::card(ui, |ui| {
                    ui.set_min_height(height);
                    self.editor(ui, height - 110.0);
                });
            });
        });
        self.confirm_delete(ui.ctx(), app);
    }

    /// Puts the cursor in the search field.
    pub fn focus_search(&mut self) {
        self.focus_search = true;
    }

    fn confirm_delete(&mut self, ctx: &egui::Context, app: &mut AppState) {
        if !self.confirm_delete {
            return;
        }
        let Some(note) = self.open.as_ref() else {
            self.confirm_delete = false;
            return;
        };
        let title = if note.title.trim().is_empty() {
            "Untitled"
        } else {
            note.title.trim()
        };
        match kit::confirm(
            ctx,
            Id::new("notes.confirm-delete"),
            &format!("Delete {title}?"),
            "The note is removed for good.",
            "Delete",
        ) {
            Some(true) => {
                self.confirm_delete = false;
                if let Some(id) = note.id {
                    match notes::delete(&app.db, id) {
                        Ok(()) => app.reload_notes(),
                        Err(error) => app.report("Could not delete the note", error),
                    }
                }
                self.open = None;
                self.dirty_since = None;
            }
            Some(false) => self.confirm_delete = false,
            None => {}
        }
    }

    /// Saves the open note and starts an empty one.
    pub fn new_note(&mut self, app: &mut AppState) {
        self.flush(app);
        self.open = Some(Note::new());
        self.dirty_since = Some(Instant::now());
    }

    fn list(&mut self, ui: &mut egui::Ui, app: &mut AppState, height: f32) {
        let search = ui.add(
            kit::field(&mut self.search)
                .hint_text("Search  (Ctrl+F)")
                .desired_width(f32::INFINITY),
        );
        if std::mem::take(&mut self.focus_search) {
            search.request_focus();
        }
        ui.add_space(10.0);

        let needle = self.search.to_lowercase();
        let visible: Vec<Note> = app
            .cache
            .notes
            .iter()
            .filter(|note| {
                needle.is_empty()
                    || note.title.to_lowercase().contains(&needle)
                    || note.body.to_lowercase().contains(&needle)
            })
            .cloned()
            .collect();

        if visible.is_empty() {
            let text = if needle.is_empty() {
                "No notes yet"
            } else {
                "Nothing matches"
            };
            ui.add_space(20.0);
            ui.vertical_centered(|ui| ui.label(theme::muted(text)));
            return;
        }

        let mut chosen = None;
        egui::ScrollArea::vertical()
            .id_salt("note-list")
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for note in visible {
                    let selected = self.open.as_ref().and_then(|open| open.id) == note.id;
                    if note_row(ui, &note, selected) {
                        chosen = Some(note);
                    }
                    ui.add_space(2.0);
                }
            });
        if let Some(note) = chosen {
            self.flush(app);
            self.open = Some(note);
        }
    }

    fn editor(&mut self, ui: &mut egui::Ui, height: f32) {
        let Some(note) = self.open.as_mut() else {
            kit::empty(ui, "Pick a note", "Or start a new one with New note.");
            return;
        };

        let mut changed = false;
        let mut delete = false;
        ui.horizontal(|ui| {
            let mut mode = self.preview;
            kit::segmented(ui, Id::new("notes-mode"), &["Write", "Preview"], &mut mode);
            self.preview = mode;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                delete = kit::icon_button(ui, Icon::Close, "Delete note").clicked();
            });
        });
        ui.add_space(12.0);

        if delete {
            self.confirm_delete = true;
        }

        changed |= ui
            .add(
                egui::TextEdit::singleline(&mut note.title)
                    .font(theme::font(fastframe_fonts::Weight::SemiBold, 24.0))
                    .frame(egui::Frame::NONE)
                    .hint_text("Title")
                    .desired_width(f32::INFINITY),
            )
            .changed();
        ui.add_space(4.0);
        kit::divider(ui);
        ui.add_space(12.0);

        if self.preview == 1 {
            egui::ScrollArea::vertical()
                .id_salt("note-preview")
                .max_height(height)
                .show(ui, |ui| {
                    CommonMarkViewer::new().show(ui, &mut self.cache, &note.body);
                });
        } else {
            changed |= ui
                .add(
                    egui::TextEdit::multiline(&mut note.body)
                        .frame(egui::Frame::NONE)
                        .font(egui::FontId::proportional(15.5))
                        .desired_width(f32::INFINITY)
                        .min_size(vec2(0.0, height))
                        .hint_text("Start writing…"),
                )
                .changed();
        }
        if changed {
            self.dirty_since.get_or_insert_with(Instant::now);
        }
    }

    /// Saves the open note once typing has paused. Called every frame, on any
    /// tab.
    pub fn autosave_if_due(&mut self, app: &mut AppState) {
        let Some(since) = self.dirty_since else {
            return;
        };
        if since.elapsed() >= AUTOSAVE_AFTER {
            self.flush(app);
        }
    }

    /// Whether a note has edits that are not saved yet.
    pub fn is_dirty(&self) -> bool {
        self.dirty_since.is_some()
    }

    /// Saves the open note if it has unsaved edits.
    pub fn flush(&mut self, app: &mut AppState) {
        if self.dirty_since.take().is_none() {
            return;
        }
        if let Some(note) = self.open.as_mut() {
            match notes::save(&app.db, note) {
                Ok(()) => app.reload_notes(),
                Err(error) => app.report("Could not save the note", error),
            }
        }
    }
}

/// One note in the list: its title, a preview, and a marker when selected.
/// Returns true when it was clicked.
fn note_row(ui: &mut egui::Ui, note: &Note, selected: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, ROW_HEIGHT), Sense::click());
    let hover = motion::tween(
        ui,
        response.id.with("hover"),
        f32::from(u8::from(response.hovered() && !selected)),
        0.12,
        motion::ease_out,
    );
    let emphasis = motion::tween(
        ui,
        response.id.with("selected"),
        f32::from(u8::from(selected)),
        0.18,
        motion::ease_out,
    );
    let fill = theme::hover_fill().gamma_multiply((hover * 0.6).max(emphasis * 1.4).min(1.0));
    if fill.a() > 0 {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(theme::RADIUS_SMALL), fill);
    }
    if emphasis > 0.0 {
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::same(theme::RADIUS_SMALL),
            egui::Stroke::new(1.0, theme::palette().outline.gamma_multiply(emphasis)),
            egui::StrokeKind::Inside,
        );
    }

    let title = if note.title.trim().is_empty() {
        "Untitled"
    } else {
        note.title.as_str()
    };
    let preview: String = note
        .body
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("No text yet")
        .chars()
        .take(60)
        .collect();
    // Long titles and previews stop at the row's edge.
    let painter = ui.painter_at(egui::Rect::from_min_max(
        rect.min,
        rect.max - vec2(10.0, 0.0),
    ));
    painter.text(
        rect.left_top() + vec2(12.0, 12.0),
        egui::Align2::LEFT_TOP,
        title,
        theme::font(fastframe_fonts::Weight::Medium, 14.0),
        theme::palette().ink,
    );
    painter.text(
        rect.left_top() + vec2(12.0, 34.0),
        egui::Align2::LEFT_TOP,
        preview,
        egui::FontId::proportional(12.5),
        theme::palette().ink_soft,
    );
    response.clicked()
}
