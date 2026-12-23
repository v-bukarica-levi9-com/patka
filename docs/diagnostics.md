# Diagnostic codes

Every diagnostic has a stable, upper snake case code. The code list is `DiagnosticCode` in `crates/model/src/diagnostic.rs`.

| Code | Meaning | Status | Exit |
|---|---|---|---|
| `USAGE_ERROR` | The flags or arguments of the command are wrong (no subcommand, an unknown subcommand or flag, `-v` together with `-q`). | `ERROR` | 2 |
