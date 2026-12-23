---
id: "002"
feature: graph-schema-and-semantics
intent: "Fix schema 0.1, its versions and its size limits, so that every tool reads the same model (WP-01)."
scope: "Graph JSON Schema and model types, version and size-limit checks for all schemas, docs/semantics-0.1.md and docs/abi-0.1.md. No validation rules beyond the schema."
depends_on: ["001"]
acs: [AC-04, AC-05, AC-06, AC-07]
---

# 002 graph-schema-and-semantics

**Part**: A (now)

**Covers**: REQ-04, NFR-04, D-24, D-27, D-28, D-40, D-41

**Acceptance criteria**: AC-04, AC-05, AC-06, AC-07. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Schema tests on the MD example and bad fixtures, the doc and enum consistency test.

**Completion evidence**: Test output.
