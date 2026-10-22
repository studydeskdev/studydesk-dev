//! Studydesk's core for the phone apps, through UniFFI: one [`Studydesk`]
//! object over the database, and plain records the Kotlin and Swift code
//! read and write.
//!
//! Dates and times cross as text, the same on both platforms: days as
//! `2026-10-22`, times of day as `09:30`, and moments as
//! `2026-10-22T09:30`. Money is in cents.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use studydesk_core::schedule::{self, Class, OneOff, Source};
use studydesk_core::spending::{self, Entry};
use studydesk_core::tasks::{self, Group, Task};
use studydesk_core::{Db, backup, dates, ics, notes, pomodoro, reminders, settings};

uniffi::setup_scaffolding!();

const DAY: &str = "%Y-%m-%d";
const TIME: &str = "%H:%M";
const MOMENT: &str = "%Y-%m-%dT%H:%M";
const DATABASE_FILE: &str = "studydesk.sqlite";

// ----- errors -----

#[derive(Debug, uniffi::Error)]
#[uniffi(flat_error)]
pub enum StudydeskError {
    /// The database could not be read or written.
    Database(String),
    /// A value from the app was not understood, such as a malformed date.
    Input(String),
    /// A file could not be read or written.
    File(String),
}

impl std::fmt::Display for StudydeskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StudydeskError::Database(text) => write!(f, "database: {text}"),
            StudydeskError::Input(text) => write!(f, "{text}"),
            StudydeskError::File(text) => write!(f, "file: {text}"),
        }
    }
}

impl From<studydesk_core::db::Error> for StudydeskError {
    fn from(error: studydesk_core::db::Error) -> Self {
        StudydeskError::Database(error.to_string())
    }
}

impl From<backup::Error> for StudydeskError {
    fn from(error: backup::Error) -> Self {
        match error {
            backup::Error::Io(error) => StudydeskError::File(error.to_string()),
            backup::Error::Db(error) => StudydeskError::Database(error.to_string()),
        }
    }
}

type Result<T> = std::result::Result<T, StudydeskError>;

fn day(text: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(text.trim(), DAY)
        .map_err(|_| StudydeskError::Input(format!("a day looks like 2026-10-22, not {text:?}")))
}

fn time(text: &str) -> Result<NaiveTime> {
    NaiveTime::parse_from_str(text.trim(), TIME)
        .map_err(|_| StudydeskError::Input(format!("a time looks like 09:30, not {text:?}")))
}

fn moment(text: &str) -> Result<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text.trim(), MOMENT).map_err(|_| {
        StudydeskError::Input(format!(
            "a moment looks like 2026-10-22T09:30, not {text:?}"
        ))
    })
}

fn day_text(value: NaiveDate) -> String {
    value.format(DAY).to_string()
}

fn time_text(value: NaiveTime) -> String {
    value.format(TIME).to_string()
}

fn moment_text(value: NaiveDateTime) -> String {
    value.format(MOMENT).to_string()
}

fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

