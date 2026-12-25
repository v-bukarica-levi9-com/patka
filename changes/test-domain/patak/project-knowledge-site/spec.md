# Spec: presentation site of the project knowledge base

## Summary

A person who opens this repository today has to read about 145 Markdown files (README, architecture, system spec, 30 roadmap rows, 76 decisions, ADRs, capabilities, glossary, knowledge) to learn what the project is, how it is built and how far it has got. This work item adds one command, `cargo run --locked -p site`. It builds a static site in `target/site/` from those files and from one new architecture model file, `docs/architecture-model.toml`. The site opens from `file://` with no server and no network. It has six pages: Overview, Architecture, Flows, Data, Progress and Documents. The command fails, and names the file, when the model or a document link is broken. A test builds the site from the real repository, so `cargo test --locked` catches a stale source.

- **QA send-back**: this revision changes the spec where it was wrong or unclear and keeps it where the code is wrong.
  - Spec corrected: AC-09 now says 14 crate rows and 14 boxes, as the owner answered the planner's question. AC-09 and AC-11 now name the model's two containers, `workspace` (row 001) and `ide` (row 021). On today's repository `workspace`, `cli` and `site` are built. A-14 says that the mockup's site header and heading texts are only examples.
  - Spec kept, criterion stated more clearly, code to change: wrapped list items stay one item (AC-05); one broken link gives one error line even when Overview also shows the text (AC-07); `--help x` names `x` (AC-19); ids are unique in a page (NFR-04); a link through a symlink that leaves the repository is broken (AC-07, THR-02).
- **Decisions needed**: none open. The defaults are written as assumptions. The main ones are the new crate `crates/site` (A-01, a deviation from D-31), how a roadmap row's state is worked out (A-05), no new third-party crate (A-03), and the split between a library function that takes the output folder and a binary that fixes it (A-07).
- **Risks**: a hand-written Markdown renderer covers only the subset the documents use (A-04). If a later document uses more, the unsupported syntax shows as plain text, never as an error. Hand-drawn diagram layout can look crowded (A-08).
- **Roadmap**: this work item is not a roadmap row and builds no system spec criterion (see Deviations).
- **Dependencies**: no other work item, outside system or person is needed before the build starts. It reads only files that are already in the repository. It needs no new crate from crates.io (A-03).
- **Data, security, privacy**: no stored data, no personal data and no secrets. The input is repository files and the output is local HTML. The threats come from document text that reaches the browser and from paths in the documents. THR-01 and THR-02 cover them.
- **Size and slices**: the whole change is too large for one small pull request, so it is built as two pull requests, in this order. Each is tested and can be merged on its own.
  1. **Slice 1, built first** (the narrower part): the `site` crate with its library and binary, the Markdown renderer, Documents with search, document pages, the link check, Progress, Overview, the `[sources]` and `[progress]` parts of the model file, README, the layering and member-count changes, and the gate test. ACs: AC-01 to AC-07, AC-13, AC-15 to AC-19. Also NFR-01 to NFR-04 for these pages, THR-01 and THR-02. After slice 1, `architecture.html`, `flows.html` and `data.html` already exist (AC-01) and each shows only its heading, the navigation and the text "Planned: this page comes with the architecture model." The generator says "planned" here too, never "built".
  2. **Slice 2**: the element, relationship, view, flow and data parts of the model, the model checks, and the Architecture, Flows and Data pages. ACs: AC-08 to AC-12 and AC-14. NFR-04 applies to the SVG diagrams.

## User stories

- **US-1 (P1)**: As a new developer or agent, I want to open one local site and read every project document there, with search by title, so that I can find the document I need without searching the file tree.
- **US-2 (P1)**: As a reviewer or client contact, I want to see which of the 30 work items are built and which are planned, with their dependencies, so that I know how far the project has got.
- **US-3 (P2)**: As a developer, I want clickable C4 diagrams (context, containers, components) and the main pipeline step by step, so that I understand the parts and how a request moves through them.
- **US-4 (P2)**: As a maintainer, I want the build to fail when the model or a document link is broken, so that the site never goes stale without anyone noticing.
- **US-5 (P3)**: As a reader, I want the graph schema, the contract and the evidence manifest on one Data page, with the planned ones marked as planned.

## Acceptance criteria

- **AC-01** (check: unit): Given a clean checkout with the pinned toolchain, when `cargo run --locked -p site` runs from the repository root, then it exits 0 and writes `target/site/index.html` (Overview), `architecture.html`, `flows.html`, `data.html`, `progress.html`, `documents.html` and one page per document under `target/site/docs/`. The binary writes only under `<repository root>/target/site/`, which `/target` in `.gitignore` already keeps out of git. One integration test runs the built binary (`CARGO_BIN_EXE_site`) with the repository root as its working folder. It is the only test that writes to `target/site/`. Proves SITE-01.
- **AC-02** (check: unit): Given a generated site, when every `.html` and `.js` file in it is scanned, then:
  - no `src` or `href` of a `script`, `link`, `img` or `iframe` element starts with `http:`, `https:` or `//`;
  - the emitted JavaScript calls neither `fetch` nor `XMLHttpRequest` nor `import(`;
  - every relative `href` or `src` points to a file that exists in the output folder, or to a repository file (see AC-07).

  Proves SITE-02.
