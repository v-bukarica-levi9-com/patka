---
id: "015"
feature: llm-provider-adapter
intent: "Call the client's LLM provider safely, with a timeout, retry and no key leak. Waits for D-21."
scope: "One provider adapter behind the row 014 trait, key handling, log events. The provider is named by D-21 (open)."
depends_on: ["014"]
acs: [AC-47, AC-48]
---

# 015 llm-provider-adapter

**Part**: A (now)

**Covers**: D-21, D-32, D-35

**Acceptance criteria**: AC-47, AC-48. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Fake-server tests, the canary test.

**Completion evidence**: Test output.
