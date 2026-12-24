# Plan: 001 workspace-foundation

## Summary

The repository has only documents, so wave 1 is the scaffold. The plan then builds the spec's three slices in small
tasks, each leaving `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`
and `cargo deny check` green:
1. Workspace, toolchain and supply chain (waves 2 and 3): the virtual workspace with 11 stubs, `rust-toolchain.toml`,
   `deny.toml`, `Cargo.lock` (T2), then in parallel the deny test (T3), the layering and source checks (T4) and the
   crates.io dependencies of the CLI (T6).
2. CLI output contract (waves 3 to 7): the README line (T7), the envelope types (T8) beside the schemas (T9), the
   `--version` path (T10), then usage errors (T11) beside logs (T12), then help (T13).
3. Dev Container (wave 3, T5). The manual gate run (AC-05) follows the build.

**Revision after the plan score** (task size): the old T2 (workspace, dependencies, deny and three test groups) is
now T2, T3 and T6. The old T4 (five sources, helper, three test groups, README) is now T7, T10 and T11. The old T3 is
now T8 (types) and T9 (schemas), which run in parallel. Also fixed: AC-01 now runs `cargo build --locked --workspace`
itself (in a temp target dir); `docs/diagnostics.md` has a test (T8); the envelope's `result` is decided (generic
`Option<T>`).

**Sent back by the work item review (fix waves 8 and 9).** T1 to T13 are merged and stay as they are. New tasks:
- **T14** (wave 8, fixes F-11 and F-2): one set of test helpers in `crates/cli/tests/common/mod.rs`:
  `workspace_root()`, `is_exact_version()` and one cargo-metadata loader `workspace_packages()`. `repo_files.rs`,
  `devcontainer.rs`, `layering.rs`, `supply_chain.rs` and `diagnostics_doc.rs` use them through `mod common;`, and
  their local copies are deleted. The member filter of `layering.rs` becomes a pure function `internal_edges`, and
  the empty test `ac02_external_crates_are_not_edges` now feeds it a made-up package list with `serde`. No assertion
  is dropped.
- **T15** (wave 8, spec gap in CLI-OUT-05/AC-12): `command_started` is logged in one place in `main.rs` for every
  call, usage errors included (`command=None`). `UsageError` carries the `-v`/`-q` flags seen in argv, so
  `alg -vv --bogus` logs at trace level. `logging::level` takes the flags, so both paths use one rule.
- **T16** (wave 9, spec gap in AC-02): the message "no crate may use `cli`" also names the crate that uses it
  ("..., found in `verify`"). It comes after T14 because both change `layering.rs`.

**Sent back by QA (fix wave 10).** QA failed S-09, S-11, S-23, AC-07 and THR-03, and reported low findings. The spec
now settles each one (A-17 to A-20, AC-03, AC-04, AC-06, AC-07, AC-08, AC-11, AC-14, AC-15). T1 to T16 are merged and
stay exactly as they are. Six new tasks, all in wave 10, each on its own files, so they run in parallel:
- **T17** (AC-04, A-18): `repo_files.rs` runs `git ls-files --error-unmatch Cargo.lock` from the repository root. A
  missing git or a directory that is not a work tree fails the test, and the test is never skipped. The
  `cargo build --locked` byte check stays.
- **T18** (AC-06): `check_bans` in `supply_chain.rs` accepts only `"warn"`. The old `deny` case now asserts an error,
  because the spec replaces that behaviour. The T3 plan text "warn or deny" was the cause.
- **T19** (AC-07, THR-03, finding high): the Dockerfile no longer installs `stable`. It copies `rust-toolchain.toml`
  into a build folder (build context `..`) and runs `cargo install --locked cargo-deny@${CARGO_DENY_VERSION}` there, so
  rustup uses the pin. `devcontainer.rs` gets `toolchain_refs` and `bad_toolchain_refs` (no `rustup toolchain install`,
  `rustup default` or `cargo +x` other than the pin), tested on the new Examples rows and on the real file. AC-05 (the
  manual gate run) must be repeated on the new image.
- **T20** (AC-03, A-17): the comment stripper in `layering.rs` recognises string, raw-string and char literals and
  lifetimes. The check also catches `std::{...}` groups (nested too) that name `fs`, `process` or `net`, and `std::*`.
  Every Examples row is a unit test.
- **T21** (AC-08): `assert_one_object` in `tests/common/mod.rs` also requires the first byte `{` and the end `}\n`. Its
  failure rows are tested in a new `tests/one_object.rs`.
