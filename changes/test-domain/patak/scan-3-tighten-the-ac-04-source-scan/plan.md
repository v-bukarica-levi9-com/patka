# Plan: tighten the AC-04 source scan so it skips only thread-scope spawns

## Summary

`hits()` in `crates/cli/tests/harness_lock.rs` skips every line where `scope` comes right before a banned pattern, so
`child_scope.spawn()` or `scope.output()` would pass the AC-04 scan. This plan replaces that exemption with the
closure rule of the spec (A-01): only for the pattern `.spawn(`, a line is skipped when every `.spawn(` on it is
followed (after leading spaces) by `|` or `move` + optional spaces + `|`, and the line has no `Command` (A-02). No
other pattern is ever skipped. A new test `hits_skips_only_thread_scope_spawns` pins the AC-03 table. One file, one
task, one wave.

**Precondition (answered, A-01 of the planner):** `harness_lock.rs` exists only on `main` (`c6b647b`, PR #8); this
branch is still at `f1f4326`. The owner confirmed that `origin/main` is merged into the branch before the build, so the
task is planned against `origin/main`'s `harness_lock.rs` (`hits()` at lines 86-93).

## Approach

- Change only `hits()` and its doc comment in `crates/cli/tests/harness_lock.rs`. Keep the line-based scan, the
  `file:line: pattern` output format, the pattern list, the `ScriptEnv` file rule and the `common/mod.rs` checks in
  `child_starts_go_through_common` unchanged.
- The closure rule applies only when `pattern == [".", "spawn("].concat()`. For each occurrence (`match_indices`), the
  rest of the line after the pattern is `trim_start()`ed and must start with `|`, or with `move` followed by
  `trim_start()` and `|`. Plus `!line.contains("Command")`. Std string methods only; no new crate.
- `harness_lock.rs` itself contains `ScriptEnv`, so the scan reads it too. Every string literal in the new code and
  test that contains a banned pattern (`.spawn(`, `.output(`, `.status(`) is built from pieces with `concat()`, as the
  existing pattern list does; otherwise `child_starts_go_through_common` would flag its own file.
- Reuse: the existing `hits()` stays the one scanner; the new test calls it directly. No helper moves to
  `common/mod.rs` (out of scope).

## Test approach

Command: `cargo test --locked -p cli --test harness_lock` (sandbox flags from the lessons file), then the full gates.

- AC-01, AC-02, AC-03: `hits_skips_only_thread_scope_spawns` asserts every row of the spec's AC-03 table exactly
  (including the three-line text giving `sample.rs:3: .spawn(` and the empty text giving `[]`). The implementer may
  add the remaining AC-01/AC-02 example rows (`s.spawn(|| work());`, `s.spawn(move|| work());`, `scope.spawn()`,
  `child_scope.spawn(`, `scope.spawn(|| run(Command::new("x")))`, `cmd.spawn()`, `child.wait_with_output()`) to the
  same table-driven test.
- AC-04: the existing `child_starts_go_through_common` passes unchanged on the merged branch; the only skipped `.spawn(`
  line is `scripts_doctor.rs:864`. The implementer runs the uncommitted checks of the AC-04 examples (rename to
  `child_scope`, add a `child_scope.spawn()` line, restore the old `hits()`) and reports them.
- AC-05: the four gates; the three lock tests are untouched (`git diff` shows changes only in `hits()`, its doc comment
  and the new test).

## Risks and assumptions

- A false hit (a closure spawn on a line that also names `Command`) is accepted by A-02; the fix is splitting the line.
- If the merge of `origin/main` has not happened, the file does not exist and the task cannot start.

## Patterns used

- Tests (`architecture.md` Patterns table, "Tests" row): integration tests in `crates/cli/tests/`; the scan in
  `harness_lock.rs` fails on direct child starts in `ScriptEnv` test files. The row already describes the target
  behaviour; no change to it.

## Risk

Low: only test code changes. If the rule is wrong, the scan is either too strict (a red test on a legitimate line) or
too loose (a missed direct child start that could let the `Text file busy` race back into the tests); no product code,
user or data is affected.

## How to undo

Revert the pull request. No data, migration or dependency to restore.
