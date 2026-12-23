# System spec: Algorithm Language and Native Compilation

Version 3 · 2026-12-23 (updates version 2 of 2026-12-23) · Work item: project-kickoff · Writer: system-spec-writer ·
Sources: the intake review (revised 2026-12-23, fifth revision), decisions D-01 to D-69, `Algorithm_Language_Project_Specification.md` (cited as MD:line), and
the research files `knowledge/windows-msvc-linking.md` and `knowledge/process-limits-macos-linux-windows.md`.

## Summary

- **What**: version 3. Part A (`now`, first release, D-10): AC-01 to AC-78, AC-85 and AC-86 in rows 001 to 028. Part B (`target`, release): AC-79 to AC-84 in rows 029 and 030.
- **This update (scorer findings; D-23, D-40, D-59, D-65, D-67)**:
  - Rejection statuses made one rule (section 5.3): an oversized or wrong-version input is `ERROR`, exit 3; a schema violation is `FAIL`, exit 1. Changed AC-06, AC-43 and AC-45 (an oversized agent reply is now `ERROR` `LIMIT_EXCEEDED`, exit 3, as in AC-06).
  - The IDE can now run section 12 up to `verify`: Tauri commands `accept` (AC-72, row 026) and `generate_tests` (AC-74, row 027) added to section 5.6; AC-76 lists every step.
  - Check limits redone to fit the sumTo run (section 10.1): a per-case time limit instead of a per-batch one, separate memory limits for artifacts, the interpreter worker and the wasmtime worker, and wasmtime set up to make no multi-GiB address reservation. Changed AC-29, AC-34 and AC-52; added AC-86 (the default limits hold for the 1,000-case sumTo run, with a margin) to row 011.
  - The macOS and Windows runs now use one scripted command and a JUnit report (AC-49, AC-54, AC-58, AC-79, AC-80). AC-81 names the checklist items, and AC-82 names the acceptance record.
  - Rows 011, 017, 026, 027 and 028 changed. Nothing removed.
- **Settled here** (room given by D-34, D-54 and D-64): the default limits (section 10.1, exhaustive limit 10,000 inputs), the exit codes, the element-ID paths and the runner's case protocol.
- **Open client facts, due 2027-01-08**: D-21 LLM provider (blocks 015); D-47 and D-48 CI and the macOS and Windows machines (block 018, 019, 029, 030); D-69 signing (blocks 030); D-16 factory conventions (CLI names may change); D-03 release date.
- **Risk, toolchain**: the intake found no Rust toolchain, LLVM or Docker on the factory workers. Every row after 001 needs the Dev Container's tools there (D-46).
- **Risk, macOS limits**: no supported per-process network block (`sandbox-exec` is deprecated), so artifacts have no network by construction: an import check (AC-30, AC-55). Whether `RLIMIT_DATA` is enforced is unknown: row 018 measures it and falls back to polling memory.
- **Risk, assumptions A-01 to A-06**: checked by rows 006, 017, 022, 024 and 028. If one fails, its decision is revisited.

## 1. Introduction and goals — `now`

### 1.1 Goal

A toolchain in which a user or an AI agent designs an algorithm as a versioned typed graph, sees and edits it as a
block diagram, compiles it to optimized native code (and wasm32), and gets generated checks with an evidence package
that is evaluated automatically (MD:5-18, D-53). The first release is an end-to-end MVP: graphical design,
compilation, execution and verification (D-53).

### 1.2 Scope of the first release (Part A)

In scope (D-10, D-50, D-53):
- REQ-01 to REQ-15 and NFR-01 to NFR-04.
- Language schema 0.1 with the operation set of D-27: i64 and bool, constants, arithmetic, comparisons, bool
  operators, call, br, condbr, ret, and loops built from back edges.
- A Rust core and CLI (D-07). The commands follow section 10 of the spec (D-15): `validate`, `render`, `compile`,
  `generate-tests`, `verify` and `evidence`. Added commands: `propose`, `diff` and `accept` (D-20), `run` (one case,
  D-67) and `measure` (REQ-15).
