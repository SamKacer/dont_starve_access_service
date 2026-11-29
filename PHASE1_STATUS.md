# Phase 1 status

## Implemented in this deliverable

- Created a Rust binary crate.
- Pinned `prismer` to version `0.1.7`.
- Configured the default shared-library linkage by omitting the `static` feature from `prismer` in `Cargo.toml`.
- Added `.cargo/config.toml`; it sets `PRISM_LIB_DIR` to the project root using Cargo’s `relative = true` environment setting.
- Documented that the root must contain matching `prism.dll` and `prism.lib` files; the DLL alone is not the MSVC link-time import library.
- Configured the intended target as `x86_64-pc-windows-msvc`.
- Added a minimal proof-of-concept using:
  - `Prism::new()`
  - `Prism::backend_count()`
  - `Prism::create_best()`
  - `Backend::name()`
  - `Backend::speak(text, false)`
- Kept the backend alive until user input, because Prism documents that speech can stop when a backend is dropped.
- Enabled application-crate unsafe-code and Clippy restrictions.
- Documented build prerequisites, execution, and DLL dependency audit procedure.

## Not verified

This environment is Linux and has no Rust/Cargo, MSVC linker, Windows SDK, or network access. Consequently:

- `cargo check` / `cargo build` were not run.
- The Windows MSVC target was not compiled.
- The prebuilt shared-library path has not yet been exercised against the user's actual `prism.dll` / `prism.lib` pair.
- Actual backend selection was not observed. Prism's project documentation says `create_best()` chooses the user's running screen reader or a speech engine otherwise; the Prismer project lists NVDA, JAWS, ZoomText, SAPI, OneCore, UI Automation and other Windows backends.
- Speech output was not tested.
- The resulting executable's DLL imports were not inspected.
- The MSVC C/C++ runtime linkage has not been established.

## Phase 1 completion gate

Phase 1 remains open until a Windows 11 x64 development machine completes the README build and runtime steps, records the selected backend, and inspects the executable's full non-system DLL dependency requirements.
