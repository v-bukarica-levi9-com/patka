---
id: D-46
title: "Foundation: local development stack"
status: decided
decision: "Native tools (rustup with the pinned toolchain, the pinned LLVM, and the pinned Node.js for the IDE per D-56) plus a Dev Container for the Linux ARM64 environment that matches the factory workers. The Dev Container also holds the system libraries that Tauri needs on Linux (WebKitGTK) for the app's e2e tests (D-59)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-22"
---

# D-46 Foundation: local development stack

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-22): "Native tools (pinned rustup and LLVM) plus a Dev Container for Linux ARM64".

Updated 2026-12-23 for the Q-29 answer (a Tauri desktop app).

Earlier reasoning: D-11. Measured: the factory worker is Linux aarch64 with no compiler toolchain installed.

## Alternatives

- Native tools only.
- Dev Containers only.
- Docker Compose.
- Laravel Sail, Tilt or Skaffold (do not fit a CLI with no services).
