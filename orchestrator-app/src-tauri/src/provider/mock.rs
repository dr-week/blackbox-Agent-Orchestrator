use crate::provider::error::{ErrorCategory, ProviderError};
use crate::provider::types::*;
use async_trait::async_trait;
use std::time::Instant;
use tokio::sync::mpsc;

pub struct MockProvider {
    id: String,
    model: String,
    fail_health: bool,
    fail_execute: bool,
    latency_ms: u64,
}

impl MockProvider {
    pub fn new(id: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            model: model.into(),
            fail_health: false,
            fail_execute: false,
            latency_ms: 50,
        }
    }

    pub fn with_fail_health(mut self, fail: bool) -> Self {
        self.fail_health = fail;
        self
    }

    pub fn with_fail_execute(mut self, fail: bool) -> Self {
        self.fail_execute = fail;
        self
    }

    pub fn with_latency(mut self, ms: u64) -> Self {
        self.latency_ms = ms;
        self
    }
}

#[async_trait]
impl AiProvider for MockProvider {
    fn id(&self) -> &str {
        &self.id
    }

    fn provider_type(&self) -> ProviderType {
        ProviderType::Mock
    }

    async fn health_check(&self) -> Result<ProviderHealth, ProviderError> {
        // Simulate latency
        tokio::time::sleep(tokio::time::Duration::from_millis(self.latency_ms)).await;

        if self.fail_health {
            return Ok(ProviderHealth {
                provider_id: self.id.clone(),
                status: HealthStatus::Unhealthy,
                latency_ms: Some(self.latency_ms),
                message: "Mock health failure".to_string(),
                last_checked: chrono_or_default(),
            });
        }

        Ok(ProviderHealth {
            provider_id: self.id.clone(),
            status: HealthStatus::Healthy,
            latency_ms: Some(self.latency_ms),
            message: "Mock provider healthy".to_string(),
            last_checked: chrono_or_default(),
        })
    }

    async fn execute(&self, request: AgentRequest) -> Result<AgentResponse, ProviderError> {
        // Simulate latency
        tokio::time::sleep(tokio::time::Duration::from_millis(self.latency_ms)).await;

        if self.fail_execute {
            return Err(ProviderError::new(
                &self.id,
                ErrorCategory::Internal,
                "Mock execution failure",
            ));
        }

        let mock_response = format!(
            "Mock response for agent '{}', task '{}'.\nSystem prompt: {}\nUser messages: {}\nModel: {}",
            request.agent_id,
            request.task_id,
            &request.system_prompt[..request.system_prompt.len().min(100)],
            request.messages.len(),
            self.model,
        );

        Ok(AgentResponse {
            agent_id: request.agent_id,
            task_id: request.task_id,
            content: mock_response,
            model: self.model.clone(),
            usage: Some(TokenUsage {
                prompt_tokens: 100,
                completion_tokens: 50,
                total_tokens: 150,
            }),
            tool_calls: vec![],
            finish_reason: "stop".to_string(),
        })
    }

    async fn stream(
        &self,
        request: AgentRequest,
        sender: AgentEventSender,
    ) -> Result<(), ProviderError> {
        let agent_msg = format!("agent '{}'", request.agent_id);
        let chunks = vec![
            "Mock streaming ".to_string(),
            "response for ".to_string(),
            agent_msg,
            ". Chunked ".to_string(),
            "output.".to_string(),
        ];

        for chunk in chunks {
            tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            let _ = sender
                .send(AgentEvent {
                    agent_id: request.agent_id.clone(),
                    event_type: AgentEventType::Chunk,
                    delta: Some(chunk.to_string()),
                    tool_call: None,
                    error: None,
                    finished: false,
                })
                .await;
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

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            supports_streaming: true,
            supports_function_calling: true,
            supports_tool_use: true,
            supports_structured_output: true,
            max_tokens: 4096,
            max_parallel_requests: 10,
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
