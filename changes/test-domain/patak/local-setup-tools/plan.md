# Plan: scripts to set up and run the project after `git clone` (local-setup-tools)

## Summary

This plan adds four POSIX `sh` scripts in `scripts/` (`doctor`, `setup`, `run`, `check`) and one shared sourced file,
`scripts/lib.sh` (A-13). It also adds a fake-tool test harness in `crates/cli/tests/common/mod.rs` and three test files
(`scripts_doctor.rs`, `scripts_setup.rs`, `scripts_run_check.rs`). The README's "Run it locally" section gets the four
commands. The `alg` code, `.devcontainer/`, `rust-toolchain.toml` and `architecture.md` do not change.

This revision answers plan_score's size and fit findings. The work is now 7 tasks in 6 waves, and each task has one
concern and fixed files:
1. The harness, alone (plus moving `GATES`/`readme_sh_blocks` into `common/mod.rs`, so no later task touches `repo_files.rs`).
2. `lib.sh` shared rules (system, options, versions, tool lookup, terminal) and the `doctor` entry point.
3. `lib.sh` prerequisite checks and the `doctor` report.
4. In parallel: `setup`, and `run`.
5. `check` and the README.
6. Tests only: the rest of the rows of the tables that cover all four scripts, and the source scans. This task changes no
   script, because every script calls the same `lib.sh` functions in the same first lines (fixed in tasks 2, 4 and 5).

## Approach

- **`scripts/lib.sh` holds every rule that more than one script uses**. T2 and T3 write it, one after the other. No
  later task changes it, so setup, run and check (T4, T5, T6) can only call it:
  - T2: `lib_init <script>`. Every script runs it as its first command, and it runs `lib_system_check`. `lib.sh` is
    found with `${0%/*}` and sourced with `.`. `lib_system_check` reads `uname -s`/`uname -m` and accepts
    `Darwin/arm64`, `Linux/aarch64` and `Linux/arm64`. On any other system it prints the AC-13 message on stderr and
    exits 4. `lib_parse_options` handles `-h`/`--help` and unknown options (AC-14). `lib_toolchain_version`,
    `lib_toolchain_components` and `lib_cargo_deny_version` read the versions, with the strict `X.Y.Z` check (AC-11,
    AC-12, THR-04). `lib_find_tool` looks on `PATH`, then in `${CARGO_HOME:-$HOME/.cargo}/bin` (A-10). `lib_is_tty` is
    `[ -t 0 ]` or `ALG_SCRIPTS_ASSUME_TTY=1`.
  - T3: the prerequisite checks with the exact `ok:`, `missing:`, `wrong version:` and `skipped:` lines, and the
    missing count. `doctor`, `setup` (AC-07: "the same `missing:` line as doctor") and `check` (AC-10: cargo-deny
    missing) all call them. The toolchain is checked with `rustup toolchain list` and
    `rustup component list --installed --toolchain <v>`, never through the `cargo`/`rustc` proxies, because a proxy can
    download a missing toolchain (NFR-02). cargo-deny is checked with `cargo-deny --version`.
- **`setup` (T4)**: for each missing part, it prints the source line, asks `Install? [y/N]` (or uses `--yes`), and runs
  the exact AC-06 command. The installer is fetched into a variable,
  `installer=$(curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs) || fail`, then fed to
  `sh -s -- -y --no-modify-path --default-toolchain none --profile minimal`. This way a failed download is seen without
  `pipefail`, and no temporary file is written. Then it runs `cargo build --locked --workspace`.
- **`run` (T5)**: it runs `lib_init run` and `cd`s to the repository root, then
  `exec cargo run --locked --quiet -p cli -- "$@"` (A-11). There is no `eval` and no unquoted expansion (THR-03).
- **`check` (T6)**: it runs `lib_init` and the options, then the `lib.sh` cargo-deny check, then the four gates in
  order. It stops at the first failure.
