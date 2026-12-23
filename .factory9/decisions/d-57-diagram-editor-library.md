---
id: D-57
title: "Foundation (web UI): diagram editor"
status: decided
decision: "A custom SVG editor, written in TypeScript for this project, draws and edits the typed graph: functions, blocks with parameters, operations, typed data connections, labelled control-flow edges with branch arguments, and calls between functions, each linked to its graph element ID (REQ-02). Each connect or edit gesture is checked by the browser core's validator (D-55) before it becomes a proposed change; an incompatible connection is rejected with its location (REQ-03). No diagram library, and no Blockly (D-63)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-27"
---

# D-57 Foundation (web UI): diagram editor

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-27): "A custom SVG editor". This replaces the intake reviewer's recommendation (compare React Flow and Blockly in WP-08). The graph model (MD:58, MD:331) uses blocks with SSA values, block parameters and typed connections.

Consequences: WP-08's visual-editor research (MD:497, MD:512) no longer chooses a library. The intake reviewer recommends that the roadmap turn it into a prototype row of the custom editor on sumTo and boundedSum before the IDE rows (D-13). Layout (placing blocks and routing edges) is now project code, and keyboard operation (D-60) must be built in.

## Alternatives

- React Flow (xyflow) after a short comparison (the earlier recommendation; not chosen).
- Blockly without a comparison (the spec's candidate).
- Rete.js or JointJS.