- **T22** (A-20, A-19): in `args.rs`, a repeated `-V/--version`, `-h/--help` or `-q` counts once (for example
  `args_override_self`), and `-v -q` stays a usage error. `cli_version.rs` gets the rows `-V --version` and
  `--version --version`, plus the A-19 row `>&-` → exit 0 with no panic (through `sh -c`). `cli_help.rs` gets
  `-h -h`, `-h --help`, `--help validate` and `-v -q --help`.

**Spec revised after the spec gate (fix wave 11).** The gates are now `cargo clippy --all-targets --locked -- -D
warnings` and `cargo test --locked` (D-74), so a stale `Cargo.lock` fails the gate instead of being rewritten (AC-17),
and the docs must show those commands (AC-18). AC-05 names the locked commands; AC-04 only lost the "without changing
the file" words, which the merged T2 and T17 tests still meet. T1 to T22 are merged and stay exactly as they are. One
new task:
- **T23** (AC-18, AC-17, AC-05, THR-02): `README.md` ("Run the tests" and "Build and try the CLI" blocks) and the
  "Local development" list in `architecture.md` get `--locked` on every `cargo build`, `cargo clippy` and `cargo test`
  line; `cargo run` lines stay (A-21, AC-16). `repo_files.rs` gets the docs test: small pure functions (the `sh` blocks
  of the README, the numbered list after "**Local development.**", the gate order, the unlocked cargo lines), each
  tested on the AC-18 Examples rows and then on the real files, failing with `<file>:<line>`. AC-17 needs no test (the
  spec says the check is the gate commands themselves, which the project checks already run with `--locked`); T23
  proves it once in a scratch clone in `/tmp` with the QA S-11 change (`itoa = "1"` in `crates/model/Cargo.toml`).

**Spec revised a second time after the spec gate (fix wave 12).** QA's four failures (AC-04 deleted lock, AC-18
order message without a line, AC-07 other toolchain forms, THR-03 unpinned rustup installer) all had cause spec. The
spec now asks no more than the merged checks show: AC-04 fails only for a never-committed or untracked lock (a tracked
lock deleted from disk is AC-17's case, and `cargo test --locked` exits 101 on it, QA's own evidence); AC-18 names the
file and the gate for a missing or misordered gate and a line only for an unlocked command; AC-07 checks exactly the
listed command forms; the rustup installer is exempt from pinning (new deviation, D-75/D-76); the text checks of AC-03,
AC-07 and AC-18 guard against accidental changes only. The merged code already does each of these
(`devcontainer.rs` `toolchain_refs`, `repo_files.rs` `gate_order_ok` and `unlocked_cargo`, the T17 git check), so no
product, Dockerfile or docs change is needed. T1 to T23 are merged and stay exactly as they are. One new task:
- **T24** (AC-18, AC-07, THR-03): the example tests assert the exact AC-18 messages of the new rows
  (`gate out of order: cargo test --locked`, `gate missing: cargo deny check`, no line number) and that
  `rustup install <pin>` and the full rustup installer line pass the AC-07 toolchain check. Test-only, two files. No
  test asserts that the out-of-scope forms (`RUSTUP_TOOLCHAIN`, `rustup run`, `rustup override set`) are missed.

## Approach

- **Scaffold (T1)** makes a root package `app`. T2 turns the root into a **virtual** workspace and deletes
  `src/lib.rs`: a root `app` would be a 12th member and take the name the Layer rules table keeps for the Tauri crate.
- **Workspace (T2)**: `members = ["crates/*"]`, `resolver = "3"`, `[workspace.package]` with `version = "0.1.0"`
  (A-02), `edition = "2024"`, `publish = false`. Only `cli -> model` (A-03). In T2, `cli` has just the dev-dependencies
  its tests need (`serde_json`, `toml`), so its lockfile is small.
- **Dependencies (T6)** add the rest in one place: clap, serde, thiserror, tracing, tracing-subscriber, and jsonschema
  (dev, `default-features = false`). No later task touches a `Cargo.toml` or `Cargo.lock`. `Cargo.lock` is generated
  by cargo (about 800 lines for this tree), not written by hand; the hand-written diff of T6 is about 20 lines.
- **Envelope types (T8)** in `model`: `output.rs` (`Envelope<T>` with `result: Option<T>`, so `model` needs serde
  only, not serde_json; `Artifact`; `SCHEMA_VERSION`), `status.rs` (the one `Status` enum, six values),
  `diagnostic.rs` (`DiagnosticCode` with `ALL`, `Severity`, `Diagnostic::usage`), `versions.rs`, `events.rs`. Their
  JSON form is tested from `crates/cli/tests/diagnostics_doc.rs`, which also checks that every code is in
  `docs/diagnostics.md`.
- **Schemas (T9)**: `schemas/cli-output-0.1.schema.json` and `schemas/cli/version-0.1.schema.json` (draft 2020-12,
  `additionalProperties: false`) are the contract. `crates/cli/tests/common/mod.rs` is the only loader of them.
