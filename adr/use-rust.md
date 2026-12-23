# Use Rust for the toolchain core and the CLI

## Context

The toolchain contains a compiler, an interpreter, a test generator, a runner for untrusted programs and a CLI. It
must also run its validator and renderer inside a webview. The specification does not name an implementation language.

## Decision

All non-UI code is stable Rust, pinned in `rust-toolchain.toml`. `Cargo.lock` is committed. The CLI uses `clap`, and the
file formats use `serde` and `serde_json`. The desktop IDE's user interface is TypeScript (see
`use-tauri-desktop-ide.md`).

## Consequences

- One language for the compiler, the CLI, the interpreter and the desktop app's native side, so they share types.
- The validator and renderer compile to WebAssembly and run in the webview.
- Strong typing helps with the stable diagnostic codes and the status enums.
- A contributor needs the Rust toolchain. The Dev Container provides it.

## Alternatives

- Python with llvmlite: fast to prototype, but there is no practical Cranelift path, the CLI is harder to ship as a single binary, and the reference interpreter is slow on loops.
- C++: native for LLVM, but it has no Cranelift and is slower to develop safely.
- TypeScript or Node.js: weak native backend bindings.
