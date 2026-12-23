---
question: "In the current wasmtime release embedded from Rust, how are execution time limits (fuel and epoch interruption) and linear memory limits (ResourceLimiter) set, how are traps reported, how stable is the embedding API across versions, and does it run on Linux aarch64?"
asked_by: the intake review (D-65 wasm32 artifact runner)
researched: 2026-12-23
kind: research
---
# Wasmtime (Rust embedding): fuel, epoch interruption, ResourceLimiter, traps, API stability, Linux aarch64

Latest stable wasmtime on crates.io is 52.0.1 (published 2026-12-22); the API docs on docs.wasmtime.dev are built from main (53.0.0-dev), so signatures below were read there and not checked against the 52.0.1 docs. Time limits: Config::consume_fuel(true) plus Store::set_fuel (deterministic, a store starts with 0 fuel and traps with Trap::OutOfFuel), or Config::epoch_interruption(true) plus Store::set_epoch_deadline and Engine::increment_epoch from another thread (cheaper, non-deterministic, traps by default); epochs and fuel do not interrupt a guest blocked in a host call, and Winch is not compatible with epochs. Memory limits: implement ResourceLimiter or use StoreLimitsBuilder (memory_size, table_elements, instances, tables, memories, trap_on_grow_failure) and install it with Store::limiter; the docs recommend a ResourceLimiter to bound memory because bulk copies check the epoch only once. Traps: every wasm fault returns a wasmtime::Error whose root cause is the non_exhaustive Trap enum (downcast_ref::<Trap>), with a WasmBacktrace attached as context (default 20 frames). Stability: a new major version every month, each major may break API and behaviour (minor breaks listed in RELEASES.md, major ones go through an RFC), patch releases keep API compatibility, and cwasm artifacts are tied to the exact version. aarch64-unknown-linux-gnu is a Tier 2 target (not Tier 1) with Cranelift fully supporting the listed proposals. Not found: a statement that fuel/epoch behave identically on aarch64 (nothing contradicts it), and the 52.0.1 versions of the API pages.

## Facts

- The newest wasmtime crate on crates.io is 52.0.1, published 2026-12-22; 52.0.0 was published 2026-12-21. Its minimum Rust version is 1.98.0. (version 52.0.1, 2026-12-23)
  > "default_version":"52.0.1"
  Source: https://crates.io/api/v1/crates/wasmtime

- The release notes for 52.0.x list 52.0.1 as released 2026-12-22 and 52.0.0 as released 2026-12-20, and say wasmtime 52 requires Rust 1.98.0. (version 52.0.0, 2026-12-20)
  > Wasmtime now requires Rust 1.98.0 to compile.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/release-52.0.0/RELEASES.md

- The API pages on docs.wasmtime.dev are generated from the main branch (version 53.0.0-dev), not from a release. Signatures in this report come from there. (version 53.0.0-dev, 2026-12-23)
  > Store wasmtime 53.0.0-dev Store Sections
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- Fuel is turned on per Engine with Config::consume_fuel(true); it is off by default. (version 53.0.0-dev, 2026-12-23)
  > By default this option is false .
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- A Store starts with 0 fuel, so the host must call Store::set_fuel before running wasm, or wasm traps at once. Most instructions cost 1 unit; nop, drop, block and loop cost 0. (version 53.0.0-dev, 2026-12-23)
  > By default a Store starts with 0 fuel for wasm to execute with (meaning it will immediately trap).
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- When fuel runs out, wasm traps. Store::get_fuel reads the remaining fuel and returns an error if fuel is not enabled. (version 53.0.0-dev, 2026-12-23)
  > Note that when fuel is entirely consumed it will cause wasm to trap.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- The fuel example detects exhaustion by downcasting the error to Trap and comparing it with Trap::OutOfFuel. (version 53.0.0-dev, 2026-12-23)
  > assert_eq!(e.downcast::<Trap>()?, Trap::OutOfFuel);
  Source: https://docs.wasmtime.dev/examples-interrupting-wasm.html

