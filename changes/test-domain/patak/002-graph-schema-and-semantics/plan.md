# Plan: 002 graph-schema-and-semantics

## Summary

This work item adds:
- graph schema 0.1 (`schemas/graph-0.1.schema.json`);
- the graph types in `model::graph`;
- the example `examples/sum.graph.json`;
- the input check `model::input`, which runs size, then parse and `schemaVersion`, then schema, then counts;
- three diagnostic codes;
- two versioned docs (`docs/semantics-0.1.md`, `docs/abi-0.1.md`).

It adds no CLI command. There are 11 tasks in 4 waves:
1. Example and test helpers, the codes, and the model module layout with `Limits`.
2. Shape fixtures, the Rust types, and the size and version check.
3. The schema file and the count step.
4. The schema step with `check_graph`, the exit-code mapping, and the docs.

**Fix loop (sent back by the work item review).** T1-T11 are merged and stay as they are. Wave 5 adds three fix tasks that run in parallel (no shared file):
- **T12 (F-8, high)**: the schema file accepted any integer-valued number as `version` (`1.0`, `1e19`), but `Graph.version: Option<u64>` rejected it with pointer `""`, which breaks IN-04. Both now use one rule, assumption A-12 below: `version` is an integer-valued JSON number from 1 to 9 007 199 254 740 991 (2^53-1). The schema gets `maximum`, `Graph.version` gets a deserializer that accepts `1.0`, and the shared AC-04 cases get the rows `1.0`, `2.0` and 2^53-1 (accepted) and 2^53 and `1e19` (rejected at `/version`). `graph_schema.rs` and `input_schema.rs` already run every case against both sides.
- **T13 (F-9 high, F-4 low)**: `with_functions` (input_schema.rs) and `sized` (input_counts.rs) become one `common::example_with_functions(n)` in `crates/cli/tests/common/mod.rs`. The wrong doc comment of `sized` goes away with its body.
- **T14 (F-7, medium)**: the table test in `exit.rs` that proves nothing is deleted. The real-rejection tests for `VERSION_UNSUPPORTED` and `LIMIT_EXCEEDED` now also assert `status == ERROR`.

Not in this loop: the review's medium note that no test name carries the `ac07_` tag (the size tests are tagged `ac06_`). It has no finding id in this send-back, and AC-07 is proven by `input_version_size.rs`, as the test table says. The review said F-2, F-3 and F-5 can wait.

An earlier revision split the old T1 (fixtures) and T5 (input check) after the plan score. `crates/model/src/lib.rs`, `crates/model/Cargo.toml` and `Cargo.lock` now change only in T3, and `crates/cli/src/exit.rs` changes only in T10.

## Approach

- **Module layout first (T3).** T3 adds `serde_json` and `jsonschema` to `model`, both already workspace dependencies (A-10). It writes `Cargo.lock` once and declares every new module in `lib.rs`:
  - `config`: `Limits`, A-07;
  - `element_id`: `function` and `block` paths;
  - `graph`: doc-only stub;
  - `input/mod.rs`: doc-only stub.

  Later tasks then only fill files of their own.
- **Codes** (`model::diagnostic`, T2): adds `SchemaInvalid`, `VersionUnsupported` and `LimitExceeded`, and their rows in `docs/diagnostics.md`. The existing doc test is extended, not weakened.
- **Schema** (T7). It uses draft 2020-12 and `additionalProperties: false`. The `$defs` names are fixed so that the doc test can read `$defs.operation.properties.op.enum` and `$defs.terminator.properties.op.enum`.
  - The schema uses no `oneOf`, because a `oneOf` error points at the parent and the spec's JSON pointers would not come out of `jsonschema`'s instance paths.
  - The operand is checked with `if`/`then`/`else`. The callee check is "required when op is call, else not required". The terminator uses `if`/`then` on `op`.
  - The i64 range is a pattern.
- **Types** (`model::graph`, T5): serde only, with `deny_unknown_fields`. `version` and `callee` are left out of the JSON when absent. An i64 constant is written as a canonical decimal string. `OpKind::ALL` is there for the doc test.
- **Input check** (`model::input`, public interface, contract first, skill `interface-design`):
  - `input/mod.rs` (T6): `InputKind`, `Rejection`, `check_size` and `check_document` (size, then parse, then version; the agent reply gets size only, as deviation D-1 says). It also holds the one `pub(crate) input_diagnostic` helper that caps a message at 200 chars.
  - `input/counts.rs` (T8): `check_counts(&Graph, &Limits)` in the order of A-08.
  - `input/schema.rs` (T9): embedded schema, `OnceLock`, sorted and capped at 100 (A-05). `check_graph` chains the three steps.
  - Splitting the module into files lets T8 and T6 work apart, and it keeps one `model::input` as the Patterns table says.
