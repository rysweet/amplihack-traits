# amplihack-traits

Shared Rust traits and types for the amplihack ecosystem.

## Purpose

This crate defines the foundational interfaces that multiple amplihack repos depend on, breaking circular dependencies between agents and eval:

```text
amplihack-traits          ← this crate (leaf dependency)
amplihack-memory-lib      ← depends on traits
amplihack-rs (agents)     ← depends on traits, memory-lib
amplihack-agent-eval      ← depends on traits, amplihack-rs
```

## Modules

| Module | Contents |
|--------|----------|
| `message` | `Message`, `Role` — conversation message types |
| `llm` | `LlmCompletion` trait, `CompletionRequest` — SDK-routed LLM access |
| `agent` | `AgentRuntime` trait, `AgentInfo`, `AgentCapability` — agent interfaces |
| `eval` | `Grader` trait, `EvalLevel`, `EvalScenario`, `ProgressiveConfig`, `PatchProposal`, `ReviewVote` |

## Usage

```toml
[dependencies]
amplihack-traits = { git = "https://github.com/rysweet/amplihack-traits" }
```

```rust
use amplihack_traits::{LlmCompletion, AgentRuntime, Grader, Message};
```

## License

MIT
