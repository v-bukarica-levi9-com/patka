# Tighten the AC-04 source scan so it skips only thread-scope spawns

## Summary

The source scan `child_starts_go_through_common` in `crates/cli/tests/harness_lock.rs` (added by work item `scan-2-remove-etxtbsy-flakiness-from`, its AC-04) uses `hits()` to find direct child starts and file writes in the test files that use `ScriptEnv`. Today `hits()` skips every line that contains `scope` right before the banned pattern (`!l.contains(&["scope", pattern].concat())`). So `child_scope.spawn()`, `scope.output()` or `my_scope.status()` on a `Command` would pass the scan, and the harness lock could be bypassed without a red test. QA of scan-2 reported this as a low finding. The scan-2 spec does not allow the exemption at all; it was added so that `scope.spawn(move || {` in `fake_tool_exec_under_parallel_spawns` (`scripts_doctor.rs:864`) does not count as a child start.

After this change, `hits()` skips a line only when every `.spawn(` on it starts a closure (`.spawn(|` or `.spawn(move |`) and the line has no `Command`. `std::process::Command::spawn` takes no argument, so such a call is never a child start. No other pattern is ever skipped. A new unit test feeds `hits()` sample lines, `child_scope.spawn(` among them. Only test code in `harness_lock.rs` changes.

**Decision on the draft's options:** the draft offers "match closure usage" or "list the exempt line numbers in the test". This spec takes the closure rule (A-01). A list of line numbers breaks each time someone edits `scripts_doctor.rs` above line 864.

