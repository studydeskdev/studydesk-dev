//! What survives closing the window: the database, the running timer and
//! the tray item. Windows come and go around it.
//!
//! Data the views show is cached here and reloaded only after a change, so
//! drawing a frame never queries the database.

use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{Datelike, Duration as ChronoDuration, Local, NaiveDate};
use fastframe_dirs::Dirs;
use fastframe_shell::{Closed, Headless, Resident};
use fastframe_tray::{Event, Tray};
use studydesk_core::notes::{self, Note};
use studydesk_core::pomodoro::{self, Finished, Phase, Settings as PomodoroSettings, Timer};
use studydesk_core::schedule::{self, Class, OneOff};
use studydesk_core::spending::{self, Category, Entry, Total};
use studydesk_core::{Db, settings};

use crate::platform;
use crate::theme;

/// Warn this long before a class starts.
const CLASS_REMINDER: ChronoDuration = ChronoDuration::minutes(5);
/// Shorter focus than this is not worth a line in the stats.
const MIN_RECORDED_SECS: u32 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Error,
}

/// A message at the bottom of the window, until dismissed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Schedule,
    Pomodoro,
    Spending,
    Notes,
    Settings,
}

impl Tab {
    /// The tabs in the top bar, in order. Settings opens from its button.
    pub const BAR: [Tab; 4] = [Tab::Schedule, Tab::Pomodoro, Tab::Spending, Tab::Notes];

    /// The name stored to reopen this tab at the next launch.
    fn id(self) -> &'static str {
        match self {
            Tab::Schedule => "schedule",
            Tab::Pomodoro => "focus",
            Tab::Spending => "spending",
            Tab::Notes => "notes",
            Tab::Settings => "settings",
        }
    }

    fn from_id(id: &str) -> Option<Tab> {
        Tab::BAR
            .into_iter()
            .chain([Tab::Settings])
            .find(|tab| tab.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Tab::Schedule => "Schedule",
            Tab::Pomodoro => "Focus",
            Tab::Spending => "Spending",
            Tab::Notes => "Notes",
            Tab::Settings => "Settings",
        }
    }
}

/// Requests from a later launch, queued for the running copy.
#[derive(Clone, Default)]
pub struct Inbox(Arc<Mutex<VecDeque<String>>>);

impl Inbox {
    pub fn push(&self, request: String) {
        if let Ok(mut queue) = self.0.lock() {
            queue.push_back(request);
        }
    }

    fn take_all(&self) -> Vec<String> {
        self.0
            .lock()
            .map(|mut queue| queue.drain(..).collect())
            .unwrap_or_default()
    }
}

/// Everything the views read from the database, loaded once per change.
#[derive(Default)]
pub struct Cache {
    pub classes: Vec<Class>,
    pub one_offs: Vec<OneOff>,
    pub notes: Vec<Note>,
    pub categories: Vec<Category>,
    pub month: (i32, u32),
    pub entries: Vec<Entry>,
    pub totals: Vec<Total>,
    pub stats_day: Option<NaiveDate>,
    pub today_minutes: Vec<(String, u32)>,
    pub week_minutes: Vec<(String, u32)>,
}

pub struct AppState {
    pub db: Db,
    pub dirs: Dirs,
    pub tab: Tab,
    pub inbox: Inbox,
    pub tray: Option<Tray>,
    pub notifications: Option<fastframe_notifications::Client>,
    pub quit: bool,
    pub window_open: bool,
    pub show_requested: bool,
    pub hide_requested: bool,
    pub timer: Timer,
    pub pomodoro: PomodoroSettings,
    pub subject: String,
    pub last_tick: Instant,
    pub reminded: HashSet<(i64, NaiveDate)>,
    pub toast: Option<Toast>,
    pub cache: Cache,
}

impl AppState {
    pub fn new(
        db: Db,
        dirs: Dirs,
        inbox: Inbox,
        tray: Option<Tray>,
    ) -> studydesk_core::db::Result<Self> {
        let pomodoro = load_pomodoro(&db)?;
        let theme_id = settings::get(&db, "theme")?;
        theme::select(theme_id.as_deref().unwrap_or(theme::SYSTEM));
        let tab = settings::get(&db, "ui.tab")?
            .as_deref()
            .and_then(Tab::from_id)
            .unwrap_or(Tab::Pomodoro);
        let mut state = Self {
            db,
            dirs,
            tab,
            inbox,
            tray,
            notifications: platform::notifier(),
            quit: false,
            window_open: false,
            show_requested: false,
            hide_requested: false,
            timer: Timer::new(pomodoro),
            pomodoro,
            subject: String::new(),
            last_tick: Instant::now(),
            reminded: HashSet::new(),
            toast: None,
            cache: Cache {
                month: current_month(),
                ..Cache::default()
            },
        };
        state.reload_schedule();
        state.reload_notes();
        state.reload_spending();
        state.reload_stats();
        Ok(state)
    }

