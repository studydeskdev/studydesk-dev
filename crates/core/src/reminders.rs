//! When to remind the person of what: a class a few minutes before it
//! starts, an exam or deadline a day and an hour before, and tasks due today
//! in the morning. Pure: given the time and the data, it says which
//! reminders are due; the app shows each once, by its key.

use chrono::{Datelike, Duration, NaiveDateTime, NaiveTime};

/// How far ahead [`next_check`] looks for classes.
const LOOKAHEAD_DAYS: i64 = 8;

use crate::dates::relative_day;
use crate::schedule::{Class, OneOff};
use crate::tasks::Task;

/// Which reminders the person wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    /// Minutes before a class starts; 0 for none.
    pub class_minutes: i64,
    /// A day and an hour before each exam or deadline.
    pub exams: bool,
    /// Tasks due today, from [`TASK_HOUR`] on.
    pub tasks: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            class_minutes: 5,
            exams: true,
            tasks: true,
        }
    }
}

/// The hour of the morning tasks due that day are brought up.
pub const TASK_HOUR: u32 = 9;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reminder {
    /// The same for the same reminder every time it is due, so it is shown
    /// once.
    pub key: String,
    pub title: String,
    pub body: String,
}

/// Every reminder due at `now`.
pub fn due(
    now: NaiveDateTime,
    classes: &[Class],
    one_offs: &[OneOff],
    tasks: &[Task],
    preferences: Preferences,
) -> Vec<Reminder> {
    let mut found = Vec::new();
    let today = now.date();

    if preferences.class_minutes > 0 {
        let lead = Duration::minutes(preferences.class_minutes);
        let weekday = today.weekday().num_days_from_monday() as u8;
        for class in classes.iter().filter(|class| class.weekday == weekday) {
            let Some(id) = class.id else { continue };
            let until = today.and_time(class.start) - now;
            if until >= Duration::zero() && until <= lead {
                let place = if class.room.is_empty() {
                    String::new()
                } else {
                    format!(" in {}", class.room)
                };
                found.push(Reminder {
                    key: format!("class:{id}:{today}"),
                    title: class.title.clone(),
                    body: format!("Starts at {}{place}.", class.start.format("%H:%M")),
                });
            }
        }
    }

    if preferences.exams {
        for item in one_offs.iter().filter(|item| !item.done) {
            let Some(id) = item.id else { continue };
            let until = item.start - now;
            if until <= Duration::zero() {
                continue;
            }
            let at = item.start.format("%H:%M");
            // The hour before; or else the day before, unless the hour is
            // close enough that it would come right after.
            let (lead, body) = if until <= Duration::hours(1) {
                ("hour", format!("Starts at {at}."))
            } else if until <= Duration::days(1) {
                let day = relative_day(item.start.date(), today);
                ("day", format!("{day} at {at}."))
            } else {
                continue;
            };
            found.push(Reminder {
                key: format!("exam:{id}:{lead}"),
                title: item.title.clone(),
                body,
            });
        }
    }

    let morning = NaiveTime::from_hms_opt(TASK_HOUR, 0, 0).unwrap_or_default();
    if preferences.tasks && now.time() >= morning {
        let due_today: Vec<&Task> = tasks
            .iter()
            .filter(|task| !task.done && task.due == Some(today))
            .collect();
        if !due_today.is_empty() {
            let title = match due_today.len() {
                1 => "1 task due today".to_string(),
                count => format!("{count} tasks due today"),
            };
            let names: Vec<&str> = due_today.iter().map(|task| task.title.as_str()).collect();
            found.push(Reminder {
                key: format!("tasks:{today}"),
                title,
                body: names.join(", "),
            });
        }
    }
    found
}

