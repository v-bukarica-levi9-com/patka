---
id: D-09
title: "Release strategy and feature flags"
status: assumed default
decision: "No runtime feature flags. Releases are versioned CLI binaries, and the schema, semantics and ABI each carry their own version (NFR-04). Unfinished features stay out of the release, or sit behind an experimental CLI switch that is off by default. The first release is cut when section 12 and AC-01 to AC-08 pass."
decided_by: intake-reviewer
date: 2026-12-22
owner: client
---

# D-09 Release strategy and feature flags

## Reason

A local CLI has no server to toggle flags on. NFR-04 already makes versions explicit. The owner client decides. This is my proposal.

## Alternatives

- Feature flags in a config file (adds state that the evidence manifest would also have to record).
