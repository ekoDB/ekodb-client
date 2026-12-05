# TLS and hybrid post-quantum key exchange

The defaults described here are unreleased and available in this source tree. A
package version alone does not attest the TLS behavior of an artifact; verify
the one actually installed.

TLS capability, group preference and the group a connection negotiates are
different facts. Preferring hybrid `X25519MLKEM768` keeps classical key exchange
for peers that do not support it. It does not require a hybrid handshake, change
JWT signatures or encrypt records before serialization, and it does not
establish post-quantum certificate authentication. Use `https://` and `wss://`
addresses: nothing here upgrades plaintext HTTP or WebSocket connections to TLS.

## What each SDK does by default

| SDK                   | TLS implementation of SDK-created connections | Hybrid preference by default                                                               |
| --------------------- | --------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Rust                  | rustls with the AWS-LC provider               | Yes, with classical fallback                                                               |
| Python                | The Rust SDK, compiled into the extension     | Yes, with classical fallback                                                               |
| TypeScript/JavaScript | The executing Node's `fetch` and `ws`         | On Node 24 or newer with OpenSSL 3.5 or newer                                              |
| Kotlin/JVM            | The JDK's, through Ktor's Java engine         | On JDK 27 or newer ([JEP 527](https://openjdk.org/jeps/527)); TLS 1.3 and classical before |
| Go                    | The Go toolchain's `crypto/tls`               | Yes on this module's minimum, Go 1.27.3, unless overridden at build or run time            |

A client or transport that the application supplies keeps its own TLS
configuration in every SDK.

## Rust

SDK-created HTTP clients (token exchange, data, streams, health and admin calls)
and WebSocket connections use an explicit rustls configuration with the AWS-LC
provider, which offers `X25519MLKEM768` first and retains `X25519`, `secp256r1`
and the provider's other classical groups. Certificate-chain and hostname
verification stay enabled, against the bundled WebPKI roots. The HTTP path uses
HTTP/1.1, as does a WebSocket's opening request. The SDK does not install or
replace the process-wide crypto provider.

`rustls` 0.23.48 is the minimum. From that release the hybrid preference is the
provider's own default; its `prefer-post-quantum` feature is still listed and no
longer changes anything.

### Cargo features

| Features of `ekodb_client`              | SDK-created connections use                 |
| --------------------------------------- | ------------------------------------------- |
| default (`rustls`)                      | rustls with AWS-LC and hybrid preference    |
| `pqc`, with or without anything else    | The same. `pqc` is a kept alias of `rustls` |
| `native-tls`, with the default `rustls` | The platform's native TLS, as in 0.37.0     |
| `native-tls` with default features off  | The platform's native TLS                   |

The platform's native TLS decides its own groups.

The SDK's default build compiles no `ring`. A lockfile can still list it,
because Cargo records optional dependencies that no build enables. An
application that also compiles another rustls provider must choose a provider
for the rustls clients it builds itself. AWS-LC adds native build requirements;
see its
[build documentation](https://aws.github.io/aws-lc-rs/requirements.html).

A builder passed to the low-level `AuthManager::new` is used as given, with
reqwest's own defaults for anything the caller leaves unset. The SDK passes its
own configured builder to the auth managers it creates.

`AuthManager::new` and `Error::Http` expose reqwest types, which are reqwest
0.13's. An application that names them must use the same major version.

## Python

The extension is the Rust SDK, so default builds and wheels built from this
source tree prefer the hybrid group. `--features pqc` still builds, and builds
the same. Updating the system or Python OpenSSL does not change TLS code in an
installed wheel: rebuild or upgrade the wheel.

## TypeScript and JavaScript

The SDK configures no TLS. `fetch` and the `ws` package use the executing Node's
OpenSSL, and OpenSSL 3.5 or newer offers `X25519MLKEM768` first. Run Node 24 or
newer for hybrid preference, and check the build you deploy:
`process.versions.openssl` names its OpenSSL.

The package declares no `engines` floor. Older Node releases still connect with
classical key exchange, and a floor would break their installs without changing
what any runtime negotiates.

TLS group overrides (Node options or OpenSSL configuration) and custom `fetch`
or dispatcher settings take precedence. Browser JavaScript cannot configure TLS
named groups.

## Kotlin

The default engine of `EkoDBClient`, `EkoDBAdminClient` and the WebSocket
clients they create is Ktor's Java engine, which uses the JDK's `HttpClient` and
JSSE. The handshake follows the running JDK and its security settings: JDK 27
prefers the hybrid group; earlier releases negotiate classical TLS 1.3 or 1.2.
The JDK's trust store decides which certificates are accepted. See the
[Kotlin README](ekodb-client-kt/README.md#default-engine) for how this engine
differs from the CIO engine used before.

A client passed to `httpClient(...)` or to `EkoDBAdminClient` keeps its own
engine and TLS behavior.

## Go

The Go SDK sets no curve preferences, so the toolchain's defaults apply. A
`GODEBUG` setting (`tlsmlkem=0`) or an application's own transport changes them.

## What the tests show

| SDK        | Observed on loopback                                                                                                                                                                     |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust       | Hybrid negotiated with a hybrid-capable peer, classical with a classical-only peer, untrusted and hostname-mismatched certificates refused, over data, stream, admin and WebSocket paths |
| Python     | Hybrid offered first with key shares for it and for `X25519`; a classical-only peer reaches certificate verification, which refuses its test certificate                                 |
| TypeScript | The groups the executing Node offers on HTTP and WebSocket, hybrid first when its OpenSSL is 3.5 or newer                                                                                |
| Kotlin     | TLS 1.3 offered with TLS 1.2 retained, and an untrusted certificate refused, on data, admin and WebSocket paths. The groups are the running JDK's                                        |

The Python extension trusts only public roots, so no loopback peer can complete
a handshake with it: the negotiated group and the hostname check are shown by
the Rust tests, which run the same configuration. None of this is evidence of
what a deployed connection negotiates.

For deployment acceptance, record the artifact or runtime, enabled features and
the actual negotiated group for HTTP, streaming and WebSocket paths, using fresh
handshakes (session resumption needs separate treatment). Certificate and
hostname validation must succeed independently. An OpenSSL probe of an ingress
tests that OpenSSL connection, not an SDK's traffic. A PQ-capable edge does not
establish protection of an origin hop.

The policy allows classical fallback. Requiring post-quantum key exchange and
rejecting a classical-only peer would be a different, explicit compatibility
policy.

## References

- [Hybrid TLS 1.3 groups: RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html)
- [rustls AWS-LC provider](https://docs.rs/rustls/0.23.48/rustls/crypto/aws_lc_rs/index.html)
- [Go 1.24 hybrid-default introduction](https://go.dev/doc/go1.24)
- [Node 24 OpenSSL baseline](https://nodejs.org/en/blog/migrations/v22-to-v24)
- [JEP 527: hybrid TLS in JDK 27](https://openjdk.org/jeps/527)
