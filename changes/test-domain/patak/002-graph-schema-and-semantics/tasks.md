# Tasks: 002-graph-schema-and-semantics

## Wave 1

### T1: Add the example graph and the graph test helpers

Create examples/sum.graph.json with the JSON block of Algorithm_Language_Project_Specification.md lines 96-318 (same JSON value, pretty-printed). In crates/cli/tests/common/mod.rs (keep `#![allow(dead_code)]` first) add: md_example_graph() (extracts the JSON block at MD:96-318 from the file under workspace_root() and parses it), example_graph() (parses examples/sum.graph.json), graph_schema() (beside envelope_schema(), through the existing private compile() on schemas/graph-0.1.schema.json; the file comes in T7, so only call it from tests of T7 and later), set_at(&mut Value, pointer: &str, Value) and remove_at(&mut Value, pointer: &str) (panic with the pointer when it does not resolve). No shape cases here: T4 adds them. Add crates/cli/tests/graph_example.rs: AC-01(a) example_graph() == md_example_graph(); plus unit checks of set_at and remove_at on a small value.

- Acceptance: AC-01
- Files: `examples/sum.graph.json`, `crates/cli/tests/common/mod.rs`, `crates/cli/tests/graph_example.rs`

### T2: Add the SCHEMA_INVALID, VERSION_UNSUPPORTED and LIMIT_EXCEEDED codes

In crates/model/src/diagnostic.rs add DiagnosticCode::SchemaInvalid, VersionUnsupported, LimitExceeded (JSON names SCHEMA_INVALID, VERSION_UNSUPPORTED, LIMIT_EXCEEDED) and list them in ALL; extend the unit test there. Add three rows to docs/diagnostics.md with meaning, status (`FAIL`, `ERROR`, `ERROR`) and exit (1, 3, 3); the USAGE_ERROR row stays byte-for-byte unchanged. In crates/cli/tests/diagnostics_doc.rs extend the doc test (do not weaken ac10_every_code_is_in_the_doc): for each new code, the doc row has the expected status and exit; and assert the USAGE_ERROR row equals its text from `git show HEAD:docs/diagnostics.md` copied as a literal.

- Acceptance: AC-09
- Files: `crates/model/src/diagnostic.rs`, `docs/diagnostics.md`, `crates/cli/tests/diagnostics_doc.rs`

### T3: Lay out the new model modules and the input limits

Foundation so that later waves never touch crates/model/src/lib.rs, Cargo.toml or Cargo.lock. In crates/model/Cargo.toml add `serde_json = { workspace = true }` and `jsonschema = { workspace = true }` (both already in [workspace.dependencies] and Cargo.lock, A-10), then run `cargo build` once without --locked so Cargo.lock lists them for model (use the low-memory build settings of the project lessons). In crates/model/src/lib.rs keep the `//!` doc lines first, extend the crate doc line (graph types, element IDs, limits, input check) and add `pub mod config; pub mod element_id; pub mod graph; pub mod input;`. Create crates/model/src/config.rs: `pub struct Limits { pub max_input_bytes: u64, pub max_input_bytes_test_set: u64, pub max_functions: usize, pub max_blocks: usize, pub max_ops: usize, pub max_params: usize }` with Default = 1_048_576, 16_777_216, 256, 256, 1024, 16 (A-07; Data table: Graph.functions <= 256, Function.blocks <= 256, Block.ops <= 1024, Function.params and Block.params <= 16) and a unit test of the defaults. Create crates/model/src/element_id.rs (Patterns 'Element IDs': the only builder of element-ID paths): `pub fn function(f: &str) -> String` ("f") and `pub fn block(f: &str, b: &str) -> String` ("f/b") with unit tests; later rows extend it. Create crates/model/src/graph.rs and crates/model/src/input/mod.rs as doc-comment-only modules (T5 and T6 fill them). No std::fs/process/net (layering source check). Run `cargo test --locked -p model` and `cargo test --locked -p cli --test layering`.

