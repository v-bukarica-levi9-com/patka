---
question: "For a Rust (stable) compiler CLI built for x86_64-pc-windows-msvc that links generated object files into executables on the end user's Windows x86_64 machine: which linker options exist (MSVC link.exe from the Build Tools, lld-link from LLVM, linking with /NODEFAULTLIB against kernel32.lib only), which import libraries each one needs and where they come from, and what the licence terms say about installing or redistributing the MSVC Build Tools, lld-link and the Windows SDK import libraries? Give at most 10 facts, each with one short quote (one sentence) copied exactly from its source page."
asked_by: the intake review (D-64 (Q-31 and the owner's decision of 2026-12-23): the Windows CLI links with the user's installed MSVC Build Tools and Windows SDK and documents the prerequisite and the Visual Studio licence; F-23.)
researched: 2026-12-23
kind: research
---
# Linking object files into Windows x86_64 executables from a Rust CLI: link.exe, lld-link, /NODEFAULTLIB and licences

rustc itself drives either link.exe (flavor msvc) or lld-link (flavor lld-link); both take the same Windows option syntax, and lld-link reads import libraries (.lib) like link.exe. With /NODEFAULTLIB only the libraries you name are searched, and without the C runtime you usually need /ENTRY; kernel32.lib is the import library for kernel32.dll. rustup's own guidance is that linking needs a linker plus Windows API import libraries, both obtained through Visual Studio / Build Tools plus the Windows SDK. Licence: LLVM (lld) is Apache-2.0 with LLVM Exceptions; the Build Tools alone need an existing Visual Studio licence per rustup's book, and Community edition is not free for proprietary enterprise use. NOT FOUND: the text of the Build Tools licence terms (page returned no text), the Windows SDK licence terms and any statement whether the SDK import libraries (kernel32.lib) may be redistributed; the VS 2022 Distributable List I read names VC\redist runtime files but I saw no link.exe or SDK .lib in it. Also not found: which SDK folder holds kernel32.lib (taken from the glossary only), and where Rust ships rust-lld for windows-msvc (only the Linux x86_64 -C link-self-contained text was found).

## Facts

- To build an exe for an msvc target, Rust needs a linker, libraries and Windows API import libraries, which the rustup book says come through Visual Studio. (version rustup book (current), 2026-12-23)
  > To compile programs into an exe file, Rust requires a linker, libraries and Windows API import libraries.
  Source: https://rust-lang.github.io/rustup/installation/windows-msvc.html

- The rustup book says Build Tools alone (no IDE) require an existing licence to a Visual Studio edition. (version rustup book (current); Visual Studio 2022, 2026-12-23)
  > However this requires you already have a license to the Community, Professional or Enterprise edition.
  Source: https://rust-lang.github.io/rustup/installation/windows-msvc.html

- The Visual Studio Community edition that rustup-init installs automatically is not free for proprietary enterprise use. (version rustup book (current), 2026-12-23)
  > It is free for individuals, academic and open source use, but not for other uses, such as in proprietary enterprise software.
  Source: https://rust-lang.github.io/rustup/installation/windows-msvc.html

- rustc can drive lld-link, the LLVM lld in link.exe-compatible mode, through the linker-flavor codegen option (the other Windows flavor is msvc, which runs link.exe). (version rustc book (current stable), 2026-12-23)
  > use the LLVM lld executable with the -flavor link flag for Microsoft
  Source: https://doc.rust-lang.org/rustc/codegen-options/index.html

- lld-link can read import libraries, so it links against DLLs the same way link.exe does, by name or by ordinal. (version lld 24.0.0git docs, 2026-12-23)
  > LLD can read import libraries needed to link against DLL.
  Source: https://lld.llvm.org/windows_support.html

- /NODEFAULTLIB removes all libraries not named on the command line, so a kernel32.lib-only link must name kernel32.lib explicitly. (version MSVC linker (msvc-170), 2025-04-17)
  > Unless an optional library name is provided, the /NODEFAULTLIB linker option removes all libraries not explicitly specified on the linker command-line.
  Source: https://learn.microsoft.com/en-us/cpp/build/reference/nodefaultlib-ignore-libraries?view=msvc-170

- Without the C runtime (after /NODEFAULTLIB) the entry point must usually be set with /ENTRY. (version MSVC linker (msvc-170), 2025-04-17)
  > If you use /NODEFAULTLIB to build your program without the C run-time library, you may also have to use the /ENTRY option to specify the entry-point function in your program.
  Source: https://learn.microsoft.com/en-us/cpp/build/reference/nodefaultlib-ignore-libraries?view=msvc-170

- Microsoft documents kernel32.lib as the import library for kernel32.dll (shown for LoadLibraryA); the page does not say which package ships it. (version Win32 API docs, 2023-02-09)
  > Library Kernel32.lib DLL Kernel32.dll
  Source: https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibrarya

- lld (LLVM) is licensed under Apache-2.0 with LLVM Exceptions, which permits redistribution in source or object form under the Apache conditions. (version LLVM (current LICENSE.txt), 2026-12-23)
  > The LLVM Project is under the Apache License v2.0 with LLVM Exceptions:
  Source: https://llvm.org/LICENSE.txt

- Microsoft's Distributable List allows copying only the listed files, unmodified, and only for validly licensed Enterprise, Professional or Community editions; it is not a general permission to redistribute Build Tools. (version Visual Studio 2022, 2025-11-11)
  > If you have a validly licensed copy of such software, you may copy and distribute with your program the unmodified form of the files listed below, subject to the License Terms for the software.
  Source: https://learn.microsoft.com/en-us/visualstudio/releases/2022/redistribution

## Terms

- **linker-flavor**: rustc codegen option (-C linker-flavor) that picks the linker family and command-line syntax, for example msvc or lld-link. (https://doc.rust-lang.org/rustc/codegen-options/index.html)
