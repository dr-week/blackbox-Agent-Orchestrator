use md5::{Digest, Md5};
use regex::Regex;
use rusqlite::Connection;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

use crate::db;

/// Result of a file hash check against the database.
#[derive(Debug, Clone)]
pub struct FileHashCheckResult {
    pub file_path: String,
    pub changed: bool,
    pub current_hash: String,
    pub previous_hash: Option<String>,
    pub ast_summary: String,
}

/// Compute MD5 hash of a file's contents.
pub fn compute_file_hash(file_path: &str) -> Result<String, String> {
    let contents =
        fs::read(file_path).map_err(|e| format!("Failed to read file '{}': {}", file_path, e))?;
    let mut hasher = Md5::new();
    hasher.update(&contents);
    let hash = format!("{:x}", hasher.finalize());
    Ok(hash)
}

/// Extract a structural summary of a file for context tracking.
/// For Vue files: extracts <template>, <script setup>, <style> sections and component name.
/// For Rust files: extracts fn signatures, struct/enum/impl blocks, use statements.
pub fn compute_ast_summary(file_path: &str) -> Result<String, String> {
    let contents = fs::read_to_string(file_path)
        .map_err(|e| format!("Failed to read file '{}': {}", file_path, e))?;

    let path = Path::new(file_path);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "vue" => summarize_vue(&contents),
        "rs" => summarize_rust(&contents),
        "ts" | "tsx" => summarize_typescript(&contents),
        _ => {
            // Generic summary: first 5 lines + line count
            let line_count = contents.lines().count();
            let preview: Vec<&str> = contents.lines().take(5).collect();
            Ok(format!(
                "Language: {}\nLines: {}\nPreview:\n{}",
                ext,
                line_count,
                preview.join("\n")
            ))
        }
    }
}

