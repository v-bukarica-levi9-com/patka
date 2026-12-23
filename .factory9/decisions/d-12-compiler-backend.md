---
id: D-12
title: "Compiler backend"
status: decided
decision: "A timeboxed backend spike (WP-08a, D-13) chooses between LLVM and Cranelift on compilation time, execution time, checked-arithmetic support and integration effort, on the seed corpus. LLVM becomes the backend if the spike is inconclusive. Code generation sits behind a backend interface. The spike also checks output for Windows x86_64 (COFF) and wasm32 (D-50). If Cranelift wins, wasm32 needs its own emitter (D-65), and the spike counts that work as integration effort."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-03"
---

# D-12 Compiler backend

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-03): "Spike first (WP-08a after WP-01, blocks WP-03), LLVM if inconclusive". Since the answer, Q-23 put Windows x86_64 and wasm32 in the first release (D-50). Cranelift compiles Wasm to native code but, as far as the intake reviewer knows, has no Wasm output; LLVM has a wasm32 target. This is an assumption that the WP-08a spike checks as one of its criteria (assumption A-01 in the intake review), not a change of the answer. It is not researched before the gate (gate comment of 2026-12-23).

Earlier reasoning: MD:363 names LLVM as the initial candidate, with selection based on measurements. Work item decision 3. LLVM brings the stronger optimizer for REQ-08's optimized mode, plus Alive2 for WP-09 (MD:515, LLVM-only). Cranelift brings faster compiles and simpler embedding from Rust. Both depend on D-07.

## Alternatives

- LLVM now, without a spike; Cranelift measured later as an experiment.
- Cranelift now.
- Both backends in the first release (doubles WP-03 work).
