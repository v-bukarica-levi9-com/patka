---
id: D-67
title: "Foundation (web UI): structure of the Tauri desktop app"
status: assumed default
decision: "A new `app` crate in the Cargo workspace (the Tauri native side) depends on the same core crates as the cli crate and calls the same functions, never by shelling out to the CLI. It offers a small set of Tauri commands: open project folder, load, save, propose, compile, run, verify and read evidence. Each takes and returns JSON that matches the versioned JSON Schemas (D-42), the same ones as the CLI output, and TypeScript types are generated from them (D-58). Generated artifacts still run in child processes with time and memory limits (D-40). Long commands run off the UI thread and can be cancelled. Tauri and its JavaScript API are pinned per D-30."
decided_by: intake-reviewer
date: 2026-12-23
owner: architect
---

# D-67 Foundation (web UI): structure of the Tauri desktop app

## Reason

The Q-29 answer (D-62) says the app's native side "runs the core" but not how. Linking the core crates gives one code path for the CLI and the IDE, with no second process to start and no output to parse. The Q-25 answer (D-55, "CLI for compile and verify") is met in spirit: compile and verify run in the same native Rust code as the CLI, not in the webview. One schema set for both keeps REQ-14's JSON interface and the IDE in step. The new crate fits the accepted layout (D-31): it sits beside cli at the top and depends only toward model. This is the intake reviewer's proposal.

## Alternatives

- Ship the CLI as a Tauri sidecar and call it as a child process (one executor, but two binaries per app and output parsing).
- Expose the core through Tauri's custom protocol as a local HTTP-like API (more surface, no gain over commands).
