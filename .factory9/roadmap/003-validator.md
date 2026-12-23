---
id: "003"
feature: validator
intent: "Reject invalid graphs with stable codes and element IDs before anything compiles (WP-02, REQ-06)."
scope: "validate crate and the `validate` command, the diagnostics format and docs/diagnostics.md. No rendering."
depends_on: ["002"]
acs: [AC-08, AC-09, AC-10, AC-11]
---

# 003 validator

**Part**: A (now)

**Covers**: REQ-03, REQ-06, NFR-01, NFR-03, RS-05

**Acceptance criteria**: AC-08, AC-09, AC-10, AC-11. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Golden-file tests per rule, the timing test at the limits.

**Completion evidence**: Test output and golden files.
