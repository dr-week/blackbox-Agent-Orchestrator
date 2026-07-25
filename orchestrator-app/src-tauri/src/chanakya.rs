use crate::db;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::State;

/// The local agent profile stored in .blackbox/state/agent-profile.json
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentProfile {
    pub agent_id: String,
    pub display_name: String,
    pub role: String,
    pub model: String,
    pub workspace: String,
}

/// The local session state stored in .blackbox/state/session.json
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SessionState {
    pub session_id: String,
    pub agent_id: String,
    pub workspace: String,
    pub started_at: String,
    pub expires_at: String,
    pub status: String,
}

/// Generate a UUID-like session ID (simple timestamp-based).
fn generate_session_id() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("ses-{:x}", now)
}

/// Get the path to the agent profile JSON file.
fn profile_path() -> PathBuf {
    let mut path = PathBuf::from(".blackbox/state/agent-profile.json");
    if !path.exists() {
        // Try from project root with absolute cwd
        if let Ok(cwd) = std::env::current_dir() {
            path = cwd.join(".blackbox/state/agent-profile.json");
        }
    }
    path
}

/// Get the path to the session JSON file.
fn session_path() -> PathBuf {
    let mut path = PathBuf::from(".blackbox/state/session.json");
    if !path.exists() {
        if let Ok(cwd) = std::env::current_dir() {
            path = cwd.join(".blackbox/state/session.json");
        }
    }
    path
}

/// Read the local agent profile from disk.
pub fn read_profile() -> Result<AgentProfile, String> {
    let path = profile_path();
    let content = fs::read_to_string(&path).map_err(|e| {
        format!(
            "HALT: AGENT IDENTITY NOT CONFIGURED\nFailed to read profile at {:?}: {}",
            path, e
        )
    })?;
    let profile: AgentProfile = serde_json::from_str(&content)
        .map_err(|e| format!("HALT: CORRUPTED PROFILE\nFailed to parse profile: {}", e))?;
    Ok(profile)
}

/// Write the local agent profile to disk.
pub fn write_profile(profile: &AgentProfile) -> Result<(), String> {
    let path = profile_path();
    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create state directory: {}", e))?;
    }
    let content = serde_json::to_string_pretty(profile)
        .map_err(|e| format!("Failed to serialize profile: {}", e))?;
    fs::write(&path, content).map_err(|e| format!("Failed to write profile: {}", e))?;
    Ok(())
}

/// Read the local session state from disk.
pub fn read_session_state() -> Result<Option<SessionState>, String> {
    let path = session_path();
    if !path.exists() {
        return Ok(None);
    }
    let content =
        fs::read_to_string(&path).map_err(|e| format!("Failed to read session: {}", e))?;
    let session: SessionState =
        serde_json::from_str(&content).map_err(|e| format!("Failed to parse session: {}", e))?;
    Ok(Some(session))
}

/// Write the local session state to disk.
pub fn write_session_state(session: &SessionState) -> Result<(), String> {
    let path = session_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create state directory: {}", e))?;
    }
    let content = serde_json::to_string_pretty(session)
        .map_err(|e| format!("Failed to serialize session: {}", e))?;
    fs::write(&path, content).map_err(|e| format!("Failed to write session: {}", e))?;
    Ok(())
}

/// Clear the local session state (logout).
pub fn clear_session() -> Result<(), String> {
    let path = session_path();
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("Failed to remove session: {}", e))?;
    }
    Ok(())
}

// ── Chanakya Commands ───────────────────────────────────────────

