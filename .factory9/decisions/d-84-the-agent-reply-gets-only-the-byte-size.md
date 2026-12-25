---
{id: D-84, title: 'The agent reply gets only the byte-size check in this work item, not the schemaVersion check.', status: decided, decision: 'Row 002 checks the version of graph, contract, test set, proposal and manifest (as AC-05 lists) and the size of graph, contract, proposal, agent reply and test set. The agent reply''s version and schema check is added by row 014, which defines its format.', decided_by: vedran.bukarica, date: '2026-12-25'}
---

## Reason

The agent reply's format and whether it carries schemaVersion are not defined before row 014; a version rule for it now would invent a format. The system spec said: Section 5.3: untrusted input (graph, contract, test set, proposal, agent reply) is checked for byte size, then schemaVersion, then schema, then counts. (work item 002-graph-schema-and-semantics).
