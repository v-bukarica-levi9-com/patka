# Store all state as files identified by SHA-256

## Context

The system is a local tool, not a service. Evidence must show exactly which graph, contract, test set and artifact it
covers.

## Decision

There is no database and no stored service state. The graph, contract, test set, artifacts and manifest are files in
the caller's folders. Each is identified by its SHA-256. A test set records the hashes of the graph and contract it was
made from. The manifest records the hash of every input and artifact, the tool versions, the effective config, the seed
and a reproduction command. A changed hash makes earlier evidence stale, so a new `verify` run is needed. Output is
sorted, so the same inputs, seed and config give byte-identical results. Timings sit in a separate object.

## Consequences

- Evidence can be checked later by re-hashing.
- Nothing needs installing or migrating.
- There is no history. Callers keep the files they want to keep.

## Alternatives

- An embedded database such as SQLite for runs: not needed, because every record is already a hashed file.
