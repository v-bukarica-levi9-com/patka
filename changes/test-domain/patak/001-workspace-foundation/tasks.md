# Tasks: 001-workspace-foundation

## Wave 1

### T1: Create the Rust project skeleton

Run the environment's scaffold commands in the repository, which has only documents. They create a root Cargo.toml (package `app`), src/lib.rs, and `/target` in .gitignore. T2 turns the root into a virtual workspace. This task adds no check beyond the environment's checks.

- Acceptance: none
- Files: none

## Wave 2

### T2: Cargo workspace with 11 crate stubs, pinned toolchain, deny.toml and lockfile

Slice 1 of the spec. Keep the hand-written part small: stubs and config only. The crates.io dependencies of the CLI come in T6.

Root Cargo.toml:
- A VIRTUAL workspace: no [package]. Delete src/lib.rs from the scaffold. A root package `app` would be a 12th member and would take the name the Layer rules table keeps for the Tauri crate.
- `[workspace] members = ["crates/*"]`, `resolver = "3"`.
- `[workspace.package]`: `version = "0.1.0"` (A-02), `edition = "2024"`, `publish = false`.
- `[workspace.dependencies]`: only `serde_json = "1"` and `toml` (current major). T6 adds the others.

Crates:
- crates/<name>/Cargo.toml for model, validate, render, interp, codegen, contract, testgen, verify, evidence, agent and cli. Each uses `version.workspace = true`, `edition.workspace = true`, `publish.workspace = true`.
- Workspace dependencies (A-03): only cli -> model (`model = { path = "../model" }`).
- cli dev-dependencies: serde_json and toml (workspace = true). No other external dependency in this task.
- Stub sources: src/lib.rs with only a crate doc comment (`//! ...`) for the 10 library crates. cli is binary-only: `[[bin]] name = "alg"`, `path = "src/main.rs"`, with `fn main() {}`.

rust-toolchain.toml (A-05): `[toolchain] channel = "X.Y.Z"`, the newest stable release on the build day (the worker has 1.100.1; use it unless a newer stable exists), `profile = "minimal"`, `components = ["rustfmt", "clippy"]`.

deny.toml, cargo-deny 0.22 format (`version = 2` sections):
- [advisories]: vulnerabilities always deny, `yanked = "deny"`, no `ignore` entries.
- [licenses]: `allow` exactly MIT, Apache-2.0, `Apache-2.0 WITH LLVM-exception`, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Zlib (A-08); `[licenses.private] ignore = true` (the workspace crates are publish = false). Licences of the list that no crate uses only warn (`unused-allowed-license = "allow"` is fine).
- [bans]: `multiple-versions = "warn"`.
- [sources]: `unknown-registry = "deny"`, `unknown-git = "deny"`, `allow-registry` = only the crates.io index.
- Never widen the allowlist; a licence outside it is reported, not added.

Run `cargo generate-lockfile` (or a build) once and commit Cargo.lock.

Tests, crates/cli/tests/repo_files.rs. Read files relative to `CARGO_MANIFEST_DIR` (the root is two levels up); parse TOML with the toml crate and JSON with serde_json.
- AC-01 (a): run `env!("CARGO") metadata --format-version 1 --no-deps --locked --manifest-path <root>/Cargo.toml`. Assert the workspace members are exactly the 11 names, each with its manifest at crates/<name>/Cargo.toml.
- AC-01 (b), AC-04: run `env!("CARGO") build --locked --workspace --offline --manifest-path <root>/Cargo.toml --target-dir <dir>` where <dir> is a fresh directory under std::env::temp_dir() (never the repository, never the default target dir: the running `cargo test` holds the lock of that one, and a nested build there would wait forever). `--offline` works because the outer `cargo test` has already fetched every crate. Assert exit 0, then that Cargo.lock is byte-for-byte unchanged (read it before and after). Remove the temp dir at the end.
- AC-04: channel matches `^[0-9]+\.[0-9]+\.[0-9]+$` (write it as a small pure function `is_exact_version(&str) -> bool`, no regex crate), components include rustfmt and clippy, Cargo.lock exists at the root. Unit-test the function on the Examples rows: `stable`, `1.NN`, `nightly-2026-12-01` fail; `1.100.1` passes.

All four checks must be green, `cargo deny check` included.

