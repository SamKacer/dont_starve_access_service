# dont_starve_access_service

Dont Starve Access Service is a small Windows 11 x64 local HTTP bridge to Prism speech output.

The service exposes a local HTTP API over a replaceable transport. The listener binds only to `127.0.0.1`; Prism operations remain serialized on the application thread. Unit tests cover configuration parsing, request validation, route dispatch, response contracts, error mapping, and speech-service lifecycle behaviour.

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

The executable initialises Prism, keeps the speech adapter on the main application thread, and starts an HTTP listener bound only to `127.0.0.1`.

## Logging

- All runtime logs are written to `dont_starve_access_service.log` in the same directory as the running executable.
- The log is created or truncated on every service start.
- If a previous `dont_starve_access_service.log` exists, it is renamed to `dont_starve_access_service.log.1` before the new log is opened.
- Any existing `dont_starve_access_service.log.1` is deleted first, so exactly one backup is retained.
- Each HTTP request produces one line containing its method, URL path, HTTP status (or `0` if the response could not be sent), and dispatch duration in milliseconds.
- Query strings and request bodies are not written to the request log.
- Startup, backend-selection, listener, and transport errors are also logged.
- Log lines are flushed immediately.

## Unit tests

The unit suite covers:

- Default and boundary port parsing, plus invalid command-line values.
- Loopback address construction and transport response building.
- Route dispatch, unsupported methods, unknown paths, and `Allow` headers.
- `interrupt` defaults, accepted values, and malformed, duplicate, or unknown query parameters.
- Required, malformed, duplicate, oversized, mismatched, incomplete, empty, and invalid UTF-8 request bodies.
- Body-size boundary handling and response content types and JSON schemas.
- Speech forwarding, backend-unavailable and speech-failure mappings, and refresh recovery.
- Drop-before-recreate backend replacement semantics and application error status mappings.
- Log-file rotation, single-backup retention, and per-request log fields.

All tests are module-level unit tests. No integration, property-based, or fuzz tests are included.

## HTTP API

### `POST /speak`

- Request body: non-empty UTF-8 text.
- Required header: one valid decimal `Content-Length`.
- Maximum body: 65,536 bytes.
- Optional query: `interrupt=true` or `interrupt=false`; defaults to `false`.
- Unknown or duplicate query parameters are rejected.
- Success: empty HTTP 200 response.

Examples:

```powershell
curl.exe -i -X POST --data-binary "Hello from Dont Starve Access Service" http://127.0.0.1:8080/speak
curl.exe -i -X POST --data-binary "Interrupting speech" "http://127.0.0.1:8080/speak?interrupt=true"
```

### `POST /refresh`

Drops the currently selected backend and repeats Prism backend selection.

- Success: HTTP 200, JSON such as `{"backend":"NVDA"}`.
- Failure: HTTP 503, JSON `{"error":"no_backend_available"}`. No backend remains selected after a failed refresh.
- Query parameters are rejected.

```powershell
curl.exe -i -X POST http://127.0.0.1:8080/refresh
```

### Status codes

| Status | Meaning |
|---|---|
| 200 | Speech completed or backend refreshed |
| 400 | Invalid request, headers, query, or body |
| 404 | Unknown path |
| 405 | Unsupported method on a known endpoint (`Allow: POST`) |
| 413 | Body exceeds 65,536 bytes |
| 500 | Speech backend operation failed |
| 503 | No speech backend is selected |

The server continues after request-level validation and speech errors.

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

## Native runtime files

`prism.dll` is required at runtime. `prism.lib` is required at link time but not at runtime. The complete native DLL dependency closure has not been audited as part of this version.


### Log format

Each log event is written as two lines: a local date/time timestamp (including the machine's UTC offset), followed by the severity and message. For example:

```text
2026-11-29 16:50:06.826 +00:00
[INFO] Dont Starve Access Service starting
```
