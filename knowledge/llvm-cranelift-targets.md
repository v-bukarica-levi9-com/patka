---
question: "For a Rust compiler that emits checked i64 arithmetic with explicit error status codes, how do LLVM (via inkwell or llvm-sys, current LLVM major) and Cranelift (current release) compare on: supported output targets (aarch64-apple-darwin Mach-O, aarch64-linux-gnu ELF, x86_64-pc-windows-msvc COFF, wasm32 modules), overflow-checked arithmetic intrinsics, compile time, generated code speed, optimization levels, and the effort to embed and pin them from Rust?"
asked_by: the intake review (D-12 and D-13: the WP-08a backend spike; D-50 targets)
researched: 2026-12-23
kind: research
---
# LLVM (inkwell / llvm-sys) vs Cranelift for a Rust compiler emitting checked i64 arithmetic

Current versions seen: LLVM 23.1.8 (released 2026-12-15; inkwell 0.10.0 supports LLVM 12-23 via a llvmM-N feature, llvm-sys 231.x) and Cranelift 0.139.1. Cranelift has four backends (x86-64, aarch64, s390x, riscv64) and cranelift-object writes ELF, COFF and Mach-O objects, so the three native targets are covered (with ABI support for Windows x64 and Apple Silicon); it cannot write wasm (cranelift-object rejects the wasm binary format), so wasm32 modules would need a separate emitter. Cranelift has native overflow ops (sadd_overflow, ssub_overflow, smul_overflow returning (value, flag)) and no intrinsics; I could not fetch LLVM's LangRef text for llvm.*.with.overflow, so that is a gap. Cranelift is documented as about an order of magnitude faster to compile than an LLVM-based engine and about 14% slower in generated code (2020 paper, wasm workloads); its opt_level has only none, speed and speed_and_size. Embedding Cranelift is plain cargo crates, with unstable APIs under semver. Embedding LLVM needs a matching system LLVM with llvm-config, pinned via the llvm-sys / inkwell feature and LLVM_SYS_<ver>_PREFIX. Not found: LLVM's own page on WebAssembly target status and LLVM -O level docs, a second source for Cranelift overflow ops, measured compile-time or code-speed numbers for native (non-wasm) targets, and the Cranelift version-to-date mapping.

## Facts

- The current LLVM release on the llvm-project releases page is 23.1.8, published 15 Dec 2026, so the current LLVM major is 23. (version LLVM 23.1.8, 2026-12-15)
  > LLVM 23.1.8 Release
  Source: https://github.com/llvm/llvm-project/releases

- inkwell 0.10.0 supports LLVM 12 to 23, selected by exactly one cargo feature flag named llvmM-N (for example llvm18-1 for LLVM 18.1.x), and requires Rust 1.85+. (version inkwell 0.10.0, 2026-12-23)
  > Supported versions: LLVM 12-23 mapping to a cargo feature flag llvmM-N where M and N correspond to the LLVM major and minor version, e.g. llvm18-1 for LLVM 18.1.x.
  Source: https://github.com/TheDan64/inkwell

- inkwell is pre-1.0 and may make breaking changes on master, so pin a crates.io release rather than a git branch. (version inkwell 0.10.0, 2026-12-23)
  > Please be aware that we may make breaking changes on master from time to time since we are pre-v1.0.0, in compliance with semver.
  Source: https://github.com/TheDan64/inkwell

- inkwell wraps llvm-sys with a more strongly typed interface than the LLVM C API. (version inkwell 0.10.0, 2026-12-23)
  > Inkwell aims to help you pen your own programming languages by safely wrapping llvm-sys.
  Source: https://github.com/TheDan64/inkwell

- llvm-sys version numbers are the LLVM version times 10 without the fraction, so llvm-sys 231 corresponds to LLVM 23.1.x. (version llvm-sys 231.0.0-rc2 (README at 2026-12-23), 2026-12-23)
  > Thus `llvm-sys` version 191 is compatible with LLVM 19.1.x, and `llvm-sys` 201 would be compatible with LLVM 20.1.x.
  Source: https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md

