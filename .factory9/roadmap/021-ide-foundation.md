---
id: "021"
feature: ide-foundation
intent: "Set up the TypeScript IDE project with gates and types generated from the schemas (D-56, D-58, D-66)."
scope: "ide/ with pnpm, Vite, strict TypeScript, ESLint, Prettier, Vitest and type generation from schemas/. No UI features."
depends_on: ["002"]
acs: [AC-61, AC-62]
---

# 021 ide-foundation

**Part**: A (now)

**Covers**: D-51, D-56, D-58, D-66

**Acceptance criteria**: AC-61, AC-62. The text is in `.factory9/system-spec.md` section 1.5 or 1.6.

**Automated tests**: The pnpm gates, the type regeneration test.

**Completion evidence**: Gate output.
