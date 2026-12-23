---
id: D-65
title: "wasm32 artifact form and runner"
status: assumed default
decision: "A wasm32 artifact is a core Wasm module with no imports (no WASI, because the language has no I/O). It exports each function with the D-28 convention: i64 arguments (bool as i32), the result written to linear memory through an output pointer, and a returned status code. The verify crate runs it in an embedded Wasm runtime (wasmtime, version pinned per D-30) with a time limit (fuel or epoch interruption) and a memory limit, with outcomes mapped to statuses as in D-25. It runs on the Linux ARM64 workers, so AC-01 to AC-08 for wasm32 run in the factory. Both optimization modes apply (REQ-08), and REQ-15 is reported for it. Running wasm32 artifacts inside the IDE is not part of the first release."
decided_by: intake-reviewer
date: 2026-12-23
owner: architect
---

# D-65 wasm32 artifact form and runner

## Reason

D-50 (Q-23) puts wasm32 in the first release. The material says nothing about its form. A module with no imports fits a language with no I/O and needs no WASI version choice. An embedded runtime gives the verify crate the same control over time and memory as child processes (NFR-02), and it runs on every host. Keeping wasm32 execution out of the IDE follows the Q-25 answer (compile and verify stay in the CLI). This is the intake reviewer's proposal. Runtime limits and versions are assumption A-05 in the intake review, checked by the wasm32 compiler and runner row.

If the backend spike chooses Cranelift (D-12), wasm32 needs its own emitter that turns the graph's control flow (br, condbr, loops) into Wasm's structured control flow (assumption A-06 in the intake review, checked by the WP-08a spike).

## Alternatives

- A WASI command module run by the wasmtime CLI as a child process (adds a WASI version and a second tool to pin).
- Run wasm32 artifacts in Node.js or in the browser.
- Also run wasm32 artifacts in the IDE in the first release.
