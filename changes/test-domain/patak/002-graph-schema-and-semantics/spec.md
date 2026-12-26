# 002 graph-schema-and-semantics

## Summary

Today no tool can read a graph: `schemas/` holds only the CLI output schema, `model` has no graph types, and nothing checks the version or size of an input. This work item fixes graph schema 0.1 as the one model that every later tool reads (validator, interpreter, renderer, compiler, agent and IDE). It adds:
- `schemas/graph-0.1.schema.json`;
- the graph types in `model`;
- the input check in `model::input`: byte size, then `schemaVersion`, then schema, then counts. The version and size checks cover every kind of input;
- `examples/sum.graph.json`;
- `docs/semantics-0.1.md` and `docs/abi-0.1.md`;
- the codes `SCHEMA_INVALID`, `VERSION_UNSUPPORTED` and `LIMIT_EXCEEDED`.

It builds roadmap row 002 whole (AC-04 to AC-07 of the system spec). It adds no command (`validate` is row 003) and no validation rule beyond the schema.

- **Decisions needed**: none. Gaps are filled by A-01 to A-11. There is one deviation: the agent reply gets the size check only (D-1 below).
- **Dependencies**: row 001 is merged on `main` (the workspace, `model`, the exit-code mapping in `cli`, `docs/diagnostics.md`). `jsonschema` is already in `[workspace.dependencies]`. No person, machine or outside system is needed.
- **Impact**: no stored data is migrated (the graph format is new). Security: every graph is untrusted input (THR-01 to THR-04). Privacy: none, because a graph holds no personal data.
- **Size**: one PR with 12 ACs, in this order: types and schema, then the input check, then docs. No split is needed.
- **Risks**: `model` gains `serde_json` and `jsonschema` as normal dependencies. `model` must still build for wasm32 in row 022, and no test checks that here (A-10). The osv-scanner name clash on the crate `model` stays a known false finding (project lessons).

## User stories

- **US-1 (P1)**: As the developer of a later row (validator, interpreter, codegen, renderer, agent), I want one schema and one set of Rust types for the graph. Then every tool reads the same model and rejects the same bad input.
- **US-2 (P1)**: As a Software Factory pipeline, I want an oversized, wrong-version or malformed input rejected with a stable code, a JSON pointer, a status and an exit code. Then I can tell my mistake from a tool failure without reading logs.
- **US-3 (P2)**: As the implementer of the interpreter and the compiler, I want the execution semantics and the export ABI written down under a version. Then both give the same values and statuses.

## Acceptance criteria

Every criterion is T1 (`cargo test --locked` in the Dev Container), except AC-12. "The input check" means `model::input` (architecture.md, Patterns "Validation of outside data"). "Rejected" means the check returns a status and diagnostics instead of a value. The CLI maps that status to an exit code with the mapping of row 001 (`crates/cli/src/exit.rs`). Each diagnostic has severity `error`.

