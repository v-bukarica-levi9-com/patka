---
id: D-43
title: "Foundation: deploy target and environments"
status: decided
decision: "Release artifacts are CLI binaries for aarch64-apple-darwin, aarch64-linux-gnu and x86_64-pc-windows-msvc (D-64), plus the desktop IDE for macOS ARM64 (D-62, D-68), published as versioned release assets. Environments: local development and CI only; no staging or production server. The first release also compiles to Windows x86_64 and wasm32 (D-50). Who deploys and where: D-48. macOS signing: D-69."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-21"
---

# D-43 Foundation: deploy target and environments

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-21): "Accept as recommended".

Updated 2026-12-23 for the Q-23 answer (D-50) and the Q-25 answer (D-55). Updated again for the Q-29 answer (the IDE is a Tauri app, so it is no longer embedded in the CLI) and the Q-31 answer (a Windows CLI release). Earlier reasoning: D-04 and D-11.

## Alternatives

- A package manager formula (Homebrew) in the first release.
