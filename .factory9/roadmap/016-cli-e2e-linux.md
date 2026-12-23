---
id: "016"
feature: cli-e2e-linux
intent: "Prove the section 12 scenario and RS-01 to RS-08 end to end with the built CLI on the factory platform."
scope: "Scripted e2e tests against the built binary on Linux ARM64, run by one command (`cargo test -p cli --release --test e2e`) that writes a JUnit report and is reused on macOS and Windows, and output-schema and exit-code checks. No new command logic."
depends_on: ["012", "014"]
acs: [AC-49, AC-50]
---

# 016 cli-e2e-linux

**Part**: A (now)

**Covers**: RS-01 to RS-08, section 12, D-39, D-42

**Acceptance criteria**: AC-49, AC-50. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: The e2e scripts.

**Completion evidence**: e2e test output and the evidence package of the run.