- **AC-01** (check: unit): Given `examples/sum.graph.json`, when a test reads it, then (a) it equals, as a JSON value, the JSON block at MD:96-318 of `Algorithm_Language_Project_Specification.md`; (b) `schemas/graph-0.1.schema.json` accepts it; (c) the input check returns a graph with 3 functions (`sumTo`, `minimum`, `boundedSum`) and no diagnostic; (d) serialising that graph gives a JSON value equal to the file. (System spec AC-04; GM-01, GM-02, IN-01)
- **AC-02** (check: unit): Given a graph whose i64 constant (`{"i64": …}`) is a JSON number, a string outside [-9223372036854775808, 9223372036854775807], or a string that is not a plain decimal (A-03), when it goes through the input check, then it is rejected with `SCHEMA_INVALID`, the JSON pointer of the value, and status `FAIL`. A decimal string inside the range, including both ends, is accepted. The schema file gives the same accept or reject on every example. (System spec AC-04, D-24; GM-03, IN-04)
- **AC-03** (check: unit): Given a graph with one operation, when its `op` is one of `add`, `sub`, `mul`, `div`, `rem`, `neg`, `eq`, `ne`, `lt`, `le`, `gt`, `ge`, `not`, `and`, `or`, `xor`, `call`, then the input check accepts it. When its `op` is any other value (`shl`, `ADD`, `br`, `""`, or the key missing), then it is rejected with `SCHEMA_INVALID`, status `FAIL`, and the JSON pointer of the operation's `op` (or of the operation, when `op` is missing). A terminator `op` outside `br`, `condbr`, `ret` is rejected the same way. (System spec AC-04, D-27; GM-04, IN-04)
- **AC-04** (check: unit): Given the bad shape fixtures of the AC-04 examples table (bad identifiers, an unknown field, a missing required field, a bad `version`, `call` without `callee`, `callee` on an operation that is not `call`, a bad operand), when each goes through the input check and through the schema file, then both reject it. The input check gives `SCHEMA_INVALID` with the JSON pointer in the table. Given a graph that is valid by the schema but breaks a validator rule (an undefined value `%x`, two blocks with the same id, an `entry` that names no block, `add` with 3 arguments), then the input check accepts it, because those rules are row 003's. (System spec AC-04; GM-02, IN-04)
- **AC-05** (check: unit): Given any input that is rejected with `SCHEMA_INVALID`, then the status is `FAIL` and the CLI exit-code mapping gives 1. The diagnostics are sorted by JSON pointer and then by message, at most 100 are returned (A-05), and each message has at most 200 characters (A-06). Running the same input twice gives equal diagnostics. Input that is not valid JSON (bad syntax, bad UTF-8, nesting deeper than 128 levels) is rejected with one `SCHEMA_INVALID`, JSON pointer `""`, status `FAIL`, exit 1, and no panic (A-04). (System spec AC-04, section 5.3 step 3; IN-04, IN-05)
- **AC-06** (check: unit): Given a graph, contract, test set, proposal or manifest whose top-level `schemaVersion` is not the string `"0.1"` (another string, a number, missing, or a top level that is not an object), when it goes through the input check for its kind, then it is rejected before the schema and the counts are checked. The result is `VERSION_UNSUPPORTED`, JSON pointer `/schemaVersion`, status `ERROR`, CLI exit 3, and the message in the AC-06 examples, which names the kind, the version found and the supported versions. A graph with `"schemaVersion": "0.2"` and also an unknown operation gives only `VERSION_UNSUPPORTED`. (System spec AC-05, NFR-04, D-41; IN-02, IN-03)
- **AC-07** (check: unit): Given an input larger than the byte limit of its kind (`max_input_bytes`: 1,048,576 bytes for a graph, contract, proposal and agent reply, and 16,777,216 bytes for a test set), when it goes through the input check, then it is rejected before it is parsed. The result is `LIMIT_EXCEEDED`, JSON pointer `null`, status `ERROR`, CLI exit 3, and a message with the limit key, the limit and the measured size. An input of exactly the limit passes the size check. An oversized input that is also not JSON gives `LIMIT_EXCEEDED`, not `SCHEMA_INVALID`. The check uses the limits value it is given, not a constant (A-07). (System spec AC-06, D-40; IN-02, IN-06)
- **AC-08** (check: unit): Given a schema-valid graph with more functions than `max_functions` (256), more blocks in a function than `max_blocks` (256), more operations in a block than `max_ops` (1,024), or more parameters in a function or a block than `max_params` (16), when it goes through the input check, then it is rejected after the schema check. The result is one `LIMIT_EXCEEDED` for the first limit exceeded in the order of A-08, with the limit key, the limit, the measured count, the JSON pointer of the list, the element ID, and `graphVersion` (1 when `version` is absent), status `ERROR`, CLI exit 3. A count equal to the limit passes. A graph that both breaks the schema and exceeds a count gives only `SCHEMA_INVALID`. (System spec AC-06, section 5.3 step 4; IN-02, IN-06)
- **AC-09** (check: unit): Given `DiagnosticCode::ALL` and `docs/diagnostics.md`, when the existing doc test runs, then `SCHEMA_INVALID`, `VERSION_UNSUPPORTED` and `LIMIT_EXCEEDED` are in the enum. Each has a row in the doc with its meaning, status (`FAIL`, `ERROR`, `ERROR`) and exit code (1, 3, 3). The `USAGE_ERROR` row is unchanged. (Patterns "Diagnostic codes"; IN-04)
- **AC-10** (check: unit): Given `docs/semantics-0.1.md`, when the doc test runs, then:
  - its "Operations" table has exactly the operation names of the graph schema's operation enum, and of the Rust operation enum in `model`, with no missing or extra row;
  - its "Terminators" table has exactly `br`, `condbr` and `ret`, equal to the schema's terminator enum;
  - its line `Version: 0.1` equals `model::versions::SEMANTICS_VERSION`;
  - it has the headings of A-09.
  Removing one row from either table, or adding `shl` to the schema enum, fails the test. (System spec AC-07; GM-05)
