---
id: "017"
feature: wasm32-target
intent: "Compile to a wasm32 module and verify it in a limited embedded runtime (D-50, D-65)."
scope: "wasm32 code generation (LLVM or its own emitter per row 006), the wasm ABI variant, the wasmtime worker with epoch and memory limits and no multi-GiB reservation, the limits-fit run for wasm32, and the wasm32 cases in the AC-49 e2e suite. Checks A-05."
depends_on: ["016"]
acs: [AC-51, AC-52, AC-53]
---

# 017 wasm32-target

**Part**: A (now)

**Covers**: REQ-07, REQ-08, NFR-02, D-50, D-65, A-05

**Acceptance criteria**: AC-51, AC-52, AC-53. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Module validation, limit fixtures, e2e for wasm32.

**Completion evidence**: e2e output, docs/assumptions.md entry.
