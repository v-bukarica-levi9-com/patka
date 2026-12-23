---
id: D-60
title: "Foundation (web UI): webview support and accessibility"
status: decided
decision: "The IDE runs in the system webview of the desktop app (D-62): WKWebView on macOS ARM64 (the release platform, D-68) and WebKitGTK on Linux ARM64 (factory tests). The UI uses only web features that both support, and no browser-specific APIs. Every editing action (add block, connect, delete, save, accept change) also works from the keyboard or a side panel. WCAG 2.1 AA is the target for the parts outside the diagram canvas."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-28"
---

# D-60 Foundation (web UI): webview support and accessibility

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-28): "Accept as recommended". Adapted on 2026-12-23 to the Q-29 answer (a Tauri desktop app, D-62). Was: the current stable Chrome, Firefox and Safari on desktop. A Tauri app uses the OS webview rather than a browser the user picks, so the browser list became a list of webviews. Both webviews are WebKit-based, which keeps the Safari concern of the earlier answer. With the custom SVG editor (D-57), keyboard operation is project code, not a library feature.

Earlier reasoning: macOS is the release target (D-11). The material sets no accessibility rule.

## Alternatives

- Also support WebView2 (Chromium) for a Windows app (no Windows app in the first release: D-68).
- No accessibility target in the first release.
