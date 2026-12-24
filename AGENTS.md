# Rules for agents in this repository

## Layout
- One Cargo workspace; crates live in `crates/<name>`. Which crate may depend on which is fixed by the layering test (`crates/cli/tests/layering.rs`). Read it before adding a dependency between crates.
- Shared helpers of the integration tests live in `crates/cli/tests/common/mod.rs`. Use them; do not copy them into a test file.

## Checks (all must pass)
- `cargo fmt --check`
- `cargo clippy --all-targets --locked -- -D warnings`
- `cargo test --locked`
- `cargo deny check`

The checks use `--locked`. After changing a `Cargo.toml`, run `cargo build` once without `--locked` and commit the updated `Cargo.lock`.

## Dependencies
- Declare third-party versions in `[workspace.dependencies]` of the root `Cargo.toml`; a crate uses `name = { workspace = true }`.
- `deny.toml` limits licenses and sources. Add only crates from crates.io.
- Workspace crates set `publish.workspace = true`.

## Planning parallel tasks
- When several tasks add tests to the same folder, create the shared helpers in an earlier task and name them in the later ones.
- The sandbox has no general network. Exact versions and image digests must come from files in the repository or from a person.
- The build environment has no Node.js or pnpm.

Read `.factory9/lessons.md` before you start: rules learned in this repository.

## Specifications and QA evidence
- State what the change must not do as "Must not ..." lines under `## Out of scope` (for example: files it must not touch, dependencies it must not add, data or behaviour it must not change).
- If a criterion says that something stays unchanged, its test compares the state before and after.
- In QA evidence, give for every acceptance criterion the test name, the command and its result. For a manual check, say what was done and what was seen.
- Keep a work item to about 12 acceptance criteria. If it needs more, say so in the Summary and propose how to split it.
