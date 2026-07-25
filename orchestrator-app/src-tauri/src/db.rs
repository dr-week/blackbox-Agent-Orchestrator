use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

// ── Data Models ──────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Agent {
    pub id: String,
    pub display_name: String,
    pub role: String,
    pub model: String,
    pub status: String, // ACTIVE, BLOCKED, DISABLED
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentSession {
    pub id: String,
    pub agent_id: String,
    pub workspace_path: String,
    pub branch_name: String,
    pub started_at: String,
    pub heartbeat_at: String,
    pub expires_at: String,
    pub status: String, // ACTIVE, EXPIRED, CLOSED
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub goal: String,
    pub assigned_agent_id: String,
    pub status: String, // DRAFT, TRIAGE, READY, CLAIMED, IN_PROGRESS, BLOCKED, REVIEW, CHANGES_REQUESTED, DONE, CANCELLED
    pub complexity: u8,
    pub risk: u8,
    pub ambiguity: u8,
    pub blast_radius: u8,
    pub routing_score: u8,
    pub estimated_files: u8,
    pub cross_package: bool,
    pub database_change: bool,
    pub protocol_change: bool,
    pub security_sensitive: bool,
    pub protected_file_affected: bool,
    pub priority: String,
    pub created_at: String,
    pub updated_at: String,
}

pub fn init_db() -> Result<Connection> {
    let conn = Connection::open("orchestrator.db")?;

    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;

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

        CREATE TABLE IF NOT EXISTS agents (
            id TEXT PRIMARY KEY,
            display_name TEXT NOT NULL,
            role TEXT NOT NULL,
            model TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK (
                status IN ('ACTIVE', 'BLOCKED', 'DISABLED')
            ),
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS agent_sessions (
            id TEXT PRIMARY KEY,
            agent_id TEXT NOT NULL,
            workspace_path TEXT NOT NULL,
            branch_name TEXT NOT NULL DEFAULT 'master',
            started_at TEXT NOT NULL,
            heartbeat_at TEXT NOT NULL,
            expires_at TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK (
                status IN ('ACTIVE', 'EXPIRED', 'CLOSED')
            ),
            FOREIGN KEY (agent_id) REFERENCES agents(id)
        );

        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            goal TEXT NOT NULL,
            assigned_agent_id TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'DRAFT' CHECK (
                status IN ('DRAFT', 'TRIAGE', 'READY', 'CLAIMED', 'IN_PROGRESS', 'BLOCKED', 'REVIEW', 'CHANGES_REQUESTED', 'DONE', 'CANCELLED')
            ),
            complexity INTEGER NOT NULL DEFAULT 1 CHECK (complexity BETWEEN 1 AND 5),
            risk INTEGER NOT NULL DEFAULT 1 CHECK (risk BETWEEN 1 AND 5),
            ambiguity INTEGER NOT NULL DEFAULT 1 CHECK (ambiguity BETWEEN 1 AND 5),
            blast_radius INTEGER NOT NULL DEFAULT 1 CHECK (blast_radius BETWEEN 1 AND 5),
            routing_score INTEGER NOT NULL DEFAULT 4,
            estimated_files INTEGER NOT NULL DEFAULT 1,
            cross_package INTEGER NOT NULL DEFAULT 0,
            database_change INTEGER NOT NULL DEFAULT 0,
            protocol_change INTEGER NOT NULL DEFAULT 0,
            security_sensitive INTEGER NOT NULL DEFAULT 0,
            protected_file_affected INTEGER NOT NULL DEFAULT 0,
            priority TEXT NOT NULL DEFAULT 'Medium' CHECK (
                priority IN ('High', 'Medium', 'Low')
            ),
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (assigned_agent_id) REFERENCES agents(id)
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
    let mut stmt =
        conn.prepare("SELECT md5_hash, ast_summary FROM file_snapshots WHERE file_path = ?1")?;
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
    let mut stmt = conn.prepare("SELECT key_value FROM api_keys WHERE key_name = ?1")?;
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

// ── Agent Operations ─────────────────────────────────────────────

/// Register a new agent in the database.
pub fn register_agent(conn: &Connection, agent: &Agent) -> Result<()> {
    conn.execute(
        "INSERT INTO agents (id, display_name, role, model, status, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            agent.id,
            agent.display_name,
            agent.role,
            agent.model,
            agent.status,
            agent.created_at,
        ],
    )?;
    Ok(())
}

/// Get an agent by ID.
pub fn get_agent(conn: &Connection, agent_id: &str) -> Result<Option<Agent>> {
    let mut stmt = conn.prepare(
        "SELECT id, display_name, role, model, status, created_at FROM agents WHERE id = ?1",
    )?;
    let mut rows = stmt.query(params![agent_id])?;
    match rows.next()? {
        Some(row) => Ok(Some(Agent {
            id: row.get(0)?,
            display_name: row.get(1)?,
            role: row.get(2)?,
            model: row.get(3)?,
            status: row.get(4)?,
            created_at: row.get(5)?,
        })),
        None => Ok(None),
    }
}

/// Update agent status (ACTIVE, BLOCKED, DISABLED).
pub fn update_agent_status(conn: &Connection, agent_id: &str, status: &str) -> Result<()> {
    conn.execute(
        "UPDATE agents SET status = ?1 WHERE id = ?2",
        params![status, agent_id],
    )?;
    Ok(())
}

/// List all registered agents.
pub fn list_agents(conn: &Connection) -> Result<Vec<Agent>> {
    let mut stmt = conn.prepare(
        "SELECT id, display_name, role, model, status, created_at FROM agents ORDER BY created_at DESC"
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Agent {
            id: row.get(0)?,
            display_name: row.get(1)?,
            role: row.get(2)?,
            model: row.get(3)?,
            status: row.get(4)?,
            created_at: row.get(5)?,
        })
    })?;
    let mut agents = Vec::new();
    for row in rows {
        agents.push(row?);
    }
    Ok(agents)
}

