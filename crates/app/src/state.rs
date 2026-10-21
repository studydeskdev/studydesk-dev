//! What survives closing the window: the database, the running timer, the
//! tray item and the Google worker. Windows come and go around it.
//!
//! Data the views show is cached here and reloaded only after a change, so
//! drawing a frame never queries the database.

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{Datelike, Duration as ChronoDuration, Local, NaiveDate, NaiveTime};
use fastframe_dirs::Dirs;
use fastframe_shell::{Closed, Headless, Resident, Waker};
use fastframe_tray::{Event, Tray};
use gcal::auth::{self, Client as OAuthClient};
use gcal::sync::{self, Group, SharedSession, Snapshot};
use studydesk_core::availability::{Interval, daily_windows, everyone_free};
use studydesk_core::notes::{self, Note};
use studydesk_core::pomodoro::{self, Finished, Phase, Settings as PomodoroSettings, Timer};
use studydesk_core::schedule::{self, Class, OneOff};
use studydesk_core::spending::{self, Category, Entry, Total};
use studydesk_core::{Db, settings};

use crate::google::{self, Job, Reply};
use crate::platform;
use crate::theme;
use crate::views::week::Block;

/// Publish busy times this often while a group is selected.
const AUTO_PUBLISH_EVERY: Duration = Duration::from_secs(10 * 60);
/// Warn this long before a class starts.
const CLASS_REMINDER: ChronoDuration = ChronoDuration::minutes(5);
/// Free slots shorter than this are not offered for booking.
pub const MIN_SLOT: ChronoDuration = ChronoDuration::minutes(30);
/// A booking takes at most this many hours, however long the free slot is.
pub const MAX_BOOKING_HOURS: i64 = 2;
const LOOKAHEAD_DAYS: i64 = 14;
/// How often the group list is re-read, so new invitations show up on their own.
const GROUP_REFRESH_EVERY: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Groups,
    Schedule,
    Pomodoro,
    Spending,
    Notes,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Tab::Groups,
        Tab::Schedule,
        Tab::Pomodoro,
        Tab::Spending,
        Tab::Notes,
        Tab::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Groups => "Groups",
            Tab::Schedule => "Schedule",
            Tab::Pomodoro => "Pomodoro",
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

pub struct GroupData {
    pub members: Vec<String>,
    pub snapshot: Snapshot,
}

/// What a group view draws, worked out once per group, day and set of hours.
pub struct Overlay {
    pub key: (String, NaiveDate, (u32, u32)),
    pub members: Vec<String>,
    pub blocks: Vec<Block>,
    pub free: Vec<Interval>,
    pub slots: Vec<Interval>,
    pub sessions: Vec<SharedSession>,
}

#[derive(Default)]
pub struct GoogleView {
    pub email: Option<String>,
    pub groups: Vec<Group>,
    pub selected: Option<String>,
    pub data: HashMap<String, GroupData>,
    pub overlay: Option<Rc<Overlay>>,
    /// Whether a job is waiting for the worker.
    pub busy: bool,
    pub status: String,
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
    pub google: google::Handle,
    pub google_view: GoogleView,
    pub google_configured: bool,
    pub last_publish: Option<Instant>,
    pub last_group_refresh: Instant,
    pub day_hours: (u32, u32),
    pub toast: Option<String>,
    pub cache: Cache,
}

