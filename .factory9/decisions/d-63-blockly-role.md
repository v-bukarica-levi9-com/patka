---
id: D-63
title: "Foundation (web UI): role of Blockly next to the custom SVG editor"
status: decided
decision: "Blockly is not used. The custom SVG editor (D-57) is the only diagram editor, in a plain TypeScript page with no framework (D-56)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-30"
---

# D-63 Foundation (web UI): role of Blockly next to the custom SVG editor

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-30): "None: the custom SVG editor is the only editor, in a plain TypeScript page". This settles the conflict between the answers to Q-26 ("Blockly in a plain TypeScript page") and Q-27 ("A custom SVG editor").

Earlier reasoning: one editor keeps one mapping to the graph. Blockly's nested statement blocks fit the language's blocks with SSA values, block parameters and typed connections (MD:58) less well than a node-and-edge drawing.

## Alternatives

- Blockly edits the operations inside a block, and the custom SVG editor draws functions, blocks and edges.
- Blockly is the editing canvas, and the custom SVG code only draws static, read-only diagrams.
