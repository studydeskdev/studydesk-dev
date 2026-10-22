//! Money is stored in cents so sums are exact. Amounts are euros.

use chrono::NaiveDate;
use rusqlite::{OptionalExtension, params};

use crate::db::{Db, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub budget_cents: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: Option<i64>,
    pub cents: i64,
    pub category_id: i64,
    pub note: String,
    pub day: NaiveDate,
}

/// One row of a month summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Total {
    pub name: String,
    pub spent_cents: i64,
    pub budget_cents: Option<i64>,
}

/// Reads "12", "12.5", "12,50" or "€12.50". Returns cents, and `None` for
/// anything else or a negative amount.
pub fn parse_amount(text: &str) -> Option<i64> {
    let cleaned: String = text.trim().trim_start_matches('€').trim().replace(',', ".");
    let (euros, cents) = match cleaned.split_once('.') {
        Some((euros, cents)) => (euros, cents),
        None => (cleaned.as_str(), ""),
    };
    if cents.len() > 2 || (euros.is_empty() && cents.is_empty()) {
        return None;
    }
    let euros: i64 = if euros.is_empty() {
        0
    } else {
        euros.parse().ok()?
    };
    let cents: i64 = match cents.len() {
        0 => 0,
        1 => cents.parse::<i64>().ok()? * 10,
        _ => cents.parse().ok()?,
    };
    if !cleaned.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    Some(euros * 100 + cents)
}

pub fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.abs();
    format!("{sign}€{}.{:02}", abs / 100, abs % 100)
}

pub fn list_categories(db: &Db) -> Result<Vec<Category>> {
    let mut stmt = db
        .conn()
        .prepare("SELECT id, name, budget_cents FROM categories ORDER BY name")?;
    let rows = stmt.query_map([], |row| {
        Ok(Category {
            id: row.get(0)?,
            name: row.get(1)?,
            budget_cents: row.get(2)?,
        })
    })?;
    rows.collect()
}

pub fn add_category(db: &Db, name: &str) -> Result<i64> {
    db.conn()
        .execute("INSERT INTO categories (name) VALUES (?1)", [name])?;
    Ok(db.conn().last_insert_rowid())
}

pub fn set_budget(db: &Db, category_id: i64, budget_cents: Option<i64>) -> Result<()> {
    db.conn().execute(
        "UPDATE categories SET budget_cents = ?1 WHERE id = ?2",
        params![budget_cents, category_id],
    )?;
    Ok(())
}

/// How many expenses a category holds, in every month.
pub fn entry_count(db: &Db, category_id: i64) -> Result<i64> {
    db.conn().query_row(
        "SELECT COUNT(*) FROM entries WHERE category_id = ?1",
        [category_id],
        |row| row.get(0),
    )
}

/// Removes a category and its entries.
pub fn delete_category(db: &Db, category_id: i64) -> Result<()> {
    db.conn()
        .execute("DELETE FROM categories WHERE id = ?1", [category_id])?;
    Ok(())
}

pub fn save_entry(db: &Db, entry: &mut Entry) -> Result<()> {
    let day = entry.day.format("%Y-%m-%d").to_string();
    match entry.id {
        Some(id) => {
            db.conn().execute(
                "UPDATE entries SET cents = ?1, category_id = ?2, note = ?3, day = ?4 WHERE id = ?5",
                params![entry.cents, entry.category_id, entry.note, day, id],
            )?;
        }
        None => {
            db.conn().execute(
                "INSERT INTO entries (cents, category_id, note, day) VALUES (?1, ?2, ?3, ?4)",
                params![entry.cents, entry.category_id, entry.note, day],
            )?;
            entry.id = Some(db.conn().last_insert_rowid());
        }
    }
    Ok(())
}

pub fn delete_entry(db: &Db, id: i64) -> Result<()> {
    db.conn()
        .execute("DELETE FROM entries WHERE id = ?1", [id])?;
    Ok(())
}

/// The entries dated in one month, newest first.
pub fn entries_in_month(db: &Db, year: i32, month: u32) -> Result<Vec<Entry>> {
    let prefix = format!("{year:04}-{month:02}");
    let mut stmt = db.conn().prepare(
        "SELECT id, cents, category_id, note, day FROM entries
         WHERE substr(day, 1, 7) = ?1 ORDER BY day DESC, id DESC",
    )?;
    let rows = stmt.query_map([prefix], |row| {
        let day: String = row.get(4)?;
        Ok(Entry {
            id: Some(row.get(0)?),
            cents: row.get(1)?,
            category_id: row.get(2)?,
            note: row.get(3)?,
            day: NaiveDate::parse_from_str(&day, "%Y-%m-%d").unwrap_or_default(),
        })
    })?;
    rows.collect()
}

