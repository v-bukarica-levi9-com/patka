---
id: D-11
title: "Target platform and how native artifacts are built and checked"
status: decided
decision: "macOS ARM64 (aarch64-apple-darwin) is the release target. Linux ARM64 (aarch64-linux-gnu) is a second target, so factory workers can build and run native artifacts for every work item. macOS ARM64 artifacts are built and accepted (AC-01 to AC-08) on a macOS ARM64 machine (which one: D-47, D-48). The first release also compiles to Windows x86_64 and wasm32 (D-50, answered in Q-23)."
decided_by: vedran.bukarica
date: 2026-12-23
owner: client
question: "Q-02"
---

# D-11 Target platform and how native artifacts are built and checked

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-02): "macOS ARM64 as the release target plus Linux ARM64 for factory checks; macOS acceptance on a macOS ARM64 machine". The later reviewer comment lists Linux, Windows, macOS and WebAssembly as targets. That widened this answer, so it was asked separately in Q-23; the answer adds Windows x86_64 and wasm32 (D-50).

Earlier reasoning: Work item decision 2 and MD:22 and MD:534 propose macOS ARM64. Measured: the intake worker is `Linux aarch64` (`uname -sm`), so it cannot run macOS artifacts. REQ-07 needs the program to run on the target. Both targets share the AArch64 instruction set, so codegen differs mainly in object format (Mach-O vs ELF), ABI details and linking.

## Alternatives

- macOS ARM64 only: the factory cannot run artifacts, so every check of REQ-07, REQ-08 and REQ-11 waits for a macOS machine.
- Linux ARM64 only in the first release, macOS later: the factory can check everything, but the proposed target slips.
- macOS ARM64 plus Linux x86_64: x86_64 is a third architecture that no material asks for.
