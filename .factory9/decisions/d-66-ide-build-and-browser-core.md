---
id: D-66
title: "Foundation (web UI): IDE build, packages and browser core build"
status: assumed default
decision: "TypeScript in strict mode, bundled by Vite with no framework plugin, pnpm with a committed lockfile, a pinned Node.js LTS version, and ESLint and Prettier as gates (tests: D-59). The core crates model, validate and render build for wasm32-unknown-unknown with no file, process or network access. A thin `wasm` crate exposes them to TypeScript through wasm-bindgen (version pinned per D-30). The built IDE bundle and Wasm module are bundled into the Tauri desktop app with the Tauri CLI (D-62, D-68). English only, no i18n framework."
decided_by: intake-reviewer
date: 2026-12-23
owner: architect
---

# D-66 Foundation (web UI): IDE build, packages and browser core build

## Reason

The Q-26 answer (D-56) rules out a framework but names no build tool or package manager. The Q-25 answer (D-55) needs the core in the browser. Vite and pnpm were part of the earlier recommendation and work without a framework. The `wasm` crate adds one crate to the accepted D-31 layout and depends only toward model, as D-31 requires. Updated 2026-12-23 for the Q-29 answer: the bundle goes into the desktop app instead of the CLI binary. This is the intake reviewer's proposal. The state of the Rust-to-browser Wasm tools is assumption A-02 in the intake review, checked by the browser core build row.

## Alternatives

- esbuild alone, or tsc with native ES modules and no bundler.
- npm instead of pnpm.
- wasm-pack instead of calling wasm-bindgen directly.
