---
id: D-13
title: "Order of the backend spike and the native compiler"
status: decided
decision: "WP-08 is split. WP-08a, the backend spike, depends on WP-01 and blocks WP-03. It also creates a seed reference corpus (one program per category: arithmetic expressions, branches, loops and function composition, including sumTo, minimum and boundedSum), which REQ-08 uses in WP-03 and WP-07 extends. The visual-editor part of WP-08 comes before the IDE rows (since D-57 chose a custom SVG editor, it is a prototype of that editor, not a library comparison). The parser research row is P1."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-03"
---

# D-13 Order of the backend spike and the native compiler

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-03): "Spike first (WP-08a after WP-01, blocks WP-03), LLVM if inconclusive".

Earlier reasoning: Work item: WP-03 needs the WP-08 choice, and the spec does not list this dependency. Measured: in JSON:189-264, WP-03 depends only on WP-01 and WP-08 depends only on WP-01. REQ-08's acceptance needs a reference corpus (MD:344), but the corpus is a WP-07 deliverable (MD:499), and WP-07 depends on WP-03.

## Alternatives

- Run WP-03 on LLVM and WP-08 in parallel, with a possible backend switch later (risks rework).
- Keep the spec's order unchanged (WP-03 starts without a backend choice).
