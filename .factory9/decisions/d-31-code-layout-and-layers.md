---
id: D-31
title: "Foundation: code layout and layers"
status: decided
decision: "A Cargo workspace with model, validate, render, interp, codegen, contract, testgen, verify, evidence, agent and cli crates, each depending only toward model. The interpreter is independent of codegen. The TypeScript IDE lives in its own top-level folder (D-56). Added by assumed defaults: a `wasm` crate for the browser core (D-66) and an `app` crate for the Tauri native side (D-67), both depending only toward model."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-15"
---

# D-31 Foundation: code layout and layers

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-15): "Accept as recommended".

Updated 2026-12-23: the Q-25 and Q-29 answers add the webview core and the desktop app. D-66 and D-67 add one crate each, within the accepted rule.

Earlier reasoning: The work packages map onto these parts (MD:489-501). REQ-11 needs the interpreter independent of the compiler.

## Alternatives

- A single crate with modules (simpler, but weaker boundaries for parallel work items).
