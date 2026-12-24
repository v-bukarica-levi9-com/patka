# Tasks: scan-1-add-a-dockerignore-for-the

## Wave 1

### T1: Add a root .dockerignore allow-list and keep it in step with the Dockerfile

PREREQUISITE: work item 001-workspace-foundation is merged into main before this build (owner answer to A-01: merge 001 first, then build this plan unchanged). The runner does not list 001 as an open work item, so the plan has no `after`; the person who approves the plan makes sure 001 is merged first. `.devcontainer/` and `crates/cli/tests/devcontainer.rs` come from 001. If either is missing on the branch, stop and report it. Do not create them. Names were checked against `origin/001-workspace-foundation` at f2947df.
1) Create the root `.dockerignore` (A-01, A-02): an optional one-line `#` comment, then `*`, then `!rust-toolchain.toml`. Today's Dockerfile has one context copy: `COPY --chown=vscode rust-toolchain.toml /tmp/alg-toolchain/rust-toolchain.toml`.
2) In `crates/cli/tests/devcontainer.rs`, reuse the existing helpers. Do not copy them:
- `fn read(rel: &str) -> String`. It panics with `{rel}: {e}`, so a missing file reads `.dockerignore: No such file or directory (os error 2)`.
- `fn logical_lines(text: &str) -> Vec<String>`.
- `fn dockerfile() -> Vec<String>`.
- The `serde_json::from_str(&read(".devcontainer/devcontainer.json"))` reading in `ac07_devcontainer_json_names_dockerfile_and_platform`.
3) Move the COPY split that `fn copied_toolchain_dir(lines: &[String]) -> Option<String>` does inline (`strip_prefix("COPY ")`, `split_whitespace`, drop the `--` tokens) into one private helper, `fn copy_parts(line: &str) -> Option<(&str, Vec<&str>, Vec<&str>)>`. It returns (keyword, `--` flags, operands) for a line that starts with `COPY ` or `ADD `, and None otherwise. `copied_toolchain_dir` calls it and keeps its behaviour: `COPY` lines only, the first operand `rust-toolchain.toml`, the destination folder from the last operand.
4) Add these private pure helpers:
- `fn ignore_patterns(text: &str) -> Vec<String>`: trim spaces and `\r`, then drop empty and `#` lines.
- `fn ignore_shape_problems(patterns: &[String]) -> Vec<String>` (AC-01): the first pattern is `*`, and every later one starts with `!`. Messages: `.dockerignore has no patterns`, `first pattern is not *`, `pattern 3 node_modules does not start with !`.
- `fn context_sources(lines: &[String]) -> Vec<String>` (AC-02): use `copy_parts`, skip a line with a `--from=` flag, and keep every operand except the last one, which is the destination. Shell form only (A-03).
- `fn ignore_mismatch(patterns: &[String], sources: &[String]) -> (Vec<String>, Vec<String>)`: returns the (missing, extra) `!<source>` lines, compared as sets after the leading `*`.
5) Add these tests:
- `ws09_ignore_shape_examples`: every row of the spec's AC-01 table, including `\r` endings, comment and blank lines, the wrong order, `target`/`.git`, `*` only, and a third line without `!`.
- `ws09_context_sources_examples` and `ws09_ignore_mismatch_examples`: every row of the AC-02 table. That is today's line, an added `COPY ide/.node-version /tmp/n` (missing), an extra `!Cargo.lock`, `COPY --from=builder /out/x /x` (ignored), `ADD a.txt b.txt /dst/` in any order, and no COPY with only `*`.
- `ws09_dockerignore_shape` and `ws09_dockerignore_matches_dockerfile_copies`: on the real files, failing with a message that names each missing or extra pattern.
- `ws09_build_context_is_root` (AC-03): `build.context == ".."` and `build.dockerfile == "Dockerfile"`.
6) Leave the 16 existing `ac07_*` tests unchanged. Change the module doc comment (`//! Dev Container definition checks (AC-07, THR-03). Reads files only.`) so that it also names WS-09.
AC-04 and NFR-01 are manual: the Dev Container context check needs a container host, so they get no test.
The checks `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` and `cargo deny check` must pass.

- Acceptance: AC-01, AC-02, AC-03, AC-04, NFR-01
- Files: `.dockerignore`, `crates/cli/tests/devcontainer.rs`
