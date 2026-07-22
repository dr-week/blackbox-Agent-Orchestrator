use crate::build_verifier;
use crate::db;
use crate::file_tracker;
use crate::payload::{OrchestratorPayload, PipelineLogPayload};
use crate::stitch;
use crate::websocket;
use futures_util::future::join_all;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

/// The full 3-phase pipeline:
///   1. Stitch CLI → HTML layout
///   2. Gemini Flash → logic plan (with pre-flight hash check)
///   3. Dispatch combined payload over WebSocket to VS Code
///   4. Build verification + auto-fix loop
pub async fn run_pipeline(
    app_handle: AppHandle,
    prompt: &str,
    api_key: &str,
) -> Result<String, String> {
    // ── Phase 0: Pre-flight file hash check ────────────────────────
    emit_log(&app_handle, "PRE_FLIGHT", "Checking file hash consistency...")?;

    // Try to get DB state for pre-flight check
    if let Some(db_state) = app_handle.try_state::<crate::DbState>() {
        if let Ok(conn) = db_state.conn.lock() {
            let workspace_root = std::env::current_dir()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            match file_tracker::check_all_file_hashes(&conn, &workspace_root) {
                Ok(changed_files) => {
                    let changed: Vec<_> = changed_files.iter().filter(|r| r.changed).collect();
                    if !changed.is_empty() {
                        emit_log(
                            &app_handle,
                            "PRE_FLIGHT",
                            &format!("{} file(s) changed since last snapshot. Preparing context update...", changed.len()),
                        )?;

                        // Build context update section to prepend to prompt
                        let mut context_section = String::from("\n\n[CONTEXT_UPDATE — File changes detected]\n");
                        for file in &changed {
                            context_section.push_str(&format!(
                                "\nFile: {}\nHash changed: {} → {}\nAST Summary:\n{}\n---\n",
                                file.file_path,
                                file.previous_hash.as_deref().unwrap_or("(new file)"),
                                file.current_hash,
                                file.ast_summary
                            ));

                            // Update snapshot
                            let _ = file_tracker::update_snapshot(&conn, &file.file_path);
                        }

                        // Prepend context update to the user prompt
                        let enhanced_prompt = format!(
                            "NOTE: The following files have been modified since the AI last saw them. \
                             Context has been updated accordingly.\n{}\n\nUser Goal: {}",
                            context_section, prompt
                        );

                        // We'll pass the enhanced prompt to Gemini
                        emit_log(&app_handle, "PRE_FLIGHT", "Context updated. Proceeding with enhanced prompt.")?;

                        // ── Phase 1: Stitch UI generation ──────────────────
                        emit_log(&app_handle, "STITCH_CLI", "Generating Liquid Glass UI layout...")?;

                        let html_layout = stitch::generate_ui_with_stitch(prompt).await?;

                        emit_log(
                            &app_handle,
                            "STITCH_CLI",
                            &format!("UI layout generated ({} bytes)", html_layout.len()),
                        )?;

                        // ── Phase 2: Gemini logic plan (with enhanced context) ──
                        emit_log(&app_handle, "GEMINI", "Calling Gemini Flash API with updated context...")?;

                        let logic_plan = call_gemini_flash(&enhanced_prompt, api_key).await?;

                        emit_log(
                            &app_handle,
                            "GEMINI",
                            &format!("Logic plan received ({} chars)", logic_plan.len()),
                        )?;

                        // Log execution to SQLite
                        if let Err(e) = db::save_history(prompt, &logic_plan, "COMPLETED") {
                            eprintln!("[orchestrator] Failed to log to SQLite: {}", e);
                        }

                        // ── Phase 3: Dispatch to VS Code ──────────────────
                        emit_log(&app_handle, "DISPATCH", "Sending combined payload to VS Code bridge...")?;

                        let timestamp = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs();

                        let payload = OrchestratorPayload {
                            goal: prompt.to_string(),
                            html_layout,
                            logic_plan,
                            timestamp,
                            patch_format: true,
                            multi_agent_config: None,
                        };

                        let combined = serde_json::to_string(&payload)
                            .map_err(|e| format!("Payload serialization error: {}", e))?;

                        let ws_message = json!({
                            "command": "execute_plan",
                            "plan": combined,
                        })
                        .to_string();

                        let response = websocket::send_and_receive("ws://127.0.0.1:5813", &ws_message)
                            .await
                            .map_err(|e| format!("WebSocket dispatch failed: {}", e))?;

                        emit_log(&app_handle, "DISPATCH", "VS Code bridge responded successfully")?;

                        // ── Phase 4: Build verification ──────────────────
                        emit_log(&app_handle, "BUILD_VERIFY", "Running build verification on generated files...")?;

                        // Extract file paths from response and verify
                        let response_value: serde_json::Value = serde_json::from_str(&response).unwrap_or_default();
                        if let Some(plan_path) = response_value["planPath"].as_str() {
                            let build_result = build_verifier::verify_vue_component(plan_path)?;
                            if !build_result.success {
                                emit_log(
                                    &app_handle,
                                    "BUILD_VERIFY",
                                    &format!("Build errors found ({}). Starting auto-fix loop...", build_result.errors.len()),
                                )?;

                                // Attempt auto-fix
                                if let Ok(conn) = db_state.conn.lock() {
                                    match std::fs::read_to_string(plan_path) {
                                        Ok(content) => {
                                            match build_verifier::fix_vue_with_retry(
                                                &conn, plan_path, &content, api_key, 3,
                                            ).await {
                                                Ok(_) => {
                                                    emit_log(&app_handle, "BUILD_VERIFY", "Build fixed successfully after retry loop.")?;
                                                }
                                                Err(e) => {
                                                    emit_log(
                                                        &app_handle,
                                                        "BUILD_VERIFY",
                                                        &format!("Failed to fix build after 3 retries: {}. Human intervention required.", e),
                                                    )?;
                                                }
                                            }
                                        }
                                        Err(e) => {
                                            emit_log(&app_handle, "BUILD_VERIFY", &format!("Could not read file for fixing: {}", e))?;
                                        }
                                    }
                                }
                            } else {
                                emit_log(&app_handle, "BUILD_VERIFY", "Build verification passed!")?;
                            }
                        }

                        return Ok(response);
                    }
                }
                Err(e) => {
                    eprintln!("[orchestrator] Pre-flight check failed: {}", e);
                }
            }
        }
    }

    // ── Normal pipeline execution (no hash changes) ────────────────
    emit_log(&app_handle, "STITCH_CLI", "Generating Liquid Glass UI layout...")?;

    let html_layout = stitch::generate_ui_with_stitch(prompt).await?;

    emit_log(
        &app_handle,
        "STITCH_CLI",
        &format!("UI layout generated ({} bytes)", html_layout.len()),
    )?;

    // ── Phase 2: Gemini logic plan ─────────────────────────────────
    emit_log(&app_handle, "GEMINI", "Calling Gemini Flash API to draft logic plan...")?;

    let logic_plan = call_gemini_flash(prompt, api_key).await?;

    emit_log(
        &app_handle,
        "GEMINI",
        &format!("Logic plan received ({} chars)", logic_plan.len()),
    )?;

    // Log execution to SQLite
    if let Err(e) = db::save_history(prompt, &logic_plan, "COMPLETED") {
        eprintln!("[orchestrator] Failed to log to SQLite: {}", e);
    }

    // ── Phase 3: Dispatch to VS Code via WebSocket ─────────────────
    emit_log(&app_handle, "DISPATCH", "Sending combined payload to VS Code bridge...")?;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let payload = OrchestratorPayload {
        goal: prompt.to_string(),
        html_layout,
        logic_plan,
        timestamp,
        patch_format: true,
        multi_agent_config: None,
    };

    let combined = serde_json::to_string(&payload)
        .map_err(|e| format!("Payload serialization error: {}", e))?;

    let ws_message = json!({
        "command": "execute_plan",
        "plan": combined,
    })
    .to_string();

    let response = websocket::send_and_receive("ws://127.0.0.1:5813", &ws_message)
        .await
        .map_err(|e| format!("WebSocket dispatch failed: {}", e))?;

    emit_log(&app_handle, "DISPATCH", "VS Code bridge responded successfully")?;

    Ok(response)
}

