---
id: D-22
title: "Evidence manifest fields (MD and JSON differ)"
status: decided
decision: "The manifest holds the union, led by the MD: hashes of graph source, contract, test set and artifact; tool versions; target; optimization settings; seed; case count; coverage; per-check results with expected and actual values; logs; and a reproduction command."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-10"
---

# D-22 Evidence manifest fields (MD and JSON differ)

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-10): "Yes: MD wins, union for added detail".

Earlier reasoning: MD:459 lists case count, coverage, logs and a reproduction command. JSON evidence.required (JSON:669-680) lacks all four. REQ-12 needs a failed check to be reproducible, which needs the reproduction command. The work item asks to raise disagreements as open decisions, and it names the MD as the main source.

## Alternatives

- The JSON's shorter list.
