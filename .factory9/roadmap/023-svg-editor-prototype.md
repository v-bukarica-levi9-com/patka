---
id: "023"
feature: svg-editor-prototype
intent: "Prove that the custom SVG editor can draw the reference graphs before the IDE rows (D-13, D-57)."
scope: "Read-only drawing of sumTo, minimum and boundedSum from the layout JSON, with element IDs. No editing."
depends_on: ["022"]
acs: [AC-65]
---

# 023 svg-editor-prototype

**Part**: A (now)

**Covers**: REQ-02, D-13, D-57

**Acceptance criteria**: AC-65. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Vitest DOM tests.

**Completion evidence**: docs/ide/editor-prototype.md.