- **AC-11** (check: unit): Given `docs/abi-0.1.md`, when the doc test runs, then:
  - it has the headings of A-09;
  - its line `Version: 0.1` equals `model::versions::ABI_VERSION`;
  - its status code table has exactly the rows `0` OK, `1` ArithmeticOverflow and `2` DivisionByZero;
  - it states the native symbol shape `int32_t f_<id>(<args>, <result>* out)`, i64 as `int64_t` and bool as `uint8_t`.
  (System spec AC-07, section 5.4, D-28; GM-06)
- **AC-12** (check: manual): Given `docs/semantics-0.1.md` and MD:70-79, when the owner reviews the PR (named check "semantics read-through"), then each MD statement has a matching rule in the doc. The statements are: simultaneous binding of block arguments; i64 overflow on add, sub, mul and neg; truncating division; DivisionByZero for `div` and `rem`; `MIN / -1` and `MIN % -1` give ArithmeticOverflow; block order; only the selected branch runs; no short-circuiting; errors propagate from callee to caller; optimization keeps the value and the error status; unbounded loops and a timeout giving `UNKNOWN`; cyclic calls rejected. `docs/abi-0.1.md` likewise matches section 5.4. The reviewer notes any missing statement in the PR. (System spec AC-07; GM-05, GM-06)

## Examples

### AC-01: the example graph

| Input | Action | Expected |
|---|---|---|
| `examples/sum.graph.json` | Parse it and the JSON at MD:96-318, then compare | Equal JSON values |
| same | Schema file `is_valid` | `true` |
| same | Input check for a graph | A graph with functions `sumTo`, `minimum`, `boundedSum`, and no diagnostic |
| same | Input check, then serialise the graph to JSON | Equal to the file's JSON value (no field added, dropped or renamed; `version` stays absent) |
| Today | Any of the above | `examples/` and the schema do not exist |

### AC-02: i64 constants (the value at `/functions/0/blocks/0/term/args/0` of the example)

| `args[0]` value | Expected |
|---|---|
| `{"i64": "0"}` | accepted |
| `{"i64": "-9223372036854775808"}` | accepted |
| `{"i64": "9223372036854775807"}` | accepted |
| `{"i64": 0}` (JSON number) | `SCHEMA_INVALID`, pointer `/functions/0/blocks/0/term/args/0/i64`, `FAIL` |
| `{"i64": "9223372036854775808"}` | `SCHEMA_INVALID`, same pointer, `FAIL` |
| `{"i64": "-9223372036854775809"}` | `SCHEMA_INVALID`, same pointer, `FAIL` |
| `{"i64": "007"}`, `{"i64": "+5"}`, `{"i64": "-0"}`, `{"i64": " 5"}`, `{"i64": "1e3"}`, `{"i64": ""}` | `SCHEMA_INVALID`, same pointer, `FAIL` (A-03) |
| `{"i64": "1", "bool": true}` | `SCHEMA_INVALID`, pointer `/functions/0/blocks/0/term/args/0`, `FAIL` |
| `{"bool": true}` / `{"bool": "true"}` | accepted / `SCHEMA_INVALID`, pointer `…/args/0/bool` |

### AC-03: operations (`op` of `/functions/0/blocks/1/ops/0` of the example, today `lt`)

| `op` | Expected |
|---|---|
| each of the 17 names of AC-03 (with `callee` only for `call`) | accepted |
| `"shl"`, `"ADD"`, `"br"`, `"const"`, `""` | `SCHEMA_INVALID`, pointer `/functions/0/blocks/1/ops/0/op`, `FAIL` |
| key `op` removed | `SCHEMA_INVALID`, pointer `/functions/0/blocks/1/ops/0`, `FAIL` |
| terminator `/functions/0/blocks/3/term/op` set to `"return"` | `SCHEMA_INVALID`, pointer `/functions/0/blocks/3/term/op`, `FAIL` |

### AC-04: shape fixtures (each starts from the example; one change each)

