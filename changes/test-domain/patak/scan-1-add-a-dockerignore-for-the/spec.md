# Spec: Add a .dockerignore for the devcontainer build context

## Summary

The Dev Container builds with `"context": ".."` in `.devcontainer/devcontainer.json`, which is the repository root. The repository has no `.dockerignore`, so every build sends all of `target/` (about 1.6 GB) and `.git` to the Docker builder. The image needs only one file from the context: `rust-toolchain.toml`, which the last `COPY` copies. This makes every Dev Container build slower for developers and factory workers. The problem was found in the review of work item 001 (T19 reviewer finding, medium). This work item adds a root `.dockerignore` that sends only the files the Dockerfile copies. It also adds a test to `crates/cli/tests/devcontainer.rs` that keeps the ignore file in step with the Dockerfile's `COPY` and `ADD` sources.

- **Decisions needed**: none open. The ignore file is at the root, not `.devcontainer/Dockerfile.dockerignore` (A-01).
- **Revision**: the spec scorer found a conflict. AC-01 fixed the file to exactly `*` and `!rust-toolchain.toml`, while AC-02 and WS-09 work the list out from the Dockerfile. AC-01 now checks only the file's shape: the file exists, its first pattern is `*`, and every other pattern starts with `!`. AC-02 alone decides which `!` lines must be there. With today's Dockerfile, the two together give exactly `*`, `!rust-toolchain.toml` (see the AC-02 example). The Summary now also says that this work item waits for 001.
- **Dependencies**: work item 001-workspace-foundation must merge first. This work item cannot be planned or built until then (Human checkpoints). Today the base branch `main` has no `.devcontainer/`, no `crates/` and no `devcontainer.rs` test. They exist only on branch `001-workspace-foundation`. AC-04 needs a person or a worker that can run containers on Linux ARM64. No other system, data or team.
- **Impact on data, security and privacy**: no stored data and no personal data. Security gets slightly better: `.git` and local files stop going to the builder. The image's contents, pins and supply chain do not change (THR-03 of 001 is not affected).
- **Size**: one small pull request. It adds one file of two lines and about one test function with its helper.
- **Risks**: a later row that adds a `COPY` of another file must also add a `!` line. AC-02 fails the test until it does. That is the point of the test.

## User stories

- **P1**: As a developer or factory worker who builds the Dev Container, I want the build to send only the files the image needs, so that a build does not move gigabytes of `target/` and `.git` every time.
- **P2**: As a maintainer who changes the Dockerfile, I want a test to tell me when a copied file is missing from the ignore file, so that I find out before the image build fails.

## Acceptance criteria

The text checks guard against accidental changes, not against deliberate bypass (the same rule as AC-07 of 001).

