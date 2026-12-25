---
code:
  levi9-demo/test-domain/patak:
    sources: [Cargo.toml, README.md, architecture.md, docs/architecture-model.toml, crates/site/Cargo.toml, crates/site/src/*.rs, crates/site/src/pages/*.rs, crates/site/tests/*.rs, crates/site/tests/common/mod.rs]
    based_on: 9bbe521b380ed79dfac334543b5be3c1abf61bcc
---

# project-site

The project site is a static site, built by the `site` crate from the repository's files and the architecture model. It shows the architecture, the flows, the data, the progress and every document of the repository, and it opens from `file://`.

## Requirements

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
