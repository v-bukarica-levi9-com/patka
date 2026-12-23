# The IDE is a Tauri desktop app with a TypeScript UI

## Context

Users review algorithms as block diagrams, edit them and run the whole flow. The LLM key must not reach web code, and
the core must work on local files.

The UI stack was chosen like this. The client chose no UI framework: the page is plain TypeScript. The diagram editor
is the project's own SVG code (see `use-custom-svg-editor.md`), so a framework would not supply it. The client named no
bundler or package manager. Vite and pnpm are the common defaults for a plain TypeScript project, and their lockfile
(`pnpm-lock.yaml`) pins the packages, which the project needs for reproducible builds.

## Decision

The IDE is a desktop app built with Tauri. Its UI is plain TypeScript in strict mode (no UI framework), bundled by Vite
and managed with pnpm. It runs in the system webview: WKWebView on macOS and WebKitGTK on Linux. The app opens no
network port. The webview loads only bundled files, under a strict Content Security Policy. It reaches the native side
only through the app's own commands, with no shell, file-system or HTTP plugin. The native side (the `app` crate) calls
the same core crates as the CLI, never the CLI binary. It confines file access to the opened project folder and keeps
the LLM key. Long commands return a job ID and can be cancelled. The app is released for macOS ARM64, signed and
notarized. A Linux ARM64 build exists only for tests. There is no Windows app and no auto-updater.

## Consequences

- The IDE and CLI give the same results, because they run the same code.
- The key stays native.
- Two toolchains (Rust and Node.js) are needed to build the app.
- Windows users use the CLI.

## Alternatives

- A `serve` command in the CLI that serves the IDE on `127.0.0.1` with a local JSON API: not chosen.
- A static page that saves by download or the File System Access API, with propose, compile and verify run from a terminal: not chosen.
- A hosted web app with a server-side core: it needs hosting that the project avoids.
