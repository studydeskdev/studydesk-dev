use std::collections::HashMap;

use chrono::{Datelike, Local, NaiveDate};
use egui::{Align, Id, Layout};
use egui_plot::{Bar, BarChart, Plot};
use studydesk_core::spending::{self, Entry};

use crate::kit::{self, Icon};
use crate::state::AppState;
use crate::theme;
use crate::widgets;

pub struct Spending {
    expense_open: bool,
    categories_open: bool,
    amount: String,
    category_id: Option<i64>,
    note: String,
    day: String,
    category_name: String,
    budget_inputs: HashMap<i64, String>,
    error: Option<String>,
}

impl Default for Spending {
    fn default() -> Self {
        Self {
            expense_open: false,
            categories_open: false,
            amount: String::new(),
            category_id: None,
            note: String::new(),
            day: Local::now().date_naive().format("%Y-%m-%d").to_string(),
            category_name: String::new(),
            budget_inputs: HashMap::new(),
            error: None,
        }
    }
}

impl Spending {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let (year, month) = app.cache.month;
        let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_default();

        kit::page(ui, "Spending", &first.format("%B %Y").to_string(), |ui| {
            if ui.add(widgets::primary("Add expense")).clicked() {
                self.open_expense();
            }
            if ui.add(widgets::secondary("Categories")).clicked() {
                self.categories_open = true;
            }
            if ui.add(widgets::secondary("Export CSV")).clicked() {
                self.export(app);
            }
            self.month_nav(ui, app);
        });
        ui.add_space(kit::GAP);

        kit::card(ui, |ui| self.summary(ui, app));
        ui.add_space(kit::GAP);

        ui.columns(2, |columns| {
            kit::card(&mut columns[0], |ui| self.budgets(ui, app));
            kit::card(&mut columns[1], |ui| self.expenses(ui, app));
        });

        // Errors from a form show inside it; others show here.
        if let Some(error) = self.error.clone()
            && !self.expense_open
            && !self.categories_open
        {
            ui.add_space(8.0);
            ui.colored_label(theme::palette().danger, error);
        }