- **AC-03** (check: manual): Given the site that `cargo run --locked -p site` built, when a person opens each of the six top pages and two document pages from `file://` in the current Firefox and Chromium with the network turned off and the developer console open (manual check "site console"), then every page shows its content, the console shows 0 errors, and the search on Documents filters the list. Proves SITE-02.
- **AC-04** (check: unit): Given the source list (`README.md`, `architecture.md`, `glossary.md`, `.factory9/system-spec.md`, `.factory9/roadmap/*.md`, `.factory9/decisions/*.md`, `adr/*.md`, `capabilities/**/*.md`, `knowledge/**/*.md`), when the site is built, then Documents lists each Markdown file of those sources exactly once, grouped by source, with a link to its page, and lists no other file. A test compares the list with a walk of the same folders. Proves SITE-03.
- **AC-05** (check: unit): Given a document, when its page is built, then:
  - its title is the first level-1 heading (`# `) after any front matter, else the front matter `title`, else the file name without `.md`;
  - the front matter (between the first two `---` lines) is shown as a key and value table above the text;
  - headings, paragraphs, lists, tables, fenced code blocks, inline code, emphasis and links are rendered as HTML, and a `mermaid` block is shown as code;
  - a list item that wraps over more lines stays one `<li>`: the lines after it that are indented, up to the next item, a blank line or a line that is not indented, are part of that item's text, and the list does not close in between.

  Proves SITE-03.
- **AC-06** (check: unit): Given the Documents page, when a reader types into the search field, then the list shows only the documents whose title contains the text, ignoring case. An empty field shows all documents, and a search with no match shows "No document matches". With JavaScript turned off, the full list is shown. Proves SITE-03.
- **AC-07** (check: unit): Given a relative Markdown link `[text](path)` or `[text](path#anchor)` in a document, when the site is built, then:
  - a link to another source document points to that document's page;
  - a link to another existing repository file points to that file in the checkout;
  - a link to a file that does not exist, or one whose path resolves outside the repository root, makes the build write `<file>:<line>: broken link '<path>'` to stderr, and the command exits 1. "Resolves outside" also covers a path that goes through a symlink to a place outside the root: the check compares the canonical path with the canonical repository root;
  - each broken link gives exactly one error line and counts as one error in the summary, also when the same source text is shown on more than one page (a README section on both Overview and the README document page);
  - a link that starts with `http:`, `https:` or `mailto:` is kept as it is and not checked.

  Proves SITE-04.
- **AC-08** (check: unit): Given `docs/architecture-model.toml`, when it is loaded, then each of these errors makes the command exit 1, with one stderr line per error that names the file and the element, relationship, view or flow:
  - a relationship whose `from` or `to` is not an element id;
  - a duplicate id;
  - a view or flow step that names an unknown element;
  - an element `path` that does not exist in the repository;
  - an element `rows` entry that is not a roadmap row id;
  - a TOML syntax error (the line names its line number).

  Every error is reported, not only the first. Proves SITE-04.
- **AC-09** (check: unit): Given the Layer rules table of `architecture.md`, when the Architecture page is built, then the component view takes its boxes and arrows from that table:
  - **Crate rows.** A crate row is a row whose Folders cell is one path under `crates/`. Today these are 14 rows: the 11 crate folders, the planned `wasm` and `app` (no folder yet), and `site`. So the component view has 14 boxes. Every crate row, planned or not, has one model element whose `id` is the crate's folder name (`wasm` for `crates/wasm/`), and the view draws one box for it. The element's `path` is set only while the folder exists (AC-08). A crate row with no element of that id, or a model element whose `path` is under `crates/` with no crate row, makes the command exit 1 and names `architecture.md` and the crate.
  - **Arrows.** The view draws one "may use" arrow per crate named in a crate row's "May use" column. "nothing in the workspace" gives no arrow. "every crate above" in the `cli` row means every crate row above it. "every core crate above" in the `app` row means the rows Model to Agent. The text after `;` (`never cli`) adds no arrow.
  - **IDE rows.** Rows whose folder starts with `ide/` are not crates. They are skipped in the component view and need no model element of their own.
  - **Containers.** The model has two container elements. `workspace` is the Cargo workspace (`path = "crates/"`, `rows = ["001"]`), and the crate elements are its components: its box on the container view links to the component view. `ide` is the desktop IDE (`rows = ["021"]`), planned while row 021 is not built.

  Proves SITE-05.
