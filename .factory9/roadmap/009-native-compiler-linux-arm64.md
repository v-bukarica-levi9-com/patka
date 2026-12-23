---
id: "009"
feature: native-compiler-linux-arm64
intent: "Compile a valid graph to a runnable Linux ARM64 artifact in both modes (WP-03, REQ-07, REQ-08)."
scope: "codegen crate with the chosen backend, ABI 0.1, the host program, linking for aarch64-linux-gnu, the codegen worker, and the `compile` and `run` commands."
depends_on: ["003", "006", "010"]
acs: [AC-25, AC-26, AC-27, AC-28]
---

# 009 native-compiler-linux-arm64

**Part**: A (now)

**Covers**: REQ-06, REQ-07, REQ-08, RS-02, RS-03, RS-05, RS-06, D-28

**Acceptance criteria**: AC-25, AC-26, AC-27, AC-28. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: Compile and run tests, corpus agreement of both modes against the interpreter.

**Completion evidence**: Test output, artifact.json samples.
