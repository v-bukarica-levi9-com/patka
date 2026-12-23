---
id: "020"
feature: performance-report
intent: "Measure compile time, run time and size against hand-written C, with no thresholds (WP-07, REQ-15)."
scope: "The extended corpus, C references with the same error semantics, the `measure` command and the report for aarch64-linux-gnu and wasm32. The macOS and Windows reports come in row 029."
depends_on: ["017"]
acs: [AC-59, AC-60]
---

# 020 performance-report

**Part**: A (now)

**Covers**: REQ-15, D-14, D-65

**Acceptance criteria**: AC-59, AC-60. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: C reference correctness test, the measure run.

**Completion evidence**: The JSON and Markdown report.