- **AC-10** (check: unit): Given the model, when the Architecture page is built, then it shows a context view, a container view and a component view as inline SVG. Each element box links to that element's entry on the page, which shows the name, description, path, the roadmap rows that build it and the state. A container box that has a component view links to that view. Proves SITE-05.
- **AC-11** (check: unit): Given an element or a flow step of kind container or component, or a flow step, when it is drawn, then its state follows these rules:
  - with a non-empty `rows`, it is "built" when every row is built by the rule of AC-13, else "planned";
  - with no `rows`, it is "built" when its `path` exists, else "planned".

  A "planned" element is drawn with a dashed border and labelled "planned" in text. Elements of kind person, system or external have no state. On today's repository exactly three elements are built: the container `workspace` and the component `cli` (both `rows = ["001"]`, and row 001 is built), and the component `site` (no rows, its path exists). Every other container and component is planned. `crates/validate/` is planned although its stub folder exists. Proves SITE-06.
- **AC-12** (check: unit): Given the model's flow `pipeline`, when the Flows page is built, then it lists the steps prompt, graph, validate, interpret, compile, verify and evidence in that order. Each step shows its text, the element it runs in (linked to Architecture), the roadmap rows that build it, and its built or planned state. Proves SITE-07.
- **AC-13** (check: unit): Given `.factory9/roadmap/*.md`, when the Progress page is built, then it lists every row in id order with its id, feature, intent, `depends_on` (each a link to that row), acceptance criteria and state:
  - the state is "built" when the folder `changes/test-domain/patak/<id>-<feature>/` exists, else "planned";
  - the page shows "Built: B of N". On today's repository it shows 30 rows, row 001 built, and "Built: 1 of 30";
  - a row file without `id` or `feature` in its front matter, or a `depends_on` id that is not a row, makes the command exit 1 and names the file.

  Proves SITE-08.
- **AC-14** (check: unit): Given the Data page, when it is built, then it has one section each, as the model names them, for the graph (`schemas/graph-0.1.schema.json`, row 002), the contract (`schemas/contract-0.1.schema.json`, row 007) and the evidence manifest (`schemas/manifest-0.1.schema.json`, row 012):
  - when the schema file exists, the section shows a table of its top-level properties (name, type, required);
  - when it does not exist, the section shows "planned", the row that builds it, and a link to the README section that describes the format;
  - a list of every file in `schemas/` follows the three sections.

  On today's repository all three sections are planned. Proves SITE-09.
- **AC-15** (check: unit): Given `README.md`, when Overview is built, then it shows these parts of the README:
  - the text before the first `## ` heading (purpose);
  - the section "People and systems" (users);
  - "The language" up to its first `### ` (the language in short);
  - "Status" up to "### The plan" (current status).

  Then come "Built: B of N" from AC-13 and links to the other five pages. A missing heading makes the command exit 1 with `README.md: missing section '<heading>'`. Proves SITE-10.
- **AC-16** (check: unit): Given the real repository, when `cargo test --locked` runs, then a test calls the library function `site::build(repo_root, out_dir)` twice. Each call gets its own fresh output folder under `std::env::temp_dir()`, named after the test and the process id and removed afterwards. The test fails, showing every error line, if either call reports an error. It also fails if the two folders differ in any byte. So the gates fail on a broken link or model, and the output is shown to be deterministic. This test does not use `target/site/` (A-07). Proves SITE-04, SITE-11.
- **AC-17** (check: unit): Given the new crate `crates/site`, when the gates run, then:
  - the layering test passes with a new row "Site generator | `crates/site/` | nothing in the workspace" after the `app` row in the Layer rules table of `architecture.md`, and with `("site", &[])` in `RULES` of `crates/cli/tests/layering.rs`;
  - the workspace member test in `crates/cli/tests/repo_files.rs` expects the 12 crates;
  - `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo deny check` cover the crate;
  - `Cargo.lock` gets the new crate entry and no new third-party crate.

  Proves WS-01, WS-02.
- **AC-18** (check: unit): Given `README.md`, when a test reads it, then it has a section "Project site" that shows `cargo run --locked -p site` and says to open `target/site/index.html` in a browser. "More documents" names the site. Proves SITE-01.
- **AC-19** (check: unit): Given the binary `site`, when it runs, then:
  - with exactly one argument, `-h` or `--help`, it prints its usage on stdout and exits 0;
  - with any other arguments it exits 2 with one stderr line `site: unknown argument '<arg>'`. `<arg>` is the first argument that is not `-h` or `--help`; when every argument is a help flag (`-h -h`), it is the second one;
  - when its working folder has no `Cargo.toml` or no `.factory9/roadmap/`, it exits 2 with `site: run from the repository root`;
  - when it cannot write under `target/site/`, it exits 2 with one line that names the path;
  - every run ends with one stderr summary line: `site: wrote <P> pages to target/site` on success, or `site: <E> errors` on exit 1.

  The output folder of the binary comes from no argument and no document: it is always `<working folder>/target/site`. Proves SITE-11.

