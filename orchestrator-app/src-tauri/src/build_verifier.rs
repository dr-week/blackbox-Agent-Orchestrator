use std::process::Command;
use std::time::Instant;

use crate::file_tracker;

/// Result of a build verification run.
#[derive(Debug, Clone)]
pub struct BuildResult {
    pub success: bool,
    pub errors: Vec<String>,
    pub raw_output: String,
    pub elapsed_secs: f64,
}

/// Run `npx vue-tsc --noEmit` on a Vue file and parse the results.
pub fn verify_vue_component(file_path: &str) -> Result<BuildResult, String> {
    let start = Instant::now();

    let output = Command::new("npx")
        .args(["vue-tsc", "--noEmit", "--locale", "en", file_path])
        .output()
        .map_err(|e| format!("Failed to execute vue-tsc: {}", e))?;

    let elapsed = start.elapsed().as_secs_f64();
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let raw_output = if stdout.is_empty() {
        stderr.clone()
    } else {
        stdout.clone()
    };

    let mut errors = Vec::new();

    if !output.status.success() {
        // Parse TypeScript/Vue compiler errors
        // Typical error format: "src/Component.vue:12:5 - error TS2322: ..."
        for line in raw_output.lines() {
            let trimmed = line.trim();
            if trimmed.contains("error") || trimmed.contains("Error") || trimmed.contains("ERROR") {
                // Try to extract file:line:col format
                if trimmed.contains(".vue:") || trimmed.contains(".ts:") {
                    errors.push(trimmed.to_string());
                }
            }
        }

        // If no structured errors found, push the whole stderr
        if errors.is_empty() && !stderr.is_empty() {
            for line in stderr.lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    errors.push(trimmed.to_string());
                    if errors.len() >= 20 {
                        break; // Cap at 20 errors
                    }
                }
            }
        }
    }

    Ok(BuildResult {
        success: output.status.success(),
        errors,
        raw_output,
        elapsed_secs: elapsed,
    })
}

/// Packages build errors into a FIX_ERRORS prompt for the AI model.
pub fn package_fix_prompt(file_path: &str, original_content: &str, errors: &[String]) -> String {
    let error_lines: Vec<&str> = errors.iter().map(|s| s.as_str()).collect();
    let error_block = error_lines.join("\n");

    format!(
        r#"FIX_ERRORS

The following file has TypeScript/Vue type-checking errors that need to be fixed:

File: {file_path}

Error Output:
```
{error_block}
```

Current File Contents:
```vue
{original_content}
```

INSTRUCTIONS:
1. Analyze each error above carefully.
2. Fix ALL type errors in the Vue component.
3. Output ONLY the complete corrected .vue file content.
4. Do NOT include any explanations, markdown wrappers, or code fences.
5. Preserve all component logic, props, emits, and styling.
6. Ensure <script setup lang="ts"> types are correct.
7. Ensure all imported types/interfaces exist and are used correctly.

Output the fixed file content directly below:
"#
    )
}

/// Attempt to fix a Vue file by calling the Gemini API with FIX_ERRORS prompt.
/// Retries up to `max_retries` times.
/// Opens its own DB connection to avoid holding a non-Send reference across .await.
pub async fn fix_vue_with_retry(
    file_path: &str,
    original_content: &str,
    api_key: &str,
    max_retries: u8,
) -> Result<String, String> {
    let file_path_owned = file_path.to_string();
    let original_owned = original_content.to_string();
    let api_key_owned = api_key.to_string();

    for attempt in 1..=max_retries {
        println!(
            "[build_verifier] Fix attempt {}/{} for {}",
            attempt, max_retries, file_path_owned
        );

        // Step 1: Run verification
        let build_result = verify_vue_component(&file_path_owned)?;

        if build_result.success {
            println!("[build_verifier] Build passed on attempt {}", attempt);
            return Ok(original_owned);
        }

        // Step 2: Package errors as FIX_ERRORS prompt
        let fix_prompt =
            package_fix_prompt(&file_path_owned, &original_owned, &build_result.errors);

        // Step 3: Call Gemini to fix
        let fixed_content = call_gemini_fix(&fix_prompt, &api_key_owned).await?;

        // Step 4: Write the fixed content
        std::fs::write(&file_path_owned, &fixed_content)
            .map_err(|e| format!("Failed to write fix for {}: {}", file_path_owned, e))?;

        // Step 5: Update file snapshot (opens its own connection, no !Send ref across .await)
        if let Err(e) = file_tracker::update_snapshot_path(&file_path_owned) {
            eprintln!(
                "[build_verifier] Failed to update snapshot after fix: {}",
                e
            );
        }

        if attempt < max_retries {
            // Brief pause before next retry
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
        }
    }

    // Final verification to report status
    let final_result = verify_vue_component(&file_path_owned)?;
    if final_result.success {
        Ok(std::fs::read_to_string(&file_path_owned)
            .map_err(|e| format!("Failed to read fixed file: {}", e))?)
    } else {
        Err(format!(
            "Build verification failed after {} retries. Last errors: {}",
            max_retries,
            final_result.errors.join(" | ")
        ))
    }
}

/// Call Gemini API with the FIX_ERRORS prompt to get corrected code.
async fn call_gemini_fix(prompt: &str, api_key: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-1.5-flash:generateContent?key={}",
        api_key
    );

    let body = serde_json::json!({
        "contents": [{
            "parts": [{
                "text": prompt
            }]
        }],
        "generationConfig": {
            "temperature": 0.1, // Low temperature for precise fixes
            "maxOutputTokens": 8192
        }
    });

    let res = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Gemini network error during fix: {}", e))?;

    let json_body: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("Gemini parse error during fix: {}", e))?;

    let fixed_text = json_body["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or_else(|| "Gemini returned unexpected format during fix".to_string())?
        .to_string();

    // Clean the output: remove markdown code fences if present
    let cleaned = clean_code_fences(&fixed_text);

    Ok(cleaned)
}

/// Strip markdown code fences and language identifiers from AI output.
fn clean_code_fences(text: &str) -> String {
    let mut result = String::new();
    let mut in_fence = false;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            // If there's no fences at all, just return the text as-is
            if !text.contains("```") {
                return text.to_string();
            }
        }
        if in_fence {
            result.push_str(line);
            result.push('\n');
        }
    }

    if result.is_empty() {
        // No fences found, return original
        text.to_string()
    } else {
        // Trim trailing newline
        result.trim_end().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_package_fix_prompt() {
        let content = "<template><div>{{ name }}</div></template>\n<script setup lang=\"ts\">\nconst name: string = 123;\n</script>";
        let errors = vec![
            "test.vue:2:18 - error TS2322: Type 'number' is not assignable to type 'string'."
                .to_string(),
        ];

        let prompt = package_fix_prompt("test.vue", content, &errors);
        assert!(prompt.contains("FIX_ERRORS"));
        assert!(prompt.contains("TS2322"));
        assert!(prompt.contains("test.vue"));
    }

    #[test]
    fn test_clean_fences_no_fences() {
        let text = "just plain text\nno fences here";
        assert_eq!(clean_code_fences(text), text);
    }

    #[test]
    fn test_clean_fences_with_fences() {
        let text = "```vue\n<template><div>Hello</div></template>\n```";
        assert_eq!(
            clean_code_fences(text),
            "<template><div>Hello</div></template>"
        );
    }

    #[test]
    fn test_clean_fences_with_explanation() {
        let text = "Here is the fixed code:\n```\nconst x = 1;\n```\nEnd.";
        let cleaned = clean_code_fences(text);
        assert_eq!(cleaned, "const x = 1;");
    }
}
