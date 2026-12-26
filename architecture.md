# Architecture

This document is for a developer or an agent who joins the project with only this repository. It explains how the
code is laid out, which part may use which, how a command moves through the parts, and the conventions every change
follows. The requirements are in `Algorithm_Language_Project_Specification.md`. The file formats (graph, behaviour
contract, test set, manifest), the statuses, the mandatory checks and the project's terms are explained in `README.md`.
The limits, exit codes and statuses are repeated below where a rule needs them. The reasons below are the reasons for
the choices that were made.

Two names are used throughout. **The client** is the organisation that ordered the project and owns the Software
Factory, its existing system for managing software development (a separate system, not built here). **The owner** is
the team `patka`, which owns this repository.

## Overview

The toolchain lets a user, or an AI agent working from a prompt, design an algorithm as a versioned, typed JSON graph,
see and edit it as a block diagram, and compile it to optimized native code for macOS ARM64, Linux ARM64 and Windows
x86_64, and to wasm32. From a behaviour contract and the graph's structure it generates reproducible checks. It runs
the compiled artifact in a limited child process and compares the results with the contract, a reference interpreter
and the other optimization mode. It then writes an evidence package with hashes, versions and an overall PASS or FAIL.
There are two ways in: a CLI that prints one JSON object per command (for users and for the client's Software Factory
pipelines), and a desktop IDE (Tauri) whose native side links the same Rust core.

```mermaid
flowchart LR
    user([User])
    factory([Software Factory pipeline])
    llm[(LLM provider<br/>HTTPS)]
    tools[(System linker / LLVM<br/>link.exe + Windows SDK on Windows)]
    fs[(Files in the caller's folder<br/>graph, contract, test set,<br/>artifacts, manifest)]

    subgraph IDE["Desktop IDE (Tauri)"]
        ui["Webview: TypeScript UI<br/>custom SVG editor"]
        wcore["Wasm core<br/>(wasm crate: validate, render)"]
        appside["Native side<br/>(app crate)"]
        ui --> wcore
        ui -- "Tauri commands" --> appside
    end

    cli["CLI<br/>(cli crate)"]
    core["Core crates<br/>model, validate, render, interp, codegen,<br/>contract, testgen, verify, evidence, agent"]
    children["Child processes with time and memory limits, no network:<br/>codegen worker, interpreter worker,<br/>generated artifacts, wasmtime worker"]

    user --> ui
    user --> cli
    factory -- "argv, reads stdout JSON + exit code" --> cli
    cli --> core
    appside --> core
    core -- "agent crate only" --> llm
    core --> children
    children --> tools
    core --> fs
    appside -- "open project folder only" --> fs
```

## Code structure

The Rust code is one Cargo workspace. Each part of the system is its own crate under `crates/`, so the layer rules
can be checked from `cargo metadata` and parallel work stays inside one crate. The TypeScript IDE is its own top-level
project in `ide/`.

