# Semantics 0.1

Version: 0.1

This document defines what a graph of schema 0.1 means when it runs. The interpreter, the native code, the wasm32 code and the checks all follow it. The graph shape is `schemas/graph-0.1.schema.json`; the rules a graph must satisfy before it runs (types, ids, arity, callees) belong to the validator, not to this document.

## Types

- `i64` is a signed 64-bit integer, from -9223372036854775808 to 9223372036854775807.
- `bool` is `true` or `false`.
- There is no other type: no floating point, no memory, no I/O.

## Values and constants

- Every value is typed and is defined once (SSA). A value is a function parameter, a block parameter or the result of an operation.
- A value must be available on every path to its use.
- An i64 constant is written `{"i64": "<decimal>"}`, a decimal string in the i64 range. A bool constant is `{"bool": true}` or `{"bool": false}`.

## Operations

Operands are evaluated before the operation. All operands are always evaluated: there is no short-circuiting, so `and` and `or` read both operands.

| Operation | Operands | Result | Rule | Errors |
|---|---|---|---|---|
| `add` | i64, i64 | i64 | Sum of the operands | ArithmeticOverflow when the sum is outside the i64 range |
| `sub` | i64, i64 | i64 | First operand minus the second | ArithmeticOverflow when the difference is outside the i64 range |
| `mul` | i64, i64 | i64 | Product of the operands | ArithmeticOverflow when the product is outside the i64 range |
| `div` | i64, i64 | i64 | Quotient truncated toward zero | DivisionByZero when the divisor is 0; ArithmeticOverflow for MIN / -1 |
| `rem` | i64, i64 | i64 | Remainder of the truncating division; it has the sign of the dividend | DivisionByZero when the divisor is 0; ArithmeticOverflow for MIN % -1 |
| `neg` | i64 | i64 | Arithmetic negation | ArithmeticOverflow for the negation of MIN |
| `eq` | i64, i64 or bool, bool | bool | True when the operands are equal | none |
| `ne` | i64, i64 or bool, bool | bool | True when the operands differ | none |
| `lt` | i64, i64 | bool | True when the first is less than the second | none |
| `le` | i64, i64 | bool | True when the first is less than or equal to the second | none |
| `gt` | i64, i64 | bool | True when the first is greater than the second | none |
| `ge` | i64, i64 | bool | True when the first is greater than or equal to the second | none |
| `not` | bool | bool | Logical negation | none |
| `and` | bool, bool | bool | Logical and of both operands | none |
| `or` | bool, bool | bool | Logical or of both operands | none |
| `xor` | bool, bool | bool | True when exactly one operand is true | none |
| `call` | the arguments of the callee | the result of the callee | Runs the function named by `callee` and gives its result | Any error of the callee, unchanged |

MIN is -9223372036854775808. Division and remainder truncate toward zero, so `-7 / 2` is `-3` and `-7 % 2` is `-1`.

## Terminators

Every block ends with exactly one terminator.

| Terminator | Rule |
|---|---|
| `br` | Transfers to the target block and binds the arguments to its parameters |
| `condbr` | Evaluates the bool condition, then transfers along the `then` edge when it is true, and along the `else` edge when it is false |
| `ret` | Ends the function and gives the value |

## Blocks and control flow

- A function starts in its `entry` block, with its parameters bound to the arguments of the call.
- The operations of a block execute in block order, one after the other. Then the terminator executes.
- On a control transfer (`br`, or an edge of `condbr`) the arguments are bound simultaneously to the parameters of the target block: every argument is read before any parameter is written, so `(a, b) <- (b, a)` swaps the values.
- Only the selected branch runs. The operations of the block on the other edge do not execute, and cannot give an error.
- Logical short-circuiting is not an operation. It is written with `condbr`.
- A loop is a back edge that carries the values for the next iteration. A loop may be unbounded.
- Optimization keeps the value and the error status that this document gives. A compiled function and the interpreter give the same result for the same arguments.

## Calls

- A call is direct: `callee` names a function of the same graph, and the signature is checked by the validator.
- The callee runs with the arguments of the call. Its result is the result of the `call` operation.
- Cyclic calls (recursion, direct or through other functions) are rejected in the first version.

## Errors

- A run gives a value, or one error: ArithmeticOverflow or DivisionByZero. After an error nothing more runs, and no value is given.
- An error in a callee propagates to its caller, and on to the caller's caller, unchanged.
- The error is the first one in execution order.
- The status codes of the native export are in `docs/abi-0.1.md`.

## Limits and timeouts

- Loops may not terminate. The language does not bound them.
- Checks run in an isolated child process with a time limit and a memory limit.
- A check that reaches its time limit has the status `UNKNOWN`. A timeout is never a pass and never a failure.
- The limits of the input (sizes and counts) are checked before a graph runs; see section 10.1 of the system spec.
