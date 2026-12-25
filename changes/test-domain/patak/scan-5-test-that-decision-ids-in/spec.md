# Test that decision ids in .factory9/decisions are unique

## Summary

When two work items run in parallel, both can take the next free decision number. Their files have different names (`d-77-setup-….md` and `d-77-other-….md`), so git merges them with no conflict and the repository ends up with two decisions `D-77`. This happened in work item `project-knowledge-site`: its D-77..D-79 clashed with main's and had to be renumbered to D-80..D-82. The work item reviewer only noticed it by chance. Today no check catches it.

This work item adds a test to `crates/cli/tests/repo_files.rs`. It reads the `id` from the front matter of every `*.md` file in `.factory9/decisions/`, in both forms the folder uses (block form `id: D-01` and flow form `{id: D-70, …}`). It fails when two files share an id, when a file's id cannot be read, and when the real folder has no decision file. The test runs in the `cargo test --locked` gate, so a merge that brings in a duplicate fails the gate.

- Revision after QA sent the work back. The code stays as it is; three places of the spec were unclear and now say what was decided. (1) AC-01: the real-folder test **fails** when `.factory9/decisions/` has no `*.md` file (0 ids read), because a test that reads nothing proves nothing (A-08). The pure check still passes on no files (AC-02 table). Holdout S-12 expected a pass and must be rewritten. (2) AC-05 and Data: the number of an id is at most 4 294 967 295. A larger number fails with `is not D-<number>` (A-07). (3) Out of scope: the plan gate decided that this work item renames its own decision file from `d-80-the-work-item-builds-no-roadmap-row.md` to `d-83-…` (id D-83), because main's D-80 clashed with it. The "Must not change `.factory9/`" line now allows only this rename. S-01 (82 files) and S-26 (no `.factory9` diff) were written before that decision. WS-15 is added to the capability spec by the capabilities gate, not by the build (QA's last finding needs no change).
- Decisions needed: none. Open questions: none.
- Base: the branch already contains `origin/main` (`3d4e24f`, which includes `71cb2da`). With the rename, `.factory9/decisions/` has 83 files, D-01..D-83, all unique.
- Dependencies: none left open. The base dependency (A-06) is met: `origin/main` is merged into the branch. No dependency on other systems, data or people. The test uses `common::workspace_root` and `std` only.
- Impact: no product data, security or privacy impact. The test only reads repository files and writes nothing.
- Size: one small pull request: one test file, the renamed decision file, and WS-15 in the workspace capability.
- Risk: a later edit that leaves a decision file with no `id` now fails the gate (AC-05). This is intended: a file with no readable id could hide a duplicate.

## User stories

- **P1**: As a person who merges work items, I want the gate to fail when two decision files share an id, so that a clash from parallel work items is found at merge time and not by chance in a later review.
- **P2**: As an agent who writes a decision file, I want the failure to name the id and every file that has it, so that I know which file to renumber.

## Acceptance criteria

- **AC-01** (check: unit): Given the `.factory9/decisions/` folder of the branch, with one or more `*.md` files whose ids are all unique (83 files D-01..D-83 today), when `cargo test --locked -p cli --test repo_files` runs, then the test `decision_ids_are_unique` passes, and it has read an id from every `*.md` file in the folder (the number of ids it read equals the number of `*.md` files in the folder). When the folder has no `*.md` file, the test fails, because 0 ids were read. Proves WS-15.
- **AC-02** (check: unit): Given two or more decision files whose front matter `id` has the same number, in any mix of block and flow form, quoted or not, with or without a leading zero, when the check runs on them, then it fails with the line `duplicate decision id D-<n>: <file>, <file>`. `<n>` is the number with at least two digits. The files are repository-relative paths, sorted by name. Proves WS-15.
- **AC-03** (check: unit): Given more than one duplicated id in the folder, when the check runs, then one failure lists one `duplicate decision id` line for each duplicated id, sorted by number. It does not stop at the first one. Proves WS-15.
- **AC-04** (check: unit): Given a decision file, when the check reads its id, then it reads only the `id` key of the front matter (the block between the first line `---` and the next line `---`). An `id:` inside another key's value, such as a quoted title in flow form, does not count. Neither does a `D-<n>` in the body. Proves WS-15.
- **AC-05** (check: unit): Given a `*.md` file in `.factory9/decisions/` with no front matter, with no `id` key, or with an `id` that is not `D-` followed by one or more ASCII digits whose number is at most 4 294 967 295, when the check runs, then it fails and names that file: `no decision id in <file>` or `decision id "<value>" in <file> is not D-<number>`. Proves WS-15.

