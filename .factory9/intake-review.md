# Intake review: Algorithm Language and Native Compilation (project kickoff)

Date: 2026-12-22. Revised on 2026-12-23 after three decisions gates, all answered by vedran.bukarica: the first (22 answers, 1 comment), the second (Q-23 to Q-28) and the third (Q-29 to Q-31). Revised again on 2026-12-23 after the fourth gate was rejected (comment by vedran.bukarica): the research list is cut to two questions, and six topics become assumptions to check in the work packages (see "Assumptions to check in the work packages"). Revised again on 2026-12-23 after the fifth gate was rejected (comment by vedran.bukarica): the owner decided the Windows linker (D-64), the research list stays at the same two questions, and the question ids already used are listed in "Notes for the next steps". · Reviewer: intake-reviewer · Work item: project-kickoff · Branch: project-kickoff

## Summary

Verdict: **go with conditions**.

The material is a clear, internally consistent proposal (spec v0.1): 17 requirements, 4 NFRs, 8 acceptance scenarios and 9 work packages. The repository has no code yet. All 31 questions are answered, and no question is left for the approver.

The first release has these parts:
- A Rust core and CLI for macOS ARM64, Linux ARM64 and Windows x86_64 (msvc, built and checked on a Windows machine, D-64). It compiles to all four targets, including wasm32 (D-50). On Windows it links with the MSVC Build Tools (link.exe) and Windows SDK already installed on the user's machine, ships no Microsoft file and documents the prerequisite and the Visual Studio licence (D-64, owner decision).
- A graphical IDE as a Tauri desktop app (D-62). Its TypeScript UI uses a custom SVG editor with no Blockly (D-57, D-63). Validate and render run in the webview's Wasm core (D-55). Saving, the agent, compile and verify run on the native side.

A backend spike runs before WP-03 (D-12, D-13).

Research before the system spec covers two topics only: Windows linking and its licence terms (now facts for the prerequisite documentation; the linker itself is decided), and process limits on macOS, Linux and Windows. Six other topics are assumptions A-01 to A-06, each checked by the roadmap row that needs it.

Conditions: the client provides these facts by 2027-01-08:
- the CI system, with macOS ARM64 and Windows x86_64 runners (D-47)
- the release owner and the acceptance machines (D-48)
- the macOS signing and notarization identity for the desktop app (D-69, new)
- the Software Factory conventions (D-16)
- the LLM provider (D-21)
- the release date (D-03)

## Commands run

| Command | Result |
|---|---|
| `ls -la /workspace` | `README.md` (8 bytes, `# patka`), `Algorithm_Language_Project_Specification.md` (545 lines), `…json` (774 lines). No build file, no CI files. |
| `git log --stat` | 2 commits: the README, then the two spec files. |
| `uname -sm` | `Linux aarch64` (factory worker) |
| `command -v rustc cargo clang gcc cc llvm-config node z3 docker` | None of these were found. Only `python3` (3.11.2) is installed. |
| `python3 -c "json.load(...)"` | JSON spec parses |
| `python3 -I /tmp/intake/check.py <md> <json>` (a throwaway script that compares the two files and interprets the example graph with checked i64 semantics) | see the table below |
| 2026-12-23: `grep -n -i -E "windows\|wasm\|webassembly\|linux\|IDE\|editor\|typescript\|markdown\|save"` on both spec files | No match for Windows, Wasm, WebAssembly, Linux or Markdown. Editor: MD:58, MD:331, MD:545 ("The compiler, editor and generators are deliverables"). TypeScript: only Langium (MD:509). |
| 2026-12-23: `context_search` for a foundation skill and for the web UI, Windows and Wasm | It returned only the two spec files. There is no foundation skill, so the web UI rows are recommended from the stack. |
| 2026-12-23 (second revision): `context_search "foundation skill web UI Wasm Windows target Blockly SVG editor"` | It returned only the two spec files again (Blockly appears only as a research candidate, MD:512). |
| 2026-12-23 (fourth revision): `grep -rn research .factory9/decisions` | 8 references to research questions in D-12, D-40, D-50, D-59, D-61, D-64, D-65 and D-66. The six that name a dropped topic now name an assumption A-01 to A-06; D-40 and D-64 keep the two research questions. |
| 2026-12-23 (fourth revision): `ls knowledge/` | 8 untracked files from the failed research run. The intake review does not rely on them; the research step rewrites the two kept ones. |
| 2026-12-23 (fifth revision): `grep -n "Q-01" .factory9/system-spec.md` | The system spec draft asks "Question Q-01 (owner)" about the Windows linker (lines 11, 431, 651, 926). Q-01 already belongs to D-07 (implementation language). The owner answered the linker question in the gate comment; it is recorded in D-64. |
| 2026-12-23 (fifth revision): `grep -n -i windows .factory9/decisions/*.md` | D-11, D-12, D-28, D-39, D-40, D-43, D-47, D-48, D-53, D-59, D-60, D-62 and D-68 mention Windows. None of them names a linker, so only D-64 changes. |
| 2026-12-23 (third revision): `grep -l -i "serve\|playwright\|D-62\|D-63\|D-64\|blockly\|127.0.0.1"` over the decision records | 25 records refer to the local server, Playwright, Blockly or the three answered decisions. Each was checked against the new answers, and the ones that changed are listed under F-25. |