- Compilation targets `aarch64-apple-darwin`, `aarch64-linux-gnu`, `x86_64-pc-windows-msvc` (built and checked on a
  Windows x86_64 machine, linking with the MSVC Build Tools and Windows SDK installed on the user's machine, D-64) and
  `wasm32` (D-65), in an unoptimized and an optimized mode (REQ-08).
- A graphical IDE: a Tauri desktop app with a TypeScript UI (D-51, D-62) and a custom SVG editor (D-57). The Wasm
  core does validate and render in the webview (D-55). The native side does load, save, propose, compile, run, verify
  and the evidence view (D-67).
- The LLM agent behind one adapter, with recorded replies in tests (D-20). Which live provider: D-21 (open).

Out of scope (D-05, D-10, D-17, D-18, D-50, D-63, D-65, D-68):
- Building the Software Factory.
- Recursion and cyclic calls, dynamic memory, pointers, networking, I/O and floating point.
- A textual DSL (REQ-17), formal proof (REQ-16, WP-09) and the parser research.
- Other architectures (Linux and macOS x86_64, Windows ARM64) and cross-compiling to Windows.
- Blockly.
- Running wasm32 artifacts inside the IDE.
- A Windows or Linux release of the IDE (the Linux build is for tests only).
- An auto-updater.
- Runtime feature flags (D-09).

### 1.3 Demo scenario (section 12, MD:541-545)

1. On the Linux ARM64 worker and on the macOS ARM64 acceptance machine, a user prompts for sumTo and boundedSum. In
   tests, the reply is a recorded LLM reply (D-20, D-39).
2. The tool proposes a graph, a separate draft contract and a list of ambiguities. The ambiguities include sumTo's
   behaviour for n < 0 (F-06).
3. The diagram shows the loop, the branches, the calls and the value transfer from sumTo to minimum.
4. The user accepts the graph. Accepting the contract is a separate, explicit action. The core validates the model.
5. The model is compiled in both modes. `generate-tests --seed 42` produces a reproducible test set.
6. `verify` gives PASS for every mandatory check (D-26), and `evidence` confirms the package.
7. A copy of sumTo with an incorrect operand (body computes `add %s %i` instead of `add %s %nextI`) gives FAIL with a
   counterexample: input, expected value and actual value.
8. The same flow runs through the IDE: drawing, connecting (including one rejected connection), saving, prompting,
   compiling, running and viewing the evidence (D-59).

### 1.4 Reference scenarios

The spec's section 7a scenarios AC-01 to AC-08 (MD:476-485) are written **RS-01 to RS-08** here. This keeps them apart
from this document's criteria. Decisions that say "AC-01 to AC-08" mean RS-01 to RS-08.

| RS | Scenario (MD:478-485) | Criteria that prove it |
|---|---|---|
| RS-01 | Prompt for sumTo, domain 0..1,000,000: graph, diagram and separate draft contract | AC-44, AC-49 |
| RS-02 | sumTo(3) = 6 and sumTo(0) = 0 in both modes | AC-12, AC-26 |
| RS-03 | boundedSum(3, 4) = 4, and the diagram shows the value transfer | AC-12, AC-16, AC-26 |
| RS-04 | Incorrect operand in sumTo: FAIL with a counterexample against the formula | AC-33 |
| RS-05 | Branch argument of the wrong type: diagnostic with the block ID, compilation stops | AC-09, AC-27 |
| RS-06 | Division by zero: DivisionByZero | AC-13, AC-26 |
| RS-07 | A mandatory check times out or is not run: the aggregate is not PASS | AC-34 |
| RS-08 | The graph or artifact changes after verification: the old evidence is invalid | AC-40 |

### 1.5 Acceptance criteria — Part A (`now`)

Each criterion names its test tier:
- **T1**: `cargo test` or `pnpm test` in the Dev Container on Linux ARM64. This includes compiling and running Linux
  ARM64 artifacts with the pinned toolchain.
- **T2**: needs an environment beyond the unit run: the built binaries in scripted e2e tests, Playwright browsers, a
  display for tauri-driver, or a macOS ARM64 or Windows x86_64 machine.
- **T3**: a human eye or specific hardware.
- **T4**: human acceptance.

The row that owns each criterion is in brackets.

#### Foundation [001]

- **AC-01** (T1) The Cargo workspace has these crates: model, validate, render, interp, codegen, contract, testgen,
  verify, evidence, agent and cli (D-31). A layering test reads `cargo metadata` and fails on any of these:
  - model depends on another workspace crate;
  - interp depends on codegen, or codegen depends on interp;
  - contract depends on interp or codegen;
  - a crate other than cli or app depends on cli or app.
  The crates wasm (row 022) and app (row 024) are checked by the same test once they exist.
- **AC-02** (T1) `rust-toolchain.toml` pins one stable Rust version, and `Cargo.lock` is committed (D-29, D-30). In the
  Dev Container, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `cargo deny check`
  all pass (D-38, D-40). The Dev Container definition pins Rust, LLVM, clang and Node.js and holds WebKitGTK (D-46).
- **AC-03** (T1) The CLI output contract (section 5.3):
  - Every command writes exactly one JSON object to stdout, and it validates against `schemas/cli-output-0.1.schema.json`.
  - Logs go only to stderr. A test at the highest verbosity parses stdout as one object.
  - A usage error gives status `ERROR` with exit code 2.
  - `--version` reports the CLI version and the schema, semantics and ABI versions.
  The binary name is set in this row and written in the README.

#### Graph schema and semantics [002]

- **AC-04** (T1) `schemas/graph-0.1.schema.json` (section 5.1):
  - It accepts the graph of MD:96-318, stored as fixture `examples/sum.graph.json`.
  - i64 constants are decimal strings in [-9223372036854775808, 9223372036854775807] (D-24). A JSON number used as an
    i64 constant gives diagnostic `SCHEMA_INVALID` with the JSON pointer of the value.
  - Every operation outside D-27's set gives `SCHEMA_INVALID`.
  - A `SCHEMA_INVALID` result has status `FAIL` and exit code 1 (section 5.3).
- **AC-05** (T1) A graph, contract, test set, proposal or manifest whose `schemaVersion` is not supported is rejected
  before any other processing except the byte-size check of AC-06 (NFR-04, D-41; order in section 5.3). The diagnostic is `VERSION_UNSUPPORTED` and names the version found and
  the supported versions. The status is `ERROR` and the exit code 3.
- **AC-06** (T1) Inputs over the limits of section 10.1 are rejected with `LIMIT_EXCEEDED`, the limit and the measured
  value (D-40). The status is `ERROR` and the exit code 3 (section 5.3).
  - The byte size is checked before parsing.
  - The counts of functions, blocks, operations and parameters are checked after parsing and before validation.
- **AC-07** (T1) `docs/semantics-0.1.md` and `docs/abi-0.1.md` state the execution semantics of MD:73-79 and the ABI of
  section 5.4. A test compares the operation table in `docs/semantics-0.1.md` with the operation enum of the graph
  schema and fails on any difference.

#### Validator [003]

- **AC-08** (T1) `validate examples/sum.graph.json` gives status `PASS`, an empty `diagnostics` list and exit code 0.
- **AC-09** (T1) RS-05 (REQ-06, NFR-03). Fixture: in sumTo, block `body` passes a bool value to `loop`'s i64 parameter.
  `validate` gives:
  - status `FAIL` and exit code 1;
  - diagnostic `TYPE_MISMATCH` with `location.function = "sumTo"`, `location.block = "body"`, the element ID
    `sumTo/body/term/target/arg0` and the graph's `version`.
- **AC-10** (T1) One fixture per rule gives its stable code and element ID (REQ-06, REQ-03). The output is compared with
  a golden file. The rules and codes:
  - unknown identifier: `UNDEFINED_VALUE`
  - duplicate identifier: `DUPLICATE_ID`
  - a value used where it is not available on every path: `VALUE_NOT_AVAILABLE`
  - wrong argument count of a branch or call: `ARG_COUNT`
  - unknown callee: `UNKNOWN_CALLEE`
  - a call argument of the wrong type: `TYPE_MISMATCH`, e.g. a bool passed to minimum's `%a` inside boundedSum, at
    `boundedSum/entry/%bounded/arg0`
  - a direct or indirect cyclic call: `CYCLIC_CALL`
  - a missing entry block: `MISSING_ENTRY`
  - a non-bool condbr condition: `TYPE_MISMATCH`
  - a ret value of the wrong type: `TYPE_MISMATCH`
- **AC-11** (T1) Validation is deterministic and bounded:
  - Diagnostics are sorted by element ID and then by code. Two runs give byte-identical output (NFR-01).
  - A generated graph at every limit of section 10.1 validates in under 2 s on the Linux ARM64 worker.

#### Reference interpreter [004]

- **AC-12** (T1) The interp crate evaluates the reference graph (REQ-05, RS-02, RS-03):
  - sumTo(0) = 0, sumTo(1) = 1, sumTo(3) = 6 and sumTo(1000000) = 500000500000;
  - minimum(2, 5) = 2 and minimum(5, 2) = 2;
  - boundedSum(3, 4) = 4 and boundedSum(3, 10) = 6.
- **AC-13** (T1) A boundary table covers every D-27 operation (REQ-04, RS-06, MD:487):
  - add, sub, mul and neg at the i64 bounds give `ArithmeticOverflow`;
  - div and rem by 0 give `DivisionByZero`;
  - MIN / -1 and MIN % -1 give `ArithmeticOverflow`;
  - -7 / 2 = -3 and -7 % 2 = -1 (truncation toward zero);
  - comparisons and the bool operators match their truth tables.
- **AC-14** (T1) Control flow and errors (REQ-05, MD:76-78):
  - A division by zero in the branch that is not taken does not raise an error.
  - A callee's error is the caller's result. The interpreter's step trace shows that no operation of the caller ran
    after the failing call. Fixture: a callee computing MAX + 1.
  - Block arguments bind at the same time. Fixture: a swap loop.

#### Static render [005]

- **AC-15** (T1) `render <graph> --out <dir>` writes two kinds of output (REQ-02):
  - a layout JSON (`schemas/layout-0.1.schema.json`) with positions of functions, blocks, operations and edges;
  - one SVG per function and one call-graph SVG.
  In the SVG:
  - Every function, block, operation, control edge, data edge and call has an element with `data-element-id` equal
    to its element ID (section 5.2).
  - condbr edges are labelled `then` and `else`, with their arguments.
  - The loop back edge is labelled with the values it carries.
  Golden files for sumTo and minimum pass. Two runs give byte-identical files.
- **AC-16** (T1) RS-03, REQ-03. In the boundedSum SVG and the call-graph SVG, a test that parses the SVG finds:
  - the calls to sumTo and minimum;
  - a data edge from `boundedSum/entry/%sum` to `boundedSum/entry/%bounded/arg0`;
  - a data edge from parameter `%limit` to `boundedSum/entry/%bounded/arg1`.
  All graph text is written as escaped SVG text, never as markup.

#### Backend spike WP-08a [006]

- **AC-17** (T1) The seed corpus `corpus/` holds at least one graph per category (D-13): arithmetic expressions,
  branches, loops and function composition. It includes sumTo, minimum and boundedSum. Each graph has input cases with
  expected results that the interpreter (row 004) computes. A test checks the expected results against the
  interpreter.
- **AC-18** (T2) `docs/spike/backend-spike.md` covers LLVM (one pinned major) and Cranelift (one pinned version) on the
  corpus, on Linux ARM64. Per candidate it gives:
  - compile time and run time in both modes;
  - checked-arithmetic support for the D-27 overflow and division cases;
  - integration effort: added dependencies and build steps;
  - whether it emits x86_64 COFF and wasm32 objects.
  It states whether A-01 held, with its source, and A-06 when Cranelift is a candidate winner. It ends with one
  decision line: the chosen backend, or LLVM when the result is inconclusive (D-12). Codegen is behind a backend trait
  in the codegen crate.

#### Contract [007]

- **AC-19** (T1) `schemas/contract-0.1.schema.json` has these fields (REQ-09, MD:395-443): `schemaVersion`, `id`,
  `version`, `function`, typed inputs with `min` and `max` as decimal strings, `expect` (a status and a value
  expression, or a list of cases with a condition), and an optional `exhaustive` sub-domain. The MD:399-443 contract
  validates. If the contract's inputs do not match the graph function's signature, the diagnostic is
  `CONTRACT_SIGNATURE_MISMATCH` with the function ID.
- **AC-20** (T1) The contract evaluator uses arbitrary-precision integers (MD:386).
  - Operations: `int`, `var`, `add`, `sub`, `mul`, `neg`, `exactDiv`, `min`, `max`, and the comparisons and bool
    connectives used in conditions.
  - It gives sumTo's expected values 0, 1, 6 and 500000500000 for n = 0, 1, 3 and 1,000,000, without the graph or the
    interpreter. AC-01's layering test confirms that contract does not depend on interp or codegen.
  - `exactDiv` with a remainder gives `CONTRACT_INEXACT_DIV`.
  - An expected value outside i64 is a missing expected value for that case (MD:470).
- **AC-21** (T1) The reference contracts are in `examples/contracts/`. Each declares an exhaustive sub-domain of at most
  10,000 inputs (D-54):
  - sumTo: domain n 0..1,000,000; sub-domain n 0..1,000.
  - minimum: domain a, b any i64; sub-domain a, b -50..49.
  - boundedSum: domain n 0..1,000,000 and limit any i64; expected min(n(n+1)/2, limit); sub-domain n 0..99 and
    limit 0..99.
  The MD:388-393 cases are listed as reference cases.

#### Test generator [008]

- **AC-22** (T1) `generate-tests <graph> <contract> --seed 42 --out <file>` writes a test set (REQ-10,
  `schemas/test-set-0.1.schema.json`) with:
  - the seed, and the SHA-256 of the graph and of the contract;
  - cases with decimal-string inputs, the expected status and value from the contract, a source (`reference`,
    `boundary`, `random` or `coverage`) and links to the contract ID and the target element IDs;
  - coverage targets: every condbr edge, every loop back edge, every call, and every operation that can raise an error;
  - uncovered targets, each with a reason and the search bound (MD:384, D-26).
- **AC-23** (T1) The same graph, contract, seed and config give a byte-identical test set in two separate processes
  (NFR-01). Another seed changes the random cases and keeps the reference and boundary cases.
- **AC-24** (T1) Boundary cases include each input's domain min, min + 1, max - 1 and max, and the values 0, 1 and -1
  when they are in the domain. For sumTo, the set holds n = 0, 1, 3 and 1,000,000. sumTo's overflow target is
  reported as uncovered, with the reason `outside contract domain` and the bound (F-07).

#### Native compiler, Linux ARM64 [009]

- **AC-25** (T1) `compile <graph> --target aarch64-linux-gnu --opt 0|2 --out <dir>` (REQ-07, D-28) writes:
  - the object file;
  - an executable artifact: the generated functions linked with the host program of section 5.5;
  - `artifact.json`, which holds the target, the mode, the ABI version, the tool versions, the graph source path and
    the SHA-256 of the graph and the artifact.
  The JSON output lists the artifact paths. An unknown `--target` gives `ERROR` with the list of supported targets.
- **AC-26** (T1) `run <artifact-dir> <function-id> <arg>…` sends one case to the artifact through the runner and the
  case protocol (section 5.5), and returns the value or the status. On Linux it gives these results in both modes:
  - sumTo(3) = 6 and sumTo(0) = 0 (RS-02);
  - boundedSum(3, 4) = 4 (RS-03);
  - DivisionByZero for a division by zero (RS-06);
  - ArithmeticOverflow for MIN / -1.
- **AC-27** (T1) RS-05, REQ-06: `compile` on the AC-09 fixture returns the same diagnostic, status `FAIL` and exit code
  1, and writes no file to `--out`.
- **AC-28** (T1) REQ-08: on every case of the seed corpus, mode 0 and mode 2 give the same value or status, including
  the error cases, and both equal the interpreter. Code generation runs in a child worker process under the runner's
  codegen limits (section 10.1, NFR-02).

#### Sandboxed runner [010]

- **AC-29** (T1) The runner starts a child from an argument vector, never a shell. It gives the child a new empty
  temporary working folder, an environment with only the allowlisted variables, the wall-clock limits of section 10.1
  (a timer in the parent: `check_case_time_ms` per case, restarted when a case's answer line arrives, and
  `check_batch_time_ms` per child) and the memory limit of its kind of child (`RLIMIT_AS` on Linux:
  `artifact_memory_mib`, `interp_memory_mib` or `wasm_worker_memory_mib`). Test helper programs give these D-25
  results:
  - a sleeper: `UNKNOWN`, reason `TIMEOUT`;
  - an allocator that exits with the reserved out-of-memory exit code (section 5.5): `UNKNOWN`, reason `MEMORY_LIMIT`;
  - an abort or segfault: `FAIL`, reason `CRASH`;
  - unparseable output: `FAIL`, reason `BAD_OUTPUT`;
  - a missing binary: `NOT_RUN`, reason `NOT_STARTED`.
  The temporary folder is gone after every outcome.
- **AC-30** (T1) No network (D-40):
  - On Linux the child runs in a new user and network namespace when the kernel allows unprivileged user namespaces.
    A helper that connects to a TCP port the test opens on 127.0.0.1 fails.
  - Where the namespace is not available, the run records `networkIsolation: "by-construction"`.
  - Before a Linux ELF artifact runs, a check of its imported symbols fails when a symbol is outside the allowlist of
    section 5.5. The allowlist has no socket, connect or name-resolution function. The same check covers Mach-O in
    AC-55 and PE in AC-57. A wasm32 module has no imports (AC-51).
- **AC-31** (T1) On SIGINT or SIGTERM during a run, the CLI kills its children and removes its temporary folders
  within 2 s. Its JSON status is `ERROR` with exit code 130 (D-45). A timeout cleans up the same way. A partial result
  is never `PASS`.

#### Verify [011]

- **AC-32** (T1) `verify <artifact-dir> <test-set> --also <artifact-dir> --contract <contract> --out <evidence-dir>`
  runs on the correct sumTo, minimum and boundedSum, both modes and the AC-21 contracts. Every mandatory check of the
  default config is `PASS` (D-26), and so are the overall status and exit code 0. The mandatory checks:
  - `static-validation`
  - `generated-tests-opt0` and `generated-tests-opt2`
  - `differential-opt0` and `differential-opt2`
  - `opt-agreement`
  - `exhaustive-opt0` and `exhaustive-opt2`
  The coverage report lists covered and uncovered targets, and the uncovered ones do not fail.
- **AC-33** (T1) RS-04, REQ-11. Fixture: sumTo whose `%nextS` adds `%i` instead of `%nextI`.
  - `generated-tests-*` and `exhaustive-*` are `FAIL`. Each has a counterexample with the input, the expected value
    from the contract, the actual value, the function's element ID and the graph version (NFR-03).
  - `differential-*` is `PASS`: the interpreter of the same graph agrees.
  - Overall `FAIL`, exit code 1.
- **AC-34** (T1) RS-07, REQ-13, D-25. Each of these is not `PASS` overall, with exit code 1:
  - A config with `check_case_time_ms = 1000` and a fixture that loops forever in its domain: the check is `UNKNOWN`
    with reason `TIMEOUT`, and the overall status is `UNKNOWN`.
  - No `--also` artifact: the checks for the other mode and `opt-agreement` are `NOT_RUN`.
  - An empty test set: the `generated-tests-*` checks are `UNKNOWN`.
  - A mandatory check that started but wrote no result: `UNKNOWN` (MD:470).
- **AC-35** (T1) Exhaustive check (D-54):
  - With a declared sub-domain, it runs over every input of the sub-domain.
  - With none, it runs over the whole domain when the domain has at most `limits.exhaustive_max_inputs` inputs
    (default 10,000).
  - Otherwise the check is `NOT_APPLICABLE`, with the domain size and the limit, and the overall status can still be
    `PASS`.
  Aggregation: `FAIL` before `UNKNOWN` before `NOT_RUN`. `PASS` only when every mandatory check is `PASS`, or
  `NOT_APPLICABLE` for the exhaustive checks only.
- **AC-36** (T1) Differential check: a test-double artifact returns a wrong value for one case. `differential-opt0` is
  `FAIL` with the input, the interpreter's result and the native result. The interpreter runs as a child worker under
  the runner's interpreter limits (NFR-02).
- **AC-37** (T1) The same inputs and config give byte-identical check results and counterexamples on two runs (NFR-01,
  D-37), even when checks run in parallel. Timings are kept in a separate `timings` object, outside that comparison.
  A test set whose graph or contract hash does not match the artifact's or the contract's gives `ERROR`
  `STALE_TEST_SET` with exit code 3.
- **AC-86** (T1) The default limits of section 10.1 fit the section 12 sumTo run, with a margin (D-06, D-23, D-26).
  Fixture: the sumTo test set of `generate-tests --seed 42` (the reference, boundary, coverage and 1,000 random cases,
  n up to 1,000,000) and the exhaustive sub-domain n 0..1,000, against the release-built mode 0 and mode 2 Linux ARM64
  artifacts, with the default config and no override. The test asserts:
  - every check is `PASS`, and no case is `UNKNOWN`;
  - per child kind (artifact, interpreter worker), the largest time of one case is under a quarter of
    `check_case_time_ms` (2,500 ms), and the largest time of one child is under a quarter of `check_batch_time_ms`;
  - per child kind, the peak resident memory (`ru_maxrss` of the child) is under half of its memory limit;
  - the interpreter runs once per case, and both `differential-*` checks compare against that one result.
  The measured times and peaks are written in the manifest's `timings` object. The time and memory assertions run in
  the release profile (`cargo test --release -p verify --test limits_fit`, part of the gate); a debug build checks the
  statuses only. Sizing: 1,000 random n in 0..1,000,000 average about 500,000 loop iterations each, and one
  iteration of sumTo is five interpreter steps (`lt`, `condbr`, two `add`, `br`), so the largest case is 5,000,000
  steps and the whole set about 2.5e9 steps, split over children of `check_batch_cases` cases.

#### Evidence [012]

- **AC-38** (T1) `verify` writes `manifest.json` (`schemas/manifest-0.1.schema.json`, REQ-12, D-22). It holds:
  - the SHA-256 and path of the graph source, the contract, the test set and each artifact;
  - the tool versions (CLI, backend, rustc, linker, and wasmtime when used);
  - the target, the optimization settings, the seed and the case count;
  - coverage, and per-check results with expected and actual values;
  - the effective config, including the limits;
  - the schema, semantics and ABI versions;
  - the check logs, as files in the evidence folder with their hashes;
  - `networkIsolation`, and a reproduction command.
  The manifest validates against its schema. Paths are relative to the manifest's folder.
- **AC-39** (T1) Running the manifest's reproduction command for the AC-33 fixture in a fresh folder gives the same
  per-check statuses and counterexamples (REQ-12).
- **AC-40** (T1) RS-08, D-36. `evidence <manifest>` hashes every referenced file again.
  - All hashes match: `PASS`.
  - One byte of the graph source or of an artifact changed: `FAIL` with `EVIDENCE_STALE`, the file and both hashes.
  - A referenced file is missing: `UNKNOWN` with `EVIDENCE_FILE_MISSING`.

#### Change review [013]

- **AC-41** (T1) `diff <graph> <proposal>` (`schemas/proposal-0.1.schema.json`) reports graph changes and contract
  changes in two separate lists (REQ-14). Each list gives the added, removed and changed element IDs. It also gives the
  proposed graph's validation diagnostics.
- **AC-42** (T1) `accept <proposal> --graph <graph> [--contract <contract>] [--accept-contract]`:
  - It writes the proposed graph only when it validates, with `version` incremented and its SHA-256 in the output. An
    invalid graph writes nothing and gives status `FAIL`.
  - Without `--accept-contract`, the contract file is unchanged and the output has `pendingContractChange: true`. With
    the flag, the contract is written with `version` incremented.
  - When the proposal's base hash differs from the current graph's, nothing is written and the result is `ERROR`
    `STALE_BASE`.
- **AC-43** (T1) A proposal is untrusted (D-40). It is checked against the size limit and then its schema before any
  other processing (section 5.3):
  - an oversized proposal gives `ERROR` `LIMIT_EXCEEDED` with exit code 3;
  - an unknown field gives `FAIL` `SCHEMA_INVALID` with exit code 1.
  In both cases nothing is written.

#### Agent propose [014]

- **AC-44** (T1) RS-01, REQ-01. `propose --prompt-file <file> --replay <reply> --out <dir>` with the recorded reply for
  the MD:46-52 prompt writes:
  - a proposal whose graph validates;
  - a separate draft contract file;
  - an SVG diagram from `render`;
  - an ambiguity list.
  For every contract input whose domain is narrower than its type, the tool adds an ambiguity of kind
  `outside-domain`, unless the reply already names it. For sumTo this gives an entry naming `sumTo` and input `n`
  (D-20, F-06).
- **AC-45** (T1) A bad agent reply writes no proposal (D-20, D-40). Statuses follow section 5.3, as for every other
  untrusted input (AC-06, AC-43):
  - a reply over `max_input_bytes` is rejected before parsing: `ERROR` `LIMIT_EXCEEDED`, exit code 3;
  - a reply that fails the reply schema: `FAIL` `SCHEMA_INVALID`, exit code 1;
  - a reply whose graph does not validate: `FAIL` with the validator's diagnostics, exit code 1.
  In all three cases the raw reply and the prompt are kept in `--out` as evidence (D-08). With no provider configured
  and no `--replay`, the result is `ERROR` `LLM_NOT_CONFIGURED` with exit code 4.
- **AC-46** (T1) With `--graph <base>`, the proposal's list of changed element IDs is computed by the tool from the
  diff with the base, never taken from the reply (MD:54). `--record <dir>` stores the reply in the replay format.

#### LLM provider adapter [015] (waits for D-21)

- **AC-47** (T1) The adapter for the provider named in D-21 is tested against a local fake server that speaks that
  provider's API (D-35):
  - the timeout is 60 s per request;
  - at most 3 attempts, with backoff of 1 s and then 2 s, on HTTP 429 and 5xx;
  - no retry on other 4xx;
  - schema-constrained output.
  It logs `llm_request` and `llm_retry` with the provider, model, attempt, HTTP status and duration, and never the key
  or the prompt text.
- **AC-48** (T1) The API key is read only from the environment variable or the OS keychain (D-32). With the key set to
  a canary value, the canary appears in no stdout, stderr, log, manifest, proposal or recorded reply.

#### CLI end-to-end on Linux ARM64 [016]

- **AC-49** (T2) Scripted e2e tests against the built CLI on Linux ARM64 (D-39). They run with one command,
  `cargo test -p cli --release --test e2e`, which takes the native target from the host (`aarch64-linux-gnu`,
  `aarch64-apple-darwin` or `x86_64-pc-windows-msvc`) and writes a JUnit report to `target/e2e/report.xml` and the
  evidence packages to `target/e2e/evidence/`. The same command is the one AC-53, AC-54, AC-58, AC-79 and AC-80 run.
  - One test per scenario RS-01 to RS-08.
  - The section 12 run: `propose` with replay for sumTo and boundedSum, `accept`, `validate`, `render`, `compile` in
    both modes, `generate-tests --seed 42`, `verify`, `evidence`. It ends in an overall `PASS`, and the AC-33 mutant
    ends in `FAIL` with a counterexample.
  The test output and the evidence package are kept as completion evidence.
- **AC-50** (T2) In those tests, the stdout of every command validates against its output schema (D-42), and every exit
  code matches section 5.3.

#### wasm32 target [017]

- **AC-51** (T1) `compile --target wasm32` writes a core Wasm module with no imports (D-65). It exports `memory` and,
  per function, the section 5.4 wasm variant: i64 arguments, bool as i32, an i32 output pointer, and an i32 status.
  wasmparser's validator accepts the module.
- **AC-52** (T1) `verify` runs wasm32 artifacts in a pinned, embedded wasmtime. wasmtime runs inside a child worker
  under the runner's limits (D-40): `check_case_time_ms` and `check_batch_time_ms`, and `RLIMIT_AS` of
  `wasm_worker_memory_mib` (section 10.1). Inside the worker, an epoch time limit per case and a StoreLimits cap of
  `wasm_linear_memory_mib` on linear memory (D-65). The worker sets wasmtime's linear-memory reservation to
  `wasm_linear_memory_mib` and its guard region to at most 2 MiB, with explicit bounds checks, so that wasmtime does
  not make its default multi-GiB address reservation, which the address-space limit would refuse. Fixtures:
  - an endless loop: `UNKNOWN` `TIMEOUT`;
  - a hand-written module that grows memory past `wasm_linear_memory_mib`: `UNKNOWN` `MEMORY_LIMIT`;
  - a trap: `FAIL` `CRASH`;
  - the AC-86 sumTo run on the wasm32 artifacts of both modes, with the default config: every check `PASS`, the
    largest time of one case under 2,500 ms (including module compilation for the first case), and peak resident
    memory under half of `wasm_worker_memory_mib`, written in `timings`.
  `docs/assumptions.md` records whether A-05 held, with its source, and the wasmtime config keys that the pinned
  version uses for the reservation and the guard.
- **AC-53** (T2) The RS-01 to RS-08 scripted tests and the REQ-08 corpus agreement pass for `wasm32` on Linux ARM64,
  in both modes (D-39, D-65). This row adds them to the AC-49 suite, where they run on every host next to the native
  target.

#### macOS ARM64 target [018] (needs the macOS machine, D-47, D-48)

- **AC-54** (T2) On a macOS ARM64 machine, `compile --target aarch64-apple-darwin` writes Mach-O artifacts that run.
  The AC-49 command passes there: the RS-01 to RS-08 tests and the section 12 CLI run, in both modes (D-11, D-39). Its
  JUnit report and evidence packages are kept as completion evidence.
- **AC-55** (T2) On macOS ARM64, the AC-29 helpers give the same statuses. For memory, the row checks whether
  `RLIMIT_DATA` stops the allocator helper. If it does not, the runner samples the child's resident memory every
  100 ms and kills it above the limit, with `UNKNOWN` `MEMORY_LIMIT`. The mechanism that held is recorded in
  `docs/assumptions.md`. The AC-30 import check passes on Mach-O artifacts, and the manifest records
  `networkIsolation: "by-construction"`.

#### Windows x86_64 target [019] (needs the Windows machine with the MSVC Build Tools and Windows SDK, D-47, D-48, D-64)

- **AC-56** (T2) On a Windows x86_64 machine with the MSVC Build Tools and the Windows SDK installed (D-64):
  - The CLI builds for `x86_64-pc-windows-msvc`.
  - `compile --target x86_64-pc-windows-msvc` writes COFF objects and links PE artifacts with the MSVC linker
    (`link.exe`) and the Windows SDK import libraries found on that machine. How the CLI finds them is the architect's
    choice (D-64). `artifact.json` and the manifest record the linker's version as a tool version (AC-25, AC-38).
  - When `link.exe` or the SDK import libraries are not found (the test hides them from the CLI), the result is
    `ERROR` `LINKER_NOT_FOUND` with exit code 4, not a raw linker error. The message names the missing part, the
    prerequisite "MSVC Build Tools and Windows SDK" and the documentation page of AC-85.
  - Exports follow the Windows x64 variant of section 5.4.
- **AC-57** (T2) On Windows, the runner puts each child in a Job Object with `JOB_OBJECT_LIMIT_PROCESS_MEMORY` and
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. A parent timer calls `TerminateJobObject` for the wall-clock limit. The AC-29
  helpers give the same statuses. Ctrl-C kills the job and removes the temporary folders. The AC-30 import check
  passes on PE artifacts.
- **AC-58** (T2) The AC-49 command passes on the Windows x86_64 machine: the RS-01 to RS-08 tests and the section 12
  CLI run, in both modes. Its JUnit report and evidence packages are kept as completion evidence.
- **AC-85** (T1) `docs/install-windows.md` states the Windows prerequisite (D-64): the MSVC Build Tools (`link.exe`)
  and the Windows SDK must be installed on the user's machine, the CLI ships neither, and the user needs a suitable
  Visual Studio licence for the Build Tools (`knowledge/windows-msvc-linking.md`: the Build Tools alone require a
  Community, Professional or Enterprise licence, and Community is not free for proprietary enterprise use). The README
  links to it. A test checks that the page names `link.exe`, the Windows SDK and the Visual Studio licence, and that
  the `LINKER_NOT_FOUND` message of AC-56 names this page.

#### Performance report [020]

- **AC-59** (T2) `measure <corpus-dir> --target <t> --repeat 30 --out <dir>` runs on Linux ARM64 for
  `aarch64-linux-gnu` and `wasm32`, in both modes (REQ-15, D-14, D-65). The corpus has at least two programs per
  category. It writes a JSON report and a Markdown report with:
  - the platform: OS, CPU model and core count;
  - the tool versions, the config and the repetition count;
  - per program and mode: compile time, the median and p95 run time, and the artifact size;
  - the ratio to hand-written C with the same error semantics, compiled by the pinned clang for the same target.
  There is no pass or fail threshold. `PASS` means the report is complete.
- **AC-60** (T1) Before timing, each C reference program is run on the corpus cases and must give the expected results.
  On a mismatch the report is `FAIL` and names the program and the case.

#### IDE foundation [021]

- **AC-61** (T1) `ide/` holds a TypeScript project in strict mode (D-56, D-66) with these pinned:
  - pnpm, with a committed lockfile;
  - the Node.js LTS version;
  - Vite with no framework plugin;
  - ESLint, Prettier and Vitest.
  In the Dev Container, `pnpm install --frozen-lockfile`, `pnpm lint`, `pnpm format:check`, `pnpm test` and
  `pnpm build` pass.
- **AC-62** (T1) TypeScript types are generated from `schemas/*.schema.json` by a script (D-58). A test runs the
  generator again and fails on any difference. No type for a schema object is written by hand.

#### Browser core [022]

- **AC-63** (T1) model, validate and render build for `wasm32-unknown-unknown` (D-66). A source check fails if any of
  them uses `std::fs`, `std::process` or `std::net`. The `wasm` crate exposes `validate` and `render` through a pinned
  wasm-bindgen. `docs/assumptions.md` records whether A-02 held, with its source.
- **AC-64** (T1) A Vitest test loads the Wasm module and runs every validator and render golden fixture of rows 003
  and 005:
  - Wasm `validate` returns the same status and the same `diagnostics` list as the CLI.
  - Wasm `render` returns the same layout JSON and SVG, byte for byte.

#### SVG editor prototype [023]

- **AC-65** (T1) The prototype in `ide/src/editor/` draws sumTo, minimum and boundedSum from the browser core's layout
  JSON (D-13, D-57). Every function, block, operation, labelled control edge, data edge and call is an SVG element
  with `data-element-id`. A Vitest test (jsdom) checks:
  - that every element ID of the graph is present;
  - that no two block boxes overlap;
  - that back edges have their own CSS class.
  `docs/ide/editor-prototype.md` records the layout approach and its limits.

#### Tauri app shell [024]

- **AC-66** (T1) The `app` crate (D-62, D-67) registers the Tauri commands `open_project`, `load` and `save`. Rows 026
  and 027 add the others of section 5.6. Each command checks its input against its JSON Schema. Invalid input returns
  an error object with a code, and nothing else happens (D-61).
- **AC-67** (T1) `save` writes only inside the open project folder (D-58, D-61):
  - `../`, absolute paths and symlinks that leave the folder give `PATH_OUTSIDE_PROJECT`.
  - It validates the graph with the core, increments `version`, and returns the SHA-256.
  - An invalid graph is not written.
- **AC-68** (T1) A test reads `tauri.conf.json`, the capability files and `Cargo.toml` (D-61). It checks:
  - that only the app's own commands are allowed;
  - that no shell, fs or http plugin is a dependency;
  - that the CSP is `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'` and has no remote source;
  - that only bundled files are loaded.
  `docs/assumptions.md` records whether A-03 held. The app builds for Linux ARM64 in the Dev Container.

#### SVG editor editing [025]

- **AC-69** (T1) Vitest tests cover these editor actions (D-57, D-58): add a function, block or operation; connect a
  data edge (to an operation argument, a call argument or a block argument); connect a control edge; delete; edit a
  constant.
  - Each action becomes a proposed change, which the Wasm core validates before it is applied.
  - Diagnostics are shown on the element with their ID.
  - Undo and redo give back the earlier graph exactly.
- **AC-70** (T1) REQ-03 in the editor:
  - Connecting the result of the call to sumTo to minimum's first argument in boundedSum is accepted.
  - Connecting a bool value to minimum's argument is rejected. The graph stays unchanged, and `TYPE_MISMATCH` is shown
    at `boundedSum/entry/%bounded/arg0`.
- **AC-71** (T1) Every editing action works from the keyboard or the side panel (D-60): add block, connect, delete, save
  and accept a change. Tests drive them with keyboard events only. Saving calls `save` and shows the new version.

#### IDE agent panel [026]

- **AC-72** (T1) The app's `propose` command calls the agent crate. Tests use a recorded reply. The panel shows the
  graph changes, the contract changes and the ambiguities in separate lists (REQ-14, D-58):
  - The graph change applies only after the user accepts it.
  - Accepting the graph does not accept the contract, which needs its own accept action.
  - Both accept actions call the app's `accept` command (section 5.6), which calls the same agent-crate function as
    the CLI's `accept` (AC-42), writes inside the open project folder only (AC-67's path rule), and returns the CLI's
    `accept` output schema: the graph accept passes `acceptContract: false` and the output has
    `pendingContractChange: true`; the contract accept passes `acceptContract: true` and writes the contract with
    `version` incremented. A stale base gives `STALE_BASE` and writes nothing.
  - Agent text that holds markup is shown as literal text, and no element is created from it (D-61).
