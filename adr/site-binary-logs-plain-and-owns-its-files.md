# Let the site binary write plain stderr lines and handle its own files

## Context

The rest of the workspace logs events named in the `model` crate and keeps file access in a few crates (the CLI, the
desktop app and the crates that own files). The `site` generator is a developer tool outside the product layers.

## Decision

The `site` binary writes plain lines to stderr: the errors, one per line with the file name, and a summary line. It reads
the repository files and writes the output folder itself. It does not depend on `model` or on a logging crate.

## Consequences

- The crate depends on nothing in the workspace, so the layering rule for it stays simple.
- Its messages are not structured events and are not named in `model`. They are for a person reading a terminal.
- File access is not centralised: a change to how the product handles files does not reach this crate.

## Alternatives

- Depend on `model` for the event names and log with tracing: ties a documentation tool to the product layers for the
  sake of a few event names.
- Move file access into a shared crate: adds a dependency for a tool that only reads Markdown and writes HTML.
