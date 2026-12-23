---
id: "018"
feature: macos-arm64-target
intent: "Build and accept Mach-O artifacts on the release platform (D-11). Needs the macOS ARM64 machine (D-47, D-48)."
scope: "The aarch64-apple-darwin target, the macOS runner mechanisms (timer, memory check or polling fallback, import check), e2e on the macOS machine."
depends_on: ["016"]
acs: [AC-54, AC-55]
---

# 018 macos-arm64-target

**Part**: A (now)

**Covers**: REQ-07, REQ-08, NFR-02, D-11, D-39, D-40

**Acceptance criteria**: AC-54, AC-55. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: e2e and runner helper tests on macOS ARM64.

**Completion evidence**: e2e output from the macOS machine, docs/assumptions.md entry.
