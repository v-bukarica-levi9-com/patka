---
id: D-04
title: "Hosting"
status: assumed default
decision: "No hosting. The deliverable is a CLI binary and its files (graphs, contracts, test sets, artifacts, manifests) on the caller's file system. The graphical IDE is a local desktop app (Tauri, D-62): validate and render in its webview (D-55), the rest in its native side. The only outside calls are the LLM provider (see D-20) and the local system linker."
decided_by: intake-reviewer
date: 2026-12-22
---

# D-04 Hosting

## Reason

No requirement asks for a server or a stored service state. REQ-12 stores manifests, which can be files next to the artifact. This is my proposal.

Updated 2026-12-23: the Q-08 answer adds an interactive web editor. It needs no hosting if it is served locally (D-55, D-62). Updated again 2026-12-23: the Q-29 answer makes it a desktop app, which needs no hosting either.

## Alternatives

- A hosted API for the Software Factory (adds operations, auth and storage that no requirement asks for).
