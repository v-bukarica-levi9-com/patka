---
id: D-24
title: "Contract reference values and number encoding (MD and JSON differ)"
status: decided
decision: "i64 values in graphs and contracts are decimal strings (MD:94). The JSON's numeric domain (JSON:567-571) is non-normative. The sumTo reference cases are n = 0, 1, 3 and 1,000,000 with expected values 0, 1, 6 and 500,000,500,000 (MD table)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-10"
---

# D-24 Contract reference values and number encoding (MD and JSON differ)

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-10): "Yes: MD wins, union for added detail".

Earlier reasoning: JSON referenceExamples.sumToContract.domain uses JSON numbers, which lose precision beyond 2^53 in many parsers, and its cases list (JSON:574-587) omits n = 1. Measured with a throwaway interpreter of the example graph: sumTo(0) = 0, sumTo(1) = 1, sumTo(3) = 6 and sumTo(1000000) = 500000500000, all equal to the formula.

## Alternatives

- Allow JSON numbers for values within +/- 2^53.