- Acceptance: AC-07, AC-08, NFR-02
- Files: `crates/model/Cargo.toml`, `Cargo.lock`, `crates/model/src/lib.rs`, `crates/model/src/config.rs`, `crates/model/src/element_id.rs`, `crates/model/src/graph.rs`, `crates/model/src/input/mod.rs`

## Wave 2

### T4: Add the graph shape cases of AC-02, AC-03 and AC-04

Create crates/cli/tests/common/graph_cases.rs and declare `pub mod graph_cases;` in crates/cli/tests/common/mod.rs. It exports `pub struct ShapeCase { pub name: &'static str, pub graph: serde_json::Value, pub pointer: Option<&'static str> }` (None = accepted) and `pub fn graph_shape_cases() -> Vec<ShapeCase>`. Each case is common::example_graph() with one change made through common::set_at / common::remove_at (T1), and the pointer from the spec's table. The cases are every row of the spec's tables: AC-02 (i64 operand forms, incl. `{"i64": 0}`, non-canonical decimals, the two i64 bounds accepted and one past each rejected, two keys in one operand), AC-03 (each of the 17 ops accepted, with callee only for call; shl, ADD, br, const, "", op removed rejected; terminator op "return" rejected) and AC-04 (bad ids, unknown fields, missing fields, bad and good version values, call without callee, callee on lt, condbr without else, operand "%", and the five not-schema-error rows accepted). Names are unique and say the row (a test failure names the row). Add no test file: T7 and T9 run the cases; a unit test inside graph_cases.rs is not compiled alone, so check it by `cargo test --locked -p cli --test graph_example` compiling.

- Acceptance: AC-02, AC-03, AC-04
- Files: `crates/cli/tests/common/graph_cases.rs`, `crates/cli/tests/common/mod.rs`
- After: T1

### T5: Add the graph types in model::graph

Fill crates/model/src/graph.rs (declared by T3). Types (serde only, deny_unknown_fields, camelCase where the JSON is): Graph {schema_version: String, version: Option<u64> (skip_serializing_if none), functions}; Function {id, params, result: ValueType, entry, blocks}; Block {id, params, ops, term}; Param {id, type}; Operation {id, type, op: OpKind, callee: Option<String> (skip if none), args: Vec<Operand>}; OpKind with the 17 ops of AC-03 (lowercase JSON) and `pub const ALL: &[OpKind]` in schema order plus `name()`; Terminator with serde tag "op": Br {target, args}, Condbr {condition: Operand, then: Edge, else: Edge}, Ret {value: Operand}; Edge {target, args}; Operand untagged: Value(String) | I64 {i64: i64 read and written as a canonical decimal string (A-03), rejecting JSON numbers and non-canonical text} | Bool {bool: bool}; ValueType {I64, Bool}. Graph::graph_version() returns version or 1. The Data table limits (Function.id, Block.id ^[A-Za-z_][A-Za-z0-9_]{0,63}$; Param.id, Operation.id ^%[A-Za-z_][A-Za-z0-9_]{0,63}$; counts) are enforced by the schema and the count step, not by serde. No std::fs/process/net. Add crates/cli/tests/graph_types.rs: AC-01(d) serde_json::from_value::<Graph>(common::example_graph()) then to_value equals the file (version stays absent); i64 "-9223372036854775808" and "9223372036854775807" round-trip; a JSON number and "+1"/"01" are rejected by serde; OpKind::ALL has the 17 names in order.

- Acceptance: AC-01, AC-02, THR-03
- Files: `crates/model/src/graph.rs`, `crates/cli/tests/graph_types.rs`
- After: T1, T3

### T6: Add the input check: size, parse and schemaVersion

