# Plan: align-work-items-with-rules

## Summary

Add `docs/work-item-review.md`. It reviews the roadmap rows 002 to 030 against `AGENTS.md`, `.factory9/lessons.md`,
the system spec, the decisions and the code on `main`. Also add `crates/cli/tests/work_item_review.rs`, which checks
the document's structure, size counts, environment items and summary table. No other file changes (AC-12).

**Revision after the plan score.** The planner now fixes every verdict, every `Order` value, every size count and every
row's environment needs in this plan (table below). One task (T1) writes the summary table and the environment section
and owns them. No later task changes them or an earlier task's sections. The document work is cut into three tasks
(002–008, 009–016, 017–030), each under 350 lines. The test is cut into three tasks (parsing and sections; layout, size
and must-not; depends-on, environment and table). A small last task adds the tests on the real document. It may only
fix format slips, because every value comes from this plan.

**Send-back by the work item review (F-2).** T1 to T7 are merged and stay as they are. A new wave 5 adds T8. The
Needs lines of the IDE rows did not name everything a person must provide. Row 028 left out Node.js and pnpm, and rows
024, 026, 027 and 028 build or drive the Tauri app, which needs WebKitGTK. The sandbox has no WebKitGTK
(`pkg-config --exists webkit2gtk-4.1` fails). T8 adds these resources to the four Needs lines and states under
Already on main for 026, 027 and 028 that WebKitGTK is missing. The Environment needs parts stay as they are:
WebKitGTK is not one of the eight AC-07 items, and `check_environment` would reject it there. Only
`docs/work-item-review.md` changes. The test stays the same, and its checks already accept extra text on a Needs line.
The reviewer's smaller points (a leftover `#![allow(dead_code)]`, duplicated slicing helpers) are not open findings,
so this fix plan leaves them out.

**Send-back by QA (AC-07, AC-11 fail on row 022).** T1 to T8 are merged and stay as they are. A new wave 6 adds T9 and
T10. Row 022's test is a Vitest test (system spec AC-64: "A Vitest test loads the Wasm module ..."), so the row needs
Node.js and pnpm. The plan's fixed-values table left this out, and T5 copied the gap. T9 sets row 022's
`**Environment needs**:` to `Node.js and pnpm; network beyond github.com and index.crates.io` and adds Node.js and pnpm
to its Needs line. The verdict stays `blocked`. T9 also handles QA's low AC-07 finding: a note under `**Already on
main**:` of row 009. If row 006 picks LLVM, every later full-workspace build (011, 012, 016, 017, 020, 027 and on) needs
LLVM and clang too. Those rows are blocked through 006 or 009 already, so no verdict or table line changes. T10 handles
the low AC-10 finding. It removes the leftover `#![allow(dead_code)]` and its stale comment from the test file, and
removes any item that is then truly unused. It changes no check. `check_environment` already accepts the new 022 value,
because `Node.js and pnpm` is one of the eight items and it says `no`. So T9 needs no test change, and T9 and T10 touch
different files and can share a wave.

## Approach

- **Document** (`docs/work-item-review.md`, English). Layout from the spec: the title, `## Summary` (a short intro and
  the table `| Order | Row | Feature | Verdict |`), `## Environment today`, then one `## <id> <feature>` section per
  row, in id order, each with the six parts and the verdict tail of AC-03.