/// What was spent per category in one month, next to its budget. Categories
/// with no spending still show, so a budget is never hidden.
pub fn month_totals(db: &Db, year: i32, month: u32) -> Result<Vec<Total>> {
    let prefix = format!("{year:04}-{month:02}");
    let mut stmt = db.conn().prepare(
        "SELECT c.name, COALESCE(SUM(e.cents), 0), c.budget_cents
         FROM categories c
         LEFT JOIN entries e ON e.category_id = c.id AND substr(e.day, 1, 7) = ?1
         GROUP BY c.id ORDER BY c.name",
    )?;
    let rows = stmt.query_map([prefix], |row| {
        Ok(Total {
            name: row.get(0)?,
            spent_cents: row.get(1)?,
            budget_cents: row.get(2)?,
        })
    })?;
    rows.collect()
}

/// The month's entries as CSV with a header row.
pub fn export_csv(db: &Db, year: i32, month: u32) -> Result<String> {
    let categories = list_categories(db)?;
    let name_of = |id: i64| {
        categories
            .iter()
            .find(|category| category.id == id)
            .map_or(String::new(), |category| category.name.clone())
    };
    let mut out = String::from("date,category,amount_eur,note\n");
    for entry in entries_in_month(db, year, month)? {
        let fields = [
            entry.day.format("%Y-%m-%d").to_string(),
            name_of(entry.category_id),
            format!("{:.2}", entry.cents as f64 / 100.0),
            entry.note,
        ];
        let line: Vec<String> = fields.iter().map(|field| csv_field(field)).collect();
        out.push_str(&line.join(","));
        out.push('\n');
    }
    Ok(out)
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub fn category_id_by_name(db: &Db, name: &str) -> Result<Option<i64>> {
    db.conn()
        .query_row("SELECT id FROM categories WHERE name = ?1", [name], |row| {
            row.get(0)
        })
        .optional()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_amount_forms() {
        assert_eq!(parse_amount("12"), Some(1200));
        assert_eq!(parse_amount("12.5"), Some(1250));
        assert_eq!(parse_amount("12,05"), Some(1205));
        assert_eq!(parse_amount("€3.99"), Some(399));
        assert_eq!(parse_amount(".50"), Some(50));
        assert_eq!(parse_amount(""), None);
        assert_eq!(parse_amount("abc"), None);
        assert_eq!(parse_amount("1.234"), None);
        assert_eq!(parse_amount("-4"), None);
    }

    #[test]
    fn formats_cents_as_euros() {
        assert_eq!(format_cents(1205), "€12.05");
        assert_eq!(format_cents(5), "€0.05");
        assert_eq!(format_cents(-250), "-€2.50");
    }

    #[test]
    fn month_totals_sum_only_that_month_and_keep_empty_categories() {
        let db = Db::in_memory().unwrap();
        let food = add_category(&db, "Food").unwrap();
        let fun = add_category(&db, "Fun").unwrap();
        set_budget(&db, food, Some(20000)).unwrap();

        let day = |d: &str| NaiveDate::parse_from_str(d, "%Y-%m-%d").unwrap();
        for (cents, category, date) in [
            (1000, food, "2026-10-03"),
            (550, food, "2026-10-20"),
            (9999, fun, "2026-09-30"),
        ] {
            save_entry(
                &db,
                &mut Entry {
                    id: None,
                    cents,
                    category_id: category,
                    note: String::new(),
                    day: day(date),
                },
            )
            .unwrap();
        }

        let totals = month_totals(&db, 2026, 10).unwrap();
        assert_eq!(
            totals,
            vec![
                Total {
                    name: "Food".into(),
                    spent_cents: 1550,
                    budget_cents: Some(20000)
                },
                Total {
                    name: "Fun".into(),
                    spent_cents: 0,
                    budget_cents: None
                },
            ]
        );
    }

    #[test]
    fn csv_quotes_fields_that_need_it() {
        let db = Db::in_memory().unwrap();
        let food = add_category(&db, "Food, drink").unwrap();
        save_entry(
            &db,
            &mut Entry {
                id: None,
                cents: 450,
                category_id: food,
                note: "pizza \"large\"".into(),
                day: NaiveDate::from_ymd_opt(2026, 10, 2).unwrap(),
            },
        )
        .unwrap();
        let csv = export_csv(&db, 2026, 10).unwrap();
        assert_eq!(
            csv,
            "date,category,amount_eur,note\n2026-10-02,\"Food, drink\",4.50,\"pizza \"\"large\"\"\"\n"
        );
    }

    #[test]
    fn deleting_a_category_removes_its_entries() {
        let db = Db::in_memory().unwrap();
        let food = add_category(&db, "Food").unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 10, 3).unwrap();
        for _ in 0..3 {
            let mut entry = Entry {
                id: None,
                cents: 100,
                category_id: food,
                note: String::new(),
                day,
            };
            save_entry(&db, &mut entry).unwrap();
        }
        assert_eq!(entry_count(&db, food).unwrap(), 3);
        delete_category(&db, food).unwrap();
        assert_eq!(entry_count(&db, food).unwrap(), 0);
    }
}