## Examples

The check is a pure function over (file path, file text) pairs, plus one test that feeds it the real folder. In the table, "block" is front matter of the form `---\nid: D-77\ntitle: "…"\n---`, and "flow" is `---\n{id: D-77, title: …}\n---`. Paths are shortened to file names. The failure lines use the full path `.factory9/decisions/<name>`.

### AC-01: the real folder

| Starting state | Action | Today | Expected result |
|---|---|---|---|
| branch as it is: 83 files, D-01..D-83 (D-80..D-82 from main, D-83 this work item's renamed decision) | `cargo test --locked -p cli --test repo_files` | no such test | `decision_ids_are_unique` passes; 83 ids read |
| the branch plus a copy of `d-77-setup-scripts-scripts-doctor-setup-run-c.md` saved as `d-77-other.md` (a manual mutation in a scratch copy) | same command | gate passes | the test fails with `duplicate decision id D-77: .factory9/decisions/d-77-other.md, .factory9/decisions/d-77-setup-scripts-scripts-doctor-setup-run-c.md` |
| the branch with every `*.md` removed from `.factory9/decisions/` (a manual mutation in a scratch copy) | same command | no such test | `decision_ids_are_unique` fails (0 ids read) |
| the branch plus `notes.txt` in the folder | same command | no such test | passes; 83 ids read (`notes.txt` is not counted) |

### AC-02: duplicates

| Files | Expected result |
|---|---|
| `d-77-a.md` block `id: D-77`; `d-77-b.md` block `id: D-77` | `duplicate decision id D-77: …/d-77-a.md, …/d-77-b.md` |
| `d-70-a.md` flow `{id: D-70, …}`; `d-70-b.md` flow `{id: D-70, …}` | `duplicate decision id D-70: …/d-70-a.md, …/d-70-b.md` |
| `d-78-x.md` block `id: D-78`; `d-78-y.md` flow `{id: D-78, title: Doctor and setup, …}` | `duplicate decision id D-78: …/d-78-x.md, …/d-78-y.md` |
| `d-01-a.md` block `id: "D-01"`; `d-01-b.md` flow `{id: 'D-01', …}` | `duplicate decision id D-01: …/d-01-a.md, …/d-01-b.md` |
| `d-07-a.md` block `id: D-07`; `d-7-b.md` block `id: D-7` | `duplicate decision id D-07: …/d-07-a.md, …/d-7-b.md` |
| `d-80-z.md` block `id: D-77` (a half-renumbered file); `d-77-a.md` block `id: D-77` | `duplicate decision id D-77: …/d-77-a.md, …/d-80-z.md` (the id counts, not the file name) |
| `d-77-a.md` `id: D-77`; `d-78-a.md` `id: D-78` | passes |
| `d-77-a.md` `id: D-77`; `d-77-b.md` `id: D-770` | passes (77 ≠ 770) |
| no files (the pure check) | passes, 0 ids read. The real-folder test of AC-01 still fails on an empty folder |

### AC-03: several duplicates

| Files | Expected result |
|---|---|
| `D-79` in `d-79-a.md`, `d-79-b.md`; `D-77` in `d-77-a.md`, `d-77-b.md`, `d-77-c.md` | one failure with two lines, in this order: `duplicate decision id D-77: …/d-77-a.md, …/d-77-b.md, …/d-77-c.md` and `duplicate decision id D-79: …/d-79-a.md, …/d-79-b.md` |

### AC-04: where the id is read

| File text | Id read |
|---|---|
| `---\n{title: 'Rename, id: D-05 later', id: D-71, status: decided}\n---` | D-71 |
| `---\n{id: D-72, title: The gate run inside a container built from it, decision: 'It''s fine'}\n---` | D-72 |
| `---\nid: D-03\ndecision: "See id: D-02"\n---\n\n# D-03 …` | D-03 |
| `---\ntitle: "x"\nid: D-04\n---` (id not on the first line) | D-04 |
| `---\ntitle: "x"\n---\n\nid: D-09` (id only in the body) | none: AC-05 failure `no decision id in …` |

### AC-05: unreadable ids

| File | Expected result |
|---|---|
| `d-90-a.md`: `# D-90 Title` with no front matter | `no decision id in .factory9/decisions/d-90-a.md` |
| `d-91-a.md`: `---\nid: D-91\n` with no closing `---` | `no decision id in .factory9/decisions/d-91-a.md` |
| `d-92-a.md`: `---\ntitle: "x"\n---` | `no decision id in .factory9/decisions/d-92-a.md` |
| `d-93-a.md`: `---\nid: D-9a\n---` | `decision id "D-9a" in .factory9/decisions/d-93-a.md is not D-<number>` |
| `d-94-a.md`: `---\nid: ""\n---` | `decision id "" in .factory9/decisions/d-94-a.md is not D-<number>` |
| `d-97-a.md`: `---\nid: D-4294967295\n---` (the largest number) | read as 4294967295; no failure unless another file has the same number |
| `d-98-a.md`: `---\nid: D-4294967296\n---` (one above the limit) | `decision id "D-4294967296" in .factory9/decisions/d-98-a.md is not D-<number>` |
| `d-99-a.md`: `---\nid: D-99999999999\n---` | `decision id "D-99999999999" in .factory9/decisions/d-99-a.md is not D-<number>` |
| `notes.txt` in the folder (not `*.md`) | ignored |
| one unreadable file and one duplicate in the same run | one failure that lists both lines |

## Data

| Entity | Field | Type | Required | Limits or enum | Unique | States and transitions |
|---|---|---|---|---|---|---|
| Decision (`.factory9/decisions/*.md`) | id | string in front matter | yes | `D-` followed by 1 or more ASCII digits; the number is 0 to 4 294 967 295; compared by number | yes, across all files of `.factory9/decisions/` | - |

## Edge-case scan

- `identity`: covered by AC-02, AC-03, AC-05 and the Data table. The id is compared by number, with an upper limit (A-07).
- `concurrency`: covered by AC-02. Two parallel work items take the same number and git merges them with no conflict. The test fails on the merged tree.
- `observability`: covered by AC-01, AC-02, AC-03 and AC-05. Every failure line names the id and the files. An empty folder fails the real-folder test.
- `data-volume`: covered by AC-01 (every file, whatever their number, and at least one) and assumed (A-04). Today the folder has 83 small files.
- `terminology`: covered. The spec uses "decision", "front matter", "block form" and "flow form", as the decisions and the `site` front-matter reader do.
- `lifecycle`, `outside-calls`, `ui-states`, `accessibility`, `rate-limits`, `compliance`: n/a (see edge-cases.json).

## AC coverage

Roadmap row: none. This is a repository check proposed by the curator from a lesson of work item `project-knowledge-site`. No system spec criterion belongs to it (see Deviations).

## Deviations

- The work item builds no roadmap row. The system spec says every work item builds one of the 30 product rows. This is a check on the factory's own decision files, not product behaviour. D-80 (`d-80-work-item-outside-the-roadmap.md`, from main) made the same call for the project-site generator. The spec gate recorded this deviation as D-83 (`d-83-the-work-item-builds-no-roadmap-row.md`).

## Capability changes

### workspace

The highest id in `capabilities/workspace/spec.md` is WS-14. The capabilities gate adds WS-15 to that file after QA, as in earlier work items.

**Added**:
- **WS-15**: Every `*.md` file in `.factory9/decisions/` has an `id` in its front matter, in block form (`id: D-01`) or flow form (`{id: D-70, …}`), written as `D-` and a number. No two files have the same number. A test in `cargo test --locked` (`crates/cli/tests/repo_files.rs`) fails on a duplicate id, naming the id and every file that has it, and on a file whose id cannot be read.

**Modified**: none

**Removed**: none

## Human checkpoints

- Before the merge, the capabilities gate person checks that WS-15 is added to `capabilities/workspace/spec.md` as written above.

## Out of scope

- Telling agents to list `origin/main`'s decisions before they pick a number. That is an agent rule (a lesson), not code.
- Renumbering or editing any existing decision file other than this work item's own, which the plan gate decided (see the Must not line below). All other ids are already unique.
- Bringing `origin/main` into the branch: the runner owns git (A-06). It is done.
- Checking that the file-name number matches the id, and checking ids in other folders (roadmap rows, ADRs, capability requirement ids).
- A rule in the `site` generator.
- Must not add a dependency to any `Cargo.toml` or change `Cargo.lock`.
- Must not change the `site` crate or `crates/cli/tests/common/mod.rs`.
- Must not change any file in `.factory9/`, except one change the plan gate decided: rename this work item's decision file `.factory9/decisions/d-80-the-work-item-builds-no-roadmap-row.md` to `.factory9/decisions/d-83-the-work-item-builds-no-roadmap-row.md`, with `id: D-80` changed to `id: D-83` and nothing else changed. Against `origin/main`, the only `.factory9` change is that one added file.
- Must not write any file in the repository from the test.
- Must not delete or weaken an existing test in `repo_files.rs`.

## Sources

- Work item text and its evidence (the D-77..D-79 clash in work item `project-knowledge-site`).
- `.factory9/decisions/` on the branch (`16fe148`, which contains `origin/main` `3d4e24f`): 83 files, D-01..D-83, block form (for example `d-01-owner.md`) and flow form (for example `d-70-…md`, `d-83-the-work-item-builds-no-roadmap-row.md`).
- The QA report of this work item (`/factory-work-item/qa.json`): the S-12 failure on an empty folder, the overflow of `D-99999999999`, the rename finding and the WS-15 finding.
- The plan of this work item (`/factory-work-item/plan.md`): the plan gate's decision to rename the decision file to D-83.
- `crates/cli/tests/repo_files.rs` (`decision_id`, `check_decision_ids`, `decision_ids_are_unique`) and `crates/cli/tests/common/mod.rs` (`workspace_root`).
- `crates/site/src/frontmatter.rs`: how the site reads both front matter forms (quotes, `''` inside single quotes, a quote opens only at the start of a token).
- `crates/cli/tests/layering.rs`: `cli` may not use `site`. `capabilities/workspace/spec.md` (WS-01..WS-14).
- `architecture.md` (the "Tests" row of the Patterns table), `/workspace/AGENTS.md`, `.factory9/lessons.md`.

## Assumptions

- **A-01**: The check is a test in `crates/cli/tests/repo_files.rs`, not a rule in the `site` generator. Why: the work item offers both, and the test runs in the `cargo test --locked` gate on every merge. The site is a developer tool that people run by hand.
- **A-02**: The test has its own small front-matter reader for the `id` key (std only). It does not reuse `site`'s reader. Why: the layering rules do not let `cli` use `site`, and `site::frontmatter` is `pub(crate)`. The reader follows the same quoting rules as `site/src/frontmatter.rs`.
- **A-03**: Ids are compared by number (`D-7` equals `D-07`), and a failure prints the number with at least two digits. Why: all ids today have two digits, and a reader would treat `D-7` and `D-07` as the same decision.
- **A-04**: Only `*.md` files directly in `.factory9/decisions/` are read, all in one pass, with no limit on their number. Why: every decision file today is a `*.md` file in that folder, and 83 small files read in well under a second.
- **A-05**: A file whose id cannot be read fails the check (AC-05). Why: a file with no readable id could hide a duplicate, and every file today has an id.
- **A-06**: The work item is built on the branch as it is, with no update of the base first. Before its pull request lands, the runner brings `origin/main` (`71cb2da` or later) into the branch, and the test must pass on that tree too. Why: the runner owns git and brings `main` into every work item branch before the merge, and AC-01 does not depend on the file count. This has happened: the branch contains `origin/main` `3d4e24f`.
- **A-07**: The number of a decision id is at most 4 294 967 295 (the largest 32-bit unsigned number). A larger number fails with `decision id "<value>" in <file> is not D-<number>`. Why: real ids have two digits and grow by one per decision, so a 10-digit id is a typing error; the code built for this work item already behaves so, and the QA report names it.
- **A-08**: The real-folder test fails when `.factory9/decisions/` has no `*.md` file. Why: the folder has held decisions since the project began, so an empty folder means the folder moved or the path is wrong, and a test that reads 0 ids would pass without checking anything. The pure check passes on no files, so its own tests stay simple.