Contract first (skill interface-design): this is the public interface later rows call. Fill crates/model/src/input/mod.rs (declared by T3): `pub enum InputKind { Graph, Contract, TestSet, Proposal, Manifest, AgentReply }` with name() (graph, contract, test set, proposal, manifest, agent reply); `pub struct Rejection { pub status: Status, pub diagnostics: Vec<Diagnostic> }`; `pub fn check_size(kind, bytes: &[u8], limits: &Limits) -> Result<(), Rejection>` (graph, contract, proposal, agent reply: max_input_bytes; test set: max_input_bytes_test_set; manifest: no size step, system spec 10.1 names none; over means > limit; one LIMIT_EXCEEDED, ERROR, json_pointer None, message `max_input_bytes: the <kind> has <n> bytes, over the limit of <limit>`); `pub fn check_document(kind, bytes, limits) -> Result<serde_json::Value, Rejection>`: size, then serde_json::from_slice (default recursion limit 128; any error incl. bad UTF-8 and empty input -> one SCHEMA_INVALID, FAIL, json_pointer Some(""), message `not valid JSON: <serde error>`), then schemaVersion (missing, or top level not an object -> `<kind> schemaVersion is missing; supported: "0.1"`; not the string "0.1" -> `<kind> schemaVersion <found> is not supported; supported: "0.1"`, <found> = JSON text of the value cut to 32 chars plus `…`; VERSION_UNSUPPORTED, ERROR, pointer `/schemaVersion`). For AgentReply it skips the version step (doc comment citing deviation D-1; row 014 adds it). Supported text from model::versions::GRAPH_SCHEMA_VERSION. One `pub(crate) fn input_diagnostic(code, pointer, message)` builds the diagnostic (severity error) and caps the message at 200 chars (char-boundary safe); T8 and T9 reuse it and write no other. No unwrap/expect on input, no logging. Add crates/cli/tests/input_version_size.rs: every AC-06 and AC-07 row (all kinds, exact messages and statuses, exactly-the-limit passes, oversized non-JSON gives LIMIT_EXCEEDED, custom limits of 100, empty input), the AC-05 malformed rows (cut-off JSON, bytes FF FE, 200 nested `[`, no panic; status FAIL), the 1,000-`x` version value (message <= 200 chars) and the same input twice giving equal results.

- Acceptance: AC-05, AC-06, AC-07, NFR-01, THR-01, THR-02, THR-04
- Files: `crates/model/src/input/mod.rs`, `crates/cli/tests/input_version_size.rs`
- After: T2, T3

## Wave 3

### T7: Write graph schema 0.1

Create schemas/graph-0.1.schema.json (draft 2020-12, $id and title naming graph 0.1) by the Data table: Graph.schemaVersion const "0.1"; Graph.version integer >= 1, optional; Graph.functions array (no minItems, A-11); Function {id, params, result, entry, blocks}; Block {id, params, ops, term}; Param {id, type}; Operation {id, type, op, callee?, args}. Function.id, Block.id, Function.entry, Operation.callee: ^[A-Za-z_][A-Za-z0-9_]{0,63}$; Param.id, Operation.id and value-id operands: ^%[A-Za-z_][A-Za-z0-9_]{0,63}$; types enum i64, bool; additionalProperties false on every object. Fixed $defs names (the doc test of T11 reads them): $defs.operation.properties.op.enum = the 17 ops of AC-03 in the order of model::graph::OpKind::ALL; $defs.terminator.properties.op.enum = [br, condbr, ret]. To get the spec's pointers from jsonschema instance paths, avoid oneOf: operand = if {type:string} then value-id pattern else object with properties i64 (string; canonical decimal pattern of A-03 that also bounds the range [-9223372036854775808, 9223372036854775807]) and bool (boolean), additionalProperties false, minProperties 1, maxProperties 1; callee via if {properties:{op:{const:call}}, required:[op]} then required [callee] else not required [callee]; terminator via if/then on op: br {target, args}, condbr {condition operand, then edge, else edge}, ret {value operand}; edge {target, args}. If a table pointer cannot be reached, restructure the schema; never change the expected pointer. Add crates/cli/tests/graph_schema.rs: AC-01(b) common::graph_schema().is_valid(&common::example_graph()); for every common::graph_cases::graph_shape_cases() case, is_valid == pointer.is_none(), and for a rejected case some error has the case's instance path. Use common helpers only.

- Acceptance: AC-01, AC-02, AC-03, AC-04, THR-03
- Files: `schemas/graph-0.1.schema.json`, `crates/cli/tests/graph_schema.rs`
- After: T1, T4