- Acceptance: AC-01, AC-04, THR-02
- Files: `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `rust-toolchain.toml`, `deny.toml`, `crates/model/Cargo.toml`, `crates/model/src/lib.rs`, `crates/validate/Cargo.toml`, `crates/validate/src/lib.rs`, `crates/render/Cargo.toml`, `crates/render/src/lib.rs`, `crates/interp/Cargo.toml`, `crates/interp/src/lib.rs`, `crates/codegen/Cargo.toml`, `crates/codegen/src/lib.rs`, `crates/contract/Cargo.toml`, `crates/contract/src/lib.rs`, `crates/testgen/Cargo.toml`, `crates/testgen/src/lib.rs`, `crates/verify/Cargo.toml`, `crates/verify/src/lib.rs`, `crates/evidence/Cargo.toml`, `crates/evidence/src/lib.rs`, `crates/agent/Cargo.toml`, `crates/agent/src/lib.rs`, `crates/cli/Cargo.toml`, `crates/cli/src/main.rs`, `crates/cli/tests/repo_files.rs`
- After: T1

## Wave 3

### T3: Test the cargo-deny configuration

Write crates/cli/tests/supply_chain.rs, a new file only. Parse <root>/deny.toml (relative to `CARGO_MANIFEST_DIR`) with the toml crate (a dev-dependency since T2).

AC-06, one assertion per row of the Examples table:
- `[sources] unknown-git == "deny"` and `unknown-registry == "deny"`; `allow-registry` holds only the crates.io index URL.
- `[licenses] allow`, as a set, equals exactly the 8 names of A-08 (a const in the test); a `GPL-3.0` entry or a missing name fails.
- `[advisories]`: `yanked == "deny"`, no `ignore` entries, and no setting that lowers vulnerabilities below deny.
- `[bans] multiple-versions` is "warn" or "deny" (at most warn means never "allow").

Write the checks as pure functions over a `toml::Table` and unit-test each on a made-up table for the "Breaks it" column (`unknown-git = "allow"`, missing `unknown-git`, `unknown-registry = "warn"`, GPL-3.0 added, `yanked = "allow"`). Do not change deny.toml or any Cargo.toml.

- Acceptance: AC-06, THR-01, THR-02
- Files: `crates/cli/tests/supply_chain.rs`
- After: T2

### T4: Layering test and source check over cargo metadata

Write crates/cli/tests/layering.rs, a new file only.

(1) Layering, AC-02:
- A const table copied from the Layer rules table of /specs/architecture.md, with a comment naming it:
  - model: none. validate, render, interp, contract: model. codegen: model, validate. testgen: model, validate, contract. verify: model, validate, interp, contract, testgen. evidence: model, verify. agent: model, validate, render, contract. cli: the 10 core crates. wasm: model, validate, render. app: the 10 core crates, never cli.
- A pure function `check(edges: &[(&str, &str, &str)]) -> Vec<String>` (from, to, kind). One message per edge the table does not allow and one per crate with no row, in the wording of the Examples: "`model` may use nothing in the workspace, found `validate`", "`interp` may not use `codegen`", "no crate may use `cli`", "`app` may never use `cli`", and "`foo` has no row in the Layer rules table".
- All dependency kinds (normal, build, dev) are checked (A-04).
- Unit-test it on every row of the AC-02 Examples (wasm and app rows included), on a dev-dependency edge, and on the AC-01 row with a 12th crate `foo`.
- The real test runs `env!("CARGO") metadata --format-version 1 --no-deps` on the root manifest, parses it with serde_json, and builds the edges from the workspace members' dependencies whose name is a member (path dependencies); external crates are ignored. Every member must have a row. Assert the list is empty.

(2) Source check, AC-03:
- A pure function that strips comments from Rust source and keeps line numbers: `//`, `///`, `//!` to end of line, and nested `/* */` blocks. It does NOT skip string literals (A-15).
- A pure function that reports `<path>:<line>: std::fs` (same for std::process and std::net).
- Unit-test both on every row of the AC-03 Examples.
- The real test walks crates/{model,validate,render}/src/**/*.rs with std::fs and asserts no findings.

Use only serde_json and std. Do not change any Cargo.toml.

- Acceptance: AC-02, AC-03
- Files: `crates/cli/tests/layering.rs`
- After: T2

### T5: Dev Container for Linux ARM64 with pinned tools

Slice 3.

.devcontainer/devcontainer.json: plain JSON, no comments (the test parses it with serde_json). `build.dockerfile = "Dockerfile"`, platform `linux/arm64` (for example `build.options: ["--platform=linux/arm64"]`).

.devcontainer/Dockerfile:
- `FROM --platform=linux/arm64 mcr.microsoft.com/devcontainers/base:ubuntu-24.04@sha256:<real digest>` (A-07).
- ARGs with exact X.Y.Z values: NODE_VERSION (newest release of the Active LTS major), PNPM_VERSION, CARGO_DENY_VERSION (the worker uses 0.22.3; prefer it unless a newer release exists).
- LLVM 23 from apt.llvm.org (`llvm-23`, `llvm-23-dev`, `clang-23`), with llvm-config and clang on the PATH (update-alternatives or symlinks to the -23 binaries).
- `libwebkit2gtk-4.1-dev`.
- Node.js from the nodejs.org arm64 tarball at NODE_VERSION; pnpm with `npm install -g pnpm@${PNPM_VERSION}`.
- rustup with `--default-toolchain none`, so rust-toolchain.toml picks the toolchain on the first cargo call.
- `cargo install --locked cargo-deny@${CARGO_DENY_VERSION}`.
Look up the real digest and versions; never make one up. Without network, stop and say so.

Test crates/cli/tests/devcontainer.rs (AC-07, file reads only), every row of the AC-07 Examples: digest form `@sha256:` + 64 lowercase hex; linux/arm64; the three -23 packages; exact X.Y.Z ARGs; the cargo-deny install form; WebKitGTK; rustup; no install line with `latest`, `lts` or an unpinned `cargo install`. Write the line checks as pure functions and unit-test them on the failing examples of the table.

AC-05 (manual, Human checkpoint) is the gate run in this container after the build. This task makes it possible but cannot run it: say in the output that the 'Dev Container gate run' is still open.

- Acceptance: AC-07, AC-05, THR-03
- Files: `.devcontainer/devcontainer.json`, `.devcontainer/Dockerfile`, `crates/cli/tests/devcontainer.rs`
- After: T2

### T6: Add the crates.io dependencies of the CLI

Add every remaining crates.io dependency of this row at once, so the licence allowlist meets the real tree early and no later task touches a Cargo.toml or Cargo.lock.

- Root `[workspace.dependencies]`: add clap 4 (default features), serde 1 (feature `derive`), thiserror 2, tracing 0.1, tracing-subscriber 0.3 (feature `fmt`), jsonschema (current major, `default-features = false`: no HTTP or file resolvers, no TLS licences).
- crates/model/Cargo.toml: serde (workspace = true).
- crates/cli/Cargo.toml: clap, serde, serde_json, thiserror, tracing, tracing-subscriber as dependencies; jsonschema as a dev-dependency (serde_json and toml stay dev-dependencies too; serde_json moves to `[dependencies]` because the binary serialises the envelope).
- Let cargo update Cargo.lock (generated, not hand-written; the hand-written diff is about 20 lines of TOML).
- Run `cargo deny check`. A planning probe of this tree (clap 4.6, serde 1.0.230, jsonschema 0.67 without default features) passed the A-08 allowlist with only duplicate-version warnings. If a licence outside the list shows anyway, turn off the feature that pulls it in; never widen the list: report it.

No source change: the dependencies stay unused until T8 to T13 (rustc and clippy do not warn about unused crate dependencies by default).

