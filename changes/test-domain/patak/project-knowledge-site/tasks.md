# Tasks: project-knowledge-site

## Wave 1

### T1: Create the site crate with its build contract, output writer and workspace rows

Create crate `crates/site` (package `site`, `version/edition/publish.workspace = true`, deps `serde`, `toml`, `thiserror` all `{ workspace = true }`, nothing from the workspace). Run `cargo build` once without `--locked` so `Cargo.lock` gets only the `site` entry, no new third-party crate (AC-17).

Public contract in `src/lib.rs` (skill interface-design; later tasks keep these signatures): `pub fn build(repo_root: &Path, out_dir: &Path) -> Result<Report, BuildError>`; `pub struct Report { pub pages: usize }`; in `src/error.rs` a `thiserror` enum `BuildError { Source(Vec<SourceError>), Write { path: PathBuf, source: std::io::Error } }` and `pub struct SourceError { pub file: String, pub line: Option<usize>, pub message: String }` whose Display is `<file>:<line>: <message>` or `<file>: <message>`; an `Errors` collector (push, len, `into_sorted()` sorted by file then line then message, A-10). `build` creates a `Context { repo_root }` (T5 adds fields), makes an `Errors` and an `Output`, returns `BuildError::Source` (writing nothing) when any error was collected, else writes the `Output` to `out_dir` (T2 adds the page renderers). Every item is used by `build` or a test, so clippy `-D warnings` finds no dead code.

`src/out.rs`: `Output` holds pages in a `BTreeMap<String, String>` (relative path -> HTML). `add(rel, html)` rejects a path that is absolute, empty or has a `..` or `.` component (that is a programming error: return an error, never write it). `write_to(out_dir)` creates parent folders and writes each file only as `out_dir.join(rel)`, and returns the page count. Unit test (THR-02): every path written starts with `out_dir`; `../x` and `/x` are refused.

`src/lib.rs` declares only `mod error; mod out;` and the public items; `build` returns `Ok(Report { pages: 0 })` when nothing was collected (T2 adds the pages and the module map; do not add other modules here).

`crates/site/tests/common/mod.rs` (shared by every later test file of the crate; do not copy it): `repo_root()` (from `CARGO_MANIFEST_DIR` `../..`, canonicalised); `TempDir::new(test_name)`: a fresh folder `std::env::temp_dir()/site-<test_name>-<pid>`, removed first when present and removed on Drop (A-03: no `tempfile`); `files(dir) -> Vec<String>`: sorted relative paths of every file under `dir`.

Workspace rows (AC-17): in `architecture.md` add the row `| Site generator | \`crates/site/\` | nothing in the workspace |` right after the `app` row of Layer rules, and a Code structure row `crates/site/` (the project-site generator: library `site::build` and binary `site`). In `crates/cli/tests/layering.rs` add `("site", &[])` to `RULES` (length 14). In `crates/cli/tests/repo_files.rs` add `site` to `CRATES` (length 12), rename the test to `ac01_workspace_members_are_the_twelve_crates` and expect 12 members.

- Acceptance: AC-17, THR-02
- Files: `Cargo.lock`, `architecture.md`, `crates/cli/tests/layering.rs`, `crates/cli/tests/repo_files.rs`, `crates/site/Cargo.toml`, `crates/site/src/lib.rs`, `crates/site/src/error.rs`, `crates/site/src/out.rs`, `crates/site/tests/common/mod.rs`

## Wave 2

### T2: Add the HTML page shell, the six top pages and the module map

`src/html.rs`: `escape(text)` for text and attribute values (`& < > " '`), and `page(depth, title, body) -> String`, the shell every page uses: `<!doctype html><html lang="en">`, one `<h1>` = the title, a `<nav>` list of the six pages (Overview `index.html`, Architecture, Flows, Data, Progress, Documents) with `../` repeated `depth` times, and one inline `<style>` (system fonts, A-09; no external URL). Also `planned_page(title)`: the body `Planned: this page comes with the architecture model.` Unit tests (NFR-04): lang, exactly one `<h1`, six nav links, escaping of `<script>`.

Module map, so later tasks only touch their own files (one task per wave changes `lib.rs`): declare in `src/lib.rs` `mod markdown; mod frontmatter; mod model; mod roadmap; mod sources; mod links; mod layers; mod state; mod svg; mod pages;` with the non-page modules as files that hold only a `//!` doc line naming their later purpose. `src/pages/mod.rs` declares `overview, architecture, flows, data, progress, documents, document`. Each page module has `pub(crate) fn render(ctx: &Context, out: &mut Output, errs: &mut Errors)`. For now each top page writes its file (`index.html`, `architecture.html`, `flows.html`, `data.html`, `progress.html`, `documents.html`) through `html::page`; architecture, flows and data use `planned_page` and keep a unit test that asserts the planned text (slice 2 replaces it); `document::render` writes nothing yet.

`build` (from T1) now creates the `Context`, runs every page renderer into the `Output` and writes it to `out_dir` when no error was collected; `Report.pages` is the written page count. A lib unit test: `build` into a temp folder writes the six top pages.

- Acceptance: NFR-04
- Files: `crates/site/src/lib.rs`, `crates/site/src/html.rs`, `crates/site/src/markdown.rs`, `crates/site/src/frontmatter.rs`, `crates/site/src/model.rs`, `crates/site/src/roadmap.rs`, `crates/site/src/sources.rs`, `crates/site/src/links.rs`, `crates/site/src/layers.rs`, `crates/site/src/state.rs`, `crates/site/src/svg.rs`, `crates/site/src/pages/mod.rs`, `crates/site/src/pages/overview.rs`, `crates/site/src/pages/architecture.rs`, `crates/site/src/pages/flows.rs`, `crates/site/src/pages/data.rs`, `crates/site/src/pages/progress.rs`, `crates/site/src/pages/documents.rs`, `crates/site/src/pages/document.rs`
- After: T1

### T3: Add the site binary with its arguments, root check and exit codes

