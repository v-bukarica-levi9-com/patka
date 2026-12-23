---
id: D-02
title: "Operator of the toolchain"
status: assumed default
decision: "No one runs a service. The toolchain is a CLI that users run on their own machines, and the existing Software Factory runs it in its pipelines. Each caller runs and owns its own runs."
decided_by: intake-reviewer
date: 2026-12-22
owner: client
---

# D-02 Operator of the toolchain

## Reason

Spec section 10 (MD:519-530) and REQ-14 describe a CLI with JSON output. The material names no server, hosted service or operations team. This is my proposal, not a fact from the client.

## Alternatives

- A hosted service operated by the team (no requirement asks for one).
- The Software Factory team operates it (they integrate it, but the material does not say they run it).
