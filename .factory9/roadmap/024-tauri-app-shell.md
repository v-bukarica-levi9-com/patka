---
id: "024"
feature: tauri-app-shell
intent: "Give the IDE a secure desktop shell that loads and saves files inside the project folder (D-62, D-67, D-61). Checks A-03."
scope: "The app crate with open_project, load and save, capabilities, CSP and path confinement, and the Linux ARM64 build."
depends_on: ["022", "023"]
acs: [AC-66, AC-67, AC-68]
---

# 024 tauri-app-shell

**Part**: A (now)

**Covers**: D-58, D-61, D-62, D-67, A-03

**Acceptance criteria**: AC-66, AC-67, AC-68. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Command input tests, path traversal tests, the config check test.

**Completion evidence**: Test output, docs/assumptions.md entry.
