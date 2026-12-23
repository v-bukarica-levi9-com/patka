---
id: D-42
title: "Foundation: API contract"
status: decided
decision: "Versioned JSON Schema files in the repository for the graph, contract, test set, manifest and each CLI command's output. CLI tests validate their own output against them. The IDE uses the same schemas (D-58)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-20"
---

# D-42 Foundation: API contract

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-20): "Accept as recommended".

Earlier reasoning: REQ-14, NFR-04 and section 10.

## Alternatives

- Document the formats in prose only.