| Change | Expected pointer of `SCHEMA_INVALID` |
|---|---|
| function `id` `"1sum"` | `/functions/0/id` |
| function `id` of 65 characters (`a` × 65) | `/functions/0/id` |
| block `id` `"my-block"` | `/functions/0/blocks/0/id` |
| param `id` `"n"` (no `%`) | `/functions/0/params/0/id` |
| operand `"%"` in `args` | `/functions/0/blocks/2/ops/0/args/0` |
| param `type` `"i32"` | `/functions/0/params/0/type` |
| top-level field `"author": "x"` added | `""` (the object holding the unknown field) |
| block field `"label": "x"` added | `/functions/0/blocks/0` |
| function `result` removed | `/functions/0` |
| top-level `functions` removed | `""` |
| `"version": 0` / `"version": "2"` / `"version": 1.5` | `/version` |
| `"version": 1` / `"version": 7` / no `version` | accepted |
| `call` op `%sum` without `callee` | `/functions/2/blocks/0/ops/0` |
| `"callee": "sumTo"` on the `lt` op | `/functions/0/blocks/1/ops/0` |
| `condbr` without `else` | `/functions/0/blocks/1/term` |
| Not schema errors (accepted by the input check): `ret` value `%x` never defined; two blocks `entry`; `entry` `"start"`; `add` with 3 args; `lt` op with `type` `"i64"` | no diagnostic |

### AC-05: schema-invalid status and malformed JSON

| Input | Expected |
|---|---|
| AC-02 row `{"i64": 0}` | status `FAIL`, CLI mapping exit 1 |
| Example with two bad ids (`/functions/1/id` and `/functions/0/id`) | 2 diagnostics, `/functions/0/id` first |
| A graph with 150 bad function ids (in 1 MiB) | exactly 100 diagnostics, the first 100 by sort order |
| `{"schemaVersion": "0.1", "functions": [` (cut off) | 1 `SCHEMA_INVALID`, pointer `""`, message starts `not valid JSON:`, `FAIL`, exit 1 |
| bytes `FF FE` | same as the row above |
| 200 nested `[` (under 1 MiB) | same as the row above, and no stack overflow |
| Same bad input checked twice | equal diagnostic lists |

### AC-06: versions (message format of A-02)

