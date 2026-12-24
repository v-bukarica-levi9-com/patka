# Check and install only the Rust prerequisites in the setup scripts

## Context

The Dev Container pins more than Rust: LLVM and clang, Node.js and pnpm. No crate uses LLVM yet, and the `ide/` project
(which needs Node.js and pnpm) does not exist yet.

## Decision

`scripts/doctor` and `scripts/setup` cover `git`, a C compiler and linker (`cc`), `rustup`, the pinned toolchain,
`cargo-deny` and, with `doctor --devcontainer`, a container engine. They neither check nor install LLVM, clang, Node.js
or pnpm. The work that first uses one of these tools adds it to the scripts.

## Consequences

- The scripts stay short and every tool they name is used by the build today.
- A person who works on the IDE later must install Node.js and pnpm by hand, or use the Dev Container, until the scripts learn them.

## Alternatives

- Check every pinned tool now: it would demand tools that nothing uses and make `doctor` fail for no reason.