- **AC-73** (T1) A test sets the LLM key to a canary value and calls every command. The canary is in no response
  object and no webview-bound event (D-61).

#### IDE compile, run, verify and evidence [027]

- **AC-74** (T1) The app commands `generate_tests`, `compile`, `run`, `verify`, `read_evidence` and `cancel` (D-67):
  - They call the same core functions as the CLI, and a test finds no spawn of the CLI binary in the app crate.
  - They return the CLI's output schemas.
  - `generate_tests` takes the project's graph and accepted contract and a seed (default from `[testgen]`, 42 in the
    fixture project) and writes the test set inside the project folder. For the same inputs its file is
    byte-identical to the CLI's `generate-tests` output (AC-23).
  - `verify` takes the two artifact folders of `compile`, the test set of `generate_tests` and the accepted contract,
    and writes the evidence folder inside the project folder. Without a test set it returns `ERROR` with the code
    `TEST_SET_MISSING`, and the UI offers `generate_tests`.
  - The UI shows each check's status, the overall status and the counterexamples. Selecting a counterexample
    highlights its element ID.
- **AC-75** (T1) Long commands run off the UI thread. `cancel`, and closing the window, kill the child processes and
  remove the temporary folders within 2 s (D-45). The cancelled command's status is not `PASS`.

