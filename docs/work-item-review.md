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

## 009 native-compiler-linux-arm64

**Size**: 9, fits. AC-25 (3 items), AC-26 (4), AC-27 (1), AC-28 (1).
**Must not**:
- Must not make `codegen` depend on `interp`, or `interp` on `codegen` (`crates/cli/tests/layering.rs`); the corpus agreement test may run the interpreter only from a test.
- Must not add a dependency outside `[workspace.dependencies]` of the root `Cargo.toml`, nor any not from crates.io (`deny.toml`).
- Must not write any file to `--out` when `compile` fails on the AC-09 fixture (AC-27).
- Must not build the macOS, Windows or wasm32 targets; they are rows 018, 019 and 017.
**Depends on**: 003, 006 and 010 (none merged). 006 is blocked. No open decision. No person or machine.
**Environment needs**: LLVM and clang
**Already on main**: `crates/codegen/src/lib.rs` is a stub. There is no `corpus/`, no `docs/abi-0.1.md` and no `compile` or `run` command in `crates/cli/src`. The Dev Container installs `llvm-23` and `clang-23`, but the build environment has neither.
**Verdict**: blocked
**Needs**: 006 (blocked) and LLVM and clang

## 010 sandboxed-runner

**Size**: 9, fits. AC-29 (5 items), AC-30 (3), AC-31 (1).
**Must not**:
- Must not add the macOS or Windows mechanisms (the scope says they "come in rows 018 and 019").
- Must not start a child through a shell: the runner takes an argument vector (AC-29).
- Must not give a child the parent's environment: only the allowlisted variables.
- Must not add a dependency outside `[workspace.dependencies]` of the root `Cargo.toml`, nor any not from crates.io (`deny.toml`).
- Must not make `verify` depend on a workspace crate that `crates/cli/tests/layering.rs` does not allow.
**Depends on**: 001 (merged on `main`). No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/verify/src/lib.rs` is a stub. There is no runner, no case protocol parser and no import allowlist check. The test of the network namespace needs a kernel that allows unprivileged user namespaces; where it does not, the run records `networkIsolation: "by-construction"` (AC-30).
**Verdict**: ready

## 011 verify-checks

**Size**: 21, does not fit. Split into two parts. 011a verify-core: AC-32, AC-33, AC-35, count 11, depends_on 004, 008, 009. 011b verify-statuses-and-limits: AC-34, AC-36, AC-37, AC-86, count 10, depends_on 011a.
**Must not**:
- Must not report `PASS` overall unless every mandatory check is `PASS` (or `NOT_APPLICABLE` for the exhaustive checks only).
- Must not put timings in the compared check results: they go in the separate `timings` object (AC-37).
- Must not change the default limits of section 10.1 of the system spec to make the limits-fit test pass.
- Must not write the manifest; it is row 012.
**Depends on**: 004, 008 and 009 (none merged). 009 is blocked. No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/verify/src/lib.rs` is a stub. There is no `verify` command, no worker mode of the interpreter and no `limits_fit` test. The release-profile test (`cargo test --release -p verify --test limits_fit`) needs a Linux ARM64 artifact from row 009.
**Verdict**: blocked
**Needs**: 009 (blocked)

```
intent: "Run the mandatory checks on the correct and the mutant sumTo and aggregate a status that never passes on FAIL, UNKNOWN or NOT_RUN (WP-05, REQ-11, REQ-13)."
scope: "The `verify` command: static validation, generated tests, differential (interpreter worker), mode agreement, exhaustive with NOT_APPLICABLE, coverage report and aggregation. No batching limits and no limits-fit test (row 011b)."
acs: [AC-32, AC-33, AC-35]
depends_on: [004, 008, 009]
**Automated tests**: Positive and mutant fixtures, the exhaustive sub-domain and NOT_APPLICABLE tests, the aggregation order test.
```

```
intent: "Make the verdicts of unfinished runs safe, the output deterministic and the default limits proven to fit the sumTo run (WP-05, REQ-13, NFR-01, NFR-02)."
scope: "Timeout, not-run and empty-set statuses, the differential failure case, deterministic output and the STALE_TEST_SET error, the per-case and per-child time limits, the per-kind memory limits of section 10.1 and the limits-fit test. depends_on: [011a]."
acs: [AC-34, AC-36, AC-37, AC-86]
depends_on: [011a]
**Automated tests**: Timeout, not-run and empty-set fixtures, the differential test double, the determinism test, the release-profile limits-fit test (`cargo test --release -p verify --test limits_fit`).
```

