---
id: "011"
feature: verify-checks
intent: "Run the mandatory checks and aggregate a status that never passes on FAIL, UNKNOWN or NOT_RUN (WP-05, REQ-11, REQ-13)."
scope: "The `verify` command: static validation, generated tests, differential (interpreter worker), mode agreement, exhaustive with NOT_APPLICABLE, coverage report, aggregation and deterministic output, batching with the per-case and per-child time limits and the per-kind memory limits of section 10.1, and the limits-fit test for the 1,000-case sumTo run."
depends_on: ["004", "008", "009"]
acs: [AC-32, AC-33, AC-34, AC-35, AC-36, AC-37, AC-86]
---

# 011 verify-checks

**Part**: A (now)

**Covers**: REQ-11, REQ-13, NFR-01, NFR-02, NFR-03, RS-04, RS-07, D-25, D-26, D-54

**Acceptance criteria**: AC-32, AC-33, AC-34, AC-35, AC-36, AC-37, AC-86. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Positive, mutant, timeout, not-run and empty-set fixtures, the determinism test, the release-profile limits-fit test (`cargo test --release -p verify --test limits_fit`).

**Completion evidence**: The verify output for correct and mutant sumTo, and the `timings` of the limits-fit run.
