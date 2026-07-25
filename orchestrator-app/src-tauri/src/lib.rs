mod build_verifier;
mod chanakya;
mod db;
mod encryption;
mod file_tracker;
mod orchestrator;
mod payload;
mod provider;
mod services;
mod stitch;
mod stitch_mcp;
mod websocket;

use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};
use std::sync::Mutex;

/// State shared across commands
struct AppState {
    ws_port: u16,
}

/// Wrapped DB connection for thread-safe access
pub struct DbState {
    pub conn: Mutex<rusqlite::Connection>,
}

// ── Tauri Commands ─────────────────────────────────────────────────

/// Full 3-phase pipeline: Stitch → Gemini → Dispatch to VS Code.
/// Emits `pipeline-log` events to the frontend HUD at every stage.
#[tauri::command]
async fn orchestrate_pipeline(
    app_handle: AppHandle,
    prompt: String,
    api_key: String,
) -> Result<String, String> {
    orchestrator::run_pipeline(app_handle, &prompt, &api_key).await
}

// 1. Call Gemini to create the plan (standalone, for manual mode)
#[tauri::command]
async fn generate_plan(prompt: String, api_key: String) -> Result<String, String> {
    let client = reqwest::Client::new();
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-1.5-flash:generateContent?key={}",
        api_key
    );

    let payload = json!({
        "contents": [{
            "parts": [{
                "text": format!(
                    "Create a strict, step-by-step technical plan for this goal. No filler. Goal: {}",
                    prompt
                )
            }]
        }]
    });

    let res = client
        .post(&url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Network Error: {}", e))?;

    let json_body: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("Parse Error: {}", e))?;

    let plan_text = json_body["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("Error: Gemini returned an unexpected format.")
        .to_string();

    // Log execution to SQLite
    if let Err(e) = db::save_history(&prompt, &plan_text, "COMPLETED") {
        eprintln!("Failed to log to SQLite: {}", e);
    }

    Ok(plan_text)
}

// 2. Send the plan to VS Code via WebSocket
#[tauri::command]
async fn dispatch_to_vscode(plan: String) -> Result<String, String> {
    let url = "ws://127.0.0.1:5813";
    let payload = json!({
        "command": "execute_plan",
        "plan": plan
    })
    .to_string();

    match websocket::send_and_receive(url, &payload).await {
        Ok(response) => Ok(response),
        Err(e) => Err(format!("Failed to communicate with VS Code Bridge: {}", e)),
    }
}

// 3. Check if VS Code Bridge is running
#[tauri::command]
async fn check_bridge_status() -> Result<String, String> {
    let url = "ws://127.0.0.1:5813";
    let payload = json!({
        "command": "ping"
    })
    .to_string();

    match websocket::send_and_receive(url, &payload).await {
        Ok(response) => Ok(response),
        Err(e) => Err(format!("Bridge not available: {}", e)),
    }
}

// ── New Phase 1A: File Hash Checking ──────────────────────────────

/// Check file hashes against stored snapshots and return any files that changed.
/// Frontend can call this before dispatching a plan to ensure context is fresh.
#[tauri::command]
async fn check_file_hashes(state: tauri::State<'_, DbState>) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|e| format!("DB lock error: {}", e))?;

    // Use the current directory as workspace root (or a configured path)
    let workspace_root = std::env::current_dir()
        .map_err(|e| format!("Failed to get cwd: {}", e))?
        .to_string_lossy()
        .to_string();

    let changed_files = file_tracker::check_all_file_hashes(&conn, &workspace_root)?;

    let changed: Vec<&file_tracker::FileHashCheckResult> = changed_files
        .iter()
        .filter(|r| r.changed)
        .collect();

    if changed.is_empty() {
        return Ok(json!({ "changed": false, "message": "All tracked files are up to date.", "files": [] }).to_string());
    }

    // Build context update payload for Blackbox
    let mut context_updates = Vec::new();
    for file in &changed {
        context_updates.push(json!({
            "file": file.file_path,
            "previous_hash": file.previous_hash,
            "current_hash": file.current_hash,
            "ast_summary": file.ast_summary,
        }));

        // Update the snapshot to new hash
        if let Err(e) = file_tracker::update_snapshot(&conn, &file.file_path) {
            eprintln!("[file_tracker] Failed to update snapshot for {}: {}", file.file_path, e);
        }
    }

    Ok(json!({
        "changed": true,
        "message": format!("{} file(s) changed. Context updates prepared.", changed.len()),
        "files": context_updates
    }).to_string())
}

/// Manually track a specific file (add it to the file_snapshots table).
#[tauri::command]
async fn track_file(state: tauri::State<'_, DbState>, file_path: String) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|e| format!("DB lock error: {}", e))?;

    let hash = file_tracker::compute_file_hash(&file_path)?;
    let summary = file_tracker::compute_ast_summary(&file_path)?;

    db::upsert_file_snapshot(&conn, &file_path, &hash, &summary)
        .map_err(|e| format!("Failed to track file: {}", e))?;

    Ok(json!({
        "status": "tracked",
        "file": file_path,
        "hash": hash,
        "ast_summary": summary
    }).to_string())
}