There is nothing to build or test: there is no build file and no code.

## Assumed vs actual

| Claim (work item, spec or reviewer comment) | Measured |
|---|---|
| "The repository has no code yet" | True: 3 files, no build file. |
| The JSON is "a structured version" of the MD | REQ texts identical (17/17), NFR texts identical, example graph and contract identical. 5 differences, see F-02 (settled by Q-10). |
| The work item's WP dependency table matches section 8 | True for the MD (MD:491-501) and the JSON (`dependsOn`, JSON:164-277). |
| The JSON maps every requirement to a work package | NFR-01 to NFR-04 are in no WP. REQ-04 to REQ-07 are in more than one WP. |
| AC-02: sumTo(3) = 6, sumTo(0) = 0 | Interpreter of the example graph: 6, 0 (no compiler yet). |
| AC-03: boundedSum(3, 4) = 4 | 4 |
| Contract table: sumTo(1,000,000) = 500,000,500,000; sumTo(1) = 1 | 500000500000; 1 |
| macOS ARM64 is the target (MD:22) | The factory worker is Linux aarch64 with no compiler. Settled by Q-02: Linux ARM64 is added for factory checks. |
| WP-03 can start after WP-01 | WP-03 needs the backend choice from WP-08. Settled by Q-03: WP-08a spike first. |
| Comment: "native executable binaries for Linux, Windows and macOS, plus WebAssembly" | The spec names only macOS ARM64 (grep above). Settled by Q-23 (all four targets) and Q-31 (Windows built and checked on Windows). |
| Comment: "Graphical IDE for drawing, connecting, editing and saving" | The spec names the editor as a deliverable (MD:545). Settled by Q-08, Q-25 to Q-30: a Tauri desktop app with a custom SVG editor. |
| Q-07 and Q-12: exhaustive checks on finite domains are mandatory | sumTo's contract domain 0..1,000,000 needs 500,000,500,000 loop iterations in total (computed). Settled by Q-24 (D-54). |
| Q-23: first release compiles to Windows x86_64 too | The workers are Linux aarch64 (`uname -sm`). Settled by Q-31: a Windows CLI build on a Windows x86_64 machine (D-64). |
| System spec draft: "Question Q-01 (owner)" on the Windows linker | Q-01 is already the implementation language (D-07). Answered by the owner in the fifth gate comment: the user's installed MSVC Build Tools and Windows SDK (D-64). |
| Q-26 "Blockly in a plain TypeScript page" vs Q-27 "A custom SVG editor" | Settled by Q-30: the custom SVG editor only (D-63). |
| Q-28 (accepted): 127.0.0.1 server, token, Origin check, Chrome, Firefox and Safari, Playwright against the served IDE | Q-29 chose a Tauri desktop app with no server. D-59, D-60 and D-61 are adapted to it (F-25). |
| sumTo's contract domain is 0..1,000,000 | sumTo(-5): the graph returns 0, the formula gives 10. Behaviour outside the domain is not defined (F-06). |

## Findings

The status after the gates is in brackets.

**F-01 Functional suitability: no code exists, so all P0 work is new.** Evidence: `ls -la /workspace` (3 files). MD:545: "No claim is made that the prototypes have already been implemented." [Unchanged.]

**F-02 Functional suitability: the MD and the JSON disagree in five places**: the out-of-scope list, isolation limits, manifest fields, contract cases and number encoding (MD:22, 79, 94, 388-393, 459 vs JSON:15-19, 41, 567-587, 669-680). [Settled. D-10 by the work item. D-22, D-23 and D-24 by Q-10: the MD wins, and the union is used for added detail.]

**F-03 Maintainability (traceability): no work package covers the NFRs, and REQ-04 to REQ-07 span several packages.** Evidence: script output. [Open for the roadmap. It must assign each NFR to rows and split each shared REQ into row-level criteria. D-52 adds tests and completion evidence per row.]