- **Fixed values** (the planner computed them from the files on `main`; the implementers copy them):

  | Order | Row | Feature | Size | Environment needs | Verdict | Needs (blocked) / reason |
  |---|---|---|---|---|---|---|
  | 1 | 002 | graph-schema-and-semantics | 8, fits | none | ready | |
  | 2 | 003 | validator | 15, does not fit | none | change before running | split; `docs/diagnostics.md` and `crates/cli/tests/diagnostics_doc.rs` already exist on `main` (extend, not create) |
  | 3 | 004 | reference-interpreter | 11, fits | none | ready | |
  | 4 | 005 | static-render | 8, fits | none | ready | |
  | 5 | 006 | backend-spike | 5, fits | LLVM and clang | blocked | a build environment with LLVM 23 and clang (`LLVM_MAJOR=23` in `.devcontainer/Dockerfile`) |
  | 6 | 007 | contract-schema | 8, fits | none | ready | |
  | 7 | 008 | test-generator | 6, fits | none | ready | |
  | 8 | 010 | sandboxed-runner | 9, fits | none | ready | |
  | 9 | 009 | native-compiler-linux-arm64 | 9, fits | LLVM and clang | blocked | 006; LLVM and clang |
  | 10 | 011 | verify-checks | 21, does not fit | none | blocked | 009; then the split's blocks |
  | 11 | 012 | evidence-manifest | 12, fits | none | blocked | 011 |
  | 12 | 013 | change-review | 6, fits | none | ready | |
  | 13 | 014 | agent-propose | 8, fits | none | ready | |
  | 14 | 015 | llm-provider-adapter | 5, fits | none | blocked | D-21 decided (LLM provider and account) |
  | 15 | 016 | cli-e2e-linux | 3, fits | none | blocked | 012 |
  | 16 | 017 | wasm32-target | 6, fits | LLVM and clang | blocked | 016; LLVM and clang |
  | 17 | 018 | macos-arm64-target | 2, fits | macOS ARM64 machine | blocked | 016; D-47, D-48; the macOS ARM64 machine |
  | 18 | 019 | windows-x86-64-target | 7, fits | Windows x86_64 machine with MSVC Build Tools and Windows SDK | blocked | 016; D-47, D-48; the Windows machine |
  | 19 | 020 | performance-report | 5, fits | LLVM and clang | blocked | 017; LLVM and clang |
  | 20 | 021 | ide-foundation | 5, fits | Node.js and pnpm; network beyond github.com and index.crates.io | blocked | Node.js 26.15.1 and pnpm 12.30.1 (`.devcontainer/Dockerfile`), registry.npmjs.org |
  | 21 | 022 | browser-core | 3, fits | Node.js and pnpm; network beyond github.com and index.crates.io | blocked | 021; Node.js and pnpm (T9); the `wasm32-unknown-unknown` target (only `aarch64-unknown-linux-gnu` is installed) |
  | 22 | 023 | svg-editor-prototype | 3, fits | Node.js and pnpm | blocked | 022; Node.js and pnpm |
  | 23 | 024 | tauri-app-shell | 8, fits | Node.js and pnpm | blocked | 022, 023; Node.js and pnpm; a build environment with WebKitGTK (T8) |
  | 24 | 025 | svg-editor-editing | 6, fits | Node.js and pnpm | blocked | 023, 024; Node.js and pnpm |
  | 25 | 026 | ide-agent-panel | 5, fits | Node.js and pnpm | blocked | 025; Node.js and pnpm; a build environment with WebKitGTK (T8) |
  | 26 | 027 | ide-compile-verify-evidence | 6, fits | Node.js and pnpm | blocked | 012, 025; Node.js and pnpm; a build environment with WebKitGTK (T8) |
  | 27 | 028 | ide-e2e | 7, fits | Node.js and pnpm; display for a desktop or browser test; network beyond github.com and index.crates.io | blocked | 026, 027; Node.js and pnpm; a build environment with WebKitGTK (T8); a display; browser downloads |
  | 28 | 029 | release-acceptance | 4, fits | macOS ARM64 machine; Windows x86_64 machine with MSVC Build Tools and Windows SDK | blocked | 018, 019, 020, 028; D-03, D-47, D-48; both machines |
  | 29 | 030 | release-packaging-and-signing | 3, fits | macOS ARM64 machine | blocked | 029; D-48, D-69; the macOS ARM64 machine |

  "none" in the table means the exact text `none beyond the Dev Container gates`. Rules behind the table:
  - Order: dependencies first, then by id. 010 comes before 009 because 009 depends on 010.
  - `memory for a default build` is never a row need: lesson CL-02 gives the working build settings. A row that builds
    `jsonschema` names CL-02 in its `**Already on main**:` part and its test lines.
  - A row with no "Must not" lines today is not a conflict. The section's `**Must not**:` part supplies the lines.
  - 017 embeds wasmtime as a crate from crates.io, so `wasm runtime` (a wasmtime binary) is not its need. LLVM is,
    for wasm32 code generation.
  - The splits. 003a `validator-core`: AC-08, AC-09, AC-11 and AC-10 items 1–5 (`UNDEFINED_VALUE`, `DUPLICATE_ID`,
    `VALUE_NOT_AVAILABLE`, `ARG_COUNT`, `UNKNOWN_CALLEE`) = 10, depends_on 002. 003b `validator-type-rules`: AC-10
    items 6–10 (`TYPE_MISMATCH` call argument, `CYCLIC_CALL`, `MISSING_ENTRY`, `TYPE_MISMATCH` condbr,
    `TYPE_MISMATCH` ret) = 5, depends_on 003a. 011a `verify-core`: AC-32, AC-33, AC-35 = 11, depends_on 004, 008, 009.
    011b `verify-statuses-and-limits`: AC-34, AC-36, AC-37, AC-86 = 10, depends_on 011a.