- Acceptance: THR-01
- Files: `Cargo.toml`, `Cargo.lock`, `crates/model/Cargo.toml`, `crates/cli/Cargo.toml`
- After: T2

### T7: README names the alg binary

AC-16.
- README.md, section 'Build and try the CLI': state that the package `cli` builds the binary `alg`, and show `cargo run -p cli -- --version`. Keep the existing text.
- Add a test to crates/cli/tests/repo_files.rs (from T2): crates/cli/Cargo.toml has a `[[bin]]` entry with `name = "alg"` (parsed with toml), and README.md names `alg` and contains `cargo run -p cli -- --version`.
Do not change any Cargo.toml.

- Acceptance: AC-16
- Files: `README.md`, `crates/cli/tests/repo_files.rs`
- After: T2

## Wave 4

### T8: Envelope types in model and docs/diagnostics.md

Slice 2a: the types of the CLI output pattern. Export the modules from crates/model/src/lib.rs. Never write std::fs, std::process or std::net in model, not even in strings (AC-03 checks it).

- output.rs: `pub const SCHEMA_VERSION: &str = "0.1"`. `Envelope<T: Serialize> { schema_version: String, command: Option<String>, status: Status, diagnostics: Vec<Diagnostic>, artifacts: Vec<Artifact>, result: Option<T> }` (generic: model depends on serde only, not serde_json; `result: None` serialises as null). Constructor helpers `Envelope::new(command, status)` that set SCHEMA_VERSION. `Artifact { kind, path, sha256 }`. serde `rename_all = "camelCase"`; Option fields serialise as null and are never skipped.
- status.rs: `Status` with PASS, FAIL, UNKNOWN, NOT_RUN, ERROR, NOT_APPLICABLE (SCREAMING_SNAKE_CASE). The one status enum of the Statuses pattern.
- diagnostic.rs: `DiagnosticCode` with `UsageError` -> "USAGE_ERROR" and `pub const ALL: &[DiagnosticCode]` (later rows add codes to both). `Severity` error/warning (lowercase). `Diagnostic { code, severity, message, element_id: Option<String>, location: Option<Location { function: String, block: String }>, graph_version: Option<u64>, json_pointer: Option<String> }` (system spec 5.2, A-10), with a `Diagnostic::usage(message)` constructor that sets all four optional fields to None.
- versions.rs: `CLI_VERSION = env!("CARGO_PKG_VERSION")` (the workspace version 0.1.0); `GRAPH_SCHEMA_VERSION`, `SEMANTICS_VERSION`, `ABI_VERSION`, each "0.1" (A-02); `VersionInfo { cli_version, graph_schema_version, semantics_version, abi_version }` (camelCase) with `VersionInfo::current()`.
- events.rs: `COMMAND_STARTED = "command_started"`, `COMMAND_FINISHED = "command_finished"`.
- Unit tests next to the code: the constructors and the version constants. model has no serde_json, so the JSON form is tested in crates/cli/tests (below).

docs/diagnostics.md: a table with USAGE_ERROR: meaning, status ERROR, exit 2.

Test crates/cli/tests/diagnostics_doc.rs (cli has model and serde_json):
- For every code in `DiagnosticCode::ALL`, its serde_json name appears in docs/diagnostics.md (AC-10 doc part).
- The JSON form of each Status value, of Severity, of a usage Diagnostic (all four optional fields null), of `VersionInfo::current()` (equals the AC-11 result object), and of an `Envelope::<()>` with `result: None` (all six keys present, `result` null).

Do not change any Cargo.toml.

- Acceptance: AC-10, AC-11
- Files: `crates/model/src/lib.rs`, `crates/model/src/output.rs`, `crates/model/src/status.rs`, `crates/model/src/diagnostic.rs`, `crates/model/src/versions.rs`, `crates/model/src/events.rs`, `docs/diagnostics.md`, `crates/cli/tests/diagnostics_doc.rs`
- After: T6

### T9: CLI output schemas and the shared schema helpers

Slice 2b: the contract files. They do not need T8's types.

- schemas/cli-output-0.1.schema.json (draft 2020-12): required all six fields, `additionalProperties: false`; `schemaVersion` const "0.1"; `command` string or null; `status` enum of the 5 command statuses only (PASS, FAIL, UNKNOWN, NOT_RUN, ERROR), so NOT_APPLICABLE is rejected; diagnostics: every field required, `additionalProperties: false`, `code` pattern `^[A-Z][A-Z0-9_]*$`, `severity` error|warning, `elementId`/`jsonPointer` string or null, `graphVersion` integer >= 0 or null, `location` null or {function, block} strings; artifacts: {kind, path, sha256} with sha256 `^[0-9a-f]{64}$`, `additionalProperties: false`; `result`: any.
- schemas/cli/version-0.1.schema.json: `cliVersion`, `graphSchemaVersion`, `semanticsVersion`, `abiVersion` strings, all required, `additionalProperties: false`.
- crates/cli/tests/common/mod.rs, starting with `#![allow(dead_code)]` (each test file compiles it, and unused helpers would fail clippy -D warnings): `workspace_root()`, `envelope_schema()` and `version_result_schema()`, which load the files from the root and compile them with jsonschema (draft 2020-12). No other file loads the schemas; T10 extends this file.
- crates/cli/tests/schema.rs (AC-09): every row of the AC-09 Examples table, as literal JSON, accepted or rejected as the table says.

Do not change any Cargo.toml.

- Acceptance: AC-09
- Files: `schemas/cli-output-0.1.schema.json`, `schemas/cli/version-0.1.schema.json`, `crates/cli/tests/common/mod.rs`, `crates/cli/tests/schema.rs`
- After: T6

## Wave 5

### T10: alg --version: envelope writer and exit mapping

The first working path of `alg`. crates/cli/src:

