# SpeechService — Phase 4

SpeechService is a small Windows 11 x64 local HTTP bridge to Prism speech output.

Phase 4 adds the replaceable HTTP transport. The API endpoints are not implemented yet; all requests temporarily receive HTTP 501. Phase 5 will implement `/speak` and `/refresh`.

## Build configuration

- Target: `x86_64-pc-windows-msvc`
- Prism binding: `prismer = "=0.1.7"`
- HTTP transport: `tiny_http_dh = "=0.12.4"`
- HTTP crate default features disabled; no TLS features enabled
- Prism shared-library linking through root-relative `PRISM_LIB_DIR`
- Required project-root native build files: matching x64 MSVC `prism.dll` and `prism.lib`
- Default listener port: `8080`; optional `--port PORT`

## Build and validate

```powershell
cargo fmt
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo run --release
```

The Phase 4 executable initialises Prism, keeps the speech adapter on the main application thread, and starts an HTTP listener bound only to `127.0.0.1`.

Test the temporary transport handler:

```powershell
curl.exe -i http://127.0.0.1:8080/
```

Expected response: HTTP 501 with `API not implemented yet`.

Use another port if 8080 is occupied:

```powershell
cargo run --release -- --port 9000
```

## Transport isolation

Only `src/http_transport/tiny_http_dh.rs` imports the third-party HTTP crate.

`src/http_transport/mod.rs` defines application-owned request, response, header, error, and transport interfaces. The protocol and server layers use these interfaces and do not depend on `tiny_http_dh` types.

## Binding and worker pool

The listener binds explicitly to IPv4 loopback: `127.0.0.1:<port>`.

The connection pool is configured as:

| Setting | Value |
|---|---:|
| Minimum worker threads | 1 |
| Maximum worker threads | 2 |
| Maximum queued connections | 16 |

TLS is disabled. The dependency's default features are disabled as well.

The library worker pool handles accepted connections. The application receives requests and dispatches them sequentially on the main thread. Prism objects are never sent to HTTP workers.

## Prism lifecycle

The main thread owns `Prism` and retains `PrismSpeechService` for the server lifetime. The adapter is dropped before the Prism context. A missing selected backend does not prevent the HTTP listener from starting.

## Packaging

`prism.dll` is required at runtime. `prism.lib` is required at link time but not at runtime. The complete native DLL dependency closure still needs a separate Windows release audit.
