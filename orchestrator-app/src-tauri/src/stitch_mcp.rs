use reqwest::header::{HeaderMap, HeaderValue, ACCEPT};
use serde_json::json;

/// Call the Stitch MCP endpoint to generate a screen from a text prompt.
/// Sends the prompt along with the DESIGN.md context file for consistent styling.
pub async fn call_stitch_mcp(api_key: &str, prompt: &str) -> Result<String, String> {
    let client = reqwest::Client::new();

    let mut headers = HeaderMap::new();
    headers.insert(
        "X-Goog-Api-Key",
        HeaderValue::from_str(api_key).map_err(|e| format!("Invalid API key header: {}", e))?,
    );
    headers.insert(ACCEPT, HeaderValue::from_static("application/json"));

    // Include the DESIGN.md system context to enforce the Liquid Glass design system
    let design_system = include_str!("../../.stitch/DESIGN.md");

    let payload = json!({
        "jsonrpc": "2.0",
        "method": "tools/call",
        "params": {
            "name": "generate_screen_from_text",
            "arguments": {
                "prompt": prompt,
                "target_framework": "vue3_tailwind",
                "design_system": design_system
            }
        },
        "id": 1
    });

    let res = client
        .post("https://stitch.googleapis.com/mcp")
        .headers(headers)
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("[stitch_mcp] Network error: {}", e))?;

    let status = res.status();
    let body = res
        .text()
        .await
        .map_err(|e| format!("[stitch_mcp] Failed to read response body: {}", e))?;

    if !status.is_success() {
        return Err(format!(
            "[stitch_mcp] HTTP {} - {}",
            status,
            &body[..body.len().min(500)]
        ));
    }

    println!(
        "[stitch_mcp] MCP response received ({} bytes)",
        body.len()
    );

    Ok(body)
}

/// Tauri command wrapper for `call_stitch_mcp`.
#[tauri::command]
pub async fn generate_ui_via_mcp(
    api_key: String,
    prompt: String,
) -> Result<String, String> {
    call_stitch_mcp(&api_key, &prompt).await
}

