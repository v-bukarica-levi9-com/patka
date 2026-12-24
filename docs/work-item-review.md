# Work item review: roadmap rows 002 to 030

## Summary

This document reviews the roadmap rows 002 to 030 (`.factory9/roadmap/*.md`) against `AGENTS.md`, `.factory9/lessons.md`, the system spec, the decisions and the code on `main`. Each row gets one verdict: `ready`, `change before running` or `blocked`.
The owner reads it, then changes, splits or cancels work items in factory9. The main message: row 006 needs LLVM and clang, which the build environment does not have, so a long chain of later rows is blocked through it or through other blockers.

| Order | Row | Feature | Verdict |
|---|---|---|---|
| 1 | 002 | graph-schema-and-semantics | ready |
| 2 | 003 | validator | change before running |
| 3 | 004 | reference-interpreter | ready |
| 4 | 005 | static-render | ready |
| 5 | 006 | backend-spike | blocked |
| 6 | 007 | contract-schema | ready |
| 7 | 008 | test-generator | ready |
| 8 | 010 | sandboxed-runner | ready |
| 9 | 009 | native-compiler-linux-arm64 | blocked |
| 10 | 011 | verify-checks | blocked |
| 11 | 012 | evidence-manifest | blocked |
| 12 | 013 | change-review | ready |
| 13 | 014 | agent-propose | ready |
| 14 | 015 | llm-provider-adapter | blocked |
| 15 | 016 | cli-e2e-linux | blocked |
| 16 | 017 | wasm32-target | blocked |
| 17 | 018 | macos-arm64-target | blocked |
| 18 | 019 | windows-x86-64-target | blocked |
| 19 | 020 | performance-report | blocked |
| 20 | 021 | ide-foundation | blocked |
| 21 | 022 | browser-core | blocked |
| 22 | 023 | svg-editor-prototype | blocked |
| 23 | 024 | tauri-app-shell | blocked |
| 24 | 025 | svg-editor-editing | blocked |
| 25 | 026 | ide-agent-panel | blocked |
| 26 | 027 | ide-compile-verify-evidence | blocked |
| 27 | 028 | ide-e2e | blocked |
| 28 | 029 | release-acceptance | blocked |
| 29 | 030 | release-packaging-and-signing | blocked |

## Environment today

- Node.js and pnpm: no. Source: `AGENTS.md` line "The build environment has no Node.js or pnpm".
- LLVM and clang: no. Source: `command -v clang llvm-config` prints nothing (the Dev Container installs `llvm-23` and `clang-23`).
- wasm runtime: no. Source: `command -v wasmtime` prints nothing.
- memory for a default build: no. Source: lesson CL-02 (a default build of jsonschema or its test binaries is killed by the out-of-memory killer).
- network beyond github.com and index.crates.io: no. Source: lesson CL-03.
- display for a desktop or browser test: no. Source: there is no `/tmp/.X11-unix` and no `Xvfb`.
- macOS ARM64 machine: no. Source: `uname -sm` prints `Linux aarch64`.
- Windows x86_64 machine with MSVC Build Tools and Windows SDK: no. Source: `uname -sm` prints `Linux aarch64`.

## 002 graph-schema-and-semantics

**Size**: 8, fits. AC-04 (4 items), AC-05 (1), AC-06 (2), AC-07 (1).
**Must not**:
- Must not add validation rules beyond the schema (the scope says "No validation rules beyond the schema"); they belong to row 003.
- Must not change the layer rules in `crates/cli/tests/layering.rs` or add a dependency between workspace crates.
- Must not add a third-party dependency outside `[workspace.dependencies]` of the root `Cargo.toml`; `jsonschema` is already declared there.
- Must not change `schemas/cli-output-0.1.schema.json` or the existing output envelope behaviour.
**Depends on**: 001 (merged on `main`). No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: row 001 gave the stub `crates/model/src/lib.rs` (with `diagnostic.rs`, `versions.rs`, `status.rs`), the folder `schemas/` with only `schemas/cli-output-0.1.schema.json`, and `docs/diagnostics.md`. The graph schema, `docs/semantics-0.1.md` and `docs/abi-0.1.md` do not exist. The schema tests build `jsonschema`: build with the CL-02 settings (`CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_CODEGEN_UNITS=16 CARGO_BUILD_JOBS=1`).
**Verdict**: ready

## 003 validator

