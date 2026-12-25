# Remove ETXTBSY flakiness from the script test harness

## Summary

The script tests (`scripts_doctor.rs`, `scripts_setup.rs`, `scripts_run_check.rs`) sometimes fail with `uname: Text file busy`. QA saw this in `ac13_unsupported_system_table` in 1 of 17 full-suite runs. The cause is in the fake-tool harness in `crates/cli/tests/common/mod.rs`. `ScriptEnv::write_exe` (lines 280-281 on branch `local-setup-tools`) writes `bin/<name>` with `fs::write` and then sets mode 755. The tests in one test binary run in parallel threads. If another thread starts a child (fork, then exec) while the file is open for writing, the child inherits the write handle and holds it until its own exec. If a script execs the fake during that time, Linux refuses with `ETXTBSY`. Each failed run means re-running the whole gate, and people start to doubt red results.

After this change, a process-wide lock in `common/mod.rs` (A-01) does two things. Writing a harness file holds the write side. Starting a child holds the read side, but only for the `spawn()` call, not while the child runs. A deterministic lock test (AC-02) proves it, and so does a stress test (AC-03). Only test code changes. The runner check stays `cargo test --locked`, and no dependency is added.

**Revision (sent back by spec_rescore):**
- AC-04 now bans the calls that start a child or write a file (`.spawn(`, `.output(`, `.status(`, …). It no longer bans `Command::new(`, so test files can still build a `Command` for `common::run_command(&mut cmd)`.
- A-01 is narrowed. The read lock covers `spawn()` only, so a writer never waits for a running child.
- AC-02 is a new deterministic test of the lock.
- A-07 covers lock fairness.

**Decision against the draft:** the draft also allows "retry the spawn on ETXTBSY". This spec does not use it. The exec that fails is the shell's exec of `uname`, not the test's own `spawn()`. The test never sees `ETXTBSY`, so it cannot retry it. Re-running a whole script on that error could also hide real faults. The draft's "write all fakes before spawning" already holds within one test. The race is between threads, so it needs the lock.

**Dependencies:** the harness exists only on branch `local-setup-tools`, which is not merged to `main`. That work item must merge first (Human checkpoints). There is no other dependency on a system, data or a person.

**Impact on data, security and privacy:** none. The change is test code only and handles no personal data, secrets or outside input.

**Size:** one small pull request in this project.

## User stories

- **P1**: As a developer or factory agent who runs `cargo test --locked`, I want the script tests to pass every time the scripts are correct, so that a red result always means a real fault.
- **P2**: As a QA agent, I want tests that fail if the harness race comes back, so that the fix stays in place.

## Acceptance criteria

- **AC-01** (check: unit): Given the harness in `common/mod.rs`, when it creates, copies or writes a file under a `ScriptEnv` folder (`write_exe` and so the `fake_*` helpers, `write_repo_file`, `copy_tree`, `ScriptEnv::new`), then it holds the write side of the harness lock from before the file is opened until the file is closed and its mode is set. When it starts any child process (`spawn_command`, `run_command`, `run_script`, `run_alg`, `workspace_packages`), it holds the read side only during `spawn()`. It releases the read side before it writes stdin or waits for the child.
- **AC-02** (check: unit): Given the new test file `crates/cli/tests/harness_lock.rs`, when its three lock tests run, then all three hold:
  - (a) While the test holds `common::lock_writes()`, a thread that calls `common::run_command` on `true` has not returned after 300 ms. It returns with exit 0 within 10 s after the guard is dropped.
  - (b) While the test holds `common::lock_spawns()`, a thread that calls `common::run_command` on `true` returns with exit 0 within 10 s, so children do not block each other.
  - (c) While the test holds `common::lock_spawns()`, a thread that calls `ScriptEnv::fake_tool` has not returned after 300 ms. It returns within 10 s after the guard is dropped.