- **Environment today** (T1): eight lines, `- <item>: yes|no. Source: <source>`, all `no`. The sources: `Node.js and
  pnpm`: the `AGENTS.md` line "The build environment has no Node.js or pnpm". `LLVM and clang`: `command -v clang
  llvm-config` prints nothing (the Dev Container installs `llvm-23` and `clang-23`). `wasm runtime`: `command -v
  wasmtime` prints nothing. `memory for a default build`: CL-02. `network beyond …`: CL-03. `display …`: no
  `/tmp/.X11-unix` and no `Xvfb`. Both machines: `uname -sm` prints `Linux aarch64`.
- **Test** (`crates/cli/tests/work_item_review.rs`, std only, A-05). One pure function,
  `check_review(doc: &str, rows: &[Row], spec: &str) -> Vec<String>`, returns every failure message. It calls one
  check function per group: `check_sections` (T2), `check_layout`, `check_size` and `check_must_not` (T4), and
  `check_depends_on`, `check_environment` and `check_table` (T6). T2 also writes the shared parsers (`load_rows`,
  `size_count`, `sections`, `part`) and the fixture builder `valid_doc(rows, spec)`. The builder makes a complete valid
  document, so each later check still passes on it. The in-memory tests change one thing in that text.
- Reuse: `common::workspace_root()` from `crates/cli/tests/common/mod.rs` (lesson CL-04). No `CARGO_MANIFEST_DIR` and no
  process start. `crates/cli/tests/diagnostics_doc.rs` is the example of a test that reads a document under `docs/`.

## New dependencies

None. The test uses std only. No `Cargo.toml` or `Cargo.lock` change.

## Test approach

Command: `cargo test --locked -p cli --test work_item_review`, and the four gates of `AGENTS.md`. In the sandbox, build
with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_CODEGEN_UNITS=16 CARGO_BUILD_JOBS=1` and a target directory under
`/tmp` (CL-02). Grep the output for `FAILED` (CL-08).

| Criterion | Tests |
|---|---|
| AC-01 | T2 `ac01_missing_section_names_id`, `ac01_twice_names_id`, `ac01_wrong_feature_names_id`; T7 `ac01_real_document_has_one_section_per_row` (a missing file names `docs/work-item-review.md`) |
| AC-02 | T2 `ac02_removed_017_section_fails`, `ac02_rows_outside_002_030_fail` |
| AC-03 | T4 `ac03_*` (one test per row of the AC-03 examples table); T7 `ac03_ac04_ac05_real_document_layout` |
| AC-04 | T2 `ac04_real_spec_counts` (002 = 8, 011 = 21); T4 `ac04_*` (wrong count, `21, fits`, 12 fits, 13 does not fit, not-fit with fewer than two blocks); T7 on the real document |
| AC-05 | T4 `ac05_section_without_must_not_line_fails`; T7 on the real document. Manual part: T1, T3, T5 |
| AC-06 | T6 `ac06_missing_depends_on_id_fails`; T7 `ac06_ac07_ac09_real_document_table_and_environment`. Manual part: T1, T3, T5 |
| AC-07 | T6 `ac07_*` (each row of the AC-07 examples table); T7 on the real document. Manual part: T9 adds Node.js and pnpm to row 022 (QA send-back) and the LLVM note under 009 |
| AC-08 | Manual (the reviewer). The plan table fixes each verdict; T1, T3, T5 copy them; T8 completes the Needs lines of 024, 026, 027 and 028 (F-2) |
| AC-09 | T6 `ac09_*` (each row of the table-state examples); T7 on the real document |
| AC-10 | T7: the four gates pass with the full document; T2 uses `common::workspace_root()`; T10 removes the blanket `dead_code` allow, and clippy `-D warnings` then proves no item is unused |
| AC-11 | Manual. T1, T3, T5 write English, with roles and decision ids only; T9 makes row 022's Environment part hold what AC-07 asks |
| AC-12 | Manual. Every task lists only the two files; T7 runs the diff command |

## Risks and assumptions

- The verdicts are judgement. The planner fixed them against the AC-08 rules and the files on `main`. The work item
  reviewer checks them (AC-08). A doc task that finds a fact against the table writes it in its output notes and keeps
  the table value.
- `022`'s network need assumes that installing the `wasm32-unknown-unknown` target needs `static.rust-lang.org`, a host
  outside CL-03's list.
- A blocked chain: because 006 needs LLVM, 009, 011, 012, 016 to 020, 027, 029 and 030 are blocked through it or
  through other blockers. This is the main message for the owner.

## Patterns used

- Tests: an integration test in `crates/<crate>/tests/` that reads a document under `docs/` and never writes to the
  repository, with shared helpers from `crates/cli/tests/common/mod.rs` (`crates/cli/tests/diagnostics_doc.rs`).

## Risk

Low: the change adds one document and one read-only test. No product code, data or configuration changes. A wrong
verdict could only mislead the owner's later edits of work items, and the owner reviews the document first.

## How to undo

Revert the pull request. Nothing else depends on the two files.
