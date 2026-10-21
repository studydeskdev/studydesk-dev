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
