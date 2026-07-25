use crate::provider::error::{ErrorCategory, ProviderError};
use crate::provider::types::*;
use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;
use std::time::Instant;
use tokio::sync::mpsc;
use tokio::time::{timeout, Duration};

pub struct OllamaProvider {
    id: String,
    base_url: String,
    model: String,
    client: Client,
}

impl OllamaProvider {
    pub fn new(
        id: impl Into<String>,
        base_url: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            model: model.into(),
            client: Client::new(),
        }
    }

    fn chat_url(&self) -> String {
        format!("{}/api/chat", self.base_url)
    }

    fn tags_url(&self) -> String {
        format!("{}/api/tags", self.base_url)
    }
}

#[async_trait]
impl AiProvider for OllamaProvider {
    fn id(&self) -> &str {
        &self.id
    }

    fn provider_type(&self) -> ProviderType {
        ProviderType::Ollama
    }

    async fn health_check(&self) -> Result<ProviderHealth, ProviderError> {
        let start = Instant::now();

        match self.client.get(self.tags_url()).send().await {
            Ok(resp) => {
                let latency = start.elapsed().as_millis() as u64;
                let (status, message) = if resp.status().is_success() {
                    let body: serde_json::Value = resp.json().await.unwrap_or_default();
                    let models = body["models"].as_array().map(|a| a.len()).unwrap_or(0);
                    (
                        HealthStatus::Healthy,
                        format!("{} models available", models),
                    )
                } else {
                    (HealthStatus::Unhealthy, format!("HTTP {}", resp.status()))
                };
                Ok(ProviderHealth {
                    provider_id: self.id.clone(),
                    status,
                    latency_ms: Some(latency),
                    message,
                    last_checked: chrono_or_default(),
                })
            }
            Err(e) => Ok(ProviderHealth {
                provider_id: self.id.clone(),
                status: HealthStatus::Unhealthy,
                latency_ms: None,
                message: format!("Connection error: {}", e),
                last_checked: chrono_or_default(),
            }),
        }
    }

    async fn execute(&self, request: AgentRequest) -> Result<AgentResponse, ProviderError> {
        let url = self.chat_url();

        let mut ollama_messages: Vec<serde_json::Value> = Vec::new();

        if !request.system_prompt.is_empty() {
            ollama_messages.push(json!({
                "role": "system",
                "content": request.system_prompt
            }));
        }

        for msg in &request.messages {
            ollama_messages.push(json!({
                "role": msg.role,
                "content": msg.content
            }));
        }

        let payload = json!({
            "model": self.model,
            "messages": ollama_messages,
            "stream": false,
            "options": {
                "temperature": request.temperature.unwrap_or(0.2),
                "num_predict": request.max_output_tokens.unwrap_or(8192),
            }
        });

        let duration = Duration::from_secs(request.timeout_seconds);
        let result = timeout(duration, self.client.post(&url).json(&payload).send()).await;

        match result {
            Ok(Ok(resp)) => {
                let status = resp.status();
                let body: serde_json::Value = resp.json().await.map_err(|e| {
                    ProviderError::new(&self.id, ErrorCategory::Parse, format!("JSON parse: {}", e))
                })?;

                if !status.is_success() {
                    return Err(ProviderError::new(
                        &self.id,
                        ErrorCategory::ProviderUnavailable,
                        format!("HTTP {}", status),
                    )
                    .with_status(status.as_u16()));
                }

                let content = body["message"]["content"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();

                let usage = TokenUsage {
                    prompt_tokens: body["prompt_eval_count"].as_u64().unwrap_or(0) as u32,
                    completion_tokens: body["eval_count"].as_u64().unwrap_or(0) as u32,
                    total_tokens: (body["prompt_eval_count"].as_u64().unwrap_or(0)
                        + body["eval_count"].as_u64().unwrap_or(0))
                        as u32,
                };

                Ok(AgentResponse {
                    agent_id: request.agent_id,
                    task_id: request.task_id,
                    content,
                    model: self.model.clone(),
                    usage: Some(usage),
                    tool_calls: vec![],
                    finish_reason: "stop".to_string(),
                })
            }
            Ok(Err(e)) => Err(ProviderError::new(
                &self.id,
                ErrorCategory::Network,
                format!("HTTP error: {}", e),
            )),
            Err(_) => Err(ProviderError::new(
                &self.id,
                ErrorCategory::Timeout,
                format!("Request timed out after {}s", request.timeout_seconds),
            )),
        }
    }

    async fn stream(
        &self,
        request: AgentRequest,
        sender: AgentEventSender,
    ) -> Result<(), ProviderError> {
        let url = self.chat_url();

        let mut ollama_messages: Vec<serde_json::Value> = Vec::new();
        if !request.system_prompt.is_empty() {
            ollama_messages.push(json!({
                "role": "system",
                "content": request.system_prompt
            }));
        }
        for msg in &request.messages {
            ollama_messages.push(json!({
                "role": msg.role,
                "content": msg.content
            }));
        }

        let payload = json!({
            "model": self.model,
            "messages": ollama_messages,
            "stream": true,
            "options": {
                "temperature": request.temperature.unwrap_or(0.2),
            }
        });

        let duration = Duration::from_secs(request.timeout_seconds);
        let result = timeout(duration, self.client.post(&url).json(&payload).send()).await;

        match result {
            Ok(Ok(resp)) => {
                if !resp.status().is_success() {
                    let err = ProviderError::new(
                        &self.id,
                        ErrorCategory::ProviderUnavailable,
                        format!("HTTP {}", resp.status()),
                    );
                    let _ = sender
                        .send(AgentEvent {
                            agent_id: request.agent_id.clone(),
                            event_type: AgentEventType::Error,
                            delta: None,
                            tool_call: None,
                            error: Some(err),
                            finished: true,
                        })
                        .await;
                    return Ok(());
                }

                let bytes = resp.bytes().await.map_err(|e| {
                    ProviderError::new(&self.id, ErrorCategory::Parse, format!("Read error: {}", e))
                })?;

                let text = String::from_utf8_lossy(&bytes);
                for line in text.lines() {
                    if line.trim().is_empty() {
                        continue;
                    }
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(line) {
                        if val["done"].as_bool().unwrap_or(false) {
                            let _ = sender
                                .send(AgentEvent {
                                    agent_id: request.agent_id.clone(),
                                    event_type: AgentEventType::Done,
                                    delta: None,
                                    tool_call: None,
                                    error: None,
                                    finished: true,
                                })
                                .await;
                            break;
                        }
                        if let Some(delta) = val["message"]["content"].as_str() {
                            let _ = sender
                                .send(AgentEvent {
                                    agent_id: request.agent_id.clone(),
                                    event_type: AgentEventType::Chunk,
                                    delta: Some(delta.to_string()),
                                    tool_call: None,
                                    error: None,
                                    finished: false,
                                })
                                .await;
                        }
                    }
                }

                Ok(())
            }
            Ok(Err(e)) => Err(ProviderError::new(
                &self.id,
                ErrorCategory::Network,
                format!("Stream error: {}", e),
            )),
            Err(_) => Err(ProviderError::new(
                &self.id,
                ErrorCategory::Timeout,
                format!("Stream timed out after {}s", request.timeout_seconds),
            )),
        }
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            supports_streaming: true,
            supports_function_calling: false,
            supports_tool_use: false,
            supports_structured_output: false,
            max_tokens: 4096,
            max_parallel_requests: 1,
        }
    }
}

fn chrono_or_default() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .to_string()
}