## Rules

None. The site is a pure function of the repository files, and AC-16 checks that its output is deterministic.

## Screens

### Overview
- States: filled, missing README section (the build fails, no page)
- Shows: AC-15, AC-13

### Architecture
- States: filled, element planned, element built, planned page (after slice 1 only)
- Shows: AC-09, AC-10, AC-11

### Flows
- States: filled, step planned, step built, planned page (after slice 1 only)
- Shows: AC-12, AC-11

### Data
- States: schema present, schema planned, planned page (after slice 1 only)
- Shows: AC-14

### Progress
- States: filled
- Shows: AC-13

### Documents
- States: filled, filtered, no match, JavaScript off
- Shows: AC-04, AC-06, AC-03

### Document page
- States: with front matter, without front matter, empty document
- Shows: AC-05, AC-07

## Examples

**AC-01 / AC-19: the command**

| Start | Action | Result |
|---|---|---|
| Clean checkout, working folder the repository root | `cargo run --locked -p site` | exit 0; `target/site/index.html` exists; last stderr line `site: wrote <P> pages to target/site` |
| `target/site/` already holds an old page `docs/old.html` | run again | exit 0; `docs/old.html` is gone (the folder is replaced) |
| Clean checkout | `cargo run --locked -p site -- --out x` | exit 2; stderr `site: unknown argument '--out'` |
| Clean checkout | `cargo run --locked -p site -- --help` | usage on stdout, exit 0 |
| Clean checkout | `cargo run --locked -p site -- --help x` | exit 2; stderr `site: unknown argument 'x'` (today: names `--help`) |
| Clean checkout | `cargo run --locked -p site -- -h -h` | exit 2; stderr `site: unknown argument '-h'` |
| Working folder `crates/` | `cargo run --locked -p site` | exit 2; stderr `site: run from the repository root` |
| `git status` after a run | - | clean (the output is under the ignored `target/`) |

**AC-16: the gate test**

| Start | Action | Result |
|---|---|---|
| Today's repository | `cargo test --locked -p site` | the test passes; `target/site/` is not touched by it; its two temporary folders are removed |
| `README.md` has a link to `docs/missing.md` on line 12 | `cargo test --locked` | the test fails and shows `README.md:12: broken link 'docs/missing.md'` |
| A generator change that writes a map in hash order | `cargo test --locked` | the test fails and names the first file that differs between the two runs |

**AC-04 / AC-05: documents and titles**

| File | Title shown | Listed? |
|---|---|---|
| `adr/use-rust.md` (starts `# Use Rust for the toolchain core and the CLI`) | Use Rust for the toolchain core and the CLI | yes, under "ADRs" |
| `.factory9/decisions/d-31-code-layout-and-layers.md` (front matter `title`, then `# D-31 Foundation: code layout and layers`) | D-31 Foundation: code layout and layers | yes, under "Decisions" |
| A file `knowledge/x.md` with no `#` heading and no `title` | x | yes, under "Knowledge" |
| `docs/diagnostics.md`, `AGENTS.md`, `changes/**` | - | no (not in the source list, A-02) |
| Empty file `adr/empty.md` | empty | yes; the page shows "This document is empty." |

**AC-05: a wrapped list item**

| Source lines | Page | Today |
|---|---|---|
| `- A work item is one planned unit of work ... and its` then `  acceptance criteria, built and reviewed on its own.` (README.md lines 20-21) | one `<li>` with the whole sentence, inside one `<ul>` | the `<li>` ends after "and its", `</ul>` closes, and "acceptance criteria ..." is a `<p>` |
| `1. First step that wraps` then `   onto a second line` then `2. Second step` | one `<ol>` with two `<li>`; the first holds "First step that wraps onto a second line" | the list is split in two |
| `- item` then a blank line then `Paragraph` | a `<ul>` with one item, then a `<p>` | same |

**AC-06: search** (titles: "Use Rust for the toolchain core and the CLI", "D-31 Foundation: code layout and layers", "Glossary")

| Typed | List shows |
|---|---|
| (empty) | all 3 |
| `rust` | Use Rust for the toolchain core and the CLI |
| `FOUNDATION` | D-31 Foundation: code layout and layers |
| `zzz` | "No document matches" |
| `<b>` | "No document matches"; the text is not read as HTML |

**AC-07: links** (in `README.md`, line 12)

