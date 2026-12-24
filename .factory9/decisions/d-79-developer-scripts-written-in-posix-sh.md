---
{id: D-79, title: Developer scripts written in POSIX sh, status: decided, decision: 'The rule applies to the alg CLI and the app; developer scripts in scripts/ may be shell, with arguments passed as "$@" and version values validated (THR-03, THR-04).', decided_by: vedran.bukarica, date: '2026-12-24'}
---

## Reason

The scripts must run on a machine with nothing installed, before any Rust toolchain exists. The system spec said: Section 8 Outside calls: local tools by argument vectors only, never a shell (D-35); Security baseline: no shell (D-40). (work item local-setup-tools).
