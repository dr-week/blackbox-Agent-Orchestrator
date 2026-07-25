use crate::provider::error::ProviderError;
use serde::{Deserialize, Serialize};
use std::fmt;
use tokio::sync::mpsc;

// ── Provider Identification ──────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ProviderType {
    Gemini,
    OpenAI,
    Ollama,
    Mock,
    OpenRouter,
    Anthropic,
    XAI,
    Groq,
}

impl fmt::Display for ProviderType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProviderType::Gemini => write!(f, "gemini"),
            ProviderType::OpenAI => write!(f, "openai"),
            ProviderType::Ollama => write!(f, "ollama"),
            ProviderType::Mock => write!(f, "mock"),
            ProviderType::OpenRouter => write!(f, "openrouter"),
            ProviderType::Anthropic => write!(f, "anthropic"),
            ProviderType::XAI => write!(f, "xai"),
            ProviderType::Groq => write!(f, "groq"),
        }
    }
}

impl std::str::FromStr for ProviderType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "gemini" => Ok(ProviderType::Gemini),
            "openai" => Ok(ProviderType::OpenAI),
            "ollama" => Ok(ProviderType::Ollama),
            "mock" => Ok(ProviderType::Mock),
            "openrouter" => Ok(ProviderType::OpenRouter),
            "anthropic" => Ok(ProviderType::Anthropic),
            "xai" => Ok(ProviderType::XAI),
            "groq" => Ok(ProviderType::Groq),
            _ => Err(format!("Unknown provider type: {}", s)),
        }
    }
}

// ── Provider Capabilities ────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderCapabilities {
    pub supports_streaming: bool,
    pub supports_function_calling: bool,
    pub supports_tool_use: bool,
    pub supports_structured_output: bool,
    pub max_tokens: u32,
    pub max_parallel_requests: usize,
}

impl Default for ProviderCapabilities {
    fn default() -> Self {
        Self {
            supports_streaming: false,
            supports_function_calling: false,
            supports_tool_use: false,
            supports_structured_output: false,
            max_tokens: 8192,
            max_parallel_requests: 1,
        }
    }
}

// ── Provider Health ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderHealth {
    pub provider_id: String,
    pub status: HealthStatus,
    pub latency_ms: Option<u64>,
    pub message: String,
    pub last_checked: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

impl fmt::Display for HealthStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HealthStatus::Healthy => write!(f, "healthy"),
            HealthStatus::Degraded => write!(f, "degraded"),
            HealthStatus::Unhealthy => write!(f, "unhealthy"),
        }
    }
}

// ── Response Format ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ResponseFormat {
    Text,
    Json,
    ToolCalls,
}

impl Default for ResponseFormat {
    fn default() -> Self {
        ResponseFormat::Text
    }
}

// ── Agent Messages ───────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentMessage {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCall {
    pub id: String,
    pub function: ToolFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolFunction {
    pub name: String,
    pub arguments: serde_json::Value,
}

// ── Tool Definition ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

// ── Agent Request / Response ─────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRequest {
    pub agent_id: String,
    pub task_id: String,
    pub model: String,
    pub system_prompt: String,
    pub messages: Vec<AgentMessage>,
    #[serde(default)]
    pub tools: Vec<ToolDefinition>,
    pub temperature: Option<f32>,
    pub max_output_tokens: Option<u32>,
    #[serde(default)]
    pub response_format: ResponseFormat,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

fn default_timeout() -> u64 {
    180
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentResponse {
    pub agent_id: String,
    pub task_id: String,
    pub content: String,
    pub model: String,
    pub usage: Option<TokenUsage>,
    pub tool_calls: Vec<ToolCall>,
    pub finish_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

// ── Agent Event (for streaming) ──────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentEvent {
    pub agent_id: String,
    pub event_type: AgentEventType,
    pub delta: Option<String>,
    pub tool_call: Option<ToolCall>,
    pub error: Option<ProviderError>,
    pub finished: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentEventType {
    Chunk,
    ToolCallStart,
    ToolCallEnd,
    Error,
    Done,
}

pub type AgentEventSender = mpsc::Sender<AgentEvent>;

// ── Provider Policy (cost & usage limits) ────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderPolicy {
    pub max_requests_per_task: u32,
    pub max_tokens_per_task: u64,
    pub max_cost_per_task_usd: Option<f64>,
    pub max_parallel_requests: usize,
    pub retry_count: u8,
    pub timeout_seconds: u64,
    pub fallback_provider_ids: Vec<String>,
}

impl Default for ProviderPolicy {
    fn default() -> Self {
        Self {
            max_requests_per_task: 30,
            max_tokens_per_task: 100_000,
            max_cost_per_task_usd: None,
            max_parallel_requests: 4,
            retry_count: 2,
            timeout_seconds: 180,
            fallback_provider_ids: vec![],
        }
    }
}

// ── Provider Config (persisted to DB) ────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConfig {
    pub id: String,
    pub provider_type: ProviderType,
    pub name: String,
    pub base_url: Option<String>,
    pub model: String,
    pub api_key_encrypted: Option<String>,
    pub configuration_json: serde_json::Value,
    pub enabled: bool,
    pub created_at: String,
    pub updated_at: String,
}

// ── AiProvider Trait ─────────────────────────────────────────────

#[async_trait::async_trait]
pub trait AiProvider: Send + Sync {
    /// Unique identifier for this provider instance
    fn id(&self) -> &str;

    /// Provider type (Gemini, OpenAI, etc.)
    fn provider_type(&self) -> ProviderType;

    /// Check provider connectivity and health
    async fn health_check(&self) -> Result<ProviderHealth, ProviderError>;

    /// Execute a request and return a response
    async fn execute(&self, request: AgentRequest) -> Result<AgentResponse, ProviderError>;

    /// Execute a request with streaming results
    async fn stream(
        &self,
        request: AgentRequest,
        sender: AgentEventSender,
    ) -> Result<(), ProviderError>;

    /// Return the provider's capabilities
    fn capabilities(&self) -> ProviderCapabilities;
}

