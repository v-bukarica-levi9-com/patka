---
{id: D-78, title: 'doctor and setup cover only the Rust part (git, cc, rustup, pinned toolchain, cargo-deny, optional container engine)', status: decided, decision: 'LLVM/clang and Node.js/pnpm are neither checked nor installed now; the rows that first use them (006/009 for the backend, 021 for ide/) add them to the scripts.', decided_by: vedran.bukarica, date: '2026-12-24'}
---

## Reason

No crate uses LLVM yet and ide/ does not exist; the work item lists exactly these prerequisites. The system spec said: Section 8 Local development and D-46: rustup with the pinned toolchain, the pinned LLVM and clang, the pinned Node.js LTS with pnpm. (work item local-setup-tools).
