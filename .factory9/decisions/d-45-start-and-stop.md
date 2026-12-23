---
id: D-45
title: "Foundation: start and stop"
status: decided
decision: "Each CLI command starts, does its work and exits with a documented code. On timeout or Ctrl-C it kills its child processes and removes its temporary directories. Partial outputs are never marked PASS. The desktop IDE (D-62) is the one long-running process. It follows the same cleanup rules: when the user cancels or closes the window, it kills its child processes and removes its temporary directories."
decided_by: vedran.bukarica
date: 2026-12-23
owner: architect
question: "Q-21"
---

# D-45 Foundation: start and stop

## Reason

Answered at the decisions gate on 2026-12-23 by vedran.bukarica (Q-21): "Accept as recommended".

Updated 2026-12-23 for the Q-29 answer (a Tauri desktop app instead of a `serve` command).

Earlier reasoning: NFR-02 and AC-07.

## Alternatives

- Long-running daemon.