- **Exit codes** (A-01, T10): `input_outcome(status)` in `crates/cli/src/exit.rs` maps `FAIL` to exit 1 and `ERROR` to `InputRejected`, exit 3. Its unit tests send real rejections through `exit_code`.
- **Docs** (T11): `semantics_doc.rs` checks that the doc tables, the schema enums and `OpKind::ALL` list the same names. It also checks the `Version:` lines against `model::versions`.
- **Reuse**:
  - `common::workspace_root`;
  - the private `common::compile` (the new `graph_schema()` goes beside `envelope_schema()`);
  - `common`'s `#![allow(dead_code)]`;
  - `model::status::Status`, `model::diagnostic::Diagnostic`, `model::versions::*`;
  - `exit::exit_code`.

  The shape fixtures are written once, in `common/graph_cases.rs` (T4). The schema-file test (T7) and the input-check test (T9) both run them, which proves that the schema file and the input check agree.

## New dependencies

None new to the workspace. `model` gains `serde_json` and `jsonschema` (T3). Both are already in `[workspace.dependencies]` and `Cargo.lock`.

## Test approach

Command: `cargo test --locked`, plus fmt, clippy `-D warnings` and deny. Use the low-memory build settings from the project lessons.

| Criterion | Test |
|---|---|
| AC-01 | a: `graph_example.rs`. b: `graph_schema.rs`. c: `input_schema.rs`. d: `graph_types.rs` |
| AC-02, AC-03, AC-04 | the cases in `common/graph_cases.rs`, run by `graph_schema.rs` (schema file) and `input_schema.rs` (check, pointers, agreement); the i64 bounds of the type in `graph_types.rs` |
| AC-05 | malformed JSON and nesting: `input_version_size.rs`. Sort, cap of 100, 200 chars, repeat: `input_schema.rs`. Exit 1: `exit.rs` |
| AC-06, AC-07 | `input_version_size.rs` (the AC-06 0.2 + shl row in `input_schema.rs`); exit 3 in `exit.rs` |
| AC-08 | `input_counts.rs`; "schema error wins" in `input_schema.rs`; exit 3 in `exit.rs` |
| AC-09 | `diagnostics_doc.rs` |
| AC-10, AC-11 | `semantics_doc.rs` |
| AC-12 | manual: the owner's "semantics read-through" at PR review |
| AC-04 `version` agreement (F-8) | the new `version` rows in `common/graph_cases.rs`, run by `graph_schema.rs` and `input_schema.rs`; the deserializer rows in `graph_types.rs` (T12) |
| NFR-01 | repeat assertions in `input_version_size.rs` and `input_schema.rs` |
| NFR-02 | `layering.rs` source check; `include_str!` of the schema |
| THR-01 | the oversized row that is not JSON (AC-07) |
| THR-02 | 200 nested `[`, and the 150 bad ids |
| THR-03 | the AC-02 rows |
| THR-04 | the 1,000-`x` version value, and the 200-char assertion |

## Risks and assumptions

- **A-12 (new, F-8)**: the spec gives `Graph.version` as "integer, ≥ 1" with no upper bound. The plan sets the bound to 2^53-1, the largest integer that a JSON number holds exactly; `u64` can hold it. A number with a zero fraction (`1.0`) counts as an integer, as JSON Schema 2020-12 says. The plan gate shows this bound to a person. No realistic graph comes near it, because the version goes up by 1 on each save.

- `jsonschema` instance paths decide the pointers. When a table pointer cannot be reached, T7 changes the schema, never the expected pointer.
- `jsonschema` can report more than one error for one change. T9 then asserts the table's pointer as the first diagnostic after sorting.
- The manifest has no byte limit (system spec 10.1 names none), so its size step is skipped.
- `SCHEMA_INVALID` diagnostics carry `graphVersion` and `elementId` null; the count diagnostics set both (AC-08).
- T3 adds `jsonschema` before T9 uses it. An unused dependency gives no warning in the checks.
- That `model` builds for wasm32 with `jsonschema` stays unproven until row 022 (A-10).

## Patterns used

These are rows of the Patterns table in `architecture.md`. The example files marked "new" are named in the table and created by this plan.

- **Validation of outside data**: `crates/model/src/input.rs` (new, as the `input/` module).
- **Diagnostic codes**: `crates/model/src/diagnostic.rs`, with `docs/diagnostics.md` changed in the same task.
- **Config**: `crates/model/src/config.rs` (new; `Limits` is passed as a value).
- **Element IDs**: `crates/model/src/element_id.rs` (new, minimal).
- **Versions**: `crates/model/src/versions.rs`.
- **Errors**: `crates/cli/src/exit.rs` (only the binary maps a status to an exit code).
- **Tests**: integration helpers in `crates/cli/tests/common/`, and the shared reference graph in `examples/`.

## Risk

Low for existing users: the change adds a schema, types, a library check and docs, and no command uses the check yet. If the schema or the check is wrong, later rows (validator, compiler, IDE) would accept or reject the wrong graphs; the shared fixture tables test both the schema and the check.

The `version` bound (T12) only rejects numbers above 2^53-1, which no graph uses today. It accepts `1.0` where the check rejected it before.

## How to undo

Revert the pull request. There is no data, migration or config change, and `Cargo.lock` goes back with the revert.
