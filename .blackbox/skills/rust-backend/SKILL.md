---
name: rust-backend
description: Strict guidelines for writing Rust backend logic, Tauri commands, and WebSocket communication in the Agent Orchestrator project.
---
# Rust Backend Engineering Rules

## Instructions
1. ALWAYS use async/await pattern for Tauri commands and network operations.
2. NEVER use `unwrap()` or `expect()` in production code; use proper error handling with `Result<T, E>`.
3. Use Serde for all JSON serialization/deserialization.
4. Define shared state using Tauri's `manage()` and `State<T>` pattern.
5. Use `tokio` for async runtime and WebSocket operations.
6. Separate concerns: commands in `lib.rs`, WebSocket logic in `websocket.rs`, models in `models.rs`.

## Examples

### Correct Tauri Command
```rust
use tauri::State;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct PlanResult {
    status: String,
    content: String,
}

#[tauri::command]
async fn generate_plan(prompt: String, api_key: String) -> Result<PlanResult, String> {
    // Implementation
    Ok(PlanResult {
        status: "success".into(),
        content: "Plan generated".into(),
    })
}
```

## Best Practices
- Use `#[tauri::command]` for all IPC endpoints.
- Return `Result<T, String>` for error propagation to frontend.
- Group related commands in separate modules.
- Use `Arc<Mutex<T>>` for shared mutable state when needed.

