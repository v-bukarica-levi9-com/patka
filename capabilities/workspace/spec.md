---
code:
  levi9-demo/test-domain/patak:
    sources: [Cargo.toml, Cargo.lock, rust-toolchain.toml, .dockerignore, deny.toml, README.md, architecture.md, .devcontainer/*, crates/*/Cargo.toml, crates/model/src/*.rs, crates/validate/src/lib.rs, crates/render/src/lib.rs, crates/cli/tests/layering.rs, crates/cli/tests/repo_files.rs, crates/cli/tests/devcontainer.rs, crates/cli/tests/supply_chain.rs, crates/cli/tests/common/mod.rs, crates/cli/tests/scripts_doctor.rs, crates/cli/tests/scripts_setup.rs, crates/cli/tests/scripts_run_check.rs, scripts/*]
    based_on: f852d3d9ea5a1efb98585227779569bb7a2beec1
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
- **WS-10**: `scripts/doctor` checks the prerequisites on macOS ARM64 and Linux ARM64: `git`, a C compiler and linker (`cc`), `rustup`, the toolchain named by `rust-toolchain.toml` with its components, and cargo-deny at the `CARGO_DENY_VERSION` of `.devcontainer/Dockerfile`. With `--devcontainer`, it also checks for `docker` or `podman`. It prints one line per prerequisite (`ok:`, `missing:`, `wrong version:` or `skipped:`), with how to install each missing one. It exits 0 when none is missing and 1 otherwise. It installs nothing, writes no file and makes no network call. All four scripts exit 4 with a message on any other system, exit 2 on an unknown option, and exit 1 when a version in those files is not exactly `X.Y.Z`.
- **WS-11**: `scripts/setup` installs only what needs no administrator rights: rustup from `https://sh.rustup.rs` (with `--no-modify-path`), the pinned toolchain through rustup, and cargo-deny at the pinned version with `cargo install --locked`. Before each install, it names what it installs, the version and the source, and asks. Without a terminal, it needs `--yes`. It never runs `sudo` and never edits a shell profile. It then runs `cargo build --locked --workspace`. A second run asks nothing, installs nothing and exits 0.
- **WS-12**: `scripts/run` builds the `cli` package with `--locked` and runs `alg` with its arguments passed through unchanged. Stdout carries only `alg`'s output, and the exit code is `alg`'s.
- **WS-13**: `scripts/check` runs `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` and `cargo deny check`, in that order. It stops at the first failure, names it, and exits 1. It exits 0 when all four pass.
- **WS-14**: No file under `scripts/` holds a version number: the versions come from `rust-toolchain.toml` and `.devcontainer/Dockerfile`. The "Run it locally" section of `README.md` shows `scripts/doctor`, `scripts/setup`, `scripts/run --version` and `scripts/check`.
