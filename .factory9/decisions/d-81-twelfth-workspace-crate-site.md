---
{id: D-81, title: Twelfth workspace crate `site`, status: decided, decision: Add `crates/site` with the Layer rules row 'uses nothing in the workspace'; WS-01 lists 12 crates., decided_by: vedran.bukarica, date: '2026-12-25'}
---

## Reason

As a workspace member the four gates, Cargo.lock and cargo-deny cover it with no new command. The system spec said: D-31 and system spec 5.0 list the crates model, validate, render, interp, codegen, contract, testgen, verify, evidence, agent, cli (plus wasm, app). (work item project-knowledge-site).
