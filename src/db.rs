use crate::models::{AppTheme, BragEntry};
use chrono::{DateTime, Local};
use rusqlite::{Connection, Result, params};
use std::path::PathBuf;

pub fn get_db_path() -> PathBuf {
    PathBuf::from("brag_doc.db")
}

pub fn init_db() -> Result<Connection> {
    let path = get_db_path();
    let conn = Connection::open(path)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS entries (
            id INTEGER PRIMARY KEY,
            timestamp TEXT NOT NULL,
            content TEXT NOT NULL,
            importance TEXT NOT NULL,
            tags TEXT NOT NULL
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )",
        [],
    )?;

    Ok(conn)
}

pub fn save_entry(conn: &Connection, entry: &BragEntry) -> Result<()> {
    conn.execute(
        "INSERT INTO entries (timestamp, content, importance, tags) VALUES (?1, ?2, ?3, ?4)",
        params![
            entry.timestamp.to_rfc3339(),
            entry.content,
            entry.importance,
            entry.tags.join(",")
        ],
    )?;
    Ok(())
}

pub fn update_entry(conn: &Connection, entry: &BragEntry) -> Result<()> {
    conn.execute(
        "UPDATE entries SET content = ?1, importance = ?2, tags = ?3, timestamp = ?4 WHERE id = ?5",
        params![
            entry.content,
            entry.importance,
            entry.tags.join(","),
            entry.timestamp.to_rfc3339(),
            entry.id as i64
        ],
    )?;
    Ok(())
}

pub fn delete_entry(conn: &Connection, id: usize) -> Result<()> {
    conn.execute("DELETE FROM entries WHERE id = ?1", params![id as i64])?;
    Ok(())
}

pub fn save_theme(conn: &Connection, theme: AppTheme) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('theme', ?1)",
        params![theme.as_str()],
    )?;
    Ok(())
}

pub fn load_theme(conn: &Connection) -> Result<AppTheme> {
    let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = 'theme'")?;
    let mut rows = stmt.query([])?;
    if let Some(row) = rows.next()? {
        let theme_str: String = row.get(0)?;
        Ok(AppTheme::from_str(&theme_str))
    } else {
        Ok(AppTheme::Default)
    }
}

pub fn load_entries(conn: &Connection) -> Result<Vec<BragEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, timestamp, content, importance, tags FROM entries ORDER BY timestamp DESC",
    )?;
    let entries = stmt.query_map([], |row| {
        let ts_str: String = row.get(1)?;
        let timestamp = DateTime::parse_from_rfc3339(&ts_str)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(|_| Local::now());

        let tags_str: String = row.get(4)?;
        let tags = if tags_str.is_empty() {
            vec![]
        } else {
            tags_str.split(',').map(|s| s.to_string()).collect()
        };

        Ok(BragEntry {
            id: row.get::<_, i64>(0)? as usize,
            timestamp,
            content: row.get(2)?,
            importance: row.get(3)?,
            tags,
        })
    })?;

    let mut result = Vec::new();
    for entry in entries {
        result.push(entry?);
    }
    Ok(result)
}
