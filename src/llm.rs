//! LLM completion trait — SDK-routed, not direct API.
//!
//! In amplihack, LLM calls go through agent SDKs (Claude Agent SDK, Copilot SDK),
//! not directly to provider APIs. This trait abstracts that routing.

use crate::message::Message;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Error type for LLM completion failures.
#[derive(Debug, thiserror::Error)]
pub enum CompletionError {
    #[error("no SDK available")]
    NoSdkAvailable,

    #[error("SDK query failed: {0}")]
    SdkError(String),

    #[error("completion timed out after {0}s")]
    Timeout(u64),
}

/// Parameters for a completion request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionRequest {
    pub messages: Vec<Message>,
    /// Model hint — actual model depends on the SDK session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Sampling temperature hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Max tokens hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
}

impl CompletionRequest {
    pub fn new(messages: Vec<Message>) -> Self {
        Self {
            messages,
            model: None,
            temperature: None,
            max_tokens: None,
        }
    }
}

/// Trait for SDK-routed LLM completion.
///
/// Implementations auto-detect the active launcher (Claude Code, Copilot CLI, etc.)
/// and route requests through the appropriate SDK. The SDK handles the actual API
/// communication — this trait does not call provider APIs directly.
#[async_trait]
pub trait LlmCompletion: Send + Sync {
    /// Send a completion request and return the response text.
    ///
    /// Returns an empty string on soft failures (fail-open behavior matching Python).
    async fn completion(&self, request: CompletionRequest) -> Result<String, CompletionError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_request_defaults() {
        let req = CompletionRequest::new(vec![Message::user("hello")]);
        assert!(req.model.is_none());
        assert!(req.temperature.is_none());
        assert!(req.max_tokens.is_none());
        assert_eq!(req.messages.len(), 1);
    }

    #[test]
    fn completion_request_serde() {
        let req = CompletionRequest {
            messages: vec![Message::system("sys"), Message::user("hi")],
            model: Some("gpt-4o".into()),
            temperature: Some(0.7),
            max_tokens: None,
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"model\":\"gpt-4o\""));
        assert!(!json.contains("max_tokens"));
        let req2: CompletionRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(req2.messages.len(), 2);
    }

    #[test]
    fn completion_error_display() {
        let e = CompletionError::Timeout(30);
        assert_eq!(e.to_string(), "completion timed out after 30s");
    }
}
