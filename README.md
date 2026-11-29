# SpeechService — Phase 3

Phase 3 implements the application-owned speech interface and the Prism adapter. HTTP transport and API routing are intentionally deferred to Phases 4 and 5.

## Build configuration

- Target: `x86_64-pc-windows-msvc`
- Prism binding: `prismer = "=0.1.7"`
- Prism linking: shared library
- `PRISM_LIB_DIR`: project root via `.cargo/config.toml`
- Required project-root native files: matching x64 MSVC `prism.dll` and `prism.lib`
- Default configured port: `8080` (parsed and displayed; no listener yet)

## Build and validation

```powershell
cargo fmt
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo run --release
```

The executable initializes Prism, attempts automatic backend selection, and speaks a short proof-of-concept sentence when a backend is available. If no backend can be selected, it reports the condition and remains running until Enter is pressed. Prism context initialization failure remains fatal.

## Speech abstraction

`src/speech/mod.rs` defines the application-owned `SpeechService` interface. Protocol code should depend on this interface, not on `prismer`.

`src/speech/prism.rs` implements `PrismSpeechService`. It:
- calls `Prism::create_best()` for automatic backend selection;
- calls `Backend::speak(text, interrupt)` for speech-only output;
- records the backend's human-readable name;
- supports refresh by re-running automatic selection.

## Ownership and thread confinement

The caller owns `Prism`. `PrismSpeechService<'prism>` borrows the context and stores a `Backend<'prism>` that borrows from it. This is a compiler-checked lifetime relationship, not a self-referential struct.

Keep the Prism context and adapter on the application thread. Never send Prism objects to HTTP worker threads or wrap them in `Arc<Mutex<_>>`. Declare the Prism context before the adapter so the adapter is dropped first.

## Refresh semantics

The chosen policy is **drop then recreate**:

1. Drop the existing backend.
2. Clear the reported backend name.
3. Call `Prism::create_best()`.
4. On success, retain the new backend and name.
5. On failure, retain no backend; a later refresh may retry.

This avoids overlapping backend instances. The trade-off is that a failed refresh temporarily leaves speech unavailable.

## Tests

The fake speech service tests the application-level state transitions. The generic drop-before-create helper in the Prism adapter has tests proving that the previous value is dropped before the replacement provider runs and that a failed replacement leaves the slot empty.

## Distribution

Keep `prism.dll` beside the eventual release executable. `prism.lib` is a link-time input and is not needed at runtime. The complete transitive DLL dependency closure still requires a Windows binary audit before release.
