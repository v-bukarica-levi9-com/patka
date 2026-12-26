---
code:
  levi9-demo/test-domain/patak:
    sources: [crates/model/src/input/*.rs, crates/model/src/config.rs, crates/model/src/versions.rs, crates/cli/tests/input_counts.rs, crates/cli/tests/input_schema.rs, crates/cli/tests/input_version_size.rs]
    based_on: 0e6bdf24f59a8e1dacdfa5e5fce741335a5a67a2
---

# input-check

The check that every untrusted input passes before anything else reads it: size, version, schema and counts.

## Requirements

- **IN-01**: `model::input` checks every untrusted input in this order: byte size, then `schemaVersion`, then schema, then counts. The first step that fails ends the check. A graph that passes is returned as a `model::graph` value. Validation rules (row 003) come after.
- **IN-02**: A rejected size, version or count gives status `ERROR`, which the CLI maps to exit 3.
- **IN-03**: A graph, contract, test set, proposal or manifest whose top-level `schemaVersion` is not `"0.1"` (another value, a non-string, missing, or a top level that is not an object) is rejected with `VERSION_UNSUPPORTED`, JSON pointer `/schemaVersion`, and a message that names the kind, the found value (cut to 32 characters) and the supported versions.
- **IN-04**: A graph that breaks `schemas/graph-0.1.schema.json`, or that is not valid JSON, is rejected with `SCHEMA_INVALID`, status `FAIL` (CLI exit 1), and the JSON pointer of each violation. Malformed JSON has pointer `""`. The diagnostics are sorted by pointer and then by message, at most 100 are returned, and each message has at most 200 characters. The schema file and the input check accept and reject the same graphs.
- **IN-05**: The input check is deterministic, logs nothing, and never panics on any byte input up to the size limit.
- **IN-06**: The limits come from the limits value passed in, with the defaults of system spec section 10.1:
  - `max_input_bytes` is 1,048,576 for a graph, contract, proposal and agent reply, and 16,777,216 for a test set. An input over it gives `LIMIT_EXCEEDED` before parsing.
  - After the schema check, a graph over `max_functions` (256), `max_blocks` per function (256), `max_ops` per block (1,024), or `max_params` per function or block (16) gives one `LIMIT_EXCEEDED` for the first limit exceeded. It names the limit key, the limit, the count, the JSON pointer and the element ID.
