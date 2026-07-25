use crate::provider::error::{ErrorCategory, ProviderError};
use crate::provider::types::*;
use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;
use std::time::Instant;
use tokio::sync::mpsc;
use tokio::time::{timeout, Duration};

pub struct GeminiProvider {
    id: String,
    api_key: String,
    model: String,
    base_url: String,
    client: Client,
}

impl GeminiProvider {
    pub fn new(
        id: impl Into<String>,
        api_key: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            api_key: api_key.into(),
            model: model.into(),
            base_url: "https://generativelanguage.googleapis.com/v1beta".to_string(),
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

    fn generate_url(&self, streaming: bool) -> String {
        let action = if streaming {
            "streamGenerateContent"
        } else {
            "generateContent"
        };
        format!(
            "{}/models/{}:{}?key={}",
            self.base_url, self.model, action, self.api_key
        )
    }
}

#[async_trait]
impl AiProvider for GeminiProvider {
    fn id(&self) -> &str {
        &self.id
    }

    fn provider_type(&self) -> ProviderType {
        ProviderType::Gemini
    }

    async fn health_check(&self) -> Result<ProviderHealth, ProviderError> {
        let start = Instant::now();
        let url = format!(
            "{}/models/{}?key={}",
            self.base_url, self.model, self.api_key
        );

        match self.client.get(&url).send().await {
            Ok(resp) => {
                let latency = start.elapsed().as_millis() as u64;
                let status = if resp.status().is_success() {
                    HealthStatus::Healthy
                } else if resp.status().is_server_error() {
                    HealthStatus::Degraded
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
        let url = self.generate_url(false);

        let contents = build_gemini_contents(&request.messages);
        let system_instruction = if !request.system_prompt.is_empty() {
            Some(json!({
                "parts": [{"text": request.system_prompt}]
            }))
        } else {
            None
        };

        let mut payload = json!({
            "contents": contents,
            "generationConfig": {
                "temperature": request.temperature.unwrap_or(0.2),
                "maxOutputTokens": request.max_output_tokens.unwrap_or(8192),
            }
        });

        if let Some(si) = system_instruction {
            payload["systemInstruction"] = si;
        }

        if !request.tools.is_empty() {
            let tools: Vec<serde_json::Value> = request
                .tools
                .iter()
                .map(|t| {
                    json!({
                        "functionDeclarations": [{
                            "name": t.name,
                            "description": t.description,
                            "parameters": t.input_schema
                        }]
                    })
                })
                .collect();
            payload["tools"] = json!(tools);
        }

        let duration = Duration::from_secs(request.timeout_seconds);
        let result = timeout(duration, self.client.post(&url).json(&payload).send()).await;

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

                let candidate = &body["candidates"][0];
                let content = candidate["content"]["parts"][0]["text"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();

                let finish_reason = candidate["finishReason"]
                    .as_str()
                    .unwrap_or("STOP")
                    .to_string();

                let usage = body["usageMetadata"].as_object().map(|u| TokenUsage {
                    prompt_tokens: u["promptTokenCount"].as_u64().unwrap_or(0) as u32,
                    completion_tokens: u["candidatesTokenCount"].as_u64().unwrap_or(0) as u32,
                    total_tokens: u["totalTokenCount"].as_u64().unwrap_or(0) as u32,
                });

                Ok(AgentResponse {
                    agent_id: request.agent_id,
                    task_id: request.task_id,
                    content,
                    model: self.model.clone(),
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
        let url = self.generate_url(true);

        let contents = build_gemini_contents(&request.messages);
        let payload = json!({
            "contents": contents,
            "generationConfig": {
                "temperature": request.temperature.unwrap_or(0.2),
                "maxOutputTokens": request.max_output_tokens.unwrap_or(8192),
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

                // Parse SSE stream
                let text = String::from_utf8_lossy(&bytes);
                for line in text.lines() {
                    if let Some(data) = line.strip_prefix("data: ") {
                        if data == "[DONE]" {
                            break;
                        }
                        if let Ok(val) = serde_json::from_str::<serde_json::Value>(data) {
                            if let Some(text_chunk) =
                                val["candidates"][0]["content"]["parts"][0]["text"].as_str()
                            {
                                let _ = sender
                                    .send(AgentEvent {
                                        agent_id: request.agent_id.clone(),
                                        event_type: AgentEventType::Chunk,
                                        delta: Some(text_chunk.to_string()),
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
            max_tokens: 8192,
            max_parallel_requests: 4,
        }
    }
}

fn build_gemini_contents(messages: &[AgentMessage]) -> Vec<serde_json::Value> {
    let mut contents = Vec::new();
    for msg in messages {
        let role = match msg.role.as_str() {
            "assistant" => "model",
            "system" => "user", // system goes to systemInstruction instead
            _ => "user",
        };
        contents.push(json!({
            "role": role,
            "parts": [{"text": msg.content}]
        }));
    }
    contents
}

fn chrono_or_default() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .to_string()
}
