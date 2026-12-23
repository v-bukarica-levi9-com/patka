---
id: D-15
title: "Integration format for the existing Software Factory"
status: decided
decision: "Each CLI command writes one JSON object to stdout, described by a versioned JSON Schema in the repository, with at least schemaVersion, command, status (PASS, FAIL, UNKNOWN, NOT_RUN or an error), diagnostics with code and element ID, and artifact paths. Logs go to stderr. Exit codes are documented. Command names follow section 10 until D-16 provides the factory's conventions."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-05"
---

# D-15 Integration format for the existing Software Factory

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-05): "One JSON object per command on stdout, a versioned JSON Schema, documented exit codes".

Earlier reasoning: REQ-14 and section 10 (MD:519-530) require a machine-readable status and artifact paths. MD:521 asks for alignment with the existing system, whose conventions are not in the material or the context (context_search returned only the two spec files). Work item decision 5.

## Alternatives

- JSON Lines event stream per command (needed only if the factory consumes events).
- Both a final object and an event stream.
- Wait for the factory's conventions before defining anything (blocks WP-06).
