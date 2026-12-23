---
id: D-26
title: "Mandatory checks of the first release"
status: decided
decision: "Mandatory checks in the default configuration: static validation; contract-based generated tests on the native artifact in both optimization modes; differential tests between the reference interpreter and native code in both modes; agreement between unoptimized and optimized results; and exhaustive checks on finite domains (scope of 'small': D-54). Branch coverage is reported; an uncovered path records its reason and search bound without failing."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-12"
---

# D-26 Mandatory checks of the first release

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-12): "Also exhaustive checks on finite domains". Measured earlier: exhaustive sumTo over its contract domain 0..1,000,000 needs 500,000,500,000 loop iterations in total, so which domains the mandatory exhaustive check applies to is asked in Q-24 (D-54). Without that limit, sumTo's exhaustive check would time out, give UNKNOWN and block section 12.

Earlier reasoning: MD:470 says mandatory checks are set in advance in configuration, and section 12 needs PASS for all of them, but no list exists. Measured: reaching sumTo's ArithmeticOverflow path needs n >= 4,294,967,296 (the largest n without overflow is 4,294,967,295), about 4.3e9 loop iterations, so that path is not coverable within reasonable time limits and must be reported as uncovered with its bound, not made mandatory.

## Alternatives

- Make branch coverage of every path mandatory (sumTo could never PASS).
- No exhaustive check in the mandatory set (the intake reviewer's earlier recommendation; not chosen).
