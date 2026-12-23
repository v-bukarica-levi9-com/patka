---
id: D-19
title: "Diagram display and editing in the first release"
status: decided
decision: "The first release has an interactive graphical IDE, a Tauri desktop app with a TypeScript UI (D-51, D-62). It draws, connects, edits and saves algorithm block diagrams (reviewer comment), shows operations, control flow, typed data connections and calls with graph element IDs (REQ-02), and connects function results to arguments (REQ-03). Every edit is a proposed change to the versioned JSON graph that the core validates before it is saved. The CLI render command still writes static diagrams for the Software Factory. The editor is a custom SVG editor (D-57); Blockly is not used (D-63). How the IDE reaches the core: D-55 and D-62."
decided_by: vedran.bukarica
date: 2026-12-23
owner: client
question: "Q-08"
---

# D-19 Diagram display and editing in the first release

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-08): "Interactive web editor in the first release". The reviewer comment adds: a graphical IDE for drawing, connecting, editing and saving block diagrams; MD:545 already names the editor as a deliverable.

Earlier reasoning: MD:15 promises visual diagrams and validated diagram edits, and MD:512 plans to evaluate Blockly, but REQ-02 only asks the system to display, and REQ-03 does not say where edits come from. An interactive web editor would add a web UI with its own foundation questions.

## Alternatives

- A read-only local web viewer plus CLI edits.
- No interactive editor: rendered diagrams plus edits through the agent and CLI (the earlier recommendation; not chosen).
