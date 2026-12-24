---
code:
  levi9-demo/test-domain/patak:
    sources: [crates/cli/Cargo.toml, crates/cli/src/*.rs, crates/model/src/*.rs, schemas/cli-output-0.1.schema.json, schemas/cli/version-0.1.schema.json, crates/cli/tests/cli_help.rs, crates/cli/tests/cli_logs.rs, crates/cli/tests/cli_usage.rs, crates/cli/tests/cli_version.rs, crates/cli/tests/one_object.rs, crates/cli/tests/schema.rs, crates/cli/tests/common/mod.rs]
    based_on: 736efda42e0e2da09ac69a531f4c7a9dda19d778
---

# cli-output

The `alg` command line writes one JSON result object on stdout, maps its status to an exit code, and sends logs to stderr only.

## Requirements

- **CLI-OUT-01**: Every `alg` call except a help call writes exactly one JSON object to stdout, followed by one newline: `{schemaVersion, command, status, diagnostics, artifacts, result}`. It validates against `schemas/cli-output-0.1.schema.json`. `schemaVersion` is `"0.1"`. `status` is one of `PASS`, `FAIL`, `UNKNOWN`, `NOT_RUN` and `ERROR`. `artifacts` items are `{kind, path, sha256}`. No other top-level field is allowed.
- **CLI-OUT-02**: The exit code follows the status. `PASS` is 0. `FAIL`, `UNKNOWN` and `NOT_RUN` are 1. `ERROR` is 2 for a usage error, 3 for input rejected before processing, 4 for a tool or environment error (including a failed write to stdout), and 130 for an interruption.
- **CLI-OUT-03**: A usage error gives status `ERROR`, exit 2, and one diagnostic `USAGE_ERROR` (severity `error`) whose message names the wrong argument. Its `command` is `null` when no subcommand was recognised.
- **CLI-OUT-04**: The binary is named `alg`. `alg --version` (or `-V`) gives status `PASS`, exit 0, and `result` `{cliVersion, graphSchemaVersion, semanticsVersion, abiVersion}`, read from `model::versions`.
- **CLI-OUT-05**: Logs are `tracing` events on stderr only, with the verbosity flags `-q` (errors only), none (info), `-v` (debug) and `-vv` (trace). Each call logs `command_started` (command) and `command_finished` (status, exit_code, duration_ms).
- **CLI-OUT-06**: A help call, `-h` or `--help` with only valid other arguments, prints human-readable usage text on stdout and exits 0. Help combined with an invalid argument is a usage error. A help or version flag given more than once counts once.
