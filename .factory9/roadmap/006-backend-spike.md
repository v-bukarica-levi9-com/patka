---
id: "006"
feature: backend-spike
intent: "Choose LLVM or Cranelift by measurement before the compiler is built, and check A-01 and A-06 (WP-08a)."
scope: "The seed corpus with expectations, both backend prototypes on the corpus, the spike report and the backend trait. Not the production compiler."
depends_on: ["004"]
acs: [AC-17, AC-18]
---

# 006 backend-spike

**Part**: A (now)

**Covers**: D-12, D-13, A-01, A-06

**Acceptance criteria**: AC-17, AC-18. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Corpus expectation test, spike measurements.

**Completion evidence**: docs/spike/backend-spike.md with the decision line.
