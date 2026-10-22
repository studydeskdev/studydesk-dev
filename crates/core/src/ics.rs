//! The schedule as an iCalendar (`.ics`) file, for phone and web calendars:
//! classes as weekly events, exams and deadlines as single ones, and tasks
//! with a due date as all-day events.
//!
//! Times are written as floating local times, so a calendar shows them at
//! the same clock time wherever it is.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};

use crate::schedule::{Class, OneOff};
use crate::tasks::Task;

/// The whole calendar. `from` is the first day classes repeat from; `stamp`
/// is when the file was made, in UTC.
pub fn calendar(
    classes: &[Class],
    one_offs: &[OneOff],
    tasks: &[Task],
    from: NaiveDate,
    stamp: NaiveDateTime,
) -> String {
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//Studydesk//Studydesk//EN".to_string(),
        "CALSCALE:GREGORIAN".to_string(),
        "X-WR-CALNAME:Studydesk".to_string(),
    ];
    let stamp = format!("DTSTAMP:{}Z", stamp.format("%Y%m%dT%H%M%S"));

    for class in classes {
        let Some(id) = class.id else { continue };
        // The first day on or after `from` that falls on the class's weekday.
        let ahead = (i64::from(class.weekday) - i64::from(from.weekday().num_days_from_monday()))
            .rem_euclid(7);
        let day = from + Duration::days(ahead);
        lines.push("BEGIN:VEVENT".into());
        lines.push(format!("UID:class-{id}@studydesk"));
        lines.push(stamp.clone());
        lines.push(format!("DTSTART:{}", local(day.and_time(class.start))));
        lines.push(format!("DTEND:{}", local(day.and_time(class.end))));
        lines.push("RRULE:FREQ=WEEKLY".into());
        lines.push(format!("SUMMARY:{}", escape(&class.title)));
        if !class.room.is_empty() {
            lines.push(format!("LOCATION:{}", escape(&class.room)));
        }
        lines.push("END:VEVENT".into());
    }

    for item in one_offs.iter().filter(|item| !item.done) {
        let Some(id) = item.id else { continue };
        lines.push("BEGIN:VEVENT".into());
        lines.push(format!("UID:one-off-{id}@studydesk"));
        lines.push(stamp.clone());
        lines.push(format!("DTSTART:{}", local(item.start)));
        lines.push(format!("DTEND:{}", local(item.end)));
        lines.push(format!("SUMMARY:{}", escape(&item.title)));
        lines.push("END:VEVENT".into());
    }

    for task in tasks.iter().filter(|task| !task.done) {
        let (Some(id), Some(due)) = (task.id, task.due) else {
            continue;
        };
        lines.push("BEGIN:VEVENT".into());
        lines.push(format!("UID:task-{id}@studydesk"));
        lines.push(stamp.clone());
        lines.push(format!("DTSTART;VALUE=DATE:{}", due.format("%Y%m%d")));
        lines.push(format!(
            "DTEND;VALUE=DATE:{}",
            (due + Duration::days(1)).format("%Y%m%d")
        ));
        lines.push(format!(
            "SUMMARY:{}",
            escape(&format!("Due: {}", task.title))
        ));
        if !task.subject.is_empty() {
            lines.push(format!("DESCRIPTION:{}", escape(&task.subject)));
        }
        lines.push("END:VEVENT".into());
    }

    lines.push("END:VCALENDAR".into());
    let mut out = String::new();
    for line in lines {
        out.push_str(&fold(&line));
        out.push_str("\r\n");
    }
    out
}

fn local(time: NaiveDateTime) -> String {
    time.format("%Y%m%dT%H%M%S").to_string()
}

/// Escapes text the way iCalendar wants: backslashes, semicolons, commas
/// and line breaks.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

/// Splits a line longer than 75 bytes into continuation lines that start
/// with a space, never inside a character.
fn fold(line: &str) -> String {
    const LIMIT: usize = 75;
    let mut out = String::with_capacity(line.len() + line.len() / LIMIT * 3);
    let mut width = 0;
    for c in line.chars() {
        // Continuation lines spend one byte on their leading space.
        if width + c.len_utf8() > LIMIT {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += c.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn time(text: &str) -> NaiveTime {
        NaiveTime::parse_from_str(text, "%H:%M").unwrap()
    }

    #[test]
    fn a_class_repeats_weekly_from_its_next_weekday() {
        let class = Class {
            id: Some(3),
            title: "Algebra, part II".into(),
            weekday: 0,
            start: time("09:00"),
            end: time("10:30"),
            room: "B2".into(),
            colour: String::new(),
        };
        // 2026-10-22 is a Thursday, so the next Monday is the 26th.
        let text = calendar(
            &[class],
            &[],
            &[],
            day("2026-10-22"),
            day("2026-10-22").and_hms_opt(12, 0, 0).unwrap(),
        );
        assert!(text.starts_with("BEGIN:VCALENDAR\r\n"));
        assert!(text.ends_with("END:VCALENDAR\r\n"));
        assert!(text.contains("DTSTART:20261026T090000\r\n"));
        assert!(text.contains("DTEND:20261026T103000\r\n"));
        assert!(text.contains("RRULE:FREQ=WEEKLY\r\n"));
        assert!(text.contains("SUMMARY:Algebra\\, part II\r\n"));
        assert!(text.contains("LOCATION:B2\r\n"));
        assert!(text.contains("DTSTAMP:20261022T120000Z\r\n"));
    }

    #[test]
    fn tasks_are_all_day_and_done_things_are_left_out() {
        let mut task = Task::new("Read chapter 5");
        task.id = Some(1);
        task.due = Some(day("2026-10-23"));
        let mut done = task.clone();
        done.id = Some(2);
        done.done = true;
        let text = calendar(
            &[],
            &[],
            &[task, done],
            day("2026-10-22"),
            day("2026-10-22").and_hms_opt(0, 0, 0).unwrap(),
        );
        assert!(text.contains("DTSTART;VALUE=DATE:20261023\r\n"));
        assert!(text.contains("DTEND;VALUE=DATE:20261024\r\n"));
        assert_eq!(text.matches("BEGIN:VEVENT").count(), 1);
    }

    #[test]
    fn long_lines_fold_without_splitting_characters() {
        let line = format!("SUMMARY:{}", "é".repeat(60));
        let folded = fold(&line);
        for part in folded.split("\r\n") {
            assert!(part.len() <= 75, "{} bytes", part.len());
        }
        assert_eq!(folded.replace("\r\n ", ""), line);
        assert_eq!(escape("a;b\nc\\"), "a\\;b\\nc\\\\");
    }
}