#### IDE end-to-end [028]

- **AC-76** (T2) Playwright, in Chromium and WebKit on Linux ARM64, runs against the Vite-built UI. The Tauri commands
  are replaced by a test double that calls the real core through the CLI, one CLI command per app command (`accept`
  to `accept`, `generate_tests` to `generate-tests`, and so on) (D-59). It runs section 12 for sumTo and boundedSum:
  - draw, connect (including the rejected connection of AC-70), edit and save;
  - prompt, with a recorded reply; accept the graph; accept the contract as a separate action;
  - generate the tests with seed 42; compile in mode 0 and mode 2; run one case (sumTo(3) = 6);
  - verify, and view the evidence with an overall `PASS`;
  - the AC-33 mutant shows `FAIL` with its counterexample, and selecting it highlights the element.
- **AC-77** (T2) A tauri-driver smoke test drives the real Linux ARM64 app: open a fixture project, load sumTo, see no
  diagnostics, save, and see the new version. `docs/assumptions.md` records whether A-04 held.
- **AC-78** (T2) An axe-core check in Playwright finds no WCAG 2.1 A or AA violations outside the diagram canvas, on
  the editor, the agent panel and the evidence view (D-60).

### 1.6 Acceptance criteria — Part B (`target`, before release)

#### Release acceptance [029] (needs D-47, D-48)

