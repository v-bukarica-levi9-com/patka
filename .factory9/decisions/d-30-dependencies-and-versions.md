---
id: D-30
title: "Foundation: dependencies and versions"
status: decided
decision: "Cargo.lock committed, one pinned backend version (one LLVM major or one Cranelift version), cargo-deny for licences and advisories, every tool version recorded in the manifest (D-22). The IDE's lockfile is D-56."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-14"
---

# D-30 Foundation: dependencies and versions

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-14): "Accept as recommended".

Earlier reasoning: REQ-12 needs exact tool versions. LLVM bindings are tied to one LLVM major version.

## Alternatives

- Float on the latest versions (breaks reproducibility, NFR-01).
