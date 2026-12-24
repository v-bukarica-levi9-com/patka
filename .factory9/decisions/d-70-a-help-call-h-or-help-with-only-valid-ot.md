---
{id: D-70, title: A help call (`-h` or `--help` with only valid other arguments) prints human-readable usage text on stdout with exit 0 and no JSON object (AC-15). Help with an invalid argument is a usage-error envelope., status: decided, decision: 'Help is not a command: it prints plain usage text for a person. Every other call, `--version` and usage errors included, writes exactly one envelope.', decided_by: vedran.bukarica, date: '2026-12-23'}
---

## Reason

Help is read by a person at a terminal, and a pipeline never calls it. Help text escaped inside a JSON string is unreadable. The system spec said: AC-03 and section 5.3: every command writes exactly one JSON object to stdout. (work item 001-workspace-foundation).
