fuel: Deterministic execution budget in a Wasmtime Store; wasm traps when it runs out.
epoch: Global engine counter used for lightweight, non-deterministic time-based interruption.
ResourceLimiter: Rust trait the host implements to limit memory, table and instance growth in a Store.
StoreLimits: Ready-made ResourceLimiter implementation, built with StoreLimitsBuilder.
Store: Container for wasm instances and host state; the unit that fuel, epoch deadlines and limiters are set on.
Trap: Non-exhaustive enum describing why wasm execution halted; the root cause of wasmtime::Error for wasm faults.
WasmBacktrace: Backtrace of wasm frames attached as context to errors from wasm.
Cranelift: Default native compiler backend of Wasmtime; supports x86_64, aarch64, s390x, riscv64.
Winch: Wasmtime's baseline compiler; not compatible with epoch interruption.
Pulley: Wasmtime's portable bytecode interpreter, used where no native backend exists.
cwasm: Precompiled module artifact, tied to the exact Wasmtime version that produced it.
LTS release: Wasmtime major version divisible by 12, supported for 24 months.
link.exe: Microsoft's linker, part of the MSVC toolset in Visual Studio / Build Tools.
lld-link: The LLVM lld linker driver that uses the Windows (link.exe-compatible) option syntax.
rust-lld: The copy of lld that ships with the Rust toolchain.
UCRT: Universal C Runtime: the C99 library that is part of Windows 10 and later; its import and static libraries are in the Windows SDK.
vcruntime: MSVC-specific runtime part (exceptions, runtime checks); its version must match the compiler.
import library: A .lib file that lets the linker bind to functions exported by a DLL (for example ucrt.lib for ucrtbase.dll, kernel32.lib for kernel32.dll).
kernel32.lib: Import library of the Win32 base API DLL kernel32.dll; part of the Windows SDK.
/NODEFAULTLIB: Linker option that removes default libraries so that only explicitly named ones are used.
/ENTRY: Linker option that sets the program's entry point function.
/SUBSYSTEM: Linker option that sets the Windows subsystem (CONSOLE, WINDOWS and others) of the executable.
Distributable List: Microsoft's REDIST.TXT: the list of Visual Studio files that a licensed user may copy and distribute with their program.
debug_nonredist: VC\Redist folders holding debug runtimes that must not be distributed.
vs_buildtools.exe: The bootstrapper that installs Visual Studio Build Tools, downloadable from aka.ms/vs/stable/vs_buildtools.exe.
Relooper: Emscripten's greedy algorithm that turns a CFG into structured control flow, falling back to a 'label' variable.
Stackifier: Algorithm (LLVM wasm backend, Cheerp) that orders blocks topologically and wraps loops in loop and forward-branch targets in block.
Beyond Relooper: Ramsey's 2022 recursive translation over the dominator tree from a reducible CFG to structured control flow.
reducible CFG: A CFG whose edges split into forward edges (a DAG) and back edges whose target dominates the source; all loops are single-entry.
irreducible CFG: A CFG with a loop that has more than one entry (header); it must be rewritten (dispatcher block or block duplication) before structuring.
dispatcher block: A new single loop header that switches on a label variable to the original headers of an irreducible loop.
label variable: Helper variable that encodes control-flow state in the universal loop-and-switch fallback; used by Relooper and for irreducible loops.
structured control flow: Control flow made of well-nested scoped constructs (block, loop, if) with branches to enclosing labels; the only form wasm allows.
wasm-encoder: Rust crate that encodes WebAssembly modules and components section by section.
wasmparser: Rust crate with an event-driven wasm parser and a validator.
walrus: Rust library for building and transforming wasm modules at a higher level than wasm-encoder.
InstrSeqBuilder: walrus builder for the instructions inside a block, loop or if/else.
capability: Tauri config that grants or denies permissions to named windows or webviews.
permission: Tauri description of the privileges of commands, with optional scopes; granted through a capability.
permission set: A group of permissions under one identifier.
AppManifest: tauri_build type whose commands() limits which app commands get permissions.
invoke_handler: tauri::Builder method that registers the commands callable from the frontend.
Channel: Tauri IPC type that streams ordered messages from Rust to the frontend.
wasm-unsafe-eval: CSP script-src keyword that allows WebAssembly compilation without allowing JavaScript eval.
WKWebView: The system WebKit webview Tauri uses on macOS.
webkit2gtk: The WebKitGTK library Tauri uses as webview on Linux.
Developer ID Application: Apple certificate type for signing apps shipped outside the App Store.
notarization: Apple's check of a signed app, required with Developer ID; Tauri runs it when Apple credentials are set.
signing identity: Name of the keychain certificate entry used to sign (APPLE_SIGNING_IDENTITY).
ad-hoc signature: Signature with the pseudo-identity "-", with no Apple-authenticated identity.
rlimit: Per-process resource limit set with setrlimit, with a soft and a hard value.
user namespace: Linux namespace that isolates user and group IDs and capabilities; an unprivileged process can create one.
network namespace: Linux namespace with its own network devices, routing tables and firewall rules.
seccomp: Linux system-call filter (BPF program) attached to a thread and inherited by its children.
no_new_privs: Process bit set with prctl that lets an unprivileged thread install a seccomp filter.
cgroup: Linux control group: a hierarchy of processes with controllers that limit resources such as memory and CPU.
cgroup.kill: cgroup v2 file; writing 1 kills every process in the cgroup tree with SIGKILL.
Job Object: Windows kernel object that groups processes and enforces limits on them.
JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: Job limit flag: processes of the job are terminated when the last job handle closes.
sandbox-exec: macOS command that runs a program under a sandbox profile; marked deprecated by Apple.
wasm-bindgen: Rust library and CLI that generates JS glue and TypeScript declarations for wasm modules built for wasm32-unknown-unknown.
wasm-pack: Workflow tool that builds Rust-generated WebAssembly into npm packages.
wasm-unsafe-eval: CSP script-src source expression that permits WebAssembly compilation and instantiation without permitting JavaScript eval.
vite-plugin-wasm: Vite plugin that adds WebAssembly ESM integration and supports wasm-pack generated modules.
source phase imports: Import syntax (import source) that yields an uninstantiated WebAssembly.Module; used by wasm-bindgen --target module.
Cranelift IR: Cranelift's single SSA intermediate representation, used from input through codegen.
InstBuilder: Cranelift trait with one method per instruction opcode, used to build IR.
TargetIsa: Cranelift trait that carries per-target-architecture behaviour for the code generator.
ObjectModule: cranelift-object type that implements Module and writes object files.
Intrinsic: inkwell wrapper around an LLVM intrinsic id, declared in a module before calling.
OptimizationLevel: inkwell enum (None, Less, Default, Aggressive) for the LLVM code generation level.
StoreLimitsBuilder: Builder for StoreLimits: memory_size, table_elements, instances, tables, memories, trap_on_grow_failure.
ResourceLimiterAsync: Async variant of ResourceLimiter, installed with Store::limiter_async; it requires the async APIs.
increment_epoch: Engine method that adds 1 to the global epoch counter; the host calls it, for example from a timer thread.
UpdateDeadline: Value an epoch-deadline callback returns: the ticks to add to the deadline, and whether to continue or yield.
hostcall fuel: Per-call byte budget for data a component guest passes to the host (default 128 MiB), set with Store::set_hostcall_fuel.
OutOfFuel: Trap variant raised when wasm configured to consume fuel runs out of it.
Interrupt trap: Trap variant for execution that has run too long and may be interrupted.
llvm-sys: Rust crate with raw bindings to LLVM's C API; its version number encodes the LLVM version (231 = LLVM 23.1.x).
inkwell: Safe, strongly typed Rust wrapper over llvm-sys; selects the LLVM version with a llvmM-N cargo feature.
llvm-config: LLVM tool that llvm-sys runs to find the libraries and compiler options needed to link LLVM.
strict-versioning: llvm-sys cargo feature that fails the build unless the LLVM version matches the crate version exactly.
cranelift-module: Cranelift crate that manages compiling multiple functions and data objects together; ObjectModule implements its Module trait.
cranelift-frontend: Cranelift crate with utilities for building Cranelift IR (the FunctionBuilder layer).
cranelift-native: Cranelift crate that detects the host machine to configure a TargetIsa.
ObjectBuilder: cranelift-object builder that takes an ISA and produces an ObjectModule; rejects wasm and unknown binary formats.
OptLevel: Cranelift opt_level setting with values none, speed and speed_and_size.
regalloc_algorithm: Cranelift setting that picks the register allocator: backtracking or single_pass.
trapnz: Cranelift instruction that traps with a trap code when its operand is non-zero.
block argument: Cranelift's replacement for LLVM phi nodes: values passed to a basic block like call arguments.
AppContainer: Windows execution environment that isolates an app from files, devices, processes and the network unless access is granted.
RLIMIT_AS: rlimit for the virtual address space of a process.
RLIMIT_CPU: rlimit for CPU seconds used by a process; not wall-clock.
memory.max: cgroup v2 file with the hard memory limit of a cgroup.
memory.high: cgroup v2 file with a throttle limit that never invokes the OOM killer.
SECCOMP_RET_KILL_PROCESS: seccomp filter action that kills the whole process (Linux 4.14+).
uid_map: /proc/PID file that defines the user ID mapping of a user namespace; writable once.
cgroup delegation: Handing a cgroup sub-tree to an unprivileged user or a cgroup namespace.
App Sandbox: Apple's supported sandbox feature for apps, named as the replacement for sandbox-exec.
JOB_OBJECT_LIMIT_PROCESS_MEMORY: Job limit flag: per-process committed-memory limit.
JOB_OBJECT_LIMIT_JOB_MEMORY: Job limit flag: job-wide committed-memory limit.
TerminateJobObject: Win32 function that terminates all processes of a job.
JOB_OBJECT_LIMIT_ACTIVE_PROCESS: Job limit flag: maximum number of simultaneously active processes.
tauri-action: Official GitHub Action (tauri-apps/tauri-action) that runs tauri build and creates a release.
dangerousDisableAssetCspModification: Tauri config option listing CSP directives Tauri must not change with nonces or hashes.
assetProtocol: Tauri config (app.security.assetProtocol) that enables the asset: protocol and its file scope.
app-specific password: Apple ID password for one app, given as APPLE_PASSWORD for notarization.
--target bundler: Default wasm-bindgen output: the wasm module is treated as an ES module that a bundler must load; the guide names only webpack (and Rolldown with a plugin) as known to work.
--target web: wasm-bindgen output that loads as a native ES module in a browser without a bundler step and needs a manual init() call.
wasm-bindgen-cli: Crate that provides the wasm-bindgen command line tool; its version must match the wasm-bindgen library crate.
wasm-opt: Binaryen's optimizer; wasm-pack downloads and runs it on the output and can skip it with --no-opt.
tauri-driver: Cross-platform WebDriver wrapper that Tauri provides, driving the platform's native WebDriver server (WebKitWebDriver on Linux, Edge Driver on Windows).
WebKitWebDriver: WebKit's WebDriver server binary that tauri-driver uses on Linux; Debian packages it as webkit2gtk-driver.
msedgedriver: Microsoft Edge Driver binary that tauri-driver looks for on the PATH on Windows; its version must match Edge.
msedgedriver-tool: Tool that downloads the Edge Driver version matching the installed Edge.
@wdio/tauri-service: WebdriverIO service for Tauri apps, the recommended WebDriver route; it can run an embedded WebDriver server, so it also works on macOS.
xvfb-run: Runs a command under a fake X display (Xvfb), so a Tauri app can run headless on Linux CI.
mockIPC: Function in @tauri-apps/api/mocks that intercepts IPC requests from the frontend.
mockWindows: Function in @tauri-apps/api/mocks that creates fake window labels.
clearMocks: Function in @tauri-apps/api/mocks that undoes mock state; call it after each test.
addInitScript: Playwright page method that runs a script before the page's own scripts, used to set up mocks early.
linker-flavor: rustc codegen option (-C linker-flavor) that picks the linker family and command-line syntax, for example msvc or lld-link.
RLIMIT_RSS: rlimit for a process's resident set size; on macOS the system only prefers to reclaim memory from processes over it.