- args.rs: a clap `Command` named `alg` with `disable_help_flag(true)` and `disable_version_flag(true)`; flags `-V/--version` (SetTrue), `-v` (Count), `-q` (SetTrue, `conflicts_with = "v"`), `-h/--help` (SetTrue; T13 gives it behaviour). No subcommands. `pub fn parse(argv) -> Result<Parsed, UsageError>` with `Parsed { version: bool, help: bool, verbose: u8, quiet: bool }` and `UsageError { message: String }`, using `try_get_matches_from`; every clap error becomes a UsageError with clap's error text (T11 refines the messages). Keep this interface: T11 changes only the message, T12 reads verbose/quiet.
- exit.rs: `enum Outcome { Pass, Fail, Unknown, NotRun, Error(ErrorKind) }`, `ErrorKind { Usage, InputRejected, Tool, Interrupted }`; `fn exit_code(&Outcome) -> u8` (0, 1, 1, 1, 2, 3, 4, 130) and `fn status(&Outcome) -> model::Status`. One unit test per row of the AC-13 Examples (8 tests). Mark the not-yet-used variants `#[allow(dead_code)]` with a comment that later rows use them, so clippy passes.
- error.rs: a thiserror enum for cli errors (the stdout write error).
- output.rs: the ONLY code that writes stdout. `write_envelope<T: Serialize>(&Envelope<T>) -> Result<(), CliError>`: serialise to a Vec with serde_json, push `\n`, one `write_all` to `std::io::stdout().lock()`, then flush. Unit-test the inner `write_to(&mut impl Write)` with a Vec and with a writer that fails.
- main.rs: returns `std::process::ExitCode`. `--version` -> `Envelope { command: Some("version"), status PASS, result: VersionInfo::current() }`, exit 0. Not --version (and not yet help): a usage error -> command null, status ERROR, one `Diagnostic::usage(message)`, artifacts [], result null, exit 2. `--version --bogus` is a usage error. When the write fails: exit 4, with no panic, `unwrap`, `expect` or `println!` anywhere in cli/src (A-14, THR-04). T12 adds the error log line.

Tests:
- Extend crates/cli/tests/common/mod.rs (from T9): `run_alg(args: &[&str]) -> std::process::Output` with `env!("CARGO_BIN_EXE_alg")`, and `assert_one_object(stdout: &[u8]) -> serde_json::Value`, which checks exactly one JSON object, then exactly one `\n`, then nothing, and validates it against the envelope schema. It is THE shared AC-08 helper: later tests call it and never write a second one.
- crates/cli/tests/cli_version.rs:
  - AC-11: `--version` and `-V`: exit 0, the exact object of AC-11, `result` equals the model constants and validates against the version schema; `--version --bogus` exits 2.
  - AC-08: the `alg --version` row through `assert_one_object`.
  - AC-14: `std::io::pipe()`, drop the reader, pass the writer as the child's stdout: exit 4 and stderr has no `panicked at`. A second case writes stdout to a file in a fresh dir under std::env::temp_dir() (never the repository): exit 0, one object.

Do not change any Cargo.toml.

- Acceptance: AC-08, AC-11, AC-13, AC-14, THR-04
- Files: `crates/cli/src/main.rs`, `crates/cli/src/args.rs`, `crates/cli/src/exit.rs`, `crates/cli/src/output.rs`, `crates/cli/src/error.rs`, `crates/cli/tests/common/mod.rs`, `crates/cli/tests/cli_version.rs`
- After: T8, T9

## Wave 6

### T11: Usage errors name the wrong argument

In crates/cli/src/args.rs only (keep the `parse` interface of T10), make the UsageError message match AC-10:
- No arguments: "a subcommand is required".
- An unknown subcommand (`validate`, `validate x.json`): the message names it. clap reports it as an unexpected argument; name the token.
- An unknown flag (`--bogus`): the message names it.
- `-v` with `-q`: the message says they cannot be used together and names `-q` or `-v`.
Take the wrong token from clap's error context (`ContextKind::InvalidArg`) where it exists, and fall back to clap's rendered text without ANSI. Unit-test the message function next to it.

Test crates/cli/tests/cli_usage.rs, through `run_alg` and `assert_one_object` from tests/common/mod.rs (no new helpers):
- AC-10: every row of the Examples: exit 2, `command` null, `status` ERROR, exactly one diagnostic `USAGE_ERROR` with severity `error`, the message contains the expected text, `elementId`, `location`, `graphVersion`, `jsonPointer` all null, `artifacts` [], `result` null.
- AC-08: the rows `alg`, `alg validate x.json`, `alg --bogus`.

- Acceptance: AC-08, AC-10
- Files: `crates/cli/src/args.rs`, `crates/cli/tests/cli_usage.rs`
- After: T10

### T12: alg logs on stderr with -v and -q

crates/cli/src/logging.rs: install the tracing-subscriber fmt text format, writer stderr only, one line per event with key=value fields; ANSI only when stderr is a terminal (`std::io::IsTerminal`). Levels (A-09): `-q` error, none info, `-v` debug, `-vv` or more trace. Only the binary installs a subscriber. When parse returns a UsageError the flags are unknown: use info.

