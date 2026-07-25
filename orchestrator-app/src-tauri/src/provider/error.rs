use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderError {
    pub provider_id: String,
    pub category: ErrorCategory,
    pub message: String,
    pub retryable: bool,
    pub status_code: Option<u16>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCategory {
    Network,
    Authentication,
    RateLimit,
    Timeout,
    Parse,
    ProviderUnavailable,
    InvalidRequest,
    Internal,
}

impl ProviderError {
    pub fn new(
        provider_id: impl Into<String>,
        category: ErrorCategory,
        message: impl Into<String>,
    ) -> Self {
        let retryable = matches!(
            category,
            ErrorCategory::Network
                | ErrorCategory::RateLimit
                | ErrorCategory::Timeout
                | ErrorCategory::ProviderUnavailable
        );
        Self {
            provider_id: provider_id.into(),
            category,
            message: message.into(),
            retryable,
            status_code: None,
        }
    }

    pub fn with_status(mut self, code: u16) -> Self {
        self.status_code = Some(code);
        self
    }
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {:?}: {}",
            self.provider_id, self.category, self.message
        )
    }
}

impl std::error::Error for ProviderError {}
