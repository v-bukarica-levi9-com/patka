---
id: D-68
title: "Foundation (web UI): desktop app platforms and packaging"
status: assumed default
decision: "The desktop app is released for macOS ARM64 (aarch64-apple-darwin) as a signed and notarized .app in a .dmg (signing identity: D-69). It is also built for Linux ARM64 so that the factory can run its e2e tests (D-59). The Linux build is a test build, not a release asset. There is no Windows app in the first release: Windows users get the CLI (D-64). The app bundles the TypeScript UI and the Wasm core (D-66). It gets no auto-updater in the first release, and its version is the same as the CLI's."
decided_by: intake-reviewer
date: 2026-12-23
owner: architect
---

# D-68 Foundation (web UI): desktop app platforms and packaging

## Reason

D-11 makes macOS ARM64 the release target, and D-62 makes the IDE a desktop app. The factory workers are Linux ARM64 (measured), so a Linux build is the only one the factory can test. The Q-31 answer names a Windows CLI build and nothing more, so a Windows app is left out rather than assumed. An auto-updater needs an update server, and D-04 has no hosting. This is the intake reviewer's proposal. The architect or client may add the Linux app as a release asset.

## Alternatives

- Release the app for macOS ARM64 and Linux ARM64.
- Release the app for macOS ARM64, Linux ARM64 and Windows x86_64 (WebView2; needs Windows signing as well).
- Unsigned macOS builds (Gatekeeper blocks them for ordinary users).
