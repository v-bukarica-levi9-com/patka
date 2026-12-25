# Spec: Review the remaining roadmap work items against the project rules

## Summary

The roadmap rows 002 to 030 (`.factory9/roadmap/*.md`) were written before `AGENTS.md` and `.factory9/lessons.md` had rules. Today a row that breaks those rules is only found while it runs. Examples: more than about 12 criteria, no "Must not" lines, a tool the sandbox does not have, or an open decision. This work item adds one English document, `docs/work-item-review.md`, that reviews each of the 29 rows and gives each a verdict. It also adds one Rust integration test, `crates/cli/tests/work_item_review.rs`. The test fails when a row has no section or two sections, when a section's structure, its size count or its environment items are wrong, or when the summary table and the sections disagree. The project owner reads the document and then changes, splits or cancels work items in factory9. That step is out of scope.

- **Revision after the spec score**: (1) The size count (AC-04) and the environment list (AC-07) are now checked by the test, not by hand. (2) The verdict order is now fixed. `blocked` wins over `change before running`. A blocked row that does not fit, or that conflicts with a rule, still gets its replacement text: the fenced blocks follow its `**Needs**:` line (AC-03, AC-04, AC-08). (3) AC-12 stays a manual diff check, with one command and an exact expected output.
- **Decisions needed**: none open. The counting rule, the verdict rules and the section layout are fixed below (AC-03 to AC-08) and in assumptions A-01 to A-07.
- **Risks**: some verdicts need judgement (does a row conflict with a rule?). The test checks the structure, the counts, the environment items and how a blocked dependency carries over to later rows. The manual review of AC-08 and AC-11 checks the rest.
- **Dependencies**: no other work item, system or service. The document reads files that are already on `main`: the 29 roadmap rows, the system spec, the decisions, `AGENTS.md`, `.factory9/lessons.md`, `.devcontainer/Dockerfile` and the code. After merge, a person (the owner) acts on the document.
- **Impact on data, security and privacy**: none. No stored data, no input from outside, no secret. The document names decisions by id and people by role, never by name (A-06).
- **Size**: one pull request with one document and one test file, and 12 acceptance criteria.
- **Roadmap**: this work item builds no roadmap row and changes none.

## User stories

- **P1**: As the project owner, I want one document that says for every roadmap row from 002 to 030 whether it can run as it is, so that I fix the rows before they run, not after a failed build.
- **P1**: As the project owner, I want the exact replacement text for each row that must change, and the exact decision or resource for each blocked row, so that I can act without doing the review again.
- **P2**: As a maintainer, I want a test that fails when the document misses or repeats a row, or when its counts or its table are wrong, so that the document stays complete and correct.

## Acceptance criteria

All ACs use this document layout:
- A title line.
- `## Summary`, with the summary table.
- `## Environment today`.
- One `## <id> <feature>` section per row, in id order. `<id>` and `<feature>` are the `id` and `feature` values in the row's front matter, for example `## 002 graph-schema-and-semantics`.

Each row section has six labelled parts. Each part starts on its own line, in this order: `**Size**:`, `**Must not**:`, `**Depends on**:`, `**Environment needs**:`, `**Already on main**:`, `**Verdict**:`.

- **AC-01** (check: unit): Given the roadmap rows in `.factory9/roadmap/*.md` whose front matter `id` is from `002` to `030`, when the test `work_item_review` runs, then it passes only if `docs/work-item-review.md` has exactly one `## <id> <feature>` heading for each of these rows, with the row's own `feature`. If a row is missing, the test fails with a message that names the id, for example `row 017 has no section in docs/work-item-review.md`. If a row has two sections, the test fails with a message that names the id and says `twice`.
- **AC-02** (check: unit): Given a text with no section for one row (for example, the document with the `## 017 wasm32-target` section removed), when the test's check function runs on that text, then it returns a failure that names `017`. The test proves this with in-memory texts and never edits the document. A text with a `## 001 ...` or `## 031 ...` section also fails: only rows 002 to 030 have sections.
- **AC-03** (check: unit): Given a row section, when the test reads it, then each of the six labelled parts is there exactly once, in the order of the layout. `**Verdict**:` is the last part. Its value is exactly one of `ready`, `change before running` or `blocked`. The verdict line is followed by:
  - `ready`: nothing.
  - `change before running`: one or more fenced blocks with the replacement text.
  - `blocked`: one `**Needs**:` line that names what a person has to decide or provide. Then come zero or more fenced blocks with replacement text. There is at least one block when the row does not fit (AC-04) or its `**Already on main**:` part names a conflict (AC-08 rule 2).
  Nothing else comes before the next section.
