---
id: "028"
feature: ide-e2e
intent: "Prove section 12 through the IDE and check the real app (D-59, D-60). Checks A-04."
scope: "Playwright e2e of section 12 (prompt, accept graph and contract, generate tests, compile, run, verify, evidence) with a test double that maps each app command to its CLI command (Chromium and WebKit), the tauri-driver smoke test, the axe-core check."
depends_on: ["026", "027"]
acs: [AC-76, AC-77, AC-78]
---

# 028 ide-e2e

**Part**: A (now)

**Covers**: Section 12, D-59, D-60, A-04

**Acceptance criteria**: AC-76, AC-77, AC-78. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Playwright, tauri-driver and axe tests on Linux ARM64.

**Completion evidence**: e2e output, docs/assumptions.md entry.