// ── Multi-Agent Chairman Evaluation (Phase 1D) ─────────────────

/// Dispatch prompt to multiple models concurrently and use a chairman model
/// to score and pick the best result.
pub async fn run_multi_agent(
    prompt: &str,
    api_key: &str,
    models: &[String],
    chairman_model: &str,
) -> Result<String, String> {
    if models.is_empty() {
        return Err("No models specified for multi-agent dispatch".to_string());
    }

    // Step 1: Dispatch to all models concurrently
    let mut handles = Vec::new();
    for model in models {
        let prompt_clone = prompt.to_string();
        let api_key_clone = api_key.to_string();
        let model_clone = model.clone();

        handles.push(tokio::spawn(async move {
            call_model(&model_clone, &prompt_clone, &api_key_clone).await
        }));
    }

    let results = join_all(handles).await;

    // Step 2: Collect candidates (those that succeeded)
    let mut candidates = Vec::new();
    for (i, result) in results.iter().enumerate() {
        match result {
            Ok(Ok(response)) => {
                candidates.push(json!({
                    "model": models[i],
                    "index": i,
                    "response": response,
                }));
            }
            Ok(Err(e)) => {
                eprintln!("[orchestrator] Model {} failed: {}", models[i], e);
            }
            Err(e) => {
                eprintln!("[orchestrator] Task {} panicked: {}", i, e);
            }
        }
    }

    if candidates.is_empty() {
        return Err("All models failed to generate a response".to_string());
    }

    if candidates.len() == 1 {
        // Only one candidate, no need for chairman
        return Ok(candidates[0]["response"].as_str().unwrap_or("").to_string());
    }

    // Step 3: Chairman evaluation
    let chairman_prompt = format!(
        r#"You are a Chairman LLM evaluating code generation results.
Below are {} candidate responses from different AI models for the same prompt.

Original Prompt: {}

Candidates:
{}

Your task:
1. Evaluate each candidate on: correctness, completeness, structural soundness.
2. Score each candidate from 1-10.
3. Select the BEST candidate and output ONLY its content.
4. Do not include any explanations, scores, or markdown wrappers.
5. Output the exact content of the winning candidate.

Best candidate output:
"#,
        candidates.len(),
        prompt,
        serde_json::to_string_pretty(&candidates).unwrap_or_default()
    );

    let best = call_model(chairman_model, &chairman_prompt, api_key).await?;

    Ok(best)
}

