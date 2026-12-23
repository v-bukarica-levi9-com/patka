---
id: "026"
feature: ide-agent-panel
intent: "Prompt the agent from the IDE and review graph and contract changes separately (D-20, REQ-14)."
scope: "The app propose command, the panel with separate graph and contract changes and ambiguities, and the app `accept` command for the graph and, as a separate action, the contract."
depends_on: ["014", "025"]
acs: [AC-72, AC-73]
---

# 026 ide-agent-panel

**Part**: A (now)

**Covers**: REQ-01, REQ-14, D-20, D-58, D-61

**Acceptance criteria**: AC-72, AC-73. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Panel tests with a recorded reply, the canary test.

**Completion evidence**: Test output.
