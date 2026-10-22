//! The pomodoro cycle: work, short break, and a long break after every
//! `cycle` work phases. Pure state, so the app drives it with elapsed time.

use chrono::{Duration as Days, Local, NaiveDate, NaiveDateTime};
use rusqlite::params;
use std::time::Duration;

use crate::db::{Db, Result, format_datetime};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Work,
    ShortBreak,
    LongBreak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub work: Duration,
    pub short_break: Duration,
    pub long_break: Duration,
    /// Work phases before a long break.
    pub cycle: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            work: Duration::from_secs(25 * 60),
            short_break: Duration::from_secs(5 * 60),
            long_break: Duration::from_secs(15 * 60),
            cycle: 4,
        }
    }
}

/// A phase ended and the timer moved on to `next`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finished {
    pub phase: Phase,
    pub next: Phase,
    /// How long the phase ran: its full length, or less when it was skipped.
    pub seconds: u32,
}

#[derive(Debug)]
pub struct Timer {
    settings: Settings,
    phase: Phase,
    /// The length of the current phase as it started. Changing the settings
    /// mid-phase does not change it.
    total: f64,
    remaining: f64,
    running: bool,
    work_done: u32,
}

impl Timer {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            phase: Phase::Work,
            total: settings.work.as_secs_f64(),
            remaining: settings.work.as_secs_f64(),
            running: false,
            work_done: 0,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn running(&self) -> bool {
        self.running
    }

    pub fn work_done(&self) -> u32 {
        self.work_done
    }

    /// Whole seconds left in the current phase, rounded up so it never shows 0
    /// while time is left.
    pub fn remaining_secs(&self) -> u32 {
        self.remaining.ceil().max(0.0) as u32
    }

    /// Whole seconds spent in the current phase so far.
    pub fn elapsed_secs(&self) -> u32 {
        (self.total - self.remaining.max(0.0)).round().max(0.0) as u32
    }

    pub fn progress(&self) -> f32 {
        (1.0 - self.remaining / self.total.max(1.0)).clamp(0.0, 1.0) as f32
    }

    /// New lengths take effect at once for the current phase when it is
    /// stopped, and from the next phase otherwise.
    pub fn set_settings(&mut self, settings: Settings) {
        self.settings = settings;
        if !self.running {
            self.reset();
        }
    }

    pub fn start(&mut self) {
        self.running = true;
    }

    pub fn pause(&mut self) {
        self.running = false;
    }

    /// Puts the current phase back to its full length, stopped.
    pub fn reset(&mut self) {
        self.total = self.length(self.phase).as_secs_f64();
        self.remaining = self.total;
        self.running = false;
    }

    /// Ends the current phase now and moves to the next one.
    pub fn skip(&mut self) -> Finished {
        self.advance()
    }

    /// Moves the clock on. Returns the change when a phase ends.
    pub fn tick(&mut self, elapsed: Duration) -> Option<Finished> {
        if !self.running {
            return None;
        }
        self.remaining -= elapsed.as_secs_f64();
        (self.remaining <= 0.0).then(|| self.advance())
    }

    fn advance(&mut self) -> Finished {
        let finished = self.phase;
        let seconds = self.elapsed_secs();
        if finished == Phase::Work {
            self.work_done += 1;
        }
        self.phase = match finished {
            Phase::Work if self.work_done.is_multiple_of(self.settings.cycle.max(1)) => {
                Phase::LongBreak
            }
            Phase::Work => Phase::ShortBreak,
            Phase::ShortBreak | Phase::LongBreak => Phase::Work,
        };
        // Stop at each boundary so the person chooses when the next phase starts.
        self.reset();
        Finished {
            phase: finished,
            next: self.phase,
            seconds,
        }
    }

    fn length(&self, phase: Phase) -> Duration {
        match phase {
            Phase::Work => self.settings.work,
            Phase::ShortBreak => self.settings.short_break,
            Phase::LongBreak => self.settings.long_break,
        }
    }
}

/// A finished work phase, for the stats.
pub fn record_work(db: &Db, finished_at: NaiveDateTime, seconds: u32, subject: &str) -> Result<()> {
    db.conn().execute(
        "INSERT INTO pomodoro_sessions (finished_at, seconds, subject) VALUES (?1, ?2, ?3)",
        params![format_datetime(finished_at), seconds, subject],
    )?;
    Ok(())
}

