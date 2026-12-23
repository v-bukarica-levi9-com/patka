---
id: D-59
title: "Foundation (web UI): tests"
status: decided
decision: "Vitest for unit and component tests of the IDE, including the custom SVG editor (D-57). The UI's e2e tests run in Playwright against the UI built by Vite, with the Tauri commands (D-67) replaced by a test double that calls the real core through the CLI. They run on Linux ARM64 in the factory (Chromium and WebKit). They cover drawing, connecting (including a rejected incompatible connection), editing, saving, prompting the agent with a recorded LLM reply, compiling, running and viewing the evidence report for sumTo and boundedSum (the section 12 scenario through the IDE). A smaller smoke test drives the real desktop app through WebDriver (tauri-driver) on Linux ARM64. The macOS ARM64 app is checked by hand on the acceptance machine before release."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-28"
---

# D-59 Foundation (web UI): tests

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-28): "Accept as recommended". Adapted on 2026-12-23 to the Q-29 answer (a Tauri desktop app, D-62). Was: Playwright against the IDE served by a local process. Playwright cannot drive a Tauri window, so the full scenario runs against the UI with the commands replaced by a test double. A WebDriver smoke test checks the real app. As far as the intake reviewer knows, tauri-driver works on Linux and Windows but not on macOS, so the macOS app is checked by hand. This is assumption A-04 in the intake review, checked by the first IDE e2e test row. The architect may change the split between Playwright and WebDriver.

Earlier reasoning: the reviewer comment asks for automated tests per work item (D-52) and an end-to-end MVP from graphical design to verification (D-53). D-39 covers the CLI path only.

## Alternatives

- Cypress instead of Playwright.
- CLI e2e tests only, with manual IDE checks.
- The full scenario through WebDriver on the real app only (slower, and Linux only).