- **AC-01** (check: unit): Given the repository root, when the devcontainer test reads `.dockerignore`, then the file exists, its first pattern line (non-empty, not starting with `#`, trimmed of spaces and `\r`) is `*`, and every later pattern line starts with `!`. Which `!` lines must be there is AC-02's rule, not this one. Proves WS-09.
- **AC-02** (check: unit): Given `.devcontainer/Dockerfile`, when the devcontainer test collects the source paths of every `COPY` and `ADD` line (shell form, without `--from=`; flags such as `--chown=` skipped; the last token is the destination), then the first pattern line of `.dockerignore` is `*`, and the remaining pattern lines are exactly one `!<source>` per collected source, with no extra and no missing line. The order of the `!` lines does not matter. Otherwise the test fails and names each missing or extra pattern. Proves WS-09.
- **AC-03** (check: unit): Given `.devcontainer/devcontainer.json`, when the devcontainer test runs, then `build.context` is still `".."` and `build.dockerfile` is still `"Dockerfile"`. The existing tests of `devcontainer.rs` (16 on the 001 branch) still pass unchanged. Proves WS-09.
- **AC-04** (check: manual): Given a Linux ARM64 host with Docker and BuildKit and a checkout where `target/` holds a built workspace, when a person runs the "Dev Container context check" (`devcontainer build --workspace-folder . --no-cache` and reads the builder's `transferring context` line, or `Sending build context` with the legacy builder), then the context sent is at most 100 kB (NFR-01), the build succeeds, and `rustc --version` in the started container prints the pin from `rust-toolchain.toml`. Proves WS-09.

## Examples

### AC-01: the ignore file's shape

These rows check only AC-01. Whether the `!` lines match the Dockerfile is AC-02 (see its table).

| `.dockerignore` pattern lines | AC-01 result |
|---|---|
| `*`, `!rust-toolchain.toml` | pass |
| `*`, `!rust-toolchain.toml`, `!ide/.node-version` | pass (shape is right; AC-02 decides whether the extra line belongs) |
| `# only the toolchain pin`, blank line, `*`, `!rust-toolchain.toml` | pass (comments and blank lines ignored) |
| `*\r`, `!rust-toolchain.toml\r` (Windows line endings) | pass (`\r` trimmed) |
| `*` only | pass (shape is right; AC-02 fails it with today's Dockerfile: missing `!rust-toolchain.toml`) |
| file missing | fail: `.dockerignore: No such file or directory` |
| `target`, `.git` | fail: first pattern is not `*` |
| `!rust-toolchain.toml`, `*` (wrong order) | fail: first pattern is not `*` (the `*` would exclude the pin again) |
| `*`, `!rust-toolchain.toml`, `node_modules` | fail: pattern 3 `node_modules` does not start with `!` |

### AC-02: in step with the Dockerfile

| Dockerfile COPY/ADD lines | `.dockerignore` patterns | Test result |
|---|---|---|
| `COPY --chown=vscode rust-toolchain.toml /tmp/alg-toolchain/rust-toolchain.toml` (today) | `*`, `!rust-toolchain.toml` | pass |
| today's line plus `COPY ide/.node-version /tmp/n` | `*`, `!rust-toolchain.toml` | fail: missing `!ide/.node-version` |
| today's line | `*`, `!rust-toolchain.toml`, `!Cargo.lock` | fail: extra `!Cargo.lock` |
| today's line plus `COPY --from=builder /out/x /x` | `*`, `!rust-toolchain.toml` | pass (`--from=` copies come from a stage, not the context) |
| `ADD a.txt b.txt /dst/` | `*`, `!b.txt`, `!a.txt` | pass (two sources, order free) |
| no COPY or ADD | `*` | pass |

Today (before the change): no `.dockerignore`, and the build context is the whole root (about 1.6 GB `target/` plus `.git`). After: only `rust-toolchain.toml` (plus the Dockerfile, which the builder always reads).

### AC-03: the context stays the root

| `devcontainer.json` `build` | Test result |
|---|---|
| `"context": ".."`, `"dockerfile": "Dockerfile"` | pass |
| `"context": "."` | fail: the copied `rust-toolchain.toml` is outside the context |

### AC-04: Dev Container context check

| Starting state | Action | Expected result |
|---|---|---|
| `target/` of about 1.6 GB, full `.git` | `devcontainer build --workspace-folder . --no-cache` | transferred context ≤ 100 kB. Build exits 0 |
| same | start the container, `rustc --version` | prints the version pinned in `rust-toolchain.toml` (1.100.1 on the 001 branch) |
| same, before the change (for comparison) | same build | context is about the size of `target/` plus `.git` (gigabytes) |

## Non-functional requirements

- **NFR-01**: The build context the Dev Container build sends is at most 100 kB with a full `target/` and `.git` in the checkout. Today it is about 1.6 GB or more. Check: AC-04 (the "Dev Container context check").

## Edge-case scan

- `data-volume`: covered. The change exists to keep large local data (`target/`, `.git`) out of the build context (AC-01, AC-04, NFR-01).
- `observability`: covered by the builder's own context-size line, which AC-04 reads. The change adds no logs.
- `terminology`: covered. The spec uses "Dev Container", "build context" and the file names the code uses.
- `lifecycle`, `identity`, `concurrency`, `outside-calls`, `ui-states`, `accessibility`, `rate-limits`, `compliance`: n/a (see edge-cases.json).

## AC coverage

Roadmap row: none. This is a follow-up to row 001 (workspace-foundation), proposed by the curator from a lesson of work item 001. It adds no system spec criterion and changes none: system AC-02 (the Dev Container and the gates) still holds as written.

## Capability changes

### workspace

The capability spec `capabilities/workspace/spec.md` is created by work item 001 (WS-01 to WS-08) and is not merged on the base branch yet. The next free id there is WS-09.

**Added**:
- **WS-09**: The repository root has a `.dockerignore` whose first pattern is `*`, followed by one `!<path>` for each context file that a `COPY` or `ADD` in `.devcontainer/Dockerfile` copies (today only `rust-toolchain.toml`), and nothing else. A test keeps the two in step. The Dev Container build context stays the repository root (`..`).

**Modified**: none

**Removed**: none

## Human checkpoints

- Before planning: work item 001-workspace-foundation is merged into `main`, so that `.devcontainer/`, `crates/cli/tests/devcontainer.rs` and `capabilities/workspace/spec.md` exist on the base branch. The plan and the build wait until then.
- Before the work item review: the "Dev Container context check" (AC-04) on a Linux ARM64 host with Docker. If the factory worker cannot run containers (QA on 001 found no docker, podman or devcontainer CLI in the sandbox), a person runs it and attaches the builder output. It can run together with 001's "Dev Container gate run".

## Out of scope

- Changing `build.context` or moving `rust-toolchain.toml`.
- Any change to the Dockerfile's contents, pins or installed tools.
- A `.devcontainer/Dockerfile.dockerignore` (A-01) and ignore files for other Docker builds (none exist).
- The JSON-array form of `COPY`/`ADD` and wildcards in `COPY` sources in the AC-02 check (A-03).
- What the running container sees: the workspace is bind-mounted, and `.dockerignore` does not apply to it.
- CI (D-47 is open).

## Sources

- Branch `origin/001-workspace-foundation`: `.devcontainer/devcontainer.json`, `.devcontainer/Dockerfile`, `.gitignore`, `crates/cli/tests/devcontainer.rs`, `capabilities/workspace/spec.md`.
- Work item record 001-workspace-foundation: `spec.md` (AC-05, AC-07, THR-03, WS-07) and `qa.json` (AC-05 needs-human: no container runtime in the sandbox).
- `/specs/.factory9/system-spec.md` (system AC-02, D-46 lines), `/specs/.factory9/roadmap/001-workspace-foundation.md`, `/specs/.factory9/decisions/d-46-local-development.md`.
- The work item text (T19 reviewer finding).

## Assumptions

- **A-01**: The ignore file is the root `.dockerignore`, not `.devcontainer/Dockerfile.dockerignore`. Why: every builder reads a root `.dockerignore` (the legacy Docker builder, BuildKit, Podman/Buildah). A per-Dockerfile ignore file is a BuildKit feature, and other builders would silently send the whole root again. No other Docker build uses the root as its context. A later build with other needs can add its own `<Dockerfile>.dockerignore`, which BuildKit prefers over the root file.
- **A-02**: The allow-list form (`*` then `!` exceptions) is used, not a deny-list of `target/` and `.git`. Why: the draft criterion asks for it, and new large or local files (for example `node_modules/` of row 021, or `.env` files) stay out without anyone editing the file.
- **A-03**: The AC-02 check reads only the shell form of `COPY`/`ADD` with literal source paths, which is the form the Dockerfile uses today. Why: it matches the existing text-check style of `devcontainer.rs` (`logical_lines`), and these checks guard against accidental changes, not deliberate bypass (001's rule).
- **A-04**: The context size limit is 100 kB. Why: the only copied file is a few hundred bytes and the Dockerfile is about 2 kB. 100 kB leaves room for builder metadata while still failing clearly if `target/` or `.git` leaks back in.
- **A-05**: The new test goes into the existing `crates/cli/tests/devcontainer.rs` and reuses its helpers (`read`, `logical_lines`). Why: the work item asks for an assertion in the devcontainer test, and 001 put all Dev Container checks there.

## Open questions

none