### T8: Add the count step of the graph input check

Create crates/model/src/input/counts.rs with `pub fn check_counts(graph: &Graph, limits: &Limits) -> Result<(), Rejection>`; in crates/model/src/input/mod.rs add `mod counts; pub use counts::check_counts;` (nothing else there). Order of A-08: functions > max_functions; then per function in file order: params > max_params, blocks > max_blocks, then per block: params > max_params, ops > max_ops. Only the first exceeded limit: one LIMIT_EXCEEDED, ERROR, built with input::input_diagnostic (T6), messages of A-02 (`max_functions: the graph has 257 functions, over the limit of 256`, `max_blocks: function "f0" has 257 blocks, ...`, `max_ops: block "f0/b0" has 1025 operations, ...`, `max_params: function "f0" has 17 parameters, ...`, `max_params: block "f0/b0" has 17 parameters, ...`), json_pointer of the list (/functions, /functions/i/params, /functions/i/blocks, /functions/i/blocks/j/params, /functions/i/blocks/j/ops), element_id None for max_functions else from model::element_id::{function, block} (T3), location {function, block} for the block limits, graph_version = Graph::graph_version() (1 when absent). Limits: Graph.functions <= max_functions (256), Function.params and Block.params <= max_params (16), Function.blocks <= max_blocks (256), Block.ops <= max_ops (1024), always read from the Limits value. Add crates/cli/tests/input_counts.rs: every AC-08 row except 'schema error wins' (T9 has it), building typed graphs in the test from common::example_graph(): equal-to-limit accepted, one over rejected, version 4 and absent, A-08 order, max_functions = 2 on the example; status ERROR in each rejection.

- Acceptance: AC-08
- Files: `crates/model/src/input/counts.rs`, `crates/model/src/input/mod.rs`, `crates/cli/tests/input_counts.rs`
- After: T3, T5, T6

## Wave 4

### T9: Add the schema step and check_graph

Create crates/model/src/input/schema.rs: validates a serde_json::Value against schemas/graph-0.1.schema.json embedded with include_str! (NFR-02: no file read at run time) and compiled once (std::sync::OnceLock; jsonschema::draft202012), collecting all errors with iter_errors: each gives SCHEMA_INVALID, FAIL, json_pointer = the error's instance path, built with input::input_diagnostic (200-char cap); sort by (pointer, message), truncate to 100 (A-05); then serde_json::from_value::<Graph> (a failure is one SCHEMA_INVALID at ""; the agreement test makes it unreachable). In crates/model/src/input/mod.rs add `mod schema;` and `pub fn check_graph(bytes: &[u8], limits: &Limits) -> Result<Graph, Rejection>` = check_document(InputKind::Graph) -> schema step -> check_counts (T8). Add crates/cli/tests/input_schema.rs: AC-01(c) the example gives 3 functions sumTo, minimum, boundedSum and no diagnostic; for every common::graph_cases::graph_shape_cases() case, check_graph accepts or rejects as the case says, the first SCHEMA_INVALID has the case's pointer, status FAIL, and common::graph_schema() gives the same verdict; AC-05 rows: two bad ids sorted with /functions/0/id first, 150 bad function ids give exactly 100 diagnostics in sort order, every message <= 200 chars, the same input twice gives equal diagnostics; AC-06 row: schemaVersion "0.2" with op shl gives only VERSION_UNSUPPORTED; AC-08 row: a graph that breaks the schema and has 257 functions gives only SCHEMA_INVALID; one 257-function graph through check_graph gives the LIMIT_EXCEEDED of T8.

- Acceptance: AC-01, AC-02, AC-03, AC-04, AC-05, AC-06, AC-08, NFR-01, NFR-02, THR-02, THR-03, THR-04
- Files: `crates/model/src/input/schema.rs`, `crates/model/src/input/mod.rs`, `crates/cli/tests/input_schema.rs`
- After: T6, T7, T8

### T10: Map input rejections to exit codes in cli

