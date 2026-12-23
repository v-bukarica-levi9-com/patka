# Run validation and rendering in WebAssembly inside the webview

## Context

Each edit gesture in the IDE must be checked at once, and a rejected edit must show its location. A round trip to the
native side for every gesture would be slow.

## Decision

The `model`, `validate` and `render` crates build for `wasm32-unknown-unknown`. A thin `wasm` crate exposes them to
TypeScript with `wasm-bindgen`. These crates use no file, process or network access, and a source check enforces that.
Everything that needs the native toolchain or child processes (generate tests, compile, run, verify, evidence) runs in
the native side.

## Consequences

- An invalid connection is rejected as the user makes it.
- The webview and the CLI give the same diagnostics for the same graph.
- Three crates are limited to code that builds for wasm32.

## Alternatives

- A local server with every core call going through its API: not chosen (see `use-tauri-desktop-ide.md`).
- A hosted web app with a server-side core: it needs hosting that the project avoids.