    /// Everything that must move forward whether or not a window is open.
    pub fn tick(&mut self) {
        let now = Instant::now();
        let elapsed = now - self.last_tick;
        self.last_tick = now;

        if let Some(finished) = self.timer.tick(elapsed) {
            self.phase_finished(finished);
        }
        if self.cache.stats_day != Some(Local::now().date_naive()) {
            self.reload_stats();
        }
        self.handle_inbox();
        self.handle_tray();
        self.remind_classes();
    }

    fn phase_finished(&mut self, finished: Finished) {
        match finished.phase {
            Phase::Work => {
                self.record_focus(finished.seconds);
                self.notify("Pomodoro finished", "Time for a break.");
            }
            Phase::ShortBreak | Phase::LongBreak => {
                self.notify("Break is over", "Ready for the next pomodoro?");
            }
        }
    }

    /// Ends the current phase early. Focus time already spent still counts.
    pub fn skip_phase(&mut self) {
        let finished = self.timer.skip();
        if finished.phase == Phase::Work {
            self.record_focus(finished.seconds);
        }
    }

    /// Starts the current phase over. Focus time already spent still counts.
    pub fn reset_phase(&mut self) {
        if self.timer.phase() == Phase::Work {
            self.record_focus(self.timer.elapsed_secs());
        }
        self.timer.reset();
    }

    fn record_focus(&mut self, seconds: u32) {
        if seconds < MIN_RECORDED_SECS {
            return;
        }
        let now = Local::now().naive_local();
        match pomodoro::record_work(&self.db, now, seconds, &self.subject) {
            Ok(()) => self.reload_stats(),
            Err(error) => self.report("Could not save the session", error),
        }
    }

    pub fn notify(&self, title: &str, body: &str) {
        platform::notify(self.notifications.as_ref(), title, body);
    }

    /// Shows a database or file error to the person, without stopping.
    pub fn report(&mut self, context: &str, error: impl std::fmt::Display) {
        self.toast = Some(Toast {
            text: format!("{context}: {error}"),
            kind: ToastKind::Error,
        });
    }

