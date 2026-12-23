---
id: D-62
title: "Foundation (web UI): how the IDE saves, calls the agent and triggers compile and verify"
status: decided
decision: "The graphical IDE is a desktop app built with Tauri. Its TypeScript UI (D-56, D-57) runs in the system webview. Its native Rust side runs the core: it loads and saves files, calls the agent (so the LLM key stays native), and runs compile, run and verify. Validate and render stay in the webview's Wasm core (D-55). There is no local HTTP server. How the app is structured, packaged and secured: D-67, D-61, D-68."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-29"
---

# D-62 Foundation (web UI): how the IDE saves, calls the agent and triggers compile and verify

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-29): "A desktop app (Tauri) whose native side runs the core". This replaces the intake reviewer's recommendation (a `serve` command on 127.0.0.1).

What follows from it:
- The accepted answers that assumed a local server (D-58 saving, D-59 tests, D-60 browsers, D-61 security, D-45 start and stop, D-43 release assets, D-66 embedding the bundle in the CLI) are adapted to the app. Each record names the change.
- A desktop app on macOS needs Developer ID signing and notarization so that Gatekeeper opens it. Who holds that identity is a client fact (D-69).
- The app's webview depends on the OS: WKWebView on macOS, WebView2 on Windows and WebKitGTK on Linux. It is not a choice of browser (D-60).

## Alternatives

- The CLI has a `serve` command that serves the IDE on 127.0.0.1 with a local JSON API (the earlier recommendation; not chosen).
- A static page that saves by download or the File System Access API, with propose, compile and verify run from a terminal (not chosen).
