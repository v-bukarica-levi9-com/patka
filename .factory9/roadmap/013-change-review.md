---
id: "013"
feature: change-review
intent: "Let any agent or user propose graph and contract changes that are reviewed separately and accepted explicitly (WP-06, REQ-14)."
scope: "proposal-0.1 schema, and the `diff` and `accept` commands in the agent crate. No LLM call."
depends_on: ["003", "007"]
acs: [AC-41, AC-42, AC-43]
---

# 013 change-review

**Part**: A (now)

**Covers**: REQ-14, D-20, D-40, D-58

**Acceptance criteria**: AC-41, AC-42, AC-43. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Diff and accept tests, including the stale base and the pending contract.

**Completion evidence**: Test output.
