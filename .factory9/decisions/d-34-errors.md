---
id: D-34
title: "Foundation: errors"
status: decided
decision: "Typed errors per crate. Diagnostics carry a stable code, a message, the graph version and the element ID (NFR-03). Language errors (ArithmeticOverflow, DivisionByZero) are values, not tool errors. Exit codes as in D-15."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-16"
---

# D-34 Foundation: errors

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-16): "Accept as recommended".

Earlier reasoning: REQ-06 and NFR-03.

## Alternatives

- Free-text errors.
