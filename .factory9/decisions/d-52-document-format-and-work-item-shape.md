---
id: D-52
title: "Specs and work items are Markdown; each work item has acceptance criteria, automated tests and completion evidence"
status: decided
decision: "All specifications and the dependency-ordered work items (roadmap rows) are Markdown files. Each work item states its dependencies, the requirements it covers, its acceptance criteria, the automated tests that check them, and the completion evidence it must produce (for example test output, an evidence package or a report)."
decided_by: vedran.bukarica
date: 2026-12-23
---

# D-52 Document format and work item shape

## Reason

The reviewer comment of 2026-12-23: "All specifications and dependency-ordered work items must be Markdown files" and "Each work item must include acceptance criteria, automated tests and completion evidence". The work item already asks for dependencies, requirements and acceptance criteria per roadmap row.

## Alternatives

- JSON or YAML work items (like the JSON spec file): machine-readable, but the comment asks for Markdown.