- llvm-sys enforces that the LLVM in use matches the crate's target LLVM, but by default accepts any LLVM at least as new as the target version; the strict-versioning feature makes the build fail on a non-exact match. (version llvm-sys 231.0.0-rc2, 2026-12-23)
  > causes the build to fail if a version of LLVM exactly matching the current crate version is not found.
  Source: https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md

- llvm-sys needs llvm-config from a compiled LLVM, and the official LLVM binary release packages generally do not include it; Debian/Ubuntu apt.llvm.org packages, Fedora llvm-devel and Arch llvm do. (version llvm-sys 231.0.0-rc2, 2026-12-23)
  > Binary distributions of LLVM (including the official release packages) generally
  Source: https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md

- The environment variable LLVM_SYS_<crate major>_PREFIX (for example LLVM_SYS_221_PREFIX) points llvm-sys at a private LLVM install, which is how to pin one LLVM per project. (version llvm-sys 231.0.0-rc2, 2026-12-23)
  > specifies the install prefix for a compiled and installed copy of the libraries
  Source: https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md

- llvm-sys links LLVM statically by default (prefer-static); prefer-dynamic, force-dynamic and force-static are the alternatives, and a dynamic build needs the LLVM shared library at run time. (version llvm-sys 231.0.0-rc2, 2026-12-23)
  > If none are enabled, `prefer-static` is assumed.
  Source: https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md

- On Windows, llvm-sys needs the Rust toolchain and the LLVM build to use the same compiler family (MSVC or MinGW). (version llvm-sys 231.0.0-rc2, 2026-12-23)
  > You must use a version of Rust that uses the same compiler as you build LLVM with, either MSVC or MinGW.
  Source: https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md

- The llvm-sys README says cross-compiling the crate itself (building llvm-sys for another host) is untested. (version llvm-sys 231.0.0-rc2, 2026-12-23)
  > Will theoretically work, but hasn't been tested.
  Source: https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md

- inkwell exposes LLVM intrinsics through inkwell::intrinsics::Intrinsic: find by name (for example "llvm.trap"), then get_declaration in a module; overloaded intrinsics need their type arguments given. (version inkwell 0.10.0, 2026-12-23)
  > Overloaded intrinsics need some argument types to be specified to declare them
  Source: https://thedan64.github.io/inkwell/inkwell/intrinsics/struct.Intrinsic.html

- The inkwell README example passes OptimizationLevel::None to create_jit_execution_engine; the OptimizationLevel enum is what selects the LLVM code generation level. (version inkwell 0.10.0, 2026-12-23)
  > self . module . create_jit_execution_engine ( OptimizationLevel :: None )
  Source: https://github.com/TheDan64/inkwell

- The current docs.rs release of cranelift-codegen is 0.139.1. (version cranelift-codegen 0.139.1, 2026-12-23)
  > cranelift-codegen-0.139.1
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/ir/trait.InstBuilder.html

- Cranelift has four backends: x86-64, aarch64, s390x and riscv64. No wasm backend is listed. (version cranelift 0.139.x, 2026-12-23)
  > Cranelift has four backends: x86-64, aarch64 (aka ARM64), s390x (aka IBM Z) and riscv64.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/README.md

- Cranelift supports the System V and Windows x64 calling conventions on x86-64, and the standard Linux convention plus specific macOS (Apple Silicon) support on aarch64. (version cranelift 0.139.x, 2026-12-23)
  > On x86-64, Cranelift supports both the System V AMD64 ABI calling convention used on many platforms and the Windows x64 calling convention.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/README.md

- cranelift-object's ObjectBuilder::new accepts ELF, COFF and Mach-O target triples (via the object crate), covering aarch64-linux-gnu ELF, x86_64-pc-windows-msvc COFF and aarch64-apple-darwin Mach-O. (version cranelift-object 0.139.x, 2026-12-23)
  > target_lexicon::BinaryFormat::Coff => object::BinaryFormat::Coff,
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/object/src/backend.rs