## 012 evidence-manifest

**Size**: 12, fits. AC-38 (8 items), AC-39 (1), AC-40 (3).
**Must not**:
- Must not store an absolute path in the manifest: paths are relative to the manifest's folder (AC-38).
- Must not change the check logic or the aggregation of row 011.
- Must not add a dependency outside `[workspace.dependencies]` of the root `Cargo.toml`, nor any not from crates.io.
- Must not give `PASS` from `evidence` when one referenced file is missing or changed (AC-40).
**Depends on**: 011 (not merged). 011 is blocked. No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/evidence/src/lib.rs` is a stub. `schemas/manifest-0.1.schema.json` does not exist. There is no `evidence` command in `crates/cli/src`. The schema test builds `jsonschema`: use the CL-02 build settings.
**Verdict**: blocked
**Needs**: 011

## 013 change-review

**Size**: 6, fits. AC-41 (1), AC-42 (3), AC-43 (2).
**Must not**:
- Must not call an LLM (the scope says "No LLM call"); the provider rows are 014 and 015.
- Must not write the graph or the contract when the proposal is invalid, stale or over the size limit (AC-42, AC-43).
- Must not process a proposal before its size limit and its schema are checked (AC-43).
- Must not add a dependency outside `[workspace.dependencies]` of the root `Cargo.toml`, nor any not from crates.io.
**Depends on**: 003 and 007 (not merged). No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/agent/src/lib.rs` is a stub. `schemas/proposal-0.1.schema.json` does not exist, and neither do the `diff` and `accept` commands in `crates/cli/src`. The schema test builds `jsonschema`: use the CL-02 build settings.
**Verdict**: ready

## 014 agent-propose

**Size**: 8, fits. AC-44 (4 items), AC-45 (3), AC-46 (1).
**Must not**:
- Must not call a live provider (the scope says "No live provider"); it is row 015.
- Must not take the list of changed element IDs from the reply: the tool computes it from the diff with the base (AC-46).
- Must not write a proposal for a bad reply (AC-45).
- Must not add a dependency outside `[workspace.dependencies]` of the root `Cargo.toml`, nor any not from crates.io.
**Depends on**: 005 and 013 (not merged). No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/agent/src/lib.rs` is a stub. There is no `propose` command, no LLM adapter trait and no reply schema. The schema test builds `jsonschema`: use the CL-02 build settings.
**Verdict**: ready

## 015 llm-provider-adapter

**Size**: 5, fits. AC-47 (4 items), AC-48 (1).
**Must not**:
- Must not choose or name a provider before D-21 is decided.
- Must not log or write the API key or the prompt text anywhere (AC-47, AC-48).
- Must not retry on a 4xx status other than 429.
- Must not call a real provider in a test: the tests use a local fake server (D-35).
**Depends on**: 014 (not merged). D-21 (open): the LLM provider and account. A person has to decide it.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/agent/src/lib.rs` is a stub. There is no adapter trait, no key handling and no `llm_request` or `llm_retry` log event. `.factory9/decisions/d-21-llm-provider-account.md` has `status: open`.
**Verdict**: blocked
**Needs**: D-21 decided (LLM provider and account)

## 016 cli-e2e-linux

**Size**: 3, fits. AC-49 (2 items), AC-50 (1).
**Must not**:
- Must not add command logic (the scope says "No new command logic").
- Must not weaken an output schema or an exit code of section 5.3 to make a scenario pass.
- Must not add a dependency outside `[workspace.dependencies]` of the root `Cargo.toml`, nor any not from crates.io.
**Depends on**: 012 and 014 (not merged). 012 is blocked. No open decision. No person or machine.
**Environment needs**: none beyond the Dev Container gates
**Already on main**: `crates/cli/tests/` has no `e2e.rs`. The commands the scenario runs (`propose`, `accept`, `validate`, `render`, `compile`, `generate-tests`, `verify`, `evidence`) do not exist in `crates/cli/src`.
**Verdict**: blocked
**Needs**: 012
