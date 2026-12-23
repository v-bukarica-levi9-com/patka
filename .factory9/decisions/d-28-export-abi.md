---
id: D-28
title: "Export ABI of generated functions"
status: assumed default
decision: "C ABI. Each exported function takes its i64 or bool arguments, writes the result through an output pointer and returns a status code (0 = OK, plus distinct codes for ArithmeticOverflow and DivisionByZero). A generated host program calls the exports during tests. The exact signature and codes are part of the versioned spec (NFR-04). Windows x86_64 uses the same shape under the Windows x64 calling convention (D-64); wasm32 uses the D-65 variant."
decided_by: intake-reviewer
date: 2026-12-22
owner: architect
---

# D-28 Export ABI of generated functions

## Reason

MD:361 proposes a C ABI with an output parameter and status. This takes the spec's proposal as the default. Updated 2026-12-23 for the Q-31 answer (D-64): a Windows x64 variant is needed.

## Alternatives

- Return a struct holding value and status.
- Signal errors through traps or exit codes (loses error propagation between calls).