`crates/site/src/main.rs` (binary `site`, auto-detected; no Cargo.toml change). Order (AC-19, SITE-11): 1) arguments: none -> go on; exactly `-h` or `--help` -> usage on stdout, exit 0; any other first argument -> stderr `site: unknown argument '<arg>'`, exit 2. 2) the working folder must hold `Cargo.toml` and `.factory9/roadmap/`, else `site: run from the repository root`, exit 2. 3) output folder is always `<cwd>/target/site` (no argument, no document, THR-02): remove it when present and create it; any I/O failure -> one stderr line `site: cannot write '<path>': <error>`, exit 2. 4) `site::build(cwd, out)`: `Ok(r)` -> `site: wrote <P> pages to target/site`, exit 0; `Source(errs)` -> each error line, then `site: <E> errors`, exit 1; `Write{path,..}` -> one line naming the path, exit 2. Plain stderr lines (spec deviation from the Logging pattern); `std::process::ExitCode`, no `unwrap` on input.

`crates/site/tests/binary.rs` uses `mod common;` (`TempDir`) and `env!("CARGO_BIN_EXE_site")`. Tests never run in the repository root (only the AC-01 test of T11 does): `--out x` -> exit 2 and `site: unknown argument '--out'` (THR-02); `--help` and `-h` -> usage, exit 0; working folder `<repo>/crates` -> exit 2 `site: run from the repository root`; a fake root in a `TempDir` with `Cargo.toml`, `.factory9/roadmap/` and a plain file named `target` -> exit 2 with a line naming `target/site`. The exit-1 case (missing model, summary `site: 1 errors`) is added by T11, after the model loads.

- Acceptance: AC-19, THR-02
- Files: `crates/site/src/main.rs`, `crates/site/tests/binary.rs`
- After: T1

## Wave 3

### T4: Render the Markdown subset safely

Fill `crates/site/src/markdown.rs` (A-04). Interface: `pub(crate) enum Link { Href(String), Text }` and `pub(crate) fn render(body: &str, first_line: usize, resolve: &mut dyn FnMut(&str, usize) -> Link) -> String`, where `first_line` is the line number of the body's first line in the file (after front matter) and `resolve` gets each relative link target with its file line. Also `pub(crate) fn first_h1(body: &str) -> Option<String>` (the text of the first `# ` line outside code blocks) and `pub(crate) fn slug(heading: &str) -> String` (lowercase, letters/digits kept, spaces and `-` become `-`, the rest dropped; e.g. `The graph file` -> `the-graph-file`).

Render (AC-05): ATX headings `#`..`######` with `id=slug`; paragraphs; `-`/`*` and `1.` lists (one nesting level by indent); pipe tables with a header separator row; fenced code blocks (a `mermaid` block too, shown as `<pre><code>`, A-04, out of scope to draw); inline code; `*em*`/`_em_`, `**strong**`; links `[text](target)` and `[text](target#anchor)`. Link rule (THR-01): a target starting `http:`, `https:` or `mailto:` becomes `href` unchanged and is not passed to `resolve`; a target with any other scheme (`javascript:`, `data:` ...) or starting `//` is rendered as its escaped text, no link; every other target goes to `resolve`. Anything else is plain escaped text, never an error. All text, code and href values go through `html::escape`; raw HTML in Markdown is shown as text.

Unit tests in the file: each construct of AC-05; a mermaid block appears as code; `<script>alert(1)</script>`, `<img onerror=x>` and `[j](javascript:x)` give no `<script`, no `onerror=` as markup and no `javascript:` href (THR-01); `[w](https://aka.ms/vs/stable/vs_buildtools.exe)` is kept; `resolve` gets the right line numbers; headings get slugs.

- Acceptance: AC-05, THR-01
- Files: `crates/site/src/markdown.rs`
- After: T2

### T5: Load the model's sources and progress parts and the roadmap rows

`src/frontmatter.rs`: `pub(crate) fn split(text) -> (Vec<(String, String)>, &str body, usize body_first_line)`: front matter is the block between a first line `---` and the next `---` line; each `key: value` line is kept in file order with surrounding quotes removed (values such as `["003", "006"]` stay text, plus `pub(crate) fn list(value) -> Vec<String>` for inline lists). No front matter: empty list, whole text, line 1.

`src/model.rs` + `docs/architecture-model.toml`: serde types for `[sources]` (an ordered list `[[sources.group]]` with `name` and `paths`; a path is a file such as `README.md` or a folder pattern `adr/*.md` / `knowledge/**/*.md`) and `[progress]` (`changes = "changes/test-domain/patak"`, A-05). The file gets the groups, in this order: Project (`README.md`, `architecture.md`, `glossary.md`, `.factory9/system-spec.md`), Roadmap (`.factory9/roadmap/*.md`), Decisions (`.factory9/decisions/*.md`), ADRs (`adr/*.md`), Capabilities (`capabilities/**/*.md`), Knowledge (`knowledge/**/*.md`) (AC-04, A-02). `pub(crate) fn load(repo_root, errs) -> Option<Model>`: a missing file gives `docs/architecture-model.toml: not found`; a TOML error gives `docs/architecture-model.toml:<line>: <message>`, the line computed from the error's span (AC-08 syntax-error bullet).

`src/roadmap.rs` (AC-13): `pub(crate) struct Row { id, feature, intent, depends_on: Vec<String>, acs: Vec<String>, file: String, built: bool }`; `pub(crate) fn load(repo_root, progress, errs) -> Vec<Row>` reads `.factory9/roadmap/*.md` sorted by id; a file with no `id` or no `feature` gives `<file>: missing 'id'` / `missing 'feature'`; a `depends_on` id that is no row gives `.factory9/roadmap/<file>.md: depends_on '099' is not a row`; `built` is true when `<progress.changes>/<id>-<feature>/` is a folder. `pub(crate) fn built_count(rows) -> (usize, usize)`.

`src/lib.rs`: `Context` gains `model: Model` and `rows: Vec<Row>`; `build` loads them first (when the model is missing, collect the error and stop before rendering).

Unit tests: front matter split and lists; model load OK, missing file, syntax error with its line; roadmap state, missing feature, unknown depends_on, and on the real repository 30 rows with only 001 built (`Built: 1 of 30`) and row 009 depends_on 003, 006, 010.

