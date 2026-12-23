---
id: D-21
title: "LLM provider, model and account"
status: open
decision: "open. If D-20 keeps a built-in agent, the client names the LLM provider and model, and provides the account or API key through its own secret store. The factory's default would be the Anthropic Claude API, subject to the client's choice."
decided_by: null
date: 2026-12-22
owner: client
due: 2027-01-08
---

# D-21 LLM provider, model and account

## Reason

Only the client can choose a provider contract and provide credentials. The material names none. The intake reviewer proposed the due date.

## Alternatives

- No built-in agent (D-20 alternative), which makes this decision moot.
