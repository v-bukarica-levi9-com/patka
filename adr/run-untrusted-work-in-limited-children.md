# Run all untrusted or generated work in limited child processes

## Context

Graphs, contracts and agent replies come from users and from an LLM. Compiled artifacts are generated programs. Any of
them may loop forever, use too much memory or crash.

## Decision

Inputs are checked in a fixed order: byte size, schema version, schema, counts, then validation. Code generation, the
interpreter, the artifacts and the wasmtime worker all run in child processes. Each child gets an empty temporary
folder, an allowlisted environment, a wall-clock timer in the parent and a memory limit. On Linux the limit is
`RLIMIT_AS` and a new network namespace blocks the network. On macOS the limit is `RLIMIT_DATA` or memory polling,
whichever works when measured, and the network is blocked by construction. On Windows a Job Object sets the memory limit
and kills the child when it closes. Before a native artifact runs, its imported symbols are checked against an
allowlist that has no socket or name-resolution function. Nothing is started through a shell. Limits are config values
with defaults and are written into the manifest.

## Consequences

- A hostile graph or a slow artifact gives `UNKNOWN` or `FAIL`, not a hang.
- The runner is the only place that starts children, so the rules are in one place.
- There is no supported per-process network block on macOS, so the import check carries that guarantee.

## Alternatives

- Run artifacts in-process: a crash takes the tool down, and there is no isolation.