// ── Phase 1B: Build Verification ──────────────────────────────────

/// Run vue-tsc type checking on a Vue file and return errors.
#[tauri::command]
async fn verify_build(file_path: String) -> Result<String, String> {
    let result = build_verifier::verify_vue_component(&file_path)?;

    Ok(json!({
        "success": result.success,
        "errors": result.errors,
        "raw_output": result.raw_output
    }).to_string())
}

/// Attempt to fix build errors by re-triggering Blackbox with FIX_ERRORS prompt.
#[tauri::command]
async fn fix_with_blackbox(
    state: tauri::State<'_, DbState>,
    file_path: String,
    api_key: String,
) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|e| format!("DB lock error: {}", e))?;

    let original_content = std::fs::read_to_string(&file_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    match build_verifier::fix_vue_with_retry(&conn, &file_path, &original_content, &api_key, 3).await {
        Ok(fixed_content) => {
            // Write the fixed content back
            std::fs::write(&file_path, &fixed_content)
                .map_err(|e| format!("Failed to write fixed file: {}", e))?;

            // Update snapshot
            if let Err(e) = file_tracker::update_snapshot(&conn, &file_path) {
                eprintln!("[file_tracker] Failed to update snapshot after fix: {}", e);
            }

            Ok(json!({
                "status": "fixed",
                "message": "Build errors resolved after retry loop."
            }).to_string())
        }
        Err(e) => {
            Ok(json!({
                "status": "failed",
                "message": format!("Failed to fix after retries: {}", e)
            }).to_string())
        }
    }
}

// ── Phase 1C: Apply Unified Patch ─────────────────────────────────

/// Send a unified patch to the VS Code extension for application.
#[tauri::command]
async fn apply_patch(patch_content: String) -> Result<String, String> {
    let url = "ws://127.0.0.1:5813";
    let payload = json!({
        "command": "apply_patch",
        "patch": patch_content
    })
    .to_string();

    match websocket::send_and_receive(url, &payload).await {
        Ok(response) => Ok(response),
        Err(e) => Err(format!("Patch application failed: {}", e)),
    }
}

// ── Phase 1D: Multi-Agent Chairman Evaluation ─────────────────────

/// Dispatch a prompt to multiple models concurrently and return the chairman-evaluated best result.
#[tauri::command]
async fn orchestrate_multi_agent(
    prompt: String,
    api_key: String,
    models_json: String, // JSON array of model names
    chairman_model: String,
) -> Result<String, String> {
    let models: Vec<String> = serde_json::from_str(&models_json)
        .map_err(|e| format!("Invalid models JSON: {}", e))?;

    let result = orchestrator::run_multi_agent(
        &prompt,
        &api_key,
        &models,
        &chairman_model,
    ).await?;

    Ok(result)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize SQLite tables on app boot
    let conn = match db::init_db() {
        Ok(c) => {
            println!("[db] Database initialized successfully");
            c
        }
        Err(e) => {
            eprintln!("Database initialization failed: {}", e);
            // Create in-memory fallback
            rusqlite::Connection::open_in_memory().expect("Failed to create in-memory DB")
        }
    };

    // Attempt to load persisted API key from SQLite into StitchState on startup
    let stitch_state = stitch::StitchState::default();
    {
        if let Ok(persisted_key) = db::get_api_key(&conn, "stitch_api_key") {
            if let Some(key) = persisted_key {
                let mut api_key_guard = stitch_state.stitch_api_key.blocking_lock();
                *api_key_guard = Some(key);
                println!("[lib] Loaded persisted Stitch API key from database");
            }
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState { ws_port: 5813 })
        .manage(stitch_state)
        .manage(DbState {
            conn: Mutex::new(conn),
        })
        .invoke_handler(tauri::generate_handler![
            // Pipeline commands
            orchestrate_pipeline,
            generate_plan,
            dispatch_to_vscode,
            check_bridge_status,
            check_file_hashes,
            track_file,
            verify_build,
            fix_with_blackbox,
            apply_patch,
            orchestrate_multi_agent,
            // Stitch API commands
            stitch::set_stitch_key,
            stitch::dispatch_plan_to_blackbox,
            stitch_mcp::generate_ui_via_mcp,
            // Chanakya identity & session commands
            chanakya::chanakya_whoami,
            chanakya::chanakya_agent_login,
            chanakya::chanakya_agent_register,
            chanakya::chanakya_agent_list,
            chanakya::chanakya_agent_logout,
            chanakya::chanakya_tasks_mine,
            chanakya::chanakya_task_claim,
            chanakya::chanakya_task_heartbeat,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
