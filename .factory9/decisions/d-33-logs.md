---
id: D-33
title: "Foundation: logs"
status: decided
decision: "Structured logs (tracing) to stderr with a verbosity flag; JSON results on stdout only; check logs stored in the evidence package."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-16"
---

# D-33 Foundation: logs

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-16): "Accept as recommended".

Earlier reasoning: D-15 needs a clean stdout, and MD:459 puts logs in the manifest.

## Alternatives

- Plain text logs mixed with output.
