---
code:
  levi9-demo/test-domain/patak:
    sources: [Cargo.toml, Cargo.lock, rust-toolchain.toml, .dockerignore, deny.toml, README.md, architecture.md, .devcontainer/*, crates/*/Cargo.toml, crates/model/src/*.rs, crates/validate/src/lib.rs, crates/render/src/lib.rs, crates/cli/tests/layering.rs, crates/cli/tests/repo_files.rs, crates/cli/tests/devcontainer.rs, crates/cli/tests/supply_chain.rs]
    based_on: 5ca3fbce0340bdc02c46a6a87bf7c85c570e5659
---

# workspace

The Rust code of the project is one Cargo workspace with a fixed set of crates, a layering rule between them, a pinned toolchain and a Dev Container in which the gates pass.

## Requirements

- **WS-01**: The Rust code is one Cargo workspace with the crates `model`, `validate`, `render`, `interp`, `codegen`, `contract`, `testgen`, `verify`, `evidence`, `agent` and `cli` under `crates/`. It builds with `cargo build --locked --workspace`.
- **WS-02**: A layering test reads `cargo metadata` and fails on any workspace-internal dependency (normal, build or dev) that the Layer rules table of `architecture.md` does not allow, and on a workspace crate that has no row there. The rows of `wasm` and `app` are checked once those crates exist.
- **WS-03**: The sources of `model`, `validate` and `render` contain no `std::fs`, `std::process` or `std::net` outside comments, written as a path, inside a `std::{...}` group, or through `std::*`. A source check fails on any of them.
- **WS-04**: `rust-toolchain.toml` pins one exact stable Rust version with rustfmt and clippy, and `Cargo.lock` is committed and tracked by git.
- **WS-05**: The gates `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` and `cargo deny check` pass in the Dev Container on Linux ARM64, and the tools in it print their pinned versions.
- **WS-06**: `deny.toml` fails the build on vulnerability advisories and yanked crates, allows only the listed licences, warns on multiple versions of a crate, and denies unknown registries and git sources.
- **WS-07**: The Dev Container (`.devcontainer/`, `linux/arm64`) has a base image pinned by digest, LLVM and clang of one major version, exact versions of Node.js, pnpm and cargo-deny, WebKitGTK (`libwebkit2gtk-4.1-dev`), and Rust through rustup from `rust-toolchain.toml`. Every toolchain that a `rustup toolchain install|uninstall`, `rustup install`, `rustup default`, `cargo +<x>` or `--default-toolchain` command in the Dockerfile names is that pin (`none` for `--default-toolchain`). The rustup installer itself is not pinned.
- **WS-08**: A `Cargo.lock` that is out of date with any `Cargo.toml` fails the gates: they run with `--locked` and never rewrite the file. `README.md` and the "Local development" list in `architecture.md` show the gate commands with `--locked`, and no `cargo build`, `cargo clippy` or `cargo test` command there without it.
- **WS-09**: The repository root has a `.dockerignore` whose first pattern is `*`, followed by one `!<path>` for each context file that a `COPY` or `ADD` in `.devcontainer/Dockerfile` copies (today only `rust-toolchain.toml`), and nothing else. A test keeps the two in step. The Dev Container build context stays the repository root (`..`).