// ── Session Operations ───────────────────────────────────────────

/// Create a new agent session.
pub fn create_session(conn: &Connection, session: &AgentSession) -> Result<()> {
    conn.execute(
        "INSERT INTO agent_sessions (id, agent_id, workspace_path, branch_name, started_at, heartbeat_at, expires_at, status)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            session.id,
            session.agent_id,
            session.workspace_path,
            session.branch_name,
            session.started_at,
            session.heartbeat_at,
            session.expires_at,
            session.status,
        ],
    )?;
    Ok(())
}

/// Get the active session for an agent in a given workspace.
pub fn get_active_session(
    conn: &Connection,
    agent_id: &str,
    workspace_path: &str,
) -> Result<Option<AgentSession>> {
    let mut stmt = conn.prepare(
        "SELECT id, agent_id, workspace_path, branch_name, started_at, heartbeat_at, expires_at, status
         FROM agent_sessions
         WHERE agent_id = ?1 AND workspace_path = ?2 AND status = 'ACTIVE'
         ORDER BY started_at DESC
         LIMIT 1"
    )?;
    let mut rows = stmt.query(params![agent_id, workspace_path])?;
    match rows.next()? {
        Some(row) => Ok(Some(AgentSession {
            id: row.get(0)?,
            agent_id: row.get(1)?,
            workspace_path: row.get(2)?,
            branch_name: row.get(3)?,
            started_at: row.get(4)?,
            heartbeat_at: row.get(5)?,
            expires_at: row.get(6)?,
            status: row.get(7)?,
        })),
        None => Ok(None),
    }
}

/// Expire a session (set status to EXPIRED).
pub fn expire_session(conn: &Connection, session_id: &str) -> Result<()> {
    conn.execute(
        "UPDATE agent_sessions SET status = 'EXPIRED' WHERE id = ?1",
        params![session_id],
    )?;
    Ok(())
}

/// Close a session (set status to CLOSED).
pub fn close_session(conn: &Connection, session_id: &str) -> Result<()> {
    conn.execute(
        "UPDATE agent_sessions SET status = 'CLOSED' WHERE id = ?1",
        params![session_id],
    )?;
    Ok(())
}

/// Heartbeat update for a session.
pub fn heartbeat_session(conn: &Connection, session_id: &str) -> Result<()> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let now_str = now.to_string();
    conn.execute(
        "UPDATE agent_sessions SET heartbeat_at = ?1 WHERE id = ?2",
        params![now_str, session_id],
    )?;
    Ok(())
}

// ── Task Operations ──────────────────────────────────────────────

/// Create a new task record.
pub fn create_task(conn: &Connection, task: &Task) -> Result<()> {
    conn.execute(
        "INSERT INTO tasks (id, title, goal, assigned_agent_id, status, complexity, risk, ambiguity, blast_radius, routing_score, estimated_files, cross_package, database_change, protocol_change, security_sensitive, protected_file_affected, priority, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
        params![
            task.id,
            task.title,
            task.goal,
            task.assigned_agent_id,
            task.status,
            task.complexity,
            task.risk,
            task.ambiguity,
            task.blast_radius,
            task.routing_score,
            task.estimated_files,
            task.cross_package as u8,
            task.database_change as u8,
            task.protocol_change as u8,
            task.security_sensitive as u8,
            task.protected_file_affected as u8,
            task.priority,
            task.created_at,
            task.updated_at,
        ],
    )?;
    Ok(())
}

