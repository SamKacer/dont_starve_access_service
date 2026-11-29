# SpeechService — Phase 2 project skeleton

This is the Phase 2 milestone of the Python-to-Rust SpeechService migration. It establishes the module boundaries, configuration and error types, strictness rules, and a fake speech service for unit testing. The executable still runs the Phase 1 Prism proof of concept; HTTP serving is implemented in later phases.

## Current configuration

- Target: `x86_64-pc-windows-msvc`
- Prism binding: `prismer = 0.1.7` (exactly pinned)
- Prism linking: shared library
- `PRISM_LIB_DIR`: project root, configured in `.cargo/config.toml`
- Default service port: `8080`
- Optional port argument: `--port PORT`

Place matching x64 MSVC `prism.dll` and `prism.lib` files in the project root. The import library is needed at link time; the DLL is needed at runtime. Both files are ignored by Git.

## Build prerequisites

Build on Windows 11 x64 with:

- Rust stable and the `x86_64-pc-windows-msvc` target
- Visual Studio Build Tools with MSVC C++ tools and a Windows SDK
- The matching Prism DLL and import library

CMake and the C++ compiler are not needed to build Prism if the prebuilt library files are supplied and `PRISM_LIB_DIR` is honoured by the pinned `prism-sys` build script.

## Build and validation

```powershell
cargo generate-lockfile
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

The project-level `.cargo/config.toml` selects the Windows MSVC target by default. Run the current Phase 1 proof of concept with:

```powershell
cargo run --release
cargo run --release -- --port 9000
```

The port is parsed and displayed at this phase; the HTTP listener is not introduced until the transport phase.

## Phase 2 module boundaries

- `lib.rs`: public application module root
- `config.rs`: runtime configuration and port validation
- `errors.rs`: typed application errors and HTTP status mapping
- `speech/mod.rs`: application-owned speech interface and test fake
- `http_transport/mod.rs`: reserved application-owned transport boundary
- `protocol.rs`: reserved transport-independent API protocol layer
- `server.rs`: reserved application request-loop orchestration

No module outside a future HTTP adapter should import `tiny_http_dh`. No application code uses raw Prism FFI.

## Prism shared-library files

The project root must contain matching `prism.dll` and `prism.lib` files from the same x64 MSVC Prism build. Distribute `prism.dll` alongside the eventual release executable. Audit the DLL dependency closure before release; the actual runtime dependency set has not yet been established.

## Phase scope

Phase 2 does not implement the HTTP server, API endpoints, or the real Prism speech adapter. Those are later phases in `speechservice_implementation_plan.md`.
