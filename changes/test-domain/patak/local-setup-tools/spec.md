# Spec: scripts to set up and run the project after `git clone` (local-setup-tools)

## Summary

Today, a person who clones the repository has to put the toolchain together from what `README.md` ("Run it locally") and `.devcontainer/Dockerfile` say. This work item adds four POSIX `sh` scripts in `scripts/` for macOS ARM64 and Linux ARM64:
- `doctor` checks the prerequisites and changes nothing;
- `setup` asks first, then installs what needs no administrator rights (rustup, the pinned toolchain, cargo-deny) and builds the workspace;
- `run` builds `alg` and runs it with the arguments passed through;
- `check` runs the four project gates with `--locked`.

The four scripts share one sourced file, `scripts/lib.sh`. It does the system check, reads the versions, parses options and finds tools (A-13). The scripts read the versions from `rust-toolchain.toml` and `.devcontainer/Dockerfile`. `README.md` gets the commands.

- **Size and slices** (revised after spec_score's size finding): one pull request in this project. Target: about 300 lines of shell and about 600 lines of Rust tests. One fake-tool harness in `crates/cli/tests/common/mod.rs` (AGENTS.md) runs every example table as a table-driven test: one test function per table, one row per example (A-09). The slices are built and tested in this order, and each one passes the gates on its own:
  1. `scripts/lib.sh`, `scripts/doctor` and the harness: AC-02, AC-03, AC-04, AC-11, AC-12, AC-13, AC-14, NFR-01 to NFR-03, THR-02, THR-04 (`crates/cli/tests/scripts_doctor.rs`).
  2. `scripts/setup`: AC-05 to AC-08, THR-01 (`scripts_setup.rs`).
  3. `scripts/run`, `scripts/check` and the README: AC-09, AC-10, AC-15, THR-03 (`scripts_run_check.rs`).

  When the diff grows past about 1 200 changed lines, slice 1 merges alone and slices 2 and 3 follow as PRs of this work item.
- **Dependencies**: no other work item. The manual fresh-clone check (AC-01) needs a person with a macOS ARM64 machine, a clean Linux ARM64 machine or container, and network access to the official hosts (`sh.rustup.rs`, `static.rust-lang.org`, `crates.io`). The CI system is still open (D-47), so no CI runs the check.
- **Data, security, privacy**: no stored data and no personal data. Security matters because `setup` downloads and runs installers. THR-01 to THR-04 cover this: HTTPS only, official sources, no `sudo`, no shell profile edits, arguments never evaluated.
- **Risks**: `doctor` and `setup` cover only the Rust part. LLVM/clang and Node.js/pnpm are pinned, but nothing uses them yet (deviation 2). The scripts are shell scripts, but the system spec's "never a shell" rule is about the CLI's own calls (deviation 3). No roadmap row holds this scope (deviation 1).
- **Decisions needed**: none open. The defaults are A-01 to A-14.

## User stories

- **P1**: As a developer with a fresh clone on macOS ARM64 or Linux ARM64, I run `scripts/setup` and then `scripts/run --version`, so that I have a working `alg` without reading the Dockerfile.
- **P1**: As a developer, I run `scripts/doctor` and get told which prerequisite is missing and how to install it, so I can fix my machine myself.
- **P2**: As a developer, I run `scripts/check` before I push, so I run the same gates the project runs.
- **P3**: As a developer on an unsupported system, I get a clear message at once, so I don't end up with a half-done setup.

## Acceptance criteria

The script tests are Rust integration tests in `crates/cli/tests/scripts_doctor.rs`, `scripts_setup.rs` and `scripts_run_check.rs`. They use one harness in `crates/cli/tests/common/mod.rs`, which runs a script with `sh` and a controlled `PATH`. That `PATH` holds fake tools that log their arguments to a file and give set answers, including a fake `uname`, plus symlinks to the POSIX utilities the scripts use. `HOME` and `CARGO_HOME` point into a temporary folder (A-09).

- **AC-01** (check: manual): Given a fresh clone on a supported system (macOS ARM64; or Linux ARM64 without rustup, for example `ubuntu:24.04` arm64 with `git`, `curl` and `build-essential`), when the person runs `scripts/setup`, answers `y` to every question, then runs `scripts/run --version`, then that last command prints one JSON object with `"command":"version"` and `"status":"PASS"`, which validates against `schemas/cli-output-0.1.schema.json`, and exits 0. Manual check "fresh-clone check": a person runs it on both systems and pastes the terminal output into the PR. (WS-10, WS-12)
- **AC-02** (check: unit): Given every prerequisite is present at its pinned version, when `scripts/doctor` runs, then it prints one `ok:` line per prerequisite and the last line `doctor: all prerequisites found`, and exits 0. It calls no install command (`curl`, `rustup toolchain install`, `rustup-init`, `cargo install`, `cargo build`), and it creates or changes no file. (WS-10)
- **AC-03** (check: unit): Given one prerequisite is missing or at another version, when `scripts/doctor` runs, then it prints a `missing:` or `wrong version:` line that names the tool and how to install it, ends with `doctor: <n> missing: <names>`, and exits 1. (WS-10)
- **AC-04** (check: unit): Given neither `docker` nor `podman` is on `PATH`, when `scripts/doctor` runs without options, then the container engine line is `skipped: container engine: only needed for the Dev Container (run scripts/doctor --devcontainer)` and the exit code does not change. With `--devcontainer`, the line is `missing: container engine: ...` and the exit code is 1. (WS-10)
- **AC-05** (check: unit): Given rustup, the pinned toolchain or the pinned cargo-deny is missing, when `scripts/setup` runs, then before each install it prints what it installs, the version and the source URL, and asks `Install? [y/N]`. Only `y` or `yes` (any case) installs. Any other answer installs nothing for that step, stops `setup`, and exits 1. When stdin is not a terminal and `--yes` is not given, `setup` installs nothing and exits 1 with `setup: nothing installed: run from a terminal or with --yes`. With `--yes`, `setup` answers every question yes and still prints the question and source lines. (WS-11)
- **AC-06** (check: unit): Given `setup` installs, then it runs exactly these commands:
  - for rustup: the installer from `https://sh.rustup.rs` with `-y --no-modify-path --default-toolchain none --profile minimal`;
  - for the toolchain: the `channel` and `components` of `rust-toolchain.toml`, through rustup;
  - for cargo-deny: `cargo install --locked cargo-deny@<CARGO_DENY_VERSION of .devcontainer/Dockerfile>`.

  After the installs, it runs `cargo build --locked --workspace` and exits 0 when the build passes. It writes no file outside the repository's `target/`, `CARGO_HOME` and `RUSTUP_HOME`. When it installed rustup, it prints once: `Add <CARGO_HOME>/bin to your PATH to use cargo outside these scripts`. (WS-11)
- **AC-07** (check: unit): Given `git` or a C compiler and linker (`cc`) is missing, or `curl` is missing while rustup is missing too, when `scripts/setup` runs, then it installs nothing, prints the same `missing:` line as `doctor` (how to install it, and that this needs administrator rights), and exits 1. (WS-11)
- **AC-08** (check: unit): Given every prerequisite is present at its pinned version, when `scripts/setup` runs a second time (with or without `--yes`), then it asks nothing, runs no install command and runs only `cargo build --locked --workspace`. It leaves `Cargo.lock` byte-identical and exits 0. (WS-11)
- **AC-09** (check: unit): Given the prerequisites are present, when `scripts/run <args>` runs, then it builds the `cli` package with `--locked` and runs `alg` with exactly the given arguments. Each argument is passed as one argument, never split or evaluated. It exits with `alg`'s exit code. Stdout has only what `alg` writes, and build messages go to stderr. `scripts/run --version` passes the `assert_one_object` check of `crates/cli/tests/common/mod.rs` and exits 0. `scripts/run 'a b'` gives `alg`'s `USAGE_ERROR` envelope whose message is `unknown argument or subcommand 'a b'` (one argument, with the space kept) and exits 2. A failed build gives cargo's own non-zero exit code and does not run `alg`. (WS-12)
- **AC-10** (check: unit): Given the prerequisites are present, when `scripts/check` runs, then it runs these commands, in this order and with these exact arguments:
  1. `cargo fmt --check`
  2. `cargo clippy --all-targets --locked -- -D warnings`
  3. `cargo test --locked`
  4. `cargo deny check`

  These are the same four commands as the README's "Run the tests" block. It stops at the first gate that fails, prints `check: failed: <command>`, and exits 1. When all four pass, it prints `check: all gates passed` and exits 0. (WS-13)
- **AC-11** (check: unit): Given the versions are in `rust-toolchain.toml` (`channel`) and `.devcontainer/Dockerfile` (`ARG CARGO_DENY_VERSION=`), when the scripts run, then they use those values. No file under `scripts/` holds a version number: the regex `[0-9]+\.[0-9]+\.[0-9]+` finds nothing there. When a test copy of `rust-toolchain.toml` says `channel = "1.99.0"`, `doctor` wants toolchain `1.99.0`. (WS-14)
- **AC-12** (check: unit): Given a version value that is not exactly `X.Y.Z` (digits only) in either file, or a missing file, when any script that needs that value runs, then it runs no tool with it, prints `<script>: cannot read the <name> version from <file>`, and exits 1. (WS-10)
- **AC-13** (check: unit): Given `uname -s`/`uname -m` is neither `Darwin`/`arm64` nor `Linux`/`aarch64` (`arm64` is accepted on Linux too), when any of the four scripts runs, then before anything else it prints `<script>: unsupported system <uname -s> <uname -m>: supported are macOS ARM64 and Linux ARM64` to stderr, runs no other command, and exits 4. (WS-10)
- **AC-14** (check: unit): Given an option that `doctor`, `setup` or `check` does not know, or `-h`/`--help`, when the script runs, then an unknown option prints `<script>: unknown option <option>` and the usage line to stderr and exits 2. `-h` or `--help` prints the usage to stdout and exits 0. `run` has no options of its own: every argument goes to `alg` (AC-09). (WS-10)
- **AC-15** (check: unit): Given `README.md`, then its `## Run it locally` section has a fenced `sh` block with the four lines `scripts/doctor`, `scripts/setup`, `scripts/run --version` and `scripts/check`, in that order, and the existing tests of `crates/cli/tests/repo_files.rs` still pass. (WS-14)

## Examples

Each table below is one table-driven test in the slice's test file. Each row is one case.

**AC-01: fresh clone** (manual)

| System | Starting state | Action | Expected |
|---|---|---|---|
| macOS 15 arm64 | Xcode Command Line Tools, no rustup | `scripts/setup`, answer `y` ×3, then `scripts/run --version` | `{"schemaVersion":"0.1","command":"version","status":"PASS",...}`, exit 0 |
| Linux aarch64 container | `git curl build-essential`, no rustup | same | same JSON, exit 0 |

Today: there is no `scripts/` folder. The person follows the README by hand.

**AC-02 / AC-03: doctor** (fake tools; the pinned values today: toolchain `1.100.1`, cargo-deny `0.22.3`)

| Starting state | Action | Expected lines (prefix) | Exit |
|---|---|---|---|
| all present | `scripts/doctor` | `ok: git`, `ok: cc`, `ok: rustup`, `ok: toolchain 1.100.1 (rustfmt, clippy)`, `ok: cargo-deny 0.22.3`, `skipped: container engine: ...`, `doctor: all prerequisites found` | 0 |
| no `rustup` on PATH (and none in `$CARGO_HOME/bin`) | `scripts/doctor` | `missing: rustup: run scripts/setup, or see https://rustup.rs`; the toolchain and cargo-deny lines say `missing: ...: needs rustup` | 1 |
| toolchain `1.100.1` not installed | `scripts/doctor` | `missing: toolchain 1.100.1: run scripts/setup` | 1 |
| toolchain installed without `clippy` | `scripts/doctor` | `missing: toolchain 1.100.1 component clippy: run scripts/setup` | 1 |
| `cargo deny --version` says `cargo-deny 0.21.0` | `scripts/doctor` | `wrong version: cargo-deny 0.21.0, needs 0.22.3: run scripts/setup` | 1 |
| no `git` (Linux) | `scripts/doctor` | `missing: git: install the package git with your system's package manager (needs administrator rights)` | 1 |
| no `git` (macOS) | `scripts/doctor` | `missing: git: run xcode-select --install` | 1 |
| no `cc` (Linux) | `scripts/doctor` | `missing: cc: install build-essential (Debian, Ubuntu) or gcc with your system's package manager (needs administrator rights)` | 1 |
| no `git`, no `rustup` | `scripts/doctor` | both lines; last line `doctor: 4 missing: git, rustup, toolchain 1.100.1, cargo-deny 0.22.3` | 1 |

**AC-04: container engine**

| Starting state | Action | Expected | Exit |
|---|---|---|---|
| no docker, no podman | `scripts/doctor` | `skipped: container engine: only needed for the Dev Container (run scripts/doctor --devcontainer)` | 0 (when the rest is ok) |
| no docker, no podman | `scripts/doctor --devcontainer` | `missing: container engine: install Docker (https://docs.docker.com/get-docker/) or Podman (https://podman.io)` | 1 |
| `podman` present | `scripts/doctor --devcontainer` | `ok: container engine podman` | 0 |

**AC-05 / AC-06 / AC-07: setup asks, installs, refuses**

| Starting state | Input | Expected | Exit |
|---|---|---|---|
| no rustup, terminal | `y`, `y`, `y` | before each install, a line such as `setup: will install rustup (latest installer) from https://sh.rustup.rs`, then `Install? [y/N]`; the three install commands of AC-06; then `cargo build --locked --workspace` | 0 |
| no rustup, terminal | `n` | `setup: rustup not installed`; no install command, no build | 1 |
| no rustup, terminal | empty line (Enter) | same as `n` | 1 |
| no rustup, stdin is `/dev/null`, no `--yes` | - | `setup: nothing installed: run from a terminal or with --yes` | 1 |
| no rustup | `--yes` | the source lines printed; installs without asking | 0 |
| only cargo-deny `0.21.0` | `y` | `setup: will install cargo-deny 0.22.3 from crates.io (cargo install --locked)`; the fake cargo logs `install --locked cargo-deny@0.22.3` | 0 |
| no `git` | `--yes` | `missing: git: ...`; no install command | 1 |
| no rustup and no `curl` | `--yes` | `missing: curl: ... (needs administrator rights)`; no install command | 1 |
| the fake installer exits 1 (no network) | `--yes` | `setup: failed: rustup installer from https://sh.rustup.rs`; no later step runs | 1 |

The test gives the "terminal" a pseudo-terminal, or it sets the harness switch that `lib.sh` reads in place of `[ -t 0 ]` (A-09).

**AC-08: second run**

| Starting state | Action | Expected | Exit |
|---|---|---|---|
| all present | `scripts/setup` | no question; the fake-tool log has only `cargo build --locked --workspace`; `Cargo.lock` byte-identical | 0 |
| all present, stdin `/dev/null` | `scripts/setup` | same (nothing to ask, so no terminal is needed) | 0 |

**AC-09: run** (the real `cargo` and `alg` of the workspace)

| Action | Expected stdout | Exit |
|---|---|---|
| `scripts/run --version` | the one JSON object of `alg --version` | 0 |
| `scripts/run --help` | `alg`'s usage text | 0 |
| `scripts/run --bogus` | `USAGE_ERROR` envelope, message `unknown argument or subcommand '--bogus'` | 2 |
| `scripts/run` (no arguments) | `USAGE_ERROR` envelope, message contains `a subcommand is required` | 2 |
| `scripts/run '$(touch x)'` (cwd: the test's temp folder) | `USAGE_ERROR` envelope, message `unknown argument or subcommand '$(touch x)'`; no file `x` is created | 2 |
| `scripts/run 'a b'` | `USAGE_ERROR` envelope, message `unknown argument or subcommand 'a b'`: `alg` got one argument `a b` and rejects it as an unknown subcommand | 2 |

**AC-10: check** (a fake `cargo` that fails on a chosen gate)

| Fake fails on | Expected stderr last line | Gates called | Exit |
|---|---|---|---|
| none | `check: all gates passed` | all 4, in order | 0 |
| `clippy` | `check: failed: cargo clippy --all-targets --locked -- -D warnings` | fmt, clippy | 1 |
| `deny` | `check: failed: cargo deny check` | all 4 | 1 |
| cargo-deny not installed | `missing: cargo-deny 0.22.3: run scripts/setup`, before any gate | none | 1 |

**AC-11 / AC-12: versions from the repository**

| File content | Action | Expected | Exit |
|---|---|---|---|
| `channel = "1.100.1"`, `ARG CARGO_DENY_VERSION=0.22.3` | `scripts/doctor` | wants `1.100.1` and `0.22.3` | per state |
| `channel = "1.99.0"` (test copy) | `scripts/doctor` | `missing: toolchain 1.99.0: run scripts/setup` | 1 |
| `channel = "stable"` | `scripts/doctor` | `doctor: cannot read the toolchain version from rust-toolchain.toml` | 1 |
| `channel = "1.100.1; rm -rf ~"` | `scripts/setup --yes` | `setup: cannot read the toolchain version from rust-toolchain.toml`; no rustup call | 1 |
| no `ARG CARGO_DENY_VERSION` line | `scripts/check` | `check: cannot read the cargo-deny version from .devcontainer/Dockerfile` | 1 |

**AC-13: unsupported system** (fake `uname`)

| `uname -s` / `uname -m` | Script | Expected | Exit |
|---|---|---|---|
| `Darwin` / `arm64` | any | runs | - |
| `Linux` / `aarch64` | any | runs | - |
| `Linux` / `arm64` | any | runs | - |
| `Darwin` / `x86_64` | `setup` | `setup: unsupported system Darwin x86_64: supported are macOS ARM64 and Linux ARM64`; no other command logged | 4 |
| `Linux` / `x86_64` | `doctor` | the same message with `doctor` | 4 |
| `MINGW64_NT-10.0` / `x86_64` | `run` | the same message with `run`; `alg` does not run | 4 |
| `FreeBSD` / `arm64` | `check` | the same message with `check` | 4 |

**AC-14: usage**

| Action | Expected | Exit |
|---|---|---|
| `scripts/doctor --bogus` | stderr `doctor: unknown option --bogus` and the usage line | 2 |
| `scripts/setup --help` | stdout `usage: scripts/setup [--yes]` | 0 |
| `scripts/check -x` | stderr `check: unknown option -x` and the usage line | 2 |

**AC-15: README**

| Starting state | Expected |
|---|---|
| `## Run it locally` without scripts | the section starts with an `sh` block: `scripts/doctor`, `scripts/setup`, `scripts/run --version`, `scripts/check`; the rest of the section stays |

## Non-functional requirements

- **NFR-01**: The scripts use only POSIX `sh` and the POSIX utilities. They start with `#!/bin/sh` and use no bash-only syntax (`[[`, arrays, `local`, `source`, `$'...'`, `function`). Check, automated: the harness runs the AC-02, AC-05 and AC-13 tables under `dash` and again under `bash --posix`. Both are on the factory worker, and `bash --posix` is the mode macOS `/bin/sh` runs in (bash 3.2). A test also scans `scripts/` for the bash-only words above. Check, manual: AC-01's fresh-clone check runs the scripts under macOS's own `/bin/sh`. That check covers what differs only in bash 3.2.
- **NFR-02**: `scripts/doctor` makes no network call and writes no file. Check: AC-02's test logs every fake tool call (no `curl`, no install, no build). It compares a listing with the sizes and modification times of the repository and of the temporary `HOME` before and after the run.
- **NFR-03**: The four scripts are tracked in git with mode `100755`. `scripts/lib.sh` is sourced, not run, and has mode `100644`. Check: `scripts_doctor.rs` reads `git ls-files -s scripts/`.

## Threats

- **THR-01**: Someone on the network, or a fake mirror, swaps the rustup installer or a toolchain while it downloads, and code runs as the developer → `setup` downloads only from `https://sh.rustup.rs`, with `curl --proto '=https' --tlsv1.2 -sSf`. The toolchain comes only through rustup (`static.rust-lang.org`). cargo-deny and the crates come only through cargo from crates.io (`deny.toml` allows only that registry). No other host and no `http://`. The installer itself is not pinned (D-76). (check: a test reads `scripts/` and finds every `curl` call with `--proto '=https'` and only the host `sh.rustup.rs`, and no `http://` and no `wget`. AC-06's fake-tool log shows the installer URL.)
- **THR-02**: A script gets more rights than the developer gave it, or changes the developer's shell for good → no script calls `sudo`, `su`, `doas` or `pkexec`, writes to `/etc`, `/usr` or `/opt`, or edits a shell profile (`.profile`, `.bashrc`, `.bash_profile`, `.zshrc`, `.zprofile`, `config.fish`). rustup runs with `--no-modify-path`. (check: a test scans the scripts for these words. AC-06's test asserts `--no-modify-path` and that the temporary `HOME` has no profile file after `setup --yes`.)
- **THR-03**: An argument to `run` reaches a shell as code (`$(...)`, `;`, spaces) → `run` passes `"$@"` unchanged to `cargo run -- "$@"`, with no `eval` and no unquoted expansion. (check: AC-09's `'$(touch x)'` example creates no file, and a scan of `scripts/` finds no `eval`.)
- **THR-04**: A changed `rust-toolchain.toml` or `Dockerfile` puts shell code into a version value that a script then runs → the scripts accept only `^[0-9]+\.[0-9]+\.[0-9]+$` and quote the value in every command. (check: AC-12's `1.100.1; rm -rf ~` example.)

## AC coverage

Roadmap row: none

No roadmap row holds local setup scripts. Row 001 (workspace foundation) is built and merged. This work item keeps its criteria (AC-01 to AC-03 of the system spec, WS-01 to WS-09) unchanged. `check` runs exactly the WS-05/WS-08 gates.

## Deviations

1. **Scope that no roadmap row holds.** The roadmap has no row for setup scripts. This work item adds `scripts/doctor`, `setup`, `run` and `check` to the local development of D-46 / system spec section 8, as an addition outside the 30 rows.
2. **Only the Rust part is checked and installed.** System spec section 8 "Local development" and D-46 list rustup with the pinned toolchain, the pinned LLVM and clang, and the pinned Node.js with pnpm. `doctor` and `setup` cover git, cc, rustup, the pinned toolchain, cargo-deny and, optionally, a container engine. They leave out LLVM/clang, which no crate uses until rows 006/009 choose and build the backend. They leave out Node.js/pnpm too, because `ide/` does not exist until row 021. The rows that add those tools add them to the scripts.
3. **Shell scripts in the repository.** System spec section 8 "Outside calls" says "Local tools: argument vectors only, never a shell" (D-35), and the Security baseline says "No shell" (D-40). Those rules are about the `alg` CLI and the app calling tools. The developer scripts are POSIX `sh` and are not part of the CLI or of a release asset. THR-03 and THR-04 keep input from becoming code.

## Capability changes

### workspace

The highest id in `capabilities/workspace/spec.md` on the base branch is WS-09. The new ids start at WS-10.

**Added**:
- **WS-10**: `scripts/doctor` checks the prerequisites on macOS ARM64 and Linux ARM64: `git`, a C compiler and linker (`cc`), `rustup`, the toolchain named by `rust-toolchain.toml` with its components, and cargo-deny at the `CARGO_DENY_VERSION` of `.devcontainer/Dockerfile`. With `--devcontainer`, it also checks for `docker` or `podman`. It prints one line per prerequisite (`ok:`, `missing:`, `wrong version:` or `skipped:`), with how to install each missing one. It exits 0 when none is missing and 1 otherwise. It installs nothing, writes no file and makes no network call. All four scripts exit 4 with a message on any other system, exit 2 on an unknown option, and exit 1 when a version in those files is not exactly `X.Y.Z`.
- **WS-11**: `scripts/setup` installs only what needs no administrator rights: rustup from `https://sh.rustup.rs` (with `--no-modify-path`), the pinned toolchain through rustup, and cargo-deny at the pinned version with `cargo install --locked`. Before each install, it names what it installs, the version and the source, and asks. Without a terminal, it needs `--yes`. It never runs `sudo` and never edits a shell profile. It then runs `cargo build --locked --workspace`. A second run asks nothing, installs nothing and exits 0.
- **WS-12**: `scripts/run` builds the `cli` package with `--locked` and runs `alg` with its arguments passed through unchanged. Stdout carries only `alg`'s output, and the exit code is `alg`'s.
- **WS-13**: `scripts/check` runs `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` and `cargo deny check`, in that order. It stops at the first failure, names it, and exits 1. It exits 0 when all four pass.
- **WS-14**: No file under `scripts/` holds a version number: the versions come from `rust-toolchain.toml` and `.devcontainer/Dockerfile`. The "Run it locally" section of `README.md` shows `scripts/doctor`, `scripts/setup`, `scripts/run --version` and `scripts/check`.

**Modified**: none

**Removed**: none

## Edge-case scan

- `outside-calls`: covered by AC-05, AC-06 (the failed-installer example) and THR-01. A failed download stops `setup` with exit 1 and names the source. Running `setup` again picks up where it stopped (AC-08). No retries (A-07).
- `observability`: covered. One line per prerequisite or step, a final summary line, and failures that name the tool or the command (AC-02, AC-03, AC-10).
- `accessibility`: assumed (A-08). Plain text only, with no colour or cursor codes, so screen readers and logs can read it.
- `terminology`: covered. The spec uses "prerequisite", "pinned toolchain", "gate", "Dev Container" and `alg`, as the README and the capability specs do.
- `lifecycle`, `identity`, `data-volume`, `concurrency`, `ui-states`, `rate-limits`, `compliance`: n/a (see edge-cases.json).

## Human checkpoints

- Before the PR merges (or the PR of slice 3, when the slices merge apart): a person runs the "fresh-clone check" (AC-01) on a macOS ARM64 machine and on a clean Linux ARM64 machine or container with network access, and pastes the output into the PR. The factory workers have no general network and no macOS.

## Out of scope

- Windows, x86_64 and every other system: those get the AC-13 message.
- Installing anything that needs administrator rights (git, cc, curl, Docker/Podman, the Xcode Command Line Tools). The scripts only say how.
- LLVM/clang, Node.js and pnpm (deviation 2), the graphical IDE, packaging and release.
- Building or starting the Dev Container from the scripts.
- CI files (D-47 is open).
- Changes to `architecture.md`, `.devcontainer/`, `rust-toolchain.toml` and the `alg` code.

## Sources

- The work item text (this task).
- `/workspace/README.md`, sections "Run it locally", "Build and try the CLI" and "Run the tests".
- `/workspace/rust-toolchain.toml` (`channel = "1.100.1"`, `components = ["rustfmt", "clippy"]`) and `/workspace/.devcontainer/Dockerfile` (`ARG CARGO_DENY_VERSION=0.22.3`, the rustup installer line).
- `/workspace/AGENTS.md` (the gate commands, `--locked`, shared test helpers in `crates/cli/tests/common/mod.rs`).
- `/workspace/crates/cli/tests/repo_files.rs` (the README gate and `--locked` checks), `crates/cli/tests/common/mod.rs` (`assert_one_object`, `#![allow(dead_code)]`) and `crates/cli/tests/cli_usage.rs`.
- `/workspace/crates/cli/src/args.rs` (the message `unknown argument or subcommand '<arg>'`).
- `/workspace/deny.toml` (crates.io only).
- `/specs/capabilities/workspace/spec.md` (WS-01 to WS-09) and `/specs/capabilities/cli-output/spec.md` (CLI-OUT-02, CLI-OUT-04, CLI-OUT-05).
- `/specs/.factory9/system-spec.md`, section 8 (Local development, Outside calls, Security baseline) and AC-01 to AC-03.
- `/specs/.factory9/roadmap/001-workspace-foundation.md`.
- Decisions D-11 (platforms), D-46 (local development), D-47 (CI open) and D-76 (the rustup installer is not pinned).
- `/factory-work-item/spec-readiness.json` (the spec_score findings that this revision answers).

## Assumptions

- **A-01**: The cargo-deny version is read from `ARG CARGO_DENY_VERSION=` in `.devcontainer/Dockerfile`, and the toolchain from `channel` (and `components`) in `rust-toolchain.toml`. No new version file is added. Why: the work item says "versions come from the files in the repository", and those are the files that pin them today.
- **A-02**: The scripts are POSIX `sh` files without an extension: `scripts/doctor`, `scripts/setup`, `scripts/run` and `scripts/check`. Why: they must run on a stock macOS (bash 3.2 as `sh`) and a stock Linux (dash) with nothing installed, and the work item names them without an extension.
- **A-03**: `doctor` also checks `cc` (a C compiler and linker), and `setup` checks `curl` when it must download rustup. Why: Rust needs a system linker to build `alg`, the rustup installer is fetched with curl, and neither can be installed without administrator rights.
- **A-04**: The container engine is optional by default and required with `doctor --devcontainer`. Docker and Podman both count. Why: the work item says "a container engine if the Dev Container is used", and the script cannot tell on its own whether the person will use the Dev Container.
- **A-05**: Exit codes: 0 done; 1 a prerequisite is missing, a gate or step failed, or the person said no; 2 usage error; 4 unsupported system. `run` returns `alg`'s code (or cargo's when the build fails). Why: this follows the CLI's existing codes (CLI-OUT-02: 2 usage, 4 environment).
- **A-06**: `doctor` writes its report to stdout. `setup`, `run` and `check` write their own messages to stderr, so stdout carries only what the tools write (for `run`, only `alg`'s JSON). Why: the project rule that stdout carries the result and logs go to stderr (CLI-OUT-05).
- **A-07**: No retries and no extra timeouts. A failed download stops `setup`, and the person runs it again, which resumes (AC-08). Why: installers commonly rely on their tools' own behaviour (curl, rustup, cargo).
- **A-08**: Plain text output: no colours, no spinners, English only. Why: the project's existing output (stderr logs) is plain text, and nothing is localized.
- **A-09**: The script tests run the scripts with fake tools on a controlled `PATH`, a fake `uname` and a temporary `HOME`/`CARGO_HOME`, and make no network call. They live in three files, one per slice (`scripts_doctor.rs`, `scripts_setup.rs`, `scripts_run_check.rs`), and use one harness (fake-tool folder, call log reader, temporary home, a run under a chosen shell) in `crates/cli/tests/common/mod.rs`. Slice 1 adds the harness. Each example table is one table-driven test. To stand in for a terminal, the harness uses a pseudo-terminal, or an environment switch (for example `ALG_SCRIPTS_ASSUME_TTY=1`) that only `lib.sh` reads, in place of `[ -t 0 ]`. Why: AGENTS.md says the sandbox has no general network and that shared test helpers belong in `common/mod.rs`, and the repository checks already live in `crates/cli/tests/`.
- **A-10**: The scripts find tools on `PATH` and then in `${CARGO_HOME:-$HOME/.cargo}/bin`, which they add to their own `PATH` only. They respect `CARGO_HOME` and `RUSTUP_HOME`. Why: rustup installs there, and the work item forbids changes to shell profiles.
- **A-11**: `run` uses `cargo run --locked --quiet -p cli -- "$@"` (a debug build). Why: this matches the README's `cargo run -p cli -- --version` with the project's `--locked` rule.
- **A-12**: `setup` installs cargo-deny with `cargo install --locked`, which builds it from source from crates.io. It downloads no prebuilt binary. Why: the Dev Container installs it the same way, and crates.io is the only source `deny.toml` allows.
- **A-13**: The four scripts source one shared file, `scripts/lib.sh` (POSIX `.`, found next to the script through `$0`). It holds the system check (AC-13), the version reads and their validation (AC-11, AC-12), the option parsing (AC-14) and the tool lookup (A-10). Why: the four scripts share these rules, and one copy keeps the change small and the rules the same in every script.
- **A-14**: `setup` adds `--no-modify-path` to the rustup installer flags that the Dockerfile uses. Why: in the Dev Container, `ENV PATH` puts cargo on the path. On a developer's machine, the work item forbids changes to shell profiles, which the installer would otherwise make. This does not conflict with WS-07, which pins only the toolchain names (`--default-toolchain none`).

## Open questions

None.