A-01: no command; the proof is a unit test in crates/cli/src/exit.rs (cli has no library target). Add `pub fn input_outcome(status: Status) -> Outcome` (FAIL -> Outcome::Fail, ERROR -> Outcome::Error(ErrorKind::InputRejected), any other status -> Outcome::Error(ErrorKind::Tool)) with #[allow(dead_code)] like its neighbours. Unit tests that run real model::input rejections (T6, T8) through input_outcome and exit_code: cut-off JSON from check_document(InputKind::Graph) (SCHEMA_INVALID, FAIL) -> 1, which is also the exit of the AC-02 `{"i64": 0}` row (T9 asserts that row's status is FAIL); schemaVersion "0.2" -> 3; 1,048,577 bytes -> 3; check_counts with 257 functions -> 3; and every DiagnosticCode's documented status (SCHEMA_INVALID FAIL 1, VERSION_UNSUPPORTED ERROR 3, LIMIT_EXCEEDED ERROR 3).

- Acceptance: AC-05, AC-06, AC-07, AC-08
- Files: `crates/cli/src/exit.rs`
- After: T6, T8

### T11: Write the semantics and ABI docs 0.1 with their doc test

Create docs/semantics-0.1.md with the A-09 headings: a `Version: 0.1` line, then ## Types, ## Values and constants, ## Operations (table with columns Operation, Operands, Result, Rule, Errors; one row per op of AC-03), ## Terminators (table with column Terminator: br, condbr, ret), ## Blocks and control flow, ## Calls, ## Errors, ## Limits and timeouts. Content from MD:60-79 and system spec 5.x, with every statement listed in AC-12 (simultaneous binding of block arguments; i64 overflow on add, sub, mul, neg; truncating division; DivisionByZero for div and rem; MIN / -1 and MIN % -1 give ArithmeticOverflow; block order; only the selected branch runs; no short-circuiting; errors propagate callee to caller; optimization keeps value and error status; unbounded loops and a timeout giving UNKNOWN; cyclic calls rejected). Create docs/abi-0.1.md: `Version: 0.1`, ## Native symbols (`int32_t f_<id>(<args>, <result>* out)`), ## Types (i64 as int64_t, bool as uint8_t), ## Status codes (table Code, Name: 0 OK, 1 ArithmeticOverflow, 2 DivisionByZero), ## Windows x86_64, ## wasm32 (variants from system spec 5.4), ## Import allowlist (the rule: no socket, connect or name-resolution function; each target's list comes with the row that builds it). Only links that resolve. Add crates/cli/tests/semantics_doc.rs: a small parser for a table column under a heading; AC-10: Operations column == schema $defs.operation.properties.op.enum (schema JSON read via common::workspace_root) == OpKind::ALL names, Terminators column == $defs.terminator.properties.op.enum == [br, condbr, ret], Version line == model::versions::SEMANTICS_VERSION, headings present; AC-11: headings, Version line == ABI_VERSION, status rows exactly 0/1/2, native symbol and type text present. Failure messages name the missing or extra names; unit examples of the comparison (a table without xor names xor; an enum with shl names shl).

- Acceptance: AC-10, AC-11, AC-12
- Files: `docs/semantics-0.1.md`, `docs/abi-0.1.md`, `crates/cli/tests/semantics_doc.rs`
- After: T5, T7

## Wave 5

### T12: Make the schema file and the input check agree on the graph version

