---
id: D-20
title: "How the AI agent is integrated"
status: decided
decision: "An agent-agnostic core (graph and contract schemas; propose, diff, accept and validate commands that any agent, including the Software Factory's, can drive) plus a built-in propose command that calls one LLM provider (D-21) through an adapter, with schema-constrained output. It returns a graph, a separate draft contract and a list of assumptions and ambiguities (REQ-01); the list must name at least sumTo's behaviour outside its domain. Replies are stored with the evidence, and tests replay recorded replies. The IDE offers the same prompt-to-change flow (reviewer comment: agents design and modify diagrams through natural-language prompts)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-09"
---

# D-20 How the AI agent is integrated

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-09): "Agent-agnostic core plus a built-in propose command through one LLM adapter, with recorded replies in tests".

Earlier reasoning: REQ-01 and the work item ('describes an algorithm to an AI agent'). LLM output is not deterministic, while NFR-01 requires reproducibility for graph, contract and seed. The material names no LLM provider. REQ-01's 'ambiguities are identified' needs a measurable form: the reply's ambiguity list must name at least the behaviour of sumTo outside its contract domain (for n < 0 the example graph returns 0 while the formula gives n(n+1)/2, for example n = -5 gives 0 vs 10, measured).

## Alternatives

- No built-in LLM call: an outside agent writes the files and the tool only validates and diffs.
- Built-in LLM call only, with no agent-agnostic commands.
