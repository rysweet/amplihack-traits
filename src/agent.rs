//! Agent trait definitions — what eval needs to run and evaluate agents.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Error type for agent operations.
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("agent initialization failed: {0}")]
    InitFailed(String),

    #[error("agent execution failed: {0}")]
    ExecutionFailed(String),

    #[error("tool execution failed: {tool}: {reason}")]
    ToolFailed { tool: String, reason: String },

    #[error("agent timed out after {0}s")]
    Timeout(u64),
}

/// Static metadata about an agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInfo {
    pub name: String,
    pub domain: String,
    pub model: String,
    pub capabilities: Vec<AgentCapability>,
}

/// Capabilities an agent can declare.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum AgentCapability {
    CodeReview,
    DataAnalysis,
    DocumentCreation,
    MeetingSynthesis,
    ProjectPlanning,
    Teaching,
    GoalSeeking,
    MultiAgent,
    Custom,
}

/// Trait that all agents implement, allowing eval to create and run them generically.
///
/// This is the interface between the agent system (amplihack-rs) and the eval
/// system (amplihack-agent-eval). Eval uses this to instantiate agents, run tasks,
/// and collect results without knowing concrete agent implementations.
#[async_trait]
pub trait AgentRuntime: Send + Sync {
    /// Get agent metadata.
    fn info(&self) -> AgentInfo;

    /// Run a task and return the result.
    async fn run_task(
        &self,
        input: &str,
        context: &HashMap<String, String>,
    ) -> Result<String, AgentError>;

    /// Run a multi-turn conversation.
    async fn run_conversation(&self, messages: &[crate::Message]) -> Result<String, AgentError>;

    /// Check if the agent is ready to accept work.
    fn is_ready(&self) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_info_serde() {
        let info = AgentInfo {
            name: "test-agent".into(),
            domain: "testing".into(),
            model: "gpt-4o-mini".into(),
            capabilities: vec![AgentCapability::CodeReview, AgentCapability::GoalSeeking],
        };
        let json = serde_json::to_string(&info).unwrap();
        let info2: AgentInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(info2.name, "test-agent");
        assert_eq!(info2.capabilities.len(), 2);
    }

    #[test]
    fn capability_serializes_snake_case() {
        let json = serde_json::to_string(&AgentCapability::CodeReview).unwrap();
        assert_eq!(json, "\"code_review\"");
    }

    #[test]
    fn agent_error_display() {
        let e = AgentError::ToolFailed {
            tool: "bash".into(),
            reason: "exit code 1".into(),
        };
        assert_eq!(e.to_string(), "tool execution failed: bash: exit code 1");
    }
}
