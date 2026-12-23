---
id: D-14
title: "Performance thresholds and reference corpus"
status: decided
decision: "The first release has no pass or fail performance thresholds. WP-07 delivers the REQ-15 report on the reference corpus (D-13) against hand-written C with the same error semantics, at the unoptimized and optimized levels, recording hardware, tool versions, optimization mode and repetition count. The client sets thresholds after the first report."
decided_by: vedran.bukarica
date: 2026-12-23
owner: client
question: "Q-04"
---

# D-14 Performance thresholds and reference corpus

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-04): "Report only; the client sets thresholds after the first report".

Earlier reasoning: MD:367 says to set thresholds from initial measurements and promises no speedup. Work item decision 4. No baseline exists yet, so any number now would be invented.

## Alternatives

- Fix thresholds now (no measurement to base them on).
- Use thresholds relative to C, such as a stated factor, chosen by the client before WP-07 (needs a client number).