    /// Tells the person something went well, such as where a file was saved.
    pub fn inform(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            kind: ToastKind::Info,
        });
    }

    fn handle_inbox(&mut self) {
        for request in self.inbox.take_all() {
            if request == "show" {
                self.show_requested = true;
            }
        }
    }

    fn handle_tray(&mut self) {
        let events = self.tray.as_ref().map(Tray::events).unwrap_or_default();
        for event in events {
            match event {
                Event::Toggle => {
                    if self.window_open {
                        self.hide_requested = true;
                    } else {
                        self.show_requested = true;
                    }
                }
                Event::Show | Event::Menu("show") => self.show_requested = true,
                Event::Menu("quit") => self.quit = true,
                Event::Menu(_) => {}
            }
        }
    }

    // ----- cached data -----

    pub fn reload_schedule(&mut self) {
        match (
            schedule::list_classes(&self.db),
            schedule::list_one_offs(&self.db),
        ) {
            (Ok(classes), Ok(one_offs)) => {
                self.cache.classes = classes;
                self.cache.one_offs = one_offs;
            }
            (Err(error), _) | (_, Err(error)) => self.report("Could not read the schedule", error),
        }
    }

    pub fn reload_notes(&mut self) {
        match notes::list(&self.db) {
            Ok(list) => self.cache.notes = list,
            Err(error) => self.report("Could not read notes", error),
        }
    }

    pub fn reload_spending(&mut self) {
        let (year, month) = self.cache.month;
        let loaded = (|| -> studydesk_core::db::Result<_> {
            Ok((
                spending::list_categories(&self.db)?,
                spending::entries_in_month(&self.db, year, month)?,
                spending::month_totals(&self.db, year, month)?,
            ))
        })();
        match loaded {
            Ok((categories, entries, totals)) => {
                self.cache.categories = categories;
                self.cache.entries = entries;
                self.cache.totals = totals;
            }
            Err(error) => self.report("Could not read spending", error),
        }
    }

    pub fn set_month(&mut self, year: i32, month: u32) {
        self.cache.month = (year, month);
        self.reload_spending();
    }

    pub fn reload_stats(&mut self) {
        let today = Local::now().date_naive();
        let midnight = today.and_hms_opt(0, 0, 0).unwrap_or_default();
        let week_start = midnight - ChronoDuration::days(6);
        let loaded = (|| -> studydesk_core::db::Result<_> {
            Ok((
                pomodoro::minutes_by_subject(&self.db, midnight)?,
                pomodoro::minutes_by_subject(&self.db, week_start)?,
            ))
        })();
        match loaded {
            Ok((today_rows, week_rows)) => {
                self.cache.today_minutes = today_rows;
                self.cache.week_minutes = week_rows;
                self.cache.stats_day = Some(today);
            }
            Err(error) => self.report("Could not read stats", error),
        }
    }

    /// A notification a few minutes before each class of the day.
    fn remind_classes(&mut self) {
        let now = Local::now().naive_local();
        let today = now.date();
        let weekday = today.weekday().num_days_from_monday() as u8;
        let upcoming: Vec<(i64, String, String, String)> = self
            .cache
            .classes
            .iter()
            .filter(|class| class.weekday == weekday)
            .filter_map(|class| {
                let until = today.and_time(class.start) - now;
                let due = until >= ChronoDuration::zero() && until <= CLASS_REMINDER;
                let id = class.id.filter(|_| due)?;
                Some((
                    id,
                    class.title.clone(),
                    class.start.format("%H:%M").to_string(),
                    class.room.clone(),
                ))
            })
            .collect();
        for (id, title, start, room) in upcoming {
            if self.reminded.insert((id, today)) {
                let place = if room.is_empty() {
                    String::new()
                } else {
                    format!(" in {room}")
                };
                self.notify(&title, &format!("Starts at {start}{place}."));
            }
        }
    }

    // ----- settings -----

    pub fn save_pomodoro_settings(&mut self, settings: PomodoroSettings) {
        self.pomodoro = settings;
        self.timer.set_settings(settings);
        let saved = [
            ("pomodoro.work", settings.work.as_secs()),
            ("pomodoro.short", settings.short_break.as_secs()),
            ("pomodoro.long", settings.long_break.as_secs()),
            ("pomodoro.cycle", u64::from(settings.cycle)),
        ];
        for (key, value) in saved {
            if let Err(error) = settings::set(&self.db, key, &value.to_string()) {
                self.report("Could not save settings", error);
            }
        }
    }

    /// Remembers the open tab, so the next launch opens on it.
    pub fn remember_tab(&mut self) {
        if let Err(error) = settings::set(&self.db, "ui.tab", self.tab.id()) {
            self.report("Could not save settings", error);
        }
    }

    /// Switches the colour theme and remembers it for the next launch.
    pub fn set_theme(&mut self, ctx: &egui::Context, id: &str) {
        theme::fade_to(ctx, id);
        if let Err(error) = settings::set(&self.db, "theme", id) {
            self.report("Could not save settings", error);
        }
    }

    /// Whether the window should be shown in the next frame.
    pub fn take_show(&mut self) -> bool {
        std::mem::take(&mut self.show_requested)
    }

    pub fn take_hide(&mut self) -> bool {
        std::mem::take(&mut self.hide_requested)
    }
}

impl Resident for AppState {
    fn closed(&self) -> Closed {
        if self.quit {
            return Closed::Quit;
        }
        match &self.tray {
            Some(tray) if tray.is_shown() => Closed::Hide,
            _ => Closed::Quit,
        }
    }

    fn window_gone(&mut self) {
        self.window_open = false;
        self.show_requested = false;
        self.hide_requested = false;
    }

    fn headless_frame(&mut self, _ctx: &egui::Context) -> Headless {
        self.tick();
        if self.quit {
            Headless::Quit
        } else if self.take_show() {
            Headless::Show
        } else if self.timer.running() {
            Headless::Wait
        } else {
            Headless::WaitFor(Duration::from_secs(1))
        }
    }

    fn shutdown(&mut self) {}
}

fn current_month() -> (i32, u32) {
    let today = Local::now().date_naive();
    (today.year(), today.month())
}

fn read_u32(db: &Db, key: &str, default: u32) -> studydesk_core::db::Result<u32> {
    Ok(settings::get(db, key)?
        .and_then(|value| value.parse().ok())
        .unwrap_or(default))
}

fn load_pomodoro(db: &Db) -> studydesk_core::db::Result<PomodoroSettings> {
    let defaults = PomodoroSettings::default();
    let secs = |key: &str, default: Duration| -> studydesk_core::db::Result<Duration> {
        Ok(settings::get(db, key)?
            .and_then(|value| value.parse().ok())
            .map_or(default, Duration::from_secs))
    };
    Ok(PomodoroSettings {
        work: secs("pomodoro.work", defaults.work)?,
        short_break: secs("pomodoro.short", defaults.short_break)?,
        long_break: secs("pomodoro.long", defaults.long_break)?,
        cycle: read_u32(db, "pomodoro.cycle", defaults.cycle)?,
    })
}
