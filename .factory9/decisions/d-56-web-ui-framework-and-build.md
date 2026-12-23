---
id: D-56
title: "Foundation (web UI): framework"
status: decided
decision: "No UI framework. The IDE is a plain TypeScript page (strict mode) in a top-level `ide/` folder. The page runs in the Tauri app's webview (D-62). Blockly is not used (D-63, Q-30). Build tool, packages and lint gates: D-66."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-26"
---

# D-56 Foundation (web UI): framework

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-26): "No framework: Blockly in a plain TypeScript page". This replaces the intake reviewer's recommendation (React, Vite, pnpm). The answer to Q-27 (D-57) chose a custom SVG editor, which is a different editor from Blockly, so the Blockly part was asked in Q-30. The answer is that Blockly has no role (D-63). The answer names no build tool or package manager; the intake reviewer's default for those is D-66.

## Alternatives

- React with TypeScript and Vite (the earlier recommendation; not chosen).
- Svelte or SvelteKit.
- Vue.
