# Native WebSocket runtime

## Module boundaries

| Module | Responsibility |
| --- | --- |
| `runtime.rs`, `runtime/owner.rs` | Runtime ownership and the single native WebSocket thread: shutdown, `perform`, completion dispatch and `poll` |
| `websocket/connector.rs`, `websocket/connection.rs` | WebSocket submission capability and the caller/owner I/O endpoints, including independent send completion |
| `websocket/registry.rs`, `websocket/session.rs` | Resident native connections, handshake and frame I/O |
| `websocket/readiness.rs` | I/O admission, extra socket interests and applying the shared poll's readiness results |
| `websocket/standalone.rs` | Convenience owner using the same runtime for standalone callers |
| `dns_adapter.rs`, `tls.rs` | Shared DNS and TLS configuration |

The owner dispatches WebSocket work and keeps completed handshakes resident until
the connection ends. Only `runtime/owner.rs` calls `perform`, `messages` and
`poll`. Read that file first when investigating WebSocket scheduling or thread
shutdown.

Public exports remain at `moli_curl::*` for HTTP/runtime and
`moli_curl::websocket::*` for WebSocket. Neither protocol's request capability
owns the native thread. Shared owner counters live in `runtime/diagnostics.rs`;
the diagnostics switch and log fields below remain compatible.

`moli-curl` owns native connections and frame I/O. Browser message assembly,
UTF-8 checks, command admission and the close handshake live in `moli-websocket`.
The native owner keeps reads and writes independent and parks I/O after AGAIN
until the corresponding socket is signalled. It shares one spare receive Vec;
successful reads transfer that Vec to the event consumer.

## TLS trust

On macOS, HTTPS, WSS, and HTTPS proxy connections use libcurl's Apple SecTrust
integration by default. AWS-LC still handles TLS; SecTrust evaluates certificate
trust through the operating system. The pinned curl-rust build enables this
integration and avoids automatically selecting a CA file or directory, which
would disable libcurl's default SecTrust selection.

An explicit `CurlTlsConfig::ca_cert` (`--ca-cert` in the CLI) takes precedence
over certificate environment variables. Otherwise, `SSL_CERT_FILE` and
`SSL_CERT_DIR` select file-based verification for both origins and HTTPS proxies.
These explicit sources use the existing TLS backend's verifier, without adding
the system trust store. Certificate-chain and hostname verification remain
enabled by default. Other platforms retain their existing trust configuration.

The `macOS TLS trust` workflow builds the AWS-LC/SecTrust combination on
`macos-latest`. Its `apple_sectrust` integration test covers HTTPS, WSS,
HTTPS proxy verification, rejected chains and hostnames, and CA file/directory
overrides. It checks libcurl's verifier diagnostics during real local handshakes.
The test is ignored in normal runs because it temporarily installs a test CA in
the system keychain and administrator trust domain; it is restricted to ephemeral
macOS CI runners. Admin trust settings look up certificates in the system keychain,
so a temporary user keychain cannot supply this trust anchor. The test first checks
system trust with `security verify-cert`, then cleans up its trust setting and
deletes only its generated CA by fingerprint. A normal macOS test also checks that
Apple's verifier accepts the generated chain with an explicit anchor and rejects
incorrect anchors and hostnames, without modifying any keychain or trust setting.

## Enable counters

Set `MOLI_CURL_WEBSOCKET_DIAGNOSTICS=1` before creating the runtime and enable
INFO logging for the `moli_curl_websocket` tracing target. The owner emits an
aggregate about once per second and a final partial window when it exits.
Diagnostics are disabled by default; disabled diagnostics do not request
per-turn or per-poll timestamps. Counters are maintained on the owner thread.

| Fields | Meaning |
| --- | --- |
| `owner_thread` | Identifies the owner when more than one runtime emits reports |
| `turns`, `progressed_turns` | Owner rounds and rounds with native WebSocket I/O progress |
| `sessions` | Attached sessions, including opening handshakes |
| `read_bytes`, `written_bytes` | Payload bytes returned by receive / consumed by native send |
| `read_frames`, `written_frames` | Completed native frames; a fragmented browser message has multiple frames |
| `read_again`, `write_again` | Native operations that returned AGAIN |
| `receive_allocations` | Allocations of the owner's receive buffer |
| `polls`, `zero_timeout_polls` | All poll calls and calls explicitly requested with zero timeout |
| `requested_wait_ns`, `actual_wait_ns`, `max_wait_ns` | Sum of requested waits, sum of actual poll durations, maximum actual duration |
| `fast_no_io_polls`, `max_fast_no_io_streak` | Positive-timeout polls returning in less than 100 microseconds after a round without WebSocket I/O progress; total and longest consecutive streak |

