# Every command prints one JSON object, with a schema

## Context

The existing Software Factory and other pipelines drive the CLI and must read its result without parsing text.

## Decision

Each command writes one JSON object to stdout: `{schemaVersion, command, status, diagnostics, artifacts, result}`.
Logs are structured `tracing` events on stderr. Each command's output has a versioned JSON Schema in `schemas/cli/`,
and tests validate real output against it. Exit codes: 0 PASS; 1 FAIL, UNKNOWN or NOT_RUN (including validation
diagnostics); 2 usage error; 3 input rejected before processing; 4 tool or environment error; 130 interrupted. A
diagnostic carries a stable code, a message, the element ID, the graph version and a JSON pointer. Command names follow
the specification (`validate`, `render`, `compile`, `generate-tests`, `verify`, `evidence`), with `propose`, `diff`,
`accept`, `run` and `measure` added. The factory's own naming conventions may change the names later.

## Consequences

- Pipelines need only the status and the exit code.
- Stdout stays clean, so logging must never print there.
- A changed output field needs a schema version change.

## Alternatives

- A JSON Lines event stream per command: needed only if the factory consumes events.
- Both a final object and an event stream.
- Wait for the factory's conventions before defining anything: it would block the integration work.
