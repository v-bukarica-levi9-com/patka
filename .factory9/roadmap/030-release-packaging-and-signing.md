---
id: "030"
feature: release-packaging-and-signing
intent: "Publish signed release assets that users and the Software Factory can download (target). Needs D-48 and D-69."
scope: "Release assets for three CLI targets and the macOS .dmg, checksums, Developer ID signing and notarization, publishing per D-48."
depends_on: ["029"]
acs: [AC-83, AC-84]
---

# 030 release-packaging-and-signing

**Part**: B (target)

**Covers**: D-43, D-48, D-64, D-68, D-69

**Acceptance criteria**: AC-83, AC-84. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: codesign and spctl checks on a clean macOS machine; the asset file list check for Microsoft files (AC-83, D-64).

**Completion evidence**: The release page or store entry with checksums.
