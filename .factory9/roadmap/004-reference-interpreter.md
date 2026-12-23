---
id: "004"
feature: reference-interpreter
intent: "Give an independent executable semantics that checks translation and computes corpus expectations (WP-05)."
scope: "interp crate: checked i64 semantics, branches, loops, calls, error propagation, step trace. The worker mode comes in row 011."
depends_on: ["002"]
acs: [AC-12, AC-13, AC-14]
---

# 004 reference-interpreter

**Part**: A (now)

**Covers**: REQ-04, REQ-05, RS-02, RS-03, RS-06

**Acceptance criteria**: AC-12, AC-13, AC-14. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Unit tests with the boundary table.

**Completion evidence**: Test output.