- **AC-79** (T2) On the release candidate, on the macOS ARM64 acceptance machine: the AC-49 command passes (the RS-01
  to RS-08 tests and the section 12 CLI run), and the REQ-15 report of AC-59 is produced for `aarch64-apple-darwin`
  (D-11, D-14). The JUnit report and the REQ-15 report are kept.
- **AC-80** (T2) On the release candidate, on the Windows x86_64 machine: the AC-49 command passes, and the REQ-15
  report is produced for `x86_64-pc-windows-msvc` (D-64). The JUnit report and the REQ-15 report are kept.
- **AC-81** (T3) The macOS ARM64 app of the release candidate is checked by hand on the acceptance machine (D-59), with
  `docs/release/macos-app-checklist.md`. The checklist has one numbered item per AC-76 step, each with its expected
  result (for example: "verify: overall `PASS`", "mutant: `FAIL`, with a counterexample that shows the input, the expected value and the actual value"), and a
  pass or fail box per item. The filled-in checklist, with the app version, the macOS version, the date and the
  checker's role, is kept as `docs/release/macos-app-checklist-<version>.md`. The criterion holds when every item is
  marked pass.
- **AC-82** (T4) The owner (D-01) accepts the section 12 demo, given on the release candidate (D-03; the date is
  open). The acceptance is kept as `docs/release/acceptance-<version>.md`: the version, the date, the decision
  (accepted or not) and any conditions, with links to the AC-79, AC-80 and AC-81 records.

#### Release packaging and signing [030] (needs D-48, D-69)

- **AC-83** (T2) The release has these assets, with a SHA-256 checksum file, at the place named in D-48 (D-43, D-68):
  - CLI binaries for `aarch64-apple-darwin`, `aarch64-linux-gnu` and `x86_64-pc-windows-msvc`;
  - the macOS app as a `.dmg`.
  The app's version equals the CLI's. A check lists the files in every asset and fails on any file from Microsoft
  (D-64): `link.exe`, any `.lib` import library, or a Microsoft runtime DLL such as `vcruntime140.dll`.
- **AC-84** (T2) The `.app` and the macOS CLI are signed with the Developer ID of D-69, and the app is notarized. On a
  clean macOS ARM64 machine, `codesign --verify --deep --strict` and `spctl --assess` accept them.

### 1.7 Traceability

| Source | Criteria |
|---|---|
| REQ-01 | AC-44, AC-45, AC-46, AC-47, AC-72 |
| REQ-02 | AC-15, AC-16, AC-65 |
| REQ-03 | AC-10, AC-16, AC-70 |
| REQ-04 | AC-04, AC-13 |
| REQ-05 | AC-12, AC-14 |
| REQ-06 | AC-08, AC-09, AC-10, AC-27 |
| REQ-07 | AC-25, AC-26, AC-51, AC-54, AC-56, AC-85 |
| REQ-08 | AC-28, AC-53, AC-54, AC-58 |
| REQ-09 | AC-19, AC-20, AC-21 |
| REQ-10 | AC-22, AC-23, AC-24 |
| REQ-11 | AC-33, AC-36 |
| REQ-12 | AC-38, AC-39 |
| REQ-13 | AC-32, AC-34, AC-35, AC-86 |
| REQ-14 | AC-03, AC-41, AC-42, AC-43, AC-45, AC-50, AC-72, AC-74, AC-76 |
| REQ-15 | AC-59, AC-60, AC-79, AC-80 |
| NFR-01 | AC-11, AC-23, AC-37 |
| NFR-02 | AC-06, AC-28, AC-29, AC-30, AC-36, AC-52, AC-55, AC-57, AC-86 |
| NFR-03 | AC-09, AC-10, AC-33 |
| NFR-04 | AC-05, AC-07 |
| D-64 (Windows build, linking, prerequisite) | AC-56, AC-57, AC-58, AC-80, AC-83, AC-85 |
| A-01, A-06 | AC-18 |
| A-02 / A-03 / A-04 / A-05 | AC-63 / AC-68 / AC-77 / AC-52 |

