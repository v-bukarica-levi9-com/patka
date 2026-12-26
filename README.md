# patka: a language and toolchain for algorithms with native compilation

A user, or an AI agent working from a prompt, describes an algorithm. The toolchain turns it into a versioned, typed
JSON graph, shows it as a block diagram, and compiles it to optimized native code. For each algorithm it generates
checks from a behaviour contract, runs them, and writes an evidence package with an overall `PASS` or `FAIL`.

It is for people who design small algorithms with an AI agent, and for pipelines that call a command-line tool and read
its JSON result. The main pipeline user is the client's Software Factory (see "People and systems" below). Building the
Software Factory itself is not part of this project.

## People and systems

- **The client** is the organisation that ordered this project. It owns the Software Factory and decides the open items
  listed under "Status". The project owner is the team `patka` (the team that owns this repository). Ask the owner
  team to reach the client.
- **The Software Factory** is the client's existing system that manages software development, including the
  development of this project. It is a separate system, not built here. It calls this toolchain's CLI with command-line arguments, reads one JSON
  object from stdout and the exit code, and so needs no other interface. Who connects the two, and the Factory's own
  command naming, are still open with the client.
- **A work item** is one planned unit of work on this project: a short written plan with its dependencies and its
  acceptance criteria, built and reviewed on its own. This project has 30 of them, numbered `001` to `030`. They are
  listed under "The plan" below.

## The language

- Types: `i64` and `bool`.
- Operations: constants, `+ - * / %`, negation, comparisons, bool operators (`not`, `and`, `or`, `xor`), direct calls
  between functions.
- Control flow: unconditional jump (`br`), conditional branch (`condbr`), return (`ret`). Loops are built from back
  edges: a block jumps back to an earlier block and passes the new values as arguments.
- Values are typed and assigned once. Blocks take parameters, and a jump passes arguments that match the target's
  parameters in count and type.
- Arithmetic is checked. Overflow gives `ArithmeticOverflow`, and a zero divisor gives `DivisionByZero`. Division
  truncates toward zero. `MIN / -1` and `MIN % -1` (`MIN` is the smallest `i64`) give `ArithmeticOverflow`. These are
  results of the algorithm, not tool errors. An error in a called function is the caller's result.
- Only the chosen branch of a `condbr` runs. An error in the branch that is not taken never happens.
- Not in the language: recursion, dynamic memory, pointers, networking, I/O, floating point.

### The three example algorithms

The docs, the tests and the performance corpus use three algorithms:

- `sumTo(n)`: the sum 1 + 2 + … + n, computed with a loop. `sumTo(3)` is 6, `sumTo(0)` is 0, and `sumTo(1000000)` is
  500000500000. For a negative `n` the loop does not run and the result is 0.
- `minimum(a, b)`: the smaller of two `i64` values. A `condbr` on `a < b` picks the block that returns `a` or `b`.
- `boundedSum(n, limit)`: calls `sumTo(n)`, then calls `minimum` with that sum and `limit`. `boundedSum(3, 4)` is 4.
  If `sumTo` reports an error, `minimum` is not called.

### The graph file

