---
id: D-41
title: "Foundation: database and migrations"
status: decided
decision: "No database. The graph, contract, test set, manifest and CLI-output schemas carry a version; unsupported versions are rejected before compilation (NFR-04); no automatic migration in the first release."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-20"
---

# D-41 Foundation: database and migrations

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-20): "Accept as recommended".

Earlier reasoning: NFR-04.

## Alternatives

- Automatic migration of older schema versions.
