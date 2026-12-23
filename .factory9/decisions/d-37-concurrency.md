---
id: D-37
title: "Foundation: concurrency"
status: decided
decision: "One CLI process per command. Checks run in child processes with limits and may run in parallel, with results sorted deterministically so output and manifest are byte-stable (NFR-01)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-17"
---

# D-37 Foundation: concurrency

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-17): "Accept as recommended".

Earlier reasoning: NFR-01 and NFR-02.

## Alternatives

- Strictly sequential execution.
