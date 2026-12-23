# Choose the compiler backend by measurement, behind an interface

## Context

LLVM and Cranelift are both candidates for generating native code. They differ in compilation time, execution time,
support for checked arithmetic, targets (Windows COFF, wasm32) and integration effort. Nobody has measured them on this
project's programs.

## Decision

The three example algorithms: `sumTo(n)` adds 1 + 2 + … + n with a loop, `minimum(a, b)` returns the smaller of two
numbers, and `boundedSum(n, limit)` calls `sumTo(n)` and then `minimum` with that sum and `limit`.

A timeboxed spike compares them on a seed corpus (arithmetic expressions, branches, loops and function composition,
including the three examples above). The compiler is built only after the spike. LLVM is the backend if the spike is
inconclusive. Code generation sits behind a backend interface in the `codegen` crate. One backend version is
pinned. If Cranelift wins, wasm32 needs its own emitter, and the spike counts that work as integration effort.

## Consequences

- The choice rests on numbers, and the corpus is reused for the performance report.
- The backend can be replaced without changing the validator, interpreter or checks.
- The spike delays the native compiler by one step of the plan.

## Alternatives

- LLVM now, without a spike, and Cranelift measured later as an experiment.
- Cranelift now.
- Both backends in the first release: it doubles the compiler work.