/// Call a specific model with a prompt.
async fn call_model(model: &str, prompt: &str, api_key: &str) -> Result<String, String> {
    let client = reqwest::Client::new();

    // Support Gemini models and OpenAI-compatible endpoints
    if model.contains("gemini") {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            model, api_key
        );

        let body = json!({
            "contents": [{
                "parts": [{
                    "text": format!(
                        "Create a strict, step-by-step technical plan for this goal. No filler. Goal: {}",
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
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Network error calling {}: {}", model, e))?;

        let json_body: serde_json::Value = res
            .json()
            .await
            .map_err(|e| format!("Parse error from {}: {}", model, e))?;

        let text = json_body["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| format!("{} returned unexpected format", model))?
            .to_string();

        Ok(text)
    } else {
        // OpenAI-compatible endpoint
        let url = "https://api.openai.com/v1/chat/completions";
        let body = json!({
            "model": model,
            "messages": [{
                "role": "user",
                "content": format!(
                    "Create a strict, step-by-step technical plan for this goal. No filler. Goal: {}",
                    prompt
                )
            }],
            "temperature": 0.2,
            "max_tokens": 8192
        });

        let res = client
            .post(url)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Network error calling {}: {}", model, e))?;

        let json_body: serde_json::Value = res
            .json()
            .await
            .map_err(|e| format!("Parse error from {}: {}", model, e))?;

        let text = json_body["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| format!("{} returned unexpected format", model))?
            .to_string();

        Ok(text)
    }
}

// ── Internal helpers ─────────────────────────────────────────────

/// Emit a `pipeline-log` event to the Vue frontend HUD.
fn emit_log(app_handle: &AppHandle, stage: &str, message: &str) -> Result<(), String> {
    let payload = PipelineLogPayload {
        stage: stage.to_string(),
        message: message.to_string(),
    };
    app_handle
        .emit("pipeline-log", payload)
        .map_err(|e| format!("Event emission failed: {}", e))
}

/// Call the Gemini Flash API to generate a step-by-step technical plan.
async fn call_gemini_flash(prompt: &str, api_key: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-1.5-flash:generateContent?key={}",
        api_key
    );

    let body = json!({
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
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Gemini network error: {}", e))?;

    let json_body: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("Gemini parse error: {}", e))?;

    let plan_text = json_body["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("Error: Gemini returned an unexpected format.")
        .to_string();

    Ok(plan_text)
}

