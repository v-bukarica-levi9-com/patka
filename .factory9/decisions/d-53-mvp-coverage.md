---
id: D-53
title: "End-to-end MVP and the requirements the roadmap must cover"
status: decided
decision: "The first release is a complete end-to-end MVP covering graphical design, compilation, execution and verification. The roadmap rows together cover: the graphical IDE for drawing, connecting, editing and saving diagrams (D-19); AI agents designing and modifying diagrams through natural-language prompts (D-20); one shared, versioned graph model as the source of truth for IDE, agent and CLI; arithmetic, comparisons, conditions, loops and functions (D-27); compilation to optimized native binaries and WebAssembly for the targets in D-50 (macOS ARM64, Linux ARM64, Windows x86_64, wasm32); the Rust core and TypeScript IDE (D-07, D-51); automatic test generation from contracts and graph structure (REQ-10); reproducible evidence with expected results, actual results and PASS/FAIL status (REQ-11 to REQ-13); and Markdown specs and work items (D-52). Each item maps to at least one roadmap row."
decided_by: vedran.bukarica
date: 2026-12-23
---

# D-53 End-to-end MVP and the requirements the roadmap must cover

## Reason

The reviewer comment of 2026-12-23 asks that the generated work items cover these mandatory requirements, and that the MVP be complete from graphical design to verification. Most items repeat P0 requirements. Three are new beyond the spec and the Q-02 answer: the graphical IDE with saving (now D-19), TypeScript for the IDE (D-51) and the Windows and WebAssembly targets (asked in Q-23; both are in the first release, D-50).

## Alternatives

- Treat the comment's list as guidance only (rejected: the comment calls the list mandatory).
