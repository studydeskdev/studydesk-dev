use chrono::Local;
use rusqlite::params;

use crate::db::{Db, Result, format_datetime, parse_datetime};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub id: Option<i64>,
    pub title: String,
    pub body: String,
    pub updated_at: chrono::NaiveDateTime,
}

impl Note {
    pub fn new() -> Self {
        Self {
            id: None,
            title: String::from("Untitled"),
            body: String::new(),
            updated_at: Local::now().naive_local(),
        }
    }
}

impl Default for Note {
    fn default() -> Self {
        Self::new()
    }
}

/// Newest first.
pub fn list(db: &Db) -> Result<Vec<Note>> {
    let mut stmt = db
        .conn()
        .prepare("SELECT id, title, body, updated_at FROM notes ORDER BY updated_at DESC")?;
    let rows = stmt.query_map([], |row| {
        let updated: String = row.get(3)?;
        Ok(Note {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            body: row.get(2)?,
            updated_at: parse_datetime(&updated).unwrap_or_default(),
        })
    })?;
    rows.collect()
}

/// Inserts a new note or updates an existing one, stamping the time.
pub fn save(db: &Db, note: &mut Note) -> Result<()> {
    note.updated_at = Local::now().naive_local();
    let stamp = format_datetime(note.updated_at);
    match note.id {
        Some(id) => {
            db.conn().execute(
                "UPDATE notes SET title = ?1, body = ?2, updated_at = ?3 WHERE id = ?4",
                params![note.title, note.body, stamp, id],
            )?;
        }
        None => {
            db.conn().execute(
                "INSERT INTO notes (title, body, updated_at) VALUES (?1, ?2, ?3)",
                params![note.title, note.body, stamp],
            )?;
            note.id = Some(db.conn().last_insert_rowid());
        }
    }
    Ok(())
}

pub fn delete(db: &Db, id: i64) -> Result<()> {
    db.conn().execute("DELETE FROM notes WHERE id = ?1", [id])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_inserts_then_updates_and_lists_newest_first() {
        let db = Db::in_memory().unwrap();
        let mut first = Note::new();
        first.title = "First".into();
        save(&db, &mut first).unwrap();
        let mut second = Note::new();
        second.title = "Second".into();
        save(&db, &mut second).unwrap();
        assert!(first.id.is_some() && first.id != second.id);

        // Editing the first one moves it to the top.
        std::thread::sleep(std::time::Duration::from_millis(1100));
        first.body = "changed".into();
        save(&db, &mut first).unwrap();
        let titles: Vec<String> = list(&db).unwrap().into_iter().map(|n| n.title).collect();
        assert_eq!(titles, ["First", "Second"]);

        delete(&db, first.id.unwrap()).unwrap();
        assert_eq!(list(&db).unwrap().len(), 1);
    }
}