- Acceptance: AC-13, AC-08
- Files: `crates/site/src/frontmatter.rs`, `crates/site/src/model.rs`, `crates/site/src/roadmap.rs`, `crates/site/src/lib.rs`, `docs/architecture-model.toml`
- After: T2

## Wave 4

### T6: Collect the source documents and resolve their relative links

`src/sources.rs` (AC-04, AC-05 title rule): `pub(crate) struct Doc { group: String, path: String /* repo-relative, '/' */, page: String, title: String, front: Vec<(String,String)>, body_text: String, body_line: usize }`; `pub(crate) fn collect(ctx, errs) -> Vec<Doc>`: expand each `[[sources.group]]` path of the model (`*` one folder level, `**` any depth; only `.md` files) with a sorted walk, each file once (first group wins), order: group order, then path. Title: `markdown::first_h1(body)`, else front matter `title`, else file name without `.md`. Page path: `docs/` + repo path with `.md` replaced by `.html` and a leading `.` of each folder name dropped (`.factory9/decisions/d-31-...md` -> `docs/factory9/decisions/d-31-....html`; `architecture.md` -> `docs/architecture.html`). Unreadable file -> a source error naming it.

`src/links.rs` (AC-07, THR-02): `pub(crate) fn resolve(repo_root, docs: &[Doc], from_doc_path, from_page, target, line, errs) -> markdown::Link`. Split `#anchor`. Join the target with the folder of `from_doc_path`, normalise lexically (`..` pops; popping above the root or an absolute target = broken). Broken (outside root, or no such file or folder) -> error `<from_doc_path>:<line>: broken link '<target as written>'` and `Link::Text`. A source document -> relative href from `from_page` to its page, plus `#anchor`. Any other existing repository file -> relative href to `<repo>/<file>` assuming the site lives at `<repo>/target/site` (A-07), i.e. `../` repeated (depth of `from_page` + 2), e.g. from `docs/README.html` to `docs/diagnostics.md`: `../../../docs/diagnostics.md`. Also `pub(crate) fn rel_href(from_page, to_page)`.

Unit tests with a small fixture tree built in a temp folder inside the test (`std::env::temp_dir()`, test name + pid, removed after): the AC-04 example titles (h1 wins over front matter `title`; no heading and no title -> file name; empty file -> its name); each file once and nothing outside the groups (`docs/diagnostics.md`, `AGENTS.md`, `changes/**` not listed, A-02); each AC-07 example row: `architecture.md` -> `docs/architecture.html` (not `architecture.html`), `adr/use-rust.md#decision`, `docs/diagnostics.md` -> checkout href, `docs/missing.md` and `../../etc/passwd` -> `README.md:12: broken link '...'`.

- Acceptance: AC-04, AC-05, AC-07, THR-02
- Files: `crates/site/src/sources.rs`, `crates/site/src/links.rs`
- After: T4, T5

### T7: Build the Progress page from the roadmap rows

Fill `crates/site/src/pages/progress.rs` (AC-13, SITE-08) from `ctx.rows` (T5): `Built: B of N` (from `roadmap::built_count`), then a table in id order with id (an `id="row-<id>"` anchor), feature, intent, `depends_on` (each a link `#row-<id>`), acceptance criteria (`acs`) and state as the text `built` or `planned` (NFR-04: state as text, not only colour). All text through `html::escape`. Use `html::page(0, "Progress", ..)`.

Unit tests: with rows built from strings: order, links of depends_on, `Built: 1 of 3`, text state, escaping of an intent holding `<b>`.

- Acceptance: AC-13, NFR-04
- Files: `crates/site/src/pages/progress.rs`
- After: T5

## Wave 5

### T8: Build the Documents page with title search

Fill `crates/site/src/pages/documents.rs` (AC-04, AC-06, SITE-03) from `sources::collect`: one section per group (heading = group name, e.g. "ADRs", "Decisions", "Knowledge"), each document once as a list item linking to its page (`sources` page path) with its escaped title; this full list is in the HTML, so with JavaScript off all documents show. A search field (`<label>` + `<input type="search">`) and a hidden `No document matches` element. One inline `<script>` (no `fetch`, `XMLHttpRequest` or `import(`, NFR-02) filters the existing list items: shows an item when its title (from `textContent` or a `data-title` attribute) lowercased contains the typed text lowercased; empty text shows all; zero shown -> the no-match element shows. Typed text is never inserted as HTML (`<b>` matches nothing and shows the no-match text). Groups with no visible item hide.

Unit tests: every source doc listed once under its group and nothing else; the three AC-06 example titles are in the static list; the script contains no `fetch`, `XMLHttpRequest`, `import(` or `innerHTML`; a title `<b>x</b>` is escaped; the no-match text exists.

- Acceptance: AC-04, AC-06, NFR-02
- Files: `crates/site/src/pages/documents.rs`
- After: T6

### T9: Build one page per document with its front matter and checked links

Fill `crates/site/src/pages/document.rs` (AC-05, AC-07, SITE-03, SITE-04): for each `sources::collect` doc write `doc.page` with `html::page(depth, title, body)`, depth = number of folders in `doc.page`. Body: when front matter exists, a key/value table (escaped) above the text; then `markdown::render(body_text, body_line, resolve)` where `resolve` calls `links::resolve` with this doc's path and page, so every broken link becomes a source error with file and line; an empty (or whitespace-only) document shows `This document is empty.`

Unit tests with a fixture tree in a temp folder made inside the test: page with front matter table (D-31 example shape: front matter `title` and a `# D-31 ...` heading -> h1 is the heading), page without front matter, empty document text; THR-01: a document holding `<script>alert(1)</script>`, `<img onerror=x>` and `[j](javascript:x)` gives a page with no `<script` (the shell has none), no `onerror=` markup and no `javascript:` href; a link to `docs/missing.md` on line 12 of `README.md` gives the error `README.md:12: broken link 'docs/missing.md'`; `../../etc/passwd` is broken (THR-02).

- Acceptance: AC-05, AC-07, THR-01, THR-02
- Files: `crates/site/src/pages/document.rs`
- After: T4, T6

### T10: Build the Overview page from the README sections

