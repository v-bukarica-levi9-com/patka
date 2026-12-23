---
id: D-25
title: "Check status for crashes, memory limit and harness errors"
status: decided
decision: "A timeout or exceeded memory limit gives UNKNOWN. A crash, abnormal exit or unparseable output gives FAIL. A check that could not be started, or has no artifact, gives NOT_RUN. An empty mandatory test set gives UNKNOWN (MD:470)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-11"
---

# D-25 Check status for crashes, memory limit and harness errors

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-11): "Timeout or memory limit gives UNKNOWN; crash or bad output gives FAIL; not started gives NOT_RUN".

Earlier reasoning: MD:461-470 defines four statuses but maps only timeout and empty test sets. AC-07 needs every non-PASS path covered.

## Alternatives

- Treat every abnormal end as UNKNOWN.
- Treat every abnormal end as FAIL.
