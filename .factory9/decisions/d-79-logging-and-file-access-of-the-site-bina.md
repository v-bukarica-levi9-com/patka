---
{id: D-79, title: Logging and file access of the site binary, status: decided, decision: The `site` binary writes plain stderr lines and reads and writes files itself., decided_by: vedran.bukarica, date: '2026-12-25'}
---

## Reason

It is a developer tool outside the product layers; depending on model only for event names would tie it to them. The system spec said: Patterns: log with tracing events named in model::events; files are read and written only by cli, app and file-owning crates. (work item project-knowledge-site).
