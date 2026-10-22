//! Copies of the database in a backups folder: one made automatically each
//! day (the last [`DAILY_KEPT`] are kept) and any made by hand, which stay
//! until deleted. Restoring one copies it back into the open database.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{NaiveDate, NaiveDateTime};

use crate::db::Db;

/// Daily backups kept; older ones are deleted.
pub const DAILY_KEPT: usize = 7;

const DAILY_PREFIX: &str = "daily-";
const MANUAL_PREFIX: &str = "manual-";
const EXTENSION: &str = ".sqlite";

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Db(rusqlite::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(error) => error.fmt(f),
            Error::Db(error) => error.fmt(f),
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Error::Db(error)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    pub path: PathBuf,
    /// When it was made, from its name.
    pub made: NaiveDateTime,
    /// Made automatically, rather than by hand.
    pub daily: bool,
}

fn daily_name(day: NaiveDate) -> String {
    format!("{DAILY_PREFIX}{}{EXTENSION}", day.format("%Y-%m-%d"))
}

fn manual_name(now: NaiveDateTime) -> String {
    format!(
        "{MANUAL_PREFIX}{}{EXTENSION}",
        now.format("%Y-%m-%d-%H%M%S")
    )
}

/// When a backup was made and whether it is a daily one, from its file name.
fn parse(name: &str) -> Option<(NaiveDateTime, bool)> {
    let stem = name.strip_suffix(EXTENSION)?;
    if let Some(day) = stem.strip_prefix(DAILY_PREFIX) {
        let day = NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()?;
        return Some((day.and_hms_opt(0, 0, 0)?, true));
    }
    let stamp = stem.strip_prefix(MANUAL_PREFIX)?;
    let made = NaiveDateTime::parse_from_str(stamp, "%Y-%m-%d-%H%M%S").ok()?;
    Some((made, false))
}

/// Writes a compact copy of the database to `path`, which must not exist.
pub fn backup_to(db: &Db, path: &Path) -> Result<()> {
    db.conn()
        .execute("VACUUM INTO ?1", [path.to_string_lossy()])?;
    Ok(())
}

/// Makes a backup by hand in `dir` and returns where.
pub fn back_up_now(db: &Db, dir: &Path, now: NaiveDateTime) -> Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = dir.join(manual_name(now));
    backup_to(db, &path)?;
    Ok(path)
}

/// Makes today's daily backup in `dir` unless there is one, then deletes
/// daily backups past the newest [`DAILY_KEPT`]. Returns the new backup.
pub fn daily(db: &Db, dir: &Path, today: NaiveDate) -> Result<Option<PathBuf>> {
    let path = dir.join(daily_name(today));
    if path.exists() {
        return Ok(None);
    }
    fs::create_dir_all(dir)?;
    backup_to(db, &path)?;
    for old in list(dir)
        .into_iter()
        .filter(|backup| backup.daily)
        .skip(DAILY_KEPT)
    {
        fs::remove_file(old.path)?;
    }
    Ok(Some(path))
}

/// The backups in `dir`, newest first. A missing folder has none.
pub fn list(dir: &Path) -> Vec<Backup> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<Backup> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let (made, daily) = parse(&entry.file_name().to_string_lossy())?;
            Some(Backup {
                path: entry.path(),
                made,
                daily,
            })
        })
        .collect();
    found.sort_by_key(|backup| std::cmp::Reverse(backup.made));
    found
}

/// Replaces everything in the open database with the backup at `path`,
/// and brings it up to the current version.
pub fn restore(db: &mut Db, path: &Path) -> Result<()> {
    db.restore_from(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::{self, Note};

    /// A fresh folder in the system's temp folder, removed when dropped.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let unique = format!(
                "studydesk-test-{name}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            );
            let path = std::env::temp_dir().join(unique);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn note(db: &Db, title: &str) {
        let mut note = Note::new();
        note.title = title.into();
        notes::save(db, &mut note).unwrap();
    }

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn restore_brings_back_what_was_backed_up() {
        let dir = TempDir::new("restore");
        let mut db = Db::in_memory().unwrap();
        note(&db, "Kept");
        let now = day("2026-10-22").and_hms_opt(14, 30, 5).unwrap();
        let path = back_up_now(&db, &dir.0, now).unwrap();
        assert!(path.ends_with("manual-2026-10-22-143005.sqlite"));

        note(&db, "Added later");
        assert_eq!(notes::list(&db).unwrap().len(), 2);
        restore(&mut db, &path).unwrap();
        let titles: Vec<String> = notes::list(&db)
            .unwrap()
            .into_iter()
            .map(|n| n.title)
            .collect();
        assert_eq!(titles, ["Kept"]);
    }

    #[test]
    fn one_daily_backup_a_day_and_only_the_last_week_kept() {
        let dir = TempDir::new("daily");
        let db = Db::in_memory().unwrap();
        let first = day("2026-10-01");
        for offset in 0..10 {
            let made = daily(&db, &dir.0, first + chrono::Duration::days(offset)).unwrap();
            assert!(made.is_some());
        }
        assert!(
            daily(&db, &dir.0, first + chrono::Duration::days(9))
                .unwrap()
                .is_none()
        );
        back_up_now(&db, &dir.0, first.and_hms_opt(12, 0, 0).unwrap()).unwrap();

        let backups = list(&dir.0);
        let dailies: Vec<_> = backups.iter().filter(|backup| backup.daily).collect();
        assert_eq!(dailies.len(), DAILY_KEPT);
        assert_eq!(dailies[0].made.date(), day("2026-10-10"), "newest first");
        assert_eq!(
            backups.iter().filter(|backup| !backup.daily).count(),
            1,
            "manual ones stay"
        );
    }

    #[test]
    fn unknown_files_are_not_backups() {
        assert!(parse("notes.txt").is_none());
        assert!(parse("daily-yesterday.sqlite").is_none());
        assert_eq!(
            parse("daily-2026-10-22.sqlite").map(|(_, daily)| daily),
            Some(true)
        );
    }
}
