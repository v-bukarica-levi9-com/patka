---
{id: D-74, title: 'The gates are `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`; README.md and the architecture.md "Local development" list show them so, and every `cargo build`, `cargo clippy` and `cargo test` line there carries `--locked` (AC-05, AC-17, AC-18).', status: decided, decision: Every gate and build command that resolves dependencies runs with `--locked`; `cargo fmt --check` and `cargo deny check` stay. This work item updates README.md and architecture.md to match., decided_by: vedran.bukarica, date: '2026-12-24'}
---

## Reason

The plain commands rewrite an out-of-date Cargo.lock before any test runs, so a stale lock passed every gate (QA holdout S-11, THR-02). Decided by the reviewer at the spec gate. The system spec said: AC-02 and section 8 (Tests and build, CI system): `cargo clippy --all-targets -- -D warnings` and `cargo test`; architecture.md "Local development" lists `cargo build`, `cargo clippy --all-targets -- -D warnings` and `cargo test`. (work item 001-workspace-foundation).
