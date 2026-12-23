---
id: D-35
title: "Foundation: outside calls"
status: decided
decision: "The only network call is the LLM adapter, with a timeout, bounded retry with backoff on rate-limit and server errors, and recorded replies. Local tools are called with argument vectors (no shell), and their versions are recorded."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-17"
---

# D-35 Foundation: outside calls

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-17): "Accept as recommended".

Earlier reasoning: REQ-01, REQ-07 and REQ-15.

## Alternatives

- No retries.