- **`alg` (T10 to T13)** in `crates/cli/src/`: `args.rs` (clap, its help and version handling off; `parse` returns
  `Parsed` or `UsageError`, an interface T11 and T12 keep), `exit.rs` (cli-local `Outcome` and the 8 rows of AC-13,
  so a command never reports `NOT_APPLICABLE`), `output.rs` (the only stdout writer: one `write_all` of object plus
  `\n` to a locked stdout, checked, A-14), `error.rs` (thiserror), `logging.rs` (tracing-subscriber text on stderr,
  ANSI only on a terminal, A-09).
- **One test helper.** T10 adds `run_alg` and `assert_one_object` (AC-08) to `tests/common/mod.rs`; T11, T12, T13
  and every later command call it.

## New dependencies

The repository has no code; the implementer takes each crate's newest release on the build day and `Cargo.lock`
pins it (A-16).
- `clap` 4: argument parsing (D-29). `serde` 1 (`derive`), `serde_json` 1: the envelope (D-29).
- `thiserror` 2: the cli error enum (Errors pattern). `tracing` 0.1, `tracing-subscriber` 0.3 (`fmt`): logs (D-33).
- dev: `jsonschema` (`default-features = false`): draft 2020-12 validation (A-12). dev: `toml`: parses the repository
  files in tests.

A planning probe (clap 4.6.10, serde 1.0.230, serde_json 1.0.157, tracing-subscriber 0.3.24, jsonschema 0.67.0)
passed `cargo deny check licenses bans` against the A-08 allowlist, with only duplicate-version warnings.

## Test approach

