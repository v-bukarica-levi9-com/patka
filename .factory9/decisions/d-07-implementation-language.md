---
id: D-07
title: "Implementation language of the toolchain"
status: decided
decision: "Rust (stable) for the compiler core, the CLI and every other non-UI part of the toolchain. The graphical IDE is TypeScript (D-51)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-01"
---

# D-07 Implementation language of the toolchain

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-01): "Rust (stable)".

Earlier reasoning: Neither file names a language (work item decision 1). The tools the spec lists span four ecosystems: LLVM (C++), Cranelift (Rust), Langium and Peggy (TypeScript), and Hypothesis (Python), at MD:505-515. Only Rust reaches both backend candidates natively. Hypothesis is Python-only, so under Rust the generator uses a seeded generator of its own, which also serves NFR-01.

## Alternatives

- Python with llvmlite: fast to prototype and can use Hypothesis, but there is no practical Cranelift path, the CLI is harder to ship as a single binary, and the reference interpreter is slow on loops.
- C++: native for LLVM and Alive2, but has no Cranelift and is slower to develop safely.
- TypeScript or Node: suits Langium and Blockly, but has weak native backend bindings.