- **AC-04** (check: unit): Given a row, when the test reads its `**Size**:` part, then the part starts with the count and then `fits` or `does not fit`, for example `**Size**: 21, does not fit.`. The count must equal the count the test computes from `.factory9/system-spec.md`. For each id in the row's `acs` front matter, the test finds the line that starts with `- **<id>**` in sections 1.5 and 1.6. It adds the number of lines directly under that criterion that start with exactly two spaces and `- `, before the next `- **AC-` line or the next heading. A criterion with no such lines adds 1. The row fits when the count is 12 or less (A-01). When the row does not fit:
  - the verdict is not `ready`;
  - the section has at least two fenced blocks after the verdict (one per part of the split);
  - the `**Size**:` part names, for each part, its criteria (or the list items of a criterion) and its `depends_on`.
  Whether the verdict is `blocked` or `change before running` follows AC-08.
- **AC-05** (check: unit): Given a row section, when the test reads the `**Must not**:` part, then it has at least one list line that starts with `- Must not `. The manual part (in AC-11) checks two things. Every exclusion in the row's `scope` (the phrases that start with "No", "Not" or "comes in row") has a `Must not` line. The lines name files, folders, dependencies or behaviour, as `AGENTS.md` asks ("Specifications and QA evidence").
- **AC-06** (check: unit): Given a row whose front matter has `depends_on`, when the test reads the `**Depends on**:` part, then every id in that list appears there as a row id (for example, `009` lists `003`, `006` and `010`). The manual part (in AC-11) checks that the part also names:
  - every decision with `status: open` in `.factory9/decisions/` that the row's front matter, its body or its system spec heading names;
  - every person or machine the row needs.
  It also checks that the part marks `001` as merged on `main` and the other rows as not merged.
- **AC-07** (check: unit): Given the `## Environment today` section, when the test reads it, then it has exactly one list line for each of these eight items. Each line has the form `- <item>: yes|no. Source: <source>`. The items:
  - `Node.js and pnpm`
  - `LLVM and clang`
  - `wasm runtime`
  - `memory for a default build`
  - `network beyond github.com and index.crates.io`
  - `display for a desktop or browser test`
  - `macOS ARM64 machine`
  - `Windows x86_64 machine with MSVC Build Tools and Windows SDK`

  Each row's `**Environment needs**:` value is either exactly `none beyond the Dev Container gates`, or a list of item names separated by `; `. Each name in the list is one of the eight, and that item's line says `no`. The manual part (in AC-11) checks the facts. Each `yes` or `no` matches its source: an `AGENTS.md` line, a lesson id such as `CL-02`, a `.devcontainer/Dockerfile` line, or a command and its output. Each row names every missing item its build or tests need.
- **AC-08** (check: manual): Given a row, when the reviewer checks its verdict, then the verdict follows these rules, in this order. The first rule that holds decides:
  1. `blocked` when the row needs something a person has to decide or provide. That is: an open decision, a machine, a credential or account, a tool missing from the build environment (an AC-07 item that says `no`), a value the sandbox cannot look up (lesson CL-03), or a dependency row whose verdict is `blocked` (A-03). The `**Needs**:` line names each item, for example `D-21 decided (LLM provider and account)`. If rule 2 would also hold, the replacement text follows as AC-03 says.
  2. `change before running` when the row does not fit (AC-04), or when its intent, scope or tests conflict with `AGENTS.md`, a lesson, the system spec or the code on `main`. The `**Already on main**:` part names the conflict with a file path. The fenced blocks hold the full new text of the row's `intent`, `scope` and test lines, ready to paste.
  3. `ready` otherwise.
  The test of AC-09 checks the carried-over part of rule 1. The manual check: the reviewer goes through every verdict against these rules and records each disagreement as a finding with the row id.
- **AC-09** (check: unit): Given the summary table under `## Summary`, with the columns `Order`, `Row`, `Feature` and `Verdict`, when the test reads it, then all of these hold:
  - the table has exactly one line for each row from 002 to 030;
  - each line's verdict is the verdict in that row's section;
  - the `Order` values are the whole numbers 1 to 29, each used once;
  - for every row, each of its `depends_on` ids from 002 to 030 has a lower `Order` than the row itself;
  - a row with a `depends_on` id whose verdict is `blocked` is itself `blocked`, and its `**Needs**:` line names that id.