Fixes F-8 (IN-04; Data row Graph.version: integer, >= 1, optional, absent reads as 1). In draft 2020-12, `"type": "integer"` accepts any number with a zero fraction (1.0, 2.0, 1e19), but `Graph.version: Option<u64>` rejected them, so check_graph gave SCHEMA_INVALID at pointer "" where the schema file accepted. Rule (assumption A-12 of the plan): Graph.version is an integer-valued JSON number from 1 to 9007199254740991 (2^53-1, the largest integer a JSON number holds exactly; u64 holds it). (1) schemas/graph-0.1.schema.json: add `"maximum": 9007199254740991` to properties.version (keep type integer and minimum 1). (2) crates/model/src/graph.rs: keep `version: Option<u64>` and give it `#[serde(default, deserialize_with = ...)]` with a private deserializer that accepts a JSON integer or a float with zero fraction in [1, 9007199254740991] and rejects anything else (no unwrap or panic on input; serialization stays an integer, absent stays absent). Graph::graph_version() is unchanged. Do not touch the fallback in crates/model/src/input/schema.rs. (3) crates/cli/tests/common/graph_cases.rs: add rows next to the AC-04 version rows: `"version": 1.0` accepted, `"version": 2.0` accepted, `"version": 9007199254740991` accepted, `"version": 9007199254740992` rejected at /version, `"version": 1e19` rejected at /version (unique names). graph_schema.rs and input_schema.rs already run every case against the schema file and check_graph, so both must give the same verdict and the rejection must point at /version, never "". (4) crates/cli/tests/graph_types.rs: unit rows of the deserializer: 1.0 reads as Some(1) and serializes as 1; 1.5, 0, -1, "2" and 1e19 are rejected by serde. Run `cargo test --locked -p cli --test graph_schema --test input_schema --test graph_types` (low-memory settings of the project lessons).

- Acceptance: AC-04, AC-01
- Files: `schemas/graph-0.1.schema.json`, `crates/model/src/graph.rs`, `crates/cli/tests/common/graph_cases.rs`, `crates/cli/tests/graph_types.rs`
- After: T9

### T13: Move the example-with-n-functions helper into tests/common

Fixes F-9 and F-4 (AGENTS.md: shared integration-test helpers live in crates/cli/tests/common/). In crates/cli/tests/common/mod.rs add, next to example_graph(), `pub fn example_with_functions(n: usize) -> serde_json::Value`: common::example_graph() with `functions` replaced by n copies of its first function with ids f0..f{n-1} (doc comment says exactly that). In crates/cli/tests/input_schema.rs delete the local `with_functions` and `first_function` (if no other user): the 257-function tests call common::example_with_functions(257); the 150 and 30 bad-id tests call common::example_with_functions(n) and then set every `/functions/i/id` to "1bad" in the test. In crates/cli/tests/input_counts.rs delete the body of `sized`: it becomes `serde_json::from_value(common::example_with_functions(nf)).expect(...)` (or its callers use that directly); its doc comment no longer mentions `nb` or blocks (F-4). The assertions of both files stay as they are (no test removed or weakened). Afterwards `grep -n "fn with_functions\|f0.clone()" crates/cli/tests/input_schema.rs crates/cli/tests/input_counts.rs` finds no function copy loop. Run `cargo test --locked -p cli --test input_schema --test input_counts`.

- Acceptance: AC-05, AC-08
- Files: `crates/cli/tests/common/mod.rs`, `crates/cli/tests/input_schema.rs`, `crates/cli/tests/input_counts.rs`
- After: T9

### T14: Assert the status of every real input rejection in the exit tests

Fixes F-7. In crates/cli/src/exit.rs delete the unit test documented_status_of_each_input_code (it feeds each row's own status into input_outcome and proves nothing about DiagnosticCode; fail_is_1 and error_input_rejected_is_3 already cover the mapping). Instead each real-rejection test asserts code, status and exit together: add `assert_eq!(r.status, Status::Error)` to unsupported_version_is_exit_3 (VERSION_UNSUPPORTED), oversize_input_is_exit_3 and too_many_functions_is_exit_3 (LIMIT_EXCEEDED), before exit_of(r); cut_off_json_is_schema_invalid_exit_1 keeps its Status::Fail assertion. Then every DiagnosticCode added by this work item is proven with its documented status (docs/diagnostics.md: SCHEMA_INVALID FAIL 1, VERSION_UNSUPPORTED ERROR 3, LIMIT_EXCEEDED ERROR 3) from a real model::input rejection. Change nothing else in the file. Run `cargo test --locked -p cli --bin alg exit`.

- Acceptance: AC-05, AC-06, AC-07, AC-08
- Files: `crates/cli/src/exit.rs`
- After: T10
