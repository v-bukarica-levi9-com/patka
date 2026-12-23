# Verify wasm32 artifacts in an embedded wasmtime

## Context

A wasm32 target needs a runner that works on the factory's Linux ARM64 workers and can be limited like other children.

## Decision

A wasm32 artifact is a core Wasm module with no imports (no WASI, because the language has no I/O). The `verify` crate
runs it in a wasmtime worker with a pinned version, a time limit by fuel or epoch interruption and a memory limit, and
maps outcomes to statuses as for native artifacts. Both optimization modes apply. Running wasm32 artifacts inside the IDE
is not part of the first release.

## Consequences

- wasm32 results are checked in the factory, not only on client machines.
- No imports means no network or file access by construction.
- Wasmtime's configuration must avoid a large address reservation. Its settings are documented in `docs/assumptions.md`.

## Alternatives

- A WASI command module run by the wasmtime CLI as a child process: it adds a WASI version and a second tool to pin.
- Run wasm32 artifacts in Node.js or in the browser.
- Also run wasm32 artifacts in the IDE in the first release.
