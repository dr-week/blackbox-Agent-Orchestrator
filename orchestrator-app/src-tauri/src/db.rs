use rusqlite::{Connection, Result, params};

pub fn init_db() -> Result<Connection> {
    let conn = Connection::open("orchestrator.db")?;

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS stacks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            tech_stack TEXT NOT NULL,
            system_rules TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS prompt_templates (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            category TEXT NOT NULL,
            prompt_text TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS execution_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            goal TEXT NOT NULL,
            plan TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'COMPLETED',
            tokens_used INTEGER DEFAULT 0,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS file_snapshots (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            file_path TEXT NOT NULL UNIQUE,
            md5_hash TEXT NOT NULL,
            ast_summary TEXT NOT NULL DEFAULT '',
            last_checked_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS api_keys (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            key_name TEXT NOT NULL UNIQUE,
            key_value TEXT NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );
        ",
    )?;

    Ok(conn)
}

pub fn save_history(goal: &str, plan: &str, status: &str) -> Result<()> {
    let conn = Connection::open("orchestrator.db")?;
    conn.execute(
        "INSERT INTO execution_history (goal, plan, status) VALUES (?1, ?2, ?3)",
        [goal, plan, status],
    )?;
    Ok(())
}

// ── File Snapshot Operations ──────────────────────────────────────

/// Get the stored snapshot for a file path. Returns (md5_hash, ast_summary) if exists.
pub fn get_file_snapshot(conn: &Connection, file_path: &str) -> Result<Option<(String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT md5_hash, ast_summary FROM file_snapshots WHERE file_path = ?1"
    )?;
    let mut rows = stmt.query(params![file_path])?;
    match rows.next()? {
        Some(row) => {
            let hash: String = row.get(0)?;
            let summary: String = row.get(1)?;
            Ok(Some((hash, summary)))
        }
        None => Ok(None),
    }
}

/// Upsert a file snapshot (insert or update on conflict by file_path).
pub fn upsert_file_snapshot(
    conn: &Connection,
    file_path: &str,
    md5_hash: &str,
    ast_summary: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO file_snapshots (file_path, md5_hash, ast_summary, updated_at)
         VALUES (?1, ?2, ?3, CURRENT_TIMESTAMP)
         ON CONFLICT(file_path) DO UPDATE SET
            md5_hash = excluded.md5_hash,
            ast_summary = excluded.ast_summary,
            updated_at = CURRENT_TIMESTAMP,
            last_checked_at = CURRENT_TIMESTAMP",
        params![file_path, md5_hash, ast_summary],
    )?;
    Ok(())
}

/// Delete a file snapshot (e.g. when a file is removed).
pub fn delete_file_snapshot(conn: &Connection, file_path: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM file_snapshots WHERE file_path = ?1",
        params![file_path],
    )?;
    Ok(())
}

/// Get all tracked file paths in the snapshots table.
pub fn get_all_tracked_files(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT file_path FROM file_snapshots")?;
    let rows = stmt.query_map([], |row| row.get(0))?;
    let mut paths = Vec::new();
    for row in rows {
        paths.push(row?);
    }
    Ok(paths)
}

// ── API Key Persistence Operations ─────────────────────────────────

/// Save (upsert) an API key by name.
pub fn save_api_key(conn: &Connection, key_name: &str, key_value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO api_keys (key_name, key_value, updated_at)
         VALUES (?1, ?2, CURRENT_TIMESTAMP)
         ON CONFLICT(key_name) DO UPDATE SET
            key_value = excluded.key_value,
            updated_at = CURRENT_TIMESTAMP",
        params![key_name, key_value],
    )?;
    Ok(())
}

/// Retrieve an API key by name. Returns `None` if not found.
pub fn get_api_key(conn: &Connection, key_name: &str) -> Result<Option<String>> {
    let mut stmt = conn.prepare(
        "SELECT key_value FROM api_keys WHERE key_name = ?1"
    )?;
    let mut rows = stmt.query(params![key_name])?;
    match rows.next()? {
        Some(row) => {
            let key: String = row.get(0)?;
            Ok(Some(key))
        }
        None => Ok(None),
    }
}

/// Delete an API key by name.
pub fn delete_api_key(conn: &Connection, key_name: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM api_keys WHERE key_name = ?1",
        params![key_name],
    )?;
    Ok(())
}

/// Check if any API key exists in the database.
pub fn has_any_api_key(conn: &Connection) -> Result<bool> {
    let mut stmt = conn.prepare("SELECT COUNT(1) FROM api_keys")?;
    let count: i64 = stmt.query_row([], |row| row.get(0))?;
    Ok(count > 0)
}