**F-04 Functional suitability: the work package order has two gaps.** The backend must be chosen before WP-03, and REQ-08's corpus is a WP-07 deliverable. [Settled by Q-03: D-12, D-13.]

**F-05 Portability: macOS ARM64 is the target, but the workers are Linux ARM64 with no toolchain.** Evidence: `uname -sm`. [Settled by Q-02: D-11. Which macOS machine is a client fact: D-47, D-48.]

**F-06 Functional suitability: behaviour outside the contract domain is not defined.** The graph returns 0 for n < 0; the formula gives 10 for n = -5. [Handled in D-20: the agent's list of ambiguities must name it.]

**F-07 Performance and reliability: some paths cannot be reached in practical time.** The sumTo overflow path needs n >= 4,294,967,296 (about 4.3e9 iterations). [Settled in D-26: coverage is reported, not mandatory.]

**F-08 Functional suitability: the operation set was underspecified.** [Settled by Q-13: D-27.]

**F-09 Reliability: the status mapping was incomplete.** [Settled by Q-11: D-25.]

**F-10 Security: untrusted graphs and generated native code run on users' machines and on factory workers.** NFR-02 (MD:374). [Baseline settled by Q-19: D-40. Process limits differ by OS (research question `process-limits-macos-linux-windows`, kept at the fourth gate). The IDE's attack surface is now the Tauri command boundary: D-61.]

**F-11 Reliability (reproducibility): AC-01 depends on a non-deterministic LLM.** [Settled by Q-09: D-20, with recorded replies. The provider is a client fact: D-21.]

**F-12 Usability: the editor scope was unclear.** [Settled by Q-08, Q-25 to Q-30: D-19, D-55 to D-63.]

**F-13 Compatibility: the Software Factory conventions are not available** (MD:521). [Client fact: D-16. D-15's JSON format applies until then.]

**F-14 Maintainability: no implementation language was named.** [Settled by Q-01: Rust (D-07). The comment adds TypeScript for the IDE (D-51).]

**F-15 Functional suitability: no mandatory checks were listed** (MD:470, MD:543). [Settled by Q-12 and Q-24: D-26, D-54.]

**F-16 Portability: the reviewer comment widened the targets beyond the Q-02 answer.** [Settled by Q-23 and Q-31: D-50, D-64.]

**F-17 Reliability: the mandatory exhaustive check had no size limit.** [Settled by Q-24: D-54. The report needs a not-applicable result that does not block PASS, and the reference contracts should declare sub-domains.]

**F-18 Maintainability: the IDE adds a second ecosystem and a delivery question.** [Settled by Q-25 and Q-29: D-55, D-62.]

**F-19 Security: a local IDE server could be reached by any web page in the user's browser.** [Settled: Q-29 removes the server. D-61 now limits the webview to bundled content and the app's own Tauri commands.]

**F-20 Functional suitability: the comment's mandatory list must be traceable to roadmap rows.** [Recorded in D-52 and D-53. Each item maps to at least one row.]

**F-21 Usability and maintainability: Q-26 and Q-27 named two different diagram editors.** [Settled by Q-30: D-63, custom SVG editor only.]

**F-22 Functional suitability: the Q-25 answer gave no path from the IDE to the native core.** [Settled by Q-29: D-62, a Tauri desktop app. The intake reviewer's default for its structure is D-67: an `app` crate linking the same core crates as the CLI, with Tauri commands that use the CLI's JSON Schemas.]

**F-23 Portability: Windows x86_64 cannot be built or checked on the factory workers.** Evidence: `uname -sm`. [Settled by Q-31: D-64, a Windows CLI that compiles and verifies on a Windows x86_64 machine. The linker is settled by the owner's decision of 2026-12-23 (D-64): the CLI links with the MSVC Build Tools (link.exe) and Windows SDK already installed on the user's machine, ships no Microsoft file, and documents the prerequisite including the Visual Studio licence. Research question `windows-msvc-linking` stays (gate comment) and supplies facts for that documentation. Still open:
- The machine and CI runner are client facts (D-47, D-48). That machine needs the MSVC Build Tools and Windows SDK installed.]

**F-24 Maintainability: wasm32 shapes the backend and the crate layout.** [Assumed defaults: D-65 (a module with no imports, run in embedded wasmtime) and D-66 (browser core build). If Cranelift wins the spike, wasm32 needs its own emitter (D-12). The tool facts behind them are assumptions A-01, A-02, A-05 and A-06, not researched now.]

