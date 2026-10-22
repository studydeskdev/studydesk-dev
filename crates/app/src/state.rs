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
use studydesk_core::backup::{self, Backup};
use studydesk_core::notes::{self, Note};
use studydesk_core::pomodoro::{self, Finished, Phase, Settings as PomodoroSettings, Timer};
use studydesk_core::reminders::{self, Preferences};
use studydesk_core::schedule::{self, Class, OneOff};
use studydesk_core::spending::{self, Category, Entry, Total};
use studydesk_core::tasks::{self, Task};
use studydesk_core::{Db, ics, settings};

use crate::platform;
use crate::theme;

/// Weeks of focus history the heatmap shows.
pub const HEATMAP_WEEKS: i64 = 26;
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
    Today,
    Schedule,
    Tasks,
    Pomodoro,
    Spending,
    Notes,
    Settings,
}

impl Tab {
    /// The tabs in the top bar, in order. Settings opens from its button.
    pub const BAR: [Tab; 6] = [
        Tab::Today,
        Tab::Schedule,
        Tab::Tasks,
        Tab::Pomodoro,
        Tab::Spending,
        Tab::Notes,
    ];

    /// The name stored to reopen this tab at the next launch.
    fn id(self) -> &'static str {
        match self {
            Tab::Today => "today",
            Tab::Schedule => "schedule",
            Tab::Tasks => "tasks",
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
            Tab::Today => "Today",
            Tab::Schedule => "Schedule",
            Tab::Tasks => "Tasks",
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
    pub tasks: Vec<Task>,
    pub notes: Vec<Note>,
    pub categories: Vec<Category>,
    pub month: (i32, u32),
    pub entries: Vec<Entry>,
    pub totals: Vec<Total>,
    /// The current month's totals, whatever month Spending shows.
    pub this_month: Vec<Total>,
    /// Backups in the backups folder, newest first.
    pub backups: Vec<Backup>,
    pub stats_day: Option<NaiveDate>,
    /// Subjects to suggest on Focus: earlier sessions' and the classes'.
    pub subjects: Vec<String>,
    pub today_minutes: Vec<(String, u32)>,
    /// Focus minutes per day since [`heatmap_start`], for the heatmap.
    pub day_minutes: Vec<(NaiveDate, u32)>,
    /// Days in a row that met the daily goal.
    pub streak: u32,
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
    /// Start the next phase as soon as one ends, instead of waiting.
    pub auto_start: bool,
    /// Minutes of focus a day to aim for.
    pub daily_goal: u32,
    pub last_tick: Instant,
    /// Keys of the reminders already shown.
    pub reminded: HashSet<String>,
    pub reminders: Preferences,
    pub toast: Option<Toast>,
    pub cache: Cache,
    /// Set when a backup replaced the data, so open forms start over.
    pub restored: bool,
    /// What the tray's focus entry and tooltip say now, to update them only
    /// when that changes.
    tray_shown: (String, String),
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
            .unwrap_or(Tab::Today);
        let subject = settings::get(&db, "focus.subject")?.unwrap_or_default();
        let auto_start = settings::get(&db, "focus.auto_start")?.as_deref() == Some("1");
        let daily_goal = read_u32(&db, "focus.daily_goal", 120)?;
        let defaults = Preferences::default();
        let reminders = Preferences {
            class_minutes: i64::from(read_u32(
                &db,
                "reminders.class_minutes",
                defaults.class_minutes as u32,
            )?),
            exams: read_u32(&db, "reminders.exams", 1)? == 1,
            tasks: read_u32(&db, "reminders.tasks", 1)? == 1,
        };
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
            subject,
            auto_start,
            daily_goal,
            last_tick: Instant::now(),
            reminded: HashSet::new(),
            reminders,
            toast: None,
            tray_shown: (String::new(), String::new()),
            restored: false,
            cache: Cache {
                month: current_month(),
                ..Cache::default()
            },
        };
        state.reload_schedule();
        state.reload_tasks();
        state.reload_notes();
        state.reload_spending();
        state.reload_stats();
        state.daily_backup();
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
        self.update_tray();
        self.remind();
    }

    fn phase_finished(&mut self, finished: Finished) {
        if self.auto_start {
            self.timer.start();
        }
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

    /// Starts or resumes the timer, and remembers the subject for next time.
    pub fn start_timer(&mut self) {
        self.timer.start();
        if let Err(error) = settings::set(&self.db, "focus.subject", self.subject.trim()) {
            self.report("Could not save settings", error);
        }
    }

    pub fn toggle_timer(&mut self) {
        if self.timer.running() {
            self.timer.pause();
        } else {
            self.start_timer();
        }
    }

    pub fn set_daily_goal(&mut self, minutes: u32) {
        self.daily_goal = minutes;
        if let Err(error) = settings::set(&self.db, "focus.daily_goal", &minutes.to_string()) {
            self.report("Could not save settings", error);
        }
        self.reload_stats();
    }

    pub fn set_auto_start(&mut self, on: bool) {
        self.auto_start = on;
        if let Err(error) = settings::set(&self.db, "focus.auto_start", if on { "1" } else { "0" })
        {
            self.report("Could not save settings", error);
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
                Event::Menu("focus") => self.toggle_timer(),
                Event::Menu(_) => {}
            }
        }
    }

    /// The tray says whether the timer runs and how long is left.
    fn update_tray(&mut self) {
        let running = self.timer.running();
        let label = if running {
            "Pause focus"
        } else {
            "Start focus"
        };
        let tooltip = if running || self.timer.elapsed_secs() > 0 {
            let phase = match self.timer.phase() {
                Phase::Work => "Focus",
                Phase::ShortBreak | Phase::LongBreak => "Break",
            };
            let minutes = self.timer.remaining_secs().div_ceil(60);
            let state = if running { "left" } else { "left, paused" };
            format!("Studydesk\n{phase}: {minutes} min {state}")
        } else {
            "Studydesk".to_string()
        };
        if self.tray_shown.0 == label && self.tray_shown.1 == tooltip {
            return;
        }
        if let Some(tray) = self.tray.as_mut() {
            tray.set_label("focus", label);
            tray.set_tooltip(tooltip.clone());
        }
        self.tray_shown = (label.to_string(), tooltip);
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
                self.reload_subjects();
            }
            (Err(error), _) | (_, Err(error)) => self.report("Could not read the schedule", error),
        }
    }

    pub fn reload_tasks(&mut self) {
        match tasks::list(&self.db) {
            Ok(list) => self.cache.tasks = list,
            Err(error) => self.report("Could not read tasks", error),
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
        let (this_year, this_month) = current_month();
        let loaded = (|| -> studydesk_core::db::Result<_> {
            Ok((
                spending::list_categories(&self.db)?,
                spending::entries_in_month(&self.db, year, month)?,
                spending::month_totals(&self.db, year, month)?,
                spending::month_totals(&self.db, this_year, this_month)?,
            ))
        })();
        match loaded {
            Ok((categories, entries, totals, now)) => {
                self.cache.categories = categories;
                self.cache.entries = entries;
                self.cache.totals = totals;
                self.cache.this_month = now;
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
                pomodoro::minutes_per_day(&self.db, heatmap_start(today))?,
            ))
        })();
        match loaded {
            Ok((today_rows, week_rows, days)) => {
                self.cache.today_minutes = today_rows;
                self.cache.week_minutes = week_rows;
                self.cache.streak = pomodoro::streak(&days, self.daily_goal, today);
                self.cache.day_minutes = days;
                self.cache.stats_day = Some(today);
            }
            Err(error) => self.report("Could not read stats", error),
        }
        self.reload_subjects();
    }

    /// Earlier sessions' subjects first, then class titles, each once.
    fn reload_subjects(&mut self) {
        let mut subjects = pomodoro::subjects(&self.db).unwrap_or_default();
        for class in &self.cache.classes {
            if !subjects
                .iter()
                .any(|known| known.eq_ignore_ascii_case(&class.title))
            {
                subjects.push(class.title.clone());
            }
        }
        self.cache.subjects = subjects;
    }

    /// Shows each reminder that has come due, once.
    fn remind(&mut self) {
        let now = Local::now().naive_local();
        let due = reminders::due(
            now,
            &self.cache.classes,
            &self.cache.one_offs,
            &self.cache.tasks,
            self.reminders,
        );
        for reminder in due {
            if self.reminded.insert(reminder.key) {
                self.notify(&reminder.title, &reminder.body);
            }
        }
    }

    pub fn set_reminders(&mut self, preferences: Preferences) {
        self.reminders = preferences;
        let saved = [
            (
                "reminders.class_minutes",
                preferences.class_minutes.to_string(),
            ),
            ("reminders.exams", u8::from(preferences.exams).to_string()),
            ("reminders.tasks", u8::from(preferences.tasks).to_string()),
        ];
        for (key, value) in saved {
            if let Err(error) = settings::set(&self.db, key, &value) {
                self.report("Could not save settings", error);
            }
        }
    }

    // ----- backups and exports -----

    pub fn backups_dir(&self) -> std::path::PathBuf {
        self.dirs.state.join("backups")
    }

    fn exports_dir(&self) -> std::path::PathBuf {
        self.dirs.state.join("exports")
    }

    pub fn reload_backups(&mut self) {
        self.cache.backups = backup::list(&self.backups_dir());
    }

    /// Today's automatic backup, unless it is made already.
    fn daily_backup(&mut self) {
        let today = Local::now().date_naive();
        if let Err(error) = backup::daily(&self.db, &self.backups_dir(), today) {
            self.report("Could not make today's backup", error);
        }
        self.reload_backups();
    }

    pub fn back_up_now(&mut self) {
        let now = Local::now().naive_local();
        match backup::back_up_now(&self.db, &self.backups_dir(), now) {
            Ok(path) => self.inform(format!("Backed up to {}", path.display())),
            Err(error) => self.report("Could not back up", error),
        }
        self.reload_backups();
    }

    /// Replaces all data with a backup, after backing up what is here now.
    pub fn restore(&mut self, path: &std::path::Path) {
        let now = Local::now().naive_local();
        if let Err(error) = backup::back_up_now(&self.db, &self.backups_dir(), now) {
            self.report(
                "Could not back up before restoring, so nothing changed",
                error,
            );
            return;
        }
        if let Err(error) = backup::restore(&mut self.db, path) {
            self.report("Could not restore the backup", error);
            return;
        }
        self.reload_everything();
        self.restored = true;
        self.inform("Restored the backup. What was here before is saved as a backup too.");
    }

    /// Writes a copy of everything to a file the person picks, to import on
    /// the phone.
    pub fn export_data(&mut self) {
        let name = format!("studydesk-{}.sqlite", Local::now().date_naive());
        let Some(path) = rfd::FileDialog::new()
            .set_title("Export Studydesk data")
            .set_file_name(&name)
            .add_filter("Studydesk data", &["sqlite"])
            .save_file()
        else {
            return;
        };
        // The dialog already asked before replacing a file; the copy needs
        // the name free.
        if path.exists()
            && let Err(error) = std::fs::remove_file(&path)
        {
            self.report("Could not replace the file", error);
            return;
        }
        match backup::backup_to(&self.db, &path) {
            Ok(()) => self.inform(format!("Exported to {}", path.display())),
            Err(error) => self.report("Could not export", error),
        }
    }

    /// Picks a file exported from the phone (or another computer). The
    /// caller confirms first, since it replaces everything.
    pub fn pick_import(&self) -> Option<std::path::PathBuf> {
        rfd::FileDialog::new()
            .set_title("Import Studydesk data")
            .add_filter("Studydesk data", &["sqlite"])
            .pick_file()
    }

    /// Reads every setting and cached list again, after the data changed
    /// underneath.
    fn reload_everything(&mut self) {
        match load_pomodoro(&self.db) {
            Ok(settings) => {
                self.pomodoro = settings;
                self.timer.set_settings(settings);
            }
            Err(error) => self.report("Could not read settings", error),
        }
        if let Ok(goal) = read_u32(&self.db, "focus.daily_goal", 120) {
            self.daily_goal = goal;
        }
        self.reload_schedule();
        self.reload_tasks();
        self.reload_notes();
        self.reload_spending();
        self.reload_stats();
        self.reload_backups();
    }

    /// Writes classes, exams and dated tasks to a calendar file.
    pub fn export_calendar(&mut self) {
        let today = Local::now().date_naive();
        let monday =
            today - ChronoDuration::days(i64::from(today.weekday().num_days_from_monday()));
        let text = ics::calendar(
            &self.cache.classes,
            &self.cache.one_offs,
            &self.cache.tasks,
            monday,
            chrono::Utc::now().naive_utc(),
        );
        let folder = self.exports_dir();
        let path = folder.join("studydesk.ics");
        match std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&path, text)) {
            Ok(()) => self.inform(format!("Calendar saved to {}", path.display())),
            Err(error) => self.report("Could not export the calendar", error),
        }
    }

    pub fn open_folder(&mut self, path: &std::path::Path) {
        if let Err(error) = std::fs::create_dir_all(path).and_then(|()| platform::open_folder(path))
        {
            self.report("Could not open the folder", error);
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

/// The Monday the heatmap starts on: [`HEATMAP_WEEKS`] weeks, ending with
/// this one.
pub fn heatmap_start(today: NaiveDate) -> NaiveDate {
    let monday = today - ChronoDuration::days(i64::from(today.weekday().num_days_from_monday()));
    monday - ChronoDuration::weeks(HEATMAP_WEEKS - 1)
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
