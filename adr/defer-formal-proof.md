# Defer formal proof and the textual language to a later iteration

## Context

The specification lists SMT or other formal checks, and a textual DSL, as later work. Passing generated tests does not
prove correctness for all inputs.

## Decision

No check needs a formal proof in the first release. Exhaustive checks over small finite domains take their place, and
they are mandatory. A formal result (for example from Z3) and a textual DSL are left for a later iteration, and a formal
result would never decide the first release's overall `PASS`. A report states that a PASS holds for the declared scope of
each check only.

## Consequences

- The first release stays small and finishes.
- Claims are bounded: "all cases in this finite domain", not "all inputs".
- Properties over very large domains stay tested, not proven.

## Alternatives

- Require a formal proof for `sumTo` in the first release: it pulls the formal-check requirement into the first release.
- No proof and no exhaustive check in the first release, with a Z3 experiment later: not chosen.
