# Tasks: scan-3-tighten-the-ac-04-source-scan

## Wave 1

### T1: Skip only closure thread-scope spawns in the AC-04 scan

Precondition: origin/main (>= c6b647b) is merged into the branch, so crates/cli/tests/harness_lock.rs exists (hits() at lines 86-93). Change only hits(), its doc comment, and add one test in that file.

1. hits(file, text, pattern): keep line-based enumeration and the `{file}:{line}: {pattern}` format. Remove the `scope`+pattern exemption entirely. When pattern equals [".", "spawn("].concat(), skip a line only if (a) for every occurrence of the pattern (match_indices), the rest of the line after it, trim_start()ed, starts with '|' or with "move" then trim_start() then '|', and (b) the line does not contain "Command". For every other pattern, every line containing it is a hit. Std only. Doc comment uses the A-04 words: a thread-scope spawn (`std::thread::Scope::spawn` with a closure) is no child start.

2. New #[test] fn hits_skips_only_thread_scope_spawns: table-driven calls of hits("sample.rs", text, pattern) asserting exactly each row of the spec's AC-03 table: `scope.spawn(move || {` -> []; `let c = child_scope.spawn().unwrap();` -> ["sample.rs:1: .spawn("]; `child_scope.spawn(move || Command::new("x").spawn())` -> ["sample.rs:1: .spawn("]; `scope.output()` with .output( -> ["sample.rs:1: .output("]; `child_scope.status()` with .status( -> ["sample.rs:1: .status("]; three lines `scope.spawn(move || {`, `x();`, `child_scope.spawn()` -> ["sample.rs:3: .spawn("]; "" -> []. You may add the other AC-01/AC-02 example rows (s.spawn(|| work()); s.spawn(move|| work()); scope.spawn(); child_scope.spawn( ; scope.spawn(|| run(Command::new("x"))); cmd.spawn(); child.wait_with_output() with .output( -> no hit).

3. harness_lock.rs contains ScriptEnv, so child_starts_go_through_common scans it: build EVERY literal containing `.spawn(`, `.output(` or `.status(` (samples, patterns, expected strings, and the pattern comparison in hits()) from pieces with concat(), e.g. ["child_scope", ".", "spawn()"].concat(). Do not write those substrings literally anywhere in the file.

Must not change: any other file (common/mod.rs, scripts_doctor.rs, Cargo.toml, Cargo.lock), the pattern list, the ScriptEnv file rule, the common/mod.rs checks, the failure message, or the three lock tests.

Verify (sandbox flags from .factory9/lessons.md: CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_CODEGEN_UNITS=16 CARGO_BUILD_JOBS=1, CARGO_TARGET_DIR under /tmp): `cargo test --locked -p cli --test harness_lock`, then the four gates; grep the full test output for FAILED. Run and report the uncommitted AC-04 checks: rename scope->child_scope at scripts_doctor.rs:862-864 (still passes); add `let _ = child_scope.spawn();` to a scanned file (child_starts_go_through_common fails naming file:line: .spawn( ); restore today's hits() (hits_skips_only_thread_scope_spawns fails). Revert those edits afterwards.

- Acceptance: AC-01, AC-02, AC-03, AC-04, AC-05
- Files: `crates/cli/tests/harness_lock.rs`
