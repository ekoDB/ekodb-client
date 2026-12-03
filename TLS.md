# TLS and optional hybrid key exchange

The `pqc` feature described here is unreleased and available in this source
tree. A package version alone does not attest its build features; verify the
artifact actually installed.

TLS capability, group preference and the group a connection negotiates are
different facts. `pqc` prefers hybrid `X25519MLKEM768` while retaining classical
TLS key exchange for peers that do not support it. It does not require a hybrid
handshake, change JWT signatures or encrypt records before serialization. A
hybrid key exchange also does not establish post-quantum certificate
authentication. Use `https://` and `wss://` addresses: this feature does not
upgrade plaintext HTTP or WebSocket connections to TLS.

## Rust

Opt in when building the SDK:

```sh
cargo build -p ekodb_client --features pqc
make test-rust-pqc
```

An application using this source checkout enables the same Cargo feature on its
`ekodb_client` path dependency. The ordinary `Client::builder()` and
`AdminClient` interfaces then use the AWS-LC rustls provider for SDK-created
HTTP clients, including token exchange, data, streams, health and admin calls.
WebSocket connections use an explicit rustls configuration with that provider.
The SDK does not install or replace the process-wide crypto provider.

The provider offers `X25519MLKEM768` first and retains classical groups. Normal
certificate-chain and hostname verification remain enabled, using the bundled
WebPKI roots. The configured HTTP path uses HTTP/1.1, matching the SDK's reqwest
feature set. WebSockets also use HTTP/1.1 for their opening request.

Caller-supplied builders passed directly to the low-level `AuthManager::new`
remain caller-configured. Enabling this feature does not replace their custom
TLS settings. SDK-created auth managers use the configured SDK builder.

Without `pqc`, the existing `rustls` and `native-tls` selections retain their
behavior. With `pqc`, SDK-created connections explicitly use rustls/AWS-LC,
including a build where `native-tls` is also enabled. A `ring` entry can remain
in Cargo's graph; its presence does not identify the provider of a connection.
When both providers are compiled, applications constructing additional rustls
clients must make their own provider choice instead of relying on automatic
selection. The SDK configures only its own connections. Co-enabling `native-tls`
still requires its usual platform build dependencies. AWS-LC adds native build
requirements; consult its
[build documentation](https://aws.github.io/aws-lc-rs/requirements.html).

## Python

Python wraps the Rust SDK. Opt in by rebuilding the extension from this source
tree with its forwarding `pqc` feature:

```sh
make build-python-client PYTHON_FEATURES=pqc
make test-python-pqc
```

For a separate wheel build, run `maturin build --release --features pqc` in
`ekodb-client-py` and install that wheel into the intended environment. Inspect
the actual build and installed artifact when deploying; a Python package extra
or a new system OpenSSL does not change TLS code in an existing native wheel.
The normal build and publishing commands keep their existing default features.

## Other SDK runtimes

| SDK                   | Hybrid-preference path                                                                                                                 | What must be checked                                                                                                                               |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| Go                    | Standard-library `crypto/tls` on a supported, patched toolchain meeting this repository's Go 1.27.3 minimum                            | Actual binary version, group overrides and HTTP, SSE and Gorilla WebSocket connections. Default hybrid support permits classical fallback.         |
| TypeScript/JavaScript | Platform `fetch` and Node's `ws` package inherit runtime TLS. Official Node 24 LTS builds include OpenSSL 3.5.                         | The executing Node build, TLS group overrides and custom fetch/dispatcher settings. Browser JavaScript cannot directly configure TLS named groups. |
| Kotlin/JVM            | The existing `httpClient(...)` builder can accept a Ktor Java engine on JDK 27, whose SunJSSE implementation prefers the hybrid group. | Supply the caller's required JSON/WebSocket plugins and preserve certificate/hostname checks. Validate both HTTP and WebSocket paths.              |

The Kotlin SDK's default Ktor CIO 3.6.1 engine has its own TLS implementation;
changing only the JVM does not substitute SunJSSE. JEP 496 supplied the ML-KEM
primitive in JDK 24; JEP 527 supplied hybrid TLS for JSSE in JDK 27. Do not
infer the default CIO engine's negotiated group from `java -version`.

The Go, Node and optional Java-engine paths above describe runtime capability;
the native `pqc` Cargo feature does not configure those SDKs. An application
must verify the runtime and connection it actually deploys. A browser's HTTP TLS
behavior also does not establish compatibility of the Node `ws` transport in
that browser.

## Verification

Development test builds require Rust 1.88+ for the certificate-fixture
dependencies. The library manifest still declares Rust 1.85.

The native opt-in tests use generated loopback certificates. They exercise the
public Rust client's token/data, SSE and admin paths and WebSocket client with
hybrid-capable and classical-only peers, and reject untrusted or
hostname-mismatched peers. The Python feature forwards the same native
configuration; the rebuilt wheel is checked with the existing Python boundary
fixtures. These are separate pieces of evidence, not a claim of a captured
Python deployment handshake.

For deployment acceptance, record the artifact/runtime, enabled features,
provider and actual negotiated group for HTTP, streaming and WebSocket paths.
Use fresh handshakes for group assertions; session resumption needs separate
treatment. Certificate and hostname validation must succeed independently. An
OpenSSL probe of an ingress tests that OpenSSL connection, not an SDK's traffic.
A PQ-capable edge also does not establish protection of an origin hop.

The policy here allows classical fallback. Requiring PQC and rejecting a
classical-only peer would be a different, explicit compatibility policy.

## References

- [Hybrid TLS 1.3 groups: RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html)
- [rustls AWS-LC provider](https://docs.rs/rustls/0.23.46/rustls/crypto/aws_lc_rs/index.html)
- [Go 1.24 hybrid-default introduction](https://go.dev/doc/go1.24)
- [Node 24 OpenSSL baseline](https://nodejs.org/en/blog/migrations/v22-to-v24)
- [JEP 527: hybrid TLS in JDK 27](https://openjdk.org/jeps/527)
