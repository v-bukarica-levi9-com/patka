# Plan: remove ETXTBSY flakiness from the script test harness

> **Precondition (met):** every task changes files of the local-setup-tools harness (`ScriptEnv`, the fake-tool
> harness, `scripts_*.rs`). The owner merged it (answers A-01..A-03): `origin/main` is now `f1f4326` ("Merge pull
> request #6 ... local-setup-tools"), which contains `526d574`. The first build failed because this branch (`992e0fd`)
> had merged `origin/main` at `e46830b`, before that merge. The runner merges `origin/main` at build start, so the
> next build has the harness. The test files on `f1f4326` are identical to `526d574`
> (`git diff --stat 526d574 f1f4326 -- crates/cli/tests scripts` is empty), and every line number below was checked
> there (`common/mod.rs` `.output()` 43 and 89, `fs::copy` 221, `fs::write` 266 and 280, `.spawn()` 415;
> `scripts_doctor.rs` `.output()` 758; `scripts_run_check.rs` `Command::new` 24, `cmd.output()` 38;
> `scripts_setup.rs` has none of the AC-04 patterns). The tasks are the same as before; only this note changed.

> **Sent back by work_item_review (F-1):** T1-T3 are merged and stay as they are. A new wave 4 adds **T4**, which
> changes only `harness_lock.rs`: AC-02 (b) `spawns_share_the_lock` now has the other thread call
> `common::run_command(&mut Command::new("true"))` while the test holds `lock_spawns()`, and asserts exit 0 within
> 10 s before the guard drops. Today it only takes a second std read guard, so a `spawn_command` that took the write
> side would pass every test. AC-02 (a) `spawn_waits_for_write` also moves to `common::run_command` and asserts exit 0,
> as the spec's table says. The implementer proves both with mutation checks that are not committed.

## Summary
Three small tasks in three waves, all test code in `crates/cli/tests`:
1. **T1** adds the process-wide harness lock and the `spawn_command`/`run_command` helpers to `common/mod.rs`,
   routes every write and child start in `common/mod.rs` through them, and proves the lock with the three
   deterministic tests of `harness_lock.rs` (AC-01, AC-02).
2. **T2** changes `scripts_doctor.rs`: `nfr03_git_modes` goes through `common::run_command`, and the stress test
   `fake_tool_exec_under_parallel_spawns` is added (AC-03, NFR-01).
3. **T3** changes `run_real` in `scripts_run_check.rs` to `common::run_command`, and adds the source scan
   `child_starts_go_through_common` to `harness_lock.rs` (AC-04). It comes last because the scan fails until every
   call site has moved.
4. **T4** (fix for F-1, wave 4) rewrites AC-02 (a) and (b) in `harness_lock.rs` to call `common::run_command`.
No dependency is added (NFR-02).

## Approach
- **`common/mod.rs`** (T1; the shared helper module, per AGENTS.md and the project lessons):
  - `static HARNESS_LOCK: RwLock<()>`, `pub fn lock_writes() -> RwLockWriteGuard<'static, ()>`,
    `pub fn lock_spawns() -> RwLockReadGuard<'static, ()>` (A-05). A poisoned lock is taken over with
    `unwrap_or_else(PoisonError::into_inner)` (A-03).
  - `pub fn spawn_command(cmd: &mut Command) -> Child`: holds `lock_spawns()` only around `cmd.spawn()`, the only
    `.spawn(` in the file (A-01, A-02).
  - `pub fn run_command(cmd: &mut Command) -> Output`: stdin null, stdout/stderr piped (the defaults of `output()`;
    no caller in scope sets its own stdio), then
    `spawn_command` and `wait_with_output()` outside the lock.
  - `run_script` (today `.spawn()` at line 415) uses `spawn_command` and writes stdin / waits after the guard is
    gone. `run_alg` (line 89) and `workspace_packages` (line 43) use `run_command`.
  - Write side at the **innermost** write only, since std `RwLock` is not re-entrant: `write_exe` (remove, write,
    mode 755 under one guard), `write_repo_bytes` (so `write_repo_file` and `ScriptEnv::new`), and each
    `std::fs::copy` of `copy_tree` (per file, never held across the recursion). Symlinks, `create_dir_all`,
    `rename` stay unlocked (out of scope).
- **`scripts_doctor.rs`** (T2) and **`scripts_run_check.rs`** (T3): the two call sites of AC-06 move to
  `common::run_command`; assertions unchanged.
- **`harness_lock.rs`** (new; T1 lock tests, T3 scan).

Reused from `common/mod.rs`: `ScriptEnv`, `fake_tool`, `write_repo_file`, `run_script`, `Shell::Dash`, `text`,
`workspace_root`. No test file gets its own copy of a helper.

## Test approach
Test command: `cargo test --locked` (the gate). In the sandbox use the lesson flags
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_CODEGEN_UNITS=16 CARGO_BUILD_JOBS=1` and a `CARGO_TARGET_DIR` under /tmp.
- AC-01: shown by AC-02 (deterministic), AC-03 (stress) and AC-04 (one locked `spawn()`).
- AC-02 (T1): `harness_lock.rs::{spawn_waits_for_write, spawns_share_the_lock, write_waits_for_spawn}`; the other
  thread reports over `mpsc`; blocked = `recv_timeout(300 ms)` times out, released = `recv_timeout(10 s)` returns
  after the guard drops (A-06). (c) checks `bin/probe` mode 755. `cargo test --locked -p cli --test harness_lock`.
- AC-02 fix (T4): (b) fails when `spawn_command` takes `lock_writes()` (mutation check (i)); (a) fails with the lock
  made a no-op (mutation check (ii)).
- AC-03 (T2): `scripts_doctor.rs::fake_tool_exec_under_parallel_spawns`, 8 scoped threads × 50 rounds.
- AC-04 (T3): `harness_lock.rs::child_starts_go_through_common`.
- AC-05: manual, QA ("ETXTBSY repeat run").
- AC-06 (T2, T3): the existing `scripts_*` tests pass unchanged in the gate.
- NFR-01: `finished in` times of the two named commands, reported in the PR (no wall-clock assertion in tests).
- NFR-02: `git diff --exit-code main -- Cargo.lock '**/Cargo.toml'` is empty.
- Implementer checks, not committed: with `lock_writes`/`lock_spawns` made no-ops, (a) fails (T1) and the stress
  test fails at least once in 5 runs (T2); if not, raise rounds or threads and say so in the PR.

## Risks and assumptions
- Depends on the runner merging `origin/main` (f1f4326) into this branch at build start. If a build still sees no
  `ScriptEnv`, the task stops and reports it rather than writing the harness.
- A nested lock take would hang a test; the innermost-write rule prevents it.
- The stress test can only show the race, not prove it absent; AC-02 is the deterministic proof.

## Patterns used
- Shared integration-test helpers in `crates/cli/tests/common/mod.rs` (AGENTS.md, project lessons): the lock and
  the spawn helpers live there.
- One entry point to start children, as the "Child processes and tools" row does for product code
  (`verify::runner`); here applied to test code with `common::spawn_command`.

## Risk
Low: only test code in `crates/cli/tests` changes. A mistake shows as a failing or hanging test, never as a change
to the `alg` binary, the scripts or any data.

## How to undo
Revert the pull request. Nothing else is needed: no migration, data or dependency change.
