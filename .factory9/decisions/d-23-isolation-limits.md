---
id: D-23
title: "Isolation limits for checks (MD and JSON differ)"
status: decided
decision: "Time and memory limits (MD:79, NFR-02) for both untrusted graph processing and test execution."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-10"
---

# D-23 Isolation limits for checks (MD and JSON differ)

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-10): "Yes: MD wins, union for added detail".

Earlier reasoning: JSON:41 (semantics.termination) names only time limits. MD:79 and NFR-02 (MD:374, JSON:691) name time and memory.

## Alternatives

- Time limits only, as in JSON:41.
