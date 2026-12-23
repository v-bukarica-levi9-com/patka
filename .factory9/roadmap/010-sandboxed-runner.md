---
id: "010"
feature: sandboxed-runner
intent: "Run untrusted executions with time and memory limits, no network and cleanup, with D-25 statuses (NFR-02)."
scope: "Runner in the verify crate for Linux, the case protocol parser, the import allowlist check, signal handling and cleanup. macOS and Windows mechanisms come in rows 018 and 019."
depends_on: ["001"]
acs: [AC-29, AC-30, AC-31]
---

# 010 sandboxed-runner

**Part**: A (now)

**Covers**: NFR-02, D-23, D-25, D-40, D-45

**Acceptance criteria**: AC-29, AC-30, AC-31. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Helper programs for each outcome, network and cleanup tests.

**Completion evidence**: Test output.
