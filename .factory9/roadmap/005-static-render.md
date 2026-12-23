---
id: "005"
feature: static-render
intent: "Show operations, control flow, typed data edges and calls linked to element IDs (WP-02, REQ-02)."
scope: "render crate (layout JSON and SVG) and the `render` command. No interactive editing."
depends_on: ["002"]
acs: [AC-15, AC-16]
---

# 005 static-render

**Part**: A (now)

**Covers**: REQ-02, REQ-03, RS-03

**Acceptance criteria**: AC-15, AC-16. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Golden SVG and layout tests, the SVG parse test for boundedSum.

**Completion evidence**: Golden files for sumTo, minimum and boundedSum.