- cranelift-object returns an error for wasm targets, so Cranelift cannot emit wasm32 modules; a wasm32 output needs another emitter (for example wasm-encoder). (version cranelift-object 0.139.x, 2026-12-23)
  > binary format wasm is unsupported
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/object/src/backend.rs

- cranelift-object's ObjectModule writes object files (.o) only; it does not link them. (version cranelift-object 0.139.x, 2026-12-23)
  > An `ObjectModule` implements `Module` and emits ".o" files using the `object` library.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/object/src/backend.rs

- Mach-O __eh_frame emission is not implemented in cranelift-object; with the unwind_info option on, finish() panics for a Mach-O target. (version cranelift-object 0.139.x, 2026-12-23)
  > Mach-O `__TEXT,__eh_frame` emission is not yet implemented
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/object/src/backend.rs

- Cranelift generates unwind information, which is unconditionally needed on some platforms such as Windows, through the unwind_info setting. (version cranelift-codegen 0.139.1, 2026-12-23)
  > and is unconditionally needed on certain platforms (such as Windows) that must always be able to unwind.
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/settings/struct.Flags.html

- Cranelift IR has overflow-reporting arithmetic instructions for signed add, subtract and multiply that return a (value, overflow flag) pair. (version cranelift-codegen 0.139.1, 2026-12-23)
  > fn smul_overflow (self, x: Value , y: Value ) -> ( Value , Value )
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/ir/trait.InstBuilder.html

- InstBuilder has sadd_overflow and ssub_overflow with the same (Value, Value) result shape as smul_overflow. (version cranelift-codegen 0.139.1, 2026-12-23)
  > fn sadd_overflow (self, x: Value , y: Value ) -> ( Value , Value )
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/ir/trait.InstBuilder.html

- Cranelift has conditional trap instructions (trapz, trapnz) as well as ordinary branches; a trap terminates execution with a trap code rather than returning a status code. (version cranelift-codegen 0.139.1, 2026-12-23)
  > Trap when zero. if c is non-zero, execution continues at the following instruction.
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/ir/trait.InstBuilder.html

- Cranelift has no intrinsics; its opcodes (including the overflow ones) are ordinary instructions, while LLVM uses a large set of intrinsics. (version cranelift docs (main), 2026-12-23)
  > LLVM has a small well-defined basic instruction set and a large number of intrinsics, some of which are ISA-specific. Cranelift has a larger instruction set and no intrinsics.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/docs/compare-llvm.md

