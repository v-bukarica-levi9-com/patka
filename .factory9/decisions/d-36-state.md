---
id: D-36
title: "Foundation: state"
status: decided
decision: "No database. All state is files (graph, contract, test set, artifact, manifest) addressed by SHA-256 hashes. A changed hash invalidates earlier evidence (AC-08)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-17"
---

# D-36 Foundation: state

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-17): "Accept as recommended".

Earlier reasoning: REQ-12 and AC-08.

## Alternatives

- An embedded database such as SQLite for runs.
