# Write the developer scripts in POSIX sh

## Context

A person who clones the repository needs to reach a running `alg` with few steps. The scripts that do this (`scripts/doctor`,
`setup`, `run`, `check`) run before any Rust toolchain exists, on a stock macOS (where `/bin/sh` is bash 3.2) and a stock
Linux (where it is often dash). The rule for the `alg` CLI and the app is to call tools with argument vectors, never
through a shell. These scripts are not the CLI.

## Decision

The four scripts and their shared file `scripts/lib.sh` are POSIX `sh`. They use no bash-only syntax. The rule about
shells applies to the CLI and the app only. In the scripts, input never becomes code: arguments are passed as `"$@"`
without `eval`, and a version read from `rust-toolchain.toml` or `.devcontainer/Dockerfile` is accepted only when it is
exactly `X.Y.Z` (digits only) and is quoted in every command. The scripts hold no version number.

## Consequences

- They run on a machine with nothing installed.
- Tests run them under `dash` and `bash --posix` with fake tools on a controlled `PATH`.
- Shell code has fewer guards than Rust code, so the argument and version rules above carry the safety.
- The scripts cover macOS ARM64 and Linux ARM64 only; other systems get a message and exit code 4.

## Alternatives

- Rust or a `cargo xtask`: needs the toolchain that the script is meant to install.
- Python or Node.js: not installed on a fresh machine.
- bash features: macOS ships bash 3.2, and arrays and `[[` differ or are missing in dash.
