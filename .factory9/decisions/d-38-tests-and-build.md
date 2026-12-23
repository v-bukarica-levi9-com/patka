---
id: D-38
title: "Foundation: tests and build"
status: decided
decision: "cargo build and cargo test; unit tests per crate; golden files for diagnostics and rendering; seeded property tests comparing the interpreter with native code; clippy and rustfmt as gates. The IDE's tests are D-59."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-18"
---

# D-38 Foundation: tests and build

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-18): "Accept as recommended".

Earlier reasoning: REQ-06, REQ-08 and REQ-11.

## Alternatives

- Unit tests only.
