# Plan: presentation site of the project knowledge base

## Summary

A new workspace crate, `crates/site`, has a library `site::build(repo_root, out_dir)` and a binary `site`. It builds a
static site that works offline in `target/site/`. The sources are the repository's Markdown files and a new model file,
`docs/architecture-model.toml`. No third-party crate is added to `Cargo.lock` (A-03). The spec ships the work as two
slices (A-12), and the waves follow them:
- **Waves 1-6 are slice 1**: the crate, the page shell, Markdown, Documents with search, document pages, the link check,
  Progress, Overview, README and the gate tests. They cover AC-01 to AC-07, AC-13, AC-15 to AC-19, NFR-01 to NFR-04,
  THR-01 and THR-02.
- **Waves 7-9 are slice 2**: the full model and its checks, the Layer rules table, the SVG views and the Architecture,
  Flows and Data pages. They cover AC-08 to AC-12 and AC-14.

After wave 6 the tree is a complete slice 1. At that point Architecture, Flows and Data show "Planned: this page comes
with the architecture model." If the runner can cut a pull request at a wave boundary, cut it after wave 6.

**Owner's answer, AC-09 (14 boxes).** The owner decided that the component view draws one box for each crate row of
the Layer rules table, including the planned `wasm` and `app`. That gives **14** boxes today: the 11 crate folders, `wasm`,
`app` and the new `site`. The AC-09 count and its example table are corrected from 12 to 14. The tests in T13, T15 and
T17 expect 14 boxes, and the spec now says 14 too. The arrow examples do not change: 10 arrows from `cli`, 10 from `app`, none from `site`, and
`codegen -> validate` but not `codegen -> interp`.

**Build repair (wave 10).** The build of waves 1-9 failed the clippy gate: `html::planned_page` in
`crates/site/src/html.rs` is never used, because T17 and T18 replaced the planned stubs that called it. The 18 merged
tasks stay as they are. T19, alone in wave 10, deletes the function (no `#[allow(dead_code)]`), so all four checks pass.

**Send-back from the work item review (waves 11 and 12).** The 19 merged tasks stay as they are. The fixes are new tasks:
- **T20 (F-16, F-17, wave 11).** `frontmatter::split` also reads a one-line `{key: value, ...}` front matter. It splits
  at top-level commas, keeps quoted values whole and unquotes them. With that, the 13 decision files d-70 to d-82 get
  their real titles and tables (AC-05). This work item's own decisions move from D-77..D-79 to D-80..D-82. Main's
  D-77..D-79 are left as they are.
- **T21 (F-18, wave 11).** One containment rule, `model::stays_inside`, which `path_exists_inside` now uses as well.
  `model::check` rejects a `[[data]] schema` or a `[progress] changes` path that leaves the repository. `pages/data.rs`
  and `roadmap.rs` never read or probe such a path (THR-02).
- **T22 (F-19, F-7, wave 11).** `markdown::lines_outside_code` is the single fence-aware line reader. `first_h1` and the
  Overview cut both use it, and `overview::fenced` is deleted. The AC-15 tests are tagged and now check the
  `README.md: missing section '<heading>'` line and that no index.html is written.
- **T23 (F-1, F-3, F-4, wave 12, last).** Removes every `allow(dead_code)` in `crates/site/src`. On a copy of the merged
  tree, removing them made clippy report only `Context.crates`, so T23 removes that field. The AC-09 test then counts
  boxes against the parsed Layer rules (14). T23 runs after wave 11, so its clippy run also catches anything wave 11
  leaves unused.

**Send-back from QA (wave 13).** The 23 merged tasks stay as they are. The spec now says what QA found unclear:
- **No code change: AC-09, AC-11, A-14.** The corrected AC-09 (14 crate rows and 14 boxes; the containers `workspace`
  and `ide`) and AC-11 (exactly `workspace`, `cli` and `site` built) match the merged code and its tests
  (`state.rs` `ac08_ac09_ac11_real_model_loads_and_only_three_are_built` expects `["cli", "site", "workspace"]`; the
  component view test counts 14). A-14 makes the mockup's site header and headings examples only.