- Cranelift support for multiple return values (such as a value plus a status code) may be removed in the future; the recommended convention is an explicit StructReturn pointer. (version cranelift-codegen 0.139.1, 2026-12-23)
  > support for multiple return values may also be removed in the future (#9510)
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/settings/struct.Flags.html

- The Cranelift docs recommend building a multi-value return convention on Cranelift primitives, for example a caller-allocated stack slot passed as an explicit StructReturn argument. (version cranelift-codegen 0.139.1, 2026-12-23)
  > For the most robust solution, it is recommended to build a convention on top of Cranelift
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/settings/struct.Flags.html

- Cranelift's opt_level setting has three values: none, speed and speed_and_size. (version cranelift-codegen 0.139.1, 2026-12-23)
  > none : Minimise compile time by disabling most optimizations. speed : Generate the fastest possible code
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/settings/struct.Flags.html

- Cranelift's register allocator has a backtracking mode (better code, slower) and a single_pass mode (quick compilation, more spills). (version cranelift-codegen 0.139.1, 2026-12-23)
  > single_pass : A single-pass algorithm that yields quick compilation but results in code with more register spills and moves.
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/settings/struct.Flags.html

- Cranelift's alias analysis and LICM optimizations only take effect with opt_level speed or speed_and_size. (version cranelift-codegen 0.139.1, 2026-12-23)
  > Only effective when opt_level is speed or speed_and_size .
  Source: https://docs.rs/cranelift-codegen/latest/cranelift_codegen/settings/struct.Flags.html

- A third-party benchmark cited by the Cranelift README (2020 paper, driven by Wasmtime on WebAssembly) puts Cranelift's code about 14% slower than an LLVM-based engine and its compile speed about an order of magnitude faster. These are wasm numbers, not native-compiler numbers. (version cranelift README (paper arXiv 2011.13127, 2020), 2026-12-23)
  > The speed of Cranelift's generated code is ~2% slower than that of V8 (TurboFan), and ~14% slower than WAVM (LLVM). Its compilation speed, in the same paper, is measured as approximately an order of magnitude faster than WAVM (LLVM).
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/README.md

- The Rust project's Cranelift backend (rustc_codegen_cranelift) states its goal as faster debug-mode compile times, consistent with Cranelift being the fast-compile / lower-optimization option. (version rustc_codegen_cranelift (main), 2026-12-23)
  > This has the potential to improve compilation times in debug mode.
  Source: https://raw.githubusercontent.com/rust-lang/rustc_codegen_cranelift/main/Readme.md

- Cranelift's APIs are not stable and follow semver with minor-version patch releases, so a pinned exact version of the cranelift crates is advisable; it generally requires the latest stable Rust. (version cranelift 0.139.x, 2026-12-23)
  > Cranelift's APIs are not yet considered stable, though we do follow semantic-versioning (semver) with minor-version patch releases.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/README.md

- Cranelift is built with plain Cargo, and its core codegen crates have minimal dependencies. (version cranelift 0.139.x, 2026-12-23)
  > The core codegen crates have minimal dependencies and are carefully written to handle malicious or arbitrary compiler input: in particular, they do not use callstack recursion.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/README.md

- Both LLVM and Cranelift can cross-compile without rebuilding the code generator, according to the Cranelift docs. (version cranelift docs (main), 2026-12-23)
  > Can cross-compile by default without rebuilding the code generator.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/docs/compare-llvm.md

## Terms

- **llvm-sys**: Rust crate with raw bindings to LLVM's C API; its version number encodes the LLVM version (231 = LLVM 23.1.x). (https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md)
- **inkwell**: Safe, strongly typed Rust wrapper over llvm-sys; selects the LLVM version with a llvmM-N cargo feature. (https://github.com/TheDan64/inkwell)
- **llvm-config**: LLVM tool that llvm-sys runs to find the libraries and compiler options needed to link LLVM. (https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md)
- **strict-versioning**: llvm-sys cargo feature that fails the build unless the LLVM version matches the crate version exactly. (https://gitlab.com/taricorp/llvm-sys.rs/-/raw/main/README.md)
- **cranelift-module**: Cranelift crate that manages compiling multiple functions and data objects together; ObjectModule implements its Module trait. (https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/docs/index.md)
- **cranelift-frontend**: Cranelift crate with utilities for building Cranelift IR (the FunctionBuilder layer). (https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/docs/index.md)
- **cranelift-native**: Cranelift crate that detects the host machine to configure a TargetIsa. (https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/docs/index.md)
- **ObjectBuilder**: cranelift-object builder that takes an ISA and produces an ObjectModule; rejects wasm and unknown binary formats. (https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/object/src/backend.rs)
- **OptLevel**: Cranelift opt_level setting with values none, speed and speed_and_size. (https://docs.rs/cranelift-codegen/latest/cranelift_codegen/settings/struct.Flags.html)
- **regalloc_algorithm**: Cranelift setting that picks the register allocator: backtracking or single_pass. (https://docs.rs/cranelift-codegen/latest/cranelift_codegen/settings/struct.Flags.html)
- **trapnz**: Cranelift instruction that traps with a trap code when its operand is non-zero. (https://docs.rs/cranelift-codegen/latest/cranelift_codegen/ir/trait.InstBuilder.html)
- **block argument**: Cranelift's replacement for LLVM phi nodes: values passed to a basic block like call arguments. (https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/docs/compare-llvm.md)
