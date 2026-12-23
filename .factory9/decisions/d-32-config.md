---
id: D-32
title: "Foundation: config"
status: decided
decision: "CLI flags plus an optional per-project TOML file (mandatory checks, limits, default target), with the effective config written into the manifest. Only the LLM API key comes from the environment or OS keychain, and it is never logged."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-16"
---

# D-32 Foundation: config

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-16): "Accept as recommended".

Earlier reasoning: MD:470 requires mandatory checks to be set in advance in configuration, and NFR-01 needs the configuration recorded.

## Alternatives

- Environment variables for everything.
