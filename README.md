# SpeechService — Phase 1 Prism proof of concept

This project is the first implementation milestone for the Python-to-Rust SpeechService migration. It is intentionally not the HTTP server yet.

It validates the native Prism Rust binding on Windows x64:

1. Initialise Prism.
2. Report the Prism version and registered backend count.
3. Select the best available backend with `Prism::create_best()`.
4. Report the actual backend name.
5. Request speech-only output using `Backend::speak(text, false)`.
6. Keep the backend alive until Enter is pressed.

The project pins `prismer` to `0.1.7` and uses its default shared-library linkage. `PRISM_LIB_DIR` is configured in `.cargo/config.toml` to point to the project root. Place the prebuilt Prism library files there before building. On Windows, this normally means both `prism.dll` (runtime library) and the matching `prism.lib` (MSVC import library used by the linker). The DLL and import library must come from the same Prism build and match the `x86_64-pc-windows-msvc` target and the API expected by `prismer` 0.1.7.

## Required build environment

Build this proof of concept on Windows 11 x64 with:

- Rust stable toolchain.
- Rust target `x86_64-pc-windows-msvc`.
- Visual Studio Build Tools with the Desktop development with C++ workload.
- Windows 10/11 SDK.
- C++23-capable MSVC compiler.
- CMake 3.24 or later.
- Git, including support for cloning submodules where required by the Prism build.

The Visual Studio IDE is not required.

## Build

Open a Developer PowerShell for Visual Studio (or a PowerShell session where the MSVC tools and Windows SDK are available).

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release
```

The `.cargo/config.toml` selects `x86_64-pc-windows-msvc` by default. The first successful Cargo build will generate `Cargo.lock`; commit that lockfile so the transitive dependency versions are fixed for subsequent builds.

Run:

```powershell
cargo run --release
```

The program should print the Prism version, registered backend count, and selected backend name, then request speech output. Press Enter only after listening to the result; the Prism documentation notes that some backends stop speaking when the backend is destroyed.

## Shared-library and dependency check

The manifest uses the default shared-library linkage. `.cargo/config.toml` sets `PRISM_LIB_DIR` to the project root, so Cargo tells `prism-sys` to use the prebuilt library there instead of running Prism's CMake build. The directory must contain the matching MSVC import library (`prism.lib`) at build time and the corresponding runtime DLL (`prism.dll`) at runtime. A DLL by itself is not normally sufficient for MSVC link-time resolution.

Run the executable with `prism.dll` beside `speechservice.exe` (copy it into the release output directory for a packaging test).

This does **not** yet establish that the final executable and `prism.dll` have no other non-Windows DLL dependencies. After a successful Windows build, inspect both binaries:

```powershell
dumpbin /DEPENDENTS .\target\x86_64-pc-windows-msvc\release\speechservice.exe
dumpbin /DEPENDENTS .\prism.dll
```

For every non-Windows DLL reported, determine whether it is:
- a dependency that can be eliminated by static linkage/configuration; or
- a dependency that must be distributed beside the executable.

Inspect the dependency closure of any bundled DLL too. The acceptance rule is that no non-system DLL may be assumed to exist on the end user's machine. `prism.dll` is expected and will be distributed beside the executable; other required non-system DLLs must be eliminated or bundled.

Do not assume that using a shared `prism.dll` also settles the MSVC C/C++ runtime requirements. Verify the actual imports of both the executable and DLL. If Visual C++ runtime DLLs appear, determine whether they are covered by the supported Windows runtime installation or need to be bundled.

## Backend-selection behaviour

`Prism::create_best()` creates a new independent backend instance for the highest-priority backend that successfully initialises. The Prism project describes its intended selection behaviour as preferring a running screen reader and falling back to a speech engine.

The Prism project describes `create_best()` as selecting the user's running screen reader, or a speech engine otherwise. The Rust API describes the algorithm as creating an independent instance of the highest-priority backend that successfully initialises.

The Prismer project lists these Windows backends for `x86_64-pc-windows-msvc`: NVDA, JAWS, ZoomText, SAPI, OneCore, UI Automation, and others. The exact set in the compiled binary depends on the CMake backend configuration. This proof of concept reports the actual selected name; it does not assume a specific backend.

The Prism build exposes CMake options for backend inclusion, including `PRISM_BACKEND_DEFAULT` and per-backend `PRISM_ENABLE_*_BACKEND` switches. Record the actual enabled backend set from the Windows build output and verify selection on Windows with the relevant screen reader running and with no screen reader running.

## Current environment limitation

This deliverable was prepared in a Linux execution environment that has CMake and a C++ compiler but does not have Rust/Cargo, MSVC, the Windows SDK, or network access to download them. Therefore, no Cargo build or Windows execution could be performed here. This project is ready for the Windows build step, but Phase 1 is not considered validated until the commands above succeed on the intended Windows toolchain.

## Source references

- `prismer` 0.1.7 API: <https://docs.rs/prismer/latest/prismer/>
- Prism binding/build notes: <https://docs.rs/crate/prism-sys/latest>
- Prism project and backend/build configuration: <https://github.com/ethindp/prism>
- Rust MSVC target: <https://doc.rust-lang.org/rustc/platform-support/windows-msvc.html>