Zero-timeout polls are expected while draining buffered work. A long sequence
of fast positive-timeout polls together with AGAIN and no byte/frame progress
is useful evidence for investigating a busy loop. Command and handshake
wakeups can also return early, so this counter is a diagnostic hint rather
than an automatic failure condition. Streaks carry over between log windows.
Actual poll duration includes time executing the poll call and time descheduled;
it is not a measurement of sleeping time alone. Compare it with owner CPU time.

Logs contain aggregate counts, with no URLs, request headers or payloads.
The current binding does not expose a TLS operation's actual cross-direction
wait. Ordinary WSS/backpressure coverage does not prove that all TLS wait
directions have been exercised.

## Local workload

Build the standalone probe once:

```sh
cargo build --release -p moli-curl --example websocket_owner_probe
```

Run individual workloads using the same duration:

```sh
target/release/examples/websocket_owner_probe --scenario idle --idle 128 --seconds 3
target/release/examples/websocket_owner_probe --scenario active --idle 1 --seconds 3
target/release/examples/websocket_owner_probe --scenario active --idle 32 --seconds 3
target/release/examples/websocket_owner_probe --scenario active --idle 128 --seconds 3
target/release/examples/websocket_owner_probe --scenario slow-read --idle 0 --seconds 3
target/release/examples/websocket_owner_probe --scenario wss --idle 0 --seconds 3
MOLI_CURL_WEBSOCKET_DIAGNOSTICS=1 target/release/examples/websocket_owner_probe --scenario active --idle 128 --seconds 3
```

`--idle` counts quiet connections; active scenarios add one connection. The
total must be between 1 and 255. The peer and owner run in separate threads
inside the probe. `slow-read` spaces peer reads by 2 ms to create send
backpressure. `wss` pauses native reading for 100 ms during the measured window,
then resumes it; its generated certificate is used only for the local fixture.

The probe validates payload content and reports elapsed time, transferred
payload bytes, MiB/s and owner-thread CPU time. On Linux, CPU time comes from
the owner's `/proc/self/task/*/schedstat`; on other platforms it is unavailable.
It excludes a fixed warmup and connection teardown. Native send completion
counts local consumption, not acknowledgement by the peer.

For comparisons, alternate binaries/configurations under the same conditions
and record several runs. Avoid concurrent builds or test suites while measuring.
CPU/throughput measurements are observations, not CI pass thresholds. Deterministic
CI regressions cover idle receive attempts, buffer allocation counts, retained
Chunk contents, WSS recovery, peer EOF and send progress under backpressure.

## WebSocket runtime

`CurlMultiRuntime::websocket_connector()` admits WebSockets to the native owner,
Multi and poll loop. WebSocket handshake completion leaves the easy handle
attached until the connection ends.
`CurlWebSocketRuntime` is a standalone wrapper around this same driver.

The connector is a request capability: retaining it does not retain the runtime
owner, and an explicitly supplied closed connector fails without a standalone
fallback. Fetch, Page and Worker use the connector from their network runtime.
The Fetch semantic thread and WebSocket Tokio session thread remain separate.

WebSocket sockets use the Multi's default connection pool and host/total
connection limits. Work requiring a new connection waits when the pool is full,
and established WebSockets are not evicted as idle connections.

The native WebSocket admission bound (255 pending/open sessions), event queue
and frame/message memory limits remain separate work and memory bounds. They
do not grant additional sockets beyond the shared pool limits. WebSocket
transport still uses HTTP/1.1 Upgrade; it does not implement RFC 8441.

The probe exercises only the WebSocket owner. HTTP is handled by `moli-fetch`
through wreq and does not use this curl runtime.

The WebSocket connector uses `runtime.websocket_connector().connect(request)`.
Only the runtime owns shutdown and join; the connector does not own the native
thread and the runtime itself is not cloneable.

The browser WebSocket API takes the connector as an explicit spawn argument.
`ConnectOptions` contains only request configuration. Callers without a network
owner must choose `spawn_standalone_connection` (or its handshake-pause variant)
explicitly; scoped connection failures never select another owner.
