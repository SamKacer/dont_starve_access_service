# Phase 2 status

## Implemented

- Added the planned module skeleton:
  - `config.rs`
  - `errors.rs`
  - `protocol.rs`
  - `server.rs`
  - `speech/mod.rs`
  - `http_transport/mod.rs`
- Kept the Phase 1 Prism proof-of-concept executable intact, apart from parsing and reporting `--port`.
- Added crate-level `forbid(unsafe_code)` and Clippy denies for `unwrap_used`, `expect_used`, and `as_conversions`.
- Added a standard-library-only configuration parser with default port 8080 and strict `--port PORT` handling.
- Added typed application/configuration/speech errors and central numeric HTTP status mapping.
- Added an in-memory fake speech service for unit tests.
- Added `rustfmt.toml` and `.gitignore`.
- Kept `prismer` pinned exactly to `0.1.7`; no new runtime dependencies were introduced.
- Kept shared Prism linking and the root-relative `PRISM_LIB_DIR` setting from Phase 1.

## Phase 2 completion\n\nPhase 2 was subsequently validated on Windows: the user reported that formatting completed, all 10 tests passed, Clippy passed with `-D warnings`, and the release build succeeded. Phase 3 implementation is now layered on this validated baseline.\n\n## Intentionally not implemented in Phase 2

- No `tiny_http_dh` dependency or adapter: that belongs to Phase 4.
- No real Prism `SpeechService` implementation: that belongs to Phase 3.
- No HTTP routing or request validation: that belongs to Phase 5.
- No application request loop: it depends on the later speech and transport phases.

## Validation limitations

This build environment does not contain `cargo`, `rustc`, or `rustfmt`, so compilation, formatting, Clippy, and unit-test execution could not be performed here.

A `Cargo.lock` could not be generated honestly without Cargo resolving the full transitive dependency graph. The direct application dependency remains exactly pinned in `Cargo.toml`. Generate and commit the lockfile on the Windows development machine with:

```powershell
cargo generate-lockfile
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Phase 2 should be considered source-implemented but not build-validated until those commands pass.

## Follow-up fixes from Windows validation output

- Corrected `rustfmt.toml` to contain actual TOML line breaks.
- Changed placeholder-only module comments to inner module documentation (`//!`).
- Moved the module declarations into `src/lib.rs`; `src/main.rs` now imports the library API instead of declaring modules itself. This addresses the reported `clippy::duplicate_mod` diagnostic and establishes a reusable application library boundary.
- Updated `.gitignore` to ignore `/target/`, `/prism.dll`, `/prism.lib`, and PDB files.

The fixes are source-reviewed, but still require the Windows validation commands to be rerun. The original log showed that `cargo fmt --check`, `cargo test`, Clippy, and release build had not completed successfully before these corrections.
