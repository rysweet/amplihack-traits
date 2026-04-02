//! Eval trait definitions — grading, scenarios, and shared eval types.
//!
//! These types live here (not in amplihack-agent-eval) because agents need to
//! reference them for self-improvement: `generator_teacher.py` uses TestLevel,
//! ProgressiveConfig, patch_proposer, and reviewer_voting types.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Error type for grading operations.
#[derive(Debug, thiserror::Error)]
pub enum GraderError {
    #[error("grading failed: {0}")]
    GradingFailed(String),

    #[error("LLM call failed during grading: {0}")]
    LlmError(String),

    #[error("invalid rubric: {0}")]
    InvalidRubric(String),
}

/// A single evaluation scenario.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalScenario {
    pub scenario_id: String,
    pub name: String,
    pub input_data: HashMap<String, serde_json::Value>,
    pub expected_output: HashMap<String, serde_json::Value>,
    pub grading_rubric: String,
}

/// An evaluation level containing multiple scenarios.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalLevel {
    pub level_id: String,
    pub name: String,
    pub description: String,
    pub scenarios: Vec<EvalScenario>,
    #[serde(default = "default_threshold")]
    pub passing_threshold: f64,
}

fn default_threshold() -> f64 {
    0.7
}

/// Result of executing a domain task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResult {
    pub success: bool,
    pub output: serde_json::Value,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Result of grading a single scenario.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeResult {
    pub scenario_id: String,
    pub score: f64,
    pub passed: bool,
    pub feedback: String,
    #[serde(default)]
    pub details: HashMap<String, serde_json::Value>,
}

/// Configuration for progressive test suites.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressiveConfig {
    pub output_dir: String,
    pub agent_name: String,
    /// `None` means run all levels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub levels_to_run: Option<Vec<String>>,
    #[serde(default = "default_memory_backend")]
    pub memory_backend: String,
    #[serde(default = "default_sdk")]
    pub sdk: String,
    #[serde(default = "default_grader_votes")]
    pub grader_votes: u32,
}

fn default_memory_backend() -> String {
    "amplihack-memory-lib".into()
}

fn default_sdk() -> String {
    "mini".into()
}

fn default_grader_votes() -> u32 {
    1
}

/// Result of a single eval level run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelResult {
    pub level_id: String,
    pub level_name: String,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scores: Option<HashMap<String, f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

/// Trait for grading agent outputs against expected results.
///
/// Graders evaluate agent performance. Implementations may use LLM-as-judge
/// (via `LlmCompletion`) or rule-based scoring.
#[async_trait]
pub trait Grader: Send + Sync {
    /// Grade a single scenario result.
    async fn grade(
        &self,
        scenario: &EvalScenario,
        agent_output: &str,
    ) -> Result<GradeResult, GraderError>;
}

/// Proposed patch from the self-improvement system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchProposal {
    pub patch_id: String,
    pub description: String,
    pub diff: String,
    pub confidence: f64,
}

/// A reviewer's vote on a proposed patch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewVote {
    pub reviewer_id: String,
    pub patch_id: String,
    pub approved: bool,
    pub reasoning: String,
    pub confidence: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eval_scenario_serde() {
        let s = EvalScenario {
            scenario_id: "s1".into(),
            name: "basic test".into(),
            input_data: HashMap::new(),
            expected_output: HashMap::new(),
            grading_rubric: "check correctness".into(),
        };
        let json = serde_json::to_string(&s).unwrap();
        let s2: EvalScenario = serde_json::from_str(&json).unwrap();
        assert_eq!(s2.scenario_id, "s1");
    }

    #[test]
    fn eval_level_default_threshold() {
        let json = r#"{
            "level_id": "L1",
            "name": "Basic",
            "description": "Basic level",
            "scenarios": []
        }"#;
        let level: EvalLevel = serde_json::from_str(json).unwrap();
        assert!((level.passing_threshold - 0.7).abs() < f64::EPSILON);
    }

    #[test]
    fn progressive_config_defaults() {
        let json = r#"{"output_dir": "/tmp", "agent_name": "test"}"#;
        let cfg: ProgressiveConfig = serde_json::from_str(json).unwrap();
        assert_eq!(cfg.memory_backend, "amplihack-memory-lib");
        assert_eq!(cfg.sdk, "mini");
        assert_eq!(cfg.grader_votes, 1);
        assert!(cfg.levels_to_run.is_none());
    }

    #[test]
    fn task_result_serde() {
        let r = TaskResult {
            success: true,
            output: serde_json::json!({"answer": 42}),
            metadata: HashMap::new(),
            error: None,
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(!json.contains("error"));
    }

    #[test]
    fn grade_result_fields() {
        let g = GradeResult {
            scenario_id: "s1".into(),
            score: 0.85,
            passed: true,
            feedback: "good".into(),
            details: HashMap::new(),
        };
        assert!(g.passed);
        assert!(g.score > 0.8);
    }

    #[test]
    fn patch_proposal_serde() {
        let p = PatchProposal {
            patch_id: "p1".into(),
            description: "fix bug".into(),
            diff: "--- a\n+++ b".into(),
            confidence: 0.9,
        };
        let json = serde_json::to_string(&p).unwrap();
        let p2: PatchProposal = serde_json::from_str(&json).unwrap();
        assert_eq!(p2.patch_id, "p1");
    }

    #[test]
    fn review_vote_serde() {
        let v = ReviewVote {
            reviewer_id: "r1".into(),
            patch_id: "p1".into(),
            approved: true,
            reasoning: "lgtm".into(),
            confidence: 0.95,
        };
        let json = serde_json::to_string(&v).unwrap();
        let v2: ReviewVote = serde_json::from_str(&json).unwrap();
        assert!(v2.approved);
    }

    #[test]
    fn level_result_optional_fields() {
        let r = LevelResult {
            level_id: "L1".into(),
            level_name: "Basic".into(),
            success: false,
            scores: None,
            error_message: Some("timeout".into()),
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(!json.contains("scores"));
        assert!(json.contains("timeout"));
    }
}