**Dependencies:** `harness_lock.rs` exists on `main` (merged with PR #8, commit `c6b647b`). This work item's branch was cut at `f1f4326`, before that merge, so it must contain `main` before planning (Human checkpoints). No other dependency on systems, data or people.

**Impact on data, security and privacy:** none. Test code only. It handles no personal data, secrets or outside input.

**Size:** one small pull request in this project. It changes one file.

## User stories

- **P1**: As a developer or factory agent, I want the AC-04 scan to fail when a test starts a child outside `common`, whatever the variable is named, so that the `Text file busy` race cannot come back unseen.
- **P2**: As a QA agent, I want a test that pins exactly which lines the scan skips, so that a looser exemption fails a test.

## Acceptance criteria

- **AC-01** (check: unit): Given `hits(file, text, pattern)` in `harness_lock.rs`, when `pattern` is `.spawn(` and a line contains it, then the line is skipped only if both hold: (1) after each `.spawn(` on the line, the text with leading spaces removed starts with `|` or with `move` followed by optional spaces and `|`; (2) the line does not contain `Command`. Every other line that contains `.spawn(` is a hit, written as `<file>:<line>: .spawn(`.
- **AC-02** (check: unit): Given `hits()`, when `pattern` is any pattern other than `.spawn(` (`.output(`, `.status(`, `fs::write(`, `fs::copy(`, `File::create(`, `OpenOptions`), then every line that contains it is a hit. No word before the pattern (`scope` or any other) makes it skip the line.
- **AC-03** (check: unit): Given a new test `hits_skips_only_thread_scope_spawns` in `harness_lock.rs`, when it calls `hits("sample.rs", …)` on each sample line of the AC-03 examples, then each result equals the expected result in that table exactly, including the `child_scope.spawn(` samples. The sample strings and the patterns are built from pieces (for example `["child_scope", ".", "spawn()"].concat()`), so the scan of `harness_lock.rs` does not match its own samples.
- **AC-04** (check: unit): Given the test files on the base branch, when `child_starts_go_through_common` runs, then it passes. The only skipped `.spawn(` line in the scanned files is `scripts_doctor.rs:864` (`scope.spawn(move || {`). `common/mod.rs` still counts exactly one `.spawn(` (in `spawn_command`). The scanned files, the patterns and the failure message (`child starts outside common:` followed by `file:line: pattern` lines) do not change.
- **AC-05** (check: unit): Given the change, when the gates run (`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `cargo deny check`), then all pass. The three lock tests of `harness_lock.rs` and all other tests keep their assertions. Only `hits()`, its doc comment and the new test of AC-03 change in `harness_lock.rs`.

## Examples

AC-01 and AC-02: `hits()` on one line (file `sample.rs`, line 1).

| Line | Pattern | Today | After the change |
|---|---|---|---|
| `scope.spawn(move \|\| {` | `.spawn(` | no hit | no hit (closure, no `Command`) |
| `s.spawn(\|\| work());` | `.spawn(` | hit (no `scope` before it) | no hit (closure) |
| `s.spawn(move\|\| work());` | `.spawn(` | hit | no hit (closure) |
| `let c = child_scope.spawn().unwrap();` | `.spawn(` | no hit | `sample.rs:1: .spawn(` |
| `child_scope.spawn(` | `.spawn(` | no hit | `sample.rs:1: .spawn(` (nothing after `(`) |
| `scope.spawn()` | `.spawn(` | no hit | `sample.rs:1: .spawn(` |
| `scope.spawn(move \|\| Command::new("x").spawn())` | `.spawn(` | no hit | `sample.rs:1: .spawn(` (second `.spawn(` has no closure, and the line has `Command`) |
| `scope.spawn(\|\| run(Command::new("x")))` | `.spawn(` | no hit | `sample.rs:1: .spawn(` (the line has `Command`) |
| `cmd.spawn()` | `.spawn(` | `sample.rs:1: .spawn(` | `sample.rs:1: .spawn(` |
| `scope.output()` | `.output(` | no hit | `sample.rs:1: .output(` |
| `child_scope.status()` | `.status(` | no hit | `sample.rs:1: .status(` |
| `child.wait_with_output()` | `.output(` | no hit | no hit (`_output(` is not `.output(`) |

AC-03: the sample test (each row is one call; a multi-line text gives its line numbers).

| Text passed to `hits("sample.rs", text, pattern)` | Pattern | Expected result |
|---|---|---|
| `scope.spawn(move \|\| {` | `.spawn(` | `[]` |
| `let c = child_scope.spawn().unwrap();` | `.spawn(` | `["sample.rs:1: .spawn("]` |
| `child_scope.spawn(move \|\| Command::new("x").spawn())` | `.spawn(` | `["sample.rs:1: .spawn("]` |
| `scope.output()` | `.output(` | `["sample.rs:1: .output("]` |
| `child_scope.status()` | `.status(` | `["sample.rs:1: .status("]` |
| three lines: `scope.spawn(move \|\| {`, `x();`, `child_scope.spawn()` | `.spawn(` | `["sample.rs:3: .spawn("]` |
| `""` (empty text) | `.spawn(` | `[]` |

AC-04: the real scan.

| State | Action | Expected result |
|---|---|---|
| Base branch (`scripts_doctor.rs:864` is `scope.spawn(move \|\| {`) | `cargo test --locked -p cli --test harness_lock` | all tests pass |
| Implementer's check, not committed: rename `scope` to `child_scope` at `scripts_doctor.rs:862-864` | the same command | still passes (closure rule, not a name rule) |
| Implementer's check, not committed: add `let _ = child_scope.spawn();` to a scanned file | the same command | `child_starts_go_through_common` fails and names `<file>:<line>: .spawn(` |
| Implementer's check, not committed: put back today's `hits()` | the same command | `hits_skips_only_thread_scope_spawns` fails |

## Human checkpoints

- This work item's branch must contain `main` at or after commit `c6b647b` (PR #8, which adds `harness_lock.rs`) before planning starts. Blocks: plan.

## Out of scope

- Must not change any file other than `crates/cli/tests/harness_lock.rs`. In particular, must not change `crates/cli/tests/common/mod.rs`, `scripts_doctor.rs` or the other `scripts_*` tests.
- Must not change the list of patterns, the rule for which files are scanned (they contain `ScriptEnv`), or the checks on `common/mod.rs`.
- Must not add a crate (for example `regex` or `syn`), change any `Cargo.toml` or `Cargo.lock`.
- Must not change or weaken the three lock tests (`spawn_waits_for_write`, `spawns_share_the_lock`, `write_waits_for_spawn`).
- Parsing Rust properly (multi-line calls, comments, strings). The scan stays line-based, as today.
- Updating the `architecture.md` "Tests" row. It already says the scan fails on a direct `spawn`, which this change makes true.

## Edge-case scan

- `observability`: covered by AC-04. The failure message still names the file, the line and the pattern.
- `terminology`: assumed (A-04). The spec uses the harness names of the scan-2 spec and the code.
- `lifecycle`, `identity`, `data-volume`, `concurrency`, `outside-calls`, `ui-states`, `accessibility`, `rate-limits`, `compliance`: n/a (see edge-cases.json).

## AC coverage

Roadmap row: none. This is a fix to test code, proposed by the curator from a QA finding of work item `scan-2-remove-etxtbsy-flakiness-from`. No system spec criterion belongs to it.

## Sources

- Work item text and the QA finding (low): "`hits()` skips lines containing `scope.spawn(`".
- `crates/cli/tests/harness_lock.rs` on `origin/main` (`c6b647b`): `hits()` at lines 86-93, `child_starts_go_through_common` at lines 95-143.
- `crates/cli/tests/scripts_doctor.rs` on `origin/main`: `std::thread::scope(|scope|` at line 862, `scope.spawn(move || {` at line 864. A grep of `crates/cli/tests` on `origin/main` finds no other `scope` before a banned pattern.
- `crates/cli/tests/common/mod.rs` on `origin/main`: `spawn_command` with the one `cmd.spawn()` (line 37).
- `changes/test-domain/patak/scan-2-remove-etxtbsy-flakiness-from/spec.md` on `origin/main`: AC-04 and its examples.
- `architecture.md` on `origin/main`: the "Tests" row of the Patterns table.
- `/workspace/AGENTS.md` (the gates, "Must not" lines) and `.factory9/lessons.md` (sandbox build flags, running one test file).

## Assumptions

- **A-01**: The exemption is the closure rule of AC-01, not a list of exempt line numbers. Why: `Command::spawn` takes no argument, so `.spawn(` followed by a closure cannot be a child start. A line-number list breaks when anyone edits the file above it.
- **A-02**: A line that has a closure `.spawn(` and also `Command` is a hit, even if the `Command` is only passed into the closure. Why: the scan is line-based and cannot tell a `Command` that is only built from one that is spawned. A false hit is fixed by splitting the line; a missed child start brings the `Text file busy` race back. The work item's draft also says "no Command".
- **A-03**: The new test sits in `harness_lock.rs` next to `hits()`, named `hits_skips_only_thread_scope_spawns`. Why: `hits()` is private to that test binary, and the scan-2 tests live there.
- **A-04**: The spec and the new test use the names of the code and the scan-2 spec: `hits()`, `ScriptEnv`, `common`, "child start" for a `Command` spawn, and "thread-scope spawn" for `std::thread::Scope::spawn`. The doc comment of `hits()` uses the same words. Why: one term per idea, as in the existing code.
