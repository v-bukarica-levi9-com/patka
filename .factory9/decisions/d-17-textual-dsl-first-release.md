---
id: D-17
title: "Textual DSL in the first release"
status: decided
decision: "No textual DSL in the first release. The versioned JSON graph is the only authoritative form. REQ-17 is evaluated in the later iteration."
decided_by: vedran.bukarica
date: 2026-12-23
owner: client
question: "Q-06"
---

# D-17 Textual DSL in the first release

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-06): "No; the JSON graph is the only form; REQ-17 later".

Earlier reasoning: Work item decision 6. The work item already puts REQ-17 (P1) in a later iteration, and the JSON assumptions say the graph is the authoritative model (JSON:24). This is raised for explicit confirmation, as the work item asks.

## Alternatives

- Add a minimal textual form in the first release (adds a parser, a printer and round-trip tests to the P0 scope).
