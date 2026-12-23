---
id: D-64
title: "How Windows x86_64 artifacts are built, linked and checked"
status: decided
decision: "The CLI is also built and released for x86_64-pc-windows-msvc. On a Windows x86_64 machine that CLI compiles, links and verifies Windows artifacts. The macOS and Linux CLIs do not cross-compile to Windows in the first release. Linking: on Windows x86_64 the CLI links with the MSVC Build Tools (link.exe) and the Windows SDK already installed on the user's machine. The CLI ships no Microsoft file. Its documentation states the prerequisite (MSVC Build Tools and Windows SDK), including that users need a suitable Visual Studio licence. The CLI e2e tests (D-39) for AC-01 to AC-08 and the REQ-15 report also run on that machine before release. Artifacts run under the same time and memory limits (D-40), with the OS mechanism set by the architect. The export convention (D-28) gets a Windows x64 variant. The graphical IDE is not released for Windows in the first release (D-68). Which machine and CI runner: D-47, D-48."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-31"
---

# D-64 How Windows x86_64 artifacts are built, linked and checked

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-31): "A Windows CLI build (x86_64-pc-windows-msvc) compiles and verifies on a Windows x86_64 machine; no cross-compiling to Windows in the first release".

Linker decided by the owner on 2026-12-23 (vedran.bukarica, comment at the rejected decisions gate): "on Windows x86_64 the CLI links with the MSVC Build Tools (link.exe) and the Windows SDK already installed on the user's machine. The CLI ships no Microsoft file and documents the prerequisite, including that users need a suitable Visual Studio licence." This answers the question the system spec writer raised about the Windows linker (it was numbered Q-01 by mistake; Q-01 belongs to D-07). Was: the linker and import libraries were left to research question `windows-msvc-linking`.

What follows from it:
- The factory workers are Linux aarch64 (measured: `uname -sm`), so the Windows rows of the roadmap finish only after a run on a Windows x86_64 machine, which needs the MSVC Build Tools and the Windows SDK installed.
- The CLI finds link.exe and the SDK import libraries on the user's machine. When they are missing, it reports a defined diagnostic that names the prerequisite, not a raw linker error. How it finds them is the architect's choice.
- The licence condition is the user's responsibility. The CLI and its release assets contain no file from Microsoft (no link.exe, no import library, no runtime file).
- The research question `windows-msvc-linking` stays on the list with the same limits (gate comment). Its facts back the documentation of the prerequisite. It no longer decides the linker.
- Process limits on Windows are research question `process-limits-macos-linux-windows`.
- The answer names a CLI build only, so the IDE stays off Windows (D-68).

## Alternatives

- Cross-compile from macOS and Linux with lld-link against the Windows SDK libraries, and check on a Windows machine (not chosen at Q-31).
- Target x86_64-pc-windows-gnu (MinGW), cross-compile from Linux, and check on a Windows machine (not chosen at Q-31).
- Bundle lld-link (Apache-2.0 with LLVM Exceptions) with the CLI so that no Microsoft linker is needed. This still needs the Windows SDK import libraries on the machine (not chosen by the owner).
- Ship the MSVC linker or SDK import libraries with the CLI (not chosen: the CLI ships no Microsoft file).
