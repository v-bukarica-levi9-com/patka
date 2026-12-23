# Check correctness with independent implementations

## Context

A test that compares the compiler with itself proves nothing. A generated test passing does not prove correctness for all
inputs.

## Decision

Three independent paths decide a result. The contract evaluator computes expected values from the behaviour contract
with arbitrary-precision integers, without running the implementation. The reference interpreter executes the graph
directly. The native artifact is the compiled result. The interpreter and the compiler never depend on each other, and
the contract evaluator depends on neither. The mandatory checks are static validation, contract tests on the artifact in
both optimization modes, differential tests between the interpreter and the artifact, agreement between unoptimized and
optimized results, and exhaustive checks over small finite domains. Branch coverage is reported, and an uncovered path
records its reason and search bound without failing.

## Consequences

- A change to one operation shows up as FAIL with the input, the expected result and the actual result.
- The code structure must keep the three crates apart. A layering test enforces it.
- A PASS applies only to the declared scope of each check.

## Alternatives

- Make branch coverage of every path mandatory: `sumTo` could never pass.
- No exhaustive check in the mandatory set: not chosen.
- Require formal proof in the first release: see `defer-formal-proof.md`.
