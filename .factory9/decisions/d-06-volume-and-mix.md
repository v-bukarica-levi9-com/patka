---
id: D-06
title: "Volume and mix"
status: assumed default
decision: "There is no throughput or size target. Design for small modules like the examples: 3 functions with at most 4 blocks each (MD:96-318), one user or pipeline per CLI run, and test sets of thousands of cases rather than millions. Only REQ-15 measures performance, and it measures rather than gates."
decided_by: intake-reviewer
date: 2026-12-22
owner: architect
---

# D-06 Volume and mix

## Reason

The material gives no volume numbers. The reference examples are the only sizing evidence. Exhaustive checks are the exception: exhaustive sumTo over 0..1,000,000 takes 500,000,500,000 loop iterations (measured by computation, see the intake review), so exhaustive checks only apply to small domains.

## Alternatives

- Set explicit limits now, such as a maximum number of functions or blocks (no material supports a number).
