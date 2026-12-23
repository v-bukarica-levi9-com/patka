---
id: D-50
title: "Compilation targets beyond macOS ARM64 and Linux ARM64 (Windows, WebAssembly)"
status: decided
decision: "The first release compiles to four targets: aarch64-apple-darwin (release target), aarch64-linux-gnu (factory checks), Windows x86_64 and wasm32. How Windows artifacts are built and checked, and their ABI (msvc or gnu): D-64. The wasm32 artifact form and its runner: D-65. Other architectures (Linux and macOS x86_64, Windows ARM64) are not in the first release."
decided_by: vedran.bukarica
date: 2026-12-23
owner: client
question: "Q-23"
---

# D-50 Compilation targets beyond macOS ARM64 and Linux ARM64

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-23): "First release: macOS ARM64, Linux ARM64, Windows x86_64 and wasm32". This replaces the intake reviewer's recommendation (wasm32 now, Windows in the next iteration).

What follows from it:
- Windows x86_64 is a second instruction set and a third object format (COFF) and calling convention. REQ-07 ("runs on the target platform") needs a Windows x86_64 machine, which the Linux ARM64 workers are not. How it is built and checked is asked in Q-31 (D-64). The machine and CI runner are client facts (D-47, D-48).
- wasm32 can be built and run on the Linux ARM64 workers in an embedded Wasm runtime (D-65).
- Backend (D-12): LLVM has wasm32 and x86_64 Windows targets. Cranelift, as far as the intake reviewer knows, emits native code only, not Wasm (assumption A-01 in the intake review, checked by the WP-08a spike).

Earlier reasoning: the reviewer comment of 2026-12-23 listed "Linux, Windows and macOS, plus WebAssembly"; neither spec file mentions Windows or WebAssembly (measured with grep).

## Alternatives

- wasm32 in the first release, Windows x86_64 in the next iteration (the earlier recommendation; not chosen).
- First release as answered in Q-02 only; Windows and wasm32 both later.
- Every OS on both ARM64 and x86_64, plus wasm32.