/// Minutes of finished work per subject since `since`, most first.
pub fn minutes_by_subject(db: &Db, since: NaiveDateTime) -> Result<Vec<(String, u32)>> {
    let mut stmt = db.conn().prepare(
        "SELECT subject, SUM(seconds) FROM pomodoro_sessions
         WHERE finished_at >= ?1 GROUP BY subject ORDER BY SUM(seconds) DESC",
    )?;
    let rows = stmt.query_map([format_datetime(since)], |row| {
        let seconds: i64 = row.get(1)?;
        Ok((row.get::<_, String>(0)?, (seconds / 60) as u32))
    })?;
    rows.collect()
}

/// Subjects focused on before, most recent first, without blanks.
pub fn subjects(db: &Db) -> Result<Vec<String>> {
    let mut stmt = db.conn().prepare(
        "SELECT subject FROM pomodoro_sessions WHERE subject != ''
         GROUP BY subject ORDER BY MAX(finished_at) DESC LIMIT 20",
    )?;
    let rows = stmt.query_map([], |row| row.get(0))?;
    rows.collect()
}

/// Minutes of finished work on each day since `since`, oldest first. Days
/// without any are left out.
pub fn minutes_per_day(db: &Db, since: NaiveDate) -> Result<Vec<(NaiveDate, u32)>> {
    let mut stmt = db.conn().prepare(
        "SELECT substr(finished_at, 1, 10) AS day, SUM(seconds) FROM pomodoro_sessions
         WHERE finished_at >= ?1 GROUP BY day ORDER BY day",
    )?;
    let start = format_datetime(since.and_hms_opt(0, 0, 0).unwrap_or_default());
    let rows = stmt.query_map([start], |row| {
        let day: String = row.get(0)?;
        let seconds: i64 = row.get(1)?;
        Ok((day, (seconds / 60) as u32))
    })?;
    let mut days = Vec::new();
    for row in rows {
        let (day, minutes) = row?;
        if let Ok(day) = NaiveDate::parse_from_str(&day, "%Y-%m-%d") {
            days.push((day, minutes));
        }
    }
    Ok(days)
}

/// Days in a row, up to `today`, with at least `goal` minutes of focus.
/// Today only counts once its goal is met, and not meeting it yet does not
/// break the streak.
pub fn streak(days: &[(NaiveDate, u32)], goal: u32, today: NaiveDate) -> u32 {
    let goal = goal.max(1);
    let met = |day: NaiveDate| {
        days.iter()
            .any(|(date, minutes)| *date == day && *minutes >= goal)
    };
    let mut day = if met(today) {
        today
    } else {
        today - Days::days(1)
    };
    let mut count = 0;
    while met(day) {
        count += 1;
        day -= Days::days(1);
    }
    count
}