| Link | Result |
|---|---|
| `[arch](architecture.md)` | links to the document page `docs/architecture.html` (not the top page `architecture.html`) |
| `[adr](adr/use-rust.md#decision)` | links to that document's page, anchor `decision` |
| `[d](docs/diagnostics.md)` (exists, not a source) | links to `../docs/diagnostics.md` in the checkout |
| `[x](docs/missing.md)` | exit 1; `README.md:12: broken link 'docs/missing.md'` |
| `[x](../../etc/passwd)` | exit 1; `README.md:12: broken link '../../etc/passwd'` |
| `[x](docs/missing.md)` on README line 12, inside "People and systems" (also shown on Overview) | exit 1; the line `README.md:12: broken link 'docs/missing.md'` once, then `site: 1 errors` (today: the line twice and `site: 2 errors`) |
| `[o](outlink/secret.md)` in `knowledge/k.md` line 3, where `knowledge/outlink` is a committed symlink to `/tmp/outside` | exit 1; `knowledge/k.md:3: broken link 'outlink/secret.md'` (today: accepted as a link) |
| `[o](inlink/a.md)` in `knowledge/k.md`, where `knowledge/inlink` is a symlink to `adr/` inside the repository and `adr/a.md` exists | accepted; links to the file in the checkout |
| `[w](https://aka.ms/vs/stable/vs_buildtools.exe)` | kept, not checked |
| `[j](javascript:alert(1))` | rendered as plain text, no link (THR-01) |

**AC-08: model errors** (`docs/architecture-model.toml`)

| Model | Result |
|---|---|
| Valid | exit 0 |
| relationship `from = "cli"`, `to = "valdate"` | exit 1; `docs/architecture-model.toml: relationship cli -> valdate: unknown element 'valdate'` |
| two elements with `id = "model"` | exit 1; `... duplicate element id 'model'` |
| element `path = "crates/foo/"` (missing) | exit 1; `... element 'foo': path 'crates/foo/' does not exist` |
| element `rows = ["031"]` | exit 1; `... element 'x': unknown roadmap row '031'` |
| both a bad relationship and a duplicate id | exit 1; two error lines, then `site: 2 errors` |
| Missing model file | exit 1; `docs/architecture-model.toml: not found` |

**AC-09: Layer rules table and model**

| Situation | Result |
|---|---|
| Today's table (14 crate rows, with `wasm` and `app` without folders, and 7 `ide/` rows), a model element per crate row, and the containers `workspace` and `ide` | exit 0; the component view has 14 boxes, an arrow `codegen -> validate` and none `codegen -> interp`; no `ide/` box |
| The `cli` row "every crate above" | 10 arrows from `cli`: model, validate, render, interp, contract, codegen, testgen, verify, evidence, agent |
| The `app` row "every core crate above; never `cli`" | 10 arrows from `app` to the same 10 crates; none to `cli` or `wasm` |
| The `site` row "nothing in the workspace" | a `site` box with no arrow |
| The model has no element for `crates/wasm/` | exit 1; `architecture.md: crate 'wasm' has no element in docs/architecture-model.toml` |
| A row `ide/src/state/` with no model element | no error; the row is not drawn in the component view |
| The model has an element with `path = "crates/foo/"` and the table has no such row | exit 1; `architecture.md: crate 'foo' has no row in the Layer rules table` |

**AC-11 / AC-13: state**

| Element or row | `rows` | Change folder or path exists? | After this work item |
|---|---|---|---|
| Row 001 workspace-foundation | - | `changes/test-domain/patak/001-workspace-foundation/` yes | built |
| Row 003 validator | - | no | planned |
| Element `validate` (`crates/validate/`) | `["003"]` | row folder no | planned (the stub exists, but the row is not built) |
| Element `cli` | `["001"]` | row folder yes | built |
| Element `app` (no `path` while `crates/app/` does not exist) | `["024"]` | no | planned |
| Element `site` (`crates/site/`) | none | path yes | built |
| Container `workspace` (`crates/`) | `["001"]` | row folder yes | built |
| Container `ide` | `["021"]` | no | planned |
| Element `wasm` (no `path` while `crates/wasm/` does not exist) | the rows the model names | no | planned |
| Component with no `rows` and no `path` | none | - | planned |
| Person `developer` | - | - | no state shown |

**AC-13: Progress**

| Input | Result |
|---|---|
| Today's 30 row files | 30 rows, 001 to 030; "Built: 1 of 30"; row 009 shows depends_on 003, 006, 010 as links |
| A row file whose `depends_on` contains `"099"` | exit 1; `.factory9/roadmap/<file>.md: depends_on '099' is not a row` |
| A row file without `feature` | exit 1; the file is named |

**AC-14: Data**