| Kind and input | Expected message (status `ERROR`, exit 3, pointer `/schemaVersion`) |
|---|---|
| graph `{"schemaVersion": "0.2", "functions": []}` | `graph schemaVersion "0.2" is not supported; supported: "0.1"` |
| graph `{"schemaVersion": 0.1, "functions": []}` | `graph schemaVersion 0.1 is not supported; supported: "0.1"` |
| graph `{"functions": []}` | `graph schemaVersion is missing; supported: "0.1"` |
| graph `[]` | `graph schemaVersion is missing; supported: "0.1"` |
| contract `{"schemaVersion": "1.0"}` | `contract schemaVersion "1.0" is not supported; supported: "0.1"` |
| test set / proposal / manifest with `"schemaVersion": "0.0"` | `test set …`, `proposal …`, `manifest …` with `"0.0"` |
| contract, test set, proposal, manifest with `"schemaVersion": "0.1"` | passes the version check (their schema check comes in rows 007, 008, 014, 012) |
| graph `"schemaVersion": "0.2"` with an `op` `"shl"` | only `VERSION_UNSUPPORTED` |
| graph `schemaVersion` a string of 1,000 `x` | found value cut to 32 characters plus `…` (A-02) |
| graph `{"schemaVersion": "0.1", "functions": []}` | accepted (an empty graph is the validator's concern, A-11) |
| Today | No input check exists |

### AC-07: byte size

| Kind, size | Expected |
|---|---|
| graph, 1,048,576 bytes (valid, padded with spaces) | passes the size check |
| graph, 1,048,577 bytes | `LIMIT_EXCEEDED`, message `max_input_bytes: the graph has 1048577 bytes, over the limit of 1048576`, pointer `null`, `ERROR`, exit 3 |
| graph, 1,048,577 bytes of `x` (not JSON) | `LIMIT_EXCEEDED` (not `SCHEMA_INVALID`) |
| contract, proposal, agent reply: 1,048,577 bytes | `LIMIT_EXCEEDED` naming `contract`, `proposal`, `agent reply` |
| test set: 16,777,216 / 16,777,217 bytes | passes / `LIMIT_EXCEEDED`, limit 16777216 |
| graph of 101 bytes with limits `max_input_bytes = 100` | `LIMIT_EXCEEDED`, limit 100, measured 101 |
| empty input (0 bytes) | passes the size check, then `SCHEMA_INVALID` `not valid JSON:` (A-04) |

### AC-08: counts (default limits unless stated; message format of A-02)

| Graph | Expected (`ERROR`, exit 3) |
|---|---|
| 257 functions `f0` … `f256` | `max_functions: the graph has 257 functions, over the limit of 256`, pointer `/functions`, elementId `null` |
| 256 functions | accepted |
| function `f0` with 257 blocks | `max_blocks: function "f0" has 257 blocks, over the limit of 256`, pointer `/functions/0/blocks`, elementId `f0` |
| block `f0/b0` with 1,025 ops | `max_ops: block "f0/b0" has 1025 operations, over the limit of 1024`, pointer `/functions/0/blocks/0/ops`, elementId `f0/b0`, location `{function: f0, block: b0}` |
| function `f0` with 17 params | `max_params: function "f0" has 17 parameters, over the limit of 16`, pointer `/functions/0/params`, elementId `f0` |
| block `f0/b0` with 17 params | `max_params: block "f0/b0" has 17 parameters, over the limit of 16`, pointer `/functions/0/blocks/0/params`, elementId `f0/b0` |
| 16 params, 1,024 ops, 256 blocks | accepted |
| `"version": 4` and 257 functions | `graphVersion` 4 |
| no `version` and 257 functions | `graphVersion` 1 |
| 257 functions, and `f3` has 17 params | only the `max_functions` diagnostic (A-08 order) |
| 257 functions, one with id `"1x"` | only `SCHEMA_INVALID` |
| limits `max_functions = 2`, the example (3 functions) | `max_functions: the graph has 3 functions, over the limit of 2` |

### AC-09: codes in the doc

| Code | Row in `docs/diagnostics.md` |
|---|---|
| `SCHEMA_INVALID` | status `FAIL`, exit 1 |
| `VERSION_UNSUPPORTED` | status `ERROR`, exit 3 |
| `LIMIT_EXCEEDED` | status `ERROR`, exit 3 |
| a code in the enum but not in the doc | the doc test fails |

### AC-10 and AC-11: the docs

| Change | Expected |
|---|---|
| The docs as written | the doc tests pass |
| Delete the `xor` row from the semantics Operations table | test fails naming `xor` |
| Add `"shl"` to the schema's operation enum | test fails naming `shl` |
| Change `Version: 0.1` to `Version: 0.2` in `docs/abi-0.1.md` | test fails |
| Remove the `2` DivisionByZero row from the ABI status table | test fails |

## Data

The graph file (`*.graph.json`) is the stored data. The table lists the fields that the schema fixes.

| Entity | Field | Type | Required | Limits or enum | Unique | States and transitions |
|---|---|---|---|---|---|---|
| Graph | schemaVersion | string | yes | `"0.1"` | - | - |
| Graph | version | integer | no | ≥ 1; absent reads as 1 | - | raised by 1 by `accept` and `save` (rows 014, 024; not here) |
| Graph | functions | array of Function | yes | at most `max_functions` (256) items, checked after the schema | - | - |
| Function | id | string | yes | `^[A-Za-z_][A-Za-z0-9_]{0,63}$` | yes, per graph (checked in row 003) | - |
| Function | params | array of Param | yes | at most `max_params` (16) | - | - |
| Function | result | enum | yes | `i64`, `bool` | - | - |
| Function | entry | string | yes | block id pattern | - | - |
| Function | blocks | array of Block | yes | at most `max_blocks` (256) | - | - |
| Block | id | string | yes | `^[A-Za-z_][A-Za-z0-9_]{0,63}$` | yes, per function (row 003) | - |
| Block | params | array of Param | yes | at most `max_params` (16) | - | - |
| Block | ops | array of Operation | yes | at most `max_ops` (1,024) | - | - |
| Block | term | Terminator | yes | `br` {target, args}, `condbr` {condition, then {target, args}, else {target, args}}, `ret` {value} | - | - |
| Param | id | string | yes | `^%[A-Za-z_][A-Za-z0-9_]{0,63}$` | yes, per function (row 003) | - |
| Param | type | enum | yes | `i64`, `bool` | - | - |
| Operation | id | string | yes | value id pattern | yes, per function (row 003) | - |
| Operation | type | enum | yes | `i64`, `bool` | - | - |
| Operation | op | enum | yes | `add`, `sub`, `mul`, `div`, `rem`, `neg`, `eq`, `ne`, `lt`, `le`, `gt`, `ge`, `not`, `and`, `or`, `xor`, `call` | - | - |
| Operation | callee | string | only for `call`; forbidden otherwise | function id pattern | - | - |
| Operation | args | array of Operand | yes | any length (arity is row 003) | - | - |
| Operand | (value id) | string | - | value id pattern | - | - |
| Operand | i64 | string | yes in `{"i64": …}` | plain decimal in [-9223372036854775808, 9223372036854775807] | - | - |
| Operand | bool | boolean | yes in `{"bool": …}` | `true`, `false` | - | - |

## Non-functional requirements

- **NFR-01**: The input check is deterministic. The same bytes and limits give an equal result and equal diagnostics in the same order, every run (check: the AC-05 repeat test).
- **NFR-02**: `model` keeps building without `std::fs`, `std::process` or `std::net` (WS-03), and it reads the schema from the source at build time, not from a file at run time (check: the existing source check in `crates/cli/tests/layering.rs` passes).

## Threats

- **THR-01**: a caller hands an oversized graph, contract, proposal, agent reply or test set to make the tool use up memory while parsing → the byte size is checked before any parse (check: AC-07, the 1,048,577-byte non-JSON input gives `LIMIT_EXCEEDED`).
- **THR-02**: a crafted graph nests arrays very deeply to overflow the stack, or produces thousands of schema errors to flood stdout → the parser's nesting limit of 128 turns deep input into `SCHEMA_INVALID`, and the diagnostics are capped at 100 with messages of at most 200 characters (check: AC-05, 200 nested `[` and 150 bad ids).
- **THR-03**: an i64 value given as a JSON number loses precision in a JSON reader, so a tool checks one value and compiles another → JSON numbers and out-of-range strings are rejected as i64 constants (check: AC-02).
- **THR-04**: input text is reflected into diagnostics and then into logs or the IDE → a diagnostic repeats at most 32 characters of a found version and caps each message at 200 characters. The check logs nothing (check: the AC-06 1,000-`x` row and the AC-05 message-length assertion).

## AC coverage

Roadmap row: 002

| System spec criterion | Work item ACs |
|---|---|
| AC-04 | AC-01, AC-02, AC-03, AC-04, AC-05 |
| AC-05 | AC-06 |
| AC-06 | AC-07, AC-08 |
| AC-07 | AC-10, AC-11, AC-12 |

Also: AC-09 (Patterns "Diagnostic codes"). REQ-04, NFR-04, D-24, D-27, D-28, D-40 and D-41 are covered through these criteria.

## Deviations

- **D-1**: Section 5.3 lists the agent reply among the inputs that get the version check (step 2). In this work item the agent reply gets only the byte-size check. Its format and its `schemaVersion` are defined in row 014 (agent propose), which adds its version and schema check. AC-05 of the system spec does not name the agent reply.

## Capability changes

### graph-model (new)

**Added**
- **GM-01**: `examples/sum.graph.json` holds the sumTo, minimum and boundedSum graph of MD:96-318, as the same JSON value, and passes the input check with no diagnostic.
- **GM-02**: `schemas/graph-0.1.schema.json` (JSON Schema draft 2020-12) defines graph 0.1:
  - top-level `schemaVersion` `"0.1"`, an optional integer `version` ≥ 1, and `functions`;
  - a function has `id`, `params`, `result`, `entry` and `blocks`;
  - a block has `id`, `params`, `ops` and `term`;
  - function and block ids match `^[A-Za-z_][A-Za-z0-9_]{0,63}$`, and value ids match `^%[A-Za-z_][A-Za-z0-9_]{0,63}$`;
  - types are `i64` and `bool`;
  - unknown fields are rejected everywhere.

  The Rust types in `model::graph` read and write exactly this shape: a valid graph round-trips to an equal JSON value.
- **GM-03**: An i64 constant is `{"i64": "<decimal>"}`: a plain decimal string in [-9223372036854775808, 9223372036854775807], with no leading zeros, no `+` and no `-0`. A JSON number is never an i64 constant. A bool constant is `{"bool": true|false}`. An operand is a value id or one of these constants.
- **GM-04**: The operations of graph 0.1 are `add`, `sub`, `mul`, `div`, `rem`, `neg`, `eq`, `ne`, `lt`, `le`, `gt`, `ge`, `not`, `and`, `or`, `xor` and `call`. `call` requires `callee`, and no other operation has one. The terminators are `br` (`target`, `args`), `condbr` (`condition`, `then`, `else`, each edge with `target` and `args`) and `ret` (`value`). Any other name is a schema violation.
- **GM-05**: `docs/semantics-0.1.md` (version 0.1) states the execution semantics of MD:70-79. Its Operations and Terminators tables equal the schema's enums and the Rust operation enum, and a test fails on any difference.
- **GM-06**: `docs/abi-0.1.md` (version 0.1) states the export ABI of system spec section 5.4:
  - the `f_<id>` symbol shape;
  - the type mapping;
  - the status codes 0 OK, 1 ArithmeticOverflow and 2 DivisionByZero;
  - the Windows x86_64 and wasm32 variants;
  - the import allowlist rule.

**Modified**: none
**Removed**: none

### input-check (new)

**Added**
- **IN-01**: `model::input` checks every untrusted input in this order: byte size, then `schemaVersion`, then schema, then counts. The first step that fails ends the check. A graph that passes is returned as a `model::graph` value. Validation rules (row 003) come after.
- **IN-02**: A rejected size, version or count gives status `ERROR`, which the CLI maps to exit 3.
- **IN-03**: A graph, contract, test set, proposal or manifest whose top-level `schemaVersion` is not `"0.1"` (another value, a non-string, missing, or a top level that is not an object) is rejected with `VERSION_UNSUPPORTED`, JSON pointer `/schemaVersion`, and a message that names the kind, the found value (cut to 32 characters) and the supported versions.
- **IN-04**: A graph that breaks `schemas/graph-0.1.schema.json`, or that is not valid JSON, is rejected with `SCHEMA_INVALID`, status `FAIL` (CLI exit 1), and the JSON pointer of each violation. Malformed JSON has pointer `""`. The diagnostics are sorted by pointer and then by message, at most 100 are returned, and each message has at most 200 characters. The schema file and the input check accept and reject the same graphs.
- **IN-05**: The input check is deterministic, logs nothing, and never panics on any byte input up to the size limit.
- **IN-06**: The limits come from the limits value passed in, with the defaults of system spec section 10.1:
  - `max_input_bytes` is 1,048,576 for a graph, contract, proposal and agent reply, and 16,777,216 for a test set. An input over it gives `LIMIT_EXCEEDED` before parsing.
  - After the schema check, a graph over `max_functions` (256), `max_blocks` per function (256), `max_ops` per block (1,024), or `max_params` per function or block (16) gives one `LIMIT_EXCEEDED` for the first limit exceeded. It names the limit key, the limit, the count, the JSON pointer and the element ID.

**Modified**: none
**Removed**: none

## Human checkpoints

- The "semantics read-through" of AC-12, done by the owner at PR review, before merge.

## Out of scope

- The `validate` command and any validation rule (types, ids defined and unique, availability, arity, callees, cycles, entry): row 003.
- The schemas and types of the contract, test set, proposal, agent reply, manifest and layout (rows 007, 008, 012, 014, 005). Only their version and size checks are here.
- Reading `toolchain.toml` or flags into the limits. This work item takes the limits as a value with the section 10.1 defaults.
- Emitting the `input_rejected` log event. The commands that read files do this, from row 003 on.
- The per-target import allowlist entries in `docs/abi-0.1.md` (rows 009, 017, 018, 019).
- TypeScript types generated from the schema (row 021).
- Must not add a CLI subcommand or change the behaviour of `alg --version`, `-h` or usage errors.
- Must not change `schemas/cli-output-0.1.schema.json`, `schemas/cli/version-0.1.schema.json`, or the `USAGE_ERROR` row of `docs/diagnostics.md`.
- Must not add a dependency between workspace crates, or change the Layer rules in `architecture.md` and `crates/cli/tests/layering.rs`.
- Must not add a third-party crate outside `[workspace.dependencies]`, or a crate not already in `Cargo.lock`. `serde_json` and `jsonschema` are already there.
- Must not use `std::fs`, `std::process` or `std::net` in `model`.
- Must not rename the crate `model` (osv-scanner lesson).
- Must not delete or weaken an existing test.

## Sources

- `/specs/.factory9/roadmap/002-graph-schema-and-semantics.md`: the row, its scope and its ACs.
- `/specs/.factory9/system-spec.md`: sections 1.5 (AC-04 to AC-07), 5.0, 5.1, 5.2, 5.3 (the input order and exit codes), 5.4, 8 and 10.1.
- `/specs/.factory9/decisions/`: D-24, D-27, D-28, D-34, D-40, D-41 and D-42.
- `/workspace/Algorithm_Language_Project_Specification.md`: MD:60-79 (semantics) and MD:96-318 (example graph).
- `/workspace/architecture.md`: the Patterns table (validation of outside data, diagnostic codes, versions, schemas and types) and the `model` row.
- `/workspace/README.md`: "The graph file" and "Configuration" (limits).
- `/workspace/docs/work-item-review.md`: row 002 (size, must-nots).
- `/specs/capabilities/cli-output/spec.md` and `/specs/capabilities/workspace/spec.md` (CLI-OUT-02, WS-03).
- Code: `crates/model/src/*.rs`, `crates/cli/src/exit.rs`, `crates/cli/tests/diagnostics_doc.rs`, `crates/cli/tests/schema.rs`, `schemas/cli-output-0.1.schema.json`, `Cargo.toml`.

## Assumptions

- **A-01**: No command is added. Exit codes are proven by passing the input check's status through the existing `cli` exit-code mapping (FAIL → 1, an input-rejected ERROR → 3) in a unit test. Why: the row's scope names no command, `validate` is row 003, and the row's tests are "schema tests on the MD example and bad fixtures".
- **A-02**: Exact messages:
  - `<kind> schemaVersion <found> is not supported; supported: "0.1"`, where `<found>` is the JSON text of the value, cut to 32 characters plus `…`;
  - `<kind> schemaVersion is missing; supported: "0.1"`;
  - `<limit key>: the <kind> has <n> bytes, over the limit of <limit>`;
  - for counts, `<limit key>: <the graph | function "<id>" | block "<f>/<b>"> has <n> <functions|blocks|operations|parameters>, over the limit of <limit>`.

  The kinds are `graph`, `contract`, `test set`, `proposal`, `manifest` and `agent reply`. The diagnostic has no field for the limit or the measured value, so both go in the message. Why: the diagnostic shape of section 5.2 is fixed in `schemas/cli-output-0.1.schema.json`, which this work item must not change.
- **A-03**: An i64 string is canonical decimal, `^-?(0|[1-9][0-9]*)$` without `-0`, inside the i64 range. Why: D-24 says "decimal strings", and one spelling per value keeps hashes and diffs stable.
- **A-04**: Input that is not valid JSON (including bad UTF-8, empty input and nesting over serde_json's limit of 128) is a schema violation: `SCHEMA_INVALID`, pointer `""`, `FAIL`, exit 1. The version check needs a parse, so this is reported before the version check. Why: section 5.3 calls a content problem `FAIL`, and the spec names no separate code. The serde_json default recursion limit is 128.
- **A-05**: All schema violations are reported, sorted by JSON pointer and then by message, with at most 100. Why: one run then shows every problem, and the cap bounds the output (THR-02).
- **A-06**: Each diagnostic message has at most 200 characters, and the input check logs nothing. Why: section 8 says file contents are never logged, and the cap bounds the text echoed from the input.
- **A-07**: The limits are a value type in `model::config` with the section 10.1 defaults for the input keys (`max_input_bytes`, the test-set byte limit, `max_functions`, `max_blocks`, `max_ops`, `max_params`). Why: the Patterns row "Config" says config types and defaults live in `model::config` and are passed down. Reading `toolchain.toml` is outside this row.
- **A-08**: Count order: `max_functions` first. Then, for each function in file order: its `params`, then its `blocks` count, then for each block in order: its `params`, then its `ops`. Only the first limit exceeded is reported. `max_params` applies to function and block parameters alike. Why: section 10.1 says "parameters" without naming the owner, and one diagnostic keeps the result deterministic.
- **A-09**: Required headings.
  - `docs/semantics-0.1.md`: `Version: 0.1` line, then `## Types`, `## Values and constants`, `## Operations` (a table with columns Operation, Operands, Result, Rule, Errors), `## Terminators` (table with column Terminator), `## Blocks and control flow`, `## Calls`, `## Errors`, `## Limits and timeouts`.
  - `docs/abi-0.1.md`: `Version: 0.1` line, then `## Native symbols`, `## Types`, `## Status codes` (table with columns Code, Name), `## Windows x86_64`, `## wasm32`, `## Import allowlist`. The allowlist section states the rule (no socket, connect or name-resolution function) and says that each target's list is added by the row that builds it.

  Why: section 5.4 and MD:70-79 give the content. The headings give the doc test fixed anchors.
- **A-10**: `model` uses `serde_json` and `jsonschema` (already in `[workspace.dependencies]` and `Cargo.lock`) as normal dependencies, with the schema embedded at build time. No test here checks that `model` builds for wasm32: row 022 checks that. Why: architecture.md puts the schema check in `model::input`, and `model` reads no files.
- **A-11**: The schema sets no minimum item count on `functions`, `blocks`, `params`, `ops` or `args`. An empty graph, or a function with no blocks, is left to the validator (row 003, e.g. `MISSING_ENTRY`). A `condbr` condition and a `ret` value are operands, so a value id or a constant is allowed. Why: the scope is "no validation rules beyond the schema", and AC-10 of the system spec gives `ARG_COUNT` and `MISSING_ENTRY` to the validator.
