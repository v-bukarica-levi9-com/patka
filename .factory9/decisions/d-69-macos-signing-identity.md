---
id: D-69
title: "macOS code signing and notarization identity"
status: open
decision: "open. The client names the Apple Developer account and Developer ID certificate that sign and notarize the macOS desktop app (and the macOS CLI binary), and who holds the credentials in CI or on the release machine."
decided_by: null
date: 2026-12-23
owner: client
due: 2027-01-08
---

# D-69 macOS code signing and notarization identity

## Reason

The Q-29 answer (D-62) makes the IDE a desktop app. The intake reviewer understands that macOS Gatekeeper blocks a downloaded app that has not been signed with a Developer ID and notarized by Apple. The account and the certificate are facts and assets that only the client has. The intake reviewer proposed the due date. Related: D-48 (who publishes releases).

## Alternatives

- None proposed: client fact.