Fill `crates/site/src/pages/overview.rs` (AC-15, SITE-10). Read `README.md` (via `ctx.repo_root`). Cut, outside fenced code: purpose = the text before the first `## ` line (without the `# ` title line); `## People and systems` up to the next `## `; `## The language` up to its first `### ` (or next `## `); `## Status` up to `### The plan`. A missing heading -> error `README.md: missing section '<heading>'` (e.g. `People and systems`). Render each part with `markdown::render`, passing the README line of its first line and a resolver that calls `links::resolve` with `README.md` as the document and `index.html` as the page (so README links work from the top page). Then `Built: B of N` from `roadmap::built_count(&ctx.rows)` and links to the other five pages. `html::page(0, "Overview", ..)` writes `index.html`.

Unit tests with README text in strings: the four parts appear, in order; text after `### The plan` is absent; each missing heading gives its error line; the built count shows.

- Acceptance: AC-15
- Files: `crates/site/src/pages/overview.rs`
- After: T4, T5, T6

## Wave 6

### T11: Add the gate tests, the AC-01 run and the README Project site section

`crates/site/tests/gate.rs` (uses `mod common;`):
- `ac16_builds_twice_identically` (AC-16, NFR-03, NFR-01 ceiling): `site::build(repo_root, a)` and `site::build(repo_root, b)` into two `TempDir`s named after the test and pid; on `Err` fail and print every error line; compare `common::files` of both and every file's bytes, naming the first file that differs; fail when the two builds together take over 60 s (A-13). Never touches `target/site/`.
- `ac02_no_remote_resources_and_links_resolve` (AC-02, NFR-02): build into a `TempDir`; in every `.html` and `.js` file, no `src`/`href` of `script`, `link`, `img`, `iframe` starts with `http:`, `https:` or `//`; no `fetch`, `XMLHttpRequest` or `import(`; every relative `href`/`src` (anchor removed; skip `#...`, `http:`, `https:`, `mailto:`) resolves to a file in the output folder, or, when it leaves the output folder, to an existing repository file with the output folder read as `<repo>/target/site` (A-07).
- `nfr04_top_pages` (NFR-04): each of the six top pages has `lang="en"`, exactly one `<h1`, and links to the six pages in its nav.
- `thr02_writes_only_under_out_dir`: every file found after the build is under the temp folder and the temp folder's parent holds no other new `site-` entry from this test.

`crates/site/tests/binary.rs`: add `ac01_builds_site_from_repo_root` (the only test that writes `target/site/`): run `CARGO_BIN_EXE_site` with the repository root as working folder; place an old `target/site/docs/old.html` first; expect exit 0, the last stderr line `site: wrote <P> pages to target/site`, the six top pages, one page under `target/site/docs/` per source document, and `docs/old.html` gone. Also add the exit-1 case: a fake root in a `TempDir` with `Cargo.toml` and `.factory9/roadmap/` but no `docs/architecture-model.toml` -> exit 1, stderr `docs/architecture-model.toml: not found` then the last line `site: 1 errors` (AC-19 summary on exit 1).

`README.md` (AC-18): new section `## Project site` (after `## Run the tests`) with a ```sh block `cargo run --locked -p site` and the sentence to open `target/site/index.html` in a browser (works from `file://`, no network). Also write the two manual checks a person runs before merge: "site console" (AC-03: six top pages and two document pages from `file://` in current Firefox and Chromium, network off, console 0 errors, search filters) and "site timing" (NFR-01: `cargo build --locked -p site`, then `time target/debug/site` from the root, under 10 s, recorded in the pull request). In `## More documents` add an item naming the project site (`target/site/index.html`, built by `cargo run --locked -p site`). Keep every cargo command with `--locked` (the existing AC-18 test in `crates/cli/tests/repo_files.rs` checks it).

`crates/site/tests/readme.rs` (AC-18): README has `## Project site` with `cargo run --locked -p site` and `target/site/index.html`, and `## More documents` names the site.

- Acceptance: AC-01, AC-02, AC-03, AC-16, AC-18, AC-19, NFR-01, NFR-02, NFR-03, NFR-04, THR-02
- Files: `crates/site/tests/gate.rs`, `crates/site/tests/binary.rs`, `crates/site/tests/readme.rs`, `README.md`
- After: T3, T7, T8, T9, T10

## Wave 7

### T12: Load and check the model's elements, relationships, views, flows and data

Slice 2 starts here. Extend `crates/site/src/model.rs` (A-06): `[[element]]` `id`, `name`, `kind` (person, system, external, container, component; anything else is an error), `parent` (optional), `description`, optional `path`, optional `rows`; `[[relationship]]` `from`, `to`, `label`; `[[view]]` `id`, `title`, `kind` (context, container, component), `elements`; `[[flow]]` `id`, `title`, with `[[flow.step]]` `name`, `element`, `text`, `rows`; `[[data]]` `name`, `schema`, `row`, `readme_section`. All optional tables default to empty.

`pub(crate) fn check(model, repo_root, rows: &[roadmap::Row], errs)` reports EVERY error, one line each, file `docs/architecture-model.toml` (AC-08): `relationship cli -> valdate: unknown element 'valdate'` (from or to); `duplicate element id 'model'` (also duplicate view or flow id); `view '<id>': unknown element '<x>'`; `flow '<id>' step '<name>': unknown element '<x>'`; `element 'foo': path 'crates/foo/' does not exist` (path relative to the repository root, must stay inside it, THR-02); `element 'x': unknown roadmap row '031'` (also step `rows` and data `row`); an unknown `parent`. Do not change `lib.rs` (T15 calls `check` from `build` after the rows load, wave 8). Add to `docs/architecture-model.toml` the three `[[data]]` entries: graph `schemas/graph-0.1.schema.json` row 002 section `The graph file`; contract `schemas/contract-0.1.schema.json` row 007 section `The behaviour contract`; evidence manifest `schemas/manifest-0.1.schema.json` row 012 section `Statuses and checks` (AC-14).

Unit tests on TOML strings: each AC-08 example row, including a bad relationship plus a duplicate id giving two lines; a valid model gives none.

- Acceptance: AC-08
- Files: `crates/site/src/model.rs`, `docs/architecture-model.toml`
- After: T11

