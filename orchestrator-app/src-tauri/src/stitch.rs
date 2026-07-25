use serde_json::json;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::db;

/// Thread-safe shared state holding the Stitch / Gemini API key.
/// The key is set once by the frontend via `set_stitch_key` and
/// consumed by `dispatch_plan_to_blackbox` — never exposed to the
/// frontend bundle after injection.
#[derive(Default, Clone)]
pub struct StitchState {
    pub stitch_api_key: Arc<Mutex<Option<String>>>,
}

/// Store the API key in Rust-managed memory (not in the frontend)
/// and persist to SQLite for loading on subsequent launches.
#[tauri::command]
pub async fn set_stitch_key(
    key: String,
    stitch_state: tauri::State<'_, StitchState>,
    db_state: tauri::State<'_, crate::DbState>,
) -> Result<(), String> {
    // Store in memory
    let mut api_key = stitch_state.stitch_api_key.lock().await;
    *api_key = Some(key.clone());

    // Persist to SQLite
    if let Ok(conn) = db_state.conn.lock() {
        if let Err(e) = db::save_api_key(&conn, "stitch_api_key", &key) {
            eprintln!("[stitch] Failed to persist API key to database: {}", e);
        } else {
            println!("[stitch] API key persisted to database");
        }
    }

    println!("[stitch] API key configured successfully");
    Ok(())
}

/// Generate a Liquid Glass UI layout using Stitch.
/// This is a placeholder that returns a simple HTML layout structure.
pub async fn generate_ui_with_stitch(prompt: &str) -> Result<String, String> {
    Ok(format!(
        r#"<div class="p-6 font-sans text-white bg-[#05040a] min-h-screen">
  <div class="max-w-4xl mx-auto">
    <div class="glass-panel rounded-2xl border border-white/10 bg-[#0b0914]/95 p-6 backdrop-blur-xl">
      <h2 class="text-xl font-bold text-white mb-4">AI Sandwich Orchestrator</h2>
      <p class="text-sm text-white/60">Generating UI for: {}</p>
      <div class="mt-4 h-2 w-full rounded-full bg-white/5 overflow-hidden">
        <div class="h-full w-1/3 rounded-full bg-gradient-to-r from-cyan-500 to-blue-600 animate-pulse" />
      </div>
    </div>
  </div>
</div>"#,
        prompt
    ))
}

/// Full pipeline: generate plan via Gemini, format as unified diff,
/// then dispatch the execution payload over WebSocket to the VS Code Bridge.
#[tauri::command]
pub async fn dispatch_plan_to_blackbox(
    prompt: String,
    stitch_state: tauri::State<'_, StitchState>,
) -> Result<String, String> {
    let api_key = {
        let guard = stitch_state.stitch_api_key.lock().await;
        guard
            .as_ref()
            .ok_or_else(|| "Stitch API Key not configured. Call set_stitch_key first.".to_string())?
            .clone()
    };

    // ── 1. Send Prompt to Gemini API for plan generation ────────────
    println!(
        "[stitch] Generating plan via Gemini for prompt: {}",
        &prompt[..prompt.len().min(80)]
    );

    let client = reqwest::Client::new();
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-1.5-flash:generateContent?key={}",
        api_key
    );

    let plan_payload = json!({
        "contents": [{
            "parts": [{
                "text": format!(
                    "Create a strict, step-by-step technical plan for this goal. \
                     Output the plan as a unified diff / patch schema where applicable. \
                     No filler. Goal: {}",
                    prompt
                )
            }]
        }],
        "generationConfig": {
            "temperature": 0.2,
            "maxOutputTokens": 8192
        }
    });

    let res = client
        .post(&url)
        .json(&plan_payload)
        .send()
        .await
        .map_err(|e| format!("[stitch] Gemini network error: {}", e))?;

    let json_body: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("[stitch] Gemini parse error: {}", e))?;

    let plan_text = json_body["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or_else(|| "[stitch] Gemini returned an unexpected format.".to_string())?
        .to_string();

    println!("[stitch] Plan generated ({} chars)", plan_text.len());

    // ── 2. Format the returned output into a unified diff / patch schema ──
    let patch_payload = json!({
        "command": "execute_plan",
        "plan": plan_text,
        "schema": "unified_diff",
        "source": "stitch_api"
    });

    // ── 3. Dispatch execution payload over WebSocket to VS Code Bridge ──
    println!("[stitch] Dispatching plan to VS Code Bridge at ws://127.0.0.1:5813");

    let ws_url = "ws://127.0.0.1:5813";
    let ws_message = patch_payload.to_string();

    match crate::websocket::send_and_receive(ws_url, &ws_message).await {
        Ok(response) => {
            println!("[stitch] VS Code Bridge responded successfully");
            Ok(format!(
                "Plan generated & sent to Blackbox AI via WS Bridge. Response: {}",
                response
            ))
        }
        Err(e) => Err(format!("[stitch] WebSocket dispatch failed: {}", e)),
    }
}
