# Map every check outcome to one of a few statuses

## Context

The overall result must never claim success when a check was uncertain. A pipeline needs a single, stable answer.

## Decision

Statuses are `PASS`, `FAIL`, `UNKNOWN`, `NOT_RUN`, `ERROR`, and `NOT_APPLICABLE` for exhaustive checks only. A timeout
or exceeded memory limit gives `UNKNOWN`. A crash, an abnormal exit or unparseable output gives `FAIL`. A check that
could not start, or has no artifact, gives `NOT_RUN`. An empty mandatory test set gives `UNKNOWN`. The overall status is
`PASS` only if no mandatory check is `FAIL`, `UNKNOWN` or `NOT_RUN`, tested in that order. An exhaustive check over a
domain larger than the limit (default 10,000 inputs, unless the contract declares a smaller exhaustive sub-domain) is
`NOT_APPLICABLE`, which neither passes nor blocks. The mapping lives only in the `verify` crate.

## Consequences

- A pipeline can read one status and an exit code.
- A slow machine gives `UNKNOWN`, not a false `PASS`.
- Anyone changing a limit must keep the sumTo run inside it.

## Alternatives

- Treat every abnormal end as `UNKNOWN`.
- Treat every abnormal end as `FAIL`.