        self.expense_window(ui, app);
        self.categories_window(ui, app);
    }

    fn month_nav(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let (year, month) = app.cache.month;
        // The header lays out right to left, so the arrows need their own order.
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            if kit::icon_button(ui, Icon::Left, "Previous month").clicked() {
                let (y, m) = if month == 1 {
                    (year - 1, 12)
                } else {
                    (year, month - 1)
                };
                app.set_month(y, m);
            }
            if kit::icon_button(ui, Icon::Right, "Next month").clicked() {
                let (y, m) = if month == 12 {
                    (year + 1, 1)
                } else {
                    (year, month + 1)
                };
                app.set_month(y, m);
            }
            if app.cache.month != current_month()
                && ui.add(widgets::chip("Back to today")).clicked()
            {
                let today = Local::now().date_naive();
                app.set_month(today.year(), today.month());
            }
        });
    }

    fn summary(&mut self, ui: &mut egui::Ui, app: &AppState) {
        let spent: i64 = app.cache.totals.iter().map(|total| total.spent_cents).sum();
        let budgeted: i64 = app
            .cache
            .totals
            .iter()
            .filter_map(|total| total.budget_cents)
            .sum();
        let left = budgeted - spent;

        ui.horizontal(|ui| {
            let third = ((ui.available_width() - 40.0) / 3.0).max(0.0);
            ui.vertical(|ui| {
                ui.set_width(third);
                kit::figure(ui, "Spent", &spending::format_cents(spent));
            });
            ui.vertical(|ui| {
                ui.set_width(third);
                kit::figure(ui, "Budgeted", &spending::format_cents(budgeted));
            });
            ui.vertical(|ui| {
                let value = if budgeted > 0 {
                    spending::format_cents(left)
                } else {
                    "No budgets".to_string()
                };
                kit::figure(ui, "Left to spend", &value);
            });
        });

        if app.cache.totals.iter().all(|total| total.spent_cents == 0) {
            return;
        }
        ui.add_space(kit::GAP / 2.0);
        let bars: Vec<Bar> = app
            .cache
            .totals
            .iter()
            .enumerate()
            .map(|(index, total)| {
                Bar::new(index as f64, total.spent_cents as f64 / 100.0)
                    .name(total.name.clone())
                    .width(0.55)
            })
            .collect();
        let names: Vec<String> = app
            .cache
            .totals
            .iter()
            .map(|total| total.name.clone())
            .collect();
        Plot::new("spending-chart")
            .height(120.0)
            .show_grid([false, false])
            .show_background(false)
            .show_axes([true, false])
            .x_axis_formatter(move |mark, _| {
                names
                    .get(mark.value.round() as usize)
                    .cloned()
                    .unwrap_or_default()
            })
            .allow_zoom(false)
            .allow_drag(false)
            .allow_scroll(false)
            .show(ui, |plot_ui| {
                plot_ui.bar_chart(BarChart::new("Spent", bars).color(theme::palette().accent));
            });
    }

    fn budgets(&mut self, ui: &mut egui::Ui, app: &AppState) {
        kit::section(ui, "Budgets");
        if app.cache.totals.is_empty() {
            kit::empty(ui, "No categories yet", "Add a category to start tracking.");
            return;
        }
        for total in &app.cache.totals {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&total.name).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    match total.budget_cents {
                        Some(budget) => {
                            ui.label(theme::muted(format!(
                                "{} of {}",
                                spending::format_cents(total.spent_cents),
                                spending::format_cents(budget)
                            )));
                        }
                        None => {
                            ui.label(theme::muted(format!(
                                "{} · no budget",
                                spending::format_cents(total.spent_cents)
                            )));
                        }
                    }
                });
            });
            if let Some(budget) = total.budget_cents.filter(|budget| *budget > 0) {
                let fraction = kit::ratio(total.spent_cents as f64, budget as f64);
                let tint = if fraction > 1.0 {
                    theme::palette().danger
                } else {
                    theme::palette().accent
                };
                kit::bar(
                    ui,
                    Id::new(("budget", total.name.as_str())),
                    fraction,
                    tint,
                    ui.available_width(),
                );
            }
            ui.add_space(12.0);
        }
    }

    fn expenses(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        kit::section(ui, "Expenses");
        if app.cache.entries.is_empty() {
            kit::empty(ui, "Nothing spent yet", "Add an expense to see it here.");
            return;
        }
        let entries = app.cache.entries.clone();
        egui::ScrollArea::vertical()
            .id_salt("expenses")
            .max_height(360.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for entry in entries {
                    kit::row(ui, |ui| {
                        ui.label(theme::muted(entry.day.format("%d %b").to_string()).size(12.5));
                        ui.add_space(8.0);
                        ui.vertical(|ui| {
                            ui.label(if entry.note.is_empty() {
                                "Expense".to_string()
                            } else {
                                entry.note.clone()
                            });
                            let name = app
                                .cache
                                .categories
                                .iter()
                                .find(|category| category.id == entry.category_id)
                                .map_or("—", |category| category.name.as_str());
                            ui.label(theme::muted(name).size(12.0));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if let Some(id) = entry.id
                                && kit::icon_button(ui, Icon::Close, "Delete").clicked()
                            {
                                self.delete_entry(app, id);
                            }
                            ui.label(
                                egui::RichText::new(spending::format_cents(entry.cents)).strong(),
                            );
                        });
                    });
                }
            });
    }

    fn open_expense(&mut self) {
        self.amount.clear();
        self.note.clear();
        self.day = Local::now().date_naive().format("%Y-%m-%d").to_string();
        self.error = None;
        self.expense_open = true;
    }

    fn expense_window(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let mut open = self.expense_open;
        let mut save = false;
        let categories = app.cache.categories.clone();
        if self.category_id.is_none() {
            self.category_id = categories.first().map(|category| category.id);
        }
        let selected = categories
            .iter()
            .find(|category| Some(category.id) == self.category_id)
            .map_or("Add a category first", |category| category.name.as_str())
            .to_string();

        kit::form_window("New expense")
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.amount)
                        .hint_text("€0.00")
                        .font(egui::TextStyle::Heading)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(10.0);
                kit::setting(ui, "Category", |ui| {
                    egui::ComboBox::from_id_salt("expense-category")
                        .selected_text(selected)
                        .width(190.0)
                        .show_ui(ui, |ui| {
                            for category in &categories {
                                ui.selectable_value(
                                    &mut self.category_id,
                                    Some(category.id),
                                    &category.name,
                                );
                            }
                        });
                });
                kit::setting(ui, "Date", |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.day).desired_width(190.0));
                });
                kit::setting(ui, "Note", |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.note)
                            .hint_text("Optional")
                            .desired_width(190.0),
                    );
                });
                kit::form_error(ui, self.error.as_deref());
                ui.add_space(14.0);
                if ui.add(widgets::primary("Add expense")).clicked() {
                    save = true;
                }
            });
        self.expense_open = open;

        if save {
            self.add_expense(app);
        }
    }

    fn add_expense(&mut self, app: &mut AppState) {
        let Some(cents) = spending::parse_amount(&self.amount) else {
            self.error = Some("The amount looks like 12.50".into());
            return;
        };
        let Some(category_id) = self.category_id else {
            self.error = Some("Add a category first".into());
            return;
        };
        let Ok(day) = NaiveDate::parse_from_str(self.day.trim(), "%Y-%m-%d") else {
            self.error = Some("The date looks like 2026-10-24".into());
            return;
        };
        let mut entry = Entry {
            id: None,
            cents,
            category_id,
            note: self.note.trim().to_string(),
            day,
        };
        match spending::save_entry(&app.db, &mut entry) {
            Ok(()) => {
                self.error = None;
                self.expense_open = false;
                // Show the expense in its month, which may not be the one on screen.
                app.set_month(day.year(), day.month());
            }
            Err(error) => self.error = Some(format!("Could not save: {error}")),
        }
    }

    fn delete_entry(&mut self, app: &mut AppState, id: i64) {
        match spending::delete_entry(&app.db, id) {
            Ok(()) => app.reload_spending(),
            Err(error) => self.error = Some(format!("Could not delete: {error}")),
        }
    }

    fn categories_window(&mut self, ui: &mut egui::Ui, app: &mut AppState) {
        let mut open = self.categories_open;
        kit::form_window("Categories")
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                let categories = app.cache.categories.clone();
                if categories.is_empty() {
                    ui.label(theme::muted("No categories yet."));
                }
                for category in categories {
                    let mut input = self
                        .budget_inputs
                        .remove(&category.id)
                        .unwrap_or_else(|| budget_text(category.budget_cents));
                    let mut delete = false;
                    let mut set = false;
                    kit::row(ui, |ui| {
                        ui.label(egui::RichText::new(&category.name).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            delete = kit::icon_button(ui, Icon::Close, "Delete").clicked();
                            set = ui.add(widgets::chip("Set")).clicked();
                            ui.add(
                                egui::TextEdit::singleline(&mut input)
                                    .hint_text("budget €")
                                    .desired_width(90.0),
                            );
                        });
                    });
                    if set {
                        self.set_budget(app, category.id, &input);
                    }
                    if delete {
                        self.delete_category(app, category.id);
                    } else {
                        self.budget_inputs.insert(category.id, input);
                    }
                }

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.category_name)
                            .hint_text("New category")
                            .desired_width(200.0),
                    );
                    if ui.add(widgets::primary("Add")).clicked() {
                        self.add_category(app);
                    }
                });
                kit::form_error(ui, self.error.as_deref());
            });
        self.categories_open = open;
    }

    fn set_budget(&mut self, app: &mut AppState, category_id: i64, input: &str) {
        let budget = if input.trim().is_empty() {
            Some(None)
        } else {
            spending::parse_amount(input).map(Some)
        };
        match budget {
            Some(budget) => match spending::set_budget(&app.db, category_id, budget) {
                Ok(()) => app.reload_spending(),
                Err(error) => self.error = Some(format!("Could not save: {error}")),
            },
            None => self.error = Some("A budget looks like 200".into()),
        }
    }

    fn add_category(&mut self, app: &mut AppState) {
        let name = self.category_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        match spending::add_category(&app.db, &name) {
            Ok(_) => {
                self.category_name.clear();
                self.error = None;
                app.reload_spending();
            }
            Err(error) => self.error = Some(format!("Could not add: {error}")),
        }
    }

    fn delete_category(&mut self, app: &mut AppState, id: i64) {
        match spending::delete_category(&app.db, id) {
            Ok(()) => {
                self.category_id = None;
                app.reload_spending();
            }
            Err(error) => self.error = Some(format!("Could not delete: {error}")),
        }
    }

    fn export(&mut self, app: &mut AppState) {
        let (year, month) = app.cache.month;
        let folder = app.dirs.state.join("exports");
        let path = folder.join(format!("spending-{year:04}-{month:02}.csv"));
        let result = spending::export_csv(&app.db, year, month)
            .map_err(|error| error.to_string())
            .and_then(|csv| {
                std::fs::create_dir_all(&folder)
                    .and_then(|()| std::fs::write(&path, csv))
                    .map_err(|error| error.to_string())
            });
        match result {
            Ok(()) => app.inform(format!("Exported to {}", path.display())),
            Err(error) => app.report("Could not export", error),
        }
    }
}

fn current_month() -> (i32, u32) {
    let today = Local::now().date_naive();
    (today.year(), today.month())
}

fn budget_text(budget_cents: Option<i64>) -> String {
    budget_cents
        .map(|cents| format!("{:.2}", cents as f64 / 100.0))
        .unwrap_or_default()
}
