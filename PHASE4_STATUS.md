# Phase 4 status

## Implemented

- Added and exactly pinned `tiny_http_dh = 0.12.4`.
- Disabled default features and enabled no TLS features.
- Added `src/http_transport/tiny_http_dh.rs` as the sole application module that imports `tiny_http_dh`.
- Added application-owned transport types and traits in `src/http_transport/mod.rs`: `HttpTransport`, `IncomingRequest`, `HttpHeader`, `HttpResponse`, and `TransportError`.
- Bound the listener explicitly to `127.0.0.1:<port>`.
- Configured the worker pool explicitly: minimum 1 thread, maximum 2 threads, maximum queue 16.
- Added a single synchronous application receive/dispatch loop in `server.rs`.
- Requests are received and dispatched on the main application thread. Prism context and backend are retained there and are not passed to transport workers.
- Response-send failures are logged and do not stop the request loop. Listener receive failures are returned as a descriptive service error instead of panicking.
- The temporary Phase 4 handler returns HTTP 501 for every request. Routing and API behaviour are deferred to Phase 5.
- Added unit tests for loopback address, worker-pool bounds, and application response data.

## Transport and concurrency notes

`tiny_http_dh`'s worker pool dispatches accepted connections; `Server::recv()` yields requests to the caller. The application calls `recv()` and dispatches one request at a time on its main thread. The adapter converts the library's request and response types into application-owned types. No `tiny_http_dh` types appear in `protocol.rs`, `server.rs`, `speech`, or `main.rs`.

The listener is always created from `127.0.0.1`, not `0.0.0.0` or a wildcard address.

When the pool reaches two workers, additional connection tasks are queued up to 16; excess connections are dropped by the library rather than queued without bound.

## Validation

This environment does not contain Cargo or a Windows MSVC toolchain. Phase 4 has not been compiled or tested here.

On Windows, run:

```powershell
cargo fmt
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo run --release
```

Expected runtime behaviour:
- Prism initialises and reports the selected backend (or reports none without preventing server startup).
- The server prints `Listening on http://127.0.0.1:8080/` (or the configured port).
- `curl.exe -i http://127.0.0.1:8080/` receives HTTP 501 with `API not implemented yet`.
- The listener is not reachable through a non-loopback interface.

The request/response smoke test is a manual validation step; no integration tests are added, in accordance with the plan.

## Next phase

Phase 5 replaces the temporary 501 handler with the transport-independent protocol implementation for `POST /speak` and `POST /refresh`.
