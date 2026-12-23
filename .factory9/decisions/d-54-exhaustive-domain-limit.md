---
id: D-54
title: "Which finite domains the mandatory exhaustive check covers"
status: decided
decision: "A contract may declare an exhaustive sub-domain; the mandatory exhaustive check runs over it. Without one, the check runs over the whole contract domain when the domain has at most a configured number of inputs. A larger domain with no declared sub-domain is reported as not applicable, with the domain size and the limit; that result neither passes nor blocks the overall PASS (REQ-13 blocks only on FAIL, UNKNOWN and NOT_RUN). The default limit is set by the architect in the system spec and recorded in the effective config in the manifest (D-32)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-24"
---

# D-54 Which finite domains the mandatory exhaustive check covers

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-24): "A contract-declared sub-domain, or the whole domain up to a configured input limit; larger domains are reported as not applicable".

Consequences for the next steps:
- The report schema needs a not-applicable result for a check, next to PASS, FAIL, UNKNOWN and NOT_RUN. Its name is the architect's choice.
- Measured: sumTo's contract domain 0..1,000,000 has 1,000,001 inputs and needs 500,000,500,000 loop iterations in total. minimum and boundedSum take two i64 inputs. So for the section 12 demo to run a real exhaustive check rather than report "not applicable", the reference contracts should declare sub-domains. That is a recommendation for the system spec, not part of the answer.
- No material gives a number for the limit, so none is set here.

## Alternatives

- Mandatory on every finite domain, with UNKNOWN on timeout (sumTo cannot reach an overall PASS).
- A fixed input-count limit only, with no declared sub-domains.
- A time budget only (makes results depend on hardware, against NFR-01).