**Size**: 15, does not fit. Split into two parts. 003a validator-core: AC-08, AC-09, AC-11 and AC-10 items 1-5 (`UNDEFINED_VALUE`, `DUPLICATE_ID`, `VALUE_NOT_AVAILABLE`, `ARG_COUNT`, `UNKNOWN_CALLEE`), count 10, depends_on 002. 003b validator-type-rules: AC-10 items 6-10 (`TYPE_MISMATCH` call argument, `CYCLIC_CALL`, `MISSING_ENTRY`, `TYPE_MISMATCH` condbr, `TYPE_MISMATCH` ret), count 5, depends_on 003a.
**Must not**:
- Must not render anything (the scope says "No rendering"); rendering is row 005.
- Must not create `docs/diagnostics.md` or `crates/cli/tests/diagnostics_doc.rs`; both exist on `main` and must be extended.
- Must not remove or reword an existing code row of `docs/diagnostics.md` or an existing test of `crates/cli/tests/diagnostics_doc.rs`.
- Must not make `validate` depend on any workspace crate other than `model` (`crates/cli/tests/layering.rs`).
**Depends on**: 002 (not merged). No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/validate/src/lib.rs` is a stub. Conflict: `docs/diagnostics.md` and `crates/cli/tests/diagnostics_doc.rs` already exist (from row 001), so the row must extend them, not create them. The diagnostic code list is `DiagnosticCode` in `crates/model/src/diagnostic.rs`.
**Verdict**: change before running

```
intent: "Reject invalid graphs with stable codes and element IDs before anything compiles: the schema-level and name rules (WP-02, REQ-06)."
scope: "validate crate and the `validate` command, the diagnostics format, and an extension of the existing docs/diagnostics.md and crates/cli/tests/diagnostics_doc.rs (not new files). Rules UNDEFINED_VALUE, DUPLICATE_ID, VALUE_NOT_AVAILABLE, ARG_COUNT and UNKNOWN_CALLEE, sorting and the timing limit. No rendering. No type rules (row 003b)."
acs: [AC-08, AC-09, AC-10 (items 1-5), AC-11]
**Automated tests**: Golden-file tests per rule for AC-10 items 1-5, the sumTo PASS test, the AC-09 fixture, the determinism test, the timing test at the limits.
```

```
intent: "Reject graphs with type and structure errors with stable codes and element IDs (WP-02, REQ-06)."
scope: "validate crate rules TYPE_MISMATCH (call argument, condbr condition, ret value), CYCLIC_CALL and MISSING_ENTRY, and their rows in the existing docs/diagnostics.md. depends_on: [003a]. No rendering. No new rule outside AC-10 items 6-10."
acs: [AC-10 (items 6-10)]
**Automated tests**: Golden-file tests per rule for AC-10 items 6-10.
```

## 004 reference-interpreter

**Size**: 11, fits. AC-12 (3 items), AC-13 (5), AC-14 (3).
**Must not**:
- Must not add the worker mode (the scope says it "comes in row 011").
- Must not make `interp` depend on `codegen`, or `codegen` on `interp` (`crates/cli/tests/layering.rs`); `interp` may use only `model`.
- Must not change `schemas/` or `docs/diagnostics.md`.
- Must not use wrapping or saturating i64 arithmetic: overflow gives `ArithmeticOverflow`.
**Depends on**: 002 (not merged). No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/interp/src/lib.rs` is a stub. No graph model types exist yet (row 002 adds them).
**Verdict**: ready

## 005 static-render

**Size**: 8, fits. AC-15 (5 items), AC-16 (3).
**Must not**:
- Must not add interactive editing (the scope says "No interactive editing"); editing is rows 023 and 025.
- Must not make `render` depend on a workspace crate other than `model` (`crates/cli/tests/layering.rs`).
- Must not change `schemas/cli-output-0.1.schema.json`.
- Must not write graph text into SVG as markup: it is escaped text only.
**Depends on**: 002 (not merged). No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/render/src/lib.rs` is a stub. `schemas/layout-0.1.schema.json` does not exist. The `render` command does not exist in `crates/cli/src`. The layout schema test builds `jsonschema`: use the CL-02 build settings.
**Verdict**: ready

## 006 backend-spike

**Size**: 5, fits. AC-17 (1), AC-18 (4 items).
**Must not**:
- Must not build the production compiler (the scope says "Not the production compiler"); that is row 009.
- Must not change `crates/cli/tests/layering.rs` or let `codegen` depend on `interp`.
- Must not add a dependency outside `[workspace.dependencies]` of the root `Cargo.toml`, nor any not from crates.io (`deny.toml`).
- Must not change the decision records under `.factory9/decisions/`: the spike report holds the decision line.
**Depends on**: 004 (not merged). No open decision (D-12 and D-13 are decided). A build environment with LLVM 23 and clang, which a person must provide.
**Environment needs**: LLVM and clang
**Already on main**: `crates/codegen/src/lib.rs` is a stub. There is no `corpus/` and no `docs/spike/`. `.devcontainer/Dockerfile` has `LLVM_MAJOR=23`, but the build environment has no LLVM and no clang.
**Verdict**: blocked
**Needs**: a build environment with LLVM 23 and clang (`LLVM_MAJOR=23` in .devcontainer/Dockerfile)

## 007 contract-schema

**Size**: 8, fits. AC-19, AC-20 and AC-21, 8 in total with their list items.
**Must not**:
- Must not make `contract` depend on `interp` or `codegen` (`crates/cli/tests/layering.rs`); it may use only `model`.
- Must not use fixed-width integers in the evaluator: it is arbitrary-precision (D-24).
- Must not add a dependency outside `[workspace.dependencies]` of the root `Cargo.toml`, nor any not from crates.io.
- Must not generate tests: the test generator is row 008.
**Depends on**: 002 (not merged). No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/contract/src/lib.rs` is a stub. `schemas/` has no contract schema. The row builds `jsonschema` for the schema tests: use the CL-02 build settings.
**Verdict**: ready

## 008 test-generator

**Size**: 6, fits. AC-22, AC-23 and AC-24, 6 in total with their list items.
**Must not**:
- Must not make `testgen` depend on a crate outside `model`, `validate` and `contract` (`crates/cli/tests/layering.rs`).
- Must not change the contract schema or the validator rules: they belong to rows 007 and 003.
- Must not give different cases for the same seed: the generation is deterministic across processes.
- Must not add a dependency outside `[workspace.dependencies]` of the root `Cargo.toml`.
**Depends on**: 003 and 007 (not merged). No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/testgen/src/lib.rs` is a stub. The `generate-tests` command does not exist in `crates/cli/src`.
**Verdict**: ready
