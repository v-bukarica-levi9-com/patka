---
code:
  levi9-demo/test-domain/patak:
    sources: [examples/sum.graph.json, schemas/graph-0.1.schema.json, docs/semantics-0.1.md, docs/abi-0.1.md, crates/model/src/graph.rs, crates/cli/tests/graph_example.rs, crates/cli/tests/graph_schema.rs, crates/cli/tests/graph_types.rs, crates/cli/tests/semantics_doc.rs, crates/cli/tests/common/graph_cases.rs]
    based_on: 0e6bdf24f59a8e1dacdfa5e5fce741335a5a67a2
---

# graph-model

The graph file format 0.1: its JSON Schema, the Rust types that read and write it, the example graph, and the documents that state the execution semantics and the export ABI.

## Requirements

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
