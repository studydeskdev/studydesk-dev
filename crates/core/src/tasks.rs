//! A to-do list: tasks with an optional subject and due date, ticked off
//! when done.

use chrono::{Local, NaiveDate, NaiveDateTime};
use rusqlite::params;

use crate::db::{Db, Result, format_datetime, parse_datetime};

const DATE_FORMAT: &str = "%Y-%m-%d";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub id: Option<i64>,
    pub title: String,
    /// A class or subject name; empty for none.
    pub subject: String,
    pub due: Option<NaiveDate>,
    pub done: bool,
    pub created_at: NaiveDateTime,
    pub done_at: Option<NaiveDateTime>,
}

impl Task {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: None,
            title: title.into(),
            subject: String::new(),
            due: None,
            done: false,
            created_at: Local::now().naive_local(),
            done_at: None,
        }
    }
}

/// Where a task belongs on the list, in the order the list shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    Overdue,
    Today,
    Upcoming,
    NoDate,
    Done,
}

impl Group {
    pub const ALL: [Group; 5] = [
        Group::Overdue,
        Group::Today,
        Group::Upcoming,
        Group::NoDate,
        Group::Done,
    ];

    pub fn of(task: &Task, today: NaiveDate) -> Group {
        if task.done {
            return Group::Done;
        }
        match task.due {
            Some(due) if due < today => Group::Overdue,
            Some(due) if due == today => Group::Today,
            Some(_) => Group::Upcoming,
            None => Group::NoDate,
        }
    }
}

/// Inserts a new task or updates an existing one.
pub fn save(db: &Db, task: &mut Task) -> Result<()> {
    let due = task.due.map(|due| due.format(DATE_FORMAT).to_string());
    let done_at = task.done_at.map(format_datetime);
    match task.id {
        Some(id) => {
            db.conn().execute(
                "UPDATE tasks SET title = ?1, subject = ?2, due = ?3, done = ?4, done_at = ?5
                 WHERE id = ?6",
                params![task.title, task.subject, due, task.done, done_at, id],
            )?;
        }
        None => {
            db.conn().execute(
                "INSERT INTO tasks (title, subject, due, done, created_at, done_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    task.title,
                    task.subject,
                    due,
                    task.done,
                    format_datetime(task.created_at),
                    done_at
                ],
            )?;
            task.id = Some(db.conn().last_insert_rowid());
        }
    }
    Ok(())
}

/// Ticks a task off, or back on, stamping when it was done.
pub fn set_done(db: &Db, task: &mut Task, done: bool) -> Result<()> {
    task.done = done;
    task.done_at = done.then(|| Local::now().naive_local());
    save(db, task)
}

/// Open tasks first, soonest due first and undated last; then done ones,
/// most recently done first.
pub fn list(db: &Db) -> Result<Vec<Task>> {
    let mut stmt = db.conn().prepare(
        "SELECT id, title, subject, due, done, created_at, done_at FROM tasks
         ORDER BY done,
                  CASE WHEN done THEN done_at END DESC,
                  due IS NULL, due, created_at",
    )?;
    let rows = stmt.query_map([], |row| {
        let due: Option<String> = row.get(3)?;
        let created: String = row.get(5)?;
        let done_at: Option<String> = row.get(6)?;
        Ok(Task {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            subject: row.get(2)?,
            due: due.and_then(|due| NaiveDate::parse_from_str(&due, DATE_FORMAT).ok()),
            done: row.get(4)?,
            created_at: parse_datetime(&created).unwrap_or_default(),
            done_at: done_at.as_deref().and_then(parse_datetime),
        })
    })?;
    rows.collect()
}

pub fn delete(db: &Db, id: i64) -> Result<()> {
    db.conn().execute("DELETE FROM tasks WHERE id = ?1", [id])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, DATE_FORMAT).unwrap()
    }

    fn add(db: &Db, title: &str, due: Option<&str>) -> Task {
        let mut task = Task::new(title);
        task.due = due.map(day);
        save(db, &mut task).unwrap();
        task
    }

    #[test]
    fn lists_open_by_due_date_then_done() {
        let db = Db::in_memory().unwrap();
        add(&db, "Someday", None);
        add(&db, "Later", Some("2026-11-02"));
        let mut done = add(&db, "Finished", Some("2026-10-01"));
        add(&db, "Soon", Some("2026-10-23"));
        set_done(&db, &mut done, true).unwrap();

        let titles: Vec<String> = list(&db).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(titles, ["Soon", "Later", "Someday", "Finished"]);
    }

    #[test]
    fn done_is_stamped_and_cleared() {
        let db = Db::in_memory().unwrap();
        let mut task = add(&db, "Read", None);
        set_done(&db, &mut task, true).unwrap();
        let stored = &list(&db).unwrap()[0];
        assert!(stored.done && stored.done_at.is_some());

        set_done(&db, &mut task, false).unwrap();
        let stored = &list(&db).unwrap()[0];
        assert!(!stored.done && stored.done_at.is_none());

        delete(&db, task.id.unwrap()).unwrap();
        assert!(list(&db).unwrap().is_empty());
    }

    #[test]
    fn groups_follow_the_due_date() {
        let today = day("2026-10-22");
        let mut task = Task::new("x");
        assert_eq!(Group::of(&task, today), Group::NoDate);
        task.due = Some(day("2026-10-21"));
        assert_eq!(Group::of(&task, today), Group::Overdue);
        task.due = Some(today);
        assert_eq!(Group::of(&task, today), Group::Today);
        task.due = Some(day("2026-10-30"));
        assert_eq!(Group::of(&task, today), Group::Upcoming);
        task.done = true;
        assert_eq!(Group::of(&task, today), Group::Done);
    }
}