/// The next moment after `now` at which [`due`] may have something new: a
/// class's lead time, an exam's day or hour before, or the morning hour for
/// tasks. For apps that must wake up to remind, such as on a phone.
pub fn next_check(
    now: NaiveDateTime,
    classes: &[Class],
    one_offs: &[OneOff],
    tasks: &[Task],
    preferences: Preferences,
) -> Option<NaiveDateTime> {
    let mut candidates = Vec::new();
    if preferences.class_minutes > 0 {
        let lead = Duration::minutes(preferences.class_minutes);
        for offset in 0..LOOKAHEAD_DAYS {
            let day = now.date() + Duration::days(offset);
            let weekday = day.weekday().num_days_from_monday() as u8;
            for class in classes.iter().filter(|class| class.weekday == weekday) {
                candidates.push(day.and_time(class.start) - lead);
            }
        }
    }
    if preferences.exams {
        for item in one_offs.iter().filter(|item| !item.done) {
            candidates.push(item.start - Duration::days(1));
            candidates.push(item.start - Duration::hours(1));
        }
    }
    if preferences.tasks && tasks.iter().any(|task| !task.done && task.due.is_some()) {
        let morning = NaiveTime::from_hms_opt(TASK_HOUR, 0, 0).unwrap_or_default();
        candidates.push(now.date().and_time(morning));
        candidates.push((now.date() + Duration::days(1)).and_time(morning));
    }
    candidates.into_iter().filter(|at| *at > now).min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    // 2026-10-22 is a Thursday.
    fn at(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(&format!("2026-10-22 {text}"), "%Y-%m-%d %H:%M").unwrap()
    }

    fn time(text: &str) -> NaiveTime {
        NaiveTime::parse_from_str(text, "%H:%M").unwrap()
    }

    fn class(start: &str) -> Class {
        Class {
            id: Some(1),
            title: "Algebra".into(),
            weekday: 3,
            start: time(start),
            end: time("23:00"),
            room: "B2".into(),
            colour: String::new(),
        }
    }

    fn exam(start: NaiveDateTime) -> OneOff {
        OneOff {
            id: Some(7),
            title: "Physics exam".into(),
            start,
            end: start + Duration::hours(2),
            done: false,
        }
    }

    fn keys(found: &[Reminder]) -> Vec<&str> {
        found.iter().map(|reminder| reminder.key.as_str()).collect()
    }

    #[test]
    fn a_class_is_due_within_its_lead() {
        let prefs = Preferences::default();
        let classes = [class("10:00")];
        assert!(due(at("09:54"), &classes, &[], &[], prefs).is_empty());
        let found = due(at("09:56"), &classes, &[], &[], prefs);
        assert_eq!(keys(&found), ["class:1:2026-10-22"]);
        assert_eq!(found[0].body, "Starts at 10:00 in B2.");
        assert!(due(at("10:01"), &classes, &[], &[], prefs).is_empty());
        let off = Preferences {
            class_minutes: 0,
            ..prefs
        };
        assert!(due(at("09:56"), &classes, &[], &[], off).is_empty());
    }

    #[test]
    fn an_exam_is_due_a_day_and_then_an_hour_before() {
        let prefs = Preferences::default();
        let exams = [exam(at("14:00") + Duration::days(1))];
        assert!(due(at("13:00"), &[], &exams, &[], prefs).is_empty());
        let day = due(at("14:30"), &[], &exams, &[], prefs);
        assert_eq!(keys(&day), ["exam:7:day"]);
        assert_eq!(day[0].body, "Tomorrow at 14:00.");
        let hour = due(at("13:30") + Duration::days(1), &[], &exams, &[], prefs);
        assert_eq!(keys(&hour), ["exam:7:hour"]);
        assert!(due(at("14:00") + Duration::days(1), &[], &exams, &[], prefs).is_empty());
    }

    #[test]
    fn tasks_due_today_come_up_in_the_morning() {
        let prefs = Preferences::default();
        let today = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
        let mut read = Task::new("Read chapter 5");
        read.due = Some(today);
        let mut later = Task::new("Later");
        later.due = Some(today + Duration::days(1));
        let tasks = [read, later];
        assert!(due(at("08:59"), &[], &[], &tasks, prefs).is_empty());
        let found = due(at("09:00"), &[], &[], &tasks, prefs);
        assert_eq!(keys(&found), ["tasks:2026-10-22"]);
        assert_eq!(found[0].title, "1 task due today");
        assert_eq!(found[0].body, "Read chapter 5");
    }

    #[test]
    fn next_check_is_the_soonest_moment_something_comes_due() {
        let prefs = Preferences::default();
        let classes = [class("10:00")];
        let exams = [exam(at("12:00"))];
        // The class's lead time comes first, then the exam's hour before.
        assert_eq!(
            next_check(at("09:00"), &classes, &exams, &[], prefs),
            Some(at("09:55"))
        );
        assert_eq!(
            next_check(at("09:55"), &classes, &exams, &[], prefs),
            Some(at("11:00"))
        );
        // Then next week's class.
        assert_eq!(
            next_check(at("11:00"), &classes, &exams, &[], prefs),
            Some(at("09:55") + Duration::days(7))
        );
        // Nothing to remind of, nothing to check.
        let none = Preferences {
            class_minutes: 0,
            exams: false,
            tasks: false,
        };
        assert_eq!(next_check(at("09:00"), &classes, &exams, &[], none), None);
    }
}