| Folder | What is in it |
|---|---|
| `Cargo.toml`, `Cargo.lock` | Workspace manifest and the committed lockfile |
| `rust-toolchain.toml` | The one pinned stable Rust version |
| `deny.toml` | cargo-deny rules for licences and advisories |
| `.devcontainer/` | The Linux ARM64 Dev Container: pinned Rust, LLVM, clang, Node.js and pnpm, plus WebKitGTK for the app's tests |
| `.dockerignore` | Allow-list for the Dev Container build context (the repository root): `*`, then `!rust-toolchain.toml`, the only file the Dockerfile copies. A test keeps it in step with the Dockerfile's `COPY` and `ADD` lines |
| `crates/model/` | Types of the graph, contract, test set, proposal, manifest, layout and CLI output; status and diagnostic code enums; element-ID paths; config types with their defaults; the input check (size, version, schema, counts); SHA-256 hashing; log event names. No file, process or network access, so it builds for wasm32 |
| `crates/validate/` | Validation rules of the graph (schema-level rules, types, identifiers, value availability, branch and call arguments, cyclic calls) and their diagnostics. Builds for wasm32 |
| `crates/render/` | Layout JSON and the SVG drawings (one per function and one call graph), driven by the layout. Builds for wasm32 |
| `crates/interp/` | The reference interpreter and its worker entry (it answers the case protocol on stdin and stdout) |
| `crates/codegen/` | The backend interface and the chosen backend (`src/backend/`), the export ABI (`src/abi/`), the generated host program (`src/host/`), linking per target (`src/link/linux`, `src/link/macos`, `src/link/windows`, the last one finds the user's `link.exe` and Windows SDK), a wasm32 emitter if the backend needs one, and the codegen worker entry |
| `crates/contract/` | Contract evaluator over arbitrary-precision integers and the contract-to-signature check |
| `crates/testgen/` | Seeded case generation (reference, boundary, random, coverage), coverage targets and uncovered targets with their bounds |
| `crates/verify/` | The runner (`src/runner/`: child processes, limits, timers, statuses; Linux and macOS in `unix`, Windows Job Objects in `windows`), the checks (`src/checks/`), aggregation, and the wasmtime worker entry. `examples/` holds the runner's helper programs (sleeper, allocator, crasher, bad output) |
| `crates/evidence/` | Manifest writer, the `evidence` re-hash and the reproduction command |
| `crates/agent/` | Proposals, `diff` and `accept`; the LLM adapter interface (`src/llm/`) with replay and record, and the one provider adapter |
| `crates/cli/` | The binary: one module per command in `src/commands/` (`validate`, `render`, `compile`, `run`, `generate-tests`, `verify`, `evidence`, `propose`, `diff`, `accept`, `measure`), the JSON output, exit codes, log setup and worker-mode dispatch. `tests/e2e/` holds the scripted end-to-end tests, and `tests/layering.rs` the layer test |
| `crates/wasm/` | wasm-bindgen exports of `validate` and `render` for the webview |
| `crates/app/` | The Tauri native side: `src/commands/` (one module per Tauri command), `src/project.rs` (the open project folder and path confinement), `src/jobs.rs` (long commands, job IDs, cancel), worker-mode dispatch; `tauri.conf.json` and `capabilities/` |
| `crates/site/` | The project-site generator: library `site::build` and binary `site` |
| `scripts/` | Developer scripts in POSIX `sh`: `doctor`, `setup`, `run`, `check`, and `lib.sh`, which they source for the system check, the version reads and the option parsing. They are not part of the CLI or of a release |
| `ide/` | The TypeScript IDE (strict mode, Vite with no framework plugin, pnpm). `package.json`, `pnpm-lock.yaml`, the Node.js version pin, ESLint, Prettier and `.dependency-cruiser.cjs` |
| `ide/scripts/` | The generator that writes TypeScript types from `schemas/` |
| `ide/src/generated/` | Generated TypeScript types, committed, never edited by hand |
| `ide/src/core/` | Loading and calling the Wasm core (validate, render) |
| `ide/src/commands/` | The only place that calls Tauri commands. The UI end-to-end tests replace this folder with a test double |
| `ide/src/state/` | The loaded graph and contract, proposed changes, undo and redo |
| `ide/src/editor/` | The custom SVG editor: drawing from the layout JSON, gestures, keyboard operation |
| `ide/src/panels/` | Side panel, agent panel (graph changes, contract changes, ambiguities) and evidence view |
| `ide/e2e/` | Playwright tests against the Vite-built UI, and the commands test double that calls the real CLI |
| `ide/smoke/` | The tauri-driver smoke test of the real Linux ARM64 app |
| `schemas/` | Versioned JSON Schemas: graph, contract, test set, proposal, agent reply, manifest, layout, the CLI output envelope, and one output schema per command in `schemas/cli/` |
| `examples/` | Reference graphs (`sum.graph.json`) and reference contracts (`examples/contracts/`) |
| `corpus/` | The reference corpus, one or more programs per category (arithmetic, branches, loops, function composition) with cases, and the hand-written C references with the same error semantics |
| `docs/` | `semantics-0.1.md`, `abi-0.1.md` (including the import allowlist per target), `diagnostics.md`, `assumptions.md`, `install-windows.md`, the backend spike report (`spike/`), IDE notes (`ide/`) and release checklists and acceptance records (`release/`) |

## Layer rules

Every crate depends only toward `model`. The interpreter and the compiler never depend on each other, so the
differential check compares two independent translations of the graph. The contract evaluator depends on neither, so
expected values never come from the implementation. Nothing depends on the two binaries.

| Layer | Folders | May use |
|---|---|---|
| Model | `crates/model/` | nothing in the workspace |
| Validation | `crates/validate/` | model |
| Rendering | `crates/render/` | model |
| Reference interpreter | `crates/interp/` | model |
| Contract | `crates/contract/` | model |
| Code generation | `crates/codegen/` | model, validate |
| Test generation | `crates/testgen/` | model, validate, contract |
| Verification | `crates/verify/` | model, validate, interp, contract, testgen |
| Evidence | `crates/evidence/` | model, verify |
| Agent | `crates/agent/` | model, validate, render, contract |
| CLI binary | `crates/cli/` | every crate above |
| Browser core | `crates/wasm/` | model, validate, render |
| Desktop app, native side | `crates/app/` | every core crate above; never `cli` |
| Site generator | `crates/site/` | nothing in the workspace |
| IDE generated types | `ide/src/generated/` | nothing |
| IDE core access | `ide/src/core/` | generated, the built Wasm module |
| IDE command access | `ide/src/commands/` | generated, `@tauri-apps/api` |
| IDE state | `ide/src/state/` | generated, core |
| IDE editor | `ide/src/editor/` | generated, core, state |
| IDE panels | `ide/src/panels/` | generated, core, state, commands |
| IDE entry | `ide/src/main.ts` | every IDE folder above |

Further rules enforced next to the table:
- `model`, `validate` and `render` use no `std::fs`, `std::process` or `std::net`, because they also run in the
  webview. A source check fails on any of them.
- `crates/app/` never starts the CLI binary. It calls the same functions as the CLI.
- Verification uses `validate` directly because the static-validation check is one of its mandatory checks.

Enforcement: the Rust rows are checked by `crates/cli/tests/layering.rs`, which reads `cargo metadata` and fails on a
dependency that the table does not allow. The IDE rows are checked by `ide/.dependency-cruiser.cjs`. The first IDE
work item (the one that creates the `ide/` project) writes that file from this table, and it runs with `pnpm lint`. A
new crate or IDE folder gets a row here first.

## Flows

### A CLI command: `verify`

```mermaid
sequenceDiagram
    participant C as Caller (user or pipeline)
    participant CLI as cli (verify command)
    participant M as model (input check)
    participant V as verify (checks, runner)
    participant W as Child: artifact / interpreter worker / wasmtime worker
    participant E as evidence
    C->>CLI: verify <artifact-dir> <test-set> --also <dir> --contract <c> --out <dir>
    CLI->>M: load config (flags + toolchain.toml), load each input
    M-->>CLI: size, version, schema and count checks, hashes
    CLI->>V: run mandatory checks
    V->>V: stale test set? (hashes against artifact and contract)
    loop per check, batches of cases (may run in parallel)
        V->>W: start from argv, empty temp dir, allowlisted env, limits
        V->>W: cases on stdin (case protocol)
        W-->>V: one answer line per case
        V->>V: per-case and per-child timers, map outcome to status
    end
    V->>V: sort results by check and case, aggregate
    V->>E: results, timings, logs
    E-->>CLI: manifest.json with hashes, versions, config, reproduction command
    CLI-->>C: one JSON object on stdout, logs on stderr, exit code
```

The other commands follow the same shape: load the config, pass every input through the input check, call the core
crate, print one JSON object and exit with the documented code. `compile` runs code generation and linking in a codegen
worker child under the codegen limits. Linking calls the local linker with an argument vector and records its version.
`propose` calls the agent crate. The agent either replays a recorded reply or calls the provider. The reply goes
through the input check and the validator, and the result is a proposal, a separate draft contract, a rendered diagram
and an ambiguity list.

### An edit in the IDE

1. A gesture in the SVG editor becomes a proposed change in `ide/src/state/`.
2. The Wasm `validate` checks the changed graph in the webview. A rejected change leaves the graph as it was and shows
   the diagnostic on the element with that ID.
3. An accepted change is applied with undo and redo.
4. Save calls the `save` Tauri command through `ide/src/commands/`. The native side checks the input against its
   schema, confines the path to the open project folder, validates again, increments `version`, writes the file and
   returns the SHA-256.

### A long job in the IDE: compile, verify

1. The UI calls `compile` or `verify`. The app starts the job on a background thread and returns a job ID at once.
2. The job calls the same core functions as the CLI. Children are started by the same runner with the same limits.
3. The result comes back in the CLI's output schema. The UI shows each check's status, the overall status and the
   counterexamples, and selecting a counterexample highlights its element.
4. `cancel`, or closing the window, kills the job's children and removes its temporary folders. A cancelled job is
   never `PASS`.

There is no background job outside the IDE: every CLI command runs in the foreground and exits.

## Cross-cutting

**Config.** Settings come from CLI flags and from an optional `toolchain.toml` in the project folder, with the tables
`[checks]`, `[limits]`, `[testgen]`, `[target]`, `[llm]` and `[measure]`. Flags win over the file, and the file wins
over the defaults. The config types and defaults live in `model::config` and parse from a string, so the same code runs
in the webview. Reading the file is the job of `cli` and `app`. The effective config, including every limit, is
written into the manifest, because the same graph, contract, seed and config must give the same results, and the
mandatory checks must be fixed before a run. The LLM API key is the only setting read from the environment or the OS
keychain, so it never sits in a project file. It is never logged or written anywhere.

**Logs.** Logs are structured `tracing` events on stderr, with `-v` and `-q` for verbosity. Stdout carries only the
one JSON result, because pipelines parse it. Only the two binaries install a log subscriber. Library crates only emit
events. Event names (`command_started`, `command_finished`, `input_rejected`, `check_finished`, `child_stopped`,
`llm_request`, `llm_retry`) are constants in `model::events`. The key, the prompt text and file contents are never
logged. Each check's own log is stored as a file in the evidence folder, with its hash in the manifest.

**Errors.** Each crate has its own typed error (`thiserror`). The binaries map errors to a stable diagnostic code and
to a command status: `PASS`, `FAIL`, `UNKNOWN`, `NOT_RUN` or `ERROR` (`NOT_APPLICABLE` exists for exhaustive checks
only). `ERROR` means the command refused or could not do its job, as opposed to a check that ran and found something.
It is given for an oversized or wrong-version input, a usage error, a missing tool, an unreachable LLM, and an
interruption. A schema violation in the content of an input is `FAIL`, like a validation diagnostic. The binaries then
map the status to an exit code:
- 0: `PASS`.
- 1: `FAIL`, `UNKNOWN` or `NOT_RUN`, which includes validation diagnostics.
- 2: usage error.
- 3: input rejected before processing: unsupported version, limit exceeded, stale test set, stale base, path outside
  the project. A test set is stale when the graph or contract hash it records differs from the one in use. A proposal
  records the hash of the graph it was made from, its base. The base is stale when the graph file has changed since,
  and `accept` then refuses, so it never overwrites newer work.
- 4: tool or environment error: linker not found, LLM not configured or unreachable, I/O.
- 130: interrupted.

A diagnostic carries its code, message, element ID, location, graph version and JSON pointer, so every problem points
at a part of the diagram. ArithmeticOverflow and DivisionByZero are results of the user's algorithm. They are values in
the interpreter, the artifacts and the reports, never tool errors.

**Outside calls.** The only network call is the LLM adapter in `crates/agent/src/llm/`. It uses a 60 s timeout, at
most 3 attempts with 1 s and then 2 s backoff on HTTP 429 and 5xx, no retry on other 4xx, and schema-constrained
output. LLM output is not reproducible, so every reply can be recorded, and all tests replay recorded replies. Which
provider is used is still open with the client. Until it is named, the adapter interface and replay are the only
implementation, and with no provider and no replay the command reports `LLM_NOT_CONFIGURED`. Local tools (the linker,
LLVM tools, clang for the C references) are started with argument vectors, never through a shell, and their versions go
into `artifact.json` and the manifest. On Windows the CLI links with the MSVC Build Tools (`link.exe`) and the Windows
SDK already installed on the user's machine. It finds them through the Visual Studio setup information, the same lookup
the `cc` crate's `windows_registry` uses. When they are missing it reports `LINKER_NOT_FOUND`, naming the missing part
and `docs/install-windows.md`, never a raw linker error. The CLI ships no Microsoft file. The Windows CLI binary links
the C runtime statically, so it needs no runtime DLL on the machine and the release carries none.

**State.** There is no database and no stored service state. All state is files in the caller's folders: graph,
contract, test set, artifacts and manifest. Each is identified by its SHA-256. A test set records the hashes of the
graph and contract it was made from. The manifest records the hash of every input and artifact. A changed hash makes
earlier evidence stale, so any change to the graph, contract or artifact needs a new verify run. Every file format
carries a `schemaVersion`. An unsupported version is rejected before any other processing, and there is no automatic
migration.

**Concurrency.** Each CLI command is one process. Check batches run in child processes and may run in parallel. Results
are sorted by check ID and case index before they are written, so stdout and the manifest are byte-identical between
runs. Timings sit in a separate `timings` object outside that comparison. In the app, long commands run off the UI
thread with a job ID and can be cancelled.

**Security.** Graphs, contracts, test sets, proposals and agent replies are untrusted, because they come from users,
pipelines and an LLM. Each passes the input check in this order: byte size before parsing, then schema version, then
schema, then counts, then validation. Everything that executes generated or untrusted work runs in a child process:
code generation, the interpreter, the artifacts and wasmtime. Each child gets a new empty temporary folder, an
allowlisted environment, a wall-clock timer in the parent (the OSes offer no wall-clock limit) and a memory limit. On
Linux the memory limit is `RLIMIT_AS` and a new user and network namespace blocks the network. On macOS, `RLIMIT_DATA`
or memory polling is used, whichever holds when measured, and there is no network by construction. On Windows a Job
Object sets the memory limit and kills the child when the job closes. Before a native artifact runs, its imported
symbols are checked against the allowlist in `docs/abi-0.1.md`, which has no socket or name-resolution function. A
wasm32 module has no imports. Nothing uses a shell. Secrets stay out of logs and manifests. cargo-deny runs with the
other checks. In the desktop app, the webview loads only bundled files and has a strict Content Security Policy (`default-src
'self'; script-src 'self' 'wasm-unsafe-eval'`). It reaches the native side only through the app's own commands, with no
shell, file system or HTTP plugin. Every command input is checked against its schema, and file access is confined to
the open project folder after symlinks are resolved. The LLM key never reaches the webview. Graph and agent text is
shown as text, never as HTML or SVG markup.

## Running it

**Deploy target and environments.** No server, container image or hosting is deployed. A release is a set of
versioned assets: CLI binaries for `aarch64-apple-darwin`, `aarch64-linux-gnu` and `x86_64-pc-windows-msvc`, and the
macOS ARM64 desktop app as a signed and notarized `.dmg`, with a SHA-256 checksum file. The app's version equals the
CLI's. The Linux ARM64 app is a test build only. There is no Windows app, and there is no auto-updater. The only
environments are local development and CI. A release is cut when the end-to-end scenario passes on Linux ARM64, on the
macOS ARM64 acceptance machine and on the Windows x86_64 machine, and the owner (the team `patka`) accepts the demo. A rollback means users
and pipelines go back to the previous versioned asset, since nothing runs centrally. Still open with the client: who
publishes the assets and where, which macOS and Windows machines run the acceptance, and the Apple Developer ID used for
signing.

**Data and migrations.** There is no database and nothing to migrate. Schema versions are checked each time a file is
loaded, and an unsupported version is rejected with exit code 3.

**Observability.** There is no runtime telemetry, no metrics endpoint and no health route, because there is no service.
What a run did is in its evidence package (per-check results, timings, peak memory, tool versions, check logs) and in
its stderr log.

**Start and stop.** Each CLI command starts, does its work and exits with a documented code. On a timeout, SIGINT,
SIGTERM or Ctrl-C it kills its children and removes its temporary folders within 2 s, and a partial result is never
`PASS`. Worker children are the running binary itself started in a hidden worker mode: `cli` and `app` both check for
it before anything else and hand over to the worker entry of `interp`, `codegen` or `verify`. The desktop app is the
one long-running process. It follows the same cleanup rules when a job is cancelled or the window is closed.

**Local development.** Either open the repository in the Dev Container (Linux ARM64, the same as the factory workers),
or install the native tools: rustup (the toolchain in `rust-toolchain.toml` installs itself), the pinned LLVM and
clang, and the pinned Node.js LTS with pnpm. Then, in order:
1. `cargo build --locked`
2. `cargo fmt --check`
3. `cargo clippy --all-targets --locked -- -D warnings`
4. `cargo test --locked`
5. `cargo deny check`
6. `cd ide && pnpm install --frozen-lockfile`
7. `pnpm lint` (includes the dependency-cruiser layer check)
8. `pnpm format:check`
9. `pnpm test`
10. `pnpm build`
11. Build the desktop app with the pinned Tauri CLI from `crates/app/`.

Try the CLI with `cargo run -p cli -- validate examples/sum.graph.json`. On Windows, the MSVC Build Tools and the
Windows SDK must be installed first, and a suitable Visual Studio licence is needed (the steps are under "Windows
prerequisites" in `README.md`).

**Checks.** Unit tests live in each crate, and golden-file tests cover diagnostics and rendering. Seeded property tests
compare the interpreter with native code. `cargo test --release -p verify --test limits_fit` checks that the default
limits fit the full sumTo run with a margin. The CLI end-to-end suite is `cargo test -p cli --release --test e2e`. It
builds the release binary, runs every reference scenario and the full demo on the host's native target and on wasm32,
and writes a JUnit report to `target/e2e/report.xml` and the evidence packages to `target/e2e/evidence/`. The same
command runs on the macOS and Windows machines. The IDE has Vitest unit and component tests (`pnpm test`). Playwright
runs in Chromium and WebKit from `ide/e2e/` against the Vite-built UI, with `ide/src/commands/` swapped for a double
that runs the real CLI. A tauri-driver smoke test (`ide/smoke/`) runs against the real Linux app. The macOS app is
checked by hand against `docs/release/macos-app-checklist.md`. There is no CI file: the CI system has not been named
yet. Every check is a plain command that any CI can run.

## Patterns

Read this table before planning or writing code, and follow it. If you deviate, state the reason in the change.

| Topic | Rule | Example file |
|---|---|---|
| Errors | Each crate has its own `thiserror` enum. Only the binaries turn an error into a diagnostic code, a status and an exit code. A user-algorithm error (ArithmeticOverflow, DivisionByZero) is a value in the result, never an `Err`. No `unwrap` or `expect` on input data | `crates/cli/src/exit.rs` |
| Diagnostic codes | Codes are upper snake case. They live in one enum in `model`, and each is listed in `docs/diagnostics.md` in the same change. A diagnostic always has an element ID and the graph version when one exists | `crates/model/src/diagnostic.rs` |
| Statuses | `PASS`, `FAIL`, `UNKNOWN`, `NOT_RUN`, `ERROR` and `NOT_APPLICABLE` are one enum in `model`. How a child's end maps to a status (timeout or memory limit is `UNKNOWN`, crash or bad output is `FAIL`, not started is `NOT_RUN`) and the aggregation (`FAIL` before `UNKNOWN` before `NOT_RUN`) live only in `verify` | `crates/model/src/status.rs`, `crates/verify/src/aggregate.rs` |
| Config | Settings are read once in the binary (flags, then `toolchain.toml`, then the defaults in `model::config`) and passed down as a value. Library crates never read files or the environment. Only the LLM key comes from the environment or keychain | `crates/model/src/config.rs` |
| Logging | Use `tracing` events with the names in `model::events` and structured fields. Never `println!` outside the code that writes the JSON result. Never log the key, the prompt or file contents | `crates/model/src/events.rs` |
| Validation of outside data | Every graph, contract, test set, proposal and agent reply goes through `model::input` (size, version, schema, counts) and then the validator, in that order. A missing or bad value is an error with its code and JSON pointer, never a default. i64 values are decimal strings and never JSON numbers. Unknown fields are rejected | `crates/model/src/input/mod.rs` |
| Element IDs | Element-ID paths (`<function>/<block>/<value>`, `…/term/then`, `…/argN`, `<function>/param/<value>`) are built and parsed only by `model::element_id`. Render, validate, testgen, verify and the IDE all use the same paths | `crates/model/src/element_id.rs` |
| Data access | Files are read and written only by `cli`, `app` and the crates that own a file kind (`codegen` artifacts, `evidence` manifest), and always with paths given by the caller. Hashes come from `model::hash` (SHA-256 of the exact bytes). Manifest paths are relative to the manifest's folder. In the app, every path goes through `app::project`'s confinement first | `crates/model/src/hash.rs`, `crates/app/src/project.rs` |
| Child processes and tools | Children start only through `verify::runner` (argument vector, empty temp folder, allowlisted environment, timers, memory limit). The linker and other tools are called only from `codegen::link` with argument vectors, and their versions are recorded. Never a shell | `crates/verify/src/runner/mod.rs` |
| Case protocol | The line format (`<function-id> <arg>…` in; `OK <value>`, `ERR ArithmeticOverflow`, `ERR DivisionByZero` out; exit code 86 for out of memory) has one encoder and one parser in `model`, used by the host program generator, both workers and the runner | `crates/model/src/case_protocol.rs` |
| Export ABI | The symbol prefix `f_`, the status codes (0 OK, 1 ArithmeticOverflow, 2 DivisionByZero) and the per-target variants live in `codegen::abi`. `docs/abi-0.1.md` states them | `crates/codegen/src/abi/mod.rs` |
| Versions | Schema, semantics and ABI versions are constants in `model`. `--version`, the manifest and the input check read them from there | `crates/model/src/versions.rs` |
| CLI output | A command returns its result value. Only `cli` prints it, as one JSON object with the envelope `{schemaVersion, command, status, diagnostics, artifacts, result}`. The app returns the same types. Every output has a schema in `schemas/cli/` | `crates/model/src/output.rs` |
| Determinism | Collections that reach output are sorted (diagnostics by element ID then code, results by check then case). Random cases come only from the seeded generator in `testgen`. Wall-clock values go only into `timings` | `crates/testgen/src/rng.rs` |
| Schemas and types | `schemas/*.schema.json` is the contract. The Rust serde types in `model` match it, and tests validate outputs against it. TypeScript types are generated into `ide/src/generated/` by `ide/scripts/` and never written by hand | `schemas/graph-0.1.schema.json` |
| IDE to native side | Only `ide/src/commands/` calls Tauri commands, one typed function per command. Long commands return a job ID. UI code never imports `@tauri-apps/api` directly | `ide/src/commands/index.ts` |
| IDE edits | Every edit is a proposed change, checked by the Wasm `validate` before it touches state. State is only the graph and contract, with undo and redo. Contract changes need their own accept action | `ide/src/state/graph-state.ts` |
| IDE text | Graph names and agent text are set with `textContent` or escaped SVG text, never `innerHTML` | `ide/src/editor/svg.ts` |
| Tests | Rust unit tests sit next to the code. Integration tests are in `crates/<crate>/tests/`, with fixtures in `crates/<crate>/tests/fixtures/` and golden files in `crates/<crate>/tests/golden/`. Shared reference graphs and contracts are in `examples/`. There is no database. A test isolates itself with its own temporary folder and never writes to the repository. Test files that use `ScriptEnv` (the helper in `crates/cli/tests/common/mod.rs` that builds a temporary repository with fake tools) start child processes only through `common::run_command` or `common::spawn_command`, and write files only through the `ScriptEnv` helpers. These helpers share a process-wide lock: a thread that writes an executable file holds it exclusively, and a thread that starts a child holds it shared. Without the lock, a child started in one thread can inherit a file another thread still has open for writing, and executing that file fails with `Text file busy` (ETXTBSY). A test in `crates/cli/tests/harness_lock.rs` scans those test files and fails on a direct `spawn`, `output`, `status`, `fs::write`, `fs::copy`, `File::create` or `OpenOptions` in them. LLM tests replay recorded replies. IDE unit tests are `*.test.ts` next to the code | `crates/validate/tests/golden/` |
