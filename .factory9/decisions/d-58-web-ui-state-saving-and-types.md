---
id: D-58
title: "Foundation (web UI): state, saving and API types"
status: decided
decision: "The IDE holds the loaded JSON graph and contract as its only state, with undo and redo. Each edit becomes a proposed change that the core validates (in the browser, D-55), with diagnostics shown on the diagram by element ID. Saving writes the file through the Tauri app's native side (D-62, D-67), limited to the open project folder, increments the graph version and records its SHA-256 hash. Graph and contract changes are shown separately, and a contract change needs explicit acceptance (REQ-14). TypeScript types are generated from the JSON Schemas (D-42), never written by hand."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-28"
---

# D-58 Foundation (web UI): state, saving and API types

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-28): "Accept as recommended". Updated for the Q-25 answer: validation runs in the browser core, not through the local API. Saving through a local process is part of the accepted answer; the Q-29 answer makes it the Tauri app's native side (D-62).

Earlier reasoning: the reviewer comment asks for a shared, versioned graph model as the source of truth and for saving diagrams. REQ-14 and AC-08 need versions and hashes.

## Alternatives

- A separate IDE layout model synchronised with the graph (two sources of truth).
- Hand-written TypeScript types.
