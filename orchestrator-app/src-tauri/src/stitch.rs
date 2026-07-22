use std::time::SystemTime;
use tokio::process::Command;

/// Invoke the Google Stitch CLI via `gemini /stitch` to generate a UI layout
/// from a DESIGN.md spec and a user prompt. Returns the generated HTML output.
pub async fn generate_ui_with_stitch(prompt: &str) -> Result<String, String> {
    let start = SystemTime::now();

    let output = Command::new("gemini")
        .args([
            "/stitch",
            "--design",
            "DESIGN.md",
            "--prompt",
            prompt,
        ])
        .output()
        .await
        .map_err(|e| format!("Stitch CLI subprocess failed: {}", e))?;

    let elapsed = start.elapsed().unwrap_or_default().as_secs_f64();

    if output.status.success() {
        let html = String::from_utf8_lossy(&output.stdout).to_string();
        println!("[stitch] UI generated in {:.2}s ({} bytes)", elapsed, html.len());
        Ok(html)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        Err(format!("Stitch CLI error (exit code {:?}): {}", output.status.code(), stderr))
    }
}

