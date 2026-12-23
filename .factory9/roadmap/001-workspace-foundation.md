---
id: "001"
feature: workspace-foundation
intent: "Give every later row a building, linted, layered Rust workspace, a Dev Container matching the factory workers, and the CLI output envelope."
scope: "Cargo workspace and crate stubs (D-31), rust-toolchain.toml, Cargo.lock, cargo-deny, Dev Container (Rust, LLVM, clang, Node.js, WebKitGTK), the CLI skeleton with the JSON envelope, exit codes and stderr logs. No command logic."
depends_on: []
acs: [AC-01, AC-02, AC-03]
---

# 001 workspace-foundation

**Part**: A (now)

**Covers**: D-07, D-29 to D-33, D-38, D-46

**Acceptance criteria**: AC-01, AC-02, AC-03. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Layering test, CLI envelope tests, the gate commands.

**Completion evidence**: The gate command output from the Dev Container on Linux ARM64.
