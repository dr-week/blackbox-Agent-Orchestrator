use crate::provider::error::{ErrorCategory, ProviderError};
use crate::provider::types::*;
use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;
use std::time::Instant;
use tokio::sync::mpsc;
use tokio::time::{timeout, Duration};

pub struct OpenAIProvider {
    id: String,
    api_key: String,
    model: String,
    base_url: String,
    client: Client,
}

impl OpenAIProvider {
    pub fn new(
        id: impl Into<String>,
        api_key: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            api_key: api_key.into(),
            model: model.into(),
            base_url: "https://api.openai.com/v1".to_string(),
            client: Client::new(),
        }
    }

    pub fn with_base_url(
        id: impl Into<String>,
        api_key: impl Into<String>,
        model: impl Into<String>,
        base_url: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            api_key: api_key.into(),
            model: model.into(),
            base_url: base_url.into(),
            client: Client::new(),
        }
    }

    fn chat_url(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }
}

#[async_trait]
impl AiProvider for OpenAIProvider {
    fn id(&self) -> &str {
        &self.id
    }

    fn provider_type(&self) -> ProviderType {
        ProviderType::OpenAI
    }

    async fn health_check(&self) -> Result<ProviderHealth, ProviderError> {
        let start = Instant::now();
        let url = format!("{}/models", self.base_url);

        match self
            .client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
        {
            Ok(resp) => {
                let latency = start.elapsed().as_millis() as u64;
                let status = if resp.status().is_success() {
                    HealthStatus::Healthy
                } else {
                    HealthStatus::Unhealthy
                };
                Ok(ProviderHealth {
                    provider_id: self.id.clone(),
                    status,
                    latency_ms: Some(latency),
                    message: format!("HTTP {}", resp.status()),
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

        let mut openai_messages: Vec<serde_json::Value> = Vec::new();

        if !request.system_prompt.is_empty() {
            openai_messages.push(json!({
                "role": "system",
                "content": request.system_prompt
            }));
        }

        for msg in &request.messages {
            openai_messages.push(json!({
                "role": msg.role,
                "content": msg.content
            }));
        }

        let mut payload = json!({
            "model": request.model,
            "messages": openai_messages,
            "temperature": request.temperature.unwrap_or(0.2),
            "max_tokens": request.max_output_tokens.unwrap_or(8192),
        });

        if !request.tools.is_empty() {
            let tools: Vec<serde_json::Value> = request
                .tools
                .iter()
                .map(|t| {
                    json!({
                        "type": "function",
                        "function": {
                            "name": t.name,
                            "description": t.description,
                            "parameters": t.input_schema
                        }
                    })
                })
                .collect();
            payload["tools"] = json!(tools);
        }

        let duration = Duration::from_secs(request.timeout_seconds);
        let result = timeout(
            duration,
            self.client
                .post(&url)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(&payload)
                .send(),
        )
        .await;

        match result {
            Ok(Ok(resp)) => {
                let status = resp.status();
                let body: serde_json::Value = resp.json().await.map_err(|e| {
                    ProviderError::new(&self.id, ErrorCategory::Parse, format!("JSON parse: {}", e))
                })?;

                if !status.is_success() {
                    let err_msg = body["error"]["message"]
                        .as_str()
                        .unwrap_or("Unknown error")
                        .to_string();
                    let category = match status.as_u16() {
                        401 | 403 => ErrorCategory::Authentication,
                        429 => ErrorCategory::RateLimit,
                        500..=599 => ErrorCategory::ProviderUnavailable,
                        _ => ErrorCategory::InvalidRequest,
                    };
                    return Err(ProviderError::new(&self.id, category, err_msg)
                        .with_status(status.as_u16()));
                }

                let choice = &body["choices"][0];
                let message = &choice["message"];
                let content = message["content"].as_str().unwrap_or("").to_string();

                let finish_reason = choice["finish_reason"]
                    .as_str()
                    .unwrap_or("stop")
                    .to_string();

                let usage = body["usage"].as_object().map(|u| TokenUsage {
                    prompt_tokens: u["prompt_tokens"].as_u64().unwrap_or(0) as u32,
                    completion_tokens: u["completion_tokens"].as_u64().unwrap_or(0) as u32,
                    total_tokens: u["total_tokens"].as_u64().unwrap_or(0) as u32,
                });

                Ok(AgentResponse {
                    agent_id: request.agent_id,
                    task_id: request.task_id,
                    content,
                    model: request.model,
                    usage,
                    tool_calls: vec![],
                    finish_reason,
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

        let mut openai_messages: Vec<serde_json::Value> = Vec::new();
        if !request.system_prompt.is_empty() {
            openai_messages.push(json!({
                "role": "system",
                "content": request.system_prompt
            }));
        }
        for msg in &request.messages {
            openai_messages.push(json!({
                "role": msg.role,
                "content": msg.content
            }));
        }

        let payload = json!({
            "model": request.model,
            "messages": openai_messages,
            "temperature": request.temperature.unwrap_or(0.2),
            "max_tokens": request.max_output_tokens.unwrap_or(8192),
            "stream": true,
        });

        let duration = Duration::from_secs(request.timeout_seconds);
        let result = timeout(
            duration,
            self.client
                .post(&url)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(&payload)
                .send(),
        )
        .await;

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
                    if let Some(data) = line.strip_prefix("data: ") {
                        if data.trim() == "[DONE]" {
                            break;
                        }
                        if let Ok(val) = serde_json::from_str::<serde_json::Value>(data) {
                            if let Some(delta) = val["choices"][0]["delta"]["content"].as_str() {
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
                }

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
            supports_function_calling: true,
            supports_tool_use: true,
            supports_structured_output: true,
            max_tokens: 16384,
            max_parallel_requests: 4,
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
