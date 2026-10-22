//! Repeating weekly classes and one-off blocks such as exams or deadlines.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime};
use rusqlite::params;

use crate::availability::Interval;
use crate::db::{Db, Result, format_datetime, parse_datetime};

const TIME_FORMAT: &str = "%H:%M";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Class {
    pub id: Option<i64>,
    pub title: String,
    /// 0 is Monday, 6 is Sunday.
    pub weekday: u8,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub room: String,
    pub colour: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneOff {
    pub id: Option<i64>,
    pub title: String,
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    pub done: bool,
}

pub fn save_class(db: &Db, class: &mut Class) -> Result<()> {
    let start = class.start.format(TIME_FORMAT).to_string();
    let end = class.end.format(TIME_FORMAT).to_string();
    match class.id {
        Some(id) => {
            db.conn().execute(
                "UPDATE classes SET title = ?1, weekday = ?2, start_time = ?3,
                 end_time = ?4, room = ?5, colour = ?6 WHERE id = ?7",
                params![
                    class.title,
                    class.weekday,
                    start,
                    end,
                    class.room,
                    class.colour,
                    id
                ],
            )?;
        }
        None => {
            db.conn().execute(
                "INSERT INTO classes (title, weekday, start_time, end_time, room, colour)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    class.title,
                    class.weekday,
                    start,
                    end,
                    class.room,
                    class.colour
                ],
            )?;
            class.id = Some(db.conn().last_insert_rowid());
        }
    }
    Ok(())
}

pub fn list_classes(db: &Db) -> Result<Vec<Class>> {
    let mut stmt = db.conn().prepare(
        "SELECT id, title, weekday, start_time, end_time, room, colour
         FROM classes ORDER BY weekday, start_time",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Class {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            weekday: row.get(2)?,
            start: NaiveTime::parse_from_str(&row.get::<_, String>(3)?, TIME_FORMAT)
                .unwrap_or_default(),
            end: NaiveTime::parse_from_str(&row.get::<_, String>(4)?, TIME_FORMAT)
                .unwrap_or_default(),
            room: row.get(5)?,
            colour: row.get(6)?,
        })
    })?;
    rows.collect()
}

pub fn delete_class(db: &Db, id: i64) -> Result<()> {
    db.conn()
        .execute("DELETE FROM classes WHERE id = ?1", [id])?;
    Ok(())
}

pub fn save_one_off(db: &Db, item: &mut OneOff) -> Result<()> {
    let start = format_datetime(item.start);
    let end = format_datetime(item.end);
    match item.id {
        Some(id) => {
            db.conn().execute(
                "UPDATE one_offs SET title = ?1, start_at = ?2, end_at = ?3, done = ?4 WHERE id = ?5",
                params![item.title, start, end, item.done, id],
            )?;
        }
        None => {
            db.conn().execute(
                "INSERT INTO one_offs (title, start_at, end_at, done) VALUES (?1, ?2, ?3, ?4)",
                params![item.title, start, end, item.done],
            )?;
            item.id = Some(db.conn().last_insert_rowid());
        }
    }
    Ok(())
}

pub fn list_one_offs(db: &Db) -> Result<Vec<OneOff>> {
    let mut stmt = db
        .conn()
        .prepare("SELECT id, title, start_at, end_at, done FROM one_offs ORDER BY start_at")?;
    let rows = stmt.query_map([], |row| {
        let start: String = row.get(2)?;
        let end: String = row.get(3)?;
        Ok(OneOff {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            start: parse_datetime(&start).unwrap_or_default(),
            end: parse_datetime(&end).unwrap_or_default(),
            done: row.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn delete_one_off(db: &Db, id: i64) -> Result<()> {
    db.conn()
        .execute("DELETE FROM one_offs WHERE id = ?1", [id])?;
    Ok(())
}

/// Where an [`Occurrence`] comes from: an index into the classes or one-offs
/// it was made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Class(usize),
    OneOff(usize),
}

/// One block on the calendar: a class on a given day, or a one-off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub interval: Interval,
    pub source: Source,
}

/// Everything on the calendar from `first` for `days` days: every class on
/// its weekday, plus each one-off that is not done and touches those days.
/// Sorted by start time.
pub fn occurrences(
    classes: &[Class],
    one_offs: &[OneOff],
    first: NaiveDate,
    days: i64,
) -> Vec<Occurrence> {
    let mut found = Vec::new();
    for offset in 0..days {
        let day = first + Duration::days(offset);
        let weekday = day.weekday().num_days_from_monday() as u8;
        for (index, class) in classes.iter().enumerate() {
            if class.weekday != weekday {
                continue;
            }
            if let Some(interval) =
                Interval::new(day.and_time(class.start), day.and_time(class.end))
            {
                found.push(Occurrence {
                    interval,
                    source: Source::Class(index),
                });
            }
        }
    }
    let last = first + Duration::days(days);
    for (index, item) in one_offs.iter().enumerate() {
        if item.done || item.start.date() >= last || item.end.date() < first {
            continue;
        }
        if let Some(interval) = Interval::new(item.start, item.end) {
            found.push(Occurrence {
                interval,
                source: Source::OneOff(index),
            });
        }
    }
    found.sort_by_key(|occurrence| occurrence.interval);
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn time(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    #[test]
    fn classes_repeat_on_their_weekday_only() {
        // 2026-10-19 is a Monday.
        let monday = NaiveDate::from_ymd_opt(2026, 10, 19).unwrap();
        let classes = vec![Class {
            id: None,
            title: "Algebra".into(),
            weekday: 0,
            start: time(9, 0),
            end: time(10, 30),
            room: String::new(),
            colour: String::new(),
        }];
        let found = occurrences(&classes, &[], monday, 8);
        assert_eq!(found.len(), 2, "Monday of both weeks, nothing else");
        assert_eq!(found[0].interval.start, monday.and_time(time(9, 0)));
        assert_eq!(
            found[1].interval.start.date(),
            monday + chrono::Duration::days(7)
        );
        assert_eq!(found[1].source, Source::Class(0));
    }

    #[test]
    fn done_one_offs_are_left_out() {
        let day = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
        let exam = |done| OneOff {
            id: None,
            title: "Exam".into(),
            start: day.and_time(time(14, 0)),
            end: day.and_time(time(16, 0)),
            done,
        };
        assert_eq!(occurrences(&[], &[exam(false)], day, 1).len(), 1);
        assert!(occurrences(&[], &[exam(true)], day, 1).is_empty());
    }
}