/// Get a task by ID.
pub fn get_task(conn: &Connection, task_id: &str) -> Result<Option<Task>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, goal, assigned_agent_id, status, complexity, risk, ambiguity, blast_radius, routing_score, estimated_files, cross_package, database_change, protocol_change, security_sensitive, protected_file_affected, priority, created_at, updated_at
         FROM tasks WHERE id = ?1"
    )?;
    let mut rows = stmt.query(params![task_id])?;
    match rows.next()? {
        Some(row) => Ok(Some(map_row_to_task(&row))),
        None => Ok(None),
    }
}

/// Get tasks by status for a specific agent.
pub fn get_tasks_by_agent_and_status(
    conn: &Connection,
    agent_id: &str,
    status: &str,
) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, goal, assigned_agent_id, status, complexity, risk, ambiguity, blast_radius, routing_score, estimated_files, cross_package, database_change, protocol_change, security_sensitive, protected_file_affected, priority, created_at, updated_at
         FROM tasks WHERE assigned_agent_id = ?1 AND status = ?2
         ORDER BY created_at DESC"
    )?;
    let rows = stmt.query_map(params![agent_id, status], |row| Ok(map_row_to_task(&row)))?;
    let mut tasks = Vec::new();
    for row in rows {
        tasks.push(row?);
    }
    Ok(tasks)
}

/// Get all READY tasks for an agent (eligible to claim).
pub fn get_ready_tasks_for_agent(conn: &Connection, agent_id: &str) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, goal, assigned_agent_id, status, complexity, risk, ambiguity, blast_radius, routing_score, estimated_files, cross_package, database_change, protocol_change, security_sensitive, protected_file_affected, priority, created_at, updated_at
         FROM tasks WHERE assigned_agent_id = ?1 AND status = 'READY'
         ORDER BY
            CASE priority
                WHEN 'High' THEN 1
                WHEN 'Medium' THEN 2
                WHEN 'Low' THEN 3
            END,
            created_at ASC"
    )?;
    let rows = stmt.query_map(params![agent_id], |row| Ok(map_row_to_task(&row)))?;
    let mut tasks = Vec::new();
    for row in rows {
        tasks.push(row?);
    }
    Ok(tasks)
}

/// Claim a task (atomic: status must be READY, set to CLAIMED).
pub fn claim_task(conn: &Connection, task_id: &str, agent_id: &str) -> Result<bool> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let now_str = now.to_string();

    let affected = conn.execute(
        "UPDATE tasks SET status = 'CLAIMED', updated_at = ?1
         WHERE id = ?2 AND status = 'READY' AND assigned_agent_id = ?3",
        params![now_str, task_id, agent_id],
    )?;
    Ok(affected > 0)
}

/// Update task status.
pub fn update_task_status(conn: &Connection, task_id: &str, status: &str) -> Result<()> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let now_str = now.to_string();
    conn.execute(
        "UPDATE tasks SET status = ?1, updated_at = ?2 WHERE id = ?3",
        params![status, now_str, task_id],
    )?;
    Ok(())
}

/// Helper to convert a SQL row to a Task struct.
fn map_row_to_task(row: &rusqlite::Row) -> Task {
    Task {
        id: row.get_unwrap(0),
        title: row.get_unwrap(1),
        goal: row.get_unwrap(2),
        assigned_agent_id: row.get_unwrap(3),
        status: row.get_unwrap(4),
        complexity: row.get_unwrap(5),
        risk: row.get_unwrap(6),
        ambiguity: row.get_unwrap(7),
        blast_radius: row.get_unwrap(8),
        routing_score: row.get_unwrap(9),
        estimated_files: row.get_unwrap(10),
        cross_package: row.get_unwrap::<_, u8>(11) != 0,
        database_change: row.get_unwrap::<_, u8>(12) != 0,
        protocol_change: row.get_unwrap::<_, u8>(13) != 0,
        security_sensitive: row.get_unwrap::<_, u8>(14) != 0,
        protected_file_affected: row.get_unwrap::<_, u8>(15) != 0,
        priority: row.get_unwrap(16),
        created_at: row.get_unwrap(17),
        updated_at: row.get_unwrap(18),
    }
}
