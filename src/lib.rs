//! Shared traits and types for the amplihack ecosystem.
//!
//! This crate defines the foundational interfaces that multiple amplihack repos
//! depend on, breaking circular dependencies between agents and eval.
//!
//! # Architecture
//!
//! ```text
//! amplihack-traits          ← leaf (this crate)
//! amplihack-memory-lib      ← depends on traits
//! amplihack-rs (agents)     ← depends on traits, memory-lib
//! amplihack-agent-eval      ← depends on traits, amplihack-rs
//! ```

pub mod agent;
pub mod eval;
pub mod llm;
pub mod message;

pub use agent::{AgentCapability, AgentError, AgentInfo, AgentRuntime};
pub use eval::{EvalLevel, EvalScenario, GradeResult, Grader, GraderError, TaskResult};
pub use llm::{CompletionError, CompletionRequest, LlmCompletion};
pub use message::Message;