| `schemas/` | Graph section | Contract | Manifest |
|---|---|---|---|
| Today (`cli-output-0.1.schema.json`, `cli/version-0.1.schema.json`) | planned, row 002, link to README "The graph file" | planned, row 007, link to "The behaviour contract" | planned, row 012, link to "Statuses and checks" |
| `graph-0.1.schema.json` added with top-level `schemaVersion` (required), `version`, `functions` (required) | table: `schemaVersion` string yes; `version` integer no; `functions` array yes | planned | planned |

## Non-functional requirements

- **NFR-01**: Once the generator is compiled, generating the site for today's repository (about 145 documents) takes under 10 s in the Dev Container on Linux ARM64. Check: the named manual check "site timing", in which a person runs `time target/debug/site` from the repository root after `cargo build --locked -p site` and records the real time in the pull request. The AC-16 test also fails above 60 s, a limit set far above the target so that a slow shared machine does not make it fail.
- **NFR-02**: The site has no network dependency. It contains no absolute `http:`, `https:` or `//` resource URL and no runtime file loading (`fetch`, `XMLHttpRequest`, `import(`). Search data is inlined into the page. Check: the AC-02 scan.
- **NFR-03**: The output is deterministic: two runs on the same sources give byte-identical files, with no timestamps, random ids or hash-map order. Check: the AC-16 test.
- **NFR-04**: Every page has a `lang="en"` attribute, one `h1`, a navigation list of the six pages, and no `id` value used twice. Each SVG on a page therefore has its own arrow marker id, for example `arrowhead-components`, where today all three use `arrowhead`. Every SVG diagram has a `title` and a text list of its elements and arrows next to it. Built and planned are told apart by a text label, not only by colour or a dashed line. Check: a unit test on the generated HTML of each top page.

## Threats

- **THR-01**: a contributor puts raw HTML, `<script>`, an `on*=` attribute or a `javascript:` link into a Markdown file, and the code runs in the reader's browser when they open the site → all document text, titles, front matter values and model text are HTML-escaped, raw HTML in Markdown is shown as text, and only relative paths and `http:`, `https:` and `mailto:` links become `href` (ASVS V1, V3; A05). (check: a unit test with a document that holds `<script>alert(1)</script>`, `<img onerror=x>` and `[j](javascript:x)` asserts that the page has no `<script` from the document, no `onerror=` and no `javascript:` href)
- **THR-02**: a document or model path such as `../../etc/passwd`, or an absolute path, makes the generator read or link files outside the repository, or write outside its output folder → every relative path is resolved against the repository root and rejected as broken when it leaves the root. This also applies when it leaves through a symlink: the canonical path must start with the canonical root. `site::build` writes only under the `out_dir` it is given. The binary always passes `<working folder>/target/site` and takes no path from arguments or documents (ASVS V5; A01). (check: the AC-07 examples `../../etc/passwd` and the `outlink` symlink exit 1; a unit test asserts that every path `site::build` writes starts with its `out_dir`; the AC-19 example `--out x` exits 2)

## AC coverage

Roadmap row: none.

The system spec has no acceptance criterion for this work item. It is outside the 30 roadmap rows (see Deviations).

## Deviations

- **Outside the roadmap**: the roadmap holds the 30 product rows (001 to 030). This work item is a developer tool that no row plans. It changes no row and no system spec criterion.
- **D-31, system spec 5.0, Layer rules**: the crate list gets a twelfth crate, `site`, the site generator. It uses nothing in the workspace (A-01). The "Code structure" and "Layer rules" sections of the architecture gain a row, and WS-01 changes.
- **Patterns, Logging and Data access**: the `site` binary writes plain text lines to stderr, not `tracing` events with `model::events` names, and it reads and writes files itself. It is a developer tool outside the product, and depending on `model` only for event names would tie it to the product layers.

## Capability changes

### project-site

New capability `capabilities/project-site/spec.md`.

