# Draw and edit diagrams with a custom SVG editor

## Context

The IDE must show operations, control flow, typed data connections and calls, each linked to its graph element, and
reject an incompatible connection with its location.

## Decision

A custom editor written in TypeScript draws the diagram as SVG from a layout that the Rust `render` crate computes. Each
shape carries its graph element ID. Each gesture becomes a proposed change that the Wasm validator checks before it
touches state. State is only the graph and contract with undo and redo. Every editing action also works from the keyboard
or a side panel. Graph names and agent text are set as text, never as HTML. Blockly and diagram libraries are not used.

## Consequences

- Full control over typed connections, labelled edges and element IDs.
- The project owns the editor code and its accessibility.
- A prototype comes first, to prove it can draw the reference graphs.

## Alternatives

- React Flow after a short comparison: not chosen.
- Blockly, either as the editing canvas or for the operations inside a block: not chosen.
- Rete.js or JointJS: not chosen.
