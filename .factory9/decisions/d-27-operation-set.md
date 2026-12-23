---
id: D-27
title: "Operation set of schema 0.1"
status: decided
decision: "Schema 0.1 operations: i64 constants and add, sub, mul, div, rem, neg; i64 comparisons eq, ne, lt, le, gt, ge returning bool; bool constants and not, and, or, xor, eq, ne (no short-circuiting, MD:77); call; terminators br, condbr and ret."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-13"
---

# D-27 Operation set of schema 0.1

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-13): "i64 add/sub/mul/div/rem/neg; eq/ne/lt/le/gt/ge; bool not/and/or/xor/eq/ne; constants; call; br/condbr/ret".

Earlier reasoning: REQ-04 lists +, -, *, /, %, comparisons and logical branching (MD:340), while MD:75 adds negation. The examples use only add, lt and call. No encoding for bool constants is shown, although MD:94 shows i64 constants as decimal strings.

## Alternatives

- Minimal: no bool operators, so logic is expressed only through control flow.
- No neg (write it as 0 - x).
