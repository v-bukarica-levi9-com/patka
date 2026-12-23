---
id: D-64
title: "How Windows x86_64 artifacts are built and checked"
status: decided
decision: "The CLI is also built and released for x86_64-pc-windows-msvc. On a Windows x86_64 machine that CLI compiles, links and verifies Windows artifacts. The macOS and Linux CLIs do not cross-compile to Windows in the first release. The CLI e2e tests (D-39) for AC-01 to AC-08 and the REQ-15 report also run on that machine before release. Artifacts run under the same time and memory limits (D-40), with the OS mechanism set by the architect. The export convention (D-28) gets a Windows x64 variant. The graphical IDE is not released for Windows in the first release (D-68). Which machine and CI runner: D-47, D-48."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-31"
---

# D-64 How Windows x86_64 artifacts are built and checked

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-31): "A Windows CLI build (x86_64-pc-windows-msvc) compiles and verifies on a Windows x86_64 machine; no cross-compiling to Windows in the first release".

What follows from it: the factory workers are Linux aarch64 (measured: `uname -sm`), so the Windows rows of the roadmap finish only after a run on a Windows x86_64 machine. The Windows CLI links artifacts on the user's machine, so it needs a linker and the Windows import libraries there. Which linker it uses, and the licence terms of the MSVC tools and Windows SDK, are research question `windows-msvc-linking`. Process limits on Windows are research question `process-limits-macos-linux-windows`. The answer names a CLI build only, so the IDE stays off Windows (D-68).

## Alternatives

- Cross-compile from macOS and Linux with lld-link against the Windows SDK libraries, and check on a Windows machine (not chosen).
- Target x86_64-pc-windows-gnu (MinGW), cross-compile from Linux, and check on a Windows machine (not chosen).