D-53 coverage:

| D-53 item | Rows |
|---|---|
| Graphical IDE: draw, connect, edit, save | 023, 024, 025 |
| Agents design and modify diagrams by prompt | 013, 014, 015, 026 |
| One shared, versioned graph model | 002, 022 |
| Arithmetic, comparisons, conditions, loops, functions | 002, 003, 004, 009 |
| Optimized native binaries and WebAssembly for the 4 targets | 006, 009, 017, 018, 019 |
| Rust core, TypeScript IDE | 001, 021 |
| Test generation from contracts and structure | 007, 008 |
| Reproducible evidence with expected and actual results and status | 011, 012 |
| Markdown specs and work items | this file and `.factory9/roadmap/` |

## 2. Constraints — `now`

| Constraint | Source |
|---|---|
| The core and CLI are Rust stable, pinned in `rust-toolchain.toml`; the IDE is TypeScript | D-07, D-29, D-51 |
| No server, no hosting, no database; all state is files addressed by SHA-256 | D-04, D-36, D-41 |
| The only network call is the LLM adapter | D-35 |
| The JSON graph is the only authoritative form; there is no textual DSL | D-17 |
| The factory workers are Linux aarch64; macOS and Windows checks need client machines | intake review, `uname -sm`; D-11, D-64 |
| No pass or fail performance threshold in the first release | D-14 |
| Specs and roadmap rows are Markdown, and each row names criteria, tests and completion evidence | D-52 |
| Command names follow section 10 until the factory conventions arrive | D-15, D-16 (open) |

## 3. Context and scope — `now`

```text
 User ──prompt/edit──▶ Desktop IDE (Tauri, macOS ARM64)            Software Factory pipeline (D-05, D-16)
                        │ webview: TS UI + Wasm core (validate,          │ runs CLI, reads one JSON object
                        │          render)                               ▼ per command + exit code
                        └ native side: app crate ─┐            CLI (cli crate), 3 native builds
                                                  ▼                      │
                                    Core crates (model … evidence) ◀─────┘
                                       │            │             │
                        LLM provider (D-21, HTTPS)  │     system linker / LLVM (local tools, arg vectors)
                                                    ▼
                         Child processes: codegen worker, interpreter worker, artifacts, wasmtime worker
                         (time and memory limits, no network)
                                                    │
                         Files in the caller's folder: graph, contract, test set, artifacts, manifest
```

| Neighbour | Interface | Notes |
|---|---|---|
| User | IDE, or the CLI in a terminal | No accounts. A single local user (D-02) |
| Software Factory | CLI: one JSON object on stdout, documented exit codes, logs on stderr | D-15. Who wires it: D-16 (open) |
| LLM provider | HTTPS from the agent crate only, with the key from the environment or keychain | D-20, D-21 (open), D-32, D-35 |
| System linker, LLVM, Windows SDK | Child processes with argument vectors, versions recorded | D-35. Windows: the MSVC Build Tools (`link.exe`) and Windows SDK installed by the user, never shipped (D-64) |
| File system | The caller's folders; the IDE is limited to the open project folder | D-04, D-58, D-61 |

## 4. Solution strategy — `now`

- **One model.** A versioned JSON graph (schema 0.1) is the single source of truth. The CLI, the agent and the IDE
  change it only through validated changes (D-19, D-53, D-58).
- **One core, three front ends.**
  - The core crates are linked into the CLI and into the Tauri app's native side (D-67).
  - model, validate and render are also built to Wasm for the webview (D-55, D-66).
  - There is no shelling out between them.
- **Correctness by independent comparison** (D-26):
  - The contract evaluator (arbitrary precision) checks intent.
  - The reference interpreter checks translation.
  - Mode 0 against mode 2 checks the optimizer.
  - Exhaustive runs cover small domains.
- **Backend chosen by measurement** (D-12, D-13). Row 006 measures LLVM and Cranelift. Codegen is behind a backend
  trait, and wasm32 may need its own emitter.
- **Untrusted by default.** Every graph, contract, proposal and agent reply is checked against its schema and size
  limits first (D-40). Everything that executes runs in a limited child process.
- **Evidence over claims.** Every verify run writes a manifest with hashes, versions, the config, the seed and a
  reproduction command (D-22). Any changed hash makes it stale (D-36).

## 5. Building block view — `now`

### 5.0 Crates and folders (D-31, D-66, D-67)

| Block | Responsibility | May depend on |
|---|---|---|
| `model` | Graph, contract, test-set, proposal, manifest and layout types; schema-version and size-limit checks | none |
| `validate` | Rules of REQ-06 and diagnostics (section 5.2) | model |
| `render` | Layout JSON and SVG | model |
| `interp` | Reference interpreter, and its worker entry (case protocol) | model |
| `codegen` | Backend trait, backend (D-12), ABI, host program, linking per target | model, validate |
| `contract` | Contract evaluator (arbitrary precision) and signature check | model |
| `testgen` | Seeded case generation, coverage targets | model, validate, contract |
| `verify` | Runner (limits, statuses), checks, aggregation, wasmtime worker | model, interp, contract, testgen |
| `evidence` | Manifest writer, `evidence` re-hash, reproduction command | model, verify |
| `agent` | Proposal, diff and accept; LLM adapter trait, replay and record; the provider adapter (D-21) | model, validate, render, contract |
| `cli` | Commands, JSON output, exit codes, worker modes | all of the above |
| `wasm` | wasm-bindgen exports of validate and render | model, validate, render |
| `app` | Tauri native side and commands (section 5.6) | all core crates, not cli |
| `ide/` | TypeScript UI, custom SVG editor, generated types | `wasm` (built), app commands |
| `schemas/` | Versioned JSON Schemas (D-42) | — |
| `corpus/`, `examples/`, `docs/` | Reference corpus, C references, fixtures, semantics, ABI, assumptions, spike | — |

### 5.1 Graph schema 0.1 (shared contract, D-24, D-27, D-42)

- Top level: `schemaVersion: "0.1"`, an optional `version` (an integer of at least 1, read as 1 when absent; `accept`
  and `save` increment it), and `functions[]`.
- A function has `id`, `params[]` (`id`, `type`), `result` and `entry`. A block has `id`, `params[]`, `ops[]` and
  `term`. The shapes are those of MD:96-318.
- Identifiers:
  - Function and block IDs match `^[A-Za-z_][A-Za-z0-9_]{0,63}$`.
  - Value IDs match `^%[A-Za-z_][A-Za-z0-9_]{0,63}$` and are unique within their function.
- An operand is a value ID, `{"i64": "<decimal>"}` or `{"bool": true|false}`.
- Operations: `add`, `sub`, `mul`, `div`, `rem`, `neg`, `eq`, `ne`, `lt`, `le`, `gt`, `ge`, `not`, `and`, `or`,
  `xor` and `call` (with `callee`).
- Terminators: `br` (`target`, `args`), `condbr` (`condition`, `then`, `else`) and `ret` (`value`).

### 5.2 Element IDs and diagnostics (D-34, NFR-03)

- An element ID is a path:
  - `<function>`, `<function>/<block>` or `<function>/<block>/<value-id>`;
  - `<function>/<block>/term`, and `…/term/then`, `…/term/else` or `…/term/target` for the edges;
  - `…/argN` for the N-th argument of an operation or edge;
  - `<function>/param/<value-id>` for parameters.
  The SVG, the layout, the diagnostics and the counterexamples all use these paths.
- A diagnostic is `{code, severity, message, elementId, location: {function, block}, graphVersion, jsonPointer}`.
  The codes are stable, upper snake case, and listed in `docs/diagnostics.md`. The codes named in this spec are a
  minimum.

### 5.3 CLI output and exit codes (D-15, D-34)

- Every command prints one JSON object: `{schemaVersion, command, status, diagnostics[], artifacts[{kind, path,
  sha256}], result}`. `result` is specific to the command, and each command has its own schema under `schemas/cli/`.
- Command status: `PASS`, `FAIL`, `UNKNOWN`, `NOT_RUN` or `ERROR`. A check status can also be `NOT_APPLICABLE`
  (exhaustive checks only, D-54).

| Exit | Meaning |
|---|---|
| 0 | The command finished with status `PASS` |
| 1 | The command finished with status `FAIL`, `UNKNOWN` or `NOT_RUN`. This includes validation diagnostics |
| 2 | Usage error (flags, arguments) |
| 3 | Input rejected before processing, with status `ERROR`: `VERSION_UNSUPPORTED`, `LIMIT_EXCEEDED`, `STALE_TEST_SET`, `STALE_BASE`, a path outside the project |
| 4 | Tool or environment error: `LINKER_NOT_FOUND`, `LLM_NOT_CONFIGURED`, the LLM unreachable after retries, I/O error |
| 130 | Interrupted (SIGINT, SIGTERM or Ctrl-C). The status is `ERROR` and never `PASS` |