- **The harness (T1)** lives in `crates/cli/tests/common/mod.rs` (AGENTS.md) and uses `std` only. It has:
  - a temporary repo copy (`scripts/` with its modes, `rust-toolchain.toml`, `.devcontainer/Dockerfile`, `Cargo.lock`)
    with one file a test can overwrite;
  - temporary `HOME`, `CARGO_HOME` and `RUSTUP_HOME`;
  - a fake-tool folder: generated `sh` fakes that log `name args…` and answer from a table, including `uname` and a
    `curl` that prints a fake installer. It also holds symlinks to the real POSIX utilities, and `sh` points to the
    chosen shell;
  - `run_script` under `dash` or `bash --posix`;
  - the call-log reader and `tree_snapshot`.
  The harness's own smoke test is in `scripts_doctor.rs`, and it runs a fake directly, because no script exists yet.
- **Reuse**: `common::is_exact_version` (already there) is the test-side version check. `GATES` and `readme_sh_blocks`
  move from `repo_files.rs` to `common/mod.rs` in T1. `repo_files.rs`, `ac10_check_table` and AC-15 then share them.
  `common::assert_one_object` checks `scripts/run --version`.
- **AC-09 uses the real `cargo`**. `cargo test` holds the lock on `target/`, so `scripts/run` gets its own
  `CARGO_TARGET_DIR` (one build for the table) and `CARGO_NET_OFFLINE=true`, as
  `repo_files.rs::ac01_ac04_workspace_builds_locked_and_lockfile_unchanged` already does.

## New dependencies

None. The `ALG_SCRIPTS_ASSUME_TTY` switch takes the place of a pseudo-terminal (A-09). Temporary folders use
`std::env::temp_dir()`, as `repo_files.rs` does, and the version scan is hand-written.

## Test approach

The command is `cargo test --locked`, inside the four checks. Every criterion is `unit`, except AC-01, which is manual.
Each example table is one table-driven test function with one row per example. The tables in `scripts_doctor.rs` that
cover all four scripts (AC-12, AC-13, AC-14) start with their `doctor` rows in T2. T7 adds the rows for the other
scripts once those scripts exist. The function stays one function.

| Criterion | Test (file :: function) | Task |
|---|---|---|
| AC-13 | `scripts_doctor.rs::ac13_unsupported_system_table`: supported rows and the `doctor` row (T2); the `setup`, `run` and `check` rows (T7). Runs under `dash` and `bash --posix` | T2, T7 |
| AC-14 | `scripts_doctor.rs::ac14_usage_table`: `doctor --bogus`, `doctor -h` (T2); `setup --help`, `check -x`, `setup -h`, `check -h` (T7) | T2, T7 |
| AC-12, THR-04 | `scripts_doctor.rs::ac12_bad_version_table`: `channel = "stable"` and a missing `rust-toolchain.toml` with doctor (T2); `1.100.1; rm -rf ~` with `setup --yes`, no rustup call, and no `ARG CARGO_DENY_VERSION` with check (T7) | T2, T7 |
| AC-02, AC-03 | `scripts_doctor.rs::ac02_ac03_doctor_table` (9 rows), under both shells | T3 |
| AC-04 | `scripts_doctor.rs::ac04_container_engine_table` (3 rows) | T3 |
| AC-11 | `scripts_doctor.rs::ac11_versions_from_repo_table` (T3); `ac11_no_version_number_in_scripts` (T7) | T3, T7 |
| NFR-02 | `scripts_doctor.rs::nfr02_doctor_writes_nothing`: no install, build or `curl` call is logged, and the snapshots are equal | T3 |
| AC-05, AC-06, AC-07 | `scripts_setup.rs::ac05_ac06_ac07_setup_table` (9 rows), under both shells | T4 |
| AC-08 | `scripts_setup.rs::ac08_second_run_table`: `Cargo.lock` is byte-identical | T4 |
| THR-01 | AC-06's log shows the URL and `--proto '=https'` (T4); `scripts_doctor.rs::thr01_download_sources_scan` (T7) | T4, T7 |
| THR-02 | No profile file in `HOME` after `setup --yes`, and `--no-modify-path` is logged (T4); `thr02_no_privilege_or_profile_scan` (T7) | T4, T7 |
| AC-09 | `scripts_run_check.rs::ac09_run_table` (6 rows plus a failed build), with the real cargo and alg | T5 |
| THR-03 | AC-09's `'$(touch x)'` row (T5); `scripts_doctor.rs::thr03_no_eval_scan` (T7) | T5, T7 |
| AC-10 | `scripts_run_check.rs::ac10_check_table` (4 rows, fake cargo, `common::GATES`) | T6 |
| AC-15 | `scripts_run_check.rs::ac15_readme_run_it_locally`, and the existing `repo_files.rs` tests | T6 |
| NFR-01 | Both shells in the AC-02, AC-05 and AC-13 tables; `scripts_doctor.rs::nfr01_no_bash_only_syntax` | T3, T4, T7 |
| NFR-03 | `scripts_doctor.rs::nfr03_git_modes`: `git ls-files -s scripts/`; a file not yet in the index is checked by its mode bits | T7 |
| AC-01 | Manual "fresh-clone check" on macOS ARM64 and Linux ARM64, with the output pasted into the PR (the path is complete after T6) | T6 (QA) |