- Fuel interruption is deterministic but slower than epochs. (version 53.0.0-dev, 2026-12-23)
  > The downside is that fuel-based interruption imposes more overhead on execution, slowing down Wasm programs, than epochs do.
  Source: https://docs.wasmtime.dev/examples-interrupting-wasm.html

- The fuel left over after a trap is not exact, so the host should not reuse a Store after a trap or rely on get_fuel then. (version 53.0.0-dev, 2026-12-23)
  > Embedders which need precise fuel consumption metrics should not reuse a Store after a trap and should not rely on the precise value of Store::get_fuel in the event of a trap.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- With copy-on-write memory init (the default), instantiation can use different fuel on different platforms. Config::memory_init_cow(false) makes it the same everywhere. (version 53.0.0-dev, 2026-12-23)
  > To consume the same fuel on every platform, disable Config::memory_init_cow .
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- Config::operator_cost lets the host set the fuel cost of each wasm operator; it only matters when consume_fuel is on. (version 53.0.0-dev, 2026-12-23)
  > Configures the fuel cost of each WebAssembly operator.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- Epoch interruption is turned on with Config::epoch_interruption(true). The Engine holds one global counter that the host raises with Engine::increment_epoch, for example from a timer thread. (version 53.0.0-dev, 2026-12-23)
  > This counter lives on the Engine and can be incremented by calling Engine::increment_epoch .
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- Store::set_epoch_deadline(n) sets the deadline n ticks after the current epoch. With the default deadline of 0 the store traps at once, so a deadline must be set first. The method needs target_has_atomic=64. (version 53.0.0-dev, 2026-12-23)
  > By default a store will trap immediately with an epoch deadline of 0 (which has always “elapsed”).
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- Trapping is the default behaviour when the deadline is reached; Store::epoch_deadline_trap sets it explicitly. The alternatives are epoch_deadline_callback and, with async, epoch_deadline_async_yield_and_update. (version 53.0.0-dev, 2026-12-23)
  > This behavior is the default if the store is not otherwise configured via epoch_deadline_trap() , epoch_deadline_callback() or epoch_deadline_async_yield_and_update() .
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- Epochs are non-deterministic (wall-time based) and cheaper than fuel; the guide measures about a 10% slowdown. (version 53.0.0-dev, 2026-12-23)
  > Epoch-based interruption imposes relatively low overhead on Wasm execution; it has been measured at around a 10% slowdown.
  Source: https://docs.wasmtime.dev/examples-interrupting-wasm.html

