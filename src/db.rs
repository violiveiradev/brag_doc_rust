use crate::models::{AiProvider, AiSettings, AppTheme, BragEntry, BragStore};
use chrono::{DateTime, Local};
use rusqlite::{Connection, Result, params};
use std::path::PathBuf;

pub fn get_db_path() -> PathBuf {
    PathBuf::from("brag_doc.db")
}

pub fn init_db() -> Result<Connection> {
    let path = get_db_path();
    let conn = Connection::open(path)?;

    // Check if we need migration
    let needs_migration = {
        let mut stmt = conn.prepare("PRAGMA table_info(entries)")?;
        let columns: Vec<String> = stmt.query_map([], |row| row.get(1))?
            .collect::<Result<Vec<String>>>()?;
        
        // Check for ai_summary column
        if !columns.contains(&"ai_summary".to_string()) {
            conn.execute("ALTER TABLE entries ADD COLUMN ai_summary TEXT NOT NULL DEFAULT ''", [])?;
        }

        // Migration from conquest_activity (v1) to accomplishment (v2)
        !columns.is_empty() && !columns.contains(&"accomplishment".to_string())
    };

    if needs_migration {
        // Backup old table
        conn.execute("ALTER TABLE entries RENAME TO entries_old", [])?;
        
        // Create new table
        conn.execute(
            "CREATE TABLE entries (
                id INTEGER PRIMARY KEY,
                timestamp TEXT NOT NULL,
                category TEXT NOT NULL,
                accomplishment TEXT NOT NULL,
                action TEXT NOT NULL,
                impact TEXT NOT NULL,
                evidence TEXT NOT NULL,
                skills TEXT NOT NULL
            )",
            [],
        )?;

        // Migrate data - checking if it was the previous conquest_activity schema or original content schema
        let mut stmt = conn.prepare("PRAGMA table_info(entries_old)")?;
        let old_columns: Vec<String> = stmt.query_map([], |row| row.get(1))?
            .collect::<Result<Vec<String>>>()?;

        if old_columns.contains(&"conquest_activity".to_string()) {
            conn.execute(
                "INSERT INTO entries (id, timestamp, category, accomplishment, action, impact, evidence, skills)
                 SELECT id, timestamp, category, conquest_activity, action_taken, result_impact, metrics_data, skills_demonstrated FROM entries_old",
                [],
            )?;
        } else {
            // Fallback for original schema if someone hasn't run the previous migration
            conn.execute(
                "INSERT INTO entries (id, timestamp, category, accomplishment, action, impact, evidence, skills)
                 SELECT id, timestamp, '', content, '', '', importance, tags FROM entries_old",
                [],
            )?;
        }

        // Clean up
        conn.execute("DROP TABLE entries_old", [])?;
    } else {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS entries (
                id INTEGER PRIMARY KEY,
                timestamp TEXT NOT NULL,
                category TEXT NOT NULL,
                accomplishment TEXT NOT NULL,
                action TEXT NOT NULL,
                impact TEXT NOT NULL,
                impact TEXT NOT NULL,
                evidence TEXT NOT NULL,
                ai_summary TEXT NOT NULL DEFAULT '',
                skills TEXT NOT NULL
            )",
            [],
        )?;
    }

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
        "INSERT INTO entries (timestamp, category, accomplishment, action, impact, evidence, ai_summary, skills) 
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            entry.timestamp.to_rfc3339(),
            entry.category,
            entry.accomplishment,
            entry.action,
            entry.impact,
            entry.evidence,
            entry.ai_summary,
            entry.skills.join(",")
        ],
    )?;
    Ok(())
}

pub fn update_entry(conn: &Connection, entry: &BragEntry) -> Result<()> {
    conn.execute(
        "UPDATE entries SET timestamp = ?1, category = ?2, accomplishment = ?3, action = ?4, impact = ?5, evidence = ?6, ai_summary = ?7, skills = ?8 WHERE id = ?9",
        params![
            entry.timestamp.to_rfc3339(),
            entry.category,
            entry.accomplishment,
            entry.action,
            entry.impact,
            entry.evidence,
            entry.ai_summary,
            entry.skills.join(","),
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

pub fn save_ai_settings(conn: &Connection, settings: &AiSettings) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('ai_provider', ?1)",
        params![settings.provider.as_str()],
    )?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('deepseek_api_key', ?1)",
        params![settings.deepseek_api_key],
    )?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('ollama_url', ?1)",
        params![settings.ollama_url],
    )?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('ollama_model', ?1)",
        params![settings.ollama_model],
    )?;
    Ok(())
}

pub fn load_ai_settings(conn: &Connection) -> Result<AiSettings> {
    let mut settings = AiSettings::default();

    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;

    for row in rows {
        let (key, value) = row?;
        match key.as_str() {
            "ai_provider" => settings.provider = AiProvider::from_str(&value),
            "deepseek_api_key" => settings.deepseek_api_key = value,
            "ollama_url" => settings.ollama_url = value,
            "ollama_model" => settings.ollama_model = value,
            _ => {}
        }
    }

    Ok(settings)
}

pub fn load_entries(conn: &Connection) -> Result<Vec<BragEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, timestamp, category, accomplishment, action, impact, evidence, ai_summary, skills 
         FROM entries ORDER BY timestamp DESC",
    )?;
    let entries = stmt.query_map([], |row| {
        let ts_str: String = row.get(1)?;
        let timestamp = DateTime::parse_from_rfc3339(&ts_str)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(|_| Local::now());

        let skills_str: String = row.get(8)?;
        let skills = if skills_str.is_empty() {
            vec![]
        } else {
            skills_str.split(',').map(|s| s.to_string()).collect()
        };

        Ok(BragEntry {
            id: row.get::<_, i64>(0)? as usize,
            timestamp,
            category: row.get(2)?,
            accomplishment: row.get(3)?,
            action: row.get(4)?,
            impact: row.get(5)?,
            evidence: row.get(6)?,
            ai_summary: row.get(7)?,
            skills,
        })
    })?;

    let mut result = Vec::new();
    for entry in entries {
        result.push(entry?);
    }
    Ok(result)
}
pub fn export_entries_to_json(conn: &Connection, path: &str) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let entries = load_entries(conn)?;
    let store = BragStore { entries };
    let json = serde_json::to_string_pretty(&store)?;
    std::fs::write(path, json)?;
    Ok(())
}

pub fn import_entries_from_json(conn: &Connection, path: &str) -> std::result::Result<usize, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    let store: BragStore = serde_json::from_str(&content)?;
    let mut count = 0;
    for entry in store.entries {
        save_entry(conn, &entry)?;
        count += 1;
    }
    Ok(count)
}
