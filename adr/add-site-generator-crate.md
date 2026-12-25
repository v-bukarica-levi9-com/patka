# Build the project site with a twelfth workspace crate, `site`

## Context

The project knowledge is spread over many Markdown files. A static site that presents it needs a generator. The generator
must build with the tools the repository already has, and it must stay covered by the checks, so that a stale site is
noticed. The usual code layout puts the product's crates in `crates/` and lets them depend only toward `model`.

## Decision

The generator is the crate `crates/site/`, a member of the Cargo workspace. It has a library (`site::build`, which takes
the repository root and an output folder) and a binary `site`, which always writes to `target/site/`. In the Layer rules
table of `architecture.md` it is one row that may use nothing in the workspace. It adds no third-party crate beyond those
already declared in the workspace.

## Consequences

- Formatting, lint, tests, the license check and `Cargo.lock` cover it with no new command. A test builds the site from
  the real repository, so a broken link or model fails `cargo test --locked`.
- No new tool is needed: `cargo run --locked -p site` is the whole build.
- The workspace has 12 crates, and the layering test and the member test list `site`.
- The Markdown renderer is hand-written and covers only the subset the documents use. Other syntax shows as plain text.

## Alternatives

- A script in another language (Node.js or Python): needs a tool that the build environment does not have, and the
  checks would not cover it.
- A folder outside `crates/` with its own manifest: the gates would not run on it without extra setup.
- A third-party Markdown or site-generator crate: adds a dependency to review for a small gain.
