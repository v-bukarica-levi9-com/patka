# Diagnostic codes

Every diagnostic has a stable, upper snake case code. The code list is `DiagnosticCode` in `crates/model/src/diagnostic.rs`.

| Code | Meaning | Status | Exit |
|---|---|---|---|
| `USAGE_ERROR` | The flags or arguments of the command are wrong (no subcommand, an unknown subcommand or flag, `-v` together with `-q`). | `ERROR` | 2 |
| `SCHEMA_INVALID` | The input does not match the graph schema (a wrong shape, an i64 constant that is a JSON number, an operation outside the operation set). | `FAIL` | 1 |
| `VERSION_UNSUPPORTED` | The `schemaVersion` of the input is not supported; the diagnostic names the version found and the supported versions. | `ERROR` | 3 |
| `LIMIT_EXCEEDED` | The input is over a limit; the diagnostic names the limit and the measured value. | `ERROR` | 3 |
