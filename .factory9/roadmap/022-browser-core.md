---
id: "022"
feature: browser-core
intent: "Run validate and render in the webview through Wasm, with the same results as the CLI (D-55, D-66). Checks A-02."
scope: "The wasm crate with wasm-bindgen, the wasm32-unknown-unknown build of model, validate and render, and the parity tests."
depends_on: ["003", "005", "021"]
acs: [AC-63, AC-64]
---

# 022 browser-core

**Part**: A (now)

**Covers**: D-55, D-66, A-02

**Acceptance criteria**: AC-63, AC-64. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Parity tests with the golden fixtures.

**Completion evidence**: Test output, docs/assumptions.md entry.
