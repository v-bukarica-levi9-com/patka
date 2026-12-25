---
{id: D-84, title: AC-31's CLI part (alg prints JSON status ERROR with exit 130 on SIGINT or SIGTERM) is proved in row 010 by a probe program that uses the runner's signal handling and cancellation; the alg end-to-end signal test moves to row 009., status: decided, decision: 'Row 010 builds and tests kill, cleanup within 2 s, exit 130 and never-PASS through verify::runner and a probe in crates/verify/examples/. Row 009 adds a test: SIGTERM during `alg run` on the sleeper gives one JSON object with status ERROR, exit 130, no child and no temporary folder left.', decided_by: vedran.bukarica, date: '2026-12-25'}
---

## Reason

No alg command starts a child before row 009 (run), and row 009 depends on row 010; CLI-OUT-02 already maps an interruption to ERROR and exit 130. The system spec said: AC-31: On SIGINT or SIGTERM during a run, the CLI kills its children and removes its temporary folders within 2 s. Its JSON status is ERROR with exit code 130 (D-45). (work item 010-sandboxed-runner).
