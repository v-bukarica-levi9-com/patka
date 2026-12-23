# Compile to four targets, and build each where it runs

## Context

The specification proposes macOS ARM64 (Apple silicon) as the first platform, and the client confirmed it as the
release platform. The only reason the material gives is that proposal. The factory's workers run Linux ARM64 and cannot run macOS binaries.
Users also need Windows and a portable form.

## Decision

The first release compiles to `aarch64-apple-darwin` (the release target), `aarch64-linux-gnu` (used by the factory for
every check), `x86_64-pc-windows-msvc` and `wasm32`. Each native artifact is built and run on its own platform. The
macOS and Linux CLIs do not cross-compile to Windows. On Windows the CLI links with the MSVC Build Tools (`link.exe`)
and the Windows SDK that the user installed. The CLI ships no Microsoft file. Other architectures are out of scope.

## Consequences

- Most checks run on Linux ARM64 in the factory. macOS and Windows runs need machines that the client provides.
- Windows users must install the Build Tools first. `docs/install-windows.md` explains it, and a missing linker gives
  the code `LINKER_NOT_FOUND`.
- Every extra target multiplies the end-to-end runs.

## Alternatives

- wasm32 in the first release and Windows x86_64 in the next iteration: not chosen.
- Windows and wasm32 both later: not chosen.
- Every OS on both ARM64 and x86_64, plus wasm32: not chosen.
- Cross-compiling Windows artifacts from macOS or Linux with `lld-link`, or targeting MinGW (`x86_64-pc-windows-gnu`): not chosen. Artifacts are built and checked on Windows.
- Bundling `lld-link` with the CLI: not chosen. It still needs the Windows SDK libraries on the machine.
- Shipping the MSVC linker or the SDK import libraries with the CLI: not chosen. The CLI ships no Microsoft file.
