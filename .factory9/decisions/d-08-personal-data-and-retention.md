---
id: D-08
title: "Personal data and retention"
status: assumed default
decision: "The toolchain processes no personal data by design. Its inputs are algorithm descriptions, graphs and contracts. Evidence packages, logs and recorded agent replies are files kept where the caller puts them, and the caller (user or Software Factory) decides how long to keep them. The tool deletes only its own temporary files. Prompts sent to the LLM provider (D-20) must not contain personal data. That rule is documented for users, not enforced."
decided_by: intake-reviewer
date: 2026-12-22
owner: client
---

# D-08 Personal data and retention

## Reason

The material names no personal data. A prompt is free text a user types, so it could hold anything, and it leaves the machine when the agent calls an LLM provider. The owner client may set a retention period and a prompt policy. This is my proposal.

## Alternatives

- Store every prompt and agent reply in the evidence package for audit (useful for provenance, but keeps free text indefinitely).
- Do not store prompts at all (loses the trace from the prompt to the graph).
