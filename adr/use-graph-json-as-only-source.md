# The versioned JSON graph is the only authoritative form

## Context

Users, AI agents, the CLI and the IDE all read and change the same algorithm. A second representation, such as a text
language, would need a parser and a round trip that preserves meaning.

## Decision

The algorithm is a versioned, typed JSON graph (schema 0.1). Every tool changes it only through validated changes.
There is no textual DSL in the first release. i64 values in files are decimal strings, never JSON numbers, so no value
loses precision. Each file format carries a `schemaVersion`, and an unsupported version is rejected before any other
processing. There is no automatic migration.

## Consequences

- One model means the agent, the diagram and the compiler cannot disagree.
- JSON Schemas in `schemas/` are the contract, and the TypeScript types are generated from them.
- Humans do not edit text by hand. They use the IDE or an agent.
- A textual form, and the round trip graph to text to graph, is left for a later iteration.

## Alternatives

- A minimal textual form in the first release: it adds a parser, a printer and round-trip tests to the scope.
