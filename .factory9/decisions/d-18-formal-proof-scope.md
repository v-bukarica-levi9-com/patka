---
id: D-18
title: "Which checks need a formal proof and over which domain"
status: decided
decision: "No check needs a formal proof in the first release. Exhaustive checks over small finite domains take its place (mandatory per D-26; what counts as small is D-54). REQ-16 and WP-09 (Z3 or Alive2) stay in the later iteration (D-10), and their result never gates the first-release PASS."
decided_by: vedran.bukarica
date: 2026-12-23
owner: client
question: "Q-07"
---

# D-18 Which checks need a formal proof and over which domain

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-07): "Exhaustive checks for small finite domains instead of proof".

Earlier reasoning: Work item decision 7, MD:539. REQ-16 is P1 and out of the first release (D-10). The sumTo loop runs up to 1,000,000 iterations, so a bounded model needs either an invariant or a stated unrolling bound, which is a WP-09 question.

## Alternatives

- Require a formal proof for sumTo in the first release (pulls REQ-16 into P0).
- No proof and no exhaustive check in the first release, with a Z3 experiment later (the earlier recommendation; not chosen).
