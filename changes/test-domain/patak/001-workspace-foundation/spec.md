# Spec: 001 workspace-foundation

## Summary

Today the repository has only documents: no build file, no crate, no toolchain pin, no Dev Container (measured: `/workspace` holds `README.md`, `architecture.md`, the two specification files, `adr/`, `knowledge/`, `.factory9/`). Every later roadmap row needs a place to put code, the same tools as the factory worker (Linux ARM64), and one CLI output contract that the client's Software Factory pipelines can parse.

This work item builds roadmap row 001, all of it: the Cargo workspace with the 11 crate stubs and the layering test (system AC-01); the pinned toolchain, the committed lockfile, cargo-deny and the Dev Container (system AC-02); and the CLI skeleton `alg` with the JSON output envelope, the exit-code mapping, `--version` and stderr logs (system AC-03). It adds no command logic: `validate`, `render` and the other commands come in their own rows. Until then, every subcommand is a usage error.

- **Decisions needed**: none open. Every gap has a default (A-01 to A-21). The binary name `alg` (A-01) is the one a reviewer is most likely to want changed.
- **Deviations**: `--help` prints human-readable text instead of a JSON object (AC-15). The Dev Container gate run (AC-05) is a named manual check, not a T1 test. The gates are `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`, not the plain commands system AC-02 and `architecture.md` name. The rustup installer is not pinned to a version (AC-07, THR-03) (see Deviations).
- **Dependencies**: no other row (row 001 depends on none). The build needs network access to crates.io, the RustSec advisory database, the container registry, apt.llvm.org and nodejs.org (A-11). The factory worker, or a person, must build and run the Dev Container on Linux ARM64 (AC-05, Human checkpoints).
- **Impact on data, security and privacy**: no stored data and no personal data. Security impact: supply chain only (THR-01 to THR-03) and a clean stdout (THR-04).
- **Size**: one pull request of mostly configuration and stubs. The new code is the envelope types in `model`, the `alg` skeleton and the tests. It is built in three slices, in this order. Each slice leaves the four gates `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` and `cargo deny check` green, so the plan can stop after any slice and merge it if the pull request grows too big:
  1. Workspace, toolchain and supply chain: the 11 crate stubs, `rust-toolchain.toml`, `Cargo.lock`, `deny.toml`, the layering and source tests, the stale-lock gate and the gate commands in the docs (AC-01 to AC-04, AC-06, AC-17, AC-18). This is the narrowest first cut. Every later slice builds on it.
  2. CLI output contract: the envelope types in `model`, the schemas, the `alg` skeleton, exit mapping and logs (AC-08 to AC-16).
  3. Dev Container: `.devcontainer/`, its file test, and the gate run inside it (AC-07, AC-05).
- **Second revision after the spec gate (rejected)**: no rule asks for more than its check can show. (1) AC-04 lost the example where a tracked `Cargo.lock` is deleted and re-created. Only a lock that was never committed or is untracked fails AC-04. AC-17 covers a stale or missing lock through `--locked` and gained that example. (2) AC-18 names only the file for a wrong order or a missing gate. A line number is needed only for an unlocked command. (3) AC-07 covers only the toolchain command forms the current test checks. Other ways to pick a toolchain are out of scope. (4) THR-03 and AC-07 exempt the rustup installer itself from version pinning (new deviation). The text checks of AC-03, AC-07 and AC-18 guard against accidental changes, not against deliberate bypass (new paragraph before AC-01). No other criterion changes.
- **Revision after the spec gate (rejected)**: the project checks now run `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`, so that an out-of-date `Cargo.lock` fails the gate (QA holdout S-11, THR-02). Changes: AC-05 and WS-05 name the locked commands. New AC-17: with a stale `Cargo.lock`, both locked gates exit non-zero and leave the file unchanged. New AC-18: `README.md` and the "Local development" list in `architecture.md` (the Dev Container instructions, A-21) show the same locked gate commands, and every `cargo build`, `cargo clippy` and `cargo test` line there carries `--locked`. A-18 no longer says that `cargo test --locked` is not used. AC-04 keeps the git tracking check. The QA example "`cargo build --locked` would change `Cargo.lock`" moved from AC-04 to AC-17, because the gate command catches it, not a test. The AC-14 example heading now says "closed pipe" (scorer finding). Nothing else changes.
- **Revision after QA (sent back)**: QA failed S-09, S-23 (spec), AC-07, THR-03 and S-11 (code). Changes: AC-04 now detects a missing `Cargo.lock` by checking that git tracks it, because plain `cargo test` re-creates the file first (A-18). AC-14 is about a closed pipe. A fully closed fd 1 (`>&-`) cannot be detected and gives exit 0 (A-19). AC-06 now says `multiple-versions` is exactly `"warn"`. The old wording "at most `warn`" could be read both ways, and the plan and QA read it differently. AC-07 now names the Rust toolchain used during the image build (no `stable`, `beta` or `nightly`, no `cargo +stable`). The spec was right there and the code is wrong, so the rule is only spelled out. The low findings are settled too: AC-03 handles `//` inside strings and grouped imports (A-17), AC-08's stdout starts with `{`, and repeated flags count once (A-20). No criterion is weakened. The Deviations text no longer says that the gates run inside `cargo test`.
- **Earlier revision after the spec score**: AC-05 became a named manual check, the size bullet names three slices, AC-15 says what a help call is, AC-03 ignores comments (A-15), and A-16 says that the pins are tested by their form.
- **Risks**: LLVM is pinned to major 23 before row 006 picks the backend (A-06). If Cranelift wins there, LLVM stays only for clang and linking. A factory worker that cannot run containers cannot produce the completion evidence without a person.

## User stories

- **US-1 (P1)**: As the developer or agent of a later row, I want a workspace whose crates and layer rules already exist and are enforced, so that I put my code in the right crate and a wrong dependency fails the build at once.
- **US-2 (P1)**: As the operator of the factory, I want the Dev Container to match the factory workers, with every tool version pinned, so that a gate that passes locally passes in the factory.
- **US-3 (P1)**: As the Software Factory pipeline, I want every `alg` call to print exactly one JSON object on stdout with a documented exit code, and logs only on stderr, so that I read the status without parsing text.
- **US-4 (P2)**: As a user, I want `alg --version` to tell me the CLI version and the schema, semantics and ABI versions, so that I can report which toolchain made an artifact.

## Acceptance criteria

The checks that read files as text (the source check of AC-03, the Dev Container check of AC-07 and the docs check of AC-18) guard against accidental changes, not against deliberate bypass. They recognise the forms each criterion lists and nothing more. Someone who sets out to hide a forbidden import, an unpinned toolchain or an unlocked command can do it, and the code review is what stops that.

Workspace and layers (system AC-01):