/// Minutes of finished work today, local time.
pub fn minutes_today(db: &Db) -> Result<u32> {
    let midnight = Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap_or_default();
    let rows = minutes_by_subject(db, midnight)?;
    Ok(rows.iter().map(|(_, minutes)| minutes).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short() -> Settings {
        Settings {
            work: Duration::from_secs(10),
            short_break: Duration::from_secs(3),
            long_break: Duration::from_secs(7),
            cycle: 2,
        }
    }

    #[test]
    fn does_nothing_until_started() {
        let mut timer = Timer::new(short());
        assert_eq!(timer.tick(Duration::from_secs(30)), None);
        assert_eq!(timer.remaining_secs(), 10);
    }

    #[test]
    fn work_then_short_break_then_long_break_every_cycle() {
        let mut timer = Timer::new(short());
        timer.start();
        assert_eq!(
            timer.tick(Duration::from_secs(10)),
            Some(Finished {
                phase: Phase::Work,
                next: Phase::ShortBreak,
                seconds: 10,
            })
        );
        assert!(!timer.running(), "a boundary stops the timer");

        timer.start();
        assert_eq!(
            timer.tick(Duration::from_secs(3)),
            Some(Finished {
                phase: Phase::ShortBreak,
                next: Phase::Work,
                seconds: 3,
            })
        );

        timer.start();
        assert_eq!(
            timer.tick(Duration::from_secs(10)),
            Some(Finished {
                phase: Phase::Work,
                next: Phase::LongBreak,
                seconds: 10,
            })
        );
        assert_eq!(timer.work_done(), 2);
    }

    #[test]
    fn remaining_rounds_up_so_it_never_shows_zero_early() {
        let mut timer = Timer::new(short());
        timer.start();
        timer.tick(Duration::from_millis(9_400));
        assert_eq!(timer.remaining_secs(), 1);
    }

    #[test]
    fn skip_and_reset() {
        let mut timer = Timer::new(short());
        timer.start();
        timer.tick(Duration::from_secs(4));
        timer.reset();
        assert_eq!(timer.remaining_secs(), 10);
        assert!(!timer.running());

        timer.start();
        timer.tick(Duration::from_secs(4));
        let finished = timer.skip();
        assert_eq!(finished.next, Phase::ShortBreak);
        assert_eq!(
            finished.seconds, 4,
            "a skipped phase reports the time it ran"
        );
        assert_eq!(timer.work_done(), 1);
    }

    #[test]
    fn new_lengths_wait_for_the_next_phase_while_running() {
        let mut timer = Timer::new(short());
        timer.start();
        timer.tick(Duration::from_secs(2));
        timer.set_settings(Settings {
            work: Duration::from_secs(60),
            ..short()
        });
        assert_eq!(timer.remaining_secs(), 8);
        let finished = timer.tick(Duration::from_secs(8)).unwrap();
        assert_eq!(finished.seconds, 10, "the phase that ran was 10 s long");

        // The break, then the next focus phase uses the new length.
        timer.skip();
        assert_eq!(timer.remaining_secs(), 60);
    }

    #[test]
    fn elapsed_counts_time_in_the_current_phase() {
        let mut timer = Timer::new(short());
        timer.start();
        timer.tick(Duration::from_millis(6_400));
        assert_eq!(timer.elapsed_secs(), 6);
        timer.reset();
        assert_eq!(timer.elapsed_secs(), 0);
    }

    #[test]
    fn progress_runs_from_zero_to_one() {
        let mut timer = Timer::new(short());
        assert_eq!(timer.progress(), 0.0);
        timer.start();
        timer.tick(Duration::from_secs(5));
        assert!((timer.progress() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn subjects_are_distinct_most_recent_first() {
        let db = Db::in_memory().unwrap();
        let at = |text: &str| NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").unwrap();
        record_work(&db, at("2026-10-01 09:00"), 1500, "Physics").unwrap();
        record_work(&db, at("2026-10-02 09:00"), 1500, "Algebra").unwrap();
        record_work(&db, at("2026-10-03 09:00"), 1500, "Physics").unwrap();
        record_work(&db, at("2026-10-04 09:00"), 1500, "").unwrap();
        assert_eq!(subjects(&db).unwrap(), ["Physics", "Algebra"]);
    }

    #[test]
    fn minutes_add_up_per_day() {
        let db = Db::in_memory().unwrap();
        let at = |text: &str| NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").unwrap();
        record_work(&db, at("2026-10-01 09:00"), 1500, "").unwrap();
        record_work(&db, at("2026-10-01 18:00"), 600, "").unwrap();
        record_work(&db, at("2026-10-03 09:00"), 1500, "").unwrap();
        record_work(&db, at("2026-09-30 23:00"), 1500, "").unwrap();
        let day = |text: &str| NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap();
        assert_eq!(
            minutes_per_day(&db, day("2026-10-01")).unwrap(),
            vec![(day("2026-10-01"), 35), (day("2026-10-03"), 25)]
        );
    }

    #[test]
    fn streak_counts_days_in_a_row_that_met_the_goal() {
        let today = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
        let ago = |n: i64| today - Days::days(n);
        let days = vec![
            (ago(5), 120),
            (ago(3), 60),
            (ago(2), 130),
            (ago(1), 125),
            (ago(0), 30),
        ];
        // Today is not met yet, which does not break the run of two.
        assert_eq!(streak(&days, 120, today), 2);
        // Once it is, it counts.
        let mut done = days.clone();
        done[4].1 = 120;
        assert_eq!(streak(&done, 120, today), 3);
        // A missed day ends it.
        assert_eq!(streak(&days, 100, ago(4)), 1);
        assert_eq!(streak(&[], 120, today), 0);
    }
}
