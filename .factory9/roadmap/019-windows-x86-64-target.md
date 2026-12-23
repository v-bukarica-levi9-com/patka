---
id: "019"
feature: windows-x86-64-target
intent: "Build the Windows CLI and compile, link and verify Windows artifacts on a Windows machine, linking with the user's installed MSVC Build Tools and Windows SDK (D-64). Needs the machine (D-47, D-48)."
scope: "x86_64-pc-windows-msvc CLI build, COFF objects and PE linking with the installed link.exe and Windows SDK, LINKER_NOT_FOUND when they are missing, the Windows prerequisite and licence documentation, the Windows x64 ABI variant, Job Object limits, e2e on Windows. No Microsoft file is shipped."
depends_on: ["016"]
acs: [AC-56, AC-57, AC-58, AC-85]
---

# 019 windows-x86-64-target

**Part**: A (now)

**Covers**: REQ-07, REQ-08, NFR-02, D-28, D-64

**Acceptance criteria**: AC-56, AC-57, AC-58, AC-85. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: e2e and runner helper tests on Windows x86_64 (with the MSVC Build Tools and Windows SDK installed, and once with them hidden for `LINKER_NOT_FOUND`); the documentation test of AC-85 in the Dev Container.

**Completion evidence**: e2e output from the Windows machine; `docs/install-windows.md`.