- **AC-01** (check: unit): Given the repository after this change, when `cargo metadata --format-version 1 --no-deps` runs, then the workspace members are exactly the 11 packages `model`, `validate`, `render`, `interp`, `codegen`, `contract`, `testgen`, `verify`, `evidence`, `agent` and `cli` under `crates/<name>/`, and `cargo build --locked --workspace` exits 0. Proves WS-01.
- **AC-02** (check: unit): Given the dependency rules of the Layer rules table in `architecture.md` (including the rows of `wasm` and `app`), when the layering test `crates/cli/tests/layering.rs` reads `cargo metadata`, then it fails, naming the crate and the dependency, on any workspace-internal dependency (normal, build or dev) that the table does not allow. This covers the four cases system AC-01 names: model depends on a workspace crate; interp depends on codegen, or codegen on interp; contract depends on interp or codegen; a crate other than cli or app depends on cli or app (and app depends on cli). It passes on the workspace of this change. Its rule function is unit-tested on made-up dependency lists (Examples). A workspace crate that has no row in the table also fails the test. Proves WS-02.
- **AC-03** (check: unit): Given the source files `crates/model/src/**/*.rs`, `crates/validate/src/**/*.rs` and `crates/render/src/**/*.rs`, when the source check in `crates/cli/tests/layering.rs` runs, then it fails, naming the file and line, on any of these outside comments: the text `std::fs`, `std::process` or `std::net`; a `std::{...}` group (nested groups included) that names `fs`, `process` or `net` as a path segment; or `std::*`. It passes on the workspace of this change. Comments are line comments (`//`, `///`, `//!`, from the marker to the end of the line) and block comments (`/* ... */`). A `//` or `/*` inside a string literal (`"..."` with `\` escapes, raw strings `r"..."` and `r#"..."#`) or a char literal does not start a comment. The check does not skip string literals (A-15, A-17). Proves WS-03.

Toolchain, gates and Dev Container (system AC-02):

- **AC-04** (check: unit): Given `rust-toolchain.toml`, when a test reads it, then `[toolchain] channel` is one exact stable version `X.Y.Z` (matches `^[0-9]+\.[0-9]+\.[0-9]+$`, not `stable`, `beta` or `nightly`) and `components` holds `rustfmt` and `clippy`; and `Cargo.lock` is committed at the repository root: `git ls-files --error-unmatch Cargo.lock`, run from the repository root, exits 0, and `cargo build --locked --workspace` exits 0. The test fails when git exits non-zero, when git cannot run, or when the directory is not a git work tree. It is never skipped (A-18). The git check fails only for a `Cargo.lock` that was never committed or is untracked. A `Cargo.lock` that is tracked but out of date, or tracked and deleted from disk, is not this test's case: the locked gates fail on it before this test runs (AC-17). Proves WS-04.
- **AC-05** (check: manual): Named check "Dev Container gate run": given a container built from `.devcontainer/` on a Linux ARM64 host (`devcontainer up --workspace-folder .`), when the factory worker or a person runs in it, from the repository root and in this order, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `cargo deny check`, and then `rustc --version`, `clang --version`, `llvm-config --version`, `node --version`, `pnpm --version` and `cargo deny --version`, then each of the four gates exits 0, `git status --porcelain -- Cargo.lock` prints nothing after them, `rustc` prints the version pinned in `rust-toolchain.toml`, `clang` and `llvm-config` print major `23`, and `node`, `pnpm` and `cargo deny` print the exact versions pinned in the Dockerfile `ARG`s. The person compares each printed version with the pin and attaches the full output to the work item. It is the completion evidence of the row. Proves WS-05, WS-07.
- **AC-06** (check: unit): Given `deny.toml` at the repository root, when a test parses it, then: `[advisories]` fails on any vulnerability advisory, and yanked crates are denied; `[licenses] allow` is the allowlist of A-08 and nothing else; `[bans] multiple-versions` is exactly `"warn"` (`"allow"` hides duplicate crate versions, and `"deny"` fails the gate on transitive duplicates the project cannot fix, so both fail the test); `[sources] unknown-registry = "deny"` and `unknown-git = "deny"`, with crates.io the only allowed registry. Proves WS-06.
- **AC-07** (check: unit): Given `.devcontainer/devcontainer.json` and the Dockerfile it names, when a test reads them, then: the base image is referenced by `@sha256:` digest; the target platform is `linux/arm64`; LLVM and clang are installed as major `23` with `llvm-config` present; Node.js, pnpm and cargo-deny are each installed at one exact version `X.Y.Z`; `libwebkit2gtk-4.1-dev` is installed; Rust is installed through rustup with `--default-toolchain none`, so the toolchain comes from `rust-toolchain.toml`; the cargo-deny install uses the pin, either as `cargo +<pin>` or by running in a folder the build copied `rust-toolchain.toml` into; and no install line uses `latest` or `lts`, and no `cargo install` lacks an `@X.Y.Z`. The toolchain rule covers exactly these command forms in the Dockerfile's `RUN` commands (split at `&&`, `;` and `|`): `rustup toolchain install <x>`, `rustup toolchain uninstall <x>`, `rustup install <x>`, `rustup default <x>`, `cargo +<x> ...` and `--default-toolchain <x>` (or `--default-toolchain=<x>`). Each `<x>` must be the exact version in `rust-toolchain.toml`, or `none` for `--default-toolchain`. Other ways to pick a toolchain are not checked: the `RUSTUP_TOOLCHAIN` variable, `rustup run`, `rustup override set`, a second toolchain file, or a script that the Dockerfile calls. The rustup installer itself (`curl -fsSL https://sh.rustup.rs | sh -s -- ...`) is exempt from version pinning (see Deviations). This test reads the files only. That the built container really holds these versions is checked by AC-05. Proves WS-07.
- **AC-17** (check: unit): Given a clone of the repository in which a `Cargo.toml` gains a dependency and `Cargo.lock` is not updated (QA holdout S-11: `itoa = "1"` added to `[dependencies]` of `crates/model/Cargo.toml`), when the gate `cargo clippy --all-targets --locked -- -D warnings` runs, and then the gate `cargo test --locked`, then each exits non-zero before any crate is compiled or any test runs, its stderr says that the lock file needs to be updated and `--locked` was passed, and afterwards `git diff --exit-code -- Cargo.lock` exits 0 (the file is unchanged). The same holds when a tracked `Cargo.lock` is deleted from disk: both gates exit non-zero before any crate is compiled, and no `Cargo.lock` is created. With the committed, up-to-date `Cargo.lock`, both gates exit 0 and `git diff --exit-code -- Cargo.lock` exits 0. The check is the gate commands themselves, run as the factory runs them; QA repeats it in a scratch clone. Proves WS-05, WS-08.
- **AC-18** (check: unit): Given `README.md` and `architecture.md`, when the docs test in `crates/cli/tests/repo_files.rs` reads them, then the `sh` code block under the heading "Run the tests" in `README.md` and the numbered list under "Local development" in `architecture.md` each hold, as whole lines or list items in this order, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` and `cargo deny check`; and no line of a `sh` code block in `README.md` and no item of that list in `architecture.md` runs `cargo build`, `cargo clippy` or `cargo test` without `--locked`. `cargo run` lines are not checked (A-21). For a missing gate or a wrong order, the failure message names the file and the gate (for example `README.md: gate missing: cargo test --locked`). For an unlocked command, it names the file, the line number and the command (for example `README.md:<line>: cargo test without --locked`). Proves WS-08.

CLI output contract (system AC-03):

- **AC-08** (check: unit): Given the built `alg` binary, when it runs with any arguments except a help call (AC-15 defines a help call) (Examples: `--version`, no arguments, an unknown subcommand, an unknown flag, `-vv --version`, `-h --bogus`), then stdout holds exactly one JSON object followed by one newline and nothing else: its first byte is `{`, its last two bytes are `}` and `\n`, and no whitespace, log text or second value comes before or after the object. The object validates against `schemas/cli-output-0.1.schema.json`. The CLI test helper that checks this is shared, so each later command's test calls it. Proves CLI-OUT-01.
- **AC-09** (check: unit): Given `schemas/cli-output-0.1.schema.json` (JSON Schema draft 2020-12), when a test validates the example objects of the Examples table, then the valid envelope is accepted and each invalid one is rejected: a missing required field, an extra top-level field, `status` `NOT_APPLICABLE`, a `sha256` that is not 64 lowercase hex characters, and `schemaVersion` other than `"0.1"`. Proves CLI-OUT-01.
- **AC-10** (check: unit): Given a usage error (no subcommand, an unknown subcommand, an unknown flag, `-v` together with `-q`), when `alg` runs, then the exit code is 2 and the object is `status` `ERROR`, `diagnostics` with exactly one diagnostic of code `USAGE_ERROR`, severity `error`, a message that names the wrong argument, and `elementId`, `location`, `graphVersion` and `jsonPointer` all `null`; `artifacts` is `[]` and `result` is `null`. `USAGE_ERROR` is in the diagnostic-code enum in `model` and listed in `docs/diagnostics.md`. Proves CLI-OUT-02, CLI-OUT-03.
- **AC-11** (check: unit): Given the built `alg` binary, when it runs `alg --version` (or `alg -V`), then the exit code is 0 and the object is `command` `"version"`, `status` `PASS`, `diagnostics` `[]`, `artifacts` `[]`, and `result` `{"cliVersion": "0.1.0", "graphSchemaVersion": "0.1", "semanticsVersion": "0.1", "abiVersion": "0.1"}`. The values come from the constants in `model::versions` (the CLI version from the workspace package version), and `result` validates against `schemas/cli/version-0.1.schema.json`. The version flag given more than once (`alg -V --version`, `alg --version --version`) is the same call, with the same object and exit 0 (A-20). Proves CLI-OUT-04.
- **AC-12** (check: unit): Given the highest verbosity `-vv`, when `alg -vv --version` runs, then stdout parses as exactly one JSON object (AC-08), and stderr holds the events `command_started` (field `command`) and `command_finished` (fields `status`, `exit_code`, `duration_ms`), whose names are the constants in `model::events`. With `-q`, stderr is empty for `alg -q --version`. With no flag, stderr shows the info level and holds `command_finished` with `status=PASS` and `exit_code=0`. Proves CLI-OUT-05.
- **AC-13** (check: unit): Given the outcome of a command, when the mapping in `crates/cli/src/exit.rs` turns it into an exit code, then `PASS` gives 0; `FAIL`, `UNKNOWN` and `NOT_RUN` give 1; `ERROR` gives 2 for a usage error, 3 for input rejected before processing, 4 for a tool or environment error, and 130 for an interruption (section 5.3). A unit test covers each of the 8 rows of the Examples table. Proves CLI-OUT-02.
- **AC-14** (check: unit): Given stdout is a pipe whose read end is closed before `alg --version` writes its object, when it runs, then it exits with code 4 (I/O error), stderr holds one error-level line saying the output could not be written, and stderr has no Rust panic message (no text `panicked at`). A fully closed fd 1 (`alg --version >&-`) is not this case: it exits 0 (A-19). Proves CLI-OUT-02.
- **AC-15** (check: unit): Given a help call, when `alg` runs, then it prints the human-readable usage text (the binary name `alg`, the flags `-v`, `-q`, `--version`) on stdout, writes no JSON object, and exits 0. A help call is one where `-h` or `--help` appears, in any position, and every other argument is valid in this row: `-v`, `-vv`, `-q`, `-V` or `--version` (help wins over `--version`). The help flag given more than once (`alg -h -h`, `alg -h --help`) is still a help call (A-20). When `-h` or `--help` comes with any argument that is not valid, such as `--bogus`, an unknown subcommand, or `-v` together with `-q`, the call is a usage error (AC-10) and not a help call. This is the only output without a JSON object (deviation, see Deviations). Proves CLI-OUT-06.
- **AC-16** (check: unit): Given `crates/cli/Cargo.toml` and `README.md`, when a test reads them, then the package `cli` builds one binary named `alg` (`[[bin]] name = "alg"`), and `README.md` names the binary `alg` and shows `cargo run -p cli -- --version`. Proves CLI-OUT-04.

## Examples

**AC-01** Workspace members

| Starting state | Action | Today | Expected |
|---|---|---|---|
| Repository after the change | `cargo metadata --no-deps` | no `Cargo.toml`: error | 11 packages: model, validate, render, interp, codegen, contract, testgen, verify, evidence, agent, cli |
| Same | `cargo build --locked --workspace` | error | exit 0 |
| A 12th member `crates/foo` added (later row) | layering test | - | fails: `foo` has no row in the Layer rules table (AC-02) |

**AC-02** Layering rule function (made-up dependency lists)

| Dependency list | Expected |
|---|---|
| validate → model; cli → model, validate | pass |
| model → validate | fail: `model` may use nothing in the workspace, found `validate` |
| interp → codegen | fail: `interp` may not use `codegen` |
| codegen → interp | fail: `codegen` may not use `interp` |
| contract → interp | fail: `contract` may not use `interp` |
| verify → cli | fail: no crate may use `cli` |
| app → cli | fail: `app` may never use `cli` |
| wasm → model, validate, render | pass |
| wasm → interp | fail: `wasm` may not use `interp` |
| interp → codegen as a dev-dependency | fail (all dependency kinds are checked, A-04) |
| verify → serde (outside the workspace) | pass: only workspace-internal edges are checked |
| The real workspace of this change | pass |

**AC-03** Source check

| Source text in `crates/model/src/lib.rs` | Expected |
|---|---|
| `pub mod output;` | pass |
| `use std::fs::read;` | fail: `crates/model/src/lib.rs:1: std::fs` |
| `std::process::exit(1)` in `crates/render/src/x.rs` | fail, names the file and line |
| `use std::net::TcpStream;` in `crates/validate/src/lib.rs` | fail |
| `use std::fs;` in `crates/cli/src/main.rs` | pass (cli is not checked) |
| `/// Unlike std::fs, this never touches disk.` | pass (doc comment) |
| `let x = 1; // not std::net` | pass (line comment) |
| `/* std::process */ pub fn f() {}` | pass (block comment) |
| `let s = "std::fs";` | fail (string literals are checked, A-15) |
| `pub const U: &str = "http://x"; pub fn r() -> bool { std::fs::metadata("a").is_ok() }` | fail: `//` inside the string does not start a comment (A-17) |
| `pub const U: &str = "http://x";` | pass |
| `use std::{fs, process};` | fail: the group names `fs` and `process` |
| `use std::{collections::{HashMap}, net::TcpStream};` | fail: the nested group names `net` |
| `use std::{collections::HashMap, fmt};` | pass |
| `use std::*;` | fail |
| `let c = '"'; std::fs::read("a");` | fail: the char literal `'"'` does not open a string |

**AC-04** Toolchain pin

| `channel` value | Expected |
|---|---|
| `"1.NN.P"` (exact, A-05) | pass |
| `"stable"` | fail |
| `"1.NN"` (no patch) | fail |
| `"nightly-2026-12-01"` | fail |
| `Cargo.lock` committed, and `cargo build --locked --workspace` leaves it unchanged | pass |
| `Cargo.lock` never committed (present on disk, untracked) | fail: `git ls-files --error-unmatch Cargo.lock` exits non-zero |
| `Cargo.lock` listed in `.gitignore` and untracked | fail (same check) |
| Test run outside a git work tree, or with no `git` | fail (not skipped, A-18) |

Today (QA holdout S-11): with plain `cargo test` as the gate, a stale `Cargo.lock` is rewritten before the test and all tests pass. From this change that case is AC-17. A tracked `Cargo.lock` deleted from disk is also AC-17's case (the locked gates fail on it), not AC-04's.

**AC-05** Dev Container gate run (manual, Linux ARM64)

| Command in the container | Expected |
|---|---|
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | exit 0, no warning |
| `cargo test --locked` | exit 0; includes the layering, source-check, toolchain, deny, Dev Container, docs and CLI tests |
| `cargo deny check` | exit 0 (advisories, bans, licences, sources ok) |
| `git status --porcelain -- Cargo.lock` after the gates | prints nothing |
| `rustc --version` | `rustc X.Y.Z (...)` where `X.Y.Z` equals `channel` in `rust-toolchain.toml` |
| `clang --version`, `llvm-config --version` | major `23` (e.g. `23.1.8`) |
| `node --version`, `pnpm --version`, `cargo deny --version` | equal the Dockerfile `ARG` values |
| Any gate fails, or a printed version differs from its pin | the row is not done |
| Container cannot be built (no network, A-11) | the check fails; it is not skipped |

**AC-06** `deny.toml`

| Setting | Expected | Breaks it |
|---|---|---|
| `[sources] unknown-git` | `"deny"` | `"allow"` or missing |
| `[sources] unknown-registry` | `"deny"` | `"warn"` |
| `[licenses] allow` | exactly the list of A-08 | `GPL-3.0` added |
| `[advisories]` | vulnerabilities fail, yanked `deny` | yanked `allow` |
| `[bans] multiple-versions` | `"warn"` | `"allow"`, `"deny"` or missing |

**AC-07** Dev Container definition

| Item | Passes | Fails |
|---|---|---|
| Base image | `mcr.microsoft.com/devcontainers/base:ubuntu-24.04@sha256:<64 hex>` | `...:ubuntu-24.04` (tag only) |
| LLVM, clang | `llvm-23`, `llvm-23-dev`, `clang-23` from apt.llvm.org | `clang` (unversioned) |
| Node.js | one exact `X.Y.Z` of the Active LTS major (A-07) | `lts`, `latest`, `24` |
| pnpm | one exact `X.Y.Z` | `latest` |
| cargo-deny | `cargo install --locked cargo-deny@X.Y.Z` | `cargo install cargo-deny` |
| WebKitGTK | `libwebkit2gtk-4.1-dev` installed | missing |
| Platform | `linux/arm64` | not stated |
| Rust toolchain that builds cargo-deny | the pinned toolchain from `rust-toolchain.toml` (e.g. the build copies `rust-toolchain.toml` and runs `cargo install --locked cargo-deny@X.Y.Z` from that folder, or uses `cargo +X.Y.Z` with `X.Y.Z` equal to the pin) | `rustup toolchain install stable --profile minimal`, `cargo +stable install ...` |
| `rustup default` | absent, or the exact pin | `rustup default stable`, `rustup default nightly` |
| Other checked forms | `--default-toolchain none`, `rustup install <pin>` | `rustup toolchain uninstall stable`, `rustup install nightly-2026-01-01`, `cargo +1.99.0 ...` (not the pin), `--default-toolchain beta` |
| rustup installer | `curl -fsSL https://sh.rustup.rs \| sh -s -- -y --default-toolchain none --profile minimal` (the installer has no version: exempt) | - |
| Forms outside the check | `ENV RUSTUP_TOOLCHAIN=stable`, `rustup run stable cargo ...`, `rustup override set stable`: not detected; the test passes on them (accidental-change guard only) | - |

**AC-17** Stale lockfile fails the gates

| Starting state | Command | Today (plain gates) | Expected |
|---|---|---|---|
| Committed, up-to-date `Cargo.lock` | `cargo clippy --all-targets --locked -- -D warnings` | exit 0 | exit 0; `Cargo.lock` unchanged |
| Same | `cargo test --locked` | exit 0 | exit 0; `Cargo.lock` unchanged |
| `itoa = "1"` added to `crates/model/Cargo.toml`, `Cargo.lock` not updated | `cargo clippy --all-targets --locked -- -D warnings` | exit 0, `Cargo.lock` rewritten | non-zero; stderr names the lock file and `--locked`; `git diff --exit-code -- Cargo.lock` exits 0 |
| Same | `cargo test --locked` | 6 passed, exit 0, `Cargo.lock` rewritten (S-11) | non-zero before any test runs; `Cargo.lock` unchanged |
| A workspace crate's `version` changed, `Cargo.lock` not updated | `cargo test --locked` | exit 0, `Cargo.lock` rewritten | non-zero; `Cargo.lock` unchanged |
| Tracked `Cargo.lock` deleted from disk | `cargo test --locked` | plain `cargo test`: re-creates it, exit 0 | non-zero before any test runs; stderr names the lock file and `--locked`; no `Cargo.lock` is created |

**AC-18** Gate commands in the docs

| Text in the checked places | Expected |
|---|---|
| README "Run the tests" block: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `cargo deny check`, in that order | pass |
| architecture.md "Local development" list with the same four commands in that order | pass |
| README block line `cargo test` (today) | fail: `README.md:<line>: cargo test without --locked` |
| architecture.md item `cargo clippy --all-targets -- -D warnings` (today) | fail: `architecture.md:<line>: cargo clippy --all-targets -- -D warnings without --locked`, and `architecture.md: gate missing: cargo clippy --all-targets --locked -- -D warnings` (file name only) |
| architecture.md item `cargo build` (today, step 1) | fail: a plain build rewrites a stale `Cargo.lock` before the locked gates run |
| README block line `cargo build` under "Build and try the CLI" (today) | fail |
| README block line `cargo test -p cli --release --locked --test e2e` | pass |
| README block line `cargo run -p cli -- --version` | pass (`cargo run` is not checked, A-21) |
| `cargo test --locked` and `cargo clippy ...` in swapped order | fail: `README.md: gate out of order: cargo test --locked` (file name, no line number) |
| README block without `cargo deny check` | fail: `README.md: gate missing: cargo deny check` (file name, no line number) |

**AC-08** One object on stdout

| Call | stdout | Exit |
|---|---|---|
| `alg --version` | one object, valid | 0 |
| `alg` | one object, valid | 2 |
| `alg validate x.json` | one object, valid (`validate` does not exist yet) | 2 |
| `alg --bogus` | one object, valid | 2 |
| `alg -vv --version` | one object, valid; logs only on stderr | 0 |
| `alg -h --bogus` | one object, valid (usage error, not a help call) | 2 |
| stdout with two objects, or a log line before the object | test fails | - |
| stdout `" {...}\n"` (a leading space) or `"\n{...}\n"` (a leading newline) | the shared helper fails | - |
| stdout `"{...}"` (no newline), `"{...}\r\n"` or `"{...}\n\n"` | the shared helper fails | - |

**AC-09** Envelope schema

| Object | Expected |
|---|---|
| `{"schemaVersion":"0.1","command":"version","status":"PASS","diagnostics":[],"artifacts":[],"result":{}}` | valid |
| `{"schemaVersion":"0.1","command":null,"status":"ERROR","diagnostics":[{"code":"USAGE_ERROR","severity":"error","message":"m","elementId":null,"location":null,"graphVersion":null,"jsonPointer":null}],"artifacts":[],"result":null}` | valid |
| valid object without `diagnostics` | invalid |
| valid object plus `"extra": 1` | invalid |
| `status` `"NOT_APPLICABLE"` | invalid (a check status, not a command status) |
| `status` `"pass"` | invalid |
| artifact `{"kind":"svg","path":"a.svg","sha256":"ABC"}` | invalid |
| artifact with `sha256` of 64 lowercase hex | valid |
| `schemaVersion` `"0.2"` | invalid |

**AC-10** Usage errors

| Call | Today | `command` | Diagnostic message contains | Exit |
|---|---|---|---|---|
| `alg` | no binary | `null` | a subcommand is required | 2 |
| `alg validate` | no binary | `null` | `validate` | 2 |
| `alg --bogus` | no binary | `null` | `--bogus` | 2 |
| `alg -v -q --version` | no binary | `null` | `-q` or `-v` (cannot be used together) | 2 |

In every row: `status` `ERROR`, one diagnostic `USAGE_ERROR`, `artifacts` `[]`, `result` `null`.

**AC-11** Version

| Call | Expected `result` | Exit |
|---|---|---|
| `alg --version` | `{"cliVersion":"0.1.0","graphSchemaVersion":"0.1","semanticsVersion":"0.1","abiVersion":"0.1"}` | 0 |
| `alg -V` | same | 0 |
| `alg --version --bogus` | usage error (AC-10) | 2 |
| `alg -V --version` | same as `alg --version` (A-20) | 0 |
| `alg --version --version` | same as `alg --version` | 0 |

**AC-12** Logs

| Call | stdout | stderr |
|---|---|---|
| `alg -vv --version` | one object | holds `command_started` and `command_finished` with `status=PASS exit_code=0 duration_ms=<n>` |
| `alg --version` | one object | holds `command_finished` (info level) |
| `alg -q --version` | one object | empty |
| `alg -vv --bogus` | one object (exit 2) | holds `command_finished` with `status=ERROR exit_code=2` |

**AC-13** Exit mapping

| Outcome | Exit |
|---|---|
| `PASS` | 0 |
| `FAIL` | 1 |
| `UNKNOWN` | 1 |
| `NOT_RUN` | 1 |
| `ERROR`, usage error | 2 |
| `ERROR`, input rejected (e.g. `LIMIT_EXCEEDED`) | 3 |
| `ERROR`, tool or environment (e.g. I/O error) | 4 |
| `ERROR`, interrupted | 130 |

**AC-14** Closed pipe on stdout

| Starting state | Action | Expected |
|---|---|---|
| stdout is a pipe whose read end is closed | `alg --version` | exit 4; stderr holds one error-level line saying the output could not be written; no `panicked at` |
| stdout is a file (`> out.json`) | `alg --version` | exit 0; the file holds one object and one newline |
| fd 1 fully closed (`alg --version >&-`) | `alg --version` | exit 0; the object is lost; no `panicked at` (A-19: Rust's runtime points the closed fd at `/dev/null` before `main`) |

**AC-15** Help

| Call | stdout | Exit |
|---|---|---|
| `alg --help` | usage text naming `alg`, `-v`, `-q`, `--version`; not JSON | 0 |
| `alg -h` | same | 0 |
| `alg -vv --help` | same; logs (if any) only on stderr | 0 |
| `alg --version -h` | same (help wins over `--version`) | 0 |
| `alg -h -h`, `alg -h --help` | same (help given twice, A-20) | 0 |
| `alg -h --bogus` | one JSON object, usage error naming `--bogus` | 2 |
| `alg --help validate` | one JSON object, usage error naming `validate` | 2 |
| `alg -v -q --help` | one JSON object, usage error (`-v` with `-q`) | 2 |

**AC-16** Binary name

| File | Expected |
|---|---|
| `crates/cli/Cargo.toml` | `[[bin]] name = "alg"` |
| `README.md` | names `alg`; shows `cargo run -p cli -- --version` |

## Threats

- **THR-01**: a crate with a known RustSec vulnerability, a yanked version or a licence outside the allowlist enters the build through a new dependency → `cargo deny check` is a gate with advisories failing on vulnerabilities and a fixed licence allowlist (A03, owasp-asvs rule 8) (check: AC-05 and AC-06).
- **THR-02**: a dependency is pulled from an unknown registry or git repository, or its resolved version changes between builds (tampering) → `[sources]` denies unknown registries and git, `Cargo.lock` is committed, and every build and gate command uses `--locked`, so a stale lockfile fails the gate instead of being rewritten (check: AC-04, AC-06, AC-17 and AC-18).
- **THR-03**: the Dev Container base image tag is moved to a different image, or a change to the Dockerfile slips in an unpinned tool or toolchain by accident, so the factory runs the gates on tools nobody chose → the base image is pinned by digest, Node.js, pnpm and cargo-deny by exact version, LLVM and clang by major, and every toolchain named in the command forms AC-07 lists (for example the one that builds cargo-deny) is the pin from `rust-toolchain.toml`, never `stable`, `beta` or `nightly`. The rustup installer itself (`https://sh.rustup.rs`) is exempt from version pinning: it is fetched over HTTPS and installs no toolchain (`--default-toolchain none`); the toolchain comes from the pin. The check guards against accidental changes, not deliberate bypass (check: AC-07).
- **THR-04**: a log line, a panic message or a second object on stdout makes a pipeline read a wrong status (A10, mishandling of exceptional conditions) → only the output writer in `cli` writes stdout, logs go to stderr, and a failed write exits 4 without a panic (check: AC-08, AC-12 and AC-14).

## AC coverage

Roadmap row: 001

| System spec criterion | Work item criteria |
|---|---|
| AC-01 | AC-01, AC-02, AC-03 |
| AC-02 | AC-04, AC-05, AC-06, AC-07, AC-17, AC-18 |
| AC-03 | AC-08, AC-09, AC-10, AC-11, AC-12, AC-13, AC-14, AC-15, AC-16 |

## Deviations

- `--help` and `-h` print human-readable usage text on stdout with exit 0, and no JSON object (AC-15). System AC-03 and section 5.3 say every command writes exactly one JSON object. Decision: help is not a command. It is for a person at a terminal, and a pipeline never calls it. Every other call, `--version` included, writes the envelope.
- The gate run in the Dev Container on Linux ARM64 and the printed tool versions (AC-05) are a named manual check ("Dev Container gate run"), not a T1 test. System AC-02 is tier T1 as a whole. Decision: every part of system AC-02 that can be checked from the files is a T1 test (AC-04, AC-06, AC-07). The four gate commands are run by the factory as its gate commands, next to `cargo test --locked` and not inside it (no test calls `cargo fmt`, `cargo clippy`, `cargo test` or `cargo deny`). Only building the container and running the gates and version commands inside it is manual. Why: no test inside the process can build and enter a container. The roadmap row already names this run as the row's completion evidence.

- The gates are `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` (AC-05, AC-17, AC-18), and the docs list them so. System AC-02, the Tests and build row of section 8, `architecture.md` "Local development" and `README.md` "Run the tests" name `cargo clippy --all-targets -- -D warnings` and plain `cargo test`. Decision: every gate and build command that resolves dependencies runs with `--locked`; `cargo fmt --check` and `cargo deny check` stay as they are. This work item changes `README.md` and `architecture.md` in the repository to match (AC-18). Why: the plain commands rewrite an out-of-date `Cargo.lock` before any test runs, so a stale lock passed every gate (QA holdout S-11, THR-02). Decided at the spec gate by the reviewer.
- The rustup installer (`curl -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal`) is not pinned to a version (AC-07, THR-03). D-46 (Q-22 answer: "pinned rustup and LLVM") and section 8 ("rustup with the pinned toolchain") call for pinned tools. Decision: the Rust toolchain is pinned through `rust-toolchain.toml`, and the rustup installer is exempt. Why: the installer installs no toolchain itself, and the toolchain that builds and tests the code is the pin. Decided at the spec gate by the reviewer.

## Capability changes

### workspace

**Added**:
- **WS-01**: The Rust code is one Cargo workspace with the crates `model`, `validate`, `render`, `interp`, `codegen`, `contract`, `testgen`, `verify`, `evidence`, `agent` and `cli` under `crates/`. It builds with `cargo build --locked --workspace`.
- **WS-02**: A layering test reads `cargo metadata` and fails on any workspace-internal dependency (normal, build or dev) that the Layer rules table of `architecture.md` does not allow, and on a workspace crate that has no row there. The rows of `wasm` and `app` are checked once those crates exist.
- **WS-03**: The sources of `model`, `validate` and `render` contain no `std::fs`, `std::process` or `std::net` outside comments, written as a path, inside a `std::{...}` group, or through `std::*`. A source check fails on any of them.
- **WS-04**: `rust-toolchain.toml` pins one exact stable Rust version with rustfmt and clippy, and `Cargo.lock` is committed and tracked by git.
- **WS-05**: The gates `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` and `cargo deny check` pass in the Dev Container on Linux ARM64, and the tools in it print their pinned versions.
- **WS-06**: `deny.toml` fails the build on vulnerability advisories and yanked crates, allows only the listed licences, warns on multiple versions of a crate, and denies unknown registries and git sources.
- **WS-07**: The Dev Container (`.devcontainer/`, `linux/arm64`) has a base image pinned by digest, LLVM and clang of one major version, exact versions of Node.js, pnpm and cargo-deny, WebKitGTK (`libwebkit2gtk-4.1-dev`), and Rust through rustup from `rust-toolchain.toml`. Every toolchain that a `rustup toolchain install|uninstall`, `rustup install`, `rustup default`, `cargo +<x>` or `--default-toolchain` command in the Dockerfile names is that pin (`none` for `--default-toolchain`). The rustup installer itself is not pinned.
- **WS-08**: A `Cargo.lock` that is out of date with any `Cargo.toml` fails the gates: they run with `--locked` and never rewrite the file. `README.md` and the "Local development" list in `architecture.md` show the gate commands with `--locked`, and no `cargo build`, `cargo clippy` or `cargo test` command there without it.

**Modified**: none

**Removed**: none

### cli-output

**Added**:
- **CLI-OUT-01**: Every `alg` call except a help call writes exactly one JSON object to stdout, followed by one newline: `{schemaVersion, command, status, diagnostics, artifacts, result}`. It validates against `schemas/cli-output-0.1.schema.json`. `schemaVersion` is `"0.1"`. `status` is one of `PASS`, `FAIL`, `UNKNOWN`, `NOT_RUN` and `ERROR`. `artifacts` items are `{kind, path, sha256}`. No other top-level field is allowed.
- **CLI-OUT-02**: The exit code follows the status. `PASS` is 0. `FAIL`, `UNKNOWN` and `NOT_RUN` are 1. `ERROR` is 2 for a usage error, 3 for input rejected before processing, 4 for a tool or environment error (including a failed write to stdout), and 130 for an interruption.
- **CLI-OUT-03**: A usage error gives status `ERROR`, exit 2, and one diagnostic `USAGE_ERROR` (severity `error`) whose message names the wrong argument. Its `command` is `null` when no subcommand was recognised.
- **CLI-OUT-04**: The binary is named `alg`. `alg --version` (or `-V`) gives status `PASS`, exit 0, and `result` `{cliVersion, graphSchemaVersion, semanticsVersion, abiVersion}`, read from `model::versions`.
- **CLI-OUT-05**: Logs are `tracing` events on stderr only, with the verbosity flags `-q` (errors only), none (info), `-v` (debug) and `-vv` (trace). Each call logs `command_started` (command) and `command_finished` (status, exit_code, duration_ms).
- **CLI-OUT-06**: A help call, `-h` or `--help` with only valid other arguments, prints human-readable usage text on stdout and exits 0. Help combined with an invalid argument is a usage error. A help or version flag given more than once counts once.

**Modified**: none

**Removed**: none

## Human checkpoints

- Before the work item review: the "Dev Container gate run" (AC-05). This is the output of the four locked gate commands and the six version commands from a container built from `.devcontainer/` on Linux ARM64. If the factory worker cannot build or run containers, a person runs `devcontainer up` and the commands on a Linux ARM64 machine and attaches the output.
- At the spec gate: the binary name `alg` (A-01) and the licence allowlist (A-08) are accepted with the spec, or commented on.

## Out of scope

- Any command logic: `validate`, `render`, `compile`, `run`, `generate-tests`, `verify`, `evidence`, `propose`, `diff`, `accept`, `measure` (their own rows). Until a row adds a subcommand, calling it is a usage error.
- Signal handling (SIGINT, SIGTERM, Ctrl-C) and the child cleanup of D-45. Only the mapping of an interruption to exit 130 is built here (AC-13).
- Worker-mode dispatch, config loading (`toolchain.toml`, `model::config`), input checks (`model::input`), hashing (`model::hash`), element IDs and the graph schema (row 002 and later).
- The crates `wasm` (row 022) and `app` (row 024). Their layering rows are in the test now.
- The `ide/` project, its Node.js version file, its pnpm gates and `.dependency-cruiser.cjs` (row 021).
- Any CI file (D-47 is open).
- Ways to pick a Rust toolchain in the Dockerfile other than the command forms AC-07 lists (`RUSTUP_TOOLCHAIN`, `rustup run`, `rustup override set`, a second toolchain file, a called script). Pinning the rustup installer itself.
- Detecting deliberate bypass of the text checks (AC-03, AC-07, AC-18): they guard against accidental changes. A tracked `Cargo.lock` deleted from disk in AC-04: AC-17's locked gates cover it.
- Rust targets other than the host target (`wasm32` in rows 017 and 022; macOS and Windows in rows 018 and 019).
- Alignment with the Software Factory's own command or result conventions (D-16 is open; D-15's format applies).

## Sources

- `/specs/.factory9/roadmap/001-workspace-foundation.md`: scope, criteria, tests and completion evidence of the row.
- `/specs/.factory9/system-spec.md`: section 1.5 (AC-01 to AC-03), 5.0 (crates), 5.3 (CLI output and exit codes), 7.1, 8 (logs, tests and build, local development, dependencies, threats), 10.
- `/specs/architecture.md`: Code structure, Layer rules, Logs, Errors, Local development, Patterns (CLI output, Versions, Logging, Errors, Diagnostic codes, Tests).
- `/specs/README.md`: Statuses, Run it locally, commands, envelope and exit codes, Run the tests.
- Decisions `/specs/.factory9/decisions/`: D-07, D-15, D-16, D-29, D-30, D-31, D-32, D-33, D-34, D-38, D-40, D-46, D-47.
- `/specs/knowledge/llvm-cranelift-targets.md`: current LLVM major 23 (23.1.8, 2026-12-15); llvm-sys needs `llvm-config`, which the apt.llvm.org packages have.
- `/specs/knowledge/tauri-desktop-app.md`: the Linux build dependency `libwebkit2gtk-4.1-dev`; Linux ARM64 builds on Ubuntu ARM runners.
- `/factory-skills/skills/owasp-asvs/SKILL.md`: dependency rules (A03) and error handling (A10).
- The second spec gate rejection by the reviewer (2026-12): AC-04 example, AC-18 messages, AC-07 forms, the rustup installer exemption, text checks as accidental-change guards.
- `/workspace/crates/cli/tests/devcontainer.rs` (`toolchain_refs`, `unpinned_install_lines`) and `/workspace/crates/cli/tests/repo_files.rs` (`gate_order_ok`, `unlocked_cargo`): the forms and messages the current tests check.
- The spec gate rejection by the reviewer (2026-12): the gates run `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`.
- `/workspace/README.md` ("Run the tests", "Build and try the CLI") and `/workspace/architecture.md` ("Local development"): the gate commands as they read today.
- `/factory-work-item/qa.json`: the QA report of the first build (S-09, S-11, S-23, AC-07, THR-03 and the low findings) that this revision answers.

## Assumptions

- **A-01**: The binary is named `alg` (package `cli`, `[[bin]] name = "alg"`). Why: system AC-03 leaves the name to this row. The package stays `cli` because `architecture.md` runs `cargo run -p cli`. `alg` is short and matches "Algorithm Language".
- **A-02**: The workspace version is `0.1.0` (`[workspace.package] version`), and it is the CLI version. The graph schema, semantics and ABI versions are all `"0.1"`, as constants in `model::versions`. Why: section 5.1 (schema 0.1), `docs/semantics-0.1.md` and section 5.4 (ABI 0.1) in the system spec; common practice for a first release.
- **A-03**: The stub crates declare no workspace dependency, except that `cli` depends on `model` (for the envelope, status, diagnostic, events and versions types). Later rows add the dependencies they need, within the table. Why: the table says what a crate *may* use, and unused dependencies add nothing.
- **A-04**: The layering test checks normal, build and dev dependencies. A row that needs a dev-dependency the table does not allow changes the table first. Why: `architecture.md` says "a new crate or IDE folder gets a row here first", and a dev-dependency from interp to codegen would weaken the independence that REQ-11 needs.
- **A-05**: `rust-toolchain.toml` pins the newest stable Rust release on the day the row is built, written as an exact `X.Y.Z`, with `profile = "minimal"` and the components `rustfmt` and `clippy`. Why: D-29 asks for one pinned stable version and names no number. inkwell 0.10.0 needs Rust 1.85 or later (knowledge file).
- **A-06**: LLVM and clang are pinned to major 23 (`llvm-23`, `llvm-23-dev`, `clang-23` from apt.llvm.org, which include `llvm-config`). The exact patch is the one the container gets and is recorded in AC-05's evidence. Why: D-30 pins one LLVM major. 23 is the current major (knowledge file, 2026-12-15). Row 006 may change it if the spike needs another.
- **A-07**: The Dev Container base is `mcr.microsoft.com/devcontainers/base:ubuntu-24.04`, pinned by digest, for `linux/arm64`. Node.js is the exact newest release of the Active LTS major on the day the row is built, pnpm and cargo-deny are their exact newest releases, and all are pinned as Dockerfile `ARG`s. Why: Ubuntu packages `libwebkit2gtk-4.1-dev`, and Tauri builds Linux ARM64 on Ubuntu ARM runners (knowledge file). D-46 asks for pinned tools.
- **A-08**: The licence allowlist in `deny.toml` is `MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unicode-3.0`, `Zlib`. The workspace crates are `publish = false`, so their own licence is not checked. A later row that needs another licence adds it in its own change. Why: these are the usual licences of the Rust crates the decisions name (clap, serde, serde_json, tracing, thiserror). No source names a licence policy of the client.
- **A-09**: Logs use `tracing-subscriber`'s text format, one line per event with `key=value` fields and no ANSI colours when stderr is not a terminal. The levels are: `-q` error, none info, `-v` debug, `-vv` (or more) trace. `-v` with `-q` is a usage error. Why: D-33 names `tracing` and a verbosity flag, but no format. Text is what a person reads on stderr, and pipelines read only stdout.
- **A-10**: `command` in the envelope is the recognised subcommand name. For `--version` it is `"version"`. For a usage error with no recognised subcommand it is `null`. A diagnostic's `elementId`, `location`, `graphVersion` and `jsonPointer` are `null` when the diagnostic is not about a graph element. `severity` is `error` or `warning`. Why: section 5.2 lists the fields, and the Patterns table says "an element ID and the graph version when one exists".
- **A-11**: The gates need network access to crates.io (cargo), the RustSec advisory database (cargo-deny), the container registry, apt.llvm.org and nodejs.org (container build). Without it a gate fails. It is not skipped. Why: cargo-deny fetches the advisory database, and nothing is vendored.
- **A-12**: The schema tests use the `jsonschema` crate as a dev-dependency of `cli`, and the CLI tests run the built binary through `CARGO_BIN_EXE_alg`. Why: system AC-03 needs validation against a JSON Schema, and the Tests pattern puts integration tests in `crates/<crate>/tests/`.
- **A-13**: The repository-structure tests (AC-04, AC-06, AC-07, AC-16) live in `crates/cli/tests/` next to `layering.rs` and read the files relative to `CARGO_MANIFEST_DIR`. Why: `architecture.md` puts the layer test in `crates/cli/tests/`. One place keeps the repository checks together.
- **A-14**: The output writer writes the object and the newline with one write to a locked stdout and checks the result. A write error (for example a closed pipe) logs at error level on stderr and exits 4. Why: section 5.3 maps an I/O error to 4, and owasp-asvs rule 7 says no stack trace to users.
- **A-15**: The source check (AC-03) ignores comments but not string literals. A string that holds `std::fs` fails the check, and the author rewrites it. Why: a doc comment that names `std::fs` is common and harmless. A string with that text is rare in these crates, and checking strings too keeps the check simple. The check only needs to know where literals start and end (A-17). It does not have to understand their contents.
- **A-17**: The source check (AC-03) scans each file once. It recognises string literals (`"..."` with `\` escapes, `r"..."`, `r#"..."#` with any number of `#`), char literals (`'x'`, `'\''`, `'"'`) and lifetimes (`'a`), so that `//` or `/*` inside a literal does not start a comment. It searches all text outside comments, strings included (A-15). It does not parse Rust beyond this, so `use std as s; s::fs` and a macro that builds the path are not detected. `cargo fmt --check` makes paths read `std::fs` with no spaces. Why: QA found that `"http://x"` hid real code after it, and that `use std::{fs, process};` passed (QA report, findings on AC-03). These two forms are common. An alias of `std` is rare and needs a full parser.
- **A-18**: The lockfile check (AC-04) asks git whether `Cargo.lock` is tracked (`git ls-files --error-unmatch Cargo.lock`), and also keeps the `cargo build --locked` check. The tests run in a git clone of the repository (the factory worker and the Dev Container both have git). Why: plain `cargo test` writes a missing `Cargo.lock` before any test runs, so checking only that the file exists cannot fail (QA scenario S-09). Plain `cargo test` also rewrites a stale `Cargo.lock` before the tests run (QA holdout S-11). Since the spec gate, the gates run with `--locked` (AC-17), which catches both cases before any test; the git check stays, because `--locked` does not see a file that is missing from git but present on disk.
- **A-19**: "Stdout is closed" in AC-14 means a pipe whose reader has gone away, so the write fails with a broken pipe error. A fully closed fd 1 (`>&-`) is treated like `>/dev/null`: exit 0. Why: Rust's standard library on Unix opens `/dev/null` on a closed fd 0, 1 or 2 before `main` runs, so the program sees a working stdout and no write error occurs (QA finding on AC-14, `alg --version >&-` gave exit 0). Detecting this would need code that runs before the runtime starts, for no pipeline case: a pipeline always reads stdout through a pipe or a file.
- **A-20**: A flag given more than once counts once: `-h`/`--help` in any mix is one help request, `-V`/`--version` in any mix is one version request, `-q -q` is `-q`, and `-v` given twice or more is `-vv` (A-09). Why: QA found that clap rejected `alg -V --version` with the message "the argument '--version' cannot be used together with '--version'" and made `alg -h -h` a usage error. Common CLIs accept a repeated flag.
- **A-21**: The Dev Container has no instructions file of its own: `devcontainer.json` holds no command, and the instructions for working in it are `README.md` ("Get the tools", "Build and try the CLI", "Run the tests") and the "Local development" list in `architecture.md`. AC-18 checks those places. `cargo run` lines are not checked, because `cargo run` tries the CLI and is no gate, and AC-16 needs the exact text `cargo run -p cli -- --version`. Later rows' lines in the same places (the e2e suite, `cargo test --release -p verify --test limits_fit` in prose) follow the same rule when they are in a checked place; prose outside the code block and the list is not checked. Why: the reviewer named the repository docs and the Dev Container instructions, and these are the only places that list commands.
- **A-16**: The spec fixes the form of each pin (an exact `X.Y.Z`, a `@sha256:` digest, LLVM major 23) but not the numbers. The implementer picks the newest releases on the day the row is built (A-05, A-07). AC-04 and AC-07 test the form. AC-05 records the real versions and compares them with the pins. Why: D-29, D-30 and D-46 ask for pinned tools and name no number. A number written into the spec now would be stale on the day of the build.