/// Scan a directory recursively for .vue and .rs files and return their paths.
pub fn scan_source_files(root_dir: &str) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    for entry in WalkDir::new(root_dir).into_iter().filter_entry(|e| {
        // Skip hidden dirs and node_modules/target
        let name = e.file_name().to_str().unwrap_or("");
        !name.starts_with('.')
            && name != "node_modules"
            && name != "target"
            && name != "dist"
            && name != ".git"
    }) {
        let entry = entry.map_err(|e| format!("WalkDir error: {}", e))?;
        if entry.file_type().is_file() {
            if let Some(ext) = entry.path().extension() {
                if let Some(ext_str) = ext.to_str() {
                    match ext_str {
                        "vue" | "rs" => {
                            if let Some(p) = entry.path().to_str() {
                                files.push(p.to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(files)
}

/// Check all tracked files for hash changes. Returns a list of files that have changed.
pub fn check_all_file_hashes(
    conn: &Connection,
    workspace_root: &str,
) -> Result<Vec<FileHashCheckResult>, String> {
    let source_files = scan_source_files(workspace_root)?;
    let mut results = Vec::new();

    for file_path in source_files {
        let current_hash = compute_file_hash(&file_path)?;
        let ast_summary = compute_ast_summary(&file_path)?;

        match db::get_file_snapshot(conn, &file_path) {
            Ok(Some((stored_hash, _))) => {
                let changed = current_hash != stored_hash;
                results.push(FileHashCheckResult {
                    file_path,
                    changed,
                    current_hash,
                    previous_hash: Some(stored_hash),
                    ast_summary,
                });
            }
            Ok(None) => {
                // New file not yet tracked
                results.push(FileHashCheckResult {
                    file_path: file_path.clone(),
                    changed: true,
                    current_hash,
                    previous_hash: None,
                    ast_summary,
                });
            }
            Err(e) => {
                eprintln!("[file_tracker] DB error for {}: {}", file_path, e);
                continue;
            }
        }
    }

    Ok(results)
}

/// Update the DB snapshot for a file (to be called after successful processing).
pub fn update_snapshot(conn: &Connection, file_path: &str) -> Result<(), String> {
    let hash = compute_file_hash(file_path)?;
    let summary = compute_ast_summary(file_path)?;
    db::upsert_file_snapshot(conn, file_path, &hash, &summary)
        .map_err(|e| format!("Failed to update snapshot: {}", e))
}

/// Update the DB snapshot for a file by opening its own DB connection.
/// Useful when called from async contexts that cannot hold a !Send connection across .await.
pub fn update_snapshot_path(file_path: &str) -> Result<(), String> {
    let conn =
        db::init_db().map_err(|e| format!("Failed to open DB for snapshot update: {}", e))?;
    let hash = compute_file_hash(file_path)?;
    let summary = compute_ast_summary(file_path)?;
    db::upsert_file_snapshot(&conn, file_path, &hash, &summary)
        .map_err(|e| format!("Failed to update snapshot: {}", e))
}

// ── Vue File Summarizer ──────────────────────────────────────────

fn summarize_vue(content: &str) -> Result<String, String> {
    let mut parts = Vec::new();

    // Extract <template> section
    let template_re = Regex::new(r"(?si)<template[^>]*>(.*?)</template>")
        .map_err(|e| format!("Regex error: {}", e))?;
    if let Some(cap) = template_re.captures(content) {
        let template_content = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let line_count = template_content.lines().count();
        let has_slot = template_content.contains("<slot");
        let has_v_for = template_content.contains("v-for");
        let has_v_if = template_content.contains("v-if");
        let has_v_model = template_content.contains("v-model");
        let directives = vec![
            (has_slot, "slot"),
            (has_v_for, "v-for"),
            (has_v_if, "v-if"),
            (has_v_model, "v-model"),
        ];
        let active_dirs: Vec<&str> = directives
            .iter()
            .filter(|(active, _)| *active)
            .map(|(_, name)| *name)
            .collect();
        parts.push(format!(
            "Template: {} lines, directives=[{}]",
            line_count,
            active_dirs.join(", ")
        ));
    } else {
        parts.push("Template: none".to_string());
    }

    // Extract <script setup> section
    let script_re = Regex::new(r"(?si)<script[^>]*setup[^>]*>(.*?)</script>")
        .map_err(|e| format!("Regex error: {}", e))?;
    if let Some(cap) = script_re.captures(content) {
        let script_content = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let line_count = script_content.lines().count();

        // Extract import statements
        let import_re =
            Regex::new(r"(?m)^\s*import\s+.*$").map_err(|e| format!("Regex error: {}", e))?;
        let imports: Vec<&str> = import_re
            .find_iter(script_content)
            .map(|m| m.as_str().trim())
            .collect();

        // Extract defineProps/defineEmits
        let has_props = script_content.contains("defineProps");
        let has_emits = script_content.contains("defineEmits");
        let has_ref = script_content.contains("ref(") || script_content.contains("ref<");
        let has_reactive = script_content.contains("reactive(");
        let has_computed = script_content.contains("computed(");
        let has_watch = script_content.contains("watch(");
        let has_on_mounted = script_content.contains("onMounted");
        let has_async =
            script_content.contains("async function") || script_content.contains("async (");

        let features = vec![
            (has_props, "defineProps"),
            (has_emits, "defineEmits"),
            (has_ref, "ref"),
            (has_reactive, "reactive"),
            (has_computed, "computed"),
            (has_watch, "watch"),
            (has_on_mounted, "onMounted"),
            (has_async, "async"),
        ];
        let active_features: Vec<&str> = features
            .iter()
            .filter(|(active, _)| *active)
            .map(|(_, name)| *name)
            .collect();

        parts.push(format!(
            "Script setup: {} lines, imports={}, features=[{}]",
            line_count,
            imports.len(),
            active_features.join(", ")
        ));
    }

    // Extract <style> section
    let style_re =
        Regex::new(r"(?si)<style[^>]*>(.*?)</style>").map_err(|e| format!("Regex error: {}", e))?;
    if let Some(cap) = style_re.captures(content) {
        let style_content = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let line_count = style_content.lines().count();
        let is_scoped = content.contains("scoped");
        parts.push(format!("Style: {} lines, scoped={}", line_count, is_scoped));
    }

    parts.push(format!("Total lines: {}", content.lines().count()));

    Ok(parts.join("\n"))
}

// ── Rust File Summarizer ─────────────────────────────────────────

fn summarize_rust(content: &str) -> Result<String, String> {
    let mut parts = Vec::new();

    let line_count = content.lines().count();

    // Extract fn signatures
    let fn_re =
        Regex::new(r"(?m)^\s*(pub\s+)?(async\s+)?fn\s+(\w+)\s*\(([^)]*)\)\s*(->\s*([^{]+))?")
            .map_err(|e| format!("Regex error: {}", e))?;
    let fns: Vec<String> = fn_re
        .captures_iter(content)
        .map(|cap| {
            let name = cap.get(3).map(|m| m.as_str()).unwrap_or("unknown");
            let params = cap.get(4).map(|m| m.as_str()).unwrap_or("");
            let ret = cap.get(6).map(|m| m.as_str().trim()).unwrap_or("()");
            let is_pub = cap.get(1).is_some();
            let is_async = cap.get(2).is_some();
            format!(
                "{}{}fn {}({}) -> {}",
                if is_pub { "pub " } else { "" },
                if is_async { "async " } else { "" },
                name,
                params,
                ret
            )
        })
        .collect();
    parts.push(format!("Functions ({}): {}", fns.len(), fns.join(", ")));

    // Extract struct definitions
    let struct_re = Regex::new(r"(?m)^\s*(pub\s+)?struct\s+(\w+)")
        .map_err(|e| format!("Regex error: {}", e))?;
    let structs: Vec<&str> = struct_re
        .captures_iter(content)
        .filter_map(|cap| cap.get(2).map(|m| m.as_str()))
        .collect();
    if !structs.is_empty() {
        parts.push(format!("Structs: {}", structs.join(", ")));
    }

    // Extract enum definitions
    let enum_re =
        Regex::new(r"(?m)^\s*(pub\s+)?enum\s+(\w+)").map_err(|e| format!("Regex error: {}", e))?;
    let enums: Vec<&str> = enum_re
        .captures_iter(content)
        .filter_map(|cap| cap.get(2).map(|m| m.as_str()))
        .collect();
    if !enums.is_empty() {
        parts.push(format!("Enums: {}", enums.join(", ")));
    }

    // Extract impl blocks
    let impl_re = Regex::new(r"(?m)^\s*(pub\s+)?(unsafe\s+)?impl(\s+<[^>]*>)?\s+(\w+)")
        .map_err(|e| format!("Regex error: {}", e))?;
    let impls: Vec<&str> = impl_re
        .captures_iter(content)
        .filter_map(|cap| cap.get(4).map(|m| m.as_str()))
        .collect();
    if !impls.is_empty() {
        parts.push(format!("Impls: {}", impls.join(", ")));
    }

    // Extract use statements
    let use_re =
        Regex::new(r"(?m)^\s*use\s+([^;]+);").map_err(|e| format!("Regex error: {}", e))?;
    let uses: Vec<&str> = use_re
        .captures_iter(content)
        .filter_map(|cap| cap.get(1).map(|m| m.as_str()))
        .collect();
    if !uses.is_empty() {
        parts.push(format!(
            "Uses ({}): {}...",
            uses.len(),
            uses[..uses.len().min(5)].join(", ")
        ));
    }

    // Extract mod declarations
    let mod_re =
        Regex::new(r"(?m)^\s*(pub\s+)?mod\s+(\w+)").map_err(|e| format!("Regex error: {}", e))?;
    let mods: Vec<&str> = mod_re
        .captures_iter(content)
        .filter_map(|cap| cap.get(2).map(|m| m.as_str()))
        .collect();
    if !mods.is_empty() {
        parts.push(format!("Sub-modules: {}", mods.join(", ")));
    }

    // Extract derive macros on types
    let derive_re =
        Regex::new(r"#\[derive\(([^)]+)\)\]").map_err(|e| format!("Regex error: {}", e))?;
    let derives: Vec<&str> = derive_re
        .captures_iter(content)
        .filter_map(|cap| cap.get(1).map(|m| m.as_str()))
        .collect();
    if !derives.is_empty() {
        let all_derives: Vec<&str> = derives
            .iter()
            .flat_map(|d| d.split(',').map(|s| s.trim()))
            .collect();
        parts.push(format!("Derives: {}", all_derives.join(", ")));
    }

    parts.push(format!("Total lines: {}", line_count));

    Ok(parts.join("\n"))
}

// ── TypeScript/JavaScript Summarizer ─────────────────────────────

fn summarize_typescript(content: &str) -> Result<String, String> {
    let mut parts = Vec::new();
    let line_count = content.lines().count();

    // Extract function/arrow function declarations
    let fn_re = Regex::new(r"(?m)^\s*(export\s+)?(async\s+)?function\s+(\w+)\s*\([^)]*\)")
        .map_err(|e| format!("Regex error: {}", e))?;
    let fns: Vec<&str> = fn_re
        .captures_iter(content)
        .filter_map(|cap| cap.get(3).map(|m| m.as_str()))
        .collect();
    if !fns.is_empty() {
        parts.push(format!("Functions: {}", fns.join(", ")));
    }

    // Extract export declarations
    let export_re = Regex::new(
        r"(?m)^\s*export\s+(default\s+)?(const|let|var|function|class|interface|type)\s+(\w+)",
    )
    .map_err(|e| format!("Regex error: {}", e))?;
    let exports: Vec<&str> = export_re
        .captures_iter(content)
        .filter_map(|cap| cap.get(3).map(|m| m.as_str()))
        .collect();
    if !exports.is_empty() {
        parts.push(format!("Exports: {}", exports.join(", ")));
    }

    // Extract import statements
    let import_re =
        Regex::new(r"(?m)^\s*import\s+.*$").map_err(|e| format!("Regex error: {}", e))?;
    let imports: Vec<&str> = import_re
        .find_iter(content)
        .map(|m| m.as_str().trim())
        .collect();
    parts.push(format!("Imports ({})", imports.len()));

    parts.push(format!("Total lines: {}", line_count));

    Ok(parts.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_hash() {
        let hash = compute_file_hash("Cargo.toml");
        assert!(hash.is_ok());
        assert_eq!(hash.unwrap().len(), 32); // MD5 hex is 32 chars
    }

    #[test]
    fn test_summarize_vue_empty() {
        let result = summarize_vue("<template><div></div></template>");
        assert!(result.is_ok());
        let summary = result.unwrap();
        assert!(summary.contains("Template:"));
    }

    #[test]
    fn test_summarize_rust_simple() {
        let code = r#"
use std::collections::HashMap;

pub struct MyStruct {
    pub field: String,
}

fn do_thing(x: i32) -> bool {
    true
}
"#;
        let result = summarize_rust(code);
        assert!(result.is_ok());
        let summary = result.unwrap();
        assert!(summary.contains("fn do_thing"));
        assert!(summary.contains("MyStruct"));
    }
}