/// `chanakya whoami` — Display current identity.
/// Reads local profile, validates against DB + session, prints status.
#[tauri::command]
pub fn chanakya_whoami(db_state: State<'_, crate::DbState>) -> Result<String, String> {
    // Step 1: Read local profile
    let profile = match read_profile() {
        Ok(p) => p,
        Err(e) => return Ok(format!("HALT: AGENT IDENTITY NOT CONFIGURED\n{}", e)),
    };

    // Step 2: Validate agent exists in DB
    let conn = db_state
        .conn
        .lock()
        .map_err(|e| format!("DB lock error: {}", e))?;

    let db_agent =
        db::get_agent(&conn, &profile.agent_id).map_err(|e| format!("Database error: {}", e))?;

    let agent_info = match db_agent {
        Some(agent) => {
            if agent.status != "ACTIVE" {
                return Ok(format!(
                    "HALT: CONTRIBUTOR NOT ACTIVE\nAgent '{}' is '{}'. Contact coordinator.",
                    agent.id, agent.status
                ));
            }
            agent
        }
        None => return Ok(format!(
            "HALT: UNKNOWN CONTRIBUTOR\nNo agent registered with ID '{}' in the coordination database.",
            profile.agent_id
        )),
    };

    // Step 3: Check session status
    let workspace = std::env::current_dir()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let active_session = db::get_active_session(&conn, &profile.agent_id, &workspace)
        .map_err(|e| format!("Database error: {}", e))?;

    let status = match active_session {
        Some(session) => {
            // Check if session is expired
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let expires: u64 = session.expires_at.parse().unwrap_or(0);
            if now > expires {
                "SESSION_EXPIRED"
            } else {
                "VERIFIED"
            }
        }
        None => "NO_ACTIVE_SESSION",
    };

    // Pretty-print the result
    Ok(format!(
        "Agent ID: {}\nDisplay name: {}\nRole: {}\nModel: {}\nWorkspace: {}\nStatus: {}",
        agent_info.id,
        agent_info.display_name,
        agent_info.role,
        agent_info.model,
        profile.workspace,
        status,
    ))
}

/// `chanakya agent login <agent_id>` — Authenticate as an agent.
/// Validates agent exists and is ACTIVE, then creates session.
#[tauri::command]
pub fn chanakya_agent_login(
    db_state: State<'_, crate::DbState>,
    agent_id: String,
) -> Result<String, String> {
    let conn = db_state
        .conn
        .lock()
        .map_err(|e| format!("DB lock error: {}", e))?;

    // Step 1: Verify agent exists and is ACTIVE
    let agent =
        match db::get_agent(&conn, &agent_id).map_err(|e| format!("Database error: {}", e))? {
            Some(a) => a,
            None => {
                return Ok(format!(
                    "HALT: UNKNOWN CONTRIBUTOR\nNo agent registered with ID '{}'.",
                    agent_id
                ))
            }
        };

    if agent.status != "ACTIVE" {
        return Ok(format!(
            "HALT: CONTRIBUTOR NOT ACTIVE\nAgent '{}' is '{}'. Contact coordinator.",
            agent.id, agent.status
        ));
    }

    // Step 2: Create local profile
    let workspace = std::env::current_dir()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let profile = AgentProfile {
        agent_id: agent.id.clone(),
        display_name: agent.display_name.clone(),
        role: agent.role.clone(),
        model: agent.model.clone(),
        workspace: workspace.clone(),
    };

    write_profile(&profile)?;

    // Step 3: Create session in DB
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let now_str = now.to_string();
    let session_id = generate_session_id();
    let expires_at = now + 3600; // 1 hour session
    let expires_str = expires_at.to_string();

    // Close any existing active sessions for this agent in this workspace
    if let Ok(Some(existing)) = db::get_active_session(&conn, &agent_id, &workspace) {
        let _ = db::close_session(&conn, &existing.id);
    }

    let session = db::AgentSession {
        id: session_id.clone(),
        agent_id: agent_id.clone(),
        workspace_path: workspace.clone(),
        branch_name: "master".to_string(),
        started_at: now_str.clone(),
        heartbeat_at: now_str.clone(),
        expires_at: expires_str,
        status: "ACTIVE".to_string(),
    };

    db::create_session(&conn, &session).map_err(|e| format!("Failed to create session: {}", e))?;

    // Step 4: Write session state locally
    let session_state = SessionState {
        session_id: session_id.clone(),
        agent_id: agent_id.clone(),
        workspace: workspace.clone(),
        started_at: now_str,
        expires_at: expires_at.to_string(),
        status: "ACTIVE".to_string(),
    };

    write_session_state(&session_state)?;

    Ok(format!(
        "LOGIN SUCCESSFUL\nAgent: {} ({})\nRole: {}\nModel: {}\nSession: {}\nWorkspace: {}\nSession expires: {}",
        agent.display_name, agent.id, agent.role, agent.model, session_id, workspace, expires_at
    ))
}