impl AppState {
    pub fn new(
        db: Db,
        dirs: Dirs,
        inbox: Inbox,
        waker: Waker,
        client: Option<OAuthClient>,
    ) -> studydesk_core::db::Result<Self> {
        let pomodoro = load_pomodoro(&db)?;
        let day_hours = (
            read_u32(&db, "day.start", 8)?,
            read_u32(&db, "day.end", 22)?,
        );
        let refresh = auth::load_refresh_token();
        let has_refresh = refresh.is_some();
        let google_configured = client.is_some();
        let google = google::spawn(client, refresh, waker.clone());
        if has_refresh {
            google.send(Job::Restore);
        }
        let tray = platform::spawn_tray(waker);
        let mut state = Self {
            db,
            dirs,
            tab: Tab::Pomodoro,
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
            google,
            google_view: GoogleView {
                busy: has_refresh,
                ..GoogleView::default()
            },
            google_configured,
            last_publish: None,
            last_group_refresh: Instant::now(),
            day_hours,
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
        self.apply_replies();
        self.ensure_overlay();
        self.remind_classes();
        self.auto_publish();
        self.refresh_groups();
    }

    fn refresh_groups(&mut self) {
        if self.google_view.email.is_none()
            || self.google_view.busy
            || self.last_group_refresh.elapsed() < GROUP_REFRESH_EVERY
        {
            return;
        }
        self.last_group_refresh = Instant::now();
        self.send_google(Job::LoadGroups);
    }

    fn phase_finished(&mut self, finished: Finished) {
        match finished.phase {
            Phase::Work => {
                let seconds = self.pomodoro.work.as_secs() as u32;
                let now = Local::now().naive_local();
                match pomodoro::record_work(&self.db, now, seconds, &self.subject) {
                    Ok(()) => self.reload_stats(),
                    Err(error) => self.report("Could not save the session", error),
                }
                self.notify("Pomodoro finished", "Time for a break.");
            }
            Phase::ShortBreak | Phase::LongBreak => {
                self.notify("Break is over", "Ready for the next pomodoro?");
            }
        }
    }

    pub fn notify(&self, title: &str, body: &str) {
        platform::notify(self.notifications.as_ref(), title, body);
    }

    /// Shows a database or file error to the person, without stopping.
    pub fn report(&mut self, context: &str, error: impl std::fmt::Display) {
        self.toast = Some(format!("{context}: {error}"));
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

    // ----- Google -----

    /// Sends a job to the Google worker and marks the view busy until it
    /// replies.
    pub fn send_google(&mut self, job: Job) {
        self.google_view.busy = true;
        self.google.send(job);
    }

    fn apply_replies(&mut self) {
        while let Ok(reply) = self.google.replies.try_recv() {
            self.apply_reply(reply);
        }
    }

    fn apply_reply(&mut self, reply: Reply) {
        self.google_view.busy = false;
        match reply {
            Reply::SignedIn { email } => {
                self.google_view.status = format!("Signed in as {email}");
                self.google_view.email = Some(email);
                self.send_google(Job::LoadGroups);
            }
            Reply::SignedOut => {
                self.google_view = GoogleView {
                    status: "Signed out".into(),
                    ..GoogleView::default()
                };
            }
            Reply::Groups(groups) => {
                let selected_still_exists = self
                    .google_view
                    .selected
                    .as_ref()
                    .is_some_and(|id| groups.iter().any(|group| &group.calendar_id == id));
                if !selected_still_exists {
                    self.google_view.selected =
                        groups.first().map(|group| group.calendar_id.clone());
                }
                self.google_view.groups = groups;
                if let Some(id) = self.google_view.selected.clone() {
                    self.send_google(Job::Load { calendar_id: id });
                }
            }
            Reply::Loaded {
                calendar_id,
                members,
                snapshot,
            } => {
                self.google_view
                    .data
                    .insert(calendar_id, GroupData { members, snapshot });
                self.google_view.overlay = None;
                self.google_view.status = "Group updated".into();
            }
            Reply::Published {
                calendar_id,
                blocks,
            } => {
                self.google_view.status = format!("Published {blocks} busy blocks");
                self.send_google(Job::Load { calendar_id });
            }
            Reply::Invited { calendar_id, count } => {
                self.google_view.status = format!(
                    "Invited {count} {}. They will see the group once they sign in to Studydesk with that Google account.",
                    if count == 1 { "person" } else { "people" }
                );
                self.send_google(Job::Load { calendar_id });
            }
            Reply::Booked { calendar_id } => {
                self.google_view.status = "Session booked".into();
                self.send_google(Job::Load { calendar_id });
            }
            Reply::Failed(message) => self.google_view.status = message,
        }
    }

    /// Rebuilds the group overlay when its group, the day or the hours change.
    fn ensure_overlay(&mut self) {
        let Some(calendar_id) = self.google_view.selected.clone() else {
            self.google_view.overlay = None;
            return;
        };
        let today = Local::now().date_naive();
        let key = (calendar_id.clone(), today, self.day_hours);
        if self
            .google_view
            .overlay
            .as_ref()
            .is_some_and(|overlay| overlay.key == key)
        {
            return;
        }
        let Some(data) = self.google_view.data.get(&calendar_id) else {
            self.google_view.overlay = None;
            return;
        };
        self.google_view.overlay = Some(Rc::new(build_overlay(key, data, self.day_hours)));
    }

    /// Busy blocks from the local schedule for the publishing window.
    /// Classes and exams for the publishing window, each with its name.
    pub fn schedule_labelled(&self) -> Vec<(Interval, String)> {
        let today = Local::now().date_naive();
        let mut items = Vec::new();
        for offset in 0..sync::WINDOW_DAYS {
            let day = today + ChronoDuration::days(offset);
            let weekday = day.weekday().num_days_from_monday() as u8;
            for class in self
                .cache
                .classes
                .iter()
                .filter(|class| class.weekday == weekday)
            {
                if let Some(interval) =
                    Interval::new(day.and_time(class.start), day.and_time(class.end))
                {
                    items.push((interval, class.title.clone()));
                }
            }
        }
        for item in self.cache.one_offs.iter().filter(|item| !item.done) {
            if let Some(interval) = Interval::new(item.start, item.end) {
                items.push((interval, item.title.clone()));
            }
        }
        items
    }

    /// Publishes the schedule and the primary calendar to the selected group.
    pub fn publish_now(&mut self) {
        let Some(calendar_id) = self.google_view.selected.clone() else {
            return;
        };
        let schedule = self.schedule_labelled();
        self.last_publish = Some(Instant::now());
        self.send_google(Job::Publish {
            calendar_id,
            schedule,
        });
    }

    /// Asks for a publish on the next tick, after the schedule changed.
    pub fn publish_soon(&mut self) {
        self.last_publish = None;
    }

    fn auto_publish(&mut self) {
        if self.google_view.email.is_none() || self.google_view.selected.is_none() {
            return;
        }
        let due = self
            .last_publish
            .is_none_or(|at| at.elapsed() >= AUTO_PUBLISH_EVERY);
        if due && !self.google_view.busy {
            self.publish_now();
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

    pub fn save_day_hours(&mut self, start: u32, end: u32) {
        self.day_hours = (start, end);
        for (key, value) in [("day.start", start), ("day.end", end)] {
            if let Err(error) = settings::set(&self.db, key, &value.to_string()) {
                self.report("Could not save working hours", error);
            }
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

/// Lays a group's busy times over the window and works out the shared free
/// time. Sessions are already in each member's busy list.
fn build_overlay(
    key: (String, NaiveDate, (u32, u32)),
    data: &GroupData,
    hours: (u32, u32),
) -> Overlay {
    let (start_hour, end_hour) = hours;
    let today = key.1;
    let start = NaiveTime::from_hms_opt(start_hour, 0, 0).unwrap_or_default();
    let end = NaiveTime::from_hms_opt(end_hour, 0, 0).unwrap_or_default();
    let windows = daily_windows(today, LOOKAHEAD_DAYS, start, end);

    let busy_by_member: Vec<Vec<Interval>> = data
        .members
        .iter()
        .map(|email| data.snapshot.busy.get(email).cloned().unwrap_or_default())
        .collect();
    let free = everyone_free(&windows, &busy_by_member);
    let slots = free
        .iter()
        .copied()
        .filter(|slot| slot.end - slot.start >= MIN_SLOT)
        .collect();

    let blocks = data
        .snapshot
        .blocks
        .iter()
        .map(|shared| {
            let index = data
                .members
                .iter()
                .position(|email| *email == shared.owner)
                .unwrap_or(0);
            let title = if shared.title.is_empty() {
                shared
                    .owner
                    .split('@')
                    .next()
                    .unwrap_or(&shared.owner)
                    .to_string()
            } else {
                shared.title.clone()
            };
            Block {
                interval: shared.interval,
                colour: theme::PALETTE[index % theme::PALETTE.len()],
                label: title,
            }
        })
        .collect();

    Overlay {
        key,
        members: data.members.clone(),
        blocks,
        free,
        slots,
        sessions: data.snapshot.sessions.clone(),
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
