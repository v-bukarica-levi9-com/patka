# Export ABI 0.1

Version: 0.1

This document defines how a compiled function is called from outside. The semantics of the functions are in `docs/semantics-0.1.md`.

## Native symbols

Each function with the id `<id>` is exported as the C symbol `f_<id>`:

```c
int32_t f_<id>(<args>, <result>* out);
```

The arguments come in the order of the function's parameters. The return value is a status code. `*out` is written only when the status is 0.

## Types

| Graph type | C type | Notes |
|---|---|---|
| i64 | `int64_t` | two's complement, 64 bits |
| bool | `uint8_t` | 0 is false, 1 is true |

The result type `<result>` follows the same table.

## Status codes

| Code | Name |
|---|---|
| 0 | OK |
| 1 | ArithmeticOverflow |
| 2 | DivisionByZero |

## Windows x86_64

The same shape and the same types, under the Windows x64 calling convention.

## wasm32

- The export is named `f_<id>`.
- It takes the i64 parameters as i64, and the bool parameters as i32.
- It takes an i32 output pointer into the exported `memory`, and returns an i32 status with the codes above.
- The module has no imports.

## Import allowlist

A native artifact imports only the OS functions that its host program needs to read stdin, write stdout, allocate its fixed buffers and exit. It has no socket, connect or name-resolution function. A wasm32 module has no imports at all.

The list for each target is added to this document by the row that builds that target.
