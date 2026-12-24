---
{id: D-71, title: 'The gate run inside a container built from `.devcontainer/` on Linux ARM64, with the printed tool versions, is a named manual check, ''Dev Container gate run'' (AC-05), not a T1 test.', status: decided, decision: 'The file-level parts of system AC-02 are T1 tests (AC-04, AC-06, AC-07). Only building the container and running the gates and version commands in it is manual, and its output is attached as the row''s completion evidence.', decided_by: vedran.bukarica, date: '2026-12-23'}
---

## Reason

No test inside the process can build and enter a container. The roadmap row already names this run as the completion evidence. The system spec said: AC-02 is tier T1 (cargo test in the Dev Container on Linux ARM64). (work item 001-workspace-foundation).
