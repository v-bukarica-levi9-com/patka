# Plan: test that decision ids in .factory9/decisions are unique

## Summary

QA sent the work back to the spec. The spec now says what was decided, and the code built in T1 and T2 stays as it is:
(1) the real-folder test fails on an empty `.factory9/decisions/` (A-08). The pure check still passes on no files.
(2) An id number is at most 4 294 967 295. A larger one fails with `is not D-<number>` (A-07).
(3) The rename D-80 → D-83 (T1) is allowed by the narrowed Out of scope line.
(4) WS-15 is added by the capabilities gate, not by the build.
T1 and T2 are merged and stay exactly as they are. A new wave 3 (T3) adds tests for the new AC-05 rows of the spec
(`D-4294967295` read, `D-4294967296` and `D-99999999999` rejected). It also gives the empty-folder assert of
`decision_ids_are_unique` a message, so that failure explains itself. No dependency, and no change to
`.factory9/`.

## Approach

- T1 (merged): rename this work item's decision file to `d-83-the-work-item-builds-no-roadmap-row.md`, id D-83. The
  branch now has 83 files, D-01..D-83, all unique.
- T2 (merged): `decision_id`, `check_decision_ids`, `only_md`, `decision_files` and six tests in
  `crates/cli/tests/repo_files.rs`.
- T3: add only example rows and an assert message in the same file. It reuses `check_decision_ids`, `p()` and the
  `one` closure of `decision_ids_unreadable_examples`. `decision_id` already parses into `u32`, so the limit rows pass
  with no code change.

## Test approach

Command: `cargo test --locked -p cli --test repo_files` (part of the `cargo test --locked` gate).
- AC-01: `decision_ids_are_unique`. The real folder passes with 83 ids. It fails on 0 ids (`read > 0`, which T3 gives
  a message). The empty-folder and duplicate-copy rows are manual mutations in a scratch copy, and they stay with QA.
- AC-02: `decision_ids_duplicate_examples`, including `check_decision_ids(&[]) == Ok(0)`.
- AC-03: `decision_ids_several_duplicates_one_failure`.
- AC-04: `decision_id_read_only_from_front_matter`.
- AC-05: `decision_ids_unreadable_examples` (T3 adds rows d-97, d-98 and d-99) and `decision_files_only_md`.

## Risks and assumptions

- Holdout scenarios S-01, S-12 and S-26 predate the spec revision. The scenario step rewrites them; the plan does not
  change for them.
- If another work item merges a D-83 first, the new test names the clash at merge time.

## Patterns used

- "Tests" row of the Patterns table in `architecture.md`: an integration test in `crates/cli/tests/` that uses the
  shared `common` helpers and never writes to the repository (example: `crates/cli/tests/repo_files.rs`).

## Risk

Low. The change adds a repository test and renumbers this work item's own decision record. No product code, data or
dependency changes. The worst case is a false gate failure on a valid decision file, which blocks merges until the
reader is fixed.

## How to undo

Revert the pull request. That also restores the decision file's old name and id D-80, which clashes with main's D-80;
renumber it by hand if the decision is kept. There is no migration, data or dependency to undo.