- **AC-10** (check: unit): Given the repository after the change, when the gates of `AGENTS.md` run (`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `cargo deny check`), then all of them pass. `cargo test --locked -p cli --test work_item_review` runs the new test. The test file uses `common::workspace_root()` from `crates/cli/tests/common/mod.rs` and has no `CARGO_MANIFEST_DIR` of its own (lesson CL-04).
- **AC-11** (check: manual): Given the merged document, when the work item reviewer reads it, then the document:
  - is written in English;
  - holds in the `Must not`, `Depends on` and `Environment` parts what the manual parts of AC-05, AC-06 and AC-07 ask;
  - names no person, only roles and decision ids.
  Manual check: the reviewer goes through every section and records each disagreement as a finding with the row id.
- **AC-12** (check: manual): Given the branch, when the reviewer runs `git diff --name-only $(git merge-base origin/main HEAD) HEAD`, then the output is exactly two lines: `crates/cli/tests/work_item_review.rs` and `docs/work-item-review.md`. So no other file has changed: nothing under `.factory9/`, not `AGENTS.md`, not a `Cargo.toml`, not `Cargo.lock`, and nothing under `crates/*/src/`. Manual check: the reviewer pastes the command and its output into the QA evidence.

## Examples

### AC-01, AC-02: one section per row

| Document text (start state) | Action | Expected result |
|---|---|---|
| Sections `## 002 graph-schema-and-semantics` to `## 030 release-packaging-and-signing`, one each | run `cargo test --locked -p cli --test work_item_review` | pass |
| The `## 017 wasm32-target` section is missing | check function on the text | failure that names `017` |
| `## 011 verify-checks` appears twice | check function on the text | failure that names `011` and says `twice` |
| `## 005 static-rendering` (wrong feature name) | check function on the text | failure that names `005` |
| An extra `## 001 workspace-foundation` section | check function on the text | failure that names `001` |
| The document file does not exist | run the test | failure that names `docs/work-item-review.md` |
| A new roadmap file `031-....md` exists | run the test | not required; a `031` row needs no section and has none |

Today: the document and the test do not exist.

### AC-03: section layout and verdict

| Section text | Expected result |
|---|---|
| Six parts in order, then `**Verdict**: ready` and nothing more | pass |
| `**Verdict**: ready`, then a fenced block | failure that names the row |
| `**Verdict**: change before running`, then a fenced block | pass |
| `**Verdict**: change before running` and no fenced block | failure that names the row |
| `**Verdict**: blocked`, then `**Needs**: D-21 decided (LLM provider and account)`, size `fits`, no conflict, no block | pass |
| `**Verdict**: blocked`, `**Needs**: ...`, size `does not fit`, then two fenced blocks | pass |
| `**Verdict**: blocked`, `**Needs**: ...`, size `does not fit`, no fenced block | failure that names the row |
| `**Verdict**: blocked` and no `**Needs**:` line | failure that names the row |
| `**Verdict**: Ready` or `**Verdict**: ready with changes` | failure: the value is not one of the three |
| `**Environment needs**:` placed after `**Verdict**:` | failure: wrong order |

### AC-04: the count

| Row | Criteria and list items (two-space `- ` lines) | Count | Expected `**Size**:` start | Expected verdict |
|---|---|---|---|---|
| 002 | AC-04 (4), AC-05 (none, so 1), AC-06 (2), AC-07 (none, so 1) | 8 | `8, fits` | by AC-08 |
| 011 | AC-32 (5), AC-33 (3), AC-34 (4), AC-35 (3), AC-36 (1), AC-37 (1), AC-86 (4) | 21 | `21, does not fit` | not `ready`; at least two fenced blocks after the verdict |
| 002 with `**Size**: 9, fits` | - | 8 computed | - | failure that names `002`, `9` and `8` |
| 011 with `**Size**: 21, fits` | - | 21 | - | failure that names `011`: 21 is more than 12 |
| a row that counts exactly 12 | - | 12 | `12, fits` | by AC-08 |
| a row that counts 13 | - | 13 | `13, does not fit` | not `ready` |

The AC-35 "Aggregation:" line is indented but is not a `- ` line, so it does not count.

### AC-06: depends on

| Row | `depends_on` | The `**Depends on**:` part must name |
|---|---|---|
| 009 | `003`, `006`, `010` | `003`, `006`, `010` (not merged) |
| 002 | `001` | `001` (merged on `main`) |
| 015 | `014` | `014`, and `D-21` (open) |
| 030 | `029` | `029`, and `D-48` and `D-69` (open) |
| 018 | `016` | `016`, `D-47` and `D-48` (open), the macOS ARM64 machine |

### AC-07: environment

| Text | Expected result |
|---|---|
| Eight lines, each `- <item>: yes|no. Source: ...` | pass |
| The `wasm runtime` line is missing | failure that names `wasm runtime` |
| `- Node.js and pnpm: no.` with no `Source:` | failure that names `Node.js and pnpm` |
| Row 021: `**Environment needs**: Node.js and pnpm` and the item says `no` | pass |
| Row 021: `**Environment needs**: Node.js and pnpm` and the item says `yes` | failure that names `021` |
| Row 003: `**Environment needs**: none beyond the Dev Container gates` | pass |
| Row 017: `**Environment needs**: wasmtime` (not one of the eight names) | failure that names `017` |

Expected facts for the manual part: `Node.js and pnpm: no`, because `AGENTS.md` says "The build environment has no Node.js or pnpm". `network beyond github.com and index.crates.io: no` (lesson CL-03). `memory for a default build: no` (lesson CL-02).

### AC-08, AC-09: verdict and order

These follow from the rules and the files on `main`. Each has one right answer.

| Row | Fact on `main` | Expected verdict |
|---|---|---|
| 015 | D-21 has `status: open` | `blocked`, `**Needs**:` names D-21 |
| 018 | needs the macOS ARM64 machine; D-47 and D-48 are open | `blocked` |
| 019 | needs the Windows x86_64 machine with the MSVC Build Tools and Windows SDK; D-47 and D-48 are open | `blocked` |
| 021 | its gates are pnpm, Vite and Vitest; `AGENTS.md` says "The build environment has no Node.js or pnpm" | `blocked`; `**Needs**:` names a build environment with Node.js and pnpm (the versions are in `.devcontainer/Dockerfile`: `NODE_VERSION=26.15.1`, `PNPM_VERSION=12.30.1`) |
| 022 to 028 | each depends on 021, directly or through other rows | `blocked`; `**Needs**:` names the blocked dependency id and the row's own needs |
| 029 | depends on 018 and 019; D-47 and D-48 are open | `blocked` |
| 030 | D-48 and D-69 are open | `blocked` |
| a row that does not fit and also needs an open decision | - | `blocked`, `**Needs**:` names the decision, then the split's fenced blocks |
| a row that does not fit and needs nothing a person must provide | - | `change before running`, with the split's fenced blocks |
| a row that fits, conflicts with nothing and needs nothing missing | - | `ready` |

| Table state | Expected result |
|---|---|
| 29 lines, verdicts equal to the sections, orders 1 to 29, every dependency earlier, blocked carried over | pass |
| Row 009 has order 5 and row 010 has order 7 (009 depends on 010) | failure that names `009` and `010` |
| Row 015 says `ready` in the table and `blocked` in its section | failure that names `015` |
| Two lines with order 4 | failure that names order `4` |
| Row 023 is missing from the table | failure that names `023` |
| Row 021 is `blocked` and row 022 (depends on 021) is `ready` | failure that names `022` and `021` |
| Row 022 is `blocked` and its `**Needs**:` line does not name `021` | failure that names `022` and `021` |

### AC-10, AC-12: gates and untouched files

| Start state | Action | Expected result |
|---|---|---|
| Branch with the two new files | the four gates of `AGENTS.md` | all exit 0 |
| Same branch | `git diff --name-only <merge-base> HEAD` | exactly `crates/cli/tests/work_item_review.rs` and `docs/work-item-review.md` |
| A branch that also edits `.factory9/roadmap/011-verify-checks.md` | same command | the extra path is listed, so AC-12 fails |

## Edge-case scan

- `observability`: covered by AC-01, AC-02, AC-03, AC-04, AC-07 and AC-09. Every failure message names the row id, the item, the order number or the file.
- `compliance`: covered by AC-11 and A-06. The document names roles and decision ids, not the people in the decisions' `decided_by` field.
- `terminology`: covered. The spec uses "roadmap row", "work item", "decision" (D-xx), "lesson" (CL-xx), "gate" and "Dev Container", the words the roadmap, `AGENTS.md` and the earlier specs use. The verdicts (AC-03) and the environment items (AC-07) are fixed strings.
- `data-volume`: n/a. The document has 29 sections, and the test reads about 30 small files.
- `lifecycle`, `identity`, `concurrency`, `outside-calls`, `ui-states`, `accessibility`, `rate-limits`: n/a (see edge-cases.json).

## AC coverage

Roadmap row: none. This work item builds no system spec criterion.

## Human checkpoints

- Before merge, the work item reviewer does the manual checks of AC-08, AC-11 and AC-12.
- After merge, the project owner reads the document and changes, splits or cancels the work items in factory9. The owner also provides what the blocked rows need: the decisions D-21, D-47, D-48 and D-69, the machines, and a build environment with Node.js. This work item does not wait for that.

## Out of scope

- Must not change any file under `.factory9/` (roadmap, system spec, decisions, lessons, intake review).
- Must not change `AGENTS.md`.
- Must not change production code: no file under `crates/*/src/`, `schemas/`, `scripts/` or `.devcontainer/`.
- Must not change `Cargo.toml`, a crate `Cargo.toml` or `Cargo.lock`, and must not add a dependency.
- Must not change an existing test or `crates/cli/tests/common/mod.rs`. The new test only reads files and starts no process.
- Must not implement any roadmap row, not even a part that looks small.
- Must not change, split or cancel work items in factory9. A person does that after reading the document.
- Must not name a person in the document. Use roles and decision ids.
- Must not touch the system spec's criteria: the document proposes changes to work item text only.

## Sources

- `/workspace/.factory9/roadmap/001-…030-*.md`: the rows, their `depends_on`, `acs`, `scope` and tests.
- `/workspace/.factory9/system-spec.md` sections 1.5 and 1.6: the criteria per row, with their two-space list items. For example, 002 has AC-04 to AC-07 (count 8), and 011 has AC-32 to AC-37 and AC-86 (count 21).
- `/workspace/.factory9/decisions/*.md`: the open decisions D-03, D-16, D-21, D-47, D-48 and D-69 (`status: open`).
- `/workspace/AGENTS.md`: the checks, the "about 12 acceptance criteria" rule, the "Must not ..." rule, and "no Node.js or pnpm".
- `/workspace/.factory9/lessons.md`: CL-02 (memory), CL-03 (network), CL-04 (test helpers), CL-08 (running one test file).
- `/workspace/.devcontainer/Dockerfile`: `NODE_VERSION` and `PNPM_VERSION`.
- `/workspace/crates/cli/tests/common/mod.rs` and `crates/cli/tests/diagnostics_doc.rs`: the existing pattern for a test that reads a document under `docs/`.
- `/workspace/changes/test-domain/patak/001-workspace-foundation/spec.md`: 18 work-item criteria from 3 system spec criteria (see A-01).
- `/factory-work-item/spec-readiness.json`: the findings of the spec score this revision fixes.

## Assumptions

- **A-01**: The count of AC-04 is the number of two-space `- ` list items directly under the row's system spec criteria (1 for a criterion with none), and a row fits at 12 or fewer. Why: this rule gives one number that a test can compute, and `AGENTS.md` says "about 12". Row 001 grew from 3 system criteria (9 by this rule) to 18 work-item criteria. So the `**Size**:` part also names the criteria that hold three or more separate results.
- **A-02**: Section headings are `## <id> <feature>` with the front matter values, and the summary table has the columns `Order | Row | Feature | Verdict`. Why: the test can check a fixed shape, and the shape uses the roadmap's own names.
- **A-03**: A row whose dependency row is `blocked` is also `blocked`, and its `**Needs**:` line names that row. Why: the row cannot run before its dependency merges. The proposed order then puts the row after that dependency (AC-09).
- **A-04**: The test takes the expected rows from the front matter `id` of the files in `.factory9/roadmap/` (from 002 to 030), not from a fixed list. When the folder has no such row, the test fails. Why: the test then follows the roadmap. A row added later with an id above 030 needs no section.
- **A-05**: The test parses the front matter, the system spec and the Markdown with plain string code from the standard library. Why: the out-of-scope rules forbid new dependencies, and the existing doc test (`diagnostics_doc.rs`) reads documents the same way.
- **A-06**: The document names decisions by id and people by role ("the client", "the owner"), never by name, even though decision files have a `decided_by` name. Why: shared rule 7 (no personal data in documents).
- **A-07**: "Environment" means the factory's implementer sandbox and build environment, as `AGENTS.md`, the lessons and the commands run there describe them. It does not mean the Dev Container image. The document names the Dev Container separately where it differs (for example, the Dev Container installs Node.js and the sandbox has none). Why: the work item asks what "the environment does not have today" and names Node.js and network access, and these differ between the two.
- **A-08**: When a row is both blocked and needs a change, its verdict is `blocked`, and its replacement text follows the `**Needs**:` line. Why: the row cannot run until a person acts, so `blocked` is what the owner must see first. The replacement text is still there, so the owner can fix the row in the same pass (scorer finding on AC-04 and AC-08).

## Open questions

none