- Lowering the epoch deadline while wasm already runs is not supported; raising it takes effect at once. (version 53.0.0-dev, 2026-12-23)
  > raising the deadline takes effect immediately but lowering it is unsupported.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- Epoch deadlines are safe against malicious guests, because the check cannot be avoided by wasm code. (version 53.0.0-dev, 2026-12-23)
  > It is safe to use epoch deadlines to limit the execution time of untrusted code.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- Bulk-data instructions such as memory.copy check the epoch only once, at the start. For strict time limits the host should bound the store's memory with a ResourceLimiter. (version 53.0.0-dev, 2026-12-23)
  > Hosts which need strict time limits for guests right now are recommended to ensure that the store’s allocated heap size (linear memory + GC heap) are bounded with a ResourceLimiter .
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- Neither epochs nor fuel interrupt wasm that is blocked in a host call. The recommended fix is async host functions with a timeout such as tokio::time::timeout. (version 53.0.0-dev, 2026-12-23)
  > Epochs (and fuel) do not assist in handling WebAssembly code blocked in a call to the host.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- Epoch interruption cannot be combined with the Winch compiler (Cranelift is the default compiler). (version 53.0.0-dev, 2026-12-23)
  > Enabling this option is not compatible with the Winch compiler.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- The guide recommends fuel when the same call must deterministically complete or trap, and epochs when speed matters more. (version 53.0.0-dev, 2026-12-23)
  > Fuel, in contrast, should be used when deterministic yielding or trapping is needed.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- Store::limiter installs the limiter. It takes a closure that returns a &mut dyn ResourceLimiter from the store data T; the limiter is meant to live inside T, for example as a StoreLimits. (version 53.0.0-dev, 2026-12-23)
  > The returned ResourceLimiter is intended to live within the T itself, for example by storing a StoreLimits .
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- A limiter only affects growth and creation after it is installed; it is not applied to resources that already exist. (version 53.0.0-dev, 2026-12-23)
  > Note that this limiter is only used to limit the creation/growth of resources in the future, this does not retroactively attempt to apply limits to the Store .
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- A new Store puts no extra limit on linear memory or tables but caps instances, memories and tables at 10,000 each. Store::limiter can override this. (version 53.0.0-dev, 2026-12-23)
  > The store will limit the number of instances, linear memories, and tables created to 10,000.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- The ResourceLimiter trait is: memory_growing(current, desired, maximum: Option<usize>) -> Result<bool> and table_growing(...) -> Result<bool> (required), plus provided memory_grow_failed, table_grow_failed, instances, tables and memories. The trait is Send. (version 53.0.0-dev, 2026-12-23)
  > pub trait ResourceLimiter: Send {
  Source: https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html

- ResourceLimiter limits memory only; CPU has to be limited with fuel or epochs. It does not cover all host allocations (Wasmtime's own data structures, embedder allocations). (version 53.0.0-dev, 2026-12-23)
  > Note that this trait does not limit 100% of memory allocated via a Store .
  Source: https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html

- memory_growing receives sizes in bytes (always multiples of 64 KiB); it is not called for shared memories. (version 53.0.0-dev, 2026-12-23)
  > Additionally this function is not invoked for shared memories at this time.
  Source: https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html

- Returning Ok(false) from memory_growing makes the wasm memory.grow instruction return -1, or makes Memory::new/Memory::grow return an error. (version 53.0.0-dev, 2026-12-23)
  > If Ok(false) is returned then this will cause the memory.grow instruction in a module to return -1 (failure), or in the case of an embedder API calling Memory::new or Memory::grow an error will be returned from those methods.
  Source: https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html

- Returning Err(e) from memory_growing makes memory.grow behave as a trap, which gives a backtrace of the request. (version 53.0.0-dev, 2026-12-23)
  > If Err(e) is returned then the memory.grow function will behave as if a trap has been raised.
  Source: https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html

- Even when the limiter returns Ok(true), growth past the memory's own maximum still fails. (version 53.0.0-dev, 2026-12-23)
  > Note that even if Ok(true) is returned, though, if desired exceeds maximum then the growth operation will still fail.
  Source: https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html

- StoreLimitsBuilder::memory_size(limit) caps each linear memory separately, in bytes. Memory is unlimited by default. (version 53.0.0-dev, 2026-12-23)
  > This limit is applied to each linear memory individually, so if a wasm module has multiple linear memories then they’re all allowed to reach up to the limit specified.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.StoreLimitsBuilder.html

- StoreLimitsBuilder also has table_elements, instances, tables and memories. The last three default to 10,000, and table_elements is unlimited by default. (version 53.0.0-dev, 2026-12-23)
  > The maximum number of instances that can be created for a Store . Module instantiation will fail if this limit is exceeded. This value defaults to 10,000.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.StoreLimitsBuilder.html

- StoreLimitsBuilder::trap_on_grow_failure(true) turns a failed memory.grow or table.grow into a trap instead of -1. It defaults to false and is not spec-compliant. (version 53.0.0-dev, 2026-12-23)
  > This operation will force memory.grow and table.grow instructions to raise a trap on failure instead of returning -1.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.StoreLimitsBuilder.html

- The documented usage is StoreLimitsBuilder::new().memory_size(..).instances(..).build() kept in the Store data, then store.limiter(|state| &mut state.limits). (version 53.0.0-dev, 2026-12-23)
  > store.limiter(|state| &mut state.limits);
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- With an async limiter (Store::limiter_async, trait ResourceLimiterAsync) the sync APIs Memory::new/grow, Table::new/grow and Func::call may not be used; the async variants are required. (version 53.0.0-dev, 2026-12-23)
  > After configuring this method it’s required that synchronous APIs in Wasmtime are no longer used, such as Func::call .
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- For component-model calls, Store::set_hostcall_fuel limits how many bytes a guest may pass to the host in one call. The default is 128 MiB. (version 53.0.0-dev, 2026-12-23)
  > The default value for this is 128 MiB.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- Errors are wasmtime::Error values. When wasm traps, the root cause (Error::root_cause) is a Trap; for host errors it is whatever the host created. (version 53.0.0-dev, 2026-12-23)
  > The “base” error or wasmtime::Error::root_cause is a Trap whenever WebAssembly hits a trap, or otherwise it’s whatever the host created the error with when returning an error for a host call.
  Source: https://docs.wasmtime.dev/api/wasmtime/enum.Trap.html

- Trap is #[non_exhaustive], so a match on it needs a wildcard arm. It has variants such as OutOfFuel, Interrupt, StackOverflow, MemoryOutOfBounds and UnreachableCodeReached. (version 53.0.0-dev, 2026-12-23)
  > Non-exhaustive enums could have additional variants added in future. Therefore, when matching against variants of non-exhaustive enums, an extra wildcard arm must be added to account for any future variants.
  Source: https://docs.wasmtime.dev/api/wasmtime/enum.Trap.html

- The doc example reads the trap with error.downcast_ref::<Trap>() and compares it with Trap::UnreachableCodeReached or Trap::StackOverflow. (version 53.0.0-dev, 2026-12-23)
  > assert_eq! ( * error.downcast_ref::<Trap>().unwrap(), Trap::UnreachableCodeReached);
  Source: https://docs.wasmtime.dev/api/wasmtime/enum.Trap.html

- Errors from wasm carry a WasmBacktrace as context by default; it is read with downcast_ref. (version 53.0.0-dev, 2026-12-23)
  > Any error which happens while WebAssembly is executing will also, by default, capture a backtrace of the wasm frames while executing.
  Source: https://docs.wasmtime.dev/api/wasmtime/enum.Trap.html

- Config::wasm_backtrace_max_frames sets how many backtrace frames are collected. The default is 20, and None switches the backtrace off. (version 53.0.0-dev, 2026-12-23)
  > The default value is 20.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- Config::max_wasm_stack limits the wasm stack (default 512 KiB) and a breach raises a stack overflow trap; it does not guarantee that the host thread has that much stack, and exhausting the thread stack usually aborts the process. (version 53.0.0-dev, 2026-12-23)
  > Exhausting the thread stack typically leads to an abort of the process.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html

- A host function or call hook can return an error to trap; an epoch callback that returns an error also terminates execution with a trap. (version 53.0.0-dev, 2026-12-23)
  > This callback should either return an UpdateDeadline , or return an error, which will terminate execution with a trap.
  Source: https://docs.wasmtime.dev/api/wasmtime/struct.Store.html

- A new major version (semver-major) is released every month, on the 20th. (version all, 2026-12-23)
  > A new major version of Wasmtime will be made available on the 20th of each month.
  Source: https://docs.wasmtime.dev/stability-release.html

- Every major release may break behaviour and API. Minor breaks are listed in RELEASES.md; major refactorings need an RFC. (version all, 2026-12-23)
  > Each major release of Wasmtime reserves the right to break both behavior and API backwards-compatibility.
  Source: https://docs.wasmtime.dev/stability-release.html

- Patch releases keep API and behaviour compatible, and are issued only for security and critical correctness bugs. (version all, 2026-12-23)
  > Patch releases are guaranteed to maintain API and behavior backwards-compatibility and are intended to be trivial for users to upgrade to.
  Source: https://docs.wasmtime.dev/stability-release.html

- Normal releases get 2 months of support and LTS releases (major divisible by 12) get 24 months. Security fixes are backported to all supported releases. Release 48 is the current LTS line (patch 48.0.12 on 2026-12-17). (version all, 2026-12-23)
  > Each release that is a multiple of 12 is considered an LTS release and is supported for 24 months. Other releases are supported for 2 months.
  Source: https://docs.wasmtime.dev/stability-release.html

- Precompiled *.cwasm files are tied to the exact Wasmtime version and must be rebuilt on upgrade. From 52.0.0 the project no longer promises cwasm compatibility across patch releases. (version 52.0.0, 2026-12-20)
  > Wasmtime no longer promises `*.cwasm` compatibility across patch releases.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/release-52.0.0/RELEASES.md

- Recent 52.0.0 changes that touch embedders: the Pulley backend must now be enabled explicitly on platforms with a native Cranelift backend, the Val/Ref types now use MaybeRooted for GC references, and Linker::resource_concurrent was removed. (version 52.0.0, 2026-12-20)
  > The Pulley compilation backend is no longer implicitly enabled on all platforms and must be explicitly enabled on platforms that have a native backend in Cranelift.
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/release-52.0.0/RELEASES.md

- 52.0.1 fixes three security bugs, including a Winch bug that lets a guest corrupt host memory and an async-fiber stack limit bug. (version 52.0.1, 2026-12-22)
  > Nested Wasm entry on an async fiber gets a fresh stack limit, guest can abort host
  Source: https://raw.githubusercontent.com/bytecodealliance/wasmtime/release-52.0.0/RELEASES.md

- The Rust embedding API is a Tier 1 (production ready) feature. (version 53.0.0-dev, 2026-12-23)
  > Embedding API Rust Embedding API C 1
  Source: https://docs.wasmtime.dev/stability-tiers.html

- aarch64-unknown-linux-gnu is a Tier 2 target (almost production ready); it lacks Tier 1 only because of continuous fuzzing. x86_64-unknown-linux-gnu is Tier 1. (version 53.0.0-dev, 2026-12-23)
  > Target aarch64-unknown-linux-gnu Continuous fuzzing
  Source: https://docs.wasmtime.dev/stability-tiers.html

- On aarch64, Cranelift supports all listed proposals including component-model, simd, threads and gc; Winch on aarch64 does not support threads, gc, reference-types, relaxed-simd and wide-arithmetic. (version 53.0.0-dev, 2026-12-23)
  > aarch64 Feature Cranelift Winch 8 mutable-globals
  Source: https://docs.wasmtime.dev/stability-tiers.html

- Tier 2 targets run tests in CI and implement everything in Tier 1. (version 53.0.0-dev, 2026-12-23)
  > Complete implementations for anything that's part of Tier 1.
  Source: https://docs.wasmtime.dev/stability-tiers.html

- aarch64-unknown-linux-musl is Tier 3, and the musl binaries are dynamically linked. (version 53.0.0-dev, 2026-12-23)
  > Target aarch64-unknown-linux-musl 2 CI testing, full-time maintainer
  Source: https://docs.wasmtime.dev/stability-tiers.html

## Terms

- **StoreLimitsBuilder**: Builder for StoreLimits: memory_size, table_elements, instances, tables, memories, trap_on_grow_failure. (https://docs.wasmtime.dev/api/wasmtime/struct.StoreLimitsBuilder.html)
- **ResourceLimiterAsync**: Async variant of ResourceLimiter, installed with Store::limiter_async; it requires the async APIs. (https://docs.wasmtime.dev/api/wasmtime/struct.Store.html)
- **increment_epoch**: Engine method that adds 1 to the global epoch counter; the host calls it, for example from a timer thread. (https://docs.wasmtime.dev/api/wasmtime/struct.Config.html)
- **UpdateDeadline**: Value an epoch-deadline callback returns: the ticks to add to the deadline, and whether to continue or yield. (https://docs.wasmtime.dev/api/wasmtime/struct.Store.html)
- **hostcall fuel**: Per-call byte budget for data a component guest passes to the host (default 128 MiB), set with Store::set_hostcall_fuel. (https://docs.wasmtime.dev/api/wasmtime/struct.Store.html)
- **OutOfFuel**: Trap variant raised when wasm configured to consume fuel runs out of it. (https://docs.wasmtime.dev/api/wasmtime/enum.Trap.html)
- **Interrupt trap**: Trap variant for execution that has run too long and may be interrupted. (https://docs.wasmtime.dev/api/wasmtime/enum.Trap.html)
