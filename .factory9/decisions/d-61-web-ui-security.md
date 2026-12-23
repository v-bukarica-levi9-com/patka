---
id: D-61
title: "Foundation (web UI): security"
status: decided
decision: "The desktop app (D-62) opens no network port. The webview loads only the app's bundled files, never remote content. It reaches the native side only through the app's own Tauri commands (D-67). Tauri's capability settings allow those commands and nothing else: no shell, no general file system or HTTP plugin. The native side checks each command's input against the JSON Schemas (D-40). File access is limited to the project folder the user opened. A strict Content Security Policy blocks remote scripts, fonts and analytics; script-src allows only the IDE's own scripts and the Wasm core ('wasm-unsafe-eval'). The LLM API key stays in the native side and is never sent to the webview. Graph text is rendered as text, never as HTML."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-28"
---

# D-61 Foundation (web UI): security

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-28): "Accept as recommended". Adapted on 2026-12-23 to the Q-29 answer (a Tauri desktop app instead of a local server, D-62). Was: bind to 127.0.0.1, use a per-session token and check Origin. With no HTTP server, those threats (cross-site requests from other pages, DNS rebinding) no longer apply. The same aim, that only the IDE can drive compile and run (D-40), now depends on loading only bundled content and allowing only the app's own commands. How Tauri capabilities and the CSP work is assumption A-03 in the intake review, checked by the Tauri app shell row.

Added detail kept from the earlier revision: the core of D-55 is a Wasm module, and a strict CSP blocks Wasm compilation unless script-src includes 'wasm-unsafe-eval'. That keyword allows Wasm only, not JavaScript eval.

Earlier reasoning: generated code is compiled and run (D-40). Agent replies are untrusted (D-40).

## Alternatives

- Allow Tauri's general file system and shell plugins (simpler, but any script in the webview could reach the whole disk or run commands).
