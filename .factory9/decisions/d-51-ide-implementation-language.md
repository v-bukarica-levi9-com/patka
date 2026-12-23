---
id: D-51
title: "Implementation language of the graphical IDE"
status: decided
decision: "The graphical IDE is written in TypeScript. The compiler core and CLI are Rust (D-07)."
decided_by: vedran.bukarica
date: 2026-12-23
---

# D-51 Implementation language of the graphical IDE

## Reason

The reviewer comment of 2026-12-23: "Rust compiler core and TypeScript graphical IDE as the proposed stack". It matches the Q-01 answer (Rust) and the Q-08 answer (interactive web editor). The spec's visual-editor candidate, Blockly, is a JavaScript library (MD:512).

## Alternatives

- A Rust UI compiled to Wasm (such as egui or Leptos): one language, but a less mature diagram-editing ecosystem.
