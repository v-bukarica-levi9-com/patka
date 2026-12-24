# Lessons

Rules the factory learned in this repository, confirmed by more than one work item or approved by a person. Every
agent of the factory reads them. Each rule ends with the ids of its lessons on the factory's Lessons page.

- The security scan (osv-scanner) matches path-only workspace crates in Cargo.lock by name against crates.io, so generic crate names (model, cli, agent) give false advisories and 'not in registry' findings. An agent cannot clear them by code change; a person must accept them with security.accept. Do not rename crates the spec fixes. (CL-01)
- In the sandbox, build and test with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_CODEGEN_UNITS=16 CARGO_BUILD_JOBS=1` and a CARGO_TARGET_DIR under /tmp (or `cargo test -j1`); a default build of jsonschema or its test binaries is killed by the out-of-memory killer. (CL-02)
- The implementer sandbox reaches only github.com and index.crates.io. mcr.microsoft.com, nodejs.org, registry.npmjs.org and apt.llvm.org are unreachable, so image digests and Node/pnpm versions cannot be looked up. A task that needs them must get the values from a person (the spec or an answer). (CL-03)
- Shared Rust integration-test helpers live in crates/cli/tests/common/mod.rs (workspace_root, is_exact_version, workspace_packages, run_alg, assert_one_object). New test files must use them; grep crates/ for CARGO_MANIFEST_DIR, `fn root` and `"metadata"`: the only hits should be in common/mod.rs. (CL-04)
- Plain `cargo test` re-creates a deleted or stale Cargo.lock, so a test cannot see it. Prove a lockfile is tracked with `git ls-files --error-unmatch Cargo.lock`, and prove it is current with the `--locked` flag on the gate commands. (CL-05)
- Rust std gives a working sink when stdout is closed (`>&-`), so exit 0 is correct. Test the write-failure path (exit 4) with a pipe whose read end is closed. (CL-06)
- crates/model/src/lib.rs starts with `//!` doc lines, so a `use` inserted on line 1 does not compile (E0753). To test the std::fs source check there, turn the doc lines into `//` comments or use an undeclared .rs file under src/. (CL-07)
- Run one integration test file with `cargo test --locked -p cli --test devcontainer`. For the full `cargo test --locked` run, grep the output for `FAILED` to confirm that nothing failed. (CL-08)
