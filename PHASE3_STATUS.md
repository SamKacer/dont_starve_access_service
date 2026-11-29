# Phase 3 status

## Implemented

- Implemented the application-owned `SpeechService` interface.
- Added `PrismSpeechService<'prism>` in `src/speech/prism.rs`.
- The adapter borrows a caller-owned `prismer::Prism` context and stores the selected `prismer::Backend<'prism>`. This avoids self-referential ownership and ensures the backend is dropped before the context.
- Startup calls `Prism::create_best()` once. A backend-selection error is non-fatal and leaves the adapter with no selected backend; Prism context initialization remains fatal in `main`.
- Speech uses `Backend::speak(text, interrupt)` and passes `interrupt` through unchanged.
- The human-readable backend name is retained and exposed through `selected_backend()`.
- Refresh uses the explicit **drop then recreate** policy. The previous backend is dropped before `create_best()` is called. A failed refresh leaves no selected backend.
- The last selection error is available through `selection_error()` for diagnostics.
- Added conversion from `SpeechError` to the application error type. Backend unavailable and refresh failure map to HTTP 503; speech operation failure maps to HTTP 500.
- Updated the fake speech service to model drop-then-recreate semantics.
- Added tests for failed-refresh state, unavailable backend, speech argument forwarding, and replacement drop ordering.

## Thread and lifetime constraints

`PrismSpeechService` retains a reference to `Prism` and a backend borrowing from it. It is intended to be constructed and used on the main application thread. Do not move the adapter, context, or backend into HTTP worker threads, and do not wrap them in `Arc<Mutex<_>>`.

The executable declares `Prism` before the adapter, so normal reverse local-variable drop order destroys the adapter/backend before the Prism context.

## Validation

The source was implemented against the API already exercised by the Phase 1 proof of concept (`Prism::new`, `create_best`, `Backend::name`, and `Backend::speak`). This environment does not contain Cargo or the Windows native toolchain, so Phase 3 has not been compiled or tested here.

On Windows, run:

```powershell
cargo fmt
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo run --release
```

Confirm that the selected backend speaks the test sentence. Also test startup with no available speech backend if practical: the process should remain alive and report no selected backend. Refresh will be exercised through the application interface in the later HTTP/API phases.

## Scope not included

- No HTTP server or endpoints (Phases 4 and 5).
- No cross-thread Prism access.
- No integration, property-based, or fuzz tests.
