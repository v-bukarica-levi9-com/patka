---
id: D-29
title: "Foundation: runtime and framework"
status: decided
decision: "Stable Rust pinned in rust-toolchain.toml, clap for the CLI, serde and serde_json for the schemas, and the backend crate per D-12. The IDE's stack is D-51, D-56 and D-66; how it reaches the core is D-55 and D-62."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-14"
---

# D-29 Foundation: runtime and framework

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-14): "Accept as recommended".

Earlier reasoning: The repository has no build file (measured: README.md and the two spec files only). No foundation skill is in the context, so the recommendation comes from the recommended stack.

## Alternatives

- Python 3.12 with click and llvmlite (if D-07 is Python).
