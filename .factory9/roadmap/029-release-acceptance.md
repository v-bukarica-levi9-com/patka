---
id: "029"
feature: release-acceptance
intent: "Accept the release candidate on the macOS and Windows machines, with their performance reports and the owner's sign-off (target). Needs D-47 and D-48."
scope: "Rerun of the e2e and measure on the release candidate on macOS ARM64 and Windows x86_64, the hand check of the macOS app, the owner's acceptance."
depends_on: ["018", "019", "020", "028"]
acs: [AC-79, AC-80, AC-81, AC-82]
---

# 029 release-acceptance

**Part**: B (target)

**Covers**: REQ-15, D-03, D-11, D-14, D-39, D-59, D-64

**Acceptance criteria**: AC-79, AC-80, AC-81, AC-82. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: e2e and measure runs, the manual checklist.

**Completion evidence**: The JUnit and REQ-15 reports, `docs/release/macos-app-checklist-<version>.md`, `docs/release/acceptance-<version>.md`.