// ----- records -----

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ClassRecord {
    pub id: Option<i64>,
    pub title: String,
    /// 0 is Monday, 6 is Sunday.
    pub weekday: u8,
    pub start: String,
    pub end: String,
    pub room: String,
    /// `#rrggbb`.
    pub colour: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct OneOffRecord {
    pub id: Option<i64>,
    pub title: String,
    pub start: String,
    pub end: String,
    pub done: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BlockKind {
    Class,
    Exam,
}

/// One block on the calendar: a class on a given day, or an exam.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BlockRecord {
    pub kind: BlockKind,
    /// The class's or exam's id.
    pub id: Option<i64>,
    pub title: String,
    pub room: String,
    pub colour: String,
    pub start: String,
    pub end: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TaskGroup {
    Overdue,
    Today,
    Upcoming,
    NoDate,
    Done,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct TaskRecord {
    pub id: Option<i64>,
    pub title: String,
    pub subject: String,
    pub due: Option<String>,
    pub done: bool,
    /// Where it belongs on the list today. Ignored when saving.
    pub group: TaskGroup,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct NoteRecord {
    pub id: Option<i64>,
    pub title: String,
    pub body: String,
    /// When it was last saved. Ignored when saving.
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct CategoryRecord {
    pub id: i64,
    pub name: String,
    pub budget_cents: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct EntryRecord {
    pub id: Option<i64>,
    pub cents: i64,
    pub category_id: i64,
    pub note: String,
    pub day: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct TotalRecord {
    pub name: String,
    pub spent_cents: i64,
    pub budget_cents: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SubjectMinutes {
    pub subject: String,
    pub minutes: u32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DayMinutes {
    pub day: String,
    pub minutes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ReminderPreferences {
    /// Minutes before a class; 0 for none.
    pub class_minutes: i64,
    pub exams: bool,
    pub tasks: bool,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ReminderRecord {
    /// Show each key once.
    pub key: String,
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BackupRecord {
    pub path: String,
    pub made: String,
    pub daily: bool,
}

// ----- conversions -----

impl From<&Class> for ClassRecord {
    fn from(class: &Class) -> Self {
        Self {
            id: class.id,
            title: class.title.clone(),
            weekday: class.weekday,
            start: time_text(class.start),
            end: time_text(class.end),
            room: class.room.clone(),
            colour: class.colour.clone(),
        }
    }
}

impl ClassRecord {
    fn to_core(&self) -> Result<Class> {
        if self.weekday > 6 {
            return Err(StudydeskError::Input("a weekday is 0 (Monday) to 6".into()));
        }
        let class = Class {
            id: self.id,
            title: self.title.trim().to_string(),
            weekday: self.weekday,
            start: time(&self.start)?,
            end: time(&self.end)?,
            room: self.room.trim().to_string(),
            colour: self.colour.clone(),
        };
        if class.title.is_empty() {
            return Err(StudydeskError::Input("a class needs a title".into()));
        }
        if class.end <= class.start {
            return Err(StudydeskError::Input(
                "a class must end after it starts".into(),
            ));
        }
        Ok(class)
    }
}

impl From<&OneOff> for OneOffRecord {
    fn from(item: &OneOff) -> Self {
        Self {
            id: item.id,
            title: item.title.clone(),
            start: moment_text(item.start),
            end: moment_text(item.end),
            done: item.done,
        }
    }
}

impl OneOffRecord {
    fn to_core(&self) -> Result<OneOff> {
        let item = OneOff {
            id: self.id,
            title: self.title.trim().to_string(),
            start: moment(&self.start)?,
            end: moment(&self.end)?,
            done: self.done,
        };
        if item.title.is_empty() {
            return Err(StudydeskError::Input("give it a title".into()));
        }
        if item.end <= item.start {
            return Err(StudydeskError::Input("it must end after it starts".into()));
        }
        Ok(item)
    }
}

fn group(task: &Task, today: NaiveDate) -> TaskGroup {
    match Group::of(task, today) {
        Group::Overdue => TaskGroup::Overdue,
        Group::Today => TaskGroup::Today,
        Group::Upcoming => TaskGroup::Upcoming,
        Group::NoDate => TaskGroup::NoDate,
        Group::Done => TaskGroup::Done,
    }
}

fn task_record(task: &Task, today: NaiveDate) -> TaskRecord {
    TaskRecord {
        id: task.id,
        title: task.title.clone(),
        subject: task.subject.clone(),
        due: task.due.map(day_text),
        done: task.done,
        group: group(task, today),
    }
}

impl From<&Entry> for EntryRecord {
    fn from(entry: &Entry) -> Self {
        Self {
            id: entry.id,
            cents: entry.cents,
            category_id: entry.category_id,
            note: entry.note.clone(),
            day: day_text(entry.day),
        }
    }
}

// ----- the database -----

/// Studydesk's data on this device, in `studydesk.sqlite` inside the folder
/// given to [`Studydesk::open`], with backups in `backups/` beside it.
#[derive(uniffi::Object)]
pub struct Studydesk {
    db: Mutex<Db>,
    folder: PathBuf,
}

impl Studydesk {
    fn db(&self) -> MutexGuard<'_, Db> {
        // A panic while the lock was held leaves the data as SQLite left
        // it, which is consistent; carry on with it.
        self.db
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn backups_dir(&self) -> PathBuf {
        self.folder.join("backups")
    }
}

#[uniffi::export]
impl Studydesk {
    /// Opens or creates the database in `folder`, bringing it up to date,
    /// and makes today's backup if there is none yet.
    #[uniffi::constructor]
    pub fn open(folder: String) -> Result<Arc<Self>> {
        let folder = PathBuf::from(folder);
        std::fs::create_dir_all(&folder)
            .map_err(|error| StudydeskError::File(error.to_string()))?;
        let db = Db::open(&folder.join(DATABASE_FILE))?;
        let studydesk = Self {
            db: Mutex::new(db),
            folder,
        };
        backup::daily(&studydesk.db(), &studydesk.backups_dir(), now().date())?;
        Ok(Arc::new(studydesk))
    }

    // ----- schedule -----

    pub fn classes(&self) -> Result<Vec<ClassRecord>> {
        Ok(schedule::list_classes(&self.db())?
            .iter()
            .map(ClassRecord::from)
            .collect())
    }

    /// Saves a class and returns its id.
    pub fn save_class(&self, class: ClassRecord) -> Result<i64> {
        let mut class = class.to_core()?;
        schedule::save_class(&self.db(), &mut class)?;
        Ok(class.id.unwrap_or_default())
    }

    pub fn delete_class(&self, id: i64) -> Result<()> {
        Ok(schedule::delete_class(&self.db(), id)?)
    }

    pub fn one_offs(&self) -> Result<Vec<OneOffRecord>> {
        Ok(schedule::list_one_offs(&self.db())?
            .iter()
            .map(OneOffRecord::from)
            .collect())
    }

    /// Saves an exam or deadline and returns its id.
    pub fn save_one_off(&self, item: OneOffRecord) -> Result<i64> {
        let mut item = item.to_core()?;
        schedule::save_one_off(&self.db(), &mut item)?;
        Ok(item.id.unwrap_or_default())
    }

    pub fn delete_one_off(&self, id: i64) -> Result<()> {
        Ok(schedule::delete_one_off(&self.db(), id)?)
    }

    /// Everything on the calendar from `first` for `days` days, by start.
    pub fn blocks(&self, first: String, days: u32) -> Result<Vec<BlockRecord>> {
        let db = self.db();
        let classes = schedule::list_classes(&db)?;
        let one_offs = schedule::list_one_offs(&db)?;
        let found = schedule::occurrences(&classes, &one_offs, day(&first)?, i64::from(days));
        Ok(found
            .iter()
            .map(|occurrence| {
                let (kind, id, title, room, colour) = match occurrence.source {
                    Source::Class(index) => {
                        let class = &classes[index];
                        (
                            BlockKind::Class,
                            class.id,
                            class.title.clone(),
                            class.room.clone(),
                            class.colour.clone(),
                        )
                    }
                    Source::OneOff(index) => {
                        let item = &one_offs[index];
                        (
                            BlockKind::Exam,
                            item.id,
                            item.title.clone(),
                            String::new(),
                            String::new(),
                        )
                    }
                };
                BlockRecord {
                    kind,
                    id,
                    title,
                    room,
                    colour,
                    start: moment_text(occurrence.interval.start),
                    end: moment_text(occurrence.interval.end),
                }
            })
            .collect())
    }

    // ----- tasks -----

    /// Open tasks soonest due first, then done ones.
    pub fn tasks(&self) -> Result<Vec<TaskRecord>> {
        let today = now().date();
        Ok(tasks::list(&self.db())?
            .iter()
            .map(|task| task_record(task, today))
            .collect())
    }

    /// Saves a task's title, subject and due day, and returns its id.
    pub fn save_task(&self, task: TaskRecord) -> Result<i64> {
        let title = task.title.trim();
        if title.is_empty() {
            return Err(StudydeskError::Input("a task needs a title".into()));
        }
        let db = self.db();
        let mut stored = match task.id {
            Some(id) => tasks::list(&db)?
                .into_iter()
                .find(|existing| existing.id == Some(id))
                .ok_or_else(|| StudydeskError::Input("that task is gone".into()))?,
            None => Task::new(title),
        };
        stored.title = title.to_string();
        stored.subject = task.subject.trim().to_string();
        stored.due = task.due.as_deref().map(day).transpose()?;
        tasks::save(&db, &mut stored)?;
        Ok(stored.id.unwrap_or_default())
    }

    pub fn set_task_done(&self, id: i64, done: bool) -> Result<()> {
        let db = self.db();
        let mut task = tasks::list(&db)?
            .into_iter()
            .find(|task| task.id == Some(id))
            .ok_or_else(|| StudydeskError::Input("that task is gone".into()))?;
        Ok(tasks::set_done(&db, &mut task, done)?)
    }

    pub fn delete_task(&self, id: i64) -> Result<()> {
        Ok(tasks::delete(&self.db(), id)?)
    }

    // ----- notes -----

    /// Newest first.
    pub fn notes(&self) -> Result<Vec<NoteRecord>> {
        Ok(notes::list(&self.db())?
            .into_iter()
            .map(|note| NoteRecord {
                id: note.id,
                title: note.title,
                body: note.body,
                updated_at: moment_text(note.updated_at),
            })
            .collect())
    }

    /// Saves a note, stamping the time, and returns its id.
    pub fn save_note(&self, note: NoteRecord) -> Result<i64> {
        let mut stored = notes::Note::new();
        stored.id = note.id;
        stored.title = note.title;
        stored.body = note.body;
        notes::save(&self.db(), &mut stored)?;
        Ok(stored.id.unwrap_or_default())
    }

    pub fn delete_note(&self, id: i64) -> Result<()> {
        Ok(notes::delete(&self.db(), id)?)
    }

    // ----- spending -----

    pub fn categories(&self) -> Result<Vec<CategoryRecord>> {
        Ok(spending::list_categories(&self.db())?
            .into_iter()
            .map(|category| CategoryRecord {
                id: category.id,
                name: category.name,
                budget_cents: category.budget_cents,
            })
            .collect())
    }

    pub fn add_category(&self, name: String) -> Result<i64> {
        let name = name.trim();
        if name.is_empty() {
            return Err(StudydeskError::Input("a category needs a name".into()));
        }
        Ok(spending::add_category(&self.db(), name)?)
    }

    pub fn set_budget(&self, category_id: i64, budget_cents: Option<i64>) -> Result<()> {
        Ok(spending::set_budget(&self.db(), category_id, budget_cents)?)
    }

    /// How many expenses deleting the category would take with it.
    pub fn category_entry_count(&self, category_id: i64) -> Result<i64> {
        Ok(spending::entry_count(&self.db(), category_id)?)
    }

    pub fn delete_category(&self, category_id: i64) -> Result<()> {
        Ok(spending::delete_category(&self.db(), category_id)?)
    }

    /// One month's expenses, newest first.
    pub fn entries(&self, year: i32, month: u32) -> Result<Vec<EntryRecord>> {
        Ok(spending::entries_in_month(&self.db(), year, month)?
            .iter()
            .map(EntryRecord::from)
            .collect())
    }

    /// Saves an expense and returns its id.
    pub fn save_entry(&self, entry: EntryRecord) -> Result<i64> {
        if entry.cents < 0 {
            return Err(StudydeskError::Input("an amount cannot be negative".into()));
        }
        let mut stored = Entry {
            id: entry.id,
            cents: entry.cents,
            category_id: entry.category_id,
            note: entry.note.trim().to_string(),
            day: day(&entry.day)?,
        };
        spending::save_entry(&self.db(), &mut stored)?;
        Ok(stored.id.unwrap_or_default())
    }

    pub fn delete_entry(&self, id: i64) -> Result<()> {
        Ok(spending::delete_entry(&self.db(), id)?)
    }

    /// Spent per category in a month, next to its budget.
    pub fn totals(&self, year: i32, month: u32) -> Result<Vec<TotalRecord>> {
        Ok(spending::month_totals(&self.db(), year, month)?
            .into_iter()
            .map(|total| TotalRecord {
                name: total.name,
                spent_cents: total.spent_cents,
                budget_cents: total.budget_cents,
            })
            .collect())
    }

    /// A month's expenses as CSV, to share.
    pub fn export_csv(&self, year: i32, month: u32) -> Result<String> {
        Ok(spending::export_csv(&self.db(), year, month)?)
    }

    // ----- focus -----

    /// Records finished focus time, if at least a minute.
    pub fn record_focus(&self, seconds: u32, subject: String) -> Result<()> {
        if seconds < 60 {
            return Ok(());
        }
        Ok(pomodoro::record_work(
            &self.db(),
            now(),
            seconds,
            subject.trim(),
        )?)
    }

    /// Focus minutes per subject since the start of `since`, most first.
    pub fn minutes_by_subject(&self, since: String) -> Result<Vec<SubjectMinutes>> {
        let since = day(&since)?.and_hms_opt(0, 0, 0).unwrap_or_default();
        Ok(pomodoro::minutes_by_subject(&self.db(), since)?
            .into_iter()
            .map(|(subject, minutes)| SubjectMinutes { subject, minutes })
            .collect())
    }

    /// Focus minutes on each day since `since`, oldest first.
    pub fn minutes_per_day(&self, since: String) -> Result<Vec<DayMinutes>> {
        Ok(pomodoro::minutes_per_day(&self.db(), day(&since)?)?
            .into_iter()
            .map(|(date, minutes)| DayMinutes {
                day: day_text(date),
                minutes,
            })
            .collect())
    }

    /// Days in a row, up to today, with at least `goal` minutes of focus.
    pub fn streak(&self, goal: u32) -> Result<u32> {
        let today = now().date();
        let days = pomodoro::minutes_per_day(&self.db(), today - chrono::Duration::days(400))?;
        Ok(pomodoro::streak(&days, goal, today))
    }

    /// Earlier subjects, most recent first, then class titles not among them.
    pub fn subjects(&self) -> Result<Vec<String>> {
        let db = self.db();
        let mut subjects = pomodoro::subjects(&db)?;
        for class in schedule::list_classes(&db)? {
            if !subjects
                .iter()
                .any(|known| known.eq_ignore_ascii_case(&class.title))
            {
                subjects.push(class.title);
            }
        }
        Ok(subjects)
    }

    // ----- settings -----

    pub fn setting(&self, key: String) -> Result<Option<String>> {
        Ok(settings::get(&self.db(), &key)?)
    }

    pub fn set_setting(&self, key: String, value: String) -> Result<()> {
        Ok(settings::set(&self.db(), &key, &value)?)
    }

    // ----- reminders -----

    /// Reminders due at `at` (a moment), each to be shown once by its key.
    pub fn due_reminders(
        &self,
        at: String,
        preferences: ReminderPreferences,
    ) -> Result<Vec<ReminderRecord>> {
        let db = self.db();
        let found = reminders::due(
            moment(&at)?,
            &schedule::list_classes(&db)?,
            &schedule::list_one_offs(&db)?,
            &tasks::list(&db)?,
            reminders::Preferences {
                class_minutes: preferences.class_minutes,
                exams: preferences.exams,
                tasks: preferences.tasks,
            },
        );
        Ok(found
            .into_iter()
            .map(|reminder| ReminderRecord {
                key: reminder.key,
                title: reminder.title,
                body: reminder.body,
            })
            .collect())
    }

    /// When to wake up and call [`Self::due_reminders`] next, if ever.
    pub fn next_reminder_check(
        &self,
        at: String,
        preferences: ReminderPreferences,
    ) -> Result<Option<String>> {
        let db = self.db();
        let next = reminders::next_check(
            moment(&at)?,
            &schedule::list_classes(&db)?,
            &schedule::list_one_offs(&db)?,
            &tasks::list(&db)?,
            reminders::Preferences {
                class_minutes: preferences.class_minutes,
                exams: preferences.exams,
                tasks: preferences.tasks,
            },
        );
        Ok(next.map(moment_text))
    }

    // ----- backups, import and export -----

    pub fn backups(&self) -> Vec<BackupRecord> {
        backup::list(&self.backups_dir())
            .into_iter()
            .map(|backup| BackupRecord {
                path: backup.path.to_string_lossy().into_owned(),
                made: moment_text(backup.made),
                daily: backup.daily,
            })
            .collect()
    }

    /// Makes a backup now and returns where.
    pub fn back_up_now(&self) -> Result<String> {
        let path = backup::back_up_now(&self.db(), &self.backups_dir(), now())?;
        Ok(path.to_string_lossy().into_owned())
    }

    /// Writes a copy of everything to `path`, which must not exist yet: a
    /// file to move to another device.
    pub fn export_to(&self, path: String) -> Result<()> {
        Ok(backup::backup_to(&self.db(), Path::new(&path))?)
    }

    /// Replaces everything with the copy at `path` (a backup or a file from
    /// another device), after backing up what is here now.
    pub fn import_from(&self, path: String) -> Result<()> {
        backup::back_up_now(&self.db(), &self.backups_dir(), now())?;
        Ok(backup::restore(&mut self.db(), Path::new(&path))?)
    }

    /// Classes, exams and dated tasks as an `.ics` calendar file.
    pub fn calendar_ics(&self) -> Result<String> {
        let db = self.db();
        let today = now().date();
        let monday =
            today - chrono::Duration::days(i64::from(today.weekday().num_days_from_monday()));
        Ok(ics::calendar(
            &schedule::list_classes(&db)?,
            &schedule::list_one_offs(&db)?,
            &tasks::list(&db)?,
            monday,
            Utc::now().naive_utc(),
        ))
    }
}

// ----- helpers for the apps -----

/// Reads "12", "12.5", "12,50" or "€12.50" as cents.
#[uniffi::export]
pub fn parse_amount(text: String) -> Option<i64> {
    spending::parse_amount(&text)
}

/// Cents as "€12.50".
#[uniffi::export]
pub fn format_cents(cents: i64) -> String {
    spending::format_cents(cents)
}

/// "Today", "Tomorrow", "In 3 days" and so on, for `target` seen from
/// `today` (both days).
#[uniffi::export]
pub fn relative_day(target: String, today: String) -> Result<String> {
    Ok(dates::relative_day(day(&target)?, day(&today)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_folder(name: &str) -> String {
        let path = std::env::temp_dir().join(format!(
            "studydesk-mobile-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn a_class_round_trips_and_shows_on_the_calendar() {
        let folder = temp_folder("classes");
        let studydesk = Studydesk::open(folder.clone()).unwrap();
        let id = studydesk
            .save_class(ClassRecord {
                id: None,
                title: " Algebra ".into(),
                weekday: 0,
                start: "09:00".into(),
                end: "10:30".into(),
                room: "B2".into(),
                colour: "#0A84FF".into(),
            })
            .unwrap();
        let classes = studydesk.classes().unwrap();
        assert_eq!(classes[0].id, Some(id));
        assert_eq!(classes[0].title, "Algebra");

        // 2026-10-19 is a Monday.
        let blocks = studydesk.blocks("2026-10-19".into(), 7).unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].start, "2026-10-19T09:00");
        assert_eq!(blocks[0].kind, BlockKind::Class);
        std::fs::remove_dir_all(folder).ok();
    }

    #[test]
    fn bad_input_is_an_input_error() {
        let folder = temp_folder("input");
        let studydesk = Studydesk::open(folder.clone()).unwrap();
        let backwards = ClassRecord {
            id: None,
            title: "Algebra".into(),
            weekday: 0,
            start: "10:00".into(),
            end: "09:00".into(),
            room: String::new(),
            colour: String::new(),
        };
        assert!(matches!(
            studydesk.save_class(backwards),
            Err(StudydeskError::Input(_))
        ));
        assert!(matches!(
            studydesk.minutes_per_day("yesterday".into()),
            Err(StudydeskError::Input(_))
        ));
        std::fs::remove_dir_all(folder).ok();
    }

    #[test]
    fn tasks_keep_their_creation_when_edited() {
        let folder = temp_folder("tasks");
        let studydesk = Studydesk::open(folder.clone()).unwrap();
        let id = studydesk
            .save_task(TaskRecord {
                id: None,
                title: "Read".into(),
                subject: String::new(),
                due: Some("2026-10-23".into()),
                done: false,
                group: TaskGroup::NoDate,
            })
            .unwrap();
        studydesk
            .save_task(TaskRecord {
                id: Some(id),
                title: "Read chapter 5".into(),
                subject: "Physics".into(),
                due: None,
                done: false,
                group: TaskGroup::NoDate,
            })
            .unwrap();
        studydesk.set_task_done(id, true).unwrap();
        let tasks = studydesk.tasks().unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Read chapter 5");
        assert_eq!(tasks[0].due, None);
        assert_eq!(tasks[0].group, TaskGroup::Done);
        std::fs::remove_dir_all(folder).ok();
    }

    #[test]
    fn export_then_import_moves_data_between_devices() {
        let phone = temp_folder("phone");
        let laptop = temp_folder("laptop");
        let from = Studydesk::open(phone.clone()).unwrap();
        from.save_note(NoteRecord {
            id: None,
            title: "From the phone".into(),
            body: String::new(),
            updated_at: String::new(),
        })
        .unwrap();
        let file = format!("{phone}/export.sqlite");
        from.export_to(file.clone()).unwrap();

        let to = Studydesk::open(laptop.clone()).unwrap();
        to.import_from(file).unwrap();
        assert_eq!(to.notes().unwrap()[0].title, "From the phone");
        // What was there before the import is kept as a backup.
        assert!(to.backups().iter().any(|backup| !backup.daily));
        std::fs::remove_dir_all(phone).ok();
        std::fs::remove_dir_all(laptop).ok();
    }
}