## Risks and assumptions

- `dash` and `bash` must be on the machine that runs the tests (both are in `/usr/bin` on the worker). When one is
  missing, the harness fails with a clear message. It never skips.
- AC-09 builds `cli` once more, into a temporary target folder, offline. This makes `cargo test` slower.
- The tests cannot see behaviour that differs only in bash 3.2 (macOS `/bin/sh`). The manual AC-01 check covers it.
- T7 changes only tests. T4, T5 and T6 must start each script with `lib_init <script>`, then `lib_parse_options`
  (except `run`), then the version readers. The T7 rows then hold by construction. If a T7 row still fails, that is a
  defect of the task that wrote the script, and the build review returns it there.
- The older open work items (002 to 030, project-knowledge-site) have no plan yet, so this plan waits for none.
  Roadmap rows 006/009 and 021 will later add LLVM/clang and Node.js/pnpm to `lib.sh` (D-78).

## Patterns used

- **Tests** (`crates/validate/tests/golden/`): integration tests in `crates/cli/tests/`, with shared helpers in
  `tests/common/mod.rs` (AGENTS.md). Each test has its own temporary folder and never writes to the repository.
- **Child processes and tools** ("never a shell"): the developer scripts differ from this row by decision D-79. The row
  covers `alg` and the app, and the scripts are neither. THR-03 and THR-04 keep input from becoming code.
- **New pattern: a fake-tool harness** (fake executables on a controlled `PATH` that log their calls). The table has no
  pattern for testing shell scripts, and the sandbox has no network (AGENTS.md). It is written once in T1 and used by
  every script test.

## Fix waves after the work item review

The work item review sent the work back with two open findings. T1 to T7 are merged and stay exactly as they are. Two
new tasks fix the findings and add nothing else:

- **Wave 7, T8 (F-1, THR-04, AC-12)**: `lib_check_version` in `scripts/lib.sh` checks the value with `grep -Eq`, which
  matches one line at a time. So a second `channel =` line or a second `ARG CARGO_DENY_VERSION=` line gets past it.
  T8 rejects any value that holds a newline, with POSIX `case` only, before the `^X.Y.Z$` check. It adds rows to
  `scripts_doctor.rs::ac12_bad_version_table` (both shells): a duplicate channel line with `doctor` and `setup --yes`,
  and a duplicate `ARG CARGO_DENY_VERSION=` line with `doctor` and `check`.
- **Wave 8, T9 (F-5)**: the three script test files each copied the same helpers. T9 moves them into
  `crates/cli/tests/common/mod.rs`, once each: `pinned_versions()`, `text()`, `SHELLS`, `ScriptEnv::fake_rustup`, a
  public `find_on_path`, and `fake_curl_installer`, extended so the fake installer also places the stashed
  rustup/cargo fakes. It then deletes the local copies in `scripts_doctor.rs`, `scripts_setup.rs` and
  `scripts_run_check.rs`, and `toolchain_pin()` in `devcontainer.rs`. No row or assertion is dropped. T9 runs after
  T8 because both change `scripts_doctor.rs`.

The test command is still `cargo test --locked`.

## Risk

Low: the change adds developer scripts and tests only. `alg`, the Dev Container and the pinned versions stay the same.
The worst case is on a developer's machine: after asking, `setup` installs rustup, the toolchain or cargo-deny into the
developer's own `CARGO_HOME`/`RUSTUP_HOME`. It never uses `sudo` and never edits a shell profile.

## How to undo

Revert the pull request. Nothing else is needed. A developer who ran `setup` keeps what it installed in `~/.cargo` and
`~/.rustup`, and can remove it with `rustup self uninstall`.