The graph is a JSON file and the only authoritative form of an algorithm. Top level: `schemaVersion` (`"0.1"`), an
optional integer `version` (at least 1; `accept` and the IDE's save raise it by one), and `functions`. A function has
`id`, `params` (each with `id` and `type`), `result` (a type), `entry` (the first block's id) and `blocks`. A block has
`id`, `params`, `ops` and `term`. Function and block ids match `^[A-Za-z_][A-Za-z0-9_]{0,63}$`. Value ids start with
`%` and are unique inside a function. An `i64` constant is a decimal string, `{"i64": "5"}`, never a JSON number, so no
JSON reader loses precision. A `bool` constant is `{"bool": true}`.

`minimum` as a graph:

```json
{
  "id": "minimum",
  "params": [{"id": "%a", "type": "i64"}, {"id": "%b", "type": "i64"}],
  "result": "i64",
  "entry": "entry",
  "blocks": [
    {"id": "entry", "params": [],
     "ops": [{"id": "%less", "type": "bool", "op": "lt", "args": ["%a", "%b"]}],
     "term": {"op": "condbr", "condition": "%less",
              "then": {"target": "a", "args": []}, "else": {"target": "b", "args": []}}},
    {"id": "a", "params": [], "ops": [], "term": {"op": "ret", "value": "%a"}},
    {"id": "b", "params": [], "ops": [], "term": {"op": "ret", "value": "%b"}}
  ]
}
```

A call is an operation `{"op": "call", "callee": "<function id>", "args": [...]}`. The full graphs of all three
algorithms are in section 4 of `Algorithm_Language_Project_Specification.md`. The file `examples/sum.graph.json`
holds all three (`sumTo`, `minimum` and `boundedSum`) as one graph.

Every part of a graph has an **element ID**, a path that names it: `sumTo`, `sumTo/body`, `sumTo/body/%nextS`,
`sumTo/body/term/target/arg0` (the first argument of the block's jump), `sumTo/param/%n`. Diagnostics,
counterexamples, the layout file and the diagram all use these paths, so a problem always points at a part of the
diagram.

### The behaviour contract

A **behaviour contract** says what an algorithm should do, written apart from the graph and without running it. The AI
agent proposes a draft, and a person accepts it. Accepting a contract is a separate step from accepting a graph.
Expected values are computed from the contract alone, with arbitrary-precision integers, so they cannot be wrong in
the same way as the code.

Fields (JSON, `schemaVersion` `"0.1"`):

| Field | Meaning |
|---|---|
| `schemaVersion` | The contract format version |
| `id` | The contract's name, for example `SUM-001` |
| `version` | Optional integer, raised by one each time a contract change is accepted |
| `function` | The id of the function the contract is about. Its inputs must match that function's parameters, or the check reports `CONTRACT_SIGNATURE_MISMATCH` |
| `inputs` | Per input: `type` (`i64` or `bool`) and the domain as `min` and `max`, decimal strings |
| `expect` | The expected `status` (`OK` or an error such as `DivisionByZero`) and, for `OK`, a `value` expression. It can also be a list of cases, each with a condition |
| `exhaustive` | Optional: a smaller input range for the exhaustive check |
| `expressionSemantics` | `unbounded-integer`: expressions never overflow |

A value expression is a tree. Its leaves are `{"int": "<decimal>"}` and `{"var": "<input name>"}`. Its nodes are
`{"op": ..., "args": [...]}` with `add`, `sub`, `mul`, `neg`, `exactDiv` (integer division that must have no
remainder, otherwise `CONTRACT_INEXACT_DIV`), `min` and `max`. Conditions use comparisons and bool connectives. An
expected value outside the `i64` range counts as a missing expected value for that case, and a missing expected value
never gives `PASS`. The contract for `sumTo`, which says `n(n+1)/2` for `n` from 0 to 1,000,000:

```json
{
  "schemaVersion": "0.1",
  "id": "SUM-001",
  "function": "sumTo",
  "inputs": {"n": {"type": "i64", "min": "0", "max": "1000000"}},
  "expect": {
    "status": "OK",
    "value": {"op": "exactDiv", "args": [
      {"op": "mul", "args": [{"var": "n"}, {"op": "add", "args": [{"var": "n"}, {"int": "1"}]}]},
      {"int": "2"}]}
  },
  "expressionSemantics": "unbounded-integer"
}
```

The exact names of the fields for case lists and for `exhaustive` are fixed by `schemas/contract-0.1.schema.json`,
which the contract work item (`007`) writes. The contract in the specification file is the starting point.

### The test set

A **test set** is the file `generate-tests` writes from a graph and a contract. It holds:

- the `seed` of the random generator, and the SHA-256 of the graph and of the contract it was made from;
- the cases. Each has its inputs (decimal strings), the expected status and value (computed from the contract), a
  `source` (`reference`, `boundary`, `random` or `coverage`), and links to the contract id and to the element IDs it
  aims at;
- the coverage targets: every `condbr` edge, every loop back edge, every call, and every operation that can raise an
  error;
- the uncovered targets: targets no generated case reached, each with the reason and the search bound.

Where the cases come from: the reference cases are the examples listed in the contract; the boundary cases are each
input's domain minimum, minimum + 1, maximum - 1 and maximum, plus 0, 1 and -1 when they are in the domain; the random
cases (1,000 by default) come from the seeded generator; the coverage cases aim at the coverage targets. The same
graph, contract, seed and settings give a byte-identical file. A different seed changes only the random cases. If the
graph or the contract changes after the test set was made, `verify` rejects the test set as stale.

### Statuses and checks

Every check and every command ends in one **status**:

| Status | Meaning |
|---|---|
| `PASS` | The check passed within its stated scope |
| `FAIL` | A mismatch, a crash, unreadable output, or a rule violation in the content was found |
| `UNKNOWN` | No conclusion: a time limit or memory limit was hit, or a mandatory test set was empty |
| `NOT_RUN` | The check could not start, or had nothing to run on |
| `ERROR` | The command refused or could not do its job: input too large, unsupported version, tool missing, usage error, interrupted |
| `NOT_APPLICABLE` | Only for an exhaustive check whose domain is too large and has no declared smaller range; it neither passes nor blocks |

The overall status is `PASS` only if every mandatory check is `PASS` (an exhaustive check may be `NOT_APPLICABLE`).
Otherwise it is the first of `FAIL`, `UNKNOWN`, `NOT_RUN` that occurs. A `PASS` covers only what the check tried; it is
not a proof for all inputs.

The **mandatory checks** are fixed before a run, in `[checks].mandatory`. The default list is these ids:

| Check id | What it does |
|---|---|
| `static-validation` | The graph satisfies the language rules |
| `generated-tests-opt0`, `generated-tests-opt2` | Runs the test set on the unoptimized or optimized artifact and compares with the contract |
| `differential-opt0`, `differential-opt2` | The reference interpreter and the artifact give the same result on every case |
| `opt-agreement` | The unoptimized and the optimized artifact agree on every case |
| `exhaustive-opt0`, `exhaustive-opt2` | Every input of a small finite domain (the contract's `exhaustive` range, else the whole domain when it has at most 10,000 inputs) gives the contract's result |

Branch coverage is reported but is not mandatory: some paths cannot be reached in reasonable time (`sumTo`'s overflow
needs `n` above 4,294,967,295). The list can be changed in `toolchain.toml`. The effective list is written into the
manifest, because the mandatory checks must be known before the run starts.

**Mode 0 and mode 2** are the unoptimized (`--opt 0`) and optimized (`--opt 2`) compilation modes. They must give the
same value or status.

The **manifest** (`manifest.json`) is the record of one `verify` run. It holds the SHA-256 and path of the graph,
contract, test set and each artifact; tool versions; target and optimization settings; seed and case count; coverage;
every check's result with expected and actual values; the effective settings; the check logs (files next to it, with
their hashes); and a command that repeats the run. The manifest and the folder around it are the **evidence package**.
Any change to the graph, contract or artifact makes the old package stale: `evidence <manifest>` hashes every file
again and reports `FAIL` with `EVIDENCE_STALE` on a difference.

## Status

**Only the foundation is built.** The Cargo workspace, the Dev Container and the `alg` command-line skeleton work.
The skeleton prints the JSON output envelope, maps the status to an exit code and logs to stderr. It has two calls:
`alg --version` and `alg --help`. Every other command below is planned and does not work yet.

The graph format is fixed: `schemas/graph-0.1.schema.json` is its JSON Schema, `docs/semantics-0.1.md` says what a graph
means when it runs, and `docs/abi-0.1.md` says how a compiled function is called. The `model` crate has the graph types
and the input check for untrusted input (byte size, then `schemaVersion`, then schema, then counts). No command calls the
input check yet. The repository also holds the specification, the decisions, the architecture and the plan.

Planned for the first release:

- A Rust CLI that prints one JSON object per command.
- Compilation to `aarch64-apple-darwin` (the release platform, chosen because the specification proposes macOS ARM64
  and the client confirmed it), `aarch64-linux-gnu`, `x86_64-pc-windows-msvc` and `wasm32`, in an unoptimized and an
  optimized mode.
- A validator, a reference interpreter, a contract-based test generator, mandatory checks and an evidence manifest.
- A built-in `propose` command that asks an LLM for a graph and a separate draft contract.
- A desktop IDE (Tauri, TypeScript) with a custom SVG diagram editor, for macOS ARM64.

Planned for a later iteration: formal checks (SMT) and a textual form of the graph.

Still undecided, and waiting for the client:

- Which LLM provider and model the built-in agent uses, and the account.
- The CI system, and the macOS and Windows machines that run the release acceptance.
- Who publishes the release files and where.
- The Apple Developer ID that signs the macOS app.
- The Software Factory's own command naming and result format. Until it arrives, command names follow the
  specification.
- The release date.

The compiler backend (LLVM or Cranelift) is decided by a measurement in work item `006`, before the compiler is built.
LLVM is used if the measurement is inconclusive.

### The plan

The 30 work items, in build order. The detailed plan files are under `.factory9/roadmap/` in the repository
(one file per item). Items `001` to `016` give the CLI on Linux; later ones add targets, the IDE and the release.

| Item | What it delivers |
|---|---|
| 001 | Workspace foundation: Cargo workspace, Dev Container, CLI skeleton and JSON envelope |
| 002 | Graph schema and semantics |
| 003 | Validator |
| 004 | Reference interpreter |
| 005 | Static render (layout JSON and SVG) |
| 006 | Backend spike: measure LLVM against Cranelift |
| 007 | Contract schema and evaluator |
| 008 | Test generator |
| 009 | Native compiler for Linux ARM64 |
| 010 | Sandboxed runner (time, memory and network limits for child processes) |
| 011 | Verify checks |
| 012 | Evidence manifest |
| 013 | Change review (`diff`, `accept`) |
| 014 | Agent `propose` |
| 015 | LLM provider adapter (waits for the client's choice) |
| 016 | CLI end-to-end tests on Linux |
| 017 | wasm32 target |
| 018 | macOS ARM64 target |
| 019 | Windows x86_64 target |
| 020 | Performance report |
| 021 | IDE foundation (the `ide/` project) |
| 022 | Browser core (validate and render as Wasm) |
| 023 | SVG editor prototype |
| 024 | Tauri app shell |
| 025 | SVG editor editing |
| 026 | IDE agent panel |
| 027 | IDE compile, verify and evidence |
| 028 | IDE end-to-end tests |
| 029 | Release acceptance |
| 030 | Release packaging and signing |

## Run it locally

The scripts support macOS ARM64 and Linux ARM64. `doctor` checks what is installed, `setup` asks and then installs the
Rust part, `run` runs alg, and `check` runs the four format, lint, test and license commands.

```sh
scripts/doctor
scripts/setup
scripts/run --version
scripts/check
```

What each script does:

- `scripts/doctor [--devcontainer]` checks `git`, a C compiler and linker (`cc`), `rustup`, the pinned toolchain with
  its components, and `cargo-deny` at the pinned version. It prints one line per prerequisite (`ok:`, `missing:`,
  `wrong version:` or `skipped:`) and how to install each missing one. It changes nothing and makes no network call.
  It exits 0 when nothing is missing and 1 otherwise. With `--devcontainer` it also needs `docker` or `podman`.
- `scripts/setup [--yes]` installs what needs no administrator rights: `rustup` (from `https://sh.rustup.rs`, without
  changing your shell profile), the pinned toolchain through `rustup`, and `cargo-deny` from crates.io with
  `cargo install --locked`. Before each install it prints what, which version and from where, and asks `Install? [y/N]`.
  Without a terminal it needs `--yes`. Then it runs `cargo build --locked --workspace`. A second run installs nothing.
  It cannot install `git`, `cc` or `curl`, which need administrator rights; it says how to install them.
- `scripts/run <arguments>` builds the `cli` package with `--locked` and runs `alg` with your arguments unchanged. Stdout
  has only what `alg` prints, and the exit code is `alg`'s.
- `scripts/check` runs the four commands of "Run the tests" (`cargo fmt --check`, clippy, `cargo test`, `cargo deny
  check`), stops at the first failure and exits 1.

The scripts are POSIX `sh` files. They read the versions from the files below and hold no version number. On any other
system than macOS ARM64 or Linux ARM64 they print a message and exit 4. They check only the Rust part: LLVM, clang,
Node.js and pnpm are not checked or installed yet.

The versions are pinned in files you can read:

- the Rust version (`1.100.1`) in `rust-toolchain.toml`;
- the LLVM and clang version (23), Node.js, pnpm and `cargo-deny` in `.devcontainer/Dockerfile`;
- the dependency versions in `Cargo.lock`, which is committed. Use `--locked` so a build never changes it.

The `ide/` project does not exist yet, so the Node.js and pnpm steps below apply only after it is added.

Two ways to get the tools:

- Open the repository in the Dev Container (Linux ARM64, the same as the factory workers). It holds the pinned Rust,
  LLVM, clang, Node.js and pnpm. The image build sends only the files its `Dockerfile` copies to Docker. The root
  `.dockerignore` lists them (`*`, then one `!<path>` per copied file), so `target/` and `.git` stay out. When you add a
  `COPY` or `ADD` of a context file to `.devcontainer/Dockerfile`, add its `!<path>` line there too; a test fails
  when the two differ.
- Or install `rustup` (the pinned toolchain in `rust-toolchain.toml` installs itself), the LLVM and clang versions
  named in the Dev Container definition, and that Node.js version with `pnpm`.

### Windows prerequisites

On Windows the CLI builds executables with the Microsoft linker. The tool does not ship it or any other Microsoft file.
Install these yourself before you use `compile` for `x86_64-pc-windows-msvc`:

1. The Visual Studio Build Tools, which give you `link.exe` (the MSVC linker). The installer is `vs_buildtools.exe`,
   from `https://aka.ms/vs/stable/vs_buildtools.exe`. Choose the components that include the C++ build tools.
2. A Windows SDK, which gives the import libraries (`kernel32.lib` and others). You can pick it in the same installer.
3. A suitable Visual Studio licence. The Build Tools alone need an existing licence for the Community, Professional or
   Enterprise edition, and Community is not free for proprietary use in an enterprise. Check your own licence.

The CLI finds both through the Visual Studio setup information. If either is missing, it reports `LINKER_NOT_FOUND`,
names the missing part, and stops. It never shows a raw linker error. The same text will be in `docs/install-windows.md`.

### Build and try the CLI

The package `cli` builds the binary `alg`. These calls work today:

```sh
cargo build --locked
cargo run -p cli -- --version     # status PASS, exit 0
cargo run -p cli -- --help        # usage text, exit 0
```

`--version` (or `-V`) prints the envelope with `result` set to `{cliVersion, graphSchemaVersion, semanticsVersion,
abiVersion}`. `--help` (or `-h`) is the only call that prints text instead of JSON. A call with no subcommand, an unknown
flag, or `-v` together with `-q` gives status `ERROR`, exit 2 and the diagnostic `USAGE_ERROR`, whose message names the
wrong argument. The diagnostic codes are listed in `docs/diagnostics.md`.

Logs go to stderr as plain text lines, never to stdout. `-q` logs only errors, no flag logs info, `-v` logs debug and
`-vv` logs trace. Each call logs `command_started` and `command_finished` (status, exit code, duration).

The commands below are planned. They do not work yet:

```sh
cargo run -p cli -- validate examples/sum.graph.json
```

Each planned command prints one JSON object on stdout; logs go to stderr:

```sh
validate graph.json
render graph.json --out <dir>
compile graph.json --target <target> --opt 0|2 --out <dir>
generate-tests graph.json contract.json --seed 42 --out <file>
verify <artifact-dir> <test-set> --also <dir> --contract <contract> --out <dir>
evidence <manifest>
```

| Command | Takes | Gives |
|---|---|---|
| `validate` | a graph | status and a list of diagnostics (code, element ID, message) |
| `render` | a graph | a layout JSON and one SVG per function plus one call-graph SVG, in `--out` |
| `compile` | a graph, a target, an optimization mode | an object file, an executable and `artifact.json` (target, mode, tool versions, hashes) in `--out` |
| `generate-tests` | a graph, a contract, a seed | the test set file |
| `verify` | an artifact folder, a test set, the other mode's artifact folder (`--also`), a contract | one result per check, the overall status, and the evidence package in `--out` |
| `evidence` | a manifest | `PASS` if every referenced file still has its recorded hash, else `FAIL` or `UNKNOWN` |

Also planned:

| Command | Takes | Gives |
|---|---|---|
| `propose --prompt-file <f> [--graph <base>] [--replay <reply> \| --record <dir>] --out <dir>` | a text prompt, optionally the current graph | a proposal (graph), a separate draft contract, an SVG, and a list of ambiguities. `--replay` reads a recorded LLM reply instead of calling the provider. Without a provider and without `--replay` it gives `LLM_NOT_CONFIGURED` |
| `diff <graph> <proposal>` | the current graph and a proposal | graph changes and contract changes as two separate lists of added, removed and changed element IDs, plus the proposed graph's diagnostics |
| `accept <proposal> --graph <graph> [--contract <contract>] [--accept-contract]` | a proposal and the files to update | writes the proposed graph if it validates, with `version` raised by one. The contract is written only with `--accept-contract`; otherwise the output says `pendingContractChange: true`. A **stale base** (see below) writes nothing |
| `run <artifact-dir> <function-id> <arg>…` | a compiled artifact and one set of arguments | the value, or the error status, of that one call |
| `measure <corpus-dir> --target <t> --repeat 30 --out <dir>` | the reference corpus | a performance report (JSON and Markdown): platform, tool versions, settings, compile time, median and p95 run time, artifact size, and the ratio to hand-written C |

A proposal records the SHA-256 of the graph it was made from, its **base**. When the graph file has changed since, the
base is stale, and `accept` refuses with `STALE_BASE` so that it never overwrites newer work.

Output envelope: `{schemaVersion, command, status, diagnostics, artifacts, result}`. `artifacts` lists each file with
its kind, path and SHA-256.

Exit codes: 0 `PASS`; 1 `FAIL`, `UNKNOWN` or `NOT_RUN` (this includes validation diagnostics); 2 usage error; 3 input
rejected before processing (too large, unsupported version, stale test set, stale base, path outside the project);
4 tool or environment error (linker not found, LLM not configured or unreachable, I/O error); 130 interrupted.

## Run the tests

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo deny check
cargo test -p cli --release --locked --test e2e     # end-to-end scenarios; JUnit report in target/e2e/report.xml
cd ide
pnpm install --frozen-lockfile
pnpm lint
pnpm format:check
pnpm test
pnpm build
```

`cargo test --locked` also runs `decision_ids_are_unique` (in `crates/cli/tests/repo_files.rs`). It reads the `id` in the
front matter of every `.md` file in `.factory9/decisions/` and fails when two files share an id, when a file has no
`D-<number>` id, or when the folder has no `.md` file. Two branches that take the same next number add files with
different names, so git reports no conflict. Run `ls .factory9/decisions` on `origin/main` before you pick a number.

The macOS app is checked by hand against `docs/release/macos-app-checklist.md`. There is no CI file yet.

## Project site

The project site shows the architecture, the flows, the data, the progress and every document of the repository as
static pages. Build it from the repository root:

```sh
cargo run --locked -p site
```

Open `target/site/index.html` in a browser. It works from `file://` and needs no network. The build empties
`target/site` first and writes nothing else.

The Architecture, Flows and Data pages are drawn from one small model file, `docs/architecture-model.toml`. It lists the
elements, relationships, views and flows, and the groups of Markdown files that the Documents page shows. The component
view takes its boxes and arrows from the Layer rules table of `architecture.md`. A broken relationship, a path that does
not exist or a broken document link makes the command exit 1 and name the file.

The command takes no output-folder option: the site always goes to `target/site`. `site --help` (or `-h`) prints the
usage and exits 0. The exit codes:

| Exit code | When |
|---|---|
| 0 | The site was built, or the usage was printed. |
| 1 | The model or a document link is broken. Each error names its file. |
| 2 | An argument other than `-h` or `--help` was given, the working folder is not the repository root, or `target/site` cannot be written. |

Two checks a person runs before a merge:

- **site console**: open the six top pages and two document pages from `file://` in the current Firefox and
  Chromium with the network off. The console shows 0 errors, and the search on the Documents page filters the list.
- **site timing**: run `cargo build --locked -p site`, then `time target/debug/site` from the repository root.
  It takes under 10 s. Record the time in the pull request.

## Configuration

Today the only settings are the flags `-v` and `-q` (see "Build and try the CLI"). The rest of this section describes
the planned settings: `toolchain.toml` is not read yet.

Settings come from CLI flags and from an optional `toolchain.toml` in the project folder. Flags win over the file, and
the file wins over the defaults. The effective settings are written into each manifest. The file has the tables
`[checks]`, `[limits]`, `[testgen]`, `[target]`, `[llm]` and `[measure]`. No setting is required.

| Setting | Meaning | Default / example | Required |
|---|---|---|---|
| `[checks].mandatory` | Checks that must pass for an overall `PASS` (ids in the table above) | the eight default check ids | no |
| `[limits].max_input_bytes` | Largest accepted graph, contract, proposal or agent reply | 1 MiB (16 MiB for test sets) | no |
| `[limits].max_functions` | Most functions in a graph | 256 | no |
| `[limits].max_blocks` | Most blocks per function | 256 | no |
| `[limits].max_ops` | Most operations per block | 1,024 | no |
| `[limits].max_params` | Most parameters | 16 | no |
| `[limits].check_case_time_ms` | Time limit for one case in any child process | 10,000 | no |
| `[limits].check_batch_time_ms` | Wall-clock ceiling of one child process | 600,000 | no |
| `[limits].check_batch_cases` | Most cases per child process | 100 | no |
| `[limits].artifact_memory_mib` | Memory limit of a native artifact | 256 | no |
| `[limits].interp_memory_mib` | Memory limit of the interpreter worker | 1,024 | no |
| `[limits].wasm_worker_memory_mib` | Memory limit of the wasmtime worker | 1,024 | no |
| `[limits].wasm_linear_memory_mib` | Cap of one wasm linear memory | 64 | no |
| `[limits].codegen_time_ms` | Time limit of the code generation worker | 60,000 | no |
| `[limits].codegen_memory_mib` | Memory limit of the code generation worker | 2,048 | no |
| `[limits].max_child_output_bytes` | Captured stdout and stderr of a child | 16 MiB | no |
| `[limits].exhaustive_max_inputs` | Largest domain the exhaustive check enumerates; a larger one is `NOT_APPLICABLE` | 10,000 | no |
| `[testgen].random_cases` | Random cases per test set | 1,000 | no |
| `[measure].repetitions` | Repetitions in the performance report | 30 | no |
| `[llm].timeout_ms` | Timeout of one LLM request | 60,000 | no |
| `[llm].max_attempts` | Attempts per LLM request (retry on HTTP 429 and 5xx) | 3 | no |
| `[target]` | Default compilation target | example `aarch64-linux-gnu`; the default is not fixed yet | no |
| LLM API key | Key for the built-in agent. Read only from the environment or the OS keychain, never from a project file, never logged. The variable name is not fixed yet | set in your shell | only for `propose` without a recorded reply |
| `-v`, `-vv` | Log more on stderr (debug, trace). Works today | `-vv` | no |
| `CARGO_HOME` | Where `scripts/setup` installs `cargo` tools and where the scripts look for them, after `PATH`. Read by `rustup` and `cargo` too | default `~/.cargo` | no |
| `RUSTUP_HOME` | Where `rustup` keeps toolchains. Read by `rustup` | default `~/.rustup` | no |
| `ALG_SCRIPTS_ASSUME_TTY` | Set to `1`, the scripts treat stdin as a terminal. Only for the script tests | `1` | no |
| `-q` | Log only errors on stderr. Works today. Not allowed together with `-v` | `-q` | no |
| `--seed` | Seed of the random test cases | example `42`; the default is not fixed yet | no |

Without a provider and without a recorded reply, `propose` reports `LLM_NOT_CONFIGURED`.

## More documents

- The project site, `target/site/index.html`, built by `cargo run --locked -p site`: see "Project site".
- `architecture.md`: crates, layers, flows and conventions.
- `adr/`: one record for each architecture decision.
- `Algorithm_Language_Project_Specification.md` and its JSON twin: the requirements, the full example graphs and the
  acceptance scenarios.
- `knowledge/`: research notes on LLVM and Cranelift, process limits, wasmtime, Windows linking and Tauri.
- `glossary.md`: terms of the outside tools these notes rely on (wasmtime, Cranelift, Tauri, Windows linking). Terms of
  this project are explained in this README.
- `docs/diagnostics.md`: the diagnostic codes.
- `docs/semantics-0.1.md`: the meaning of a graph of schema 0.1 (types, constants, operations, overflow, division).
- `docs/abi-0.1.md`: the export ABI of a compiled function. `docs/` will also get assumptions and Windows install notes.
- `docs/work-item-review.md`: a review of the planned work items 002 to 030. For each one it gives the number of
  acceptance criteria, the "Must not" lines it needs, its dependencies, what its build needs that the environment lacks
  today (for example Node.js, LLVM or a macOS machine), a verdict and a proposed order. A test
  (`crates/cli/tests/work_item_review.rs`) fails when a planned item has no section.
- `schemas/`: the JSON Schemas. Today: `graph-0.1.schema.json` (the graph; `examples/sum.graph.json` is a graph that
  matches it), `cli-output-0.1.schema.json` (the output envelope) and
  `cli/version-0.1.schema.json` (the result of `--version`). The schemas of the other file formats and command outputs
  are planned.
- `capabilities/`: the specification of what is built, one folder per capability (`cli-output`, `graph-model`, `input-check`, `project-site`, `workspace`).
