---
id: "025"
feature: svg-editor-editing
intent: "Let the user draw, connect, edit and save diagrams, with each change validated (D-19, D-57, REQ-03)."
scope: "Editing actions, validation through the Wasm core, undo and redo, keyboard and side-panel paths, saving."
depends_on: ["023", "024"]
acs: [AC-69, AC-70, AC-71]
---

# 025 svg-editor-editing

**Part**: A (now)

**Covers**: REQ-03, D-19, D-57, D-58, D-60

**Acceptance criteria**: AC-69, AC-70, AC-71. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Vitest action and keyboard tests.

**Completion evidence**: Test output.
