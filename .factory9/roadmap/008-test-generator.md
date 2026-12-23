---
id: "008"
feature: test-generator
intent: "Generate reproducible cases and coverage targets from the contract and the graph (WP-04, REQ-10)."
scope: "testgen crate and the `generate-tests` command: reference, boundary, random and coverage cases, and uncovered targets with their reasons."
depends_on: ["003", "007"]
acs: [AC-22, AC-23, AC-24]
---

# 008 test-generator

**Part**: A (now)

**Covers**: REQ-10, NFR-01, D-26

**Acceptance criteria**: AC-22, AC-23, AC-24. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Determinism test across processes, boundary tests.

**Completion evidence**: A test set for sumTo with seed 42.
