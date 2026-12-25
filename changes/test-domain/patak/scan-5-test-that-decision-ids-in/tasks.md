# Tasks: scan-5-test-that-decision-ids-in

## Wave 1

### T1: Renumber this work item's decision file from D-80 to D-83

origin/main already has D-80..D-82 (d-80-work-item-outside-the-roadmap.md, d-81-twelfth-workspace-crate-site.md, d-82-logging-and-file-access-of-the-site-bina.md), so this branch's D-80 would clash after main is merged in. Delete .factory9/decisions/d-80-the-work-item-builds-no-roadmap-row.md and create .factory9/decisions/d-83-the-work-item-builds-no-roadmap-row.md with exactly the same bytes except `id: D-80` -> `id: D-83` in the flow front matter on line 2. Keep the body sentence 'D-80 made the same call for the project-site generator' as it is: it refers to main's d-80-work-item-outside-the-roadmap.md. Change no other file in .factory9/ (allowed by the plan-gate decision of vedran.bukarica: only this rename). Check with `grep -rn 'D-80\|d-80-the-work' --exclude-dir=target .` that no other repository file refers to this file's old id or name, and run the four gate commands.

- Acceptance: AC-01
- Files: `.factory9/decisions/d-80-the-work-item-builds-no-roadmap-row.md`, `.factory9/decisions/d-83-the-work-item-builds-no-roadmap-row.md`

## Wave 2

### T2: Add the decision id uniqueness test to repo_files.rs

In crates/cli/tests/repo_files.rs only (std and the existing common::workspace_root; no new dependency; do not change common/mod.rs, the site crate or any file in .factory9/; do not change or remove existing tests; write no file in the repository). Private functions: (1) decision_id(text) -> Result<u32, error>: front matter is the block between a first line `---` and the next line `---` (none when either is missing); read only its `id` key, as a block line `id: <value>` or as a top-level key of a flow mapping `{...}` split on top-level commas, with site's quote rules (a quote opens only at the start of a token; `''` inside single quotes; double quotes), so an `id:` inside another key's quoted value or a D-<n> in the body does not count. Unquote the value; Decision.id must be `D-` followed by 1+ ASCII digits, compared by number (D-7 == D-07; D-77 != D-770), unique across all files of .factory9/decisions/. (2) check_decision_ids(&[(path, text)]) -> Result<usize, String>: one pass, returns the number of ids read or one failure listing every line: `no decision id in <file>`, `decision id "<value>" in <file> is not D-<number>`, `duplicate decision id D-<n>` with n printed with at least two digits, then `: ` and the files sorted by name joined by `, `; duplicate lines sorted by number; never stop at the first problem. (3) a filter keeping names ending in `.md` and a lister of .factory9/decisions/ under workspace_root() (regular files, sorted, paths `.factory9/decisions/<name>`). Tests, with exact failure text: `decision_ids_are_unique` (AC-01: real folder passes; ids read == number of *.md files), `decision_ids_duplicate_examples` (every row of the AC-02 table), `decision_ids_several_duplicates_one_failure` (AC-03), `decision_id_read_only_from_front_matter` (every row of the AC-04 table), `decision_ids_unreadable_examples` (every row of the AC-05 table, including one unreadable plus one duplicate in one failure) and `decision_files_only_md` (AC-05: notes.txt ignored, on a list of names). Update the //! header line to mention the decision-id check. Run `cargo test --locked -p cli --test repo_files`, then all four gate commands.

- Acceptance: AC-01, AC-02, AC-03, AC-04, AC-05
- Files: `crates/cli/tests/repo_files.rs`
- After: T1

## Wave 3

### T3: Pin the id number limit and the empty-folder failure in the decision id tests

The spec revision after QA keeps the code of T2 and makes two rules explicit; this task adds the example tests that pin them, in crates/cli/tests/repo_files.rs only (std only; do not change decision_id, check_decision_ids or common/mod.rs; do not remove or weaken an existing test; write no file in the repository). (1) AC-05 / Data: Decision.id is `D-` followed by 1+ ASCII digits, number 0 to 4 294 967 295 (u32, A-07). In `decision_ids_unreadable_examples` add the three new rows of the AC-05 table, with the exact text: `d-97-a.md` `---\nid: D-4294967295\n---` -> check_decision_ids returns Ok(1) (and decision_id returns Ok(4294967295)); `d-98-a.md` `---\nid: D-4294967296\n---` -> Err(`decision id "D-4294967296" in .factory9/decisions/d-98-a.md is not D-<number>`); `d-99-a.md` `---\nid: D-99999999999\n---` -> Err(`decision id "D-99999999999" in .factory9/decisions/d-99-a.md is not D-<number>`). (2) AC-01 (A-08): `decision_ids_are_unique` already fails on 0 ids (`assert!(read > 0)`); give that assert a message that names the folder and says 0 ids were read (for example `no *.md file in .factory9/decisions/: 0 ids read`), so the failure explains itself; keep `assert_eq!(read, paths.len())`. The AC-02 row 'no files (the pure check) -> passes, 0 ids read' stays as it is (it is pinned by `assert_eq!(check_decision_ids(&[]), Ok(0))` in decision_ids_duplicate_examples; keep it). Run `cargo test --locked -p cli --test repo_files`, then the four gate commands (use the sandbox build settings from .factory9/lessons.md).

- Acceptance: AC-01, AC-05
- Files: `crates/cli/tests/repo_files.rs`
- After: T2
