---
id: D-49
title: "Foundation: web UI questions"
status: decided
decision: "The first release has a web UI: the interactive graphical IDE (D-19) in TypeScript (D-51). Its foundation rows are D-55 (delivery and connection to the core), D-56 (framework, build and packages), D-57 (diagram editor library), D-58 (state, saving and API types), D-59 (tests), D-60 (webview support and accessibility), D-61 (security), D-62 (Tauri desktop app), D-63 (no Blockly), D-66 (IDE build and browser core), D-67 (desktop app structure) and D-68 (desktop app platforms and packaging)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-08"
---

# D-49 Foundation: web UI questions

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-08): "Interactive web editor in the first release". The reviewer comment adds a TypeScript graphical IDE as the proposed stack. A web UI has its own foundation questions. No foundation skill is in the context (`context_search` for a foundation skill returned only the two spec files), so the rows below are recommended from the stack.

## Alternatives

- No web UI rows (only valid without a web UI; the answer rules this out).