- **T24 (AC-05).** `markdown::list` keeps an indented continuation line in the open `<li>`; each line keeps its own
  line number for link errors.
- **T25 (AC-07).** Overview still resolves README links but no longer reports their errors: the README document page
  reports each broken link once, so one broken link is one line and `site: 1 errors`.
- **T26 (AC-07, THR-02).** One canonical containment rule, `model::path_exists_inside` (lexical check, then the
  canonical path must start with the canonical root). `links::resolve`, the `[progress]` folder probe and the Data
  schema read use it, so no link or read leaves the root through a symlink.
- **T27 (AC-19).** `--help x` and `x --help` name `x`; `-h -h` names the second `-h`.
- **T28 (NFR-04).** Each SVG gets its own marker id `arrowhead-<view id>`; the top-page gate test checks that no id
  repeats. On the current build only `arrowhead` repeats.

The five tasks change disjoint files, so they run in one wave after T23.

## Approach

- **The contract comes first (T1, wave 1, skill `interface-design`).**
  - The public interface is `pub fn build(repo_root: &Path, out_dir: &Path) -> Result<Report, BuildError>`, with
    `Report { pages }`.
  - `BuildError::Source(Vec<SourceError>)` maps to exit 1. `BuildError::Write { path, source }` maps to exit 2.
  - A `SourceError` prints as `<file>[:<line>]: <message>`, and errors are sorted by file, then line (A-10).
  - `build` collects every source error before it writes anything.
  - Writing goes through a single `Output` (a `BTreeMap`, NFR-03). `Output` refuses any path that is absolute or
    contains `..` (THR-02).
  - T1 also makes the workspace changes that go with a new crate (AC-17): the Layer rules row and the Code structure
    row in `architecture.md`, `("site", &[])` in `RULES`, and 12 crates in `repo_files.rs`. A new crate folder without
    these changes fails the existing tests, so they cannot go in a separate task.
- **Module map (T2, wave 2).** T2 adds the HTML shell: escaping, the page with `lang="en"`, one `h1`, a navigation bar
  with the six pages, and the inline stylesheet (A-09). It also writes the six top pages and declares every internal
  module as a one-line stub. After that, the parallel tasks of later waves each change only their own files, and only
  one task per wave touches `lib.rs`. All page modules share one signature,
  `render(ctx: &Context, out: &mut Output, errs: &mut Errors)`.
- **Reuse.** Each shared job lives in exactly one module, and the pages call it:
  - `html`: escaping and the page shell.
  - `frontmatter`: front matter parsing.
  - `sources`: the walk over the source folders and the document titles.
  - `links`: link resolution.
  - `markdown`: the renderer, including `slug`.
  - `roadmap`: the rows, their state and `built_count`.

  Overview renders README sections with the same `markdown` and `links` code as the document pages. Progress, Overview
  and the slice 2 state rule all use `roadmap::built_count` and `Row::built`. TOML is read with the locked `toml`
  crate and serde, the same way `crates/cli/tests/repo_files.rs` reads it. The tests cannot reuse
  `crates/cli/tests/common/mod.rs`, because `site` may use nothing in the workspace and that file belongs to the `cli`
  test target. They get their own `crates/site/tests/common/mod.rs` (T1), which every later test file uses.
- **Binary (T3).**
  - Arguments: `-h` or `--help` prints the usage. Any other argument exits 2.
  - It checks that it runs from the repository root.
  - It replaces `<cwd>/target/site`. Any failure there exits 2 and names the path.
  - It calls `site::build` and prints the summary line.
  - It writes plain stderr lines, a deviation from the Logging pattern that the spec allows.
- **Links (T6).**
  - A relative link resolves against the folder of the document that holds it, and the path is normalised lexically.
  - The link is broken when it leaves the repository root or names no file.
  - A link to a source document points to that document's page.
  - A link to any other repository file gets a relative href to `<repo>/<file>`, worked out from the page's depth under
    `target/site/` (A-07).
