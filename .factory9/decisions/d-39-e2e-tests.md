---
id: D-39
title: "Foundation: e2e tests"
status: decided
decision: "AC-01 to AC-08 and the section 12 scenario as scripted CLI tests against the built binary, run on Linux ARM64 in the factory and on macOS ARM64 before release. AC-01 replays a recorded LLM reply; an optional live-LLM run stays outside the gate. The IDE path of the scenario is covered by D-59. Windows x86_64 runs are D-64; wasm32 runs on the Linux ARM64 workers (D-65)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-18"
---

# D-39 Foundation: e2e tests

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-18): "Accept as recommended".

Earlier reasoning: The work item's Done when.

## Alternatives

- Manual acceptance runs.
