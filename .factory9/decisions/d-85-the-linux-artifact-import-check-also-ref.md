---
{id: D-85, title: 'The Linux artifact import check also refuses an ELF without a dynamic symbol table, a DT_NEEDED other than libc.so.6 or ld-linux-aarch64.so.1, and DT_RPATH or DT_RUNPATH.', status: decided, decision: 'The check passes only for a dynamic AArch64 ELF whose undefined symbols are all allowlisted, that needs only libc, and has no rpath or runpath. Row 009''s host program links dynamically against libc only, with no rpath.', decided_by: vedran.bukarica, date: '2026-12-25'}
---

## Reason

A static binary can make system calls with no import, another library's constructors could open sockets, and an rpath could load a different libc; each would bypass the by-construction network guarantee. The system spec said: AC-30: Before a Linux ELF artifact runs, a check of its imported symbols fails when a symbol is outside the allowlist of section 5.5. (work item 010-sandboxed-runner).
