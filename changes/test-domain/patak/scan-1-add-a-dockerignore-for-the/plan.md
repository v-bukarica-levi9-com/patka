# Plan: Add a .dockerignore for the devcontainer build context

**Note for the plan gate: this plan depends on 001, which is now merged.** It builds on files that work item
`001-workspace-foundation` adds: `.devcontainer/Dockerfile`, `.devcontainer/devcontainer.json` and
`crates/cli/tests/devcontainer.rs`. The first build (2026-12-24, from `main` at `7a1666a`) stopped because 001 was not
merged yet. The owner answered (vedran.bukarica, 2026-12-24): merge 001 into `main`, then build this plan unchanged.
`origin/main` now has 001 (merge commit `f41697e`, PR #2); the three files are there, and `devcontainer.rs` has the
16 `ac07_*` tests and the helpers this plan names. So the plan and T1 stay exactly as they were; the next build starts
from that `main`.

All helper names, signatures and line references below were read from `origin/001-workspace-foundation` at `f2947df`.

## Summary

Add a root `.dockerignore` with two pattern lines, `*` and `!rust-toolchain.toml`. The Dev Container build
(`context: ".."`) then sends only the toolchain pin, and stops sending `target/` and `.git`. Add tests to the existing
`crates/cli/tests/devcontainer.rs`:
- They keep the ignore file in step with the `COPY`/`ADD` sources of `.devcontainer/Dockerfile` (AC-01, AC-02).
- They pin `build.context` and `build.dockerfile` (AC-03).

The change has one behaviour, so the plan is one task in one wave.

## Approach

- **`.dockerignore`**: a new file at the repository root (A-01). It is an allow-list (A-02): an optional `#` comment
  line, then `*`, then `!rust-toolchain.toml`. Today the Dockerfile copies one file from the context, at line 28 on 001:
  `COPY --chown=vscode rust-toolchain.toml /tmp/alg-toolchain/rust-toolchain.toml`.
- **`crates/cli/tests/devcontainer.rs`** (A-05) reuses these existing helpers from 001:
  - `fn read(rel: &str) -> String` (line 9). It panics with `{rel}: {e}`, so a missing file reads
    `.dockerignore: No such file or directory (os error 2)`.
  - `fn logical_lines(text: &str) -> Vec<String>` (line 14). It joins `\` continuations and drops comment lines.
  - `fn dockerfile() -> Vec<String>` (line 136).
  - The `serde_json::from_str(&read(".devcontainer/devcontainer.json"))` reading in
    `ac07_devcontainer_json_names_dockerfile_and_platform` (line 217). `serde_json` is a dependency of `cli`.
- **One shared COPY/ADD tokenizer**: `copied_toolchain_dir(lines: &[String]) -> Option<String>` (line 396) already
  splits a `COPY` line and drops its `--` flags. The new source check needs the same split. Move it into one private
  helper:
  - `fn copy_parts(line: &str) -> Option<(&str, Vec<&str>, Vec<&str>)>` returns the keyword, the `--` flags and the
    operands. It returns `None` for a line that does not start with `COPY ` or `ADD `.
  - `copied_toolchain_dir` calls it. Its behaviour stays the same: `COPY` lines only, first operand and last operand.
  - Its existing test `ac07_thr03_dockerfile_uses_only_the_pinned_rust_toolchain` still passes unchanged.
- **New private pure helpers**:
  - `ignore_patterns(&str) -> Vec<String>`: trims spaces and `\r`, then drops empty and `#` lines.
  - `ignore_shape_problems(&[String]) -> Vec<String>` (AC-01).
  - `context_sources(&[String]) -> Vec<String>` (AC-02, shell form only, A-03). It goes through `copy_parts`, skips a
    line with a `--from=` flag and keeps every operand except the last one, which is the destination.
  - `ignore_mismatch(&[String], &[String]) -> (Vec<String>, Vec<String>)`: returns the missing and the extra `!<source>`
    lines. It compares them as sets, so their order does not matter.
- **What does not change**: the Dockerfile, `devcontainer.json` and the 16 existing tests (out of scope).

## New dependencies

None. `serde_json` is a dependency of `cli`, and `toml` is a dev-dependency.

## Test approach

The test command is `cargo test --locked`. All project checks: `cargo fmt --check`,
`cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `cargo deny check`.

- **AC-01**: `ws09_ignore_shape_examples` checks every row of the AC-01 table. `ws09_dockerignore_shape` checks the
  real file.
- **AC-02**: `ws09_context_sources_examples` and `ws09_ignore_mismatch_examples` check every row of the AC-02 table.
  `ws09_dockerignore_matches_dockerfile_copies` checks the real files, and its failure message names each missing or
  extra pattern.
- **AC-03**: `ws09_build_context_is_root` checks `build.context == ".."` and `build.dockerfile == "Dockerfile"`. The 16
  existing tests still pass unchanged.
- **AC-04 and NFR-01**: manual. A person runs the "Dev Container context check" on a Linux ARM64 host with Docker.
  They stay with QA (the spec's Human checkpoint).

## Risks and assumptions

- The build needs 001 on `main` (owner answers A-01, A-02); it is merged at `f41697e`. If 001 changes `devcontainer.rs` or the Dockerfile
  before it merges, the implementer works against the merged version. The task depends on the helper names, not on
  line numbers.
- A later `COPY` of another file must also add a `!` line. The test makes this a deliberate failure.
- The check reads only the shell form with literal paths (A-03).

## Patterns used

- No row of the Patterns table in `architecture.md` (Errors, Config, Logging, Data access and the others) applies,
  because they cover product code. This change adds only test code and a Docker file.
- The plan follows the existing text-check style of `crates/cli/tests/devcontainer.rs`: pure helpers over
  `logical_lines`, tested on example rows, then a check of the real file.
- The COPY/ADD split is one shared helper, not a second copy.

## Risk

Low. Only the Dev Container image build reads the ignore file, and the rest of the change is tests. If an
allow-listed file were missing, the image build would fail at its `COPY`, which is loud and local. No product code or
data changes.

## How to undo

Revert the pull request. Nothing else is needed: there is no migration and no stored data.