main.rs (read verbose/quiet from T10's `Parsed`; do not change args.rs):
- At debug, emit `model::events::COMMAND_STARTED` as the event name with field `command`.
- At info, emit `COMMAND_FINISHED` with fields `status`, `exit_code`, `duration_ms` (an Instant taken at the start of main), for every call, usage errors included.
- A failed stdout write logs one error-level line on stderr before exit 4 (A-14).

Test crates/cli/tests/cli_logs.rs, through `run_alg` and `assert_one_object` (no new helpers):
- AC-12, every row: `-vv --version` (stdout one object; stderr has command_started with command and command_finished with status=PASS exit_code=0 duration_ms=<n>); `--version` (command_finished at info); `-q --version` (stderr empty); `-vv --bogus` (exit 2; command_finished with status=ERROR exit_code=2).
- AC-08: the `alg -vv --version` row (logs only on stderr).
- AC-14 still holds: rerun the closed-pipe case and assert stderr has the error line and no `panicked at`.

- Acceptance: AC-08, AC-12, THR-04
- Files: `crates/cli/src/logging.rs`, `crates/cli/src/main.rs`, `crates/cli/tests/cli_logs.rs`
- After: T10

## Wave 7

### T13: The help call prints usage text

AC-15 (the deviation: help is the only output without a JSON object).
- args.rs: help is checked only after a successful parse, so -h with an invalid argument (`--bogus`, `validate`, -v with -q) stays a usage error. Add `pub fn usage_text() -> String`: clap's rendered help of the `alg` command (it names alg, -v, -q, --version), without ANSI.
- output.rs: add `write_text(&str)` beside the JSON writer, with the same single locked write and Result, so stdout still has one writer.
- main.rs: when `Parsed.help` is true (with any of -v, -vv, -q, --version), write the usage text and exit 0, no JSON; help wins over --version. A write failure exits 4 as for JSON. Logging stays as T12 made it (command_finished with status PASS, exit_code 0 is fine; the AC does not check stderr here).

Test crates/cli/tests/cli_help.rs, through the shared helpers (no new ones):
- AC-15, every row of the Examples: `-h`, `--help`, `-v -h`, `-vv --help`, `-q -h`, `--version -h`: exit 0, stdout contains `alg`, `-v`, `-q`, `--version` and does not parse as JSON. `-h --bogus`, `-h validate`, `-h -v -q`: exit 2, `assert_one_object`, USAGE_ERROR.
- AC-08: the `alg -h --bogus` row.

- Acceptance: AC-08, AC-15, THR-04
- Files: `crates/cli/src/args.rs`, `crates/cli/src/main.rs`, `crates/cli/src/output.rs`, `crates/cli/tests/cli_help.rs`
- After: T11, T12

## Wave 8

### T14: One set of shared test helpers in tests/common/mod.rs

Fix task after the work item review. No product code changes. Keep every existing test and assertion; only where the helpers live changes (and the one empty AC-02 test gets a real body, F-2).

(1) F-11, in crates/cli/tests/common/mod.rs (it already has `#![allow(dead_code)]`, `workspace_root()`, the schema loaders, `run_alg`, `assert_one_object`):
- `workspace_root()` stays the one way to find the repository root (canonicalised).
- Move `is_exact_version(&str) -> bool` here (the body of repo_files.rs:20; devcontainer.rs:41 is the same rule). Keep the unit tests that call it in repo_files.rs (`1.100.1` passes; `stable`, `1.NN`, `nightly-2026-12-01`, `1.100`, `1.2.3.4` fail) and devcontainer.rs (`26.15.1` and its failing rows), now calling `common::is_exact_version`.
- Add one cargo-metadata loader, e.g. `workspace_packages() -> Vec<serde_json::Value>`: runs `env!("CARGO") metadata --format-version 1 --no-deps --locked --manifest-path <workspace_root()>/Cargo.toml`, asserts success (stderr in the message), parses with serde_json and returns the packages whose id is in `workspace_members`. If a caller needs the raw member count, return the parsed metadata too or a small struct; one function runs cargo metadata.
- Use them from repo_files.rs (delete `root()`, local `is_exact_version`, the inline metadata call in `ac01_workspace_members_are_the_eleven_crates`), devcontainer.rs (delete `root()` and `is_exact_version`), layering.rs (delete `root()` and the cargo call inside `workspace_edges`; the source-check walk uses `common::workspace_root()`), supply_chain.rs (the inline `concat!(env!("CARGO_MANIFEST_DIR"), "/../../deny.toml")` becomes `common::workspace_root().join("deny.toml")`) and diagnostics_doc.rs (same for docs/diagnostics.md). Each of these files gets `mod common;`. Afterwards no test file but common/mod.rs contains `CARGO_MANIFEST_DIR`, a `fn root`, `fn is_exact_version` or a `metadata` cargo call.

(2) F-2, in layering.rs: split the member filter out of `workspace_edges` into a pure function, e.g. `internal_edges(packages: &[serde_json::Value]) -> (Vec<String>, Vec<(String, String, String)>)` (member names, and the (from, to, kind) edges whose `to` is a member; a missing `kind` is `normal`). The real test feeds it `common::workspace_packages()`. Replace the body of `ac02_external_crates_are_not_edges` with a real test: a made-up package list in serde_json (`verify` with dependencies `serde` (external, normal) and `model`; `model` with none) gives the edges [(verify, model, normal)] only, and `check` on them is empty (Examples row 'verify -> serde (outside the workspace) passes'). Add one more case: a dev-dependency between two made-up members is kept with kind `dev`.

The checks stay green: fmt, clippy `-D warnings` (common/mod.rs is compiled into every test file), `cargo test`.

- Acceptance: AC-01, AC-02, AC-04, AC-06, AC-07
- Files: `crates/cli/tests/common/mod.rs`, `crates/cli/tests/repo_files.rs`, `crates/cli/tests/devcontainer.rs`, `crates/cli/tests/layering.rs`, `crates/cli/tests/supply_chain.rs`, `crates/cli/tests/diagnostics_doc.rs`
- After: T13

### T15: Usage errors log command_started at the level of their flags

Fix task after the work item review (spec gap): CLI-OUT-05 says each call logs `command_started` (field `command`) and `command_finished`. Today only the help and version branches of main.rs log `command_started`, and a usage error has no log level from its flags: `logging::level(None)` is info, so `alg -vv --bogus` cannot show a debug event.

- crates/cli/src/args.rs: `UsageError` also carries the verbosity flags seen in argv, `verbose: u8` and `quiet: bool`, so the subscriber follows `-v`, `-vv`, `-q` even when parsing fails. Get them from a best-effort scan of the arguments clap rejected (count of `v` in short-flag clusters such as `-v`, `-vv`, `-vq`; `-q` present), stopping at `--`. Keep `parse`'s signature and the messages T11 set. Unit-test the scan: `-vv --bogus` -> 2/false, `-q --bogus` -> 0/true, `--bogus` -> 0/false, `-- -vv` -> 0/false.
- crates/cli/src/logging.rs: `level` takes the flags (verbose, quiet) rather than `Option<&Parsed>`, so `Parsed` and `UsageError` use the same rule (-q error, none info, -v debug, -vv trace, A-09). Keep its unit test rows.
- crates/cli/src/main.rs: log `command_started` in ONE place, after the subscriber is installed and before the command runs, with the envelope's command name (`help`, `version`, or none for a usage error, A-10; write the none case with `?` so the line reads `command=None`), at debug level as now (the default level must still show no `command_started`, AC-12 row `alg --version`). Delete the two per-branch calls.
- crates/cli/tests/cli_logs.rs: extend `ac12_usage_error_finished_is_error_2` (`-vv --bogus`): stderr also holds `command_started`, before `command_finished`. Add `-q --bogus`: exit 2, one object, stderr has no `command_started`. Keep every existing assertion.
Only `cli::output` writes stdout; logs stay on stderr.

- Acceptance: AC-12, AC-08, THR-04
- Files: `crates/cli/src/args.rs`, `crates/cli/src/logging.rs`, `crates/cli/src/main.rs`, `crates/cli/tests/cli_logs.rs`
- After: T13

## Wave 9

### T16: Layering message names the crate that uses cli

Fix task after the work item review (spec gap): AC-02 says the layering test fails 'naming the crate and the dependency', but `check` in crates/cli/tests/layering.rs says only "no crate may use `cli`" for an edge such as verify -> cli.
- Change that message to "no crate may use `cli`, found in `<from>`" (it keeps the Examples text "no crate may use `cli`" as its start). The `app` -> `cli` message already names `app` and stays.
- Extend the unit test of the `verify -> cli` row to assert the whole message names `verify` (e.g. contains "found in `verify`"); add a `testgen -> cli` dev-dependency case that names `testgen`.
Change nothing else in the file.

- Acceptance: AC-02
- Files: `crates/cli/tests/layering.rs`
- After: T14

## Wave 10

### T17: Lockfile test asks git that Cargo.lock is tracked

Fix after QA (S-09, finding medium on AC-04; spec A-18). Plain `cargo test` writes a missing Cargo.lock before any test runs, so `root.join("Cargo.lock").is_file()` in crates/cli/tests/repo_files.rs can never fail.
- Add a test `ac04_lockfile_is_tracked_by_git` in repo_files.rs: run `git ls-files --error-unmatch Cargo.lock` with `current_dir(common::workspace_root())` (std::process::Command, no new crate). Assert that the command could be spawned (when `git` is missing the test fails with a message saying git is needed, never returns early or is ignored), and that it exits 0; on failure print git's stderr (outside a work tree git says `not a git repository`, and that also fails). No `#[ignore]`, no env-var skip.
- Keep `ac01_ac04_workspace_builds_locked_and_lockfile_unchanged` and its byte comparison as they are (the AC-04 row 'cargo build --locked would change Cargo.lock').
- In `ac04_toolchain_is_pinned_with_components`, leave the `is_file()` line (harmless) or replace it by the git check; do not drop the channel or components assertions.
- Check by hand once, and report it: `git rm --cached Cargo.lock` in a scratch clone under /tmp (never in /workspace, never a git command that changes /workspace) makes `cargo test -p cli --test repo_files` fail. Do not change .gitignore or Cargo.lock.

- Acceptance: AC-04, THR-02
- Files: `crates/cli/tests/repo_files.rs`
- After: T16

### T18: deny.toml test wants multiple-versions exactly warn

Fix after QA (S-11, finding medium on AC-06). The spec now says `[bans] multiple-versions` is exactly `"warn"`: `"allow"`, `"deny"` and a missing key each fail. `check_bans` in crates/cli/tests/supply_chain.rs:102 accepts `deny`; the plan's T3 told it to, which was wrong.
- `check_bans`: Ok only for `Some("warn")`; the message says it must be exactly warn and shows what it found.
- `ac06_multiple_versions_allow_fails`: keep the `allow` assertion; the `deny` case now asserts `is_err()` (the behaviour the spec replaces, AC-06). Add a case with the key removed from the good table: `is_err()`.
- deny.toml already has `multiple-versions = "warn"`: do not change it. `ac06_repo_deny_toml_passes_every_check` stays green.

- Acceptance: AC-06, THR-01
- Files: `crates/cli/tests/supply_chain.rs`
- After: T16

### T19: Dev Container builds cargo-deny with the pinned Rust toolchain

Fix after QA (AC-07 and THR-03 failed, finding high). .devcontainer/Dockerfile runs `rustup toolchain install stable`, `cargo +stable install --locked cargo-deny@${CARGO_DENY_VERSION}` and `rustup toolchain uninstall stable`: an unpinned compiler builds a tool of the image.

Dockerfile:
- Keep rustup with `--default-toolchain none --profile minimal`. Delete the three `stable` commands.
- Build cargo-deny with the pin from rust-toolchain.toml: set the build context to the repository root in .devcontainer/devcontainer.json (`build.context: ".."`, `dockerfile` stays `Dockerfile`, which the devcontainer CLI resolves next to devcontainer.json), `COPY --chown=vscode rust-toolchain.toml /tmp/alg-toolchain/rust-toolchain.toml`, then `cd /tmp/alg-toolchain && cargo install --locked cargo-deny@${CARGO_DENY_VERSION}` (rustup installs the pinned channel from the file and uses it). Do not write the version number a second time in the Dockerfile. Keep every other pin (digest, NODE/PNPM/CARGO_DENY ARGs, LLVM 23, WebKitGTK) as it is.
- No `rustup default` and no `cargo +<name>` remain, unless with the exact pin.

Test crates/cli/tests/devcontainer.rs (file reads only), next to the existing checks; keep every existing test:
- A pure function `toolchain_refs(lines) -> Vec<String>` over `commands(...)`: the toolchain names in `rustup toolchain install <x>`, `rustup install <x>`, `rustup default <x>`, `rustup toolchain uninstall <x>`, `cargo +<x> ...` and `--default-toolchain <x>` (`none` is not a toolchain). A pure check `bad_toolchain_refs(lines, pin)`: every name that is not exactly the pin (so `stable`, `beta`, `nightly`, `nightly-YYYY-MM-DD`, another `X.Y.Z`).
- Unit-test it on the AC-07 Examples rows: `rustup toolchain install stable --profile minimal`, `cargo +stable install --locked cargo-deny@0.22.3`, `rustup default stable`, `rustup default nightly`, `cargo +1.99.0 install ...` with pin `1.100.1` each fail; `cargo +1.100.1 install ...`, `rustup default 1.100.1` and `--default-toolchain none` pass.
- Real-file test: the pin is read from <root>/rust-toolchain.toml (`[toolchain] channel`, via `common::workspace_root()`); the Dockerfile has no bad toolchain ref; and the cargo-deny install uses the pin: either it is `cargo +<pin>`, or the Dockerfile COPYs `rust-toolchain.toml` into a folder and the install command runs in that folder (a `cd <folder>` in the same RUN, or a WORKDIR to it). devcontainer.json's `build.context` makes that COPY possible (assert it is `..` when the Dockerfile COPYs from the root).
- Run the mutation by hand once and report it: the old three `stable` lines put back -> the new test fails.

AC-05 (the manual Dev Container gate run) must be repeated on the new image; say in the output that it is still open.

- Acceptance: AC-07, THR-03, AC-05
- Files: `.devcontainer/Dockerfile`, `.devcontainer/devcontainer.json`, `crates/cli/tests/devcontainer.rs`
- After: T16

### T20: Source check skips literals for comments and catches std groups and std::*

Fix after QA (low findings on AC-03; spec A-15, A-17). In crates/cli/tests/layering.rs only; keep the layering part and every existing test row.

(1) `strip_comments` scans once and knows literals, so `//` or `/*` inside a literal does not start a comment. Literals are kept in the output (strings are still searched, A-15), newlines kept for line numbers:
- `"..."` with `\` escapes (an escaped `\"` does not end it); raw strings `r"..."`, `r#"..."#` with any number of `#` (also `br`/`b` prefixes if simple); byte strings follow the same rules.
- Char literals `'x'`, `'\''`, `'\\'`, `'"'` versus lifetimes `'a` / `'static`: a `'` followed by one char (or an escape) and a closing `'` is a char literal; otherwise it is a lifetime and nothing is skipped. A `'"'` must not open a string.
- Nested `/* */` stays as now.

(2) `find_forbidden` reports, with `<path>:<line>: <what>`, on the comment-free text:
- the text `std::fs`, `std::process`, `std::net` (as now);
- a `std::{...}` group, nested groups included, that names `fs`, `process` or `net` as a path segment directly inside a `std::` group (e.g. `std::{fs, process}`, `std::{collections::{HashMap}, net::TcpStream}`, `std::{fs::read}`), but not `collections::fs_like` or `fmt`; the finding names each segment found (`std::fs`, `std::process`) at the line of the segment (a group may span lines);
- `std::*` (finding text `std::*`).
Write the group parser as a small pure function over the stripped text (match braces, split at top-level commas, the first segment of each item); no new crate.

(3) Unit-test every row of the AC-03 Examples table in the spec, the new ones included: `"http://x"` followed by `std::fs::metadata` on the same line fails; `pub const U: &str = "http://x";` passes; `use std::{fs, process};` fails naming fs and process; `use std::{collections::{HashMap}, net::TcpStream};` fails naming net; `use std::{collections::HashMap, fmt};` passes; `use std::*;` fails; `let c = '"'; std::fs::read("a");` fails. Also a raw string `r#"//"#` followed by `std::net` fails, a lifetime `fn f<'a>(x: &'a str) {} // std::fs` passes, and a multi-line group reports the right line.

The real-workspace test `ac03_core_sources_have_no_fs_process_net` must stay green.

- Acceptance: AC-03
- Files: `crates/cli/tests/layering.rs`
- After: T16

### T21: The shared one-object helper rejects whitespace around the object

Fix after QA (low finding on AC-08). `assert_one_object` in crates/cli/tests/common/mod.rs lets serde skip leading whitespace, so `" {...}\n"` and `"\n{...}\n"` pass; AC-08 says the first byte is `{` and the last two are `}` and `\n`.
- In `assert_one_object`, before parsing: assert `stdout.first() == Some(&b'{')` and that stdout ends with `b"}\n"` (messages say which rule broke). Keep the existing rules (exactly one value, then exactly one `\n`, an object, valid against the envelope schema). Keep its name and signature: every CLI test calls it.
- New test file crates/cli/tests/one_object.rs (`mod common;`), unit tests of the helper on literal byte strings, one per AC-08 Examples row of the helper: a valid envelope with `\n` passes; a leading space, a leading newline, no newline, `\r\n`, `\n\n`, two objects, a log line before the object each panic (`#[should_panic]` or `std::panic::catch_unwind` per case). Use one valid envelope literal from the AC-09 Examples.
- Every existing CLI test must stay green with the stricter helper (the binary already prints `{` first).

- Acceptance: AC-08, THR-04
- Files: `crates/cli/tests/common/mod.rs`, `crates/cli/tests/one_object.rs`
- After: T16

### T22: A repeated help, version or quiet flag counts once

Fix after QA (low finding on AC-10/AC-11/AC-15; spec A-20, A-19). clap rejects `alg -V --version` ("the argument '--version' cannot be used together with '--version'") and makes `alg -h -h` a usage error.

crates/cli/src/args.rs (keep `parse`, `Parsed`, `UsageError`, `usage_text`, the messages and the flag scan as they are):
- Let `-V`/`--version`, `-h`/`--help` and `-q` be given more than once and count once (for example `Command::args_override_self(true)`, or `ArgAction::Count` read as `> 0`). `-v` stays a count (`-v -v` is `-vv`). `-v` with `-q` stays a usage error, also when either is repeated.
- Unit tests next to the code: `-V --version`, `--version --version`, `-h -h`, `-h --help`, `-q -q --version` parse to the same `Parsed` as the single flag; `-v -v --version` gives verbose 2; `-q -q -v` is still an error.

Integration tests, through `run_alg` and `assert_one_object` from tests/common/mod.rs (no new helpers):
- crates/cli/tests/cli_version.rs: AC-11 rows `alg -V --version` and `alg --version --version`: exit 0 and the same object as `alg --version`. AC-14 row of A-19: run `sh -c 'exec "$0" --version >&-' <CARGO_BIN_EXE_alg>` with stderr piped: exit 0 and no `panicked at` in stderr (Linux host; the factory and Dev Container are Linux).
- crates/cli/tests/cli_help.rs: add `["-h", "-h"]` and `["-h", "--help"]` to the HELP rows; add the AC-15 rows `--help validate` and `-v -q --help` to the BAD rows if they are not there. Keep every existing row.

Only `cli::output` writes stdout; no `unwrap`, `expect` or `println!` in cli/src.

- Acceptance: AC-10, AC-11, AC-15, AC-14, AC-08
- Files: `crates/cli/src/args.rs`, `crates/cli/tests/cli_version.rs`, `crates/cli/tests/cli_help.rs`
- After: T16

## Wave 11

### T23: The docs show the locked gate commands and a test checks them

Spec revision after the spec gate (D-74, AC-17, AC-18, A-21). T1 to T22 are merged and stay.
1. README.md: in the `sh` block under "Run the tests", change `cargo clippy --all-targets -- -D warnings` to `cargo clippy --all-targets --locked -- -D warnings`, `cargo test` to `cargo test --locked`, and `cargo test -p cli --release --test e2e` to `cargo test -p cli --release --locked --test e2e` (keep its comment). Under "Build and try the CLI", `cargo build` becomes `cargo build --locked`. Leave every `cargo run` line as it is (AC-16 needs `cargo run -p cli -- --version` verbatim; A-21). The pnpm lines stay.
2. architecture.md, "Local development" numbered list: item 1 `cargo build --locked`, item 3 `cargo clippy --all-targets --locked -- -D warnings`, item 4 `cargo test --locked`; items 2 and 5 stay. Prose outside the list is not a checked place (A-21); do not change it.
3. crates/cli/tests/repo_files.rs: a docs test (AC-18). Pure functions, unit-tested on every row of the spec's AC-18 Examples table with made-up text, then run on the real files: (a) `readme_sh_blocks(text)` returns the lines (with 1-based line numbers) of every ```sh fenced block, and `readme_run_tests_block(text)` the lines of the first `sh` block after the heading `## Run the tests`; (b) `numbered_list_after(text, "**Local development.**")` returns the items (with line numbers) of the first numbered list after that marker, each item's text with one surrounding pair of backticks removed; (c) `gate_order_ok(lines)` checks that `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` and `cargo deny check` each appear as a whole line or item (trailing whitespace and a `#` comment ignored), in this order; (d) `unlocked_cargo(lines)` returns every line whose command starts with `cargo build`, `cargo clippy` or `cargo test` and has no `--locked` argument (`cargo run` lines are not checked). The test fails with `<file>:<line>: <command> without --locked` or with the missing or misordered gate named. Read the files from `workspace_root()` in `tests/common/mod.rs` (reuse it; add no second root helper). Update the file's `//!` header to name AC-18.
4. AC-17 is the gate commands themselves: the project checks already run `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`, and no test calls cargo gates (spec Deviations). Before finishing, prove it once in a scratch clone under /tmp (never in /workspace): add `itoa = "1"` to `[dependencies]` of `crates/model/Cargo.toml` there, run both locked gates, and record in the task report that each exits non-zero with the `--locked` lock-file message and that `git diff --exit-code -- Cargo.lock` exits 0; also that both pass on the unchanged clone. Do not commit the scratch change.
AC-05's manual gate run now uses these locked commands; the README block is what the person copies.

- Acceptance: AC-18, AC-17, AC-05, THR-02
- Files: `README.md`, `architecture.md`, `crates/cli/tests/repo_files.rs`
- After: T22, T17, T7

## Wave 12

### T24: Tests pin the new AC-07 and AC-18 example rows

Test-only. The second spec revision (QA findings on AC-04, AC-07, AC-18 and THR-03, all cause spec) narrowed the criteria to what the merged code already does; it added Examples rows that no test names yet. Add them to the existing example tests, reusing the existing pure functions (no new helper, no change to any check):
- crates/cli/tests/repo_files.rs, `ac18_gate_order_examples`: assert the exact messages of `gate_order_ok`: the swapped block gives `Err("gate out of order: cargo test --locked")`; a block of `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` without `cargo deny check` gives `Err("gate missing: cargo deny check")`; the block with the unlocked clippy gives `Err("gate missing: cargo clippy --all-targets --locked -- -D warnings")`. These messages carry no line number (AC-18: file and gate only; `ac18_docs_show_the_locked_gate_commands` prefixes the file). Keep the `ac18_unlocked_cargo_examples` line-number check as it is.
- crates/cli/tests/devcontainer.rs, `ac07_toolchain_ref_examples_pass`: add `rustup install 1.100.1` and the full rustup installer line `curl -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal` (exempt, THR-03 deviation). `ac07_toolchain_ref_examples_fail` already holds every fail row of the new table; leave it. Do not add tests that the forms outside the check (`RUSTUP_TOOLCHAIN`, `rustup run`, `rustup override set`) pass: the spec puts them out of scope, it does not ask to lock in that they are missed.
Do not change `Cargo.lock`, the Dockerfile, README.md or architecture.md. Run `cargo test --locked -p cli --test repo_files --test devcontainer` and the four project checks.

- Acceptance: AC-18, AC-07, THR-03
- Files: `crates/cli/tests/repo_files.rs`, `crates/cli/tests/devcontainer.rs`
- After: T23, T19