- **Slice 2.**
  - T12 adds the rest of the model and its checks (AC-08).
  - T13 parses the Layer rules table (AC-09).
  - T14 draws deterministic SVG (A-08).
  - T15 writes the real model content, the state rule (AC-11) and the cross-check between crates and model elements.
  - The Data page (T16) and then the Architecture and Flows pages (T17, T18) come last.

## New dependencies

None. `serde`, `toml` and `thiserror` (from T1) and `serde_json` (from T16, which reads the top-level properties of a
schema file for AC-14) are already in `[workspace.dependencies]` and in `Cargo.lock`. `Cargo.lock` gets only the `site`
package entry (AC-17).

## Test approach

The command is `cargo test --locked`, run together with `cargo fmt --check`, clippy and `cargo deny check`.

| Criterion | Test |
|---|---|
| AC-01 | `crates/site/tests/binary.rs` `ac01_builds_site_from_repo_root`, the only test that writes `target/site/` (T11) |
| AC-02, NFR-02 | `crates/site/tests/gate.rs` `ac02_no_remote_resources_and_links_resolve` (T11); script checks in `pages/documents.rs` (T8) |
| AC-03, NFR-01 | Manual checks "site console" and "site timing", recorded in the pull request. T11 writes their steps in the README. NFR-01 also has the 60 s limit in the AC-16 test |
| AC-04, AC-06 | `sources.rs` walk tests (T6); `pages/documents.rs` tests (T8) |
| AC-05, THR-01 | `markdown.rs` (T4), the wrapped-item `ac05_*` tests (T24); `pages/document.rs` (T9); the flow-mapping front matter tests in `frontmatter.rs` and on the real D-80 page (T20) |
| AC-07, THR-02 | `links.rs` (T6), including `../../etc/passwd`; the `out.rs` test that paths stay inside the output folder (T1); `--out x` exits 2 in `binary.rs` (T3); `thr02_writes_only_under_out_dir` in `gate.rs` (T11); the `thr02_*` tests for data schema and progress paths in `model.rs` (T21); the symlink tests `thr02_symlink_out_of_root_is_broken` and `ac07_symlink_inside_root_is_accepted` in `links.rs` (T26); `ac07_overview_broken_link_reported_once` in `pages/overview.rs` (T25) |
| AC-08 | `model.rs`: the TOML syntax error and the missing file (T5), the other errors (T12) |
| AC-09 | `layers.rs` (T13); the cross-check on the real model (T15); the drawn component view with 14 boxes in `pages/architecture.rs` (T17) |
| AC-10 | `svg.rs` (T14), `pages/architecture.rs` (T17) |
| AC-11 | `state.rs` (T15), `pages/architecture.rs` (T17), `pages/flows.rs` (T18) |
| AC-12 | `pages/flows.rs` (T18) |
| AC-13 | `roadmap.rs` (T5), `pages/progress.rs` (T7) |
| AC-14 | `pages/data.rs` (T16) |
| AC-15 | `pages/overview.rs` (T10); the `ac15_*` tests with the error line (T22) |
| AC-16, NFR-03 | `gate.rs` `ac16_builds_twice_identically`: two temporary folders, a byte comparison, every error line shown, and the 60 s limit (A-13) (T11) |
| AC-17 | the existing `layering.rs` and `repo_files.rs` tests with their updated tables (T1) |
| AC-18 | `crates/site/tests/readme.rs` (T11) |
| AC-19 | `binary.rs` (T3; T11 adds the exit-1 summary case; T27 checks the named argument for `--help x`, `-h -h`, `x --help`). These tests run in temporary fake roots |
| NFR-04 | the `html.rs` shell test (T2); `nfr04_top_pages` in `gate.rs` (T11, unique ids added by T28); `nfr04_marker_id_per_view` in `svg.rs` (T28); the SVG title and text list in `svg.rs` and `pages/architecture.rs` (T14, T17) |

No criterion is `e2e`, `property` or `model`, so the plan needs no e2e harness and no property-test library.

## Assumptions