One rule for untrusted input (graph, contract, test set, proposal, agent reply), in this order:
1. Byte size over `max_input_bytes`: status `ERROR`, `LIMIT_EXCEEDED`, exit 3. Nothing is parsed.
2. `schemaVersion` not supported: status `ERROR`, `VERSION_UNSUPPORTED`, exit 3.
3. Schema violation: status `FAIL`, `SCHEMA_INVALID` with the JSON pointer, exit 1. It is a diagnostic of the
   content, like a validation diagnostic.
4. Counts over `max_functions`, `max_blocks`, `max_ops` or `max_params`: status `ERROR`, `LIMIT_EXCEEDED`, exit 3.
5. Validation diagnostics: status `FAIL`, exit 1.

### 5.4 Export ABI 0.1 (D-28, D-64, D-65)

- Native targets: each function `f` is exported as the C symbol `f_<id>`:
  `int32_t f_<id>(<args>, <result>* out)`. i64 maps to `int64_t` and bool to `uint8_t` (0 or 1).
- Status codes: `0` OK, `1` ArithmeticOverflow, `2` DivisionByZero. `*out` is written only on status 0.
- Windows x86_64 uses the same shape under the Windows x64 calling convention.
- wasm32: the export is named `f_<id>`. It takes i64 parameters (bool as i32) and an i32 output pointer into the
  exported `memory`, and returns an i32 status. The module has no imports.

### 5.5 Case protocol 0.1, host program and runner (D-25, D-28, D-40)

- The generated host program, the interpreter worker and the wasmtime worker all speak the same line protocol.
  - stdin: one case per line, `<function-id> <arg>…`. Arguments are decimal i64 values, or `true` or `false`.
  - stdout: exactly one line per case, in order: `OK <value>`, `ERR ArithmeticOverflow` or `ERR DivisionByZero`.
- Any other line, or a missing line, is `BAD_OUTPUT`.
- Exit code 86 is reserved for "out of memory". The workers and the host program exit with it when an allocation fails.
- Batches: the runner splits a check's cases into children of at most `check_batch_cases` cases. The per-case timer
  (`check_case_time_ms`) starts when the batch is written to stdin, which includes the worker's start and, for the
  wasmtime worker, the module's compilation, and restarts at every answer line. `check_batch_time_ms` bounds the whole
  child.
- The runner's batch result:
  - When a batch times out (either timer), cases already answered keep their results, and the rest are `UNKNOWN`
    `TIMEOUT`.
  - Statuses follow D-25, with the reasons `TIMEOUT`, `MEMORY_LIMIT`, `CRASH`, `BAD_OUTPUT` and `NOT_STARTED`.
- Import allowlist of a native artifact: only the OS functions the host program needs to read stdin, write stdout,
  allocate its fixed buffers and exit. It is listed per target in `docs/abi-0.1.md`, and it has no socket, connect or
  name-resolution function.

### 5.6 Tauri commands (D-62, D-67)

`open_project`, `load`, `save`, `propose`, `accept`, `generate_tests`, `compile`, `run`, `verify`, `read_evidence` and
`cancel`.
- Each takes and returns JSON that matches the schemas under `schemas/` (the CLI output schemas for accept,
  generate-tests, compile, run, verify and evidence).
- `accept` and `generate_tests` are added to D-67's list because D-59's IDE scenario needs an accepted contract and a
  test set before `verify` (section 9). Every file they write is inside the open project folder.
- `run` runs one case through the case protocol.
- Long commands return a job ID that `cancel` accepts.

### 5.7 Contract 0.1, test set 0.1, proposal 0.1, manifest 0.1, layout 0.1

Their required fields are stated in AC-19, AC-22, AC-41/AC-44, AC-38 and AC-15. Each carries `schemaVersion`. A test
set and a manifest carry the SHA-256 of what they were made from.

## 6. Runtime view — `now`

**Section 12 through the CLI**:
1. `propose --replay` writes a proposal and a draft contract.
2. `diff` shows the graph and contract changes.
3. `accept --accept-contract` writes the graph and the contract with versions incremented.
4. `validate` gives `PASS`.
5. `render` writes the SVG.
6. `compile --opt 0` and `compile --opt 2` each write an artifact folder. Code generation runs in a worker child.
7. `generate-tests --seed 42` writes the test set.
8. `verify` runs these, each check batch in a limited child:
   - static validation;
   - the generated tests against both artifacts;
   - the interpreter worker against both artifacts;
   - mode agreement;
   - the exhaustive sub-domain.
   It aggregates the results and writes `manifest.json`.
9. `evidence manifest.json` gives `PASS`.

**Edit in the IDE**: a gesture in the SVG editor becomes a proposed change. The Wasm `validate` checks it. If it is
valid, it is applied to state with undo. `save` validates again natively, increments `version` and returns the hash.

**Cancel**: on SIGINT, the `cancel` command or closing the window, the job's children are killed, the temporary
folders are removed and the status is `ERROR` (D-45).

## 7. Deployment view

### 7.1 Environments — `now`

- Local development: native tools, plus the Dev Container for Linux ARM64 (D-46).
- The factory workers run T1 and the Linux T2 tests in the Dev Container.
- The macOS ARM64 machine and the Windows x86_64 machine run rows 018, 019 and 029. The Windows machine has the MSVC
  Build Tools and the Windows SDK installed (D-64). Which machines: D-48 (open).
- There is no CI file until D-47 is answered.

### 7.2 Release — `target`

- Versioned release assets: CLI binaries for three targets, and the macOS app as a signed and notarized `.dmg` (D-43,
  D-68, D-69).
- Where they are published: D-48 (open).
- There is no auto-updater, and the app's version equals the CLI's (D-68).
- Criteria: AC-79 to AC-84.

## 8. Cross-cutting concepts — `now`

Each rule names its decision, and a reviewer checks the code against it.

| Topic | Rule |
|---|---|
| Framework | clap for the CLI, serde and serde_json for the schemas, the backend per row 006. IDE: plain TypeScript, Vite, no UI framework, custom SVG editor, no Blockly (D-29, D-56, D-57, D-63, D-66) |
| Layout | The crates and layering of section 5.0. `ide/` is a top-level folder. AC-01's test enforces the layering (D-31) |
| Config | CLI flags, plus an optional `toolchain.toml` in the project folder with the tables `[checks]`, `[limits]`, `[testgen]`, `[target]`, `[llm]` and `[measure]`. The defaults are in section 10.1. The effective config is written into the manifest. Only the LLM key comes from the environment or keychain, and it is never logged (D-32) |
| Logs | `tracing` to stderr, with a `-v` or `-q` verbosity flag; there is no log on stdout. Events: `command_started`, `command_finished` (status, exit code, duration_ms), `input_rejected` (code, file), `check_finished` (check, status, cases, duration_ms), `child_stopped` (reason, duration_ms), `llm_request` and `llm_retry` (provider, model, attempt, http status, duration_ms). Never logged: the key, the prompt text, file contents. Check logs are stored in the evidence folder (D-33) |
| Errors | Typed errors per crate (thiserror), mapped to the codes of section 5.2 and the exit codes of section 5.3. ArithmeticOverflow and DivisionByZero are values, not tool errors (D-34) |
| Outside calls | LLM: a 60 s timeout, at most 3 attempts with 1 s and 2 s backoff on 429 and 5xx, replay and record. Local tools: argument vectors only, never a shell, with their versions recorded (D-35). Windows: the user's installed `link.exe` and Windows SDK; a missing one gives `LINKER_NOT_FOUND`, never a raw linker error (D-64) |
| State | Files only, with SHA-256. Any changed hash makes the evidence stale (D-36) |
| Concurrency | One process per command. Check batches may run in parallel child processes. Results are sorted by check ID and case index before they are written (D-37) |
| Tests and build | `cargo build`, `cargo test`, golden files for diagnostics and rendering, seeded property tests of the interpreter against native code, clippy and rustfmt as gates. IDE: Vitest and Playwright, plus a tauri-driver smoke test (D-38, D-59) |
| e2e | Scripted CLI tests against the built binary for RS-01 to RS-08 and section 12, on Linux ARM64 in the factory and on macOS and Windows before release. They use replayed LLM replies. A live LLM run is outside the gate (D-39) |
| Security baseline | Schema and size checks before processing. Limited child processes with no network. No shell. No secrets in logs or manifests. cargo-deny in the gates. The Tauri rules of D-61. The STRIDE table below (D-40) |
| Database and migrations | None. Every schema is versioned, and unsupported versions are rejected (exit 3). No migration in 0.1 (D-41) |
| Deploy target | Release assets only, with no server. Environments: local and CI (D-43) |
| Observability | No telemetry. Evidence: the manifest, timings and check logs, plus the stderr logs (D-44) |
| Start and stop | Each command exits with a documented code. On timeout, SIGINT, `cancel` or closing the window: kill the children, remove the temporary folders within 2 s, never `PASS` (D-45) |
| Local development | rustup with the pinned toolchain, the pinned LLVM and clang, the pinned Node.js LTS with pnpm, and the Dev Container with WebKitGTK (D-46) |
| Dependencies | `Cargo.lock` and `pnpm-lock.yaml` committed. One backend version. wasmtime, wasm-bindgen and Tauri pinned. Every tool version in the manifest (D-30). No file from Microsoft (linker, import library, runtime file) in the repository or the release assets (D-64) |
| API contract | JSON Schemas under `schemas/`. CLI tests and app tests validate their outputs against them. TypeScript types are generated from them (D-42, D-58) |
| CI system | Open (D-47). The gates are commands that any CI can run: `cargo fmt --check`, `cargo clippy`, `cargo test`, `cargo deny check`, and in `ide/`, `pnpm lint`, `pnpm format:check`, `pnpm test` and `pnpm build` |
| Webview | WKWebView on macOS, WebKitGTK on Linux, only features both support. Keyboard or side-panel paths for every edit. WCAG 2.1 AA outside the canvas (D-60) |