**F-25 Portability, security and maintainability (new): the Q-29 answer changes six accepted foundation rows.** Evidence: the grep in Commands run. The Q-28 answer was accepted while the IDE still had a local server. The following records keep the intent of their accepted answers and adapt the mechanism, each with a "Was:" line:
- D-59 tests: Playwright drives the UI with a test double for the Tauri commands, and a WebDriver (tauri-driver) smoke test checks the real app on Linux. The macOS app is checked by hand.
- D-60: a list of webviews (WKWebView, WebKitGTK) instead of a list of browsers.
- D-61 security: no open port, bundled content only, and only the app's own commands allowed.
- D-45: the desktop app cleans up on cancel and close.
- D-43: release assets.
- D-66: the bundle goes into the app.

Two assumed defaults are new:
- D-67, the app structure.
- D-68: the app is released for macOS ARM64 only and built for Linux ARM64 for tests. Q-31 names only a Windows CLI, so there is no Windows app.

One client fact is new: D-69. As far as the intake reviewer knows, a downloaded macOS app needs Developer ID signing and notarization, or Gatekeeper blocks it. The architect may change D-67 and D-68.

**F-26 Maintainability (process, new at the fourth revision): eight large research questions made the research step fail.** Evidence: the gate comment of 2026-12-23 ("one quote out of eight large questions did not match its page"). [Settled by the comment: two research questions with at most 10 facts each and one short quote per fact; the other six are assumptions below.]

## Assumptions to check in the work packages

These were research questions until the fourth gate. They are not researched now (gate comment of 2026-12-23). Each is what the intake reviewer believes, not a checked fact. The roadmap row named here checks it first and records the result. If an assumption is wrong, the row reports it and the named decision is revisited.

| Id | Assumption | Decisions | Checked by |
|---|---|---|---|
| A-01 | LLVM has wasm32 and x86_64 Windows (COFF) targets usable from Rust; Cranelift emits native code (including AArch64 and x86_64) but no Wasm output. | D-12, D-50 | WP-08a backend spike (a spike criterion) |
| A-02 | A Rust crate set with no file, process or network access builds for wasm32-unknown-unknown and is exposed to TypeScript through wasm-bindgen with a pinned version; wasm-pack is optional. | D-66 | the browser core build row |
| A-03 | A Tauri app can allow only its own commands through capability settings, with no shell, file system or HTTP plugin, and its CSP can allow Wasm through 'wasm-unsafe-eval'. | D-61, D-67 | the Tauri app shell row |
| A-04 | tauri-driver (WebDriver) drives the real app on Linux, not on macOS; Playwright can drive the UI in Chromium and WebKit with a test double for the Tauri commands. | D-59 | the first IDE e2e test row |
| A-05 | An embedded wasmtime can limit a module's run time (fuel or epoch interruption) and memory, and runs on Linux ARM64, macOS ARM64 and Windows x86_64. | D-65 | the wasm32 compiler and runner row |
| A-06 | The graph's control flow (br, condbr, loops with no recursion) can be emitted as Wasm structured control flow by a known algorithm (for example a relooper or stackifier) if Cranelift is chosen. | D-12, D-65 | WP-08a backend spike (only if Cranelift is a candidate winner) |

## Open questions

No question is open for the approver. The fourth and fifth gates' comments are acted on in the files, so they need no question.

Answered outside a question: the Windows linker, asked by the system spec writer under the wrong id Q-01, was decided by the owner (vedran.bukarica) in the fifth gate comment on 2026-12-23 and is recorded in D-64. It is not asked again under any id.

Answered at the gates on 2026-12-23 (vedran.bukarica). These are not asked again:

