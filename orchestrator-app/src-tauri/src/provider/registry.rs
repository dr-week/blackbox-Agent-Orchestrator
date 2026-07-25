use crate::provider::error::{ErrorCategory, ProviderError};
use crate::provider::types::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Thread-safe registry of AI providers.
pub struct ProviderRegistry {
    providers: Arc<RwLock<HashMap<String, Box<dyn AiProvider>>>>,
    configs: Arc<RwLock<HashMap<String, ProviderConfig>>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self {
            providers: Arc::new(RwLock::new(HashMap::new())),
            configs: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a provider instance.
    pub async fn register(&self, provider: Box<dyn AiProvider>, config: ProviderConfig) {
        let id = provider.id().to_string();
        let mut providers = self.providers.write().await;
        providers.insert(id.clone(), provider);
        let mut configs = self.configs.write().await;
        configs.insert(id, config);
    }

    /// Unregister a provider by ID.
    pub async fn unregister(&self, provider_id: &str) {
        let mut providers = self.providers.write().await;
        providers.remove(provider_id);
        let mut configs = self.configs.write().await;
        configs.remove(provider_id);
    }

    /// Get a provider by ID.
    pub async fn get(&self, provider_id: &str) -> Option<Box<dyn AiProvider>> {
        let providers = self.providers.read().await;
        // We need to return a clone via the trait. For now, return None as a
        // workaround — callers should use execute_on_provider or get_ref
        drop(providers);
        None
    }

    /// Execute a request on a specific provider.
    pub async fn execute_on_provider(
        &self,
        provider_id: &str,
        request: AgentRequest,
    ) -> Result<AgentResponse, ProviderError> {
        let providers = self.providers.read().await;
        let provider = providers.get(provider_id).ok_or_else(|| {
            ProviderError::new(
                provider_id,
                ErrorCategory::InvalidRequest,
                "Provider not found in registry",
            )
        })?;
        provider.execute(request).await
    }

    /// Execute with fallback support.
    pub async fn execute_with_fallback(
        &self,
        primary_id: &str,
        mut request: AgentRequest,
        policy: &ProviderPolicy,
    ) -> Result<AgentResponse, ProviderError> {
        let mut last_error: Option<ProviderError> = None;

        // Try primary with retries
        let mut attempt = 0;
        while attempt <= policy.retry_count {
            let providers = self.providers.read().await;
            if let Some(provider) = providers.get(primary_id) {
                match provider.execute(request.clone()).await {
                    Ok(response) => return Ok(response),
                    Err(e) => {
                        if !e.retryable {
                            last_error = Some(e);
                            break;
                        }
                        last_error = Some(e);
                        // Exponential backoff
                        let delay = Duration::from_millis(1000 * (2u64.pow(attempt as u32)));
                        tokio::time::sleep(delay).await;
                    }
                }
            } else {
                last_error = Some(ProviderError::new(
                    primary_id,
                    ErrorCategory::InvalidRequest,
                    "Primary provider not found",
                ));
                break;
            }
            attempt += 1;
        }

        // Try fallbacks
        for fallback_id in &policy.fallback_provider_ids {
            let providers = self.providers.read().await;
            if let Some(provider) = providers.get(fallback_id) {
                match provider.execute(request.clone()).await {
                    Ok(response) => return Ok(response),
                    Err(e) => {
                        last_error = Some(e);
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            ProviderError::new(
                primary_id,
                ErrorCategory::ProviderUnavailable,
                "All providers exhausted",
            )
        }))
    }

    /// Stream from a specific provider.
    pub async fn stream_on_provider(
        &self,
        provider_id: &str,
        request: AgentRequest,
        sender: AgentEventSender,
    ) -> Result<(), ProviderError> {
        let providers = self.providers.read().await;
        let provider = providers.get(provider_id).ok_or_else(|| {
            ProviderError::new(
                provider_id,
                ErrorCategory::InvalidRequest,
                "Provider not found",
            )
        })?;
        provider.stream(request, sender).await
    }

    /// Run health check on all registered providers.
    pub async fn health_check_all(&self) -> Vec<ProviderHealth> {
        let providers = self.providers.read().await;
        let mut results = Vec::new();
        for provider in providers.values() {
            match provider.health_check().await {
                Ok(health) => results.push(health),
                Err(e) => results.push(ProviderHealth {
                    provider_id: provider.id().to_string(),
                    status: HealthStatus::Unhealthy,
                    latency_ms: None,
                    message: format!("Health check error: {}", e),
                    last_checked: chrono_or_default(),
                }),
            }
        }
        results
    }

    /// List all registered provider IDs.
    pub async fn list_providers(&self) -> Vec<String> {
        let providers = self.providers.read().await;
        providers.keys().cloned().collect()
    }

    /// List all registered provider IDs with their types.
    pub async fn list_providers_with_types(&self) -> Vec<(String, ProviderType)> {
        let providers = self.providers.read().await;
        providers
            .iter()
            .map(|(id, p)| (id.clone(), p.provider_type()))
            .collect()
    }

    /// Get a provider config by ID.
    pub async fn get_config(&self, provider_id: &str) -> Option<ProviderConfig> {
        let configs = self.configs.read().await;
        configs.get(provider_id).cloned()
    }

    /// Get all provider configs.
    pub async fn list_configs(&self) -> Vec<ProviderConfig> {
        let configs = self.configs.read().await;
        configs.values().cloned().collect()
    }

    /// Check if a provider exists.
    pub async fn has_provider(&self, provider_id: &str) -> bool {
        let providers = self.providers.read().await;
        providers.contains_key(provider_id)
    }
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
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

use std::time::Duration;

