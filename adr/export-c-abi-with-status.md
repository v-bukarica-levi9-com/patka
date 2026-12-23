# Export each function with a C ABI that returns a status

## Context

Compiled functions can fail with ArithmeticOverflow or DivisionByZero. A test program must read both the value and the
error from native code.

## Decision

Each function `f` is exported as the C symbol `f_<id>`: `int32_t f_<id>(<args>, <result>* out)`. i64 is `int64_t` and
bool is `uint8_t`. The return value is a status: 0 OK, 1 ArithmeticOverflow, 2 DivisionByZero. `*out` is written only on
status 0. Windows x86_64 keeps the shape under the Windows x64 calling convention. A wasm32 module has no imports.
Its export takes i64 arguments (bool as i32) and an i32 pointer into the exported `memory`, and returns an i32 status.
The ABI is versioned and written in `docs/abi-0.1.md`.

## Consequences

- Language errors are values in every layer, never crashes.
- A small generated host program can call any export.
- The ABI is stable across backends. Changing it needs a new ABI version.

## Alternatives

- Return a struct that holds the value and the status.
- Signal errors through traps or exit codes: this loses error propagation between calls.