**Personal data and retention (D-08).** The toolchain processes no personal data by design. A prompt is free text and
leaves the machine when it is sent to the LLM provider.
- The documentation tells users not to put personal data in prompts. The tool does not enforce this.
- Prompts, replies, evidence and logs are files the caller keeps and deletes. The tool deletes only its own temporary
  folders.
- A work item that stores prompts names this as an NFR.

**Release strategy (D-09).** There are no runtime feature flags. Unfinished features stay out of the release.
Versions are the CLI version and the schema, semantics and ABI versions. No Part A feature uses an experimental
switch, so there is no row for a flag mechanism.

**Threats (STRIDE over what Part A adds, owasp-asvs).**

| Threat | Mitigation | Check |
|---|---|---|
| Tampering, denial of service: a crafted graph, proposal or reply exhausts memory or time | Size limits before parsing; validate and render bounded; execution in limited children (A06; V2) | AC-06, AC-11, AC-29, AC-43, AC-45 |
| Elevation of privilege: generated code or input reaches a shell or the network | Argument vectors only; no network by namespace or by construction (A05; V1) | AC-29, AC-30, AC-55, AC-57 |
| Tampering: an IDE command writes outside the project | Path confinement after resolving symlinks (A01; V5) | AC-67 |
| Elevation of privilege: webview content reaches the native side | Bundled content only, own commands only, strict CSP, text not markup (A02, A05; V3) | AC-68, AC-72, AC-16 |
| Information disclosure: the LLM key leaks | Native side only, never logged or stored (A04; V14, V16) | AC-48, AC-73 |
| Repudiation: evidence altered after the run | Hashes of every input and artifact; `evidence` re-hash (A08) | AC-40 |
| Supply chain | Lockfiles, cargo-deny, pinned tools (A03) | AC-02, AC-61 |

**Test strategy.**
- T1 covers every crate and the IDE units in the Dev Container.
- T2 covers the scripted CLI e2e (rows 016, 017), Playwright and tauri-driver (028), the performance report (020),
  and the machine runs on macOS and Windows (018, 019, 029).
- T3 is the hand check of the macOS app (AC-81). T4 is the owner's acceptance (AC-82).
- Each row's completion evidence is its test output, plus the evidence package or report the row names (D-52).
- Load tests: none, because there is no performance budget (D-06, D-14). Row 020 measures and does not gate.

## 9. Architecture decisions — `now`

The decisions are D-01 to D-69 in `.factory9/decisions/`. Choices made in this spec, within the room the decisions
give:

| Choice | Within |
|---|---|
| The default limits of section 10.1, including `exhaustive_max_inputs = 10000` | D-23, D-32, D-54 (the architect sets the limit), D-06 (thousands of cases) |
| Exit codes, status `ERROR`, check status `NOT_APPLICABLE` | D-15, D-34, D-54 |
| Element-ID paths; the `version` field on the graph and the contract | D-34, D-58, NFR-03 |
| Case protocol, reserved exit code 86, symbol prefix `f_` | D-25, D-28 |
| The interpreter, codegen and wasmtime run in child workers | D-23 (limits for untrusted graph processing), D-40 (children); this reconciles D-65's embedded wasmtime with D-40 |
| No network on macOS and Windows by construction (import allowlist); on Linux, by network namespace | D-40, D-64 (OS mechanism set by the architect), the research on process limits |
| The tool adds an `outside-domain` ambiguity for every narrowed contract input | D-20, F-06 |
| The layout JSON from the render crate drives both the CLI SVG and the IDE editor | D-55 (render runs in the webview), D-57 |
| `measure` command for REQ-15 | D-14, D-15 |
| A time limit per case plus a ceiling per child, and a memory limit per kind of child (section 10.1); the wasmtime worker makes no multi-GiB reservation | D-23 (time and memory limits), D-40, D-65; sized for the AC-86 run |
| Tauri commands `accept` and `generate_tests` added to D-67's list | D-59 (the IDE scenario reaches verify and evidence), D-67 (architect owns the command set), D-20 (separate contract acceptance) |
| One status rule for rejected input (section 5.3) | D-34, D-40 |
| One e2e command with a JUnit report on every host | D-39 |

## 10. Quality requirements — `now`

### 10.1 Default limits (config `[limits]`, recorded in the manifest)

| Key | Default | Applies to |
|---|---|---|
| `max_input_bytes` | 1 MiB (16 MiB for test sets) | graph, contract, proposal, agent reply |
| `max_functions` / `max_blocks` / `max_ops` / `max_params` | 256 / 256 per function / 1,024 per block / 16 | graph (D-06: 3 functions with at most 4 blocks in the examples) |
| `check_case_time_ms` | 10,000 | one case in any child (artifact, interpreter worker, wasmtime worker); restarts at each answer line (section 5.5) |
| `check_batch_time_ms` / `check_batch_cases` | 600,000 / 100 | one child: its wall-clock ceiling and its number of cases |
| `artifact_memory_mib` | 256 | `RLIMIT_AS` of a native artifact (host program with fixed buffers) |
| `interp_memory_mib` | 1,024 | `RLIMIT_AS` of the interpreter worker (the CLI binary in worker mode, single-threaded; the binary may link the backend of D-12, so its mapped size is larger than the host program's) |
| `wasm_worker_memory_mib` / `wasm_linear_memory_mib` | 1,024 / 64 | `RLIMIT_AS` of the wasmtime worker / StoreLimits cap and reservation of one linear memory (AC-52) |
| `codegen_time_ms` / `codegen_memory_mib` | 60,000 / 2,048 | the codegen worker |
| `max_child_output_bytes` | 16 MiB | captured stdout and stderr |
| `exhaustive_max_inputs` | 10,000 | D-54 |
| `testgen.random_cases` | 1,000 | D-06 |
| `measure.repetitions` | 30 | REQ-15 |
| `llm.timeout_ms` / `llm.max_attempts` | 60,000 / 3 | D-35 |

### 10.2 Quality scenarios

| Quality | Measure | Criteria |
|---|---|---|
| Reproducibility | Same inputs, seed and config give byte-identical test sets and check results | AC-23, AC-37, AC-39 |
| Isolation | Every execution is limited, and cancel cleans up within 2 s | AC-29, AC-31, AC-75 |
| Fit of the limits | The default limits run the 1,000-case sumTo set with every case under a quarter of the case limit and peak memory under half of the memory limit | AC-52, AC-86 |
| Responsiveness of the editor | validate at the size limits in under 2 s | AC-11 |
| Traceability | Every diagnostic and counterexample has an element ID and the graph version | AC-09, AC-33 |
| Versioning | Unsupported versions are rejected with exit 3 before processing | AC-05 |
| Performance | Reported, not gated. No latency budget (D-06, D-14) | AC-59, AC-60 |
| Accessibility | WCAG 2.1 AA outside the canvas | AC-71, AC-78 |

## 11. Risks and technical debt — `now`

| Risk | Effect | Handling |
|---|---|---|
| The factory workers had no Rust, LLVM or Docker at intake | No row after 001 can be tested | Row 001 delivers the Dev Container. The factory must run it on the workers |
| The macOS memory limit (`RLIMIT_DATA`) may not be enforced; no supported macOS network block | NFR-02 is weaker on macOS | Row 018 measures, with the polling fallback. No network by construction |
| Windows users need the MSVC Build Tools, the Windows SDK and a suitable Visual Studio licence | Without them the Windows CLI cannot link artifacts | Decided by the owner (D-64): the licence is the user's responsibility. AC-85 documents it, AC-56 gives `LINKER_NOT_FOUND`. Whether the CLI binary links the C runtime statically or relies on the runtime on the user's machine is the architect's choice; either way no Microsoft file ships (AC-83) |
| A-01 or A-06 fails (no wasm32 or COFF path) | The backend choice or the wasm32 emitter changes | Row 006 reports, and D-12 or D-65 is revisited |
| Client facts late (D-21, D-47, D-48, D-69) | Rows 015, 018, 019, 029 and 030 wait | Rows are ordered so that the Linux and wasm32 path finishes first |
| The custom SVG editor's layout and editing are project code | IDE rows grow | The prototype row 023 comes first (D-13) |
| `tauri-driver` may not run headless in the worker | AC-77 needs a virtual display | Row 028 records A-04 |

## 12. Glossary — `now`

| Term | Meaning |
|---|---|
| RS-01 … RS-08 | The spec's reference scenarios AC-01 … AC-08 (MD:476-485) |
| Mode 0, mode 2 | Unoptimized and optimized compilation (`--opt 0`, `--opt 2`), REQ-08 |
| Mandatory check | A check listed in `[checks].mandatory`. Default: the D-26 list (AC-32) |
| `NOT_APPLICABLE` | An exhaustive check whose domain is over the limit and has no declared sub-domain (D-54) |
| Case protocol | The line protocol between the runner and the host program or the workers (section 5.5) |
| Element ID | The path that names a graph element (section 5.2) |
| Evidence package | The evidence folder: `manifest.json`, check logs and the reports |
| Stale | Evidence whose recorded hash no longer matches the file |

## After go-live — `after go-live`

- The client sets performance thresholds from the first REQ-15 report (D-14). Each one then becomes a section 10 row
  and a Part B load-test row.
- REQ-16 (SMT or Alive2, WP-09) and REQ-17 (textual DSL, parser research) come in the later iteration (D-10, D-17,
  D-18).
- No operator runs a service (D-02), so there are no runbooks or on-call. Users and the Software Factory own their
  runs.
- Align the command names and the event format with the Software Factory conventions when D-16 arrives.