- **AC-03** (check: unit): Given a new test `fake_tool_exec_under_parallel_spawns` in `scripts_doctor.rs`, it runs 8 threads, each doing 50 rounds in its own `ScriptEnv`. Each round rewrites the fake `probe` with `fake_tool` (it prints the round number). It then runs the one-line script `scripts/probe-run` (`exec probe`) with `run_script(Shell::Dash, "probe-run", &[], None, &[])`. When the test runs, then all 400 runs exit 0 and each prints its own round number, and no stderr contains `Text file busy`. When a run fails, the assertion message names the thread, the round and the stderr.
- **AC-04** (check: unit): Given the test `child_starts_go_through_common` in `harness_lock.rs`, when it scans the source of every `crates/cli/tests/*.rs` file that contains `ScriptEnv` (today `scripts_doctor.rs`, `scripts_setup.rs`, `scripts_run_check.rs` and `harness_lock.rs`), then:
  - No scanned file contains `.spawn(`, `.output(`, `.status(`, `fs::write(`, `fs::copy(`, `File::create(` or `OpenOptions`.
  - `common/mod.rs` contains `.spawn(` exactly once (in `spawn_command`), and contains `.output(` and `.status(` zero times.
  - On a match, the test fails and names the file, the line number and the pattern.
  - Building a `Command` (`Command::new(`) is allowed.
  - The scan builds its patterns from pieces (for example `[".", "spawn("].concat()`), so `harness_lock.rs` does not match itself.
- **AC-05** (check: manual): Given the change is built, when QA runs the full suite 20 times (`for i in $(seq 20); do cargo test --locked 2>&1; done | tee /tmp/runs.log`), then `grep -c "Text file busy" /tmp/runs.log` prints `0` and `grep -c FAILED /tmp/runs.log` prints `0`. Named check: "ETXTBSY repeat run".
- **AC-06** (check: unit): Given the existing script tests in `scripts_doctor.rs`, `scripts_setup.rs` and `scripts_run_check.rs`, when `cargo test --locked` runs, then they pass and still assert what they assert today. No test is deleted or weakened, and none is marked `#[ignore]` or limited to one thread. Two call sites change only in how they start a child, and both now go through `common::run_command`: `run_real` in `scripts_run_check.rs` (`cmd.output()` today) and `nfr03_git_modes` in `scripts_doctor.rs` (`.output()` on `git` today).

## Examples

AC-01: the lock.

| Starting state | Action | Today | After the change |
|---|---|---|---|
| Thread A is inside `write_exe("uname", …)` with the file open | Thread B calls `run_script(...)` | B forks at once. B's child inherits A's write handle until it execs | B waits until A has closed the file and set mode 755, then spawns |
| Thread B is inside `spawn()` of `run_script` | Thread A calls `fake_tool("rustup", …)` | A opens the file at once | A waits until B's `spawn()` returns (the child has exec'd), then writes |
| Thread B's child is running (B is in `wait_with_output`) | Thread A calls `fake_tool("rustup", …)` | A writes at once | A writes at once. The read side is released after `spawn()` |
| Threads B and C both call `run_script` | - | Both spawn | Both spawn without waiting for each other (shared read side) |
| A test panicked while it held the lock | Another test calls `fake_tool` | n/a | The call goes on (the poisoned lock is taken over, A-03) |

AC-02: the lock tests (`harness_lock.rs`).

