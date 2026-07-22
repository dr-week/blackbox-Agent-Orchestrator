use serde::{Deserialize, Serialize};

/// Full payload sent to the VS Code WebSocket bridge, bundling
/// the Stitch-generated HTML layout with the Gemini logic plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrchestratorPayload {
    pub goal: String,
    pub html_layout: String,
    pub logic_plan: String,
    pub timestamp: u64,
    #[serde(default)]
    pub patch_format: bool,
    #[serde(default)]
    pub multi_agent_config: Option<MultiAgentConfig>,
}

/// Payload emitted to the Vue frontend HUD as a `pipeline-log` event
/// so the user can see live stage transitions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineLogPayload {
    pub stage: String,
    pub message: String,
}

/// Configuration for multi-agent dispatch with chairman evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiAgentConfig {
    pub enabled: bool,
    pub models: Vec<String>,
    pub chairman_model: String,
    #[serde(default = "default_max_candidates")]
    pub max_candidates: u8,
}

fn default_max_candidates() -> u8 {
    3
}

impl Default for MultiAgentConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            models: vec![],
            chairman_model: String::new(),
            max_candidates: 3,
        }
    }
}

/// Represents a unified diff patch (standard format).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedPatch {
    pub old_file: String,
    pub new_file: String,
    pub hunks: Vec<PatchHunk>,
}

/// A single hunk in a unified diff patch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchHunk {
    pub old_start: u32,
    pub old_count: u32,
    pub new_start: u32,
    pub new_count: u32,
    pub context_before: Vec<String>,
    pub changes: Vec<String>,
    pub context_after: Vec<String>,
}

