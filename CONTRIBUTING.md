# Contributing to amplihack-traits

## Prerequisites

| Tool | Version | Purpose |
|------|---------|---------|
| Rust | 1.85+ (MSRV) | Core development |
| pre-commit | latest | Git hooks for formatting, linting, testing |

## Setup

```bash
git clone https://github.com/rysweet/amplihack-traits.git
cd amplihack-traits
cargo build
cargo test
pip install pre-commit
pre-commit install
```

## Pre-commit hooks

Each commit automatically runs:

- **`cargo fmt`** — formatting check
- **`cargo clippy -- -D warnings`** — lint with zero warnings
- **`cargo test`** — full test suite (on `pre-push`)
- **trailing-whitespace**, **end-of-file-fixer**, **check-yaml**, **check-toml**, **check-merge-conflict**

## Pull request process

1. Create a feature branch from `main`
2. Ensure `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test` pass
3. PRs require CI green before merge
4. Squash merge preferred

## Code standards

- All modules < 400 lines
- Test coverage ≥ 70%
- All public items documented with `///` doc comments
- No `unwrap()` in library code — use `?` or explicit error handling