/// `chanakya agent register <agent_id> --display-name <name> --role <role> --model <model>`
/// Register a new contributor in the database.
#[tauri::command]
pub fn chanakya_agent_register(
    db_state: State<'_, crate::DbState>,
    agent_id: String,
    display_name: String,
    role: String,
    model: String,
) -> Result<String, String> {
    let conn = db_state
        .conn
        .lock()
        .map_err(|e| format!("DB lock error: {}", e))?;

    // Check if agent already exists
    if let Some(existing) =
        db::get_agent(&conn, &agent_id).map_err(|e| format!("Database error: {}", e))?
    {
        return Ok(format!(
            "HALT: AGENT ALREADY EXISTS\nAgent '{}' ({}) is already registered as '{}'.",
            existing.id, existing.display_name, existing.role
        ));
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let now_str = now.to_string();

    let agent = db::Agent {
        id: agent_id.clone(),
        display_name,
        role,
        model,
        status: "ACTIVE".to_string(),
        created_at: now_str,
    };

    db::register_agent(&conn, &agent).map_err(|e| format!("Failed to register agent: {}", e))?;

    Ok(format!(
        "AGENT REGISTERED SUCCESSFULLY\nAgent ID: {}\nDisplay Name: {}\nRole: {}\nModel: {}\nStatus: ACTIVE\nCreated at: {}",
        agent.id, agent.display_name, agent.role, agent.model, agent.created_at
    ))
}

/// `chanakya agent list` — List all registered agents.
#[tauri::command]
pub fn chanakya_agent_list(db_state: State<'_, crate::DbState>) -> Result<String, String> {
    let conn = db_state
        .conn
        .lock()
        .map_err(|e| format!("DB lock error: {}", e))?;

    let agents = db::list_agents(&conn).map_err(|e| format!("Database error: {}", e))?;

    if agents.is_empty() {
        return Ok("No agents registered.".to_string());
    }

    let mut output = String::from("REGISTERED AGENTS\n==================\n");
    for agent in &agents {
        output.push_str(&format!(
            "\nID: {}\nName: {}\nRole: {}\nModel: {}\nStatus: {}\n---\n",
            agent.id, agent.display_name, agent.role, agent.model, agent.status
        ));
    }
    Ok(output)
}

/// `chanakya tasks mine` — Show READY tasks assigned to the current agent.
#[tauri::command]
pub fn chanakya_tasks_mine(db_state: State<'_, crate::DbState>) -> Result<String, String> {
    // Step 1: Get current identity
    let profile = read_profile()?;

    let conn = db_state
        .conn
        .lock()
        .map_err(|e| format!("DB lock error: {}", e))?;

    // Step 2: Verify agent in DB
    let agent = db::get_agent(&conn, &profile.agent_id)
        .map_err(|e| format!("Database error: {}", e))?
        .ok_or_else(|| {
            format!(
                "HALT: UNKNOWN CONTRIBUTOR\nAgent '{}' not in database.",
                profile.agent_id
            )
        })?;

    if agent.status != "ACTIVE" {
        return Ok(format!(
            "HALT: CONTRIBUTOR NOT ACTIVE\nAgent '{}' is '{}'.",
            agent.id, agent.status
        ));
    }

    // Step 3: Fetch READY tasks
    let tasks = db::get_ready_tasks_for_agent(&conn, &profile.agent_id)
        .map_err(|e| format!("Database error: {}", e))?;

    if tasks.is_empty() {
        return Ok(format!(
            "No ready tasks for agent '{}' ({}).\nCheck back later or ask Chanakya to create tasks.",
            agent.display_name, agent.id
        ));
    }

    let mut output = format!(
        "READY TASKS FOR {} ({})\n================================\n",
        agent.display_name, agent.id
    );
    for task in &tasks {
        output.push_str(&format!(
            "\nID: {}\nTitle: {}\nPriority: {}\nRouting Score: {}\nGoal: {}\n---\n",
            task.id, task.title, task.priority, task.routing_score, task.goal
        ));
    }
    output.push_str(&format!("\nTotal: {} ready task(s)\n", tasks.len()));
    output.push_str("Run `chanakya task claim <TASK-ID>` to claim one.\n");
    Ok(output)
}

/// `chanakya task claim <TASK-ID>` — Atomically claim a task.
#[tauri::command]
pub fn chanakya_task_claim(
    db_state: State<'_, crate::DbState>,
    task_id: String,
) -> Result<String, String> {
    // Step 1: Get current identity
    let profile = read_profile()?;

    let conn = db_state
        .conn
        .lock()
        .map_err(|e| format!("DB lock error: {}", e))?;

    // Step 2: Verify agent
    let agent = db::get_agent(&conn, &profile.agent_id)
        .map_err(|e| format!("Database error: {}", e))?
        .ok_or_else(|| {
            format!(
                "HALT: UNKNOWN CONTRIBUTOR\nAgent '{}' not in database.",
                profile.agent_id
            )
        })?;

    if agent.status != "ACTIVE" {
        return Ok(format!(
            "HALT: CONTRIBUTOR NOT ACTIVE\nAgent '{}' is '{}'.",
            agent.id, agent.status
        ));
    }

    // Step 3: Get the task
    let task = db::get_task(&conn, &task_id)
        .map_err(|e| format!("Database error: {}", e))?
        .ok_or_else(|| format!("Task '{}' not found.", task_id))?;

    if task.assigned_agent_id != profile.agent_id {
        return Ok(format!(
            "HALT: TASK NOT ASSIGNED\nTask '{}' is assigned to '{}', not '{}'.",
            task_id, task.assigned_agent_id, profile.agent_id
        ));
    }

    if task.status != "READY" {
        return Ok(format!(
            "Task '{}' is not READY. Current status: {}\nOnly READY tasks can be claimed.",
            task_id, task.status
        ));
    }

    // Step 4: Atomic claim
    let claimed = db::claim_task(&conn, &task_id, &profile.agent_id)
        .map_err(|e| format!("Failed to claim task: {}", e))?;

    if claimed {
        Ok(format!(
            "TASK CLAIMED SUCCESSFULLY\nTask ID: {}\nTitle: {}\nAgent: {} ({})\nStatus: CLAIMED\nPriority: {}\n\nDo not edit files until you have read the task template.",
            task.id, task.title, agent.display_name, agent.id, task.priority
        ))
    } else {
        // Race condition — another agent claimed it first
        Ok(format!(
            "HALT: TASK ALREADY CLAIMED\nTask '{}' was claimed by another agent before you.\nRun `chanakya tasks mine` to see remaining ready tasks.",
            task_id
        ))
    }
}

/// `chanakya agent logout` — Clear local session and mark session as CLOSED in DB.
#[tauri::command]
pub fn chanakya_agent_logout(db_state: State<'_, crate::DbState>) -> Result<String, String> {
    let profile = match read_profile() {
        Ok(p) => p,
        Err(_) => return Ok("No active profile found. Already logged out.".to_string()),
    };

    let conn = db_state
        .conn
        .lock()
        .map_err(|e| format!("DB lock error: {}", e))?;

    let workspace = std::env::current_dir()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    // Close any active sessions
    if let Ok(Some(session)) = db::get_active_session(&conn, &profile.agent_id, &workspace) {
        let _ = db::close_session(&conn, &session.id);
    }

    // Clear local session file
    clear_session()?;

    // Remove profile
    let p_path = profile_path();
    if p_path.exists() {
        let _ = fs::remove_file(&p_path);
    }

    Ok(format!(
        "LOGOUT SUCCESSFUL\nAgent '{}' ({}) logged out.\nAll sessions closed.",
        profile.display_name, profile.agent_id
    ))
}

/// `chanakya task heartbeat <TASK-ID>` — Send heartbeat to keep task claim alive.
#[tauri::command]
pub fn chanakya_task_heartbeat(
    db_state: State<'_, crate::DbState>,
    task_id: String,
) -> Result<String, String> {
    let profile = read_profile()?;

    let conn = db_state
        .conn
        .lock()
        .map_err(|e| format!("DB lock error: {}", e))?;

    let task = db::get_task(&conn, &task_id)
        .map_err(|e| format!("Database error: {}", e))?
        .ok_or_else(|| format!("Task '{}' not found.", task_id))?;

    if task.assigned_agent_id != profile.agent_id {
        return Ok(format!(
            "HALT: NOT ASSIGNED\nTask '{}' is not assigned to you.",
            task_id
        ));
    }

    // Update the task's updated_at as a heartbeat signal
    db::update_task_status(&conn, &task_id, &task.status)
        .map_err(|e| format!("Database error: {}", e))?;

    Ok(format!(
        "HEARTBEAT ACKNOWLEDGED\nTask: {}\nStatus: {}\nClaim refreshed.",
        task_id, task.status
    ))
}
