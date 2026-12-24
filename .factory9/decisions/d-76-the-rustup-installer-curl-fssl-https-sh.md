---
{id: D-76, title: 'The rustup installer (`curl -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal`) in the Dev Container is not pinned to a version (AC-07, THR-03).', status: decided, decision: The Rust toolchain is pinned through rust-toolchain.toml; the rustup installer itself is exempt from version pinning., decided_by: vedran.bukarica, date: '2026-12-24'}
---

## Reason

The installer installs no toolchain (`--default-toolchain none`); the toolchain that builds and tests the code is the pin. Decided at the spec gate by the reviewer. The system spec said: D-46 (Q-22: "pinned rustup and LLVM") and section 8 (Local development: rustup with the pinned toolchain): the tools are pinned. (work item 001-workspace-foundation).