**Added**:
- **SITE-01**: `cargo run --locked -p site` from the repository root builds a static site in `target/site/`, replacing that folder, from the repository's files and the architecture model `docs/architecture-model.toml`. The generator holds no project content of its own. `README.md` names the command and says to open `target/site/index.html`.
- **SITE-02**: The site works from `file://` with no server and no network. No page or script loads a resource from an absolute URL or loads a file at run time, and every relative link points to a file that exists.
- **SITE-03**: The Documents page lists every Markdown file of `README.md`, `architecture.md`, `glossary.md`, `.factory9/system-spec.md`, `.factory9/roadmap/`, `.factory9/decisions/`, `adr/`, `capabilities/` and `knowledge/` once, by title, with a search by title that ignores case. Each document has its own page.
- **SITE-04**: A broken relative document link, a link that leaves the repository, or an inconsistent architecture model (unknown or duplicate id, missing path, unknown roadmap row, TOML error) makes the command exit 1, with one stderr line per error that names the file; an error is reported once, however many pages show its source text. A test in `cargo test --locked` builds the site from the real repository into a temporary folder.
- **SITE-05**: The Architecture page shows the C4 context, container and component views of the model as clickable inline SVG. The boxes and arrows of the component view are the crate rows (folders under `crates/`) of the Layer rules table of `architecture.md`. A crate missing from either the table or the model fails the build. The `ide/` rows are not drawn as components.
- **SITE-06**: A container, component or flow step with roadmap rows is shown as built only when every row it names is built. One without rows is built when its path exists. Otherwise it is shown as planned, with a text label.
- **SITE-07**: The Flows page shows the main pipeline (prompt, graph, validate, interpret, compile, verify, evidence) step by step from the model.
- **SITE-08**: The Progress page lists every roadmap row with id, feature, intent, dependencies, acceptance criteria and state. A row is built when `changes/test-domain/patak/<id>-<feature>/` exists, else planned.
- **SITE-09**: The Data page shows the graph schema, the contract and the evidence manifest from their schema files when they exist, and as planned, with their row, when they do not.
- **SITE-10**: The Overview page shows the README's purpose, "People and systems", "The language" and "Status" sections and the built count.
- **SITE-11**: The library function `site::build(repo_root, out_dir)` writes only under `out_dir`, and its output is byte-identical for the same sources. The binary takes no path argument, always writes to `target/site/`, exits 0 on success, 1 on source errors (all reported) and 2 on a usage or write error, and ends with one summary line on stderr.

**Modified**: none

**Removed**: none

### workspace

**Added**: none

**Modified**:
- **WS-01**: The Rust code is one Cargo workspace with the crates `model`, `validate`, `render`, `interp`, `codegen`, `contract`, `testgen`, `verify`, `evidence`, `agent`, `cli` and `site` under `crates/`. It builds with `cargo build --locked --workspace`. `site` is the project-site generator and uses no other workspace crate.

**Removed**: none

## Human checkpoints

- Before each slice merges: a person runs the manual checks "site console" (AC-03) in Firefox and Chromium and "site timing" (NFR-01), and records the results in the pull request.
- Before slice 2 merges: the owner checks that the model's elements, flows and built or planned states match `architecture.md` and the README Status.

## Out of scope

- Hosting or publishing the site, CI jobs that publish it, and editing content in the browser.
- Mining source code with AI, and generating the model from the code.
- Full-text search (search covers titles only), and rendering Mermaid blocks as diagrams (they are shown as code).
- Documents outside the source list: `docs/`, `AGENTS.md`, `changes/`, `.factory9/intake-review.md` and `Algorithm_Language_Project_Specification.md` (A-02).
- Drawing the IDE folders (`ide/src/...`) as components. The IDE is one planned container.
- A command-line option for the output folder.
- Changing any roadmap row, decision or system spec text.

## Sources

- Work item text (this task).
- `/workspace/README.md` (sections Status, The plan, Run it locally, Run the tests, More documents).
- `/workspace/architecture.md` (Code structure, Layer rules including the `ide/` rows and the enforcement note, Patterns).
- `/specs/.factory9/system-spec.md` section 5.0; `/specs/.factory9/roadmap/001-030` front matter.
- `/specs/.factory9/decisions/d-31-code-layout-and-layers.md`, `d-38-tests-and-build.md`, `d-52-document-format-and-work-item-shape.md`, `d-60-browser-support-and-accessibility.md`.
- `/specs/capabilities/workspace/spec.md`, `/specs/capabilities/cli-output/spec.md`.
- `/workspace/AGENTS.md`; `/workspace/crates/cli/tests/layering.rs` (`RULES`, `CORE`), `repo_files.rs` (`CRATES`, member count 11), `common/mod.rs`; `/workspace/Cargo.lock` (has `serde`, `toml`, no `tempfile`), `deny.toml`, `.gitignore`.
- Spec readiness of the previous version of this spec (`/factory-work-item/spec-readiness.json`).
- The QA report (`/factory-work-item/qa.json`), the planner's question and the owner's answer on AC-09 (`/factory-work-item/questions/plan.json`), the plan's container note (`/factory-work-item/plan.md`) and `/workspace/docs/architecture-model.toml` (containers `workspace` and `ide`).

## Assumptions

