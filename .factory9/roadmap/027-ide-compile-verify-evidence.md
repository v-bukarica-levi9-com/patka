---
id: "027"
feature: ide-compile-verify-evidence
intent: "Generate tests, compile, run, verify and view the evidence from the IDE through the same core code as the CLI (D-62, D-67)."
scope: "The app commands generate_tests, compile, run, verify, read_evidence and cancel, the evidence view with counterexamples linked to elements, and cancel and close cleanup."
depends_on: ["012", "025"]
acs: [AC-74, AC-75]
---

# 027 ide-compile-verify-evidence

**Part**: A (now)

**Covers**: REQ-11, REQ-13, D-45, D-62, D-67

**Acceptance criteria**: AC-74, AC-75. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Command tests, the cancel cleanup test.

**Completion evidence**: Test output.