### T13: Parse the Layer rules table of architecture.md into crate rows and arrows

Fill `crates/site/src/layers.rs` (AC-09, SITE-05). `pub(crate) struct CrateRow { layer: String, name: String /* folder name */, line: usize }`; `pub(crate) fn parse(architecture_md: &str) -> (Vec<CrateRow>, Vec<(String, String)> /* may-use arrows from -> to */)`: find the table under `## Layer rules` (header `| Layer | Folders | May use |`). A crate row is a row whose Folders cell is exactly one backticked path under `crates/` (`crates/wasm/` -> `wasm`). Rows whose folder starts with `ide/` are skipped. May use: comma-separated crate names before any `;` (text after `;`, such as `never cli`, adds nothing); `nothing in the workspace` -> no arrow; `every crate above` -> every crate row above this row; `every core crate above` -> the rows from Model to Agent. Arrows sorted.

`pub(crate) fn check_crates(rows, elements: &[(id, Option<path>)], errs)`: a crate row with no element of that id -> `architecture.md: crate 'wasm' has no element in docs/architecture-model.toml`; an element whose `path` is under `crates/` with no crate row -> `architecture.md: crate 'foo' has no row in the Layer rules table`.

Unit tests: on the real `architecture.md` (read via `CARGO_MANIFEST_DIR/../../architecture.md`): 14 crate rows (every `crates/` row, including `wasm`, `app`, `site`; the owner's answer corrects AC-09 from 12 to 14); `codegen -> validate` present, `codegen -> interp` absent; 10 arrows from `cli` (model, validate, render, interp, contract, codegen, testgen, verify, evidence, agent); 10 from `app` to the same, none to `cli` or `wasm`; none from `site`; no `ide/` row. On strings: both `check_crates` errors; an `ide/src/state/` row with no element gives no error.

- Acceptance: AC-09
- Files: `crates/site/src/layers.rs`
- After: T11

### T14: Draw deterministic SVG diagrams with a text list

Fill `crates/site/src/svg.rs` (A-08, NFR-04, SITE-05). Independent of the model types: `pub(crate) struct NodeBox { id, label, kind, href: Option<String>, state: Option<State> }` with `pub(crate) enum State { Built, Planned }` (shared with `state.rs` later: define it here), `pub(crate) struct Arrow { from, to, label }`; `pub(crate) fn diagram(title: &str, boxes: &[NodeBox], arrows: &[Arrow]) -> String`. Layout: boxes in rows by kind (person, system, external, container, component), then by id; fixed sizes; straight lines with an arrowhead marker; no layout library, no random ids, integers only so output is byte-stable (NFR-03). Inline `<svg role="img">` with a `<title>` = the diagram title; each box with an `href` is wrapped in `<a href>`; a planned box has a dashed border AND the visible text label `planned`; built boxes show `built`; no state shows nothing. Next to the SVG, a text list of every element (label and state text) and every arrow (`from -> to: label`). All text via `html::escape`. Also `pub(crate) fn state_label(state) -> &str`.

Unit tests: same input gives the same bytes; `<title>` present; planned box has `stroke-dasharray` and the text `planned`; the text list holds every box and arrow; escaping of a label with `<`.

- Acceptance: NFR-04, AC-10, AC-11
- Files: `crates/site/src/svg.rs`
- After: T11

## Wave 8

### T15: Write the architecture model content, the state rules and the crate cross-check

`crates/site/src/state.rs` (AC-11, SITE-06): `pub(crate) fn of(kind, rows: &[String], path: Option<&str>, repo_root, roadmap: &[Row]) -> Option<svg::State>`: person, system, external -> `None`; with non-empty `rows` -> Built when every row is built (roadmap `built`), else Planned; with no rows -> Built when `path` exists, else Planned (also used for flow steps).

`docs/architecture-model.toml`: elements from `architecture.md` (Overview diagram, Code structure) and the README (People and systems), words per A-11: persons and externals of the context view (the user, the Software Factory pipeline, the LLM provider, the system linker and LLVM tools), the system itself, a container `workspace` (the Cargo workspace, `path = "crates/"`, `rows = ["001"]`) that is the parent of one component element per crate row of the Layer rules table as `layers::parse` returns them, `id` = folder name (today 14: model, validate, render, interp, contract, codegen, testgen, verify, evidence, agent, cli, wasm, app, site; the owner's answer to AC-09: one box per crate row, 14 today). Each with `path` only while its folder exists (`wasm` and `app` have none), `rows` taken from the roadmap rows whose `scope` names that crate (`cli = ["001"]`, `validate = ["003"]`, `app = ["024"]` per the spec examples; `site` has no rows). A container `ide` (planned, `rows = ["021"]`, no path). Relationships for the context and container views (from the Overview diagram). Views: `context`, `containers`, `components` (parent `workspace`). Flow `pipeline` with steps in order prompt (agent), graph (model), validate (validate), interpret (interp), compile (codegen), verify (verify), evidence (evidence), each with its text and rows from the roadmap (014, 002, 003, 004, 009, 011, 012).

`src/lib.rs`: after the model and the rows load, call `model::check` (T12), then `layers::parse` on `architecture.md` and `layers::check_crates` with the model's elements; add the parsed crate rows and arrows to `Context` for the Architecture page.

Unit tests in `state.rs`: every row of the AC-11/AC-13 state example table (validate planned though its stub folder exists; cli built; app planned; site built by path; a component with no rows and no path planned; a person no state). A test that loads the real model with the real repository and gets no error and only `cli`, `workspace` and `site` built among containers and components.

- Acceptance: AC-08, AC-09, AC-11
- Files: `crates/site/src/state.rs`, `crates/site/src/lib.rs`, `docs/architecture-model.toml`
- After: T12, T13, T14

### T16: Build the Data page from the model's data entries

Replace the planned stub of `crates/site/src/pages/data.rs` (AC-14, SITE-09). One section per `ctx.model.data` entry, in model order (graph, contract, evidence manifest). When `<repo>/<schema>` exists, parse it with `serde_json` (add `serde_json = { workspace = true }` to `crates/site/Cargo.toml`; it is already in `[workspace.dependencies]` and `Cargo.lock`, so no new third-party crate enters the lock, AC-17; run `cargo build` once without `--locked`). A file that is not valid JSON gives the source error `<schema>: <message>`. Show a table of top-level properties: name, type, required yes/no. When missing: the text `planned`, the row (link `progress.html#row-<row>`) and a link to the README section `docs/README.html#<markdown::slug(readme_section)>`. Then a list of every file under `schemas/` (sorted, relative, each linked to the file in the checkout via `links::rel_href` logic with the site at `target/site`). Remove the old planned-text unit test.

Unit tests: today's repository -> three planned sections with rows 002, 007, 012 and the README anchors `the-graph-file`, `the-behaviour-contract`, `statuses-and-checks`, and the list holds `cli-output-0.1.schema.json` and `cli/version-0.1.schema.json`; a temp fixture with `graph-0.1.schema.json` holding `schemaVersion` (string, required), `version` (integer), `functions` (array, required) -> the AC-14 table rows.

- Acceptance: AC-14
- Files: `crates/site/src/pages/data.rs`, `crates/site/Cargo.toml`, `Cargo.lock`
- After: T12

## Wave 9

### T17: Build the Architecture page with clickable C4 views

Replace the planned stub of `crates/site/src/pages/architecture.rs` (AC-09, AC-10, AC-11, SITE-05). For each model view in order (context, containers, components): `svg::diagram` with boxes from the view's elements (`href` = `#el-<id>`; a container box that is the parent of a component view links to `#view-<that view id>`), state from `state::of`. Context and container arrows come from `[[relationship]]`; the component view's boxes are the crate rows and its arrows are the may-use arrows from `ctx` layers (labelled `may use`), never from `[[relationship]]` (A-06). Below the views, one entry per element with `id="el-<id>"`: name, description, path (or `none yet`), the roadmap rows that build it (links `progress.html#row-<id>`) and the state text. Remove the old planned-text test.

Unit tests on the real repository: the component view has one box per crate row (14 today, per the owner's answer to AC-09), an arrow `codegen -> validate`, none `codegen -> interp`, 10 arrows from `cli`, none from `site`; `validate`, `wasm`, `app` and `ide` are labelled planned, `cli` and `site` built; every box links to an entry that exists; each SVG has a `<title>` and a text list (NFR-04).

- Acceptance: AC-09, AC-10, AC-11, NFR-04
- Files: `crates/site/src/pages/architecture.rs`
- After: T15

### T18: Build the Flows page from the pipeline flow

Replace the planned stub of `crates/site/src/pages/flows.rs` (AC-12, AC-11, SITE-07). For each model flow (today `pipeline`): an ordered list of its steps; each step shows its name, its text, the element it runs in (link `architecture.html#el-<id>`), its roadmap rows (links `progress.html#row-<id>`) and its state text from `state::of` (built or planned, NFR-04). All text escaped. Remove the old planned-text test.

Unit tests on the real repository: steps prompt, graph, validate, interpret, compile, verify, evidence in that order; each links to Architecture; all planned today (their rows are not built).

- Acceptance: AC-12, AC-11
- Files: `crates/site/src/pages/flows.rs`
- After: T15

## Wave 10

### T19: Remove the unused planned_page function from the HTML shell

Fix the failing clippy gate (`cargo clippy --all-targets --locked -- -D warnings`: `planned_page` in `crates/site/src/html.rs` is never used). T17 and T18 replaced the planned stubs of the Architecture and Flows pages, so nothing calls `html::planned_page` any more (grep of crates/, README.md and docs/ finds only its definition). Delete the function and its doc comment; change nothing else in `html.rs` (`escape`, `page`, `NAV`, `STYLE` and the existing tests `nfr04_shell` and `nfr04_escapes_script` stay as they are). Do not add `#[allow(dead_code)]`. Check: all four project checks pass (`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `cargo deny check`).

- Acceptance: none
- Files: `crates/site/src/html.rs`
- After: T17, T18

## Wave 11

### T20: Read one-line flow-mapping front matter and renumber this work item's decisions to D-80..D-82

F-17: rename this work item's three decision files to the next free ids, leaving main's d-77-setup-scripts-..., d-78-doctor-and-setup-... and d-79-developer-scripts-... untouched: `d-77-work-item-outside-the-roadmap.md` -> `d-80-work-item-outside-the-roadmap.md` (id D-80), `d-78-twelfth-workspace-crate-site.md` -> `d-81-twelfth-workspace-crate-site.md` (id D-81), `d-79-logging-and-file-access-of-the-site-bina.md` -> `d-82-logging-and-file-access-of-the-site-bina.md` (id D-82). Change only the `id` value inside each; keep the rest of the line byte for byte. (A grep of crates/, README.md, architecture.md and docs/ finds no reference to these three files.)
F-16: in `crates/site/src/frontmatter.rs` `split`, when the front matter (between the two `---` lines) has exactly one non-empty line and it starts with `{` and ends with `}`, read it as a YAML flow mapping: strip the braces, split at top-level commas (a comma inside a '...' or "..." quoted value does not split; inside single quotes `''` is an escaped quote), split each item at its first `:` outside quotes, trim, and unquote the value (single-quoted: turn `''` into `'`). Keep the pairs in file order; the body and body line number are computed as today. The block form (`key: value` lines) behaves exactly as now. Do not add a crate (A-03).
Tests: in frontmatter.rs a unit test `ac05_flow_mapping_front_matter` with `{id: D-9, title: 'A, b: c', status: decided}` -> pairs id=D-9, title=`A, b: c`, status=decided, and one with an escaped `''`. In `crates/site/src/pages/document.rs` a test `ac05_real_decision_flow_mapping` that renders the real repository (root = CARGO_MANIFEST_DIR/../.., group Decisions `.factory9/decisions/*.md`, using the existing `ctx` helper of sources::tests) into a temp folder and asserts that `docs/factory9/decisions/d-80-work-item-outside-the-roadmap.html` has `<title>Work item outside the roadmap</title>` and an h1 with that text, that its front matter table has the row keys id, title, status, decision, decided_by and date (in that order), and that the page does not contain `{id`. Run all four checks.

- Acceptance: AC-05
- Files: `crates/site/src/frontmatter.rs`, `crates/site/src/pages/document.rs`, `.factory9/decisions/d-77-work-item-outside-the-roadmap.md`, `.factory9/decisions/d-80-work-item-outside-the-roadmap.md`, `.factory9/decisions/d-78-twelfth-workspace-crate-site.md`, `.factory9/decisions/d-81-twelfth-workspace-crate-site.md`, `.factory9/decisions/d-79-logging-and-file-access-of-the-site-bina.md`, `.factory9/decisions/d-82-logging-and-file-access-of-the-site-bina.md`
- After: T19

### T21: Keep model data schema and progress changes paths inside the repository

F-18 (THR-02). In `crates/site/src/model.rs` split the containment part out of `path_exists_inside` into one helper `pub(crate) fn stays_inside(path: &str) -> bool` (true when the path is relative and every component is `Component::Normal` or `CurDir`; the existing rule) and make `path_exists_inside` call it (`stays_inside(p) && root.join(p).exists()`), so there is one rule. In `model::check` add: for each `[[data]]` whose `schema` fails `stays_inside`, the error `data '<name>': path '<schema>' leaves the repository`; for `[progress] changes` failing it, `progress: path '<changes>' leaves the repository` (both on file `docs/architecture-model.toml`, no line, through the existing `e` closure). Errors are collected before anything is written, so the build exits 1. Also make the readers never touch such paths even though pages render before the error check: `pages/data.rs` `section` reads `root.join(&d.schema)` only when `model::stays_inside(&d.schema)` (otherwise it renders the planned text); `roadmap.rs` `row` sets `built` to `model::stays_inside(&progress.changes) && folder.is_dir()`. Tests in model.rs: `thr02_data_schema_absolute_path_is_refused` (`schema = "/etc/x.json"`), `thr02_data_schema_parent_path_is_refused` (`../../x.json`) asserting the exact error line `docs/architecture-model.toml: data '<name>': path '<p>' leaves the repository`, and `thr02_progress_changes_outside_is_refused` (`changes = "../c"`). In data.rs a test that a `../` schema next to the fixture root (create the file outside the fixture root) is not shown in the property table. Run all four checks.

- Acceptance: THR-02, AC-14
- Files: `crates/site/src/model.rs`, `crates/site/src/pages/data.rs`, `crates/site/src/roadmap.rs`
- After: T19

### T22: One fence-aware line reader in markdown for Overview, and AC-15 error-line tests

F-19: in `crates/site/src/markdown.rs` add `pub(crate) fn lines_outside_code(text: &str) -> Vec<(usize, &str, bool)>` (1-based line, line, inside-code flag; fence lines count as code) built on `fence_of` with the matching-character rule that `first_h1` uses today (a block opened by ``` closes only on ```, one opened by ~~~ only on ~~~). Rewrite `first_h1` on it. Expose `heading_of` as `pub(crate)`. In `crates/site/src/pages/overview.rs` delete `fenced`, use `markdown::lines_outside_code` in `parts`, and match section headings with `markdown::heading_of` (level and text) instead of `format!("{prefix}{text}")`; the cut boundaries (`next`) also use `heading_of` levels. Behaviour on today's README is unchanged. Tests: in markdown.rs a test that a `~~~` block holding a ``` line keeps the following `# H` inside code until the closing `~~~`; in overview.rs the same case for a `## Status` line inside such a block (not found, so `Status` is missing).
F-7 (AC-15): in overview.rs rename `four_parts_in_order_and_plan_absent` to `ac15_four_parts_in_order_and_plan_absent` and `each_missing_heading_is_named` to `ac15_each_missing_heading_is_named`, and add `ac15_missing_section_error_line`: write a README without `## People and systems` into a temp folder, call `render()` with `sources::tests::ctx`, assert `errs.into_sorted()` is exactly one error whose Display is `README.md: missing section 'People and systems'`, and assert `out.write_to(<temp site>)` returns 0 and writes no index.html. Run all four checks.

- Acceptance: AC-15, AC-05
- Files: `crates/site/src/markdown.rs`, `crates/site/src/pages/overview.rs`
- After: T19

## Wave 12

### T23: Remove the leftover allow(dead_code) lines and the unread Context.crates field

F-1, F-3, F-4. Delete every `#[allow(dead_code)]` and `#![allow(dead_code)]` in `crates/site/src/`: the five on `Context` fields in lib.rs (lines 31-41) and the module-level ones in markdown.rs, links.rs, sources.rs, state.rs, layers.rs, svg.rs, roadmap.rs and model.rs (with their 'used by the page builders of later tasks' comments). `crates/site/tests/common/mod.rs` keeps its `#![allow(dead_code)]` (helpers shared by several test binaries). With the allows gone, clippy reports only `field crates is never read` (lib.rs:35; checked on the merged tree): remove the `crates` field from `Context` and its initialiser in `build` (keep the local `crates` value, which `layers::check_crates` still uses), remove `crates: Vec::new()` from the test helper `sources::tests::ctx`, and in `pages/architecture.rs` test `real()` drop the `c.crates = crates` assignment and in `ac09_component_view_boxes_and_arrows` assert `boxes.len()` against `crate::layers::parse(&md).0.len()` and against 14 (the owner's AC-09 count). If the tasks of wave 11 left any other item unused, delete it rather than allowing it. Do not add any `allow`. Run all four checks.

- Acceptance: AC-09
- Files: `crates/site/src/lib.rs`, `crates/site/src/sources.rs`, `crates/site/src/pages/architecture.rs`, `crates/site/src/markdown.rs`, `crates/site/src/links.rs`, `crates/site/src/state.rs`, `crates/site/src/layers.rs`, `crates/site/src/svg.rs`, `crates/site/src/roadmap.rs`, `crates/site/src/model.rs`
- After: T20, T21, T22

## Wave 13

### T24: Keep a wrapped list item in one <li> in the Markdown renderer

QA send-back, AC-05 (medium finding). In `crates/site/src/markdown.rs`, `list` takes only the lines that `list_item` matches, so an indented continuation line ends the list and becomes a `<p>`. Change `list` so that a line after an item that is not blank, not a list item and starts with whitespace (spaces or a tab) is part of the open item's text, up to the next item, a blank line or a line that is not indented. The list stays open in between. Render each continuation line with `inline(text, its own line number, r)` and join it to the item text with one space, so a link on a continuation line still reports its own file line (AC-07). Nested items (`  - c`) keep working as today. Unit tests in markdown.rs, named `ac05_*`, from the spec's AC-05 example table: `- A ... and its` + `  acceptance criteria, built ...` gives one `<li>` inside one `<ul>`; `1. First step that wraps` + `   onto a second line` + `2. Second step` gives one `<ol>` with two `<li>`, the first holding "First step that wraps onto a second line"; `- item`, a blank line, `Paragraph` gives a `<ul>` with one item and then a `<p>`; a broken link on a continuation line is resolved with that line's number. Keep `ac05_lists_and_nesting` and `ac05_list_starting_with_a_deeper_item` passing unchanged.

- Acceptance: AC-05
- Files: `crates/site/src/markdown.rs`
- After: T23

### T25: Report a broken README link once when Overview also shows it

QA send-back, AC-07 (medium finding): a broken link inside a README section that Overview shows is reported by the README document page and again by Overview, so the summary counts 2 errors. `README.md` is always a source document (AC-04, `[sources]`), and `pages/document.rs` already reports its link errors with the right line. In `crates/site/src/pages/overview.rs`, `render_part` keeps resolving links through `links::resolve` (same hrefs, broken links still shown as text) but no longer copies those link errors into `errs`; a short comment says the README document page reports them. The `missing section` errors of Overview stay. Do not dedupe in `Errors` (two broken links on one line are two errors). Tests in overview.rs: `ac07_overview_broken_link_reported_once` builds a fixture (the existing `sources::tests::fixture` and `sources::tests::ctx` helpers, with group `README.md`) whose README has `[x](docs/missing.md)` inside "People and systems", runs `overview::render` and `document::render` on the same `Errors`, and asserts exactly one line `README.md:<line>: broken link 'docs/missing.md'` with the README's real line number; and the Overview HTML shows the text `x` with no href.

- Acceptance: AC-07
- Files: `crates/site/src/pages/overview.rs`
- After: T23

### T26: Reject a link or model path that leaves the repository through a symlink

QA send-back, AC-07 and THR-02 (low finding): `links::resolve` normalises paths only lexically, so `knowledge/outlink/secret.md`, where `knowledge/outlink` is a symlink to a folder outside, is accepted. One containment rule for all relative paths: in `crates/site/src/model.rs` make `path_exists_inside(root, path)` `pub(crate)` and canonical: it keeps the lexical `stays_inside` check, then canonicalises `root.join(path)` and `root`, and returns true only when the canonical path exists and starts with the canonical root (a failed canonicalize is false). `links::resolve` (signature unchanged) uses it instead of `repo_root.join(&path).exists()` for non-document targets; a source-document target is matched first as today. `roadmap.rs` (the `[progress] changes` folder probe) and `pages/data.rs` (the schema read) call `path_exists_inside` instead of `stays_inside` + a plain probe, so no read follows a symlink out of the root. Tests (`#[cfg(unix)]`, `std::os::unix::fs::symlink`, fixtures under `std::env::temp_dir()` named after the test and the process id, removed afterwards): in links.rs `thr02_symlink_out_of_root_is_broken` (`[o](outlink/secret.md)` on line 3 of `knowledge/k.md`, `knowledge/outlink` -> a temp folder outside the fixture root holding `secret.md`: no href, error `knowledge/k.md:3: broken link 'outlink/secret.md'`) and `ac07_symlink_inside_root_is_accepted` (`knowledge/inlink` -> the fixture's `adr/`, `adr/a.md` exists: href to the file in the checkout, no error); in model.rs a test that `path_exists_inside` is false for a symlinked folder outside and true for one inside. Keep `ac07_rows` passing.

- Acceptance: AC-07, THR-02
- Files: `crates/site/src/model.rs`, `crates/site/src/links.rs`, `crates/site/src/roadmap.rs`, `crates/site/src/pages/data.rs`
- After: T23

### T27: Name the extra argument after a help flag in the unknown-argument line

QA send-back, AC-19 (low finding). In `crates/site/src/main.rs` the argument check becomes: no argument: build; exactly one argument that is `-h` or `--help`: usage on stdout, exit 0; otherwise exit 2 with `site: unknown argument '<arg>'`, where `<arg>` is the first argument that is not `-h` or `--help`, or the second argument when every argument is a help flag. Tests in `crates/site/tests/binary.rs` (existing `run`, `stderr` and `TempDir` helpers): extend `ac19_help_with_extra_argument_is_unknown` to assert the stderr line `site: unknown argument 'x'` for `--help x`, and add cases `-h -h` -> `site: unknown argument '-h'` and `x --help` -> `site: unknown argument 'x'`, each exit 2. Keep `ac19_thr02_out_argument_is_unknown` (`--out x` names `--out`).

- Acceptance: AC-19
- Files: `crates/site/src/main.rs`, `crates/site/tests/binary.rs`
- After: T23

### T28: Give each SVG its own arrow marker id and check unique ids on the top pages

QA send-back, NFR-04 (low finding): architecture.html has three `<marker id="arrowhead">`. In `crates/site/src/svg.rs`, `diagram` takes the view id as a new first parameter and names its marker `arrowhead-<view id>` (escaped), and `arrow_svg` points `marker-end` at that id. Update the svg.rs unit tests that call `diagram` and add `nfr04_marker_id_per_view` (two diagrams with different view ids have different marker ids, and each `marker-end` names its own diagram's marker). In `crates/site/src/pages/architecture.rs` the only caller, `view_section`, passes `v.id` (view ids are unique by the AC-08 check). In `crates/site/tests/gate.rs` extend `nfr04_top_pages`: on each top page every `id="..."` value occurs once (a scan of the page text; the existing `attrs` helper may be reused). Today only the marker id repeats on the built top pages.

- Acceptance: NFR-04, AC-10
- Files: `crates/site/src/svg.rs`, `crates/site/src/pages/architecture.rs`, `crates/site/tests/gate.rs`
- After: T23
