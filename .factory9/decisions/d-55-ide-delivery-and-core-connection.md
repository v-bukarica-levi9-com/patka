---
id: D-55
title: "Foundation (web UI): how the IDE is delivered and reaches the Rust core"
status: decided
decision: "The Rust core's validate and render are compiled to Wasm and run in the IDE's webview, so the IDE validates edits and draws diagrams without a round trip. Compile and verify, and everything else that needs the native toolchain or child processes (generate-tests, running artifacts, evidence), run in native Rust: in the CLI, and in the IDE through the Tauri app's native side, which uses the same core crates (D-62, D-67). How the browser core is built: D-66."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-25"
---

# D-55 Foundation (web UI): how the IDE is delivered and reaches the Rust core

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-25): "Core compiled to Wasm in the browser for validate and render only, CLI for compile and verify". This replaces the intake reviewer's recommendation (all core calls through a `serve` API).

The answer does not say how the IDE reaches the CLI for compile and verify, how it saves files, or how it calls the LLM without the key reaching the browser. The accepted Q-28 answer (D-58 saving through a local API, D-59 IDE e2e through compile and evidence, D-61 127.0.0.1, session token and Origin check) assumes a local process. So that part was asked in Q-29. The answer (2026-12-23, vedran.bukarica) is "A desktop app (Tauri) whose native side runs the core" (D-62).

Effect on the code layout (D-31): model, validate and render must build for wasm32-unknown-unknown with no file, process or network access (D-66).

## Alternatives

- The CLI serves the IDE on 127.0.0.1 and every core call goes through its local API (the earlier recommendation; not chosen).
- A desktop app (Tauri) wrapping the same TypeScript UI (chosen later for saving, the agent and compile and verify: D-62).
- A hosted web app with a server-side core (needs the hosting D-04 avoids).
