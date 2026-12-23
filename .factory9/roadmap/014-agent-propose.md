---
id: "014"
feature: agent-propose
intent: "Turn a prompt into a proposed graph, a draft contract, a diagram and ambiguities, reproducibly through recorded replies (WP-06, REQ-01)."
scope: "The `propose` command, the LLM adapter trait, replay and record, the computed outside-domain ambiguities and changed IDs. No live provider."
depends_on: ["005", "013"]
acs: [AC-44, AC-45, AC-46]
---

# 014 agent-propose

**Part**: A (now)

**Covers**: REQ-01, RS-01, D-08, D-20

**Acceptance criteria**: AC-44, AC-45, AC-46. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Replay tests with recorded replies, invalid-reply tests.

**Completion evidence**: The proposal for the MD example prompt.