- **A-01**: The generator is a new workspace crate `crates/site`, with a library (`site::build`) and a binary `site`, and the Layer rules row "uses nothing in the workspace". It is not a separate workspace under `tools/`. Why: as a workspace member, the four gates, `Cargo.lock` and `cargo deny` cover it with no new command, and the work item asks the plan to say how the checks cover a place outside `crates/`.
- **A-02**: The Documents source list is exactly the one the work item names. `docs/`, `AGENTS.md`, `changes/`, the intake review and the requirements file are not pages, and a link to them opens the file in the checkout. The list sits in `docs/architecture-model.toml` under `[sources]`, so adding a folder later needs no code change. Why: the work item's list.
- **A-03**: No new third-party crate. The generator uses `serde` and `toml` (already in `Cargo.lock`) and `std`. Tests make temporary folders with `std::env::temp_dir()`, because `tempfile` is not locked. Why: AGENTS.md says that the sandbox has no network and that versions must come from the repository.
- **A-04**: A small renderer in `crates/site` renders the Markdown. It covers the syntax the sources use today (AC-05), and anything else is shown as plain text. Why: A-03.
- **A-05**: A roadmap row's state comes from the existence of its change folder `changes/test-domain/patak/<id>-<feature>/`, which a work item leaves when it merges. The folder path is set in the model under `[progress]`. The only states are "built" and "planned", because the repository holds no "in progress" state. Why: the roadmap files have no state field, and today only row 001 has a folder, which matches the README's "Only the foundation is built".
- **A-06**: The model is TOML at `docs/architecture-model.toml`, with these tables:
  - `[[element]]`: `id`, `name`, `kind` (person, system, external, container or component), `parent`, `description`, and optional `path` and `rows`;
  - `[[relationship]]`: `from`, `to`, `label`;
  - `[[view]]`: `id`, `title`, `kind` (context, container or component), `elements`;
  - `[[flow]]` with `[[flow.step]]`: `name`, `element`, `text`, `rows`;
  - `[[data]]`: `name`, `schema`, `row`, `readme_section`;
  - `[sources]` and `[progress]`.

  The component view's arrows come from `architecture.md` (AC-09), not from `[[relationship]]`. Why: `toml` is already locked, TOML is the repository's config format (`rust-toolchain.toml`, `deny.toml`), and the layer table must stay the single source of the crate dependencies.
- **A-07**: The output folder is an argument of the library function `site::build(repo_root, out_dir)`. The binary has no option for it and always passes `<working folder>/target/site`, which it replaces on each run. Tests call the library with temporary folders (AC-16). Only the AC-01 test runs the binary, and it is the only test that writes `target/site/`. Why: `/target` is already ignored, so the output is never committed. A fixed binary path keeps THR-02 simple, and tests that share no folder cannot collide.
- **A-08**: The diagrams use a simple deterministic layout: the elements of a view in rows by `kind` and then id, with straight arrows. There is no layout library and no Mermaid. Why: A-03 and NFR-03.
- **A-09**: Look: one shared inline stylesheet, system fonts, and a top navigation bar that lists the six pages. Why: no project UI exists for the site to follow, and D-60's keyboard and WCAG direction applies (NFR-04).
- **A-10**: Exit codes are 0 for success, 1 for source errors and 2 for a usage or write error. Errors are plain stderr lines `<file>[:<line>]: <message>`, sorted by file and then line. Why: this follows the `alg` CLI's split between "FAIL" (1) and usage (2) in CLI-OUT-02, without its JSON envelope, because a person reads this tool's output.
- **A-11**: The site and the spec use the README's words: "work item", "roadmap row", "element ID", "behaviour contract" and "evidence package". The only states are "built" and "planned" (AC-11, AC-13). Why: README "People and systems" and the work item's wording.
- **A-12**: The change ships as two pull requests in the order of the Summary, with slice 1 first. Why: the scorer judged the whole too large for one pull request. Slice 1 alone already gives US-1, US-2 and US-4.
- **A-13**: NFR-01's 10 s target is checked by a person ("site timing"), and the automated test only fails above 60 s. Why: a strict time limit in a test on shared machines fails at random.
- **A-14**: The mockup shows a site header "patka project site", the README title as the Overview heading and a "More pages" heading. These are only examples, and the site does not need them. Each top page's `h1` is the page's name ("Overview", "Architecture", ...), and NFR-04's navigation list is the site's header. Why: no criterion names them, and the mockup only shows the layout of the criteria.

## Edge-case scan

- `data-volume`: covered by NFR-01 (about 145 documents, under 10 s) and AC-06 (search over all titles).
- `ui-states`: covered by AC-06 (empty search, no match, JavaScript off), AC-14 (planned schema), AC-11 (planned element), the empty-document example of AC-05, and the planned pages after slice 1 (Summary), and the wrapped list item of AC-05.
- `accessibility`: covered by NFR-04 (lang, headings, a text list for each SVG, state as text).
- `observability`: covered by AC-07, AC-08, AC-13, AC-15 and AC-19 (an error line that names the file, and a summary line).
- `concurrency`: covered by AC-16 and A-07. Tests use their own temporary folders, and only one test writes `target/site/`.
- `terminology`: assumed (A-11), with the states fixed in AC-11 and AC-13.
- `lifecycle`, `identity`, `outside-calls`, `rate-limits`, `compliance`: n/a (see edge-cases.json).

## Open questions

None.