| Id | Answer | Decisions |
|---|---|---|
| Q-01 | Rust (stable) | D-07 |
| Q-02 | macOS ARM64 release target plus Linux ARM64 for factory checks; macOS acceptance on a macOS ARM64 machine | D-11 |
| Q-03 | Spike first (WP-08a after WP-01, blocks WP-03), LLVM if inconclusive | D-12, D-13 |
| Q-04 | Report only; the client sets thresholds after the first report | D-14 |
| Q-05 | One JSON object per command on stdout, versioned JSON Schema, documented exit codes | D-15 |
| Q-06 | No textual DSL; REQ-17 later | D-17 |
| Q-07 | Exhaustive checks for small finite domains instead of proof | D-18 |
| Q-08 | Interactive web editor in the first release | D-19, D-49 |
| Q-09 | Agent-agnostic core plus built-in propose through one LLM adapter, recorded replies in tests | D-20 |
| Q-10 | MD wins, union for added detail | D-22, D-23, D-24 |
| Q-11 | Timeout or memory limit: UNKNOWN; crash or bad output: FAIL; not started: NOT_RUN | D-25 |
| Q-12 | Also exhaustive checks on finite domains | D-26 |
| Q-13 | i64 add/sub/mul/div/rem/neg; eq/ne/lt/le/gt/ge; bool not/and/or/xor/eq/ne; constants; call; br/condbr/ret | D-27 |
| Q-14 to Q-21 | Accept as recommended | D-29 to D-45 |
| Q-22 | Native tools (pinned rustup and LLVM) plus a Dev Container for Linux ARM64 | D-46 |
| Q-23 | First release: macOS ARM64, Linux ARM64, Windows x86_64 and wasm32 | D-50 |
| Q-24 | A contract-declared sub-domain, or the whole domain up to a configured input limit; larger domains reported as not applicable | D-54 |
| Q-25 | Core compiled to Wasm in the browser for validate and render only, CLI for compile and verify | D-55 |
| Q-26 | No framework: Blockly in a plain TypeScript page | D-56 |
| Q-27 | A custom SVG editor | D-57 |
| Q-28 | Accept as recommended | D-58 to D-61 (adapted to Q-29, F-25) |
| Q-29 | A desktop app (Tauri) whose native side runs the core | D-62 |
| Q-30 | None: the custom SVG editor is the only editor, in a plain TypeScript page | D-63 |
| Q-31 | A Windows CLI build (x86_64-pc-windows-msvc) compiles and verifies on a Windows x86_64 machine; no cross-compiling to Windows in the first release | D-64 |
| (no id; gate comment) | On Windows x86_64 the CLI links with the MSVC Build Tools (link.exe) and Windows SDK already installed on the user's machine; it ships no Microsoft file and documents the prerequisite, including a suitable Visual Studio licence | D-64 |

Assumed defaults for the architect (no question): D-65 (wasm32 artifact and runner), D-66 (IDE build and browser core), D-67 (desktop app structure) and D-68 (desktop app platforms and packaging).

Client facts (not asked at the gate; the intake reviewer proposed the due dates):

| Decision | Fact needed | Due |
|---|---|---|
| D-03 | First release and demo date | 2027-01-08 |
| D-16 | Software Factory command and event conventions; who integrates the factory side | 2027-01-08 |
| D-21 | LLM provider, model and account (the built-in agent stays, Q-09) | 2027-01-08 |
| D-47 | CI system, and whether it has macOS ARM64 and Windows x86_64 runners | 2027-01-08 |
| D-48 | Who publishes releases and where; which macOS ARM64 and Windows x86_64 machines run acceptance | 2027-01-08 |
| D-69 | Apple Developer account and Developer ID used to sign and notarize the macOS app and CLI | 2027-01-08 |

## Notes for the next steps

- **Question ids:** Q-01 to Q-31 are used (table above; Q-01 is the implementation language, D-07). Any new question, in any step, starts at Q-32. Never reuse an id. The Windows linker question is answered (D-64) and must not be asked again.
- Windows x86_64 row: the CLI links with the user's installed MSVC Build Tools (link.exe) and Windows SDK; no Microsoft file in the CLI or its release assets; a defined diagnostic when they are missing; the user documentation states the prerequisite and the Visual Studio licence (D-64). The Windows machine that runs this row needs both installed.

- Roadmap (Markdown, D-52): split these packages into rows:
  - WP-02: validator, static rendering, typed connections.
  - WP-05: reference interpreter, runner and isolation, manifest and aggregate status.
  - WP-06: agent propose, change review and acceptance, CLI JSON interface.
  - WP-08: the WP-08a backend spike, which blocks WP-03; a prototype of the custom SVG editor before the IDE rows; parser research (P1).
- WP-03 per target, each after WP-08a; REQ-08 and REQ-15 apply to each:
  - an AArch64 row (macOS and Linux, Mach-O and ELF)
  - a Windows x86_64 row, finished on a Windows machine (D-64)
  - a wasm32 row with its runner (D-65)
- The IDE adds rows that the spec's packages do not name. Each depends on the core rows it calls.
  - the browser core build (D-66)
  - the Tauri app shell with the native commands for load and save (D-62, D-67)
  - the custom SVG editor with connection validation (D-57)
  - the prompt and change-review panel
  - compile, run and evidence views
  - macOS packaging and signing (D-68, D-69)
- The exhaustive check (D-54) needs a not-applicable result in the report schema.
- Each NFR goes to the rows that implement it (F-03). Each item of the comment's list maps to at least one row (D-53).
- WP-09, REQ-16 and REQ-17 belong to the later iteration (D-10, D-18).
- Each assumption A-01 to A-06 becomes an acceptance criterion of the row named in its "Checked by" column: the row records whether the assumption held, with its source.