Command: `cargo test --locked` (with `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and
`cargo deny check`). All integration tests are in
`crates/cli/tests/` (A-13); unit tests of `exit.rs`, `output.rs`, `args.rs` and `model` sit next to the code.

| Criterion | Test (task) |
|---|---|
| AC-01 | `repo_files.rs`: `cargo metadata --no-deps --locked` gives exactly the 11 members; `cargo build --locked --workspace --offline` into a fresh temp target dir exits 0 and leaves `Cargo.lock` unchanged (T2). A temp target dir avoids the lock the running `cargo test` holds. |
| AC-04 | `repo_files.rs`: exact `X.Y.Z` channel (pure function, Examples rows), components, lockfile, the build above (T2); `git ls-files --error-unmatch Cargo.lock` (T17) |
| AC-06 | `supply_chain.rs`: each row of the Examples on the parsed `deny.toml`, check functions unit-tested on the "Breaks it" column (T3); `multiple-versions` exactly `warn`, so `deny` and a missing key fail too (T18) |
| AC-02, AC-03 | `layering.rs`: rule function and comment stripper on every Examples row, plus the real workspace (T4); literals, `std::{...}` groups and `std::*` (T20) |
| AC-07 | `devcontainer.rs`: file reads only (T5); the listed toolchain command forms name only the pin (T19); `rustup install <pin>` and the exempt installer line pass (T24) |
| AC-05 | manual: "Dev Container gate run" after the build, with the locked gate commands the README lists (T23, Human checkpoints) |
| AC-17 | the locked gate commands themselves (project checks); shown once in a scratch clone with a stale lock (T23); QA repeats it, also with a tracked `Cargo.lock` deleted from disk |
| AC-18 | `repo_files.rs`: docs test on the README `sh` blocks and the `architecture.md` "Local development" list, its parsing functions unit-tested on every Examples row (T23); exact missing and out-of-order messages, file and gate without a line (T24) |
| AC-16 | `repo_files.rs` (T7) |
| AC-09 | `schema.rs`: every Examples row (T9) |
| AC-10 | `diagnostics_doc.rs`: the code enum and `docs/diagnostics.md` (T8); `cli_usage.rs`: every Examples row (T11) |
| AC-11 | `diagnostics_doc.rs`: `VersionInfo` JSON (T8); `cli_version.rs` (T10) |
| AC-13 | unit tests in `exit.rs`, one per row (T10) |
| AC-14 | `cli_version.rs`: `std::io::pipe()` with the reader dropped; a temp-dir file case (T10); error log line in `cli_logs.rs` (T12); `>&-` gives exit 0 with no panic (T22) |
| AC-08 | `assert_one_object` in `cli_version.rs` (T10), `cli_usage.rs` (T11), `cli_logs.rs` (T12), `cli_help.rs` (T13); helper strictness in `one_object.rs` (T21) |
| AC-12 | `cli_logs.rs` (T12) |
| AC-15 | `cli_help.rs` (T13); repeated help flag (T22) |

THR-01: T3 and T6 (`deny.toml` test, the real tree through `cargo deny check`). THR-02: T2, T3, T17 and T23
(lockfile, `--locked` gates and docs, `[sources]`). THR-03: T5, T19, T24. THR-04: T10, T12, T13, T21. AC-11 repeated version flag: `cli_version.rs` (T22).

## Risks and assumptions

- A transitive licence outside A-08 could still show on the build day. T6 meets it in wave 3. The fix is to turn off a
  feature, never to widen the list; an unavoidable licence goes back to the owner (A-08 is a spec decision).
- The AC-01 build test runs a second cargo build into a temp dir (`--offline`, the crates are already fetched). It adds
  some seconds to `cargo test`. If cargo's package-cache lock ever blocked it, the test would hang rather than pass:
  the implementer runs it once under the real `cargo test` to confirm.
- Toolchain pin: the worker has Rust 1.100.1 and cargo-deny 0.22.3. A newer stable on the build day is downloaded by
  rustup (network, A-11).
- T5 needs the real base-image digest and exact Node.js, pnpm and cargo-deny releases; no network means the task stops.
- `tests/common/mod.rs` needs `#![allow(dead_code)]`, or clippy `-D warnings` fails on helpers a test file does not
  use. Variants of `Outcome` that later rows use carry `#[allow(dead_code)]` with a comment.
- The Layer rules table is copied into `layering.rs` as a constant with a comment naming `architecture.md`; a new row
  in the table must be added there too.
- T11 and T12 run in parallel on `args.rs` and `main.rs` separately; T10 fixes the `parse` interface both rely on.
- T15's flag scan is best effort on arguments clap rejected (short-flag clusters, stops at `--`). A wrong count only
  changes the log level of a usage error, never stdout or the exit code.
- T14 adds `--locked` to the metadata call that `layering.rs` uses (`repo_files.rs` already used it). A stale lockfile
  therefore fails both tests, which is what AC-04 wants anyway.

- T17 needs git and a git work tree when `cargo test` runs (A-18). The factory worker and the Dev Container have both;
  a source tarball without `.git` now fails the test, as the spec wants.
- T19 changes the Docker build context to the repository root, so `.git` and `target/` are sent to the builder. That
  is slower but changes no tool. The Dev Container gate run (AC-05) has to be redone by a person or the worker on the
  new image.
- T23's docs parser is deliberately small (fenced `sh` blocks, one numbered list); a later row that moves the gate
  commands to another heading must update the test with it. Prose commands outside the checked places (for example
  `cargo test --release -p verify --test limits_fit` in `architecture.md`) are not checked (A-21).
- The AC-05 manual gate run must use the locked commands; an earlier run with the plain ones does not count.
- T20's literal scanner is not a Rust parser: `use std as s; s::fs` and paths built by macros still pass (A-17).
- The text checks (AC-03, AC-07, AC-18) stop accidental changes only; a deliberate bypass (`ENV RUSTUP_TOOLCHAIN=stable`,
  `rustup run stable`, an aliased import) passes them, and the code review is the guard (spec, accepted at the gate).
- The rustup installer is fetched unpinned over HTTPS (deviation): a changed installer could differ between image builds,
  but it installs no toolchain; the toolchain is the pin.

## Patterns used

- CLI output: `crates/model/src/output.rs`, written only by `crates/cli/src/output.rs`.
- Statuses: `crates/model/src/status.rs`; the status-to-exit mapping is in `crates/cli/src/exit.rs` only.
- Diagnostic codes: `crates/model/src/diagnostic.rs` and `docs/diagnostics.md`.
- Versions: `crates/model/src/versions.rs`.
- Logging: `crates/model/src/events.rs`, `crates/cli/src/logging.rs`; no `println!` outside `cli::output`.
- Errors: `crates/cli/src/exit.rs` and a `thiserror` enum in `crates/cli/src/error.rs`.
- Schemas and types: `schemas/*.schema.json`.
- Tests: integration tests in `crates/cli/tests/` with one shared `common/mod.rs`; they never write to the repository.

## Risk

Low: the change adds only build configuration, stub crates and a CLI with no command logic, and stores no data. The
real exposure is the supply chain: a wrong `deny.toml` or an unpinned Dev Container tool would let unchecked
dependencies or tools into later rows; the tests of AC-06 and AC-07 guard against this. Wave 10 changes only tests,
the Dev Container build and the flag parsing of `alg`: a repeated flag that was a usage error now works. Wave 11
changes only two documents and a test: a developer who copies the new commands gets an error on a stale lockfile,
which is the intent. Wave 12
adds test assertions only.

## How to undo

Revert the pull request. Nothing else is needed: no migration, no stored data, no deployed service. A Dev Container
image someone built locally can be deleted.
