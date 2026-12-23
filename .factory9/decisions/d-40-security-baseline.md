---
id: D-40
title: "Foundation: security baseline"
status: decided
decision: "Graphs, contracts and agent replies are untrusted: schema-validated with size limits before any processing. Generated artifacts run only in child processes with time and memory limits, no network and a temporary working directory. No shell. Secrets kept out of logs and manifests. Dependency audit (cargo-deny or cargo-audit) in CI. The IDE's own rules are D-61. Limits on Windows and in the Wasm runtime: D-64, D-65."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-19"
---

# D-40 Foundation: security baseline

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-19): "Accept as recommended".

Earlier reasoning: NFR-02. Memory limits behave differently on macOS and Linux (research question `process-limits-macos-linux-windows`, which also covers Windows).

## Alternatives

- Run artifacts in-process (a crash takes the tool down, and there is no isolation).
