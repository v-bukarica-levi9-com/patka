---
id: "012"
feature: evidence-manifest
intent: "Store provenance that lets a failed check be reproduced and detects any later change (WP-05, REQ-12)."
scope: "manifest-0.1 schema and writer, the reproduction command, and the `evidence` command with its re-hash."
depends_on: ["011"]
acs: [AC-38, AC-39, AC-40]
---

# 012 evidence-manifest

**Part**: A (now)

**Covers**: REQ-12, RS-08, D-22, D-36

**Acceptance criteria**: AC-38, AC-39, AC-40. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Schema test, reproduction test, stale and missing-file tests.

**Completion evidence**: An evidence package for sumTo.