The spec gate accepted A-01 to A-14. The plan follows them as written:
- **A-01**: the new crate `crates/site`, which may use nothing in the workspace (T1).
- **A-02**: the source list, which lives in `[sources]` of the model (T5).
- **A-03**: no new third-party crate (all tasks). The Data page uses `serde_json`, which is already locked (T16).
- **A-04**: the Markdown subset (T4).
- **A-05**: the state from the change folder, set in `[progress]` (T5).
- **A-06**: the model tables (T5, T12, T15).
- **A-07**: `build(repo_root, out_dir)` takes the output folder; the binary fixes it at `target/site` (T1, T3).
- **A-08**: a simple deterministic SVG layout (T14).
- **A-09**: one inline stylesheet (T2).
- **A-10**: exit codes and sorted error lines (T1, T3).
- **A-11**: the README's terms (T15).
- **A-12**: two slices (the waves).
- **A-13**: a 60 s limit in the test, and 10 s as a manual check (T11).
- **A-14**: each top page's `h1` is its name and the navigation list is the header; no site header is added.

## Risks

- **Two slices in one plan.** The spec asks for two pull requests (A-12). This plan lists both slices, and wave 6 is
  the cut point. If the runner opens a single pull request, it holds both slices.
- **The "in the checkout" href of AC-07.** The spec's example shows `../docs/diagnostics.md`. The plan makes the href
  point to the real file in the checkout from where the page sits: from `target/site/docs/README.html` it is
  `../../../docs/diagnostics.md`. That way the link works from `file://`. The reviewer should confirm that this is what
  the example means.
- **The container model.** The spec now names the `workspace` container (row 001, built) and `ide` (row 021,
  planned). The owner still checks the states at the slice 2 checkpoint.
- **Symlink check on other systems.** The T26 tests use Unix symlinks and run under `#[cfg(unix)]`; the gates run on
  Linux.
- **Older open work items (002-030)** have no plan yet, so the plan sets no `after`. They will change `README.md`,
  `architecture.md` and `Cargo.lock`. Once this work item is merged, `cargo test --locked` fails for them on any of
  these:
  - a broken document link;
  - a renamed README section;
  - a new crate row with no model element.

  That is the intent of US-4, but it may surprise their builders.

## Risk

Low. The change adds a developer tool that only reads repository files and writes under `target/site/`, or under a
temporary folder in tests. No product crate changes. The visible effect on others is that `cargo test --locked` now
fails on any of these:
- a broken document link;
- a missing README section;
- an out-of-date architecture model.

The fix tasks add one risk: renaming three decision files changes their page paths in the site. No document links to
them today. The wave 13 fixes change only how pages render and which links count as broken: a link through a symlink
out of the repository now fails the build.

## How to undo

Revert the pull request. That removes:
- `crates/site`;
- `docs/architecture-model.toml`;
- the README section;
- the added rows in `architecture.md`, `layering.rs` and `repo_files.rs`.

`Cargo.lock` reverts with them. There is no data and no migration. A local `target/site/` folder can be deleted by hand. The decision files D-80 to D-82 are removed with the revert.

## Patterns used

- **Errors** (`crates/cli/src/exit.rs`): `site` has its own `thiserror` error type, and only the binary maps it to an
  exit code (0, 1 or 2).
- **Determinism** (`crates/testgen/src/rng.rs`): every collection that reaches the output is a `BTreeMap` or a sorted
  list. There are no timestamps and no random ids. AC-16 checks this.
- **Tests** (`crates/validate/tests/golden/`): unit tests sit next to the code. Integration tests are in
  `crates/site/tests/`, with shared helpers in `crates/site/tests/common/mod.rs`. Each test uses its own temporary
  folder. Only AC-01 writes `target/site/`, which git ignores.
- **Config**: the binary fixes the output folder and passes it down as a value. The library reads only under
  `repo_root`.
- **Deviations the spec allows**: Logging (plain stderr lines, with no `tracing` and no `model::events`) and Data
  access (`site` reads and writes files itself). `site` is a developer tool outside the product layers.
- **New pattern**: the escaping rule for IDE text, applied to generated HTML. All text goes through `html::escape`, and
  only relative, `http:`, `https:` and `mailto:` links become an `href` (THR-01).