| Test | Guard held by the test | Other thread | Expected result |
|---|---|---|---|
| (a) `spawn_waits_for_write` | `lock_writes()` | `run_command(Command::new("true"))` | not returned at 300 ms; after the guard drops, returns exit 0 within 10 s |
| (b) `spawns_share_the_lock` | `lock_spawns()` | `run_command(Command::new("true"))` | returns exit 0 within 10 s with the guard still held |
| (c) `write_waits_for_spawn` | `lock_spawns()` | `te.fake_tool("probe", &[], ("x", 0))` | not returned at 300 ms; after the guard drops, returns within 10 s and `bin/probe` has mode 755 |
| (a) with the lock removed (implementer's check, not committed) | `lock_writes()` (a no-op) | `run_command(true)` | returns before 300 ms, so the test fails |

AC-03: the stress test.

| Input | Action | Expected result |
|---|---|---|
| 8 threads × 50 rounds; round `r` writes `probe` printing `r` | `run_script(Shell::Dash, "probe-run", &[], None, &[])` | 400 runs; each exits 0, stdout is `r`, stderr has no `Text file busy` |
| The same test with the lock removed (implementer's check, not committed) | Run the test 5 times | At least one run is expected to fail with `Text file busy`. If none fails, raise the rounds or threads and say so in the PR |

AC-04: the source scan.

| File | Contains | Result |
|---|---|---|
| `scripts_run_check.rs` after the change | `let mut cmd = Command::new(...)` and `common::run_command(&mut cmd)` | pass (building a `Command` is allowed) |
| `scripts_run_check.rs` today, line 38 | `cmd.output()` | fail: `scripts_run_check.rs:38: .output(` |
| `scripts_doctor.rs` today, line 758 | `.output()` on `git` | fail: `scripts_doctor.rs:758: .output(` |
| a scanned file with `child.wait_with_output()` | no listed pattern (`_output(` is not `.output(`) | pass |
| `common/mod.rs` with a second `.spawn(` in `run_alg` | 2 × `.spawn(` | fail: names `common/mod.rs` and both lines |
| `cli_version.rs` (does not contain `ScriptEnv`) | `.output()`, `File::create(` | not scanned, pass |

AC-05: the repeat run.

| Run | Today (QA) | After |
|---|---|---|
| 17 full-suite runs | 1 run failed: `uname: Text file busy` in `ac13_unsupported_system_table` | - |
| 20 full-suite runs | - | 0 `Text file busy`, 0 `FAILED` |

AC-06: the existing tests.

| Test | Today | After |
|---|---|---|
| `ac13_unsupported_system_table` | passes, fails about 1 in 17 runs | passes every run |
| `nfr03_git_modes` | runs `git ls-files -s scripts/` with `.output()` | runs the same command through `common::run_command`; same assertions |
| all other `scripts_*` tests | pass | pass, assertions unchanged |

## Non-functional requirements

- **NFR-01**: The stress test of AC-03 finishes in under 20 s in the sandbox build (`CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_CODEGEN_UNITS=16 CARGO_BUILD_JOBS=1 cargo test --locked -p cli --test scripts_doctor fake_tool_exec_under_parallel_spawns`). The three lock tests of AC-02 together finish in under 5 s (`cargo test --locked -p cli --test harness_lock`). Check: the `finished in` time cargo prints for each test binary.
- **NFR-02**: No new crate in any `Cargo.toml` and no change to `Cargo.lock`. Check: `git diff --exit-code main -- Cargo.lock '**/Cargo.toml'` after the change.

## Human checkpoints

- The work item `local-setup-tools` (it adds `ScriptEnv` and the `scripts_*` tests) must be merged to `main` before planning starts, and this work item's branch must contain it. Blocks: plan.

## Out of scope

- Changes to the scripts under `scripts/` or to `alg`.
- Running the tests on one thread (`--test-threads=1`) or changing the gate commands.
- Retrying a script run or a spawn on `ETXTBSY`.
- Locks in test binaries that do not use `ScriptEnv` (`cli_version.rs`, `repo_files.rs`, `cli_logs.rs`). They write no executable that a child execs, so the race cannot happen there. Each test file is its own process, and a fork in another process cannot inherit this process's handles.
- Symlinks the tests create in `bin/` (`link_posix_utils`, the `sh` link in `run_script`, `cc`/`ld` in `run_real`). A symlink is not opened for writing, so it cannot cause `ETXTBSY`.
- Other kinds of flakiness not caused by `ETXTBSY`.

## Edge-case scan

- `concurrency`: covered by AC-01 to AC-04, A-03 and A-07. The change is about parallel test threads.
- `observability`: covered by AC-03 (the failure names the thread, the round and the stderr) and AC-04 (the failure names the file, the line and the pattern).
- `terminology`: covered. The spec uses the harness names (`ScriptEnv`, fake tool, `run_script`, `run_command`).
- `lifecycle`, `identity`, `data-volume`, `outside-calls`, `ui-states`, `accessibility`, `rate-limits`, `compliance`: n/a (see edge-cases.json).

## AC coverage

Roadmap row: none. This is a fix to test code, proposed by the curator from a lesson of work item `local-setup-tools`. No system spec criterion belongs to it.

## Sources

- Work item text and QA evidence (`uname: Text file busy`, 1 of 17 runs).
- `crates/cli/tests/common/mod.rs` on branch `origin/local-setup-tools`: `write_exe` (lines 277-282), `fake_tool`, `run_script` (`spawn()` at line 415, `wait_with_output` at line 421), `copy_tree`, `ScriptEnv::new`, `run_alg` and `workspace_packages` (`.output()` at lines 89 and 43), `#![allow(dead_code)]` at line 1.
- `crates/cli/tests/scripts_doctor.rs` (`ac13_unsupported_system_table`; `nfr03_git_modes` with `git` at lines 755-758) and `scripts_run_check.rs` (`run_real`, `Command::new` at line 24, `cmd.output()` at line 38) on the same branch.
- `/workspace/AGENTS.md` (the gates, dependencies, shared helpers) and `.factory9/lessons.md` (the sandbox build flags, shared helpers in `common/mod.rs`, running one test file).

## Assumptions

- **A-01**: The lock is one process-wide `static` `std::sync::RwLock<()>` in `common/mod.rs`. Writing a harness file takes the write side. Starting a child takes the read side only around `spawn()`. Rust's `spawn` returns only after the child has exec'd or failed, and the exec closes the inherited write handle (Rust opens files with `O_CLOEXEC`). `run_command` is `spawn_command` followed by `wait_with_output()` outside the lock, so it never calls `Command::output()`. Why: this is the usual fix for this Linux race (Go's runtime `ForkLock` does the same), it needs only std, and holding the lock while a child runs would make writers wait for every running script.
- **A-02**: The helpers are named `common::run_command(&mut Command) -> Output` and `common::spawn_command(&mut Command) -> Child`. `run_script`, `run_alg` and `workspace_packages` use them. Why: AC-04 needs one named entry point, and the names follow the `run_*` style of `run_alg` and `run_script`.
- **A-03**: A poisoned lock (a test panicked while it held it) is taken over with `into_inner()`, so one failed test does not fail the others. Why: tests must not depend on each other. A panic can only happen after the guarded write or spawn, so the guarded state is still sound.
- **A-04**: The stress test lives in `scripts_doctor.rs`, the binary where QA saw the failure. Why: it keeps the regression test next to the evidence. Any `scripts_*` file would do.
- **A-05**: `common::lock_writes()` and `common::lock_spawns()` return the write and read guards of the A-01 lock. The harness uses them itself, and the AC-02 tests use them to hold the lock. Why: AC-02 needs a way to hold each side without a real write or spawn. `common/mod.rs` already has `#![allow(dead_code)]`, so binaries that do not use them still pass clippy.
- **A-06**: The AC-02 tests wait 300 ms to show that a call is blocked, and 10 s to show that it is released. Why: with a correct lock, a blocked call never returns early, so a slow sandbox cannot make the test fail falsely. With a broken lock, `true` returns in a few ms. 10 s leaves room for a loaded runner.
- **A-07**: The lock needs no fairness rule. Each side is held only for one file write or one `spawn()` (milliseconds), so neither writers nor spawns can starve, whether `std::sync::RwLock` prefers writers or not. Why: A-01 keeps both critical sections short. NFR-01 would show a starvation as a timeout.
