# Changelog

All notable changes to ekodb_client will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Benchmarks: opt-in live build and verification drivers plus a CLI for all four
  Prompt-to-Backend scenarios. Both arms share a deterministic HTTP assertion
  suite; the ekoDB arm uses installed eko skills and CLI, and the traditional
  arm builds a conventional multi-service backend. Artifact schema 1.1 preserves
  exact build prompts, provider usage categories and named assertion results.
  Dry-run reports a token/USD budget without model calls or instance writes;
  live execution requires both explicit opt-ins. CI uses loopback HTTP doubles
  and synthetic provider responses. No measured live results are published yet.
- Benchmarks: a Prompt-to-Backend harness under `benchmarks/prompt_to_backend/`
  that compares an ekoDB stored-function backend with a traditional
  multi-service backend over four starter prompts. It records tokens, USD LLM
  cost, wall-clock time and live assertions into a schema-validated,
  version-stamped JSON artifact, and converts the saving into Lovable, Bolt.new
  and Cursor credits using dated, sourced rates. This slice ships the schema,
  the credit math, the runner with injected drivers, and unit and contract tests
  that call no model and write to no database. Live execution remains opt-in; no
  measured results are published yet.

### Fixed

- Benchmarks: live execution streams flushed progress to stderr while keeping
  stdout clean. Workspace directories use verified owner-only permissions;
  symlinked paths and unsafe Compose files are refused. The example uses a
  private cache directory, remote targets require HTTPS, and model/profile
  identifiers reject whitespace and control characters.
- **Pre-commit docs-only fast path:** `scripts/pre-commit` now detects staged
  changes consisting strictly of Markdown, `docs/**`, or `CHANGELOG.md` files
  (using `git diff --cached --no-renames --name-only -z`) and runs fast
  inventory, doc-snippet, Markdown formatting, changelog, and secret/hygiene
  guards without running the full multi-SDK build and unit test suite (#558).
- **Rust redirect test file-descriptor leak:** `Mock` in
  `ekodb_client/tests/redirects.rs` now owns its accept task `JoinHandle` and
  aborts it on `Drop` so `TcpListener` sockets close immediately between test
  cases, preventing `EMFILE` failures under the default macOS `ulimit -n 256`
  (#479).
- **Kotlin verification metadata POM completeness:** `make lock-kotlin` now runs
  `scripts/kotlin-verification-poms.py` for both `ekodb-client-kt` and
  `examples/kotlin` to append SHA-256 `.pom` entries (fetched from Maven Central
  and the Gradle Plugin Portal) for module-only components without modifying
  existing lines, backfills missing `.pom` entries in `examples/kotlin`, and
  enforces completeness offline via `make kotlin-verification-check` (#546).

## [0.43.1] - 2026-12-26

### Changed

- Dependencies: bump `tokio` from `1.54.2` to `1.55.0` in `Cargo.lock`
  (#550), `ws` from `8.23.2` to `8.23.4` (#547) and `typescript` from `7.0.2`
  to `7.1.2` (#549) in `ekodb-client-ts/package-lock.json`, and `ruff` from
  `0.17.7` to `0.17.8` in `ekodb-client-py/pyproject.toml` (#548).
- Dependencies: move every Kotlin client Ktor module (`3.6.2` to `3.6.3`,
  #551–#555 and #556) and the matching `examples/kotlin` pins to `3.6.3`, and
  refresh `gradle.lockfile` and `gradle/verification-metadata.xml` for both
  projects.

## [0.43.0] - 2026-12-25

### Fixed

- Schema field types: every SDK now sends `field_type` in the exact case the
  server compares (`String`, `Integer`, `Float`, `Boolean`, `DateTime`, `UUID`,
  `Array`, `Object`, `Decimal`, `Bytes`, `Null`, `Number`, `Set`, `Vector`,
  `Binary`, `Duration`), for any casing the caller writes, and refuses an
  unknown name with an error before any request. This covers the schema builders
  (`FieldTypeSchemaBuilder`, and Rust `FieldTypeSchema::new`, which keeps an
  unknown name until the request, next to a new fallible
  `FieldTypeSchema::try_new`), a schema passed to `create_collection` without a
  builder, over HTTP and over the WebSocket client (a Rust `Schema` literal,
  deserialized `Schema` or JSON value, a Python dict, a TypeScript `Schema`
  object, a Kotlin `JsonObject`), and `update_schema_constraints`, whose
  `field_type` the server also compares in exact case and answers, for a
  lowercase name, with a misleading "Incompatible type conversion" error. The
  TypeScript and Rust crates export `VALID_FIELD_TYPES`; Rust also exports
  `canonical_schema_value` for a schema held as JSON, TypeScript exports
  `normalizeFieldType`, and Kotlin exposes
  `FieldTypeSchemaBuilder.canonicalFieldTypes` and
  `FieldTypeSchemaBuilder.exactFieldType`. Python's schema builder (#533) and
  the Go client (`ekodb-client-go`, released at the same version) follow the
  same rule. Migration: a type name the server does not know, which the server
  always refused, now fails in the client instead: the TypeScript, Python and
  Kotlin `FieldTypeSchemaBuilder` throw when constructed, and
  `create_collection` and `update_schema_constraints` fail before sending.
- Docs: the code samples in the Rust, TypeScript, Python and Kotlin READMEs, the
  Kotlin quick start and `COMPRESSION.md` now match the signatures the SDKs
  ship. Among them: the Rust `insert`, `find`, `find_by_id`, `update`, `delete`
  and `kv_set` calls carry their options argument, and a TTL is set with
  `InsertOptions::new().ttl(..)` or the third argument of `kv_set`; the Kotlin
  quick start builds the client with `EkoDBClient.builder()` and uses `Record`
  and `QueryBuilder`; the Python `search` sample passes the query text and
  keyword options; the TypeScript search sample uses `min_score` (#534).
- Docs: the example address in those documents is
  `https://your-instance.example.com`, a reserved name that no server answers,
  in place of `api.ekodb.net` and `your-instance.ekodb.net` (#534).

### Changed

- `make test` and CI compile those samples, so one that no longer matches a
  signature fails the build. `scripts/doc-snippets.py` copies them into sources
  that each SDK's unit suite compiles (`cargo test`, `vitest`, `gradle test`);
  the Python suite reads the documents itself and runs each sample against the
  built module and a local stub server. After editing a sample, run
  `make doc-snippets` (#534).

## [0.42.0] - 2026-12-20

### Added

- Rust: `AdminClient::register_bootstrap_api_key` (and `_with_timeout`)
  registers the first API key with only the bootstrap admin key. It sends one
  `POST /api/auth/register` with no token exchange, no bearer header and no
  retry, and its errors never carry either key or a response body (#522).
- Python: `AdminClient.register_bootstrap_api_key`, the same call through the
  PyO3 binding (#522).
- TypeScript: `registerBootstrapApiKey` from `@ekodb/ekodb-client/admin` (#522).
- Kotlin: `EkoDBAdminClient.registerBootstrapApiKey` (#522).
- Go: `ekodb.RegisterBootstrapAPIKey` in `ekodb-client-go` (#522).
- Examples: each `client_admin` example registers and revokes one disposable key
  with the bootstrap key when `EKODB_ADMIN_LIVE=1` and
  `EKODB_BOOTSTRAP_ADMIN_KEY` are set.

## [0.41.0] - 2026-12-16

### Added

- Python: `SubscriptionReceiver.close()` stops a subscription. It is safe to
  call more than once, makes a `recv()` that is waiting (and every later one)
  return `None`, and for an SSE subscription closes the HTTP stream at once.
  `SubscriptionReceiver` also supports `async with`, which closes it on exit,
  and has a `closed` property. Dropping the last reference to a receiver also
  closes its stream (#506).

### Fixed

- TypeScript SSE subscriptions accept an `AbortSignal` and expose public,
  idempotent `close()`. Canceling setup or an idle/active stream aborts fetch,
  cancels the reader and releases its lock without duplicate close events
  (#488).
- Rust: dropping or closing the receiver returned by `subscribe_sse` now ends
  the subscription's background task and closes its HTTP connection at once.
  Before, the task noticed only when it next delivered a mutation, so an idle
  subscription, or one receiving only schema changes and heartbeats, kept its
  connection open (#505).

- Kotlin blueprint examples: the `unwrapped` helpers now unwrap only a typed
  wrapper carrying both `type` and `value`, and the multi-tenant rate-limit demo
  builds its client with `maxRetries(1)` so the 429 is observed immediately
  (#502).

## [0.40.0] - 2026-12-14

### Added

- Query index management: `create_query_index`, `list_query_indexes` and
  `delete_query_index` in the Rust, Python, TypeScript and Kotlin clients, over
  `/api/indexes/query`. A query index is single-field or composite (several
  fields, in order), Hash or BTree, and may be `unique`, which refuses a write
  that repeats an existing combination of values. A composite index is deleted
  by the same fields in the order it was created. The server's 409 for an index
  that already exists, or for a unique index over records that already repeat a
  combination, surfaces as the client's API error with the server's message. A
  blank label, no fields, an empty field name, or a field name containing `+` is
  refused before any request is sent. The helpers call admin-only endpoints, so
  they need an API key with admin rights; an ordinary key cannot use them. The
  Go client follows in a separate change.
- Examples: four end-to-end business blueprints that combine several primitives,
  in TypeScript, Python, Go, Rust and Kotlin: a business command center, a
  multi-tenant AI SaaS with an app-level refund approval gate, realtime dispatch
  over WebSockets, and self-healing functions tested before promotion. They are
  listed in the examples README under the solution-first index.

### Changed

- **Breaking:** batch insert, update and delete (Rust and Python) return the
  rows the server wrote and the rows it refused. Rust returns `BatchResult`
  (`successful: Vec<String>` of IDs, `failed: Vec<BatchFailure>` with an
  optional `id` and the server's `error`). Python returns a dict with the same
  two keys. Before, insert and update returned the written records, delete
  returned a count, and refused rows were dropped. Read `successful` where the
  old code read the list or count, and check `failed` for refused rows.
  TypeScript and Kotlin already returned this shape.

- Documentation: the root and per-language READMEs lead with the platform
  positioning, a 60-second start and a solution-first index of working examples.
  The examples README places the solution-first catalog and quick links by
  language above local setup, AI costs and troubleshooting, and drops the stale
  v0.24.0 callouts.
- Examples: the Python example requirements are pinned to exact versions, so
  every example run installs the same dependency set.
- Build: the `audit-rust` Makefile note names the pinned cargo-audit version
  (0.22.1) that the audit workflow installs.

### Fixed

- Public tree: the example transcripts and the Kotlin publishing script no
  longer carry a maintainer's home directory. The keyring path and the Python
  interpreter path are written as `$HOME/...`.

### Fixed

- `collection_exists` (Rust, and Python through the binding) and
  `collectionExists` (TypeScript, Kotlin) return `false` only when the server
  answered and the collection is absent. Any other failure is an error. The
  TypeScript and Kotlin clients used to return `false` on every error, so a
  timeout, a 5xx or an expired token read as an absent collection. Rust already
  propagated errors. The check still lists the deployment's collections, so each
  call is proportional to their number; this is documented, not changed.

## [0.39.0] - 2026-12-08

### Security

- `serde_json` is 1.0.157 or later in every lockfile, fixing RUSTSEC-2026-0649
  (RawValue from Map skips JSON validation) and RUSTSEC-2026-0650 (stack
  overflow parsing untrusted input). The workspace floor moves to 1.0.157.

### Changed

- **Breaking (Rust):** `UserFunction::functions` is now `Option<Vec<Function>>`.
  A read-only discovery view (`GET /api/functions`, `GET /api/functions/:id` for
  a read-only key) omits the stage list; it deserializes to `None` instead of
  failing, and `None` stays distinct from `Some(vec![])`, a definition whose
  stage list is present and empty. `UserFunction::new` still starts with
  `Some(vec![])`, so created definitions send the same `functions: []`.
  `with_function` keeps its signature. On a view whose stage list is `None` it
  starts the list with the function, so the view becomes `Some(vec![function])`.
  Match on `None` where omission matters.
- `UserFunction.functions` is optional in TypeScript (`functions?`) and nullable
  in Kotlin, with the same distinction.
- A save or update whose stage list is unset is refused before any request is
  sent, because the service requires the stage list (Rust, TypeScript, Kotlin,
  Python).
- The shared stored-function view contract is in
  `test-fixtures/user-function-view-contract.json`.

## [0.38.0] - 2026-12-05

### Changed

- Hybrid post-quantum TLS is the default for the Rust SDK and the Python
  extension: SDK-created HTTP and WebSocket connections use rustls with AWS-LC,
  prefer `X25519MLKEM768` and fall back to classical groups, so the default
  build compiles no `ring`. `pqc` remains as an alias, and `native-tls` without
  it still uses the platform's TLS (#467).
- **Breaking.** Rust: `reqwest` is 0.13 and `rustls` at least 0.23.48.
  `AuthManager::new` and `Error::Http` expose reqwest types, so an application
  that names them must move to reqwest 0.13 (#467).
- **Breaking.** Kotlin: the default engine is Ktor's Java engine in place of
  CIO, so TLS is the running JDK's and hybrid on JDK 27 or newer.
  `ktor-client-cio` is no longer a dependency, the JVM's proxy system properties
  apply when no proxy is configured, and Android applications must supply a
  client (#467).
- TypeScript/JavaScript: Node 24 or newer with OpenSSL 3.5 or newer is
  documented as what hybrid preference needs. No `engines` floor, since older
  Node still connects with classical key exchange (#467).
- The Rust examples use `reqwest` 0.13 and `dotenvy` in place of the
  unmaintained `dotenv`; `chrono` is tracked in #468.
- Dependency updates: `async-compression` 0.4.54, `time` 0.3.55 and
  `webpki-roots` 1.0.12 in the Rust lockfile; `vitest` 5.1.2 and `@types/node`
  26.6.11 in the TypeScript lockfile; Ktor 3.6.2 and Gradle 9.9.3 for the Kotlin
  client and examples (#467).

### Added

- `cargo audit` runs over all three Rust lockfiles on pushes, ready pull
  requests and weekly (`make audit-rust`), and `make check-tls-profiles` checks
  the default dependency trees of the Rust SDK and the Python binding, and the
  `native-tls` builds (#467).
- Tests that read each default connection's handshake in Python, TypeScript and
  Kotlin (#467).

### Fixed

- Kotlin: a WebSocket connection that ends with a transport error fails the
  waiting calls with that cause instead of also raising it as an uncaught
  exception (#467).

## [0.37.0] - 2026-12-04

### Added

- Rust/Python: opt-in `pqc` build feature for hybrid TLS preference across
  SDK-owned HTTP and WebSocket connections, retaining classical fallback and
  existing defaults. Python requires a rebuilt native extension. Add native
  profile checks and five-SDK runtime/engine guidance (#450).
- Token source: a client can take its tokens from a caller's function in place
  of an API key (Rust `ClientBuilder::token_source`, Python `token_source=`,
  TypeScript/JavaScript `tokenSource`, Kotlin `Builder.tokenSource`). Such a
  client never requests `/api/auth/token`. It asks the source when it has no
  token, when the cached one is within 60 seconds of expiry, and once after a
  401 to a request, a stream open or a WebSocket upgrade, which is then sent
  once more. A source that fails or gives no token fails the call. A client with
  an API key behaves as before (#454).

### Changed

- A client takes exactly one credential. With neither, the Rust and Kotlin
  builders now say `api_key or token_source is required` and
  `API key or token source is required`, the TypeScript constructor throws, and
  Python raises `RuntimeError` where a missing `api_key` argument raised
  `TypeError`. `ClientConfig.apiKey` is optional in the TypeScript types (#454).
- Requests answered 401 together share one token refresh when it gives a new
  token, where each used to make its own. In Rust, Python and Kotlin, callers
  that find the token expiring at the same moment share one too (#454).
- Examples: the committed transcripts (`examples/test-examples.md`, the
  per-language files and `test-examples-rag.md`) are refreshed from a
  `make test-examples` run of this change against a live server, in all the
  client languages, the token source example included (#454).

### Security

- Require ws 8.23.0 or newer within major 8 in the TypeScript/JavaScript SDK and
  both npm example dependency graphs (#452).
- Require `url` 2.5.9 or newer in the Rust SDK and examples, and align the
  Python binding and standalone example lockfiles. Refresh retained `rustix`
  entries in the root and Python lockfiles to 1.1.6. Python wheels must be
  rebuilt to include the corrected native dependencies (#448).

### Fixed

- TypeScript publication stops when its required tests fail or are missing.
  Python publication stops when no compatible local wheel is found or wheel
  installation/import fails, and cleans up its temporary test environment. Both
  individual and combined publishers propagate validation failures (#447).
- The publish scripts check the tools and credentials of every selected registry
  before anything is built or published, and ask at a terminal for a missing
  login (`npm login`, `cargo login`, the PyPI token). Without a terminal they
  stop and say what to run, and `publish-all.sh` then publishes nothing. The
  Python publish no longer calls a bare `pip`, which failed after the wheels
  were built where `pip` is not on `PATH`: it installs and runs `maturin` and
  `twine` from the repository's `.venv`, and no longer passes the PyPI token as
  a command argument or overrides `~/.pypirc` with an empty one (#444).
- `make deploy-all` and `make deploy-client-py` published Python two different
  ways, and only the second used `.venv`. There is now one publisher,
  `scripts/publish-python.sh`, with the build features of
  `make deploy-client-py`. It no longer publishes without the Linux wheel when
  Docker is not running: it starts Docker where it can, and otherwise stops.
  `make deploy-client-py` now runs the Rust tests and asks for confirmation, as
  the other publishers do (#444).
- `check-publish-ready.sh` reports whether Docker is running and no longer
  requires `maturin` on `PATH`; the Docker check does not wait when there is no
  Colima or Docker Desktop to start (#444).

## [0.36.0] - 2026-11-29

### Security

- **Breaking.** Rust, Python, TypeScript, Kotlin: no request follows a redirect
  any more, on the same origin either. This covers the token exchange, every
  data, stream and admin request, a resend or retry, the health probe and the
  WebSocket upgrade. A 301, 302, 303, 307, 308 or any other 3xx answer is an
  error naming the status, the target without user information, query or
  fragment (an admin client: the origin only) and
  `redirects are not followed; use an address the server answers without a redirect`:
  Rust `Error::Api`, Python `ApiError` (`AdminClient`: `RuntimeError`),
  TypeScript `EkoDBApiError` (status `0` in a browser, which hides it), Kotlin
  `EkoDBHttpException` (admin: `IllegalStateException`). It is not retried. A
  server or proxy that redirects must be addressed where it answers. The server
  that answered with the redirect received the request and may already have
  acted on it, so do not assume a refused write was not applied (#438).
- Kotlin: a WebSocket opened with an `http` or `https` address followed a
  same-origin redirect of its opening request, and sent the bearer token to the
  target. A `WebSocketClient` constructed with a caller's own `HttpClient`
  followed what that client followed, and a caller's `HttpRequestRetry` plugin
  could send a refused request again. All are now refused once. Two things on a
  caller's own client stay outside this: redirects its engine follows by itself,
  below Ktor, when the caller turns that on, and a plugin of the caller's that
  sends a failed request again (#438).
- TypeScript: an answer a redirect already brought is refused. A `fetch` put in
  place of the platform's may follow although the client asks it not to; when
  its answer reports `redirected`, or a `url` other than the one requested, the
  call, the token exchange and `health()` included, fails with the refusal,
  status `0`, and is not retried. It cannot un-send the first request, and what
  the replacement sent after it has gone too. A replacement that reports neither
  is not detected. An answer from another address is refused however it came
  about, a platform that rewrites an `http` address to `https` included (#438).

### Removed

- **Breaking.** The redirect policy released in 0.35.0: Rust `RedirectPolicy`
  and `ClientBuilder::redirect_policy`, Python
  `Client.new(follow_redirects=...)`, TypeScript `ClientConfig.redirectPolicy`
  and the `RedirectPolicy` type, Kotlin `RedirectPolicy`,
  `Builder.redirectPolicy(...)` and the constructor parameter. Remove the
  option; there is nothing to replace it with (#438).

### Changed

- **Breaking.** Rust: `AuthManager::new` takes a `reqwest::ClientBuilder`
  instead of a `reqwest::Client`, replaces its redirect handling and returns a
  `Result`, because a built client may follow redirects (#438).
- **Breaking.** Rust, Python, TypeScript, Kotlin: `health()` returns the refusal
  of a redirected probe (TypeScript: or of its token exchange), with the status,
  the target and the reason: Rust `Error::Api`, Python `ApiError`, TypeScript
  `EkoDBApiError`, Kotlin `EkoDBHttpException`. Before, a refused redirect was
  `Error::Connection` in Rust and `false` in the others, which a server that
  cannot be reached still is. `health_status()` / `healthStatus()` does not
  raise: it reports such a server as not reachable (#438).
- Rust: `Error::Http` is `#[from]` again, so converting a `reqwest::Error`
  always gives `Error::Http`. 0.35.0 gave `Error::Api` there for its own
  redirect refusal; a redirect is now `Error::Api` from the request itself
  (#438).
- **Breaking.** TypeScript: the protected members `adminGuard` and `tokenGuard`
  of `EkoDBClient` are replaced by `protected originOnlyRefusals: boolean`. A
  subclass that wants redirect refusals to name an origin only sets it to `true`
  (#438).
- The committed example transcripts are refreshed from a `make test-examples`
  run of this change, in all the client languages (#438).

### Added

- A reading of the cached token that never contacts the server: Rust
  `Client::cached_token` and `AuthManager::cached_token`, Python
  `await client.cached_token()`, TypeScript `getCachedToken()`, Kotlin
  `getCachedToken()`. It returns the token as cached, even when it is about to
  expire or has expired, or nothing when there is none. Rust, Python and Kotlin
  clear the cache before `refresh_token` / `refreshToken` asks, so a failed one
  leaves none; TypeScript keeps the old token after a failed refresh until
  `clearTokenCache()`. The token exchange, and when the client requests a token,
  are unchanged (#438).

## [0.35.0] - 2026-11-29

### Security

- Rust, Python, TypeScript, Kotlin: the token exchange never follows a redirect.
  It sends the API key in its body. Rust, Python and TypeScript re-sent that
  body to the target of a 307 or 308 answer, and followed a 301, 302 or 303,
  accepting a token from the answer. **A server or proxy that redirects the
  token route (for example `http` to `https`) now yields an error, and the base
  URL must be corrected.** `AuthManager` in Rust sends the key as a body that
  cannot be replayed, so it is not re-sent even through a caller's HTTP client
  that follows redirects. Such a client still requests the target of a 301, 302
  or 303, without the key, and that answer is refused. Kotlin's own client did
  not re-send it; a client passed to `httpClient(...)` that follows redirects of
  a `POST` did, for the token exchange and for the admin client's key
  registration (#438).
- Rust, Python: a second redirect no longer carries the bearer token to another
  origin. Data requests and `subscribe_sse` dropped the `Authorization` header
  on the first redirect to another host or port, and sent it again on the next
  one (#438).

### Added

- A redirect policy for the other requests: Rust
  `ClientBuilder::redirect_policy` with `RedirectPolicy::SameOrigin` (the
  default) or `RedirectPolicy::Never`; Python
  `Client.new(follow_redirects=...)`; TypeScript `ClientConfig.redirectPolicy`,
  `"same-origin"` or `"never"`; Kotlin `redirectPolicy(...)` with
  `RedirectPolicy.SAME_ORIGIN` or `RedirectPolicy.NEVER` (#438).

### Changed

- Rust, Python, TypeScript, Kotlin: a redirect that leaves the origin (scheme,
  host and port) of the request is now refused; before, it was followed. Same
  origin redirects are followed up to 10 times (TypeScript and Kotlin allowed
  more). Kotlin now also follows a same-origin 307 or 308 of a request other
  than `GET` or `HEAD`, and a 301, 302 or 303 of a `POST` as a `GET` (#438).
- A refused redirect is an error naming the status and the target without user
  information, query or fragment, and is not retried: Rust `Error::Api`, Python
  `ApiError` (the `AdminClient` raises `RuntimeError`), TypeScript
  `EkoDBApiError`, Kotlin `EkoDBHttpException` (the admin client throws
  `IllegalStateException`). Every refusal of an admin client, its token exchange
  included, names the target's origin only. A WebSocket upgrade answered with a
  redirect reports the same; a TypeScript subscription whose reconnect is
  redirected reports it and closes instead of dialing again (#438).
- TypeScript in a browser: **every redirect is now refused**, with status `0`
  and no second request, because the page cannot see where it points. Before,
  the browser followed it (#438).
- Rust: `Error::Http` is no longer built with `#[from]`; the conversion from
  `reqwest::Error` is unchanged apart from a refused redirect becoming
  `Error::Api` (#438).
- Update the Rust lockfile dependencies `url` to 2.5.9 (#433) and `regex` to
  1.13.2 (#434), and the development dependency `env_logger` to 0.11.12 (#435),
  which moves its `jiff` dependency to 1.0.3.
- Update Kotlin `kotlinx-serialization-json` to 1.13.0 (#403), with the Gradle
  verification hashes of its artifacts, and the Gradle wrapper to 9.9.2 (#436).
  The standalone Kotlin examples move to the same two versions; their wrapper
  was at 9.8.1.
- Update the TypeScript lockfile dependencies `ws` to 8.23.0 (#400) and `vitest`
  to 5.1.1 (#431), and the Python development dependency `ruff` to 0.17.6
  (#432).
- Examples: `make test-examples` was run against a live server with the redirect
  handling and the dependency updates, and the committed transcripts
  (`examples/test-examples.md`, the per-language files and
  `test-examples-rag.md`) record that run (#438).

### Fixed

- Kotlin: a request answered with a redirect it did not follow, such as a `POST`
  or a stream, no longer reads as a success; it is the refused-redirect error.
  The WebSocket upgrade followed redirects and now follows none (#438).

## [0.34.0] - 2026-11-24

### Added

- Rust, Python, TypeScript, Kotlin: `get_schedule_stats` / `getScheduleStats`
  reads `GET /api/schedules/stats`, the server's schedule summary, and returns
  `active_schedules`, the number of schedules it is running (Rust
  `ScheduleStats`, Kotlin `ScheduleStats(activeSchedules)`, Python a dict,
  TypeScript `ScheduleStats`). It needs an admin key, like the other schedule
  calls. The `client_schedules` example in every language calls it (#391).
- Examples: the `client_schema` example in Rust, Python, Go, TypeScript,
  JavaScript and Kotlin updates the constraints of an existing field with
  `PUT /api/schemas/{collection}`, reads the schema back, then clears the
  field's enums with an empty list and reads it back again. Each update sends
  `unique`, `required` and `enums` together, which current servers require; they
  also clear `max`, `min` and `regex` when left out (#393). The Go examples call
  `GetScheduleStats` and `EnumValues`, which ship in ekodb-client-go 0.34.0
  (ekoDB/ekodb-client-go#118). `examples/go/go.mod` replaces the module with a
  sibling `ekodb-client-go` checkout, and CI checks out its same-named branch
  there, so until that release the examples build against that branch.
- TypeScript: `EkoDBApiError`, exported from the package root, is thrown for
  every HTTP error answer a REST call does not retry away (the token exchange
  and the SSE raw-completion calls included), with `status` (the HTTP status
  code) and `body` (the response text). Streaming subscriptions and chat streams
  report an error answer as an event, as before. A caller can now branch on
  `error.status === 404` / `409` / `500` instead of parsing the message, as Rust
  (`Error::Api { code, .. }`), Kotlin (`EkoDBHttpException.statusCode`) and Go
  (`HTTPError.StatusCode`) already allowed. The message text is unchanged.
  `RateLimitError` is now a subclass of it, with `status` 429. With admin errors
  redacted, `body` is empty (#390).
- Python: `ApiError`, a subclass of `RuntimeError`, is raised for an HTTP error
  answer (`404`, `409`, `500`, `503`, and a `401` the client could not refresh
  away), with `status` and `message`; from the WebSocket client, `status` is the
  code in the server's error frame, and a failure the server reports inside a
  streamed completion is an `ApiError` with status `500`. An existing
  `except RuntimeError` still catches it, and its message is unchanged (#390).
- Rust, Python, TypeScript, Kotlin: `restore_collection_counts` /
  `restoreCollectionCounts` returns both counts a whole-collection restore
  reports: `cleared_count` (tombstones removed) and `records_restored` (records
  whose data was recovered, which can be fewer). `records_restored` is absent
  (`None` / `null`) on servers before 0.72.7, which do not send it (#394).
- CI: a closed pull request's Actions caches are deleted by a new
  `prune-pr-caches` workflow (`pull_request_target: closed`, `actions: write` on
  the one job), calling the shared reusable workflow in
  `ekodb-workflows-public`; they used to sit in cache storage until the 7-day
  retention expired them (#384).

### Changed

- **The Kotlin builds lock and verify what they download (#386).**
  `ekodb-client-kt` and `examples/kotlin` lock every resolved configuration
  (`gradle.lockfile`), check every artifact against
  `gradle/verification-metadata.xml` (sha256), and pin the Gradle distribution
  with `distributionSha256Sum`. A substituted artifact or distribution now fails
  the build, a dependency changed without refreshing its lock fails with
  Gradle's lock-state error, and a build can run offline from a verified set of
  artifacts. `make lock-kotlin` refreshes the locks and checksums after a
  dependency change.

- Docs: the constraint-update docs in Rust (`SchemaConstraintUpdate`,
  `update_schema_constraints` and its example), Python
  (`update_schema_constraints`), TypeScript (`SchemaConstraintUpdate`,
  `updateSchemaConstraints` and its example) and Kotlin
  (`SchemaConstraintUpdate`, `updateSchemaConstraints`) described a partial
  update that leaves omitted attributes untouched. Current servers replace a
  named field's constraints: each update must carry `unique`, `required` and
  `enums`, `max`, `min` and `regex` are cleared when omitted, and `default` and
  `field_type` change only when sent. The docs and examples now say that; the
  clients' behaviour is unchanged (#393).
- TypeScript: `restoreCollection` returns `clearedCount`, the number of
  tombstones cleared. Its `recordsRestored` field, which always carried that
  same tombstone count and not the records recovered, is deprecated and will be
  removed in a later release; use `clearedCount`, or
  `restoreCollectionCounts(...).recordsRestored` for the records recovered. The
  Rust, Python and Kotlin `restore_collection` docs now say they return the
  cleared count (#394).
- Rust: `Error::Api` now means the server answered with an error status. For a
  REST call its `code` is the answer's HTTP status; an error body carrying its
  own `code` field used to set it, so the same answer could report different
  statuses across SDKs. For a WebSocket call it is the status in the server's
  error frame (such as `401` or `500`). One case keeps its existing shape: a
  failure the server reports inside a successful streamed completion carries no
  status and stays `Error::Api` with code `500` (#390).
- Rust: errors the client makes itself no longer use `Error::Api`. A successful
  answer with an empty or unparseable body (`save_function`, `call_function`,
  `save_user_function`), a body whose `status` is not `success` (the two saves)
  and an `embed` answer with no embedding are `Error::Validation`, as
  `handle_response` already reported unparseable answers; they used to be
  `Error::Api` with status 200 or a made-up 500. A WebSocket connection that
  drops while a request waits for its answer, and a streamed completion that
  ends with neither content nor its done event, are `Error::Connection`; they
  used to be `Error::Api` with code 0 or 500. A send onto a WebSocket that is
  already closed is still `Error::WebSocket`, and a stream that sent content and
  then closed still returns that content, both as before. The two
  `Error::Connection` cases now report `true` from `Error::is_retryable()`, as
  every `Connection` error does; the client does not retry either itself, and
  retrying a streamed completion repeats the model call. An SSE subscription's
  bad URL is `Error::InvalidUrl` and its failed connect `Error::Http`, instead
  of `Error::Api` with code 0. In Python, none of these is an `ApiError` any
  more (#390).
- Update the Kotlin Gradle wrapper to 9.9.0 (#387), the TypeScript lockfile
  dependency `ws` to 8.22.2 (#388), and the Python development dependency `ruff`
  to 0.17.4 (#389).
- Rust: `WebSocketRequest::RawComplete`, a public enum variant, now holds
  `message_id` and a `RawCompletePayload` in place of the request's fields, the
  shape the server reads (#413). Code that builds or matches that variant
  directly changes with it.

### Fixed

- Direct HTTP function examples in Rust, Python, JavaScript and Go no longer
  send unsupported parameter `type` metadata. They check default pagination and
  explicit page contents instead of relying on success messages.
- Kotlin keeps the deprecated `ParameterDefinition.paramType` property for
  source compatibility but omits it from stored-function requests. Raw JSON
  saves and updates also strip parameter-level `param_type`, preserving defaults
  and nested payload fields. Regression tests exercise all four public
  save/update entry points. Matching examples omit retired metadata.
- The Rust convenience example uses fresh collection and upsert identities on
  each run, verifies the supplied ID is persisted, and checks collection absence
  after cleanup. Its exact count and pagination assertions remain.

- **Kotlin `countDocuments` refuses a negative count, as the other SDKs do (#405
  review).** A response whose `count` is negative (for example `-1`) was
  returned as a negative `Long`; it now throws `IllegalStateException`, the same
  refusal as a missing, null, string or fractional count. Zero is still a count.
  TypeScript and Rust already refused a negative count.

- **TypeScript reads a `message` text from a failed transaction call's body when
  it has no `error` text (#406 review).** A failed commit, rollback or savepoint
  call whose body is `{"message":"x"}` now reads as `x`, as the Rust client
  reads it, and `error` is still read before `message`; before, TypeScript kept
  the raw body text as the message.

- **Kotlin: `SerializationFormat.MESSAGEPACK` speaks MessagePack on REST
  (#418).** The format sent each body with no converter registered for
  `application/msgpack`, and read a reply as CBOR, a different encoding, so
  every MessagePack route failed. A MessagePack content converter now packs the
  same JSON value the JSON path sends with msgpack-core and reads a reply with
  the JSON path's settings, on the built-in client and on a caller-supplied one.
  Only the CRUD routes (insert, update, delete and find, by id or by query) use
  it, matched after the path of the base URL, so a base URL such as
  `https://host/ekodb` keeps them on MessagePack: batch operations and every
  other route, schemas and transactions included, send and ask for JSON. The
  builder drops a trailing slash from the base URL, so `https://host/` no longer
  makes requests to `//api/...`. The unused CBOR helpers and the
  `kotlinx-serialization-cbor` dependency are gone (also from the Kotlin
  examples), and `FieldType` refuses a decoder that is not JSON instead of
  reading every field as a string. The MessagePack helpers, shared with the
  WebSocket client, read an unsigned 64-bit integer exactly as a JSON value (a
  record field above the signed 64-bit range is still read as a float, as on the
  JSON path), refuse an extension value instead of reading it as null (a
  WebSocket frame holding one is dropped, as any frame that does not decode is),
  and refuse an integer beyond 64 bits instead of packing it as a double; a REST
  body holding one fails at once instead of being retried, and a body that
  already is a JSON value is packed as it is, so such an integer is refused
  instead of being rewritten as a double on the way. A WebSocket request,
  subscribe, tool registration or chat send whose frame cannot be sent removes
  the state it registered, so a stale entry cannot misroute a later frame.

- **TypeScript and Kotlin read a MessagePack error body as the server's message
  (#408).** On a MessagePack route the server encodes an error as MessagePack,
  and both SDKs read it as text, so the caller got undecodable bytes. A failed
  response whose `Content-Type` names MessagePack (in any letter case) and that
  decodes as a map is now rendered as JSON before the error is built, as Rust
  and Python already do; any other body, including a MessagePack one that is
  invalid or is not a map, is read as before. The error reads of the chat
  request and streaming paths in TypeScript use the same rule, as Kotlin's do.

- **`make install` and `make setup` no longer change script file modes (#411).**
  Both ran `chmod +x scripts/*.sh`, which made five scripts tracked as `100644`
  executable, so a clean checkout showed five mode changes after `make install`
  and a `git add -A` could commit them into unrelated work. Git already restores
  each tracked file's mode, so the chmod is gone.
  `scripts/test-script-modes.sh`, run by `make test-example-env`, keeps a
  `chmod` in the Makefile from changing the mode git tracks for any file. It is
  a whitelist: a Makefile line that holds the word `chmod` (a backslash
  continuation joined the way make and the shell join it) must be a plain recipe
  command, `chmod <mode> <path> ...`, with a literal mode and literal paths and
  nothing else (no operand that starts with `-`, glob, variable, quote,
  redirection, second command or absolute path). Each path must also name a
  tracked regular file exactly: spelled as git records it, reached without
  passing through a symlink, present on disk, and with no other hard link, and
  the file must keep the mode git records for it, the owner execute bit set
  exactly when it is tracked `100755`. An untracked path, a directory, a path
  inside `.git`, a path that does not exist yet (an earlier line may create it
  as a link), a symlink or a path through one, and a `.` or `..` segment are not
  plain, so a person approves that line. Any line that is not plain fails unless
  it is written in `scripts/test-script-modes.allow`, as it stands in the
  Makefile with its continuations joined; a row that matches no line fails, so
  an approval does not outlive its line. The allow file has no rows today: every
  `chmod` in the Makefile is a plain command the check settles itself.
  `make install-hooks` installs the hook with `install -m 755`, which replaces
  what is at the hook path instead of writing through a symlink there, and
  `ensure-hooks` links the hook without a `chmod`, because it already requires
  the target to be executable, so a link to another tracked file keeps its
  content and mode (`make test-hooks` covers both). The tracked set is read from
  the checkout's own index, with `GIT_DIR`, `GIT_INDEX_FILE` and `GIT_WORK_TREE`
  removed from the environment of the git call. A `GNUmakefile` or `makefile`
  (in any letter case) beside the Makefile, a Makefile that calls make's `eval`
  (which builds make text when make runs), a Makefile that holds a carriage
  return (make does not break a line on it), or a Makefile that sets `.ONESHELL`
  or `.RECIPEPREFIX` (as a target, in a target list, as a variable, or under a
  name that holds a `$`, which make can expand into one), fails the check, since
  make reads the first ahead of the Makefile and the others change how its
  recipe lines run. It does not read a command whose name is never spelled
  `chmod` on one line (`$(CHMOD)`, `c"h"mod`), `install -m`, a script a recipe
  runs that chmods on its own, a file the Makefile includes, another recipe line
  that replaces a path the chmod names before it runs, or a Makefile that
  redirects which program `chmod` is (an exported `PATH` or `SHELL`, a wrapper):
  it guards against accidents, not a Makefile written to defeat it.
  `--self-test` runs it against built fixtures.

- **Four WebSocket frames the server could not parse are fixed (#413, #414,
  #415, #416).** The Rust client's `raw_completion` sent its fields at the top
  level with no `messageId`, so the server could not read the request and the
  call waited until the connection closed; the Python client, which uses it, did
  the same. It now sends them in `payload` with a `messageId`, as every other
  request does. A WebSocket text search sent its field list as `fields`, which
  the server calls `search_fields`, and left out `language`, which the server's
  text search options require, so a search with fields or a limit was refused;
  in Rust, Python, TypeScript and Kotlin it now sends `search_fields` and
  `"language": "english"`, the server's default. A WebSocket `create_collection`
  with no schema sent `{}`, which the server refuses because a schema needs
  `fields`; it now sends `{"fields": {}}`. The Python WebSocket `query` sent
  `sort` as an object, while the server takes a list of
  `{"field", "ascending"}`; it now sends that list, from a dict of field to
  `"asc"`, `"desc"` or a bool, in the dict's order, or from a list of
  `{"field": str, "ascending": bool}` entries or `(field, direction)` pairs. Any
  other shape, an `ascending` that is not a bool included, raises `TypeError`
  naming the entry, and an unrecognised direction (an unknown string, or a value
  that is neither a string nor a bool) raises `ValueError`.

- **Document counts are exact past one page (#405).** Every SDK now counts with
  `POST /api/count/{collection}`, new in ekoDB server 0.84.0, and returns the
  server's `count`; a server without the route answers 404, which every SDK
  reports with the message
  `count requires ekoDB server 0.84.0 or later (POST /api/count is not available on this server)`
  and never answers by counting a page of records. Rust: `count_documents` no
  longer returns the length of one `find` page (capped by the server's default
  page of 1,000), and the new `count_documents_where(collection, filter)` counts
  the matches of a query expression; the 404 is `Error::Api { code: 404, .. }`.
  Python: `count_documents` takes an optional `filter` dict and raises
  `ApiError` with `status` 404 on an older server. TypeScript: `countDocuments`
  no longer stops at a `limit(100000)` find, which a host with a lower maximum
  limit refused with 400, and takes an optional `QueryExpression` filter; the
  404 is an `EkoDBApiError` with `status` 404. Kotlin: `countDocuments` (and
  `count`) no longer read the collection's `record_count` statistic, which
  returned 0 when absent, and a new `countDocuments(collection, filter)`
  overload counts matches; the 404 is an `EkoDBHttpException` with
  `statusCode` 404. Go: added by the paired `ekodb-client-go` change, released
  separately (`CountDocuments`, and `CountDocumentsWhere(collection, filter)`).
- **Calls on an existing transaction surface the server's error and are never
  re-sent (#406).** The server answers a failed commit, rollback or savepoint
  call with `{"error", "transaction_id", "retryable"}`, and a failed commit has
  already discarded its transaction when that answer arrives, so a re-sent
  commit can only come back 404 and hide the real cause. Commit, rollback,
  create savepoint, rollback to savepoint and release savepoint now report the
  HTTP status, the server's `error` text (the raw body when the body is not that
  JSON, the status when it is empty) and the `retryable` flag (`false` when
  absent or not a boolean). `retryable: true` means begin a new transaction and
  run the work again. No SDK re-sends those five calls any more, whatever the
  status, the flag or a transport failure; only a `401` is sent again, once,
  after the token is refreshed, because that request never reached the
  transaction. Begin and status are unchanged: a refused begin started no
  transaction and a status read changes nothing, so both keep each SDK's normal
  retry policy and error types (a begin still throttled after its retries is
  still each SDK's rate-limit error).
  - **BREAKING (Rust) — new `Error` variant.**
    `Error::Transaction { code, message, retryable }` is new, and `Error` is not
    `#[non_exhaustive]`, so a `match` on `Error` that lists every variant
    without a `_` arm must add an arm for it. `Error::is_retryable()` is `false`
    for it: that method says whether the client may re-send a request, and these
    calls are never re-sent. Before, commit, rollback and the savepoint calls
    returned `Error::Http` with the body dropped. The message reads the body's
    `error` before its `message`, as the TypeScript and Kotlin clients do.
  - Rust: on the MessagePack routes (insert, update, delete and their batch
    forms) an error body sent as MessagePack is decoded before the message is
    built; it used to be read as text and came back unreadable. The README's
    error examples match on `Error::Authentication`, not the long-removed
    `Error::Auth`, and the builder's `serialization_format` doc states the real
    default, MessagePack.
  - Python: the error is raised as `ApiError` with `status`, `message` and a new
    `retryable` attribute: the server's flag for a call on an existing
    transaction, the Rust error's `is_retryable()` for any other `ApiError`.
    Before, a failed commit raised `ApiError` or `RuntimeError` with no server
    message. The `Client.new` docstring and the README now state the real
    default format, MessagePack, on the routes that accept it.
  - TypeScript: `EkoDBApiError` gains `retryable`; for a call on an existing
    transaction its `message` is the server's `error` text, or
    `Admin request failed (HTTP N)` on a client that redacts errors. Before,
    those calls were re-sent on every 503, every 429 and every network error,
    and the message was `Request failed with status N: <raw body>`.
  - Kotlin: `EkoDBHttpException` gains `retryable` and takes a `message`; for a
    call on an existing transaction `message` is the server's `error` text. Its
    constructor is `@JvmOverloads`, so Java callers keep the `(int, String)`
    constructor. Before, those calls were re-sent on every 429, every 5xx and
    every transport failure.
  - Go: the matching change is in ekoDB/ekodb-client-go#123, which is still
    open; there `HTTPError` gains `Retryable`.
- Python: `RateLimitError` has a `retry_after_secs` attribute, as the module
  docstring and README already showed; it used to exist only as `e.args[0]`, so
  the documented example raised `AttributeError` at the moment a caller was rate
  limited. `args[0]` still carries the same value, and `status` is 429 (#395).
- Examples: `make test-examples` runs on a checkout that has only the
  repository's root `.env` and no client built yet. The Kotlin RAG step no
  longer prints the whole shell environment, secrets included, into the tracked
  `test-examples-rag.md` when `examples/kotlin/.env` is missing; it loads that
  file only when it exists, sourcing it with `set -a`. The Go test runner and
  `transactions.go` treat a missing `examples/go/.env` as optional, as the other
  Go examples already did. The Python direct examples build the Python client
  first, which `document_ttl.py` and `websocket_ttl.py` import. The Go client
  examples' temp directory honours `TMPDIR`; macOS `mktemp -d` without a
  template does not.
- `make deploy-client-py` no longer prints the environment, `MATURIN_PYPI_TOKEN`
  included, when `.env` exists but holds no assignments. It now sources `.env`
  with `set -a`, as the Kotlin RAG example step does. A sourced line is read as
  shell, so a value containing any shell special character must be quoted as it
  would be in a shell script; a usual `pypi-` token contains none and needs no
  quoting.

### Migration note: the 0.32.0 collection-permission change was breaking

0.32.0 changed `updateApiKeyCollectionPermissions` /
`update_api_key_collection_permissions` in Rust, Python, TypeScript and Kotlin
in a breaking way, and its changelog did not mark it **BREAKING** (#392). The
released 0.32.0 block stays as it shipped; this note is the record.

- **What changed.** The request names the key by its id (`key_id`), not by its
  secret (`api_key`), and the method returns the grant's change
  (`CollectionPermissionChange`, `{ before, after }`) instead of the whole
  `ApiKey`.
- **The old call still exists** as `legacyUpdateApiKeyCollectionPermissions` /
  `legacy_update_api_key_collection_permissions`, with the 0.31 request and
  return types, for servers that predate the key-permission routes.

TypeScript, before (0.31) and after (0.32 and later):

```ts
// 0.31
const key: ApiKey = await admin.updateApiKeyCollectionPermissions({
  api_key: secret,
  collection: "users",
  read: true,
  write: false,
});

// 0.32+: name the key by id; the result is the grant's before/after
const change: CollectionPermissionChange =
  await admin.updateApiKeyCollectionPermissions({
    key_id: keyId,
    collection: "users",
    read: true,
    write: false,
  });
console.log(change.after);
```

Rust, before and after (the three field-list edits default to
`PermissionEdit::Keep`, which leaves them unchanged):

```rust
// 0.31
let key: ApiKey = admin
    .update_api_key_collection_permissions(&UpdateApiKeyCollectionPermissionsRequest {
        api_key: secret.to_string(),
        collection: "users".to_string(),
        read: true,
        write: false,
        select_fields: PermissionEdit::Keep,
        exclude_fields: PermissionEdit::Keep,
        writable_fields: PermissionEdit::Keep,
    })
    .await?;

// 0.32+: name the key by id; the result is the grant's before/after
let change: CollectionPermissionChange = admin
    .update_api_key_collection_permissions(&UpdateApiKeyCollectionPermissionsRequest {
        key_id: key_id.to_string(),
        collection: "users".to_string(),
        read: true,
        write: false,
        select_fields: PermissionEdit::Keep,
        exclude_fields: PermissionEdit::Keep,
        writable_fields: PermissionEdit::Keep,
    })
    .await?;
```

Python and Kotlin follow the same shape: pass `key_id` and read `before` /
`after` from the result.

## [0.33.1] - 2026-11-09

### Changed

- Tests: the rejected function-grant reply shapes assert each SDK's own refusal
  message, and TypeScript, Kotlin and Python pin that a lone surrogate in a
  grant pattern is refused before any request.
- **BREAKING (Rust) — new public fields.** `UserFunction` gained `created_by`
  and `run_as`, `CreateApiKeyRequest` gained `function_permissions`, and
  `ApiKey` and `ApiKeyPermissions` gained `function_permissions`. Code that
  builds these with struct literals must add the fields (`None` or empty);
  `UserFunction::new` and `CreateApiKeyRequest`'s `..Default::default()` already
  cover them.
- Kotlin: move every Ktor module (client core, CIO, content negotiation, kotlinx
  JSON serialization, WebSockets, logging, encoding, and the test mock) to 3.6.1
  together, and mirror the same pins in the flat-JAR Kotlin examples, so no
  build mixes Ktor 3.6.0 and 3.6.1 artifacts.
- make test-examples ran and updated.

### Added

- Rust, Python, TypeScript, Kotlin: stored-function call grants. A key registers
  with `function_permissions` (`pattern -> ["call"]`, where a pattern is a
  function label, a label prefix ending in one `*`, or `*`); key records and the
  aggregate permission read return the grants; and list/get/put/delete methods
  address one pattern by key id. Patterns are validated before HTTP (non-empty,
  at most 256 bytes, no control or invisible character, `*` only last) and a
  server that predates the grants reads as none.
- Rust, Python, TypeScript, Kotlin: stored-function definitions carry `run_as`
  (`caller` or `author`; any other value is rejected, including when a
  definition is read) and the read-only, server-recorded `created_by`. The Rust
  `UserFunction` and the Kotlin typed function reject unknown fields, so they
  could not decode a function from a server that records authors; with the new
  fields known they now do.
- Function grant patterns that are the bare segments `.` or `..` are rejected
  before sending: a bare dot segment cannot be addressed in a URL path, and the
  server refuses them as grant patterns too (since ekoDB 0.81.1).
- Shared `admin-function-permissions-contract.json` fixture and a common
  contract section in `ekodb-client-ts/ADMIN.md`; the `client_admin` examples
  exercise function grants in every language.

### Fixed

- Python: `save_function`, `update_function`, `save_user_function` and
  `update_user_function` refuse a `run_as` other than `"caller"`, `"author"` or
  `None` before sending. A tuple or a non-finite float used to become JSON null,
  which read as unset and applied the server's default.
- TypeScript: the `param_type` JSDoc now sits on `functionRequestBody` instead
  of `checkRunAs`, and `ekodb-client-ts/ADMIN.md` states that the per-key
  function list returns grants in the server's stored, code-point-sorted order.
- Kotlin: the raw `JsonObject` user-function methods (`saveUserFunction`,
  `updateUserFunction`, `getUserFunction`, `listUserFunctions`) now refuse a
  `run_as` other than `caller` or `author`, before sending a definition and when
  reading one, as the typed function methods already did. An explicit `null` or
  an absent field still reads as unset.
- The shared `admin-function-permissions-contract.json` fixture lists bare `.`
  and `..` among its rejected patterns, so every SDK's suite now exercises that
  rule on the function-grant methods themselves.
- Rust, Python, TypeScript, Kotlin: one rule for reading `function_permissions`
  in a reply, on key records and on the aggregate permission read. It may be
  absent or `null` (no grants), a list of grants, or the registration map
  `pattern -> ["call"]`, and an empty pattern is refused in either form.
  Previously the map accepted an empty pattern in TypeScript, Kotlin and on Rust
  key records, and the Rust aggregate read refused `null` and the map. The
  shared fixture carries the accepted and refused shapes, and every SDK's suite
  reads them. A `null` rights value in the map (`{"report_*": null}`) is among
  the refused shapes.
- Rust, Python, TypeScript, Kotlin: function grants read sorted by pattern in
  Unicode code-point order whichever shape the reply uses. A list reply used to
  keep the server's order while the registration map was sorted, and TypeScript
  and Kotlin sorted the map by UTF-16 code unit, so a pattern outside the Basic
  Multilingual Plane came before one in U+E000..U+FFFF there and after it in
  Rust, Python and Go. The shared fixture adds an out-of-order list and that
  Unicode case in both shapes.
- TypeScript: registration refuses a sparse rights array (such as
  `new Array(1)`) for function and collection grants before sending. `every`
  skips holes, so such an array passed the local check and reached the server as
  `[null]`.
- Tooling: `make deploy-client-py` installs and runs `twine` and `maturin` from
  the repository `.venv` instead of the system Python, which a uv- or
  Homebrew-managed interpreter refuses to modify
  (`externally-managed-environment`).

## [0.32.0] - 2026-11-02

### Added

- Rust: key-id permission resources, collection/KV facet reads and
  PUT/PATCH/DELETE changes, key ids, typed KV grants, and an explicit legacy
  collection-edit facade with cached capability detection. (#345, #324)
- Python: expose the matching Rust admin operations through the compiled PyO3
  binding and typed request/result models, including nullable registration KV
  grants and required aggregate KV arrays. (#345)
- TypeScript: typed key-id permission resources, facet reads and changes,
  preserved DELETE response bodies, and explicit legacy collection edits. (#345)
- Kotlin: matching coroutine admin operations, key ids, KV grant models,
  before/after changes and cached route detection. (#345)

### Fixed

- Examples: the README explains how to register the example API key with
  `POST /api/auth/register` (admin key in `api_key`, optional `key` of at least
  32 characters and 8 distinct characters, `400` and `409` outcomes), matching
  the authentication guide.
- Examples: every chat, chat-stream, RAG and AI-function example requests a
  4,096-token output budget instead of 1,024. The server refuses a response that
  stops at the budget, and a reasoning model's reasoning counts against it, so
  the smaller budget could end the open-ended prompt without an answer.
- Keep Kotlin coroutine runtime/test dependencies on a resolvable release and
  align standalone example serialization dependencies with the client. (#353)
- Reject unpaired UTF-16 surrogates in Kotlin permission-facet names before
  authentication instead of encoding them as question marks in request paths.
  Preserve U+FFFD and supplementary characters, with matching Rust, compiled
  Python and TypeScript boundary regressions. (#345)
- Make SDK version bumps portable and non-interactive, validate versions before
  changing manifests, synchronize prerelease install snippets, refresh generated
  lock metadata, and stamp release notes in UTC. (#207)
- Align Rust, compiled Python, TypeScript and Kotlin permission-facet validation
  with the explicit Unicode contract, backed by one shared accepted/rejected
  name fixture and public HTTP-boundary tests.
- Retry failed or unreadable legacy permission health reads while caching only
  successful stable versions and preserving sanitized transport errors.
- Select only the current Kotlin client binary JAR for examples, excluding stale
  versions and classifier JARs.
- Example fallback keys meet the registration minimum of 32 characters and eight
  distinct characters; the existing example parity check rejects regressions.
  Disposable admin examples support both route generations, verify modern key
  ids and KV changes, and prefer ids during owned-key cleanup. (#344, #345)
- TypeScript, Rust and Python function examples retain their owned function
  label during updates so repeated runs do not collide with a fixed renamed
  label. (#348)
- Kotlin examples accept an absent local dotenv file when the runner supplies
  process environment variables, using the existing optional-file idiom. (#349)
- **Skip WebSocket control frames in the Rust TTL example** — `websocket_ttl`
  read the first frame after its query as the reply. The server pings each
  connection as a heartbeat, and that ping can arrive first, so the example
  parsed an empty ping payload as JSON and failed with "EOF while parsing a
  value". It now skips ping, pong and raw frames until the first data frame,
  which must be the JSON reply, within the same 10-second limit. A binary frame
  or a close before the reply is still an error. The other direct WebSocket
  examples already read past control frames.

- **Generate and verify embeddings in the Go AI example** — Load the example
  articles before embedding their content, matching the other SDK examples.
  Reject missing chat text, unexpected record counts and empty vectors instead
  of reporting success for a zero-record result. (#339)

### Changed

- Permission updates target key ids and use PATCH semantics. New resources are
  documented for server 0.80.0; a successful capability probe also supports
  prereleases and pre-cap builds reporting 0.79.2. Explicit legacy collection
  updates retain the 0.79.2 minimum and secret-targeted request only for
  detected legacy routes. Keep the historical fixtures and add a synthetic
  modern contract with transport-boundary tests across all five SDKs. (#345)

- **Refresh AI example models and completion budgets** — Select cost-sensitive
  Luna models across all five SDK example sets, using GPT-5.6 Luna for the
  WebSocket client-tool scenario. Bound chat-session and stored-stage
  completions to 1,024 tokens, preserve smaller raw-completion limits, omit
  custom temperatures and explicitly select the small embedding model in AI
  functions. Expose the existing branch completion limit in the Python binding
  without changing prior positional calls. Document live-run costs and provider
  compatibility limits. (#337)
- **Use the released Go SDK in examples** — Replace the placeholder module
  requirement with v0.31.1 while retaining the sibling checkout for local
  development. Document updating that checkout before compile-only example
  builds. (#332)

### Security

- **Match the patched Go example toolchain** — Require Go 1.27.3 or newer in the
  Go example module and README, matching the Go SDK minimum for the crypto/x509
  certificate-verification fix (GO-2026-6809). Existing example CI reads this
  minimum from the module file. (#334)
- **Refresh native TLS and async dependencies** — Update all three Cargo
  lockfiles to rustls 0.23.46, rustls-webpki 0.103.16, webpki-roots 1.0.10, and
  Tokio 1.53.3, addressing RUSTSEC-2026-0346 through RUSTSEC-2026-0349,
  RUSTSEC-2026-0381, RUSTSEC-2026-0382, and RUSTSEC-2026-0386. Raise the Tokio
  manifest minimum to the patched release. Applications and native Python wheels
  must be rebuilt to pick up embedded TLS and certificate-store fixes.
- **Require patched Python example dependencies** — Set compatible minimums for
  aiohttp, multidict, python-dotenv, requests, certifi, and urllib3, and for the
  Black development formatter. Preserve Python 3.10 support and document
  refreshing existing environments and their interpreter. (#332)
- **Pin patched Node LTS in SDK CI** — Run TypeScript unit tests on Node 24.22.1
  instead of allowing a major-only selector to use an older cached runtime.

## [0.31.0] - 2026-10-20

### Added

- API-key admin entry points for Rust, Python (including the compiled PyO3
  binding) and Kotlin, matching TypeScript's five-operation 0.79.2 contract.
  Preserve omitted/null/empty restriction edits and response metadata; gate
  updates on authenticated server version, sanitize errors and bound auth
  retries. Add recorded HTTP-boundary tests and matching disposable admin
  examples across all five SDKs. (#320)
- Canonical `sdk-parity` skill and mandatory repository guide loaded by Codex,
  Claude and Copilot. Require verified five-SDK evidence and ticketed gaps
  before implementation and completion. Reuse the existing example parity gate.
  (#320)

- TypeScript `@ekodb/ekodb-client/admin` entry point for API-key creation,
  listing, revocation, current-token permissions and single-collection grant
  updates. Defaults to non-admin creation, preserves field restrictions on
  reads, redacts credential-bearing failures and avoids ambiguous create
  retries. Includes packed-package import checks and an opt-in disposable
  lifecycle test. Collection updates replace read/write and support three-state
  field edits: omitted/undefined keeps a restriction, null clears it, and an
  array replaces it. Earlier servers remove a grant's field restrictions on this
  call, so the method requires ekoDB 0.79.2 or later. Live disposable
  verification on 0.79.2 confirms all nine field/state cases plus mixed edits,
  fresh-token readback and revocation with absence verification. (#317)

## [0.30.1] - 2026-10-17

### Changed

- Update Rust lockfile dependencies `serde_json` and `tokio-util`. (#303, #306)
- Update the Python development dependency `ruff` to 0.17.0. (#304)
- Update TypeScript lockfile dependencies `@types/node` and `vitest`. (#305,
  #307)
- Update Kotlin JVM and serialization plugins to 2.4.21, the versions plugin to
  0.66.0, MessagePack core to 0.9.12, and the Gradle wrapper to 9.8.1. (#227,
  #308, #309, #310, #311)

### Fixed

- Kotlin standalone examples now match the client library's Kotlin, Ktor,
  MessagePack, and Gradle wrapper versions. The examples load the client as a
  flat JAR, so their older Ktor runtime caused `NoSuchMethodError` when the
  client requested an auth token.

## [0.30.0] - 2026-10-10

### Changed

- Kotlin client now uses Ktor 3.6.0 across its HTTP and test modules and Gradle
  wrapper 9.8.0. (#288, #289, #290, #291)
- Kotlin `FieldType.dateTime` now accepts `kotlin.time.Instant`; the deprecated
  `kotlinx.datetime.Instant` overload and direct compatibility dependency are
  removed. The deprecated `callFunction(collection, label, params)` overload is
  also removed; use `callFunction(labelOrId, params)`.

### Fixed

- Kotlin build no longer uses the deprecated Gradle versions plugin ID or task
  registration syntax. Removed compiler warnings in the query builder, field
  serializer, and tests.
- **Parity matrix published version.** Link to the latest release so the
  published-version header stays current without a manually maintained number.
  (#174)
- **Kotlin example wrapper.** Align the example project's Gradle wrapper with
  the Kotlin client at 9.8.0, including its launch scripts and wrapper JAR.
  (#248)

### Added

- Go paired-vector search example prints the server's optional execution path
  when available. Requires the Go client 0.30.0 `ExecutionPath` field. (#94)
- Kotlin search example and README now show directional matching with paired,
  indexed `query_embedding` and `document_embedding` Vector fields. The live
  example asserts that complementary and same-field searches return different
  top records. (#277)
- Rust search example and README now show the same paired-vector directional
  pattern with live top-record assertions. (#281)
- TypeScript search example and README now show the same paired-vector
  directional pattern with live top-record assertions. (#282)
- Python search example and README now show the same paired-vector directional
  pattern with live top-record assertions. (#283)
- Go search example and README now show the same paired-vector directional
  pattern with live top-record assertions. (#284)

## [0.29.0] - 2026-10-08

### Added

- Expose the optional vector index `dimension` in the Rust, Python, TypeScript,
  and Kotlin schema types. The index enforces that vector length from the first
  write; unset values are omitted from the request. The server refuses a value
  that is not a positive integer. (#279) Rust: `IndexConfig::Vector` gains a
  `dimension` field, so a struct literal or a destructure without `..` needs
  `dimension: None`.

## [0.28.0] - 2026-10-08

### Added

- Expose HNSW `ef_search` on search requests and vector index configuration in
  the Rust, Python, TypeScript, and Kotlin clients. Request values override the
  index default; omitted values leave the server default in effect. (#267)

### Fixed

- Rust dependency checks and updates now include the standalone `examples/rust`
  manifest and lockfile. `deps-update-all` previously skipped that lockfile,
  leaving its `rustls` below the patched 0.23.45 version even when the other
  Rust lockfiles were current. The update summary now notes that Kotlin
  dependency versions still require manual changes. Kotlin example builds now
  ignore their generated `.kotlin` cache.
- **CI does no work on a draft PR and runs when the PR is marked ready.** The
  `pull_request` triggers in `unit-tests.yml` and `examples-inventory.yml` now
  list `types: [opened, synchronize, reopened, ready_for_review]`, and every job
  carries `!github.event.pull_request.draft` in its `if:`. The guard is a no-op
  on `push` and `schedule` runs. The unit-test `summary` job keeps `always()`
  but skips on a draft too, where it would otherwise render four "Failed" rows
  for tests that never ran. (#260)
- Kotlin insert/update now forward cache and projection options. Its timeout
  bounds connection, request, and socket waits even with an injected HTTP
  client; injected clients explicitly own their transport plugins. TypeScript
  insert/update now forward the matching cache and projection options. Rust
  update now forwards its existing projection options, and Python update exposes
  them through the binding. (#269)
- Kotlin batch insert and update now retain server per-item failures. A failure
  reports its ID and error; its input index is nullable because the server can
  return no ID or an ID shared by multiple inputs. `batchUpdate` now returns
  `BatchResult` instead of a bare list so callers can inspect failures. (#268)
- `upsert` now inserts with the requested ID on a miss in Rust, Python,
  TypeScript, and Kotlin, with the ID argument taking precedence over a
  conflicting record field. Python now uses the shared Rust upsert path instead
  of a text-matched update fallback, and `bypass_ripple` can be omitted as
  documented. Upsert remains a non-atomic read and write. (#270)

## [0.27.0] - 2026-09-16

### Added

- **Cross-language example parity.** Add one offline stored-function contract
  example to Rust, Python, Go, TypeScript, and Kotlin, plus a parity gate that
  normalizes language naming and fails when a scenario exists in only part of
  the SDK set. The build now compiles every discovered client example in all
  five SDK languages and checks both handwritten and compiled JavaScript.
- **Stored-function contract coverage.** Generate a 67-variant, fully populated
  fixture from the authoritative function enum; enforce exact variant/field
  parity across Rust/Python, TypeScript, and Kotlin; and round-trip every case
  through the primary local and CI gates with a non-vacuous coverage floor.
  Rust, Python, and Kotlin now reject unknown stored-function data rather than
  silently dropping it, while TypeScript preserves unknown JSON through an
  actual get-and-update transport boundary. (#205)
- **Stored-function stage parity.** Add `AddToSet`, `StandardDeviation`, and
  `ApproxDistinct` group operations (#231); field comparison conditions in
  TypeScript and Kotlin (#232); and `Upsert`, `Increment`, `Push`, `SetField`,
  `AddFields`, and `CurrentDatetime` stages across the client models (#233).
- **Manual schedule triggering.** Expose `trigger_schedule`/`triggerSchedule` in
  Rust, Python, TypeScript, and Kotlin, using the server's escaped
  `POST /api/schedules/{id}/trigger` route. (#239)

### Changed

- **Server-default transaction isolation.** Omitting the isolation level now
  sends an empty request object in all four clients instead of forcing
  `ReadCommitted`. (#234)
- **Chat request cleanup.** Remove the retired `force_summarize` option from
  Rust, Python, TypeScript, and Kotlin request surfaces. Python callers using
  positional optional arguments must remove the former `force_summarize` slot to
  avoid silently shifting later values; prefer keyword arguments. (#235, #243)
- **Dependency and toolchain updates.** Integrate TypeScript 7 (#191),
  `tokio-tungstenite` 0.30 (#192), Gradle 9.7.1 (#193), Ruff 0.16.6 (#223),
  Vitest 5 (#224), kotlinx-datetime 0.8 compatibility artifacts (#226), and
  Foojay resolver convention 1.0 (#228), completing the deferred dependency
  decisions tracked by #219. Kotlin serialization 2.4.20 and `msgpack-core`
  0.9.12 remain excluded because their CodeQL and Kotlin gates, respectively,
  are failing. (#225, #227)

### Fixed

- **Live example and restore contracts.** Load one root credential set across
  aggregate, per-language, direct, and client example runs while preserving
  explicit CI overrides; force the update-action sequence endpoint to JSON; use
  the current restore response fields (`restored` and `cleared_count`); and
  temporarily disable live restore calls with a server-team TODO while the API
  reports that deleted data is not recoverable. The Rust TTL example now uses
  unquoted IDs, bounded requests, status checks, and record-scoped cleanup;
  cleanup errors fail Go and Kotlin examples instead of printing false success.
  The TypeScript distinct-values example now resolves its `.env` path under ESM,
  Python streaming bindings correctly default optional provider/model arguments,
  chat examples fail on stream errors or premature EOF, schedule examples clean
  up temporary resources on failures, and Kotlin examples use the same Gradle
  9.7.1 wrapper as the client. Function parameters no longer send the retired
  `param_type` field, and the root environment loader now fails clearly when no
  API key is configured and has dedicated shell tests. TypeScript KV paths now
  preserve colon-delimited keys while still escaping path separators, and
  cross-language examples unwrap typed response fields instead of printing
  `null`, `undefined`, or `[object Object]`. (#245, #248, #249)
- **KV-link response and cleanup contracts.** TypeScript now types link queries
  as arrays and link mutations as `null`; Kotlin decodes the documented `null`
  mutation response; and Rust, Go, and Kotlin examples explicitly unlink every
  relationship before deleting its owning key. (#241, #242)
- **Executable examples track the current API.** Correct schedule, transaction,
  goal, agent, streaming, embedding, JWT, KV-link, and Kotlin function examples;
  restore Kotlin distinct-values coverage; and make example-build failures
  propagate instead of being reported as expected.
- **Kotlin examples authenticate with the real configured key.** The Gradle
  `run` task unconditionally forwarded a hardcoded placeholder API key (and
  placeholder base URLs) into the example JVM's environment even when the
  invoking shell hadn't set one, which `dotenv-kotlin` then preferred over
  `examples/kotlin/.env`'s real key — every Kotlin example run via
  `make test-examples-kotlin` authenticated with the placeholder and got a 401.
  The forwarding is now removed entirely — a `JavaExec` task already inherits
  the invoking shell's environment, so no fallback or explicit forwarding is
  needed. Also fix `ClientAdvancedCrud.kt` decrementing a Float field with an
  int literal, which ekoDB's typed-value semantics reject. (#244)
- **CI now compiles every Go example.**
  `examples/go/client_chat_message_stream.go` called `ChatMessageStream` with
  two arguments after the method gained a `context.Context` parameter.
  `scripts/run-client-examples.sh check go` already compiled these files
  individually against a checkout of `ekodb-client-go`, but nothing in CI called
  it. Wire it into a new job, plus a daily schedule trigger since a drift like
  this one originates in `ekodb-client-go` and touches no path this repo's
  existing triggers watch.

  The job checks out ekodb-client-go's default branch, but a same-named branch
  is checked out instead when one exists there -- this repo's PRs are sometimes
  paired with a matching branch on ekodb-client-go for coordinated cross-repo
  changes, and checking out its default branch unconditionally fails every such
  PR until the paired branch merges first. (#179)

- **Stored-function filter safety.** Add a typed, adjacently-tagged query
  expression representation and validate legacy raw objects at stage
  construction, so bare filters, unsupported operators, empty logical groups,
  and invalid `Not` cardinality fail locally instead of invalidating a whole
  stored function on the server. Correctly tagged raw objects remain supported
  in all four clients. (#202)
- **Lossless stored-function models.** Preserve Kotlin HTTP timeout/output
  fields (#203), correct Rust/Python search and mutation stage shapes and
  full-precision vectors (#204), and preserve `transaction_config` in Rust,
  Python, TypeScript, and Kotlin (#206).
- **Rust vector values.** Preserve the distinct
  `{"type":"Vector","value":[...]}` envelope rather than decoding it as an
  ordinary array. (#217)
- **Cross-client surface corrections.** Decode Kotlin KV-link results as an
  array (#236), expose the complete TypeScript JWT algorithm set (#237), and
  correct README goal-status, agent-model, and schedule examples (#238).
- **Worktree hook installation.** Resolve the shared Git hooks directory in
  linked worktrees and fail loudly on invalid hook state.

## [0.26.4] - 2026-09-12

### Added

- **`update_schema_constraints`/`updateSchemaConstraints` added to all four
  client languages (Rust, Python, TypeScript, Kotlin).** The schema-update
  endpoint had no client method at all in any language — only
  `create_collection`/`get_schema` existed. Each language sends
  `PUT /api/schemas/{collection}` with a `{"constraints": {...}}` body, where
  each field's update object (`field_type`, `default`, `unique`, `required`,
  `enums`, `max`, `min`, `regex`) is optional and only set attributes are
  serialized (partial-update semantics). (#230)

### Changed

- **Tags and Releases are cut by CI on a version cap.** A `chore(*): vX.Y.Z`
  merge to `main` tags itself and publishes the Release from this file's block;
  package publishing stays the manual scripts (#220). (#221)

## [0.26.3] - 2026-09-10

### Changed

- **Compatible dependency refresh** (#214). `make deps-update-all` on top of
  0.26.2, inside existing semver ranges: Rust `uuid` 1.26.1 and
  `async-compression` 0.4.46 with their lock refresh; TypeScript lockfile `vite`
  8.3.0, `rolldown` 1.2.8, `@types/node` 26.5.1, `obug` 2.2.1. `pyproject.toml`
  and the Kotlin manifest unchanged. The Go client needed no change.

### Fixed

- **Kotlin Vector record values.** Preserve the
  `{"type":"Vector","value":[...]}` wire envelope in insert/update/upsert and
  decode tagged vectors symmetrically, including nested values. Ordinary arrays
  and search-query vectors retain their existing array representation. Add a
  shared insertion fixture and an opt-in live
  create/insert/search/filter/upsert/cleanup contract. Earlier schema-only
  validation did not exercise insertion.

- **Kotlin schema field types.** Canonicalize known type names in
  `FieldTypeSchemaBuilder`, so lowercase inputs such as `string` and `vector`
  emit server-compatible `String` and `Vector`. Preserve canonical names,
  unknown types, and vector-index options. Both `Vector` and `Array` are
  accepted for vector-indexed fields on server 0.72.2.
- **Kotlin HTTP errors.** Expose terminal request failures through
  `EkoDBHttpException`, with `statusCode` and `responseBody`. Stop retrying
  terminal client errors, and throw on exhausted server errors for every
  request: previously the raw error response was returned, so most methods
  decoded the error body as their result (collection creation silently
  succeeded, `update` returned the error body as a `Record`), and the methods
  that did check status reported the failure with their own prefix. Exhausted
  5xx now surfaces as `Request failed with status <code>: <body>`; the message
  format of other failures is unchanged. Authentication refresh and rate-limit
  retries remain supported.

## [0.26.2] - 2026-09-08

### Changed

- **Coordinated client patch release.** Align the Rust, Python, TypeScript, and
  Kotlin client manifests and lockfiles on version `0.26.2` after the Kotlin
  typed-search and cross-client wire-parity work from #208. The Go client’s
  corresponding search metadata follow-up is tracked in the separate
  `ekodb-client-go` repository.

## [0.26.1] - 2026-09-07

### Added

- **Kotlin typed search.** Add serializable `SearchQuery`,
  `SearchResult`/`SearchResponse`, `DistanceMetric`, a fluent builder with
  existing QueryBuilder prefilters, and typed `search` overloads. All current
  Rust/TS search fields are expressible, including custom hybrid weights and
  named vector fields. Raw JSON search and legacy helpers remain
  source-compatible; helpers retain `_score` injection and their existing
  defaults. Shared request fixtures protect Rust/TypeScript/Kotlin wire
  agreement.

### Fixed

- **Kotlin chat retrieval fields.** Serialize `FieldSearchOptions.field` as
  `field_name`, matching Rust and the documented server requirement. The Kotlin
  constructor/property name remains unchanged. Persisted JSON using the old
  `field` key must be migrated to `field_name`.

- **Kotlin search JSON transport.** Force JSON request/response negotiation for
  search even with experimental MessagePack selected, matching Rust/TypeScript.

- **Client methods that targeted routes the server does not expose.** KV
  document linking used `GET /api/kv/links/{key}`, `POST /api/kv/link` and
  `POST /api/kv/unlink`; the server exposes `GET /api/kv/{key}/links`,
  `POST /api/kv/{key}/links/{collection}/{document_id}` and **`DELETE`** for
  unlink. The identifying triple belongs in the path; the body carries the
  optional link payload, which `kv_link` now accepts instead of discarding.
  Schedule pause and resume POSTed to `/api/schedules/{id}/pause` and `/resume`,
  which have never existed — both are now a partial update,
  `PUT /api/schedules/{id}` with `{"enabled": bool}`, which the server already
  uses to recompute the next execution time. Every one of these calls 404'd, in
  every language, while their tests passed.

- **Field names the server rejects.** `BatchDelete` sent `ids` and no collection
  where the server requires `collection` and `record_ids`. `FieldSearchOptions`
  serialized `field` where the server requires `field_name`, so any non-empty
  per-collection field list was refused.

- **`FunctionCondition` was missing all four comparison variants**
  (`FieldGreaterThan`, `FieldLessThan`, and the two `OrEqual` forms). Numeric
  and datetime gates were unexpressible, and reading back a function that used
  one failed to deserialize — so get/edit/update threw on any function authored
  through another surface.

### Changed

- **BREAKING — `filter`, `sort`, `limit` and `skip` now take a collection and
  build a `Query` stage.** They previously emitted `Filter` / `Sort` / `Limit` /
  `Skip`, none of which the server has a variant for; because a function's stage
  array deserializes as a unit, one such stage rejected the **entire** function.
  No stage NAME was removed — all four remain and now produce a stage the server
  accepts, and callers add the collection as the first argument. The underlying
  TYPES did change: Kotlin's `FunctionStageConfig.Filter`/`Sort`/ `Limit`/`Skip`
  sealed subclasses and the TypeScript union members are gone, so
  `FunctionStageConfig.Filter(...)` and an exhaustive `when` over them no longer
  compile.

  In Kotlin these moved from sealed subclasses to companion factories
  (`FunctionStageConfig.filter(collection, json)`), because kotlinx rejects two
  subclasses of one sealed hierarchy sharing a serial name and they could not be
  retagged `Query` while `Query` exists. `sort` takes typed `SortFieldConfig` so
  `ascending`, which the server requires, cannot be omitted.

- **BREAKING — `kv_link` gained an optional link-payload argument.**

### Notes

Fixed alongside a dependency integration; see the PR for the verification
matrix. None of these fixes has been exercised against a running server — they
are verified against the server's route definitions and body structs, and the
tests assert the request the client emits. A contract test that drives a real
client against a real server is what would have caught this class in the first
place, and remains outstanding.

## [0.26.0] - 2026-09-04

### Added

- **`ChatModels` carries `gemini` and a per-provider `providers` status map
  (#183).** `GET /api/chat_models` now says _why_ each provider's list looks the
  way it does, so a rejected key is distinguishable from a missing one — both
  were an empty list before. Rust: `Models.gemini` and
  `Models.providers: BTreeMap<String, ProviderStatus>` with
  `ProviderStatus { status: ProviderState, verified, http_status, message, model_count }`
  and `is_usable()`; an unknown status name decodes to `ProviderState::Unknown`
  rather than failing, so a newer server cannot break the client, and
  `ProviderState::as_str()` / `Display` print the wire string (`auth_failed`),
  which is what the README and the example show. TypeScript:
  `ChatModels.gemini?` and
  `ChatModels.providers?: Record<string, ChatProviderStatus>`. Kotlin:
  `ChatModels.gemini`, `ChatModels.providers: Map<String, ChatProviderStatus>`
  with `ChatProviderState` (unknown → `UNKNOWN`) and `isUsable`, returned by the
  new `chatModels()` beside the raw-`JsonObject` `getChatModels()`. Python
  returns the same keys in the dictionary. Every field is optional / defaulted,
  so a server that predates them still parses. The `client_chat_models` example
  in each language prints the status beside the lists. Pairs with the
  server-side change, tracked internally.
- **Stream errors carry the provider-failure classification.** When a chat
  stream fails because of the LLM provider, the server now classifies the
  failure — `error_kind` (`provider_auth_failed`, `provider_permission_denied`,
  `provider_billing`, `provider_rate_limited`, `provider_unavailable`,
  `provider_unreachable`, `provider_not_configured`, `provider_request_error`),
  `provider`, the provider's own `provider_status`, and `retry_after_secs` on a
  rate limit — on both the SSE `error` event and the WebSocket `ChatStreamError`
  message. Rust: `ChatStreamEvent::Error` now carries a
  `ChatStreamError { message, error_kind, provider, provider_status, retry_after_secs }`
  with `is_provider_failure()`. The payload used to be the bare `String`;
  `ChatStreamError` derefs to `str`, compares to `&str` / `String`, converts
  into `String` and `Box<dyn Error>`, and `Display` is the message, so
  `eprintln!("{err}")`, `err.to_string()`, `err == "…"`, `err.contains(..)` and
  `String::from(err)` compile and mean what they did — only code that binds the
  payload as a `String` by type reads `.message` now (the one source-level
  change on the 0.x line). TypeScript: the `{ type: "error" }` event carries
  them as `errorKind`, `provider`, `providerStatus` and `retryAfterSecs` —
  camelCase like the rest of the event's shape, mapped from the wire keys.
  Kotlin: `ChatStreamEvent.Error` gains `errorKind`, `provider`,
  `providerStatus`, `retryAfterSecs` and `isProviderFailure`, with the
  one-argument form unchanged. Python: the event dict carries the same keys when
  present. A transport failure or a plain server error stays a bare message.
  Every SSE loop (Rust, and through it Python; TypeScript; Kotlin) recognises an
  error frame by its `event: error` name as well as by an `error` key, so a
  `message`-only payload is an `Error` rather than a skipped frame — Rust
  exposes that as `ChatStreamError::from_error_event`. On the WebSocket route
  `ChatStreamErrorPayload.error` is a JSON value rather than a `String`, so a
  structured `error` (or a `message` instead of `error`) still deserializes; the
  text rule is the same on every path, and an empty string counts as absent. A
  structured `error` object in a frame is still an error, with the fixed text: a
  stream event's `error` is always a string, in every client.

### Security

- **Dependency audit sweep (#176).** CI unit-tests workflow moved from Node 20
  (EOL April 2026) to Node 24, matching the org standard. Rust:
  `tokio-tungstenite` 0.28 -> 0.29, full lockfile refresh within semver for both
  the workspace and the Python crate (`h2` 0.4.15 -> 0.4.16 fixes
  RUSTSEC-2026-0258; the one remaining `cargo audit` finding, `rkyv` 0.7.46 via
  `rust_decimal`, is a lockfile-only optional dependency that is never compiled;
  `cargo tree -i rkyv` resolves to nothing). TypeScript: `typescript` 5.9.3 ->
  6.0.3 with the required `tsconfig` migration from the deprecated
  `moduleResolution: node` to `nodenext` (emitted CJS output unchanged),
  in-range refreshes (`ws` 8.21.3, `vitest` 4.1.11), and `npm audit fix`
  clearing the `nanoid` (GHSA-2v37-7h3g-55p8, high) and `postcss`
  (GHSA-fxqj-rqcc-2cmp, moderate) advisories, leaving 0 npm vulnerabilities.
  Kotlin was already current (Dependabot #49-#53 are stale, as are #61/#63 for
  Rust and #97 for vite).
- **Dropped the stale `golang.org/x/net` requirement from `examples/go` (#178),
  closing the last open Dependabot alert on this repo.** Alert #63
  (GHSA-5cv4-jp36-h3mw, medium, `runtime` scope) flagged
  `golang.org/x/net v0.38.0` in `examples/go/go.mod`. The previous sweep read it
  correctly as not genuinely used, but the manifest entry was left in place, so
  the alert stayed open against a requirement nothing imports.
  `go mod why -m golang.org/x/net` reports _"(main module does not need module
  golang.org/x/net)"_, and the Go client module requires only
  `gorilla/websocket`, `vmihailenco/msgpack/v5` and `vmihailenco/tagparser/v2`.
  So the fix is `go mod tidy`, which **removes** the requirement rather than
  upgrading it — strictly better than bumping to 0.55.0, which would have
  carried a newer copy of something nothing imports. Verified afterwards that
  the relative `replace` directive survived, that the Go client module still
  builds, and that every example still compiles individually.

### Changed

- **Generated example transcripts no longer carry pip's self-update notice.**
  `make test-examples` writes the per-language transcripts by running the
  examples through the project venv, and pip's "A new release of pip is
  available" notice depends on the pip installed locally, so it leaked into the
  committed logs and churned them on every regeneration. The Makefile now
  exports `PIP_DISABLE_PIP_VERSION_CHECK=1` for every pip invocation, and the
  notice lines were removed from the checked-in transcripts.

### Fixed

- **The TypeScript and Kotlin SSE readers stop at an error frame.** An `error`
  frame ends a chat stream, and the Rust and Go clients already return on it.
  TypeScript kept reading the body until the server closed it — a proxy holding
  the connection open after an error would have hung the caller, and any frame
  sent after the error was surfaced — and Kotlin kept iterating the frames it
  had already read. TypeScript now cancels the body reader and closes the stream
  as soon as the error frame is emitted; Kotlin returns from the flow. Nothing
  after an error reaches the consumer in any of the four clients.
- **Error responses are no longer assumed to carry a JSON body.** Non-success
  responses were decoded with `response.json()`, which expects an
  `ErrorResponse` envelope. Warp renders some rejections with an empty body, and
  a proxy in front of the server can return HTML or nothing at all — in those
  cases the caller got `EOF while parsing a value at line 1 column 0`, a parse
  error standing in for the real failure and hiding the HTTP status entirely.
  `error_from_response` now falls back to the status and whatever text arrived,
  so `delete_chat_session` and `delete_chat_message` report what actually
  happened. The typed statuses map to the same variants `json_body` and
  `handle_response` produce — 401 → `TokenExpired`, 404 → `NotFound`, 429 →
  `RateLimit` carrying the server's `Retry-After`, 503 → `ServiceUnavailable` —
  so those two calls, which run under `execute_with_retry`, still retry a
  throttled or drained server instead of surfacing a non-retryable `Error::Api`;
  the `Retry-After` parse is one shared helper rather than a third copy.
- **Python crate round-trip tests report only the `FieldType` variant on a
  mismatch, not the value (#186).** The `expected X, got {other:?}` panics in
  `ekodb-client-py/src/lib.rs` Debug-printed the whole unexpected `FieldType`;
  CodeQL traced that back to `FieldType::UUID(..)` and flagged five
  `rust/cleartext-logging` alerts. A test-module `variant_name()` helper now
  names the variant and nothing else, so a failing assertion still says what
  came back. The sixth open alert, `rust/cleartext-transmission` on
  `chat_message_stream` in `ekodb_client/src/http.rs`, is a false positive: the
  flagged URL is `base_url` plus path segments and never carries the API key,
  which CodeQL taints onto the whole `ClientBuilder` and therefore onto
  `base_url`. It is dismissed with that rationale rather than worked around.

## [0.25.0] - 2026-07-14

### Added

- **Degraded-tolerant health contract across all four clients (parity with
  ekodb-client-go v0.25.0, #170).** Each client now exposes a structured health
  snapshot in addition to the existing reachability check:
  - Rust: `Client::health_status() -> HealthStatus`, plus the exported
    `HealthState`, `HealthStatus`, `parse_health_status`, and the `HEALTH_OK` /
    `HEALTH_DEGRADED` / `HEALTH_UNKNOWN` constants.
  - Python: `client.health_status()` returning a `HealthStatus` object
    (`.reachable` / `.status` / `.integrity_ok` / `.detail`, plus `.to_dict()`),
    and a module-level `parse_health_status(body)`.
  - TypeScript: `client.healthStatus()`, plus exported `HealthStatus`,
    `HealthState`, `parseHealthStatus`, and the `HealthOK` / `HealthDegraded` /
    `HealthUnknown` constants.
  - Kotlin: `client.healthStatus()`, plus `HealthStatus`, `HealthState`, and
    `parseHealthStatus`.

  The shape and behavior match the `ekodb-client-go` client exactly. The
  snapshot separates liveness (`reachable`) from readiness (`status`): a
  reachable server that reports `degraded` (HTTP 200) is a successful snapshot,
  not an error, and an unreachable or unparseable probe yields
  `{ reachable: false, status: unknown }`. `status` is a plain string, so a
  non-empty string status reported by the server is preserved verbatim; a
  missing or non-string status on a reachable body fails safe to `degraded`.
  `integrity_ok` is read from the top-level `integrity_ok` field (public
  response) or nested `integrity.healthy` (admin response). The full parsed body
  (`detail`) is accessible but excluded from the serialized summary so surfacing
  the snapshot cannot leak internal metrics or collection names. Covered by
  unit/integration tests in every client.

### Changed

- **Renamed the reachability check `health_check()` -> `health()` in the Rust
  and Python clients for cross-client parity (#170).** The Go, TypeScript, and
  Kotlin clients already named it `health`; Rust and Python used `health_check`.
  All five now expose `health` (reachability, tolerates a `degraded` HTTP 200)
  plus `health_status` for the structured snapshot, and in every client `health`
  is derived from `health_status` so the two can never disagree (matching Go).
  **BREAKING** for Rust/Python callers of `health_check` (renamed with no alias,
  to avoid a per-client naming difference); update calls to `health()`.

### Fixed

- **TypeScript and Kotlin `health()` no longer report a degraded-but-serving
  ekoDB as down (#170).** `health()` gated on the body (`status === "ok"` in TS,
  `status.contains("ok")` in Kotlin), so a `degraded` HTTP-200 response, which
  ekoDB returns on purpose so liveness probes don't restart a recoverable
  instance, made `health()` return `false`. Both now report reachability
  (`healthStatus().reachable`), returning `true` whenever the server responds
  and `false` only when it is unreachable; use `healthStatus()` for the
  ok/degraded distinction. (Rust/Python already gated on HTTP status, so they
  were unaffected.)

## [0.24.0] - 2026-07-07

### Fixed

- **`make test` now fails when the Rust, TypeScript, or Kotlin suite fails.**
  Only the Python step checked its exit status, so a non-zero Rust, TypeScript,
  or Kotlin run still produced a green `make test` (the recipe continued to the
  count summary). Each language now captures and checks its exit status and
  exits non-zero on failure, matching the Python step. The CI test-summary job
  also fails loudly if `tests_list.txt` is missing or malformed instead of
  rendering blank counts. `make test` now also preflights the JVM (`ensure-jvm`)
  so the Kotlin leg gives clear setup guidance instead of a raw Gradle error,
  and the Kotlin count is derived from the JUnit XML Gradle emits (actually
  executed cases, including parameterized) rather than grepping `@Test` source
  annotations, so the inventory's Kotlin count is exact.

- **`make lint` can no longer pass with Python lint silently skipped.**
  `lint-python` previously ran `ruff` only if it happened to be on `PATH` and
  otherwise printed a warning and returned success, so `make lint` could go
  green without linting Python at all. A new `ensure-ruff` target installs the
  pinned `ruff` (single source of truth: `ekodb-client-py/pyproject.toml`
  `[dev]`) into `.venv` on demand, and `lint-python` now depends on it and runs
  `ruff` unconditionally via the venv. The gate provisions its own pinned
  linter, so it never skips and local matches CI — mirroring the Go repos'
  `ensure-golangci-lint` and this Makefile's `ensure-jvm` preflight. CI's Python
  job now runs `make lint-python` instead of a hardcoded `ruff==0.15.7` install,
  so the pin has exactly one source of truth (`pyproject.toml [dev]`) with no
  second copy to drift.

- **`make test` / `make test-python` now run the Python suite against the
  freshly-built wheel in `.venv` instead of a stale global install.** Both
  targets invoked bare `python3 -m pytest`, which resolved `ekodb_client` from
  the user site-packages (an older build) rather than `$(VENV_PY)` where
  `build-python-client` installs the current wheel. On a machine with an
  out-of-date global install this failed collection (e.g.
  `ImportError: cannot import name 'extract_record_id'`) even though the client
  code was correct, and the aggregate `make test` silently reported "Python: 0
  tests" while still printing success. The aggregate now also captures pytest's
  exit status and fails loudly (instead of green-on-error) if the Python suite
  does not pass. Stale per-language test counts in the `make help` output were
  refreshed to current actuals (Rust 442, TypeScript 433, Python 333).

### Changed

- **TypeScript client: `@types/node` dev dependency aligned to Node 24**
  (`^25.3.5` to `^24.13.2`), matching the Node 24 runtime used across the
  monorepo. Dev-only (type definitions); no change to the published package or
  its runtime behavior, and the client keeps no `engines` constraint so it still
  supports the full range of consumer Node versions. The TypeScript example was
  aligned the same way (`^22.0.0` to `^24.13.2`).

### Infrastructure

- **Lint now gates CI for every client language, matching what runs locally.**
  Previously the per-language linters (Rust clippy, TypeScript `tsc --noEmit`,
  Python ruff) existed only as local `make lint-*` targets and never ran in the
  `Unit Tests` workflow, so a clean local lint was not a precondition for a
  green CI run (and vice versa). Each `unit-tests.yml` job now runs its
  language's lint before its tests: Rust runs
  `cargo clippy --all-targets -- -D warnings` (parity with `make lint-rust`;
  warnings are hard errors), TypeScript runs `npm run lint` (`tsc --noEmit`),
  Python runs `ruff check`, and Kotlin runs `./gradlew ktlintCheck`.
  `make lint-rust` also gained `-D warnings` so a warning fails locally exactly
  as it does in CI. ruff is pinned (`==0.15.7` in `pyproject.toml` dev deps and
  the CI job) so both sides run the identical lint set. The 1.95.0 toolchain pin
  in `rust-toolchain.toml` keeps the clippy lint set identical across local and
  CI.
- **Added ktlint to the Kotlin client (it previously had no linter).** The
  `org.jlleitschuh.gradle.ktlint` plugin runs via `make lint-kotlin` and the new
  CI step, with the ktlint engine pinned in `build.gradle.kts` (1.5.0) so local
  and CI evaluate the same rules. The enabled rule set is a deliberately relaxed
  subset configured in `ekodb-client-kt/.editorconfig`: the aggressive
  line-reflow / wrapping / trailing-comma "house-style" rules are disabled (they
  would reformat nearly every file — ~2300 findings — without catching a
  correctness issue), keeping the high-value checks (trailing whitespace, unused
  imports, import ordering, spacing). `no-wildcard-imports` is also disabled
  because the client's ktor / kotlinx.serialization DSL imports are
  idiomatically wildcards and ktlint cannot safely auto-expand them. The
  existing source was auto-formatted to satisfy the enabled rules (whitespace,
  spacing, and three unused-import removals; no behavior change).

- **Test counts are now a generated inventory instead of hardcoded numbers.**
  The per-language and total test counts in `make help` and the CI summary were
  hand-maintained literals that drifted (the Kotlin count was stale at 100 while
  the suite had grown to 407, so the advertised total was wrong). `make test`
  now writes the exact per-framework counts it already computes to a committed
  `tests_list.txt`, and both the Makefile help and the CI `Test Summary` read
  from that file — nothing is hardcoded, so the numbers cannot drift.
  `make test-ls-check` validates the inventory (present, complete, and the total
  equals the sum), and `make test-ls` regenerates it. Modeled on the ekoDB
  server's `tests_list.txt` inventory.

- **README example statistics are now injected via wording-independent markers
  instead of broad regexes.** `scripts/update_examples_badge.sh` rewrote the
  Quick Stats counts by matching surrounding prose (e.g.
  `**N working examples**`), which silently stops matching the moment that
  phrasing is reworded, letting the counts drift. The numbers are now wrapped in
  HTML-comment markers (`<!--ex:total-->…<!--/ex:total-->`, plus `ex:client`,
  `ex:direct`, `ex:languages`, `ex:clients`, `ex:perclient`) that render
  invisibly, and the updater rewrites only the value between each marker pair.
  The three shields.io badges (which cannot hold a marker inside their image
  URL) are still matched by their fixed URL shape, and the Languages and Client
  Libraries badges are now kept current too. The three "45 client-library
  examples per client" literals in the README are now driven by a new
  `Examples Per Client` value that `generate_examples_list.sh` computes across
  the five full-featured clients (emitting a `MIN-MAX` range if they ever
  diverge from parity, so the number stays honest without a literal). The
  generator's own `Languages: 6` / `Full-Featured Clients: 5` summary lines,
  which feed those badges, are now derived from declared language/client lists
  instead of hardcoded literals. Same marker convention as the ekoDB server's
  `update_test_docs.sh`.

- **New `make sync-versions` propagates the source-of-truth version to every
  client and every README install snippet, and now runs as part of `make fmt`.**
  The Rust workspace version in `ekodb_client/Cargo.toml` is the single source
  of truth. The only prior version tool, `make bump-version`, is interactive (so
  it cannot run in `fmt`) and wrote the four language manifests but never the
  README install snippets, so those drifted silently: the Kotlin Maven
  coordinate in three README spots was stuck at `0.21.0` and the Rust crate
  snippet at `0.14` while every manifest was at `0.23.1`.
  `scripts/sync-versions.sh` is non-interactive and idempotent — it reads the
  Rust version and enforces it across the downstream manifests
  (`ekodb-client-py` Cargo.toml + pyproject.toml, `ekodb-client-ts`
  package.json, `ekodb-client-kt` build.gradle.kts) and the README install
  snippets (matched by package coordinate, since a comment marker would render
  literally inside a code fence). Wired into `fmt`, so drift now shows up as a
  diff on the normal lint/fmt/build/test cycle instead of shipping stale. The
  npm and crates.io shields badges are left alone because they fetch the live
  published version already. To change the released version, edit the Rust
  manifest or run the interactive `make bump-version`, then `make fmt`.

## [0.23.1] - 2026-07-05

### Fixed

- **TypeScript client: REST requests now have a 30s default timeout (parity with
  the Rust and Go clients).** The TS REST client issued bare `fetch()` calls
  with no timeout, no `AbortController`, and no config option, so a slow or
  unreachable server could hang the caller indefinitely. Every non-streaming
  request (CRUD + token refresh) is now bounded via `AbortSignal.timeout()`,
  defaulting to 30s and configurable with a new `timeout` field on
  `ClientConfig` (default exported as `DEFAULT_REQUEST_TIMEOUT_MS`).
  Streaming/SSE calls are intentionally left unbounded. A fired timeout surfaces
  as a clear "Request timed out after Nms" error and is not retried. Covered by
  a unit test. Per-call override (all clients) and the request-timeout gap in
  the Kotlin client are tracked as follow-ups (ekodb-client #162-#165,
  ekodb-client-go #53).

## [0.23.0] - 2026-06-27

### Security

- **Bumped `quinn-proto` 0.11.14 → 0.11.15 in the Python client lockfile
  (`ekodb-client-py/Cargo.lock`), resolving RUSTSEC-2026-0185 (high — remote
  memory exhaustion in QUIC connection handling).** Transitive via `reqwest` →
  `quinn`; the shared `ekodb_client` lockfile already carried 0.11.15, so only
  the Python client's lock was behind. Lockfile-only patch bump (no manifest or
  source change); `cargo audit` clean (exit 0) and `cargo check` green
  afterward.
- **Bumped `pyo3` 0.27 → 0.29 in the Python client (`ekodb-client-py`),
  resolving two Dependabot alerts (GHSA-36hh-v3qg-5jq4 high, GHSA-chgr-c6px-7xpp
  medium).** The caret `"0.27"` constraint capped below the 0.29.0 patch, so the
  floor was raised — `pyo3`, `pyo3-async-runtimes`, and `pyo3-build-config`
  moved in lockstep to `"0.29"` (`pyo3-async-runtimes` is version-coupled to
  `pyo3`) and the lockfile updated to 0.29.0. The native extension required two
  minor pyo3-0.29 migration touch-ups in `src/lib.rs` for the now-opt-in
  `FromPyObject` derive on `Clone` `#[pyclass]` types: `SerializationFormat`
  opts in via `from_py_object` (it is accepted as a Python→Rust argument);
  `RateLimitInfo` opts out via `skip_from_py_object` (it is only ever returned
  to Python). All 329 Python client tests pass.
- **examples/rust: bump `tokio-tungstenite` (0.20 → 0.28) and `reqwest` (0.11 →
  0.12) to pull `rustls-webpki` ≥ 0.103.13 (GHSA-82j2-j2ch-gfr8,
  GHSA-xgp8-3hg3-c2mh, GHSA-965h-392x-2mh5).** The examples project's own direct
  deps were dragging in the vulnerable `rustls 0.21` → `rustls-webpki 0.101.7`
  transitively (via both the old `tokio-tungstenite 0.20` and `reqwest 0.11`).
  Aligning both to the versions the `ekodb_client` library already uses
  (`rustls 0.23` → `rustls-webpki 0.103.13`) removes the 0.101.x copy entirely.
  Migrated the raw-WebSocket examples for the tungstenite 0.28 `Message::Text` /
  `Utf8Bytes` API change. Examples-only; no library or wire change.

### Added

- **Batch insert/update/delete now forward `transaction_id` across all clients,
  enabling transactional batch writes.** When a `transaction_id` is supplied to
  a batch operation, the client appends it as the `transaction_id` URL query
  parameter on `/api/batch/{insert,update,delete}/{collection}` — exactly
  mirroring the single-record write path — so the batch is staged into the named
  MVCC transaction (begin → stage → commit) instead of being committed
  immediately. The change is additive and opt-in on every client: existing batch
  call sites that pass no transaction id are unchanged. Rust adds
  `batch_insert_with_options` / `batch_update_with_options` /
  `batch_delete_with_options` consuming the existing `Batch*Options` structs
  (the previously-unwired `transaction_id` field is now live); Python adds an
  optional `transaction_id=None` kwarg to `batch_insert` / `batch_update` /
  `batch_delete`; TypeScript wires `transactionId` through `batchUpdate` /
  `batchDelete` (REST) via the existing `BatchUpdateOptions` /
  `BatchDeleteOptions` (`batchInsert` already supported it); Kotlin adds an
  optional `transactionId` parameter to `batchInsert` / `batchDelete`
  (`batchUpdate` already supported it). Brings the Rust, Python, TypeScript, and
  Kotlin clients to parity with the Go client.

### Fixed

- **Kotlin client now URL-encodes the `transaction_id` query parameter on every
  write path.** `transactionId` was interpolated raw into the request URL
  (`?transaction_id=$it`) in `insert`, `update`, `delete`, `batchInsert`,
  `batchUpdate`, and `batchDelete`, while the same file already encoded the
  `collection` path segment and the other clients encode automatically
  (TypeScript via `URLSearchParams`, ktor's `parameter(...)` DSL on the find
  paths). Server-issued transaction ids are URL-safe UUIDs, so no malformed URL
  could occur in practice today, but the raw interpolation was inconsistent and
  would mishandle any value containing reserved characters. All six sites now
  use `encodeURLQueryComponent()`. Defense-in-depth + cross-client consistency;
  no behavior change for existing UUID transaction ids.

## [0.22.0] - 2026-06-23

### Added

- **Client-tool keepalive for in-flight SSE chats, across all clients
  (ekoDB#530).** Sends a liveness keepalive (not a result) for a pending client
  tool on an active SSE chat stream, so a slow human confirmation or a
  long-running client tool resets the server's per-tool wait deadline
  (`client_tool_timeout_secs`, default 60s) instead of letting the turn time out
  mid-response. Call periodically (well under the timeout) while a confirmation
  prompt is shown or a tool is executing. Added with full parity across the
  language clients (mirrors each one's `submit_chat_tool_result`):
  - Rust: `Client::submit_chat_tool_keepalive(chat_id, call_id)`
  - Python: `Client.submit_chat_tool_keepalive(chat_id, call_id)`
  - TypeScript: `submitChatToolKeepalive(chatId, callId)`
  - Kotlin: `submitChatToolKeepalive(chatId, callId)`
  - (Go client is versioned separately — see ekodb-client-go
    `SubmitChatToolKeepalive`.)
- **Metadata pre-filter for text, vector, and hybrid search (#475).** Search now
  carries an optional `filters` field holding a canonical `QueryExpression` (the
  same AST as `find`); only records matching the filter are considered as
  candidates before ranking. Exposed as `.filters(...)` on the search query
  builder in the Rust, TypeScript, and Go clients, a `filters=` keyword argument
  on the Python client's `search`, and forwarded transparently by the Kotlin
  client's JSON-object `search`. Applies uniformly to text, vector, and hybrid
  search (including the indexed HNSW path). Each client's `examples/` search
  example now demonstrates a filtered search.

## [0.21.0] - 2026-06-09

### Fixed — examples test harness

- **Python example requirements no longer pin an impossible version.**
  `examples/python/requirements.txt` and `requirements-dev.txt` pinned
  `python-dotenv>=2.8.0`, but `python-dotenv`'s latest release is `1.2.2` (there
  is no 2.x — the `2.x` line is the unrelated Node `dotenv` package), so
  `pip install -r requirements.txt` failed to resolve. Corrected to
  `python-dotenv>=1.0.0` (installs the real latest, `1.2.2`) and aligned
  `websockets>=14.0` to match the client's requirement and the sibling
  `examples/requirements.txt`.

- **Dependency refresh.** Kotlin client + its examples: ktor `3.4.1 → 3.5.0`,
  kotlinx-coroutines `1.10.2 → 1.11.0`, kotlinx-serialization (json + cbor)
  `1.10.0 → 1.11.0` (Kotlin compiler is 2.3.0, comfortably compatible; full
  Kotlin test suite green). TypeScript examples: `@types/node` and `tsx` updated
  within their existing caret ranges (tsc clean).

- **Python direct examples no longer fail with `ModuleNotFoundError`.** The
  example test runner (`examples/python/test_runner.py`) launched each example
  with the hardcoded system `python3` instead of the interpreter running the
  runner. Since `make test-examples` runs it via the project `.venv` (which has
  `requests` / `aiohttp` / `python-dotenv` from `examples/requirements.txt`),
  the system interpreter lacked those deps and all 10 Python direct examples
  failed even though the venv was set up correctly. It now uses
  `sys.executable`. (`examples/test-examples.md` still shows the old failures
  until `make test-examples` is re-run against a server.)

### Added

- **Client parity fills (Python).** Closed the gaps where Python lagged the
  other clients:
  - The WebSocket client now exposes `close()` for deterministic teardown
    (matching every other WS client).
  - A module-level `extract_record_id(record, extra_candidates=None)` resolves a
    record's id trying custom aliases first, then `id`, then `_id` (handling
    typed-wrapper id fields) — backed by the canonical
    `ekodb_client::extract_record_id`, so Python callers never hardcode
    `id`/`_id`.
  - The **schema cache** is now reachable from Python: `Client.new(...)` accepts
    `schema_cache` / `schema_cache_ttl_secs` / `schema_cache_max`, and a
    WebSocket client created from a cache-enabled client automatically shares
    that cache (so WS CRUD is alias-aware and `SchemaChanged` events invalidate
    it). (#152)
  - Fixed a malformed `__all__` (`([...],)` — a tuple wrapping the list) that
    broke `from ekodb_client import *`; it is now a flat list of names.

- **Schema cache is now first-class in the Kotlin client.**
  `EkoDBClient.Builder` gained `schemaCache(enabled)` / `schemaCacheTtlMs(ms)` /
  `schemaCacheMax(max)`, and `EkoDBClient.websocket(url)` auto-wires the
  client's cache into the WebSocket client (so WS CRUD is alias-aware and
  `SchemaChanged` events invalidate it) — matching the enable-then-auto-wire
  ergonomics of the Rust, Python, and Go clients (previously a Kotlin user had
  to assign `ws.schemaCache` by hand).

- **WebSocket msgpack negotiation across all clients (transparent binary
  transport).** On every WS (re)connect each client now performs an additive
  `Hello`/`Welcome` handshake: it offers msgpack and, if the server welcomes it,
  transparently switches that connection to binary msgpack frames for both
  requests and responses; otherwise it stays on JSON text. The negotiation is
  internal — no public API changes — so downstream consumers of the Rust client
  are unaffected. Fully back-compatible: a server that does not welcome msgpack
  (or an older server that never answers) leaves the connection on JSON.
  Incoming binary frames decode value-identically to JSON (binary fields stay
  number arrays, not base64), so decoded data is the same regardless of
  negotiated transport. Implemented in the Rust client (and thus the Python
  binding), TypeScript, and Kotlin; the Kotlin client gains a `msgpack-core`
  dependency since CBOR is not wire-compatible with the server's msgpack. (The
  Go client carries the same change in its own repository.)

- **Buffered-transaction support across all clients (read-your-writes +
  savepoints).** ekoDB transactions are now enforced and buffered server-side:
  statements carrying a `transaction_id` are staged and applied atomically at
  statements carrying a `transaction_id` are staged and applied atomically at
  commit (invisible to others until then). The clients now expose the full
  lifecycle and, critically, let **reads** join a transaction so they see the
  transaction's own staged writes (read-your-writes):
  - Reads accept a transaction id: Rust `find_by_id_in_transaction` /
    `find_in_transaction`; TypeScript `findById(c, id, { transactionId })` and
    `find(c, q, { transactionId })`; Python `find_by_id(…, transaction_id=…)` /
    `find(…, transaction_id=…)`; Kotlin `findById(c, id, transactionId=…)` /
    `find(c, q, transactionId=…)`.
  - Savepoints on every client: `create_savepoint` / `rollback_to_savepoint` /
    `release_savepoint` (camelCase per language).
  - Transactional **delete** now works in Rust/Python (added
    `delete_with_options`); the Python `delete(transaction_id=…)` previously
    accepted the argument but silently discarded it — fixed.
  - `commit` may surface a retryable conflict (HTTP 409) when a record the
    transaction read or wrote was changed by another committed transaction;
    documented on each client's begin/commit.

- **`kv_clear` on all clients (#148).** Clears the entire KV store via
  `DELETE /api/kv/clear`. Added to Rust (`kv_clear`), Python (`kv_clear`),
  TypeScript (`kvClear`), and Kotlin (`kvClear`); pairs with the Go client's
  `KVClear`.
- **`find_by_id_with_projection` on Rust and Python (#145).** Field-projection
  find-by-id (`select_fields` / `exclude_fields`) was already in TS/Kotlin/Go;
  added the Rust (`find_by_id_with_projection`) and Python
  (`find_by_id_with_projection`) equivalents for parity.
- **Python WebSocket `ws_batch_update` (#146).** The Python `WebSocketClient`
  could not batch-update over WS. (No `ws_find_all` was added: WS find-all is
  already provided by the existing `find_all` method, so a second name would
  duplicate it.)
- **WebSocket `cancelChat` on TypeScript, Kotlin, Python (#144).** Aborting an
  in-flight streaming chat over WSS was only possible from Rust and Go; the
  three remaining clients now send the same `CancelChat` frame.
- **`list_user_collections` on Python, TypeScript, Kotlin (#147).** Lists
  collections excluding internal chat/system collections
  (`GET /api/collections?exclude_internal=true`); previously Rust-only.
- **WebSocket `unsubscribe` now on all clients (#149).** Previously only the
  TypeScript (and Go) client sent a server-side `Unsubscribe` frame; the Rust,
  Python, and Kotlin WebSocket clients now expose `unsubscribe` and send the
  same best-effort `Unsubscribe` frame (with a unique messageId so the ack is
  dropped, not misrouted), so a client can tell the server to stop streaming a
  collection's mutations instead of relying on connection teardown. Full
  WebSocket unsubscribe parity across Rust / Python / TypeScript / Kotlin / Go.
  Frame-shape tests added per client.

### Fixed

- **All clients now percent-encode URL path segments (#153).** Request paths
  that interpolated a caller-supplied segment (collection, id, KV key, function
  label, chat model name, agent name, …) did NOT encode reserved characters — so
  a KV key like `session/abc` or a model name like `anthropic/claude-3` (both
  perfectly normal) produced a malformed URL the server 404'd. This was a
  **cross-client correctness + parity bug**: each client only encoded _some_
  paths (Rust none, TypeScript only KV, Kotlin only a few), none complete. Now
  every caller path segment is encoded in all of them — **Rust** routes all 59
  sites through the `api_path_url` helper; **TypeScript** wraps every path
  segment in `encodeURIComponent`; **Kotlin** uses ktor's `encodeURLPathPart()`;
  the **Python** binding inherits the Rust fix. (The standalone **Go** client is
  fixed in its own repo.) Behavior is unchanged for segments without reserved
  characters. Each client adds reserved-char encoding tests (`/`→`%2F`,
  space→`%20`, `#`, `?`).

- **Python `ekodb_client.__version__` is no longer stale.** It was hardcoded to
  `"0.1.0"` while the package was `0.21.0` (nothing synced it). It now derives
  from the installed distribution metadata (set by maturin from
  pyproject/Cargo), so it always matches the real package version. Covered by
  `tests/test_version.py`.

- **Kotlin `executeWithRetry` no longer wastes work — or hides the real status —
  on the final attempt.** A 401 (token refresh) or 429 (Retry-After sleep) on
  the last attempt would `return@repeat`, fall out of the loop without retrying,
  and then throw a generic "Request failed after N attempts" with no underlying
  cause — wasting a token refresh / sleeping the caller for nothing. The 401/429
  branches now guard on `attempt < maxRetries - 1` (matching the 5xx branch), so
  the final attempt falls through to the `4xx` handler and surfaces the real
  status + body. Covered by `401`/`429`-on-final-attempt tests plus a non-final
  401 refresh-and-retry test.

- **WebSocket `unsubscribe` tells the server to stop streaming (#149).** It sent
  only a local teardown, so the server kept streaming mutations for the
  collection until the connection dropped; it now also sends the best-effort
  `Unsubscribe` frame (see Added above for the cross-client parity work).
- **Kotlin: retry delays are now bounded (#142).** A server `Retry-After` is
  clamped to `MAX_RETRY_AFTER_SECONDS = 60` and 5xx/exception backoff to
  `MAX_BACKOFF_MS = 30_000`. The generic exception-retry path previously used an
  uncapped exponential delay; it now shares the same `clampBackoffMs` helper, so
  every retry path is bounded.
- **Rust `find_by_id_with_projection` now URL-encodes projection fields.** The
  `select_fields` / `exclude_fields` query was built by raw string
  concatenation, so a field name containing a reserved character (`,`, `&`, `=`,
  spaces, …) produced an ambiguous URL and the server received the wrong
  projection. It now builds the query with `Url::query_pairs_mut()` for proper
  percent-encoding, matching the `URLSearchParams` encoding the TypeScript
  client uses (the Python binding inherits the fix). Covered by
  `test_find_by_id_with_projection_encodes_reserved_chars`.

### Security

- **Transaction API path segments are now percent-encoded.** `transaction_id`
  and the user-supplied savepoint `name` were interpolated raw into request
  paths, so a name containing a reserved character (`/`, space, `?`, `#`, …)
  produced a malformed or wrong path (a `/` could escape its segment). Rust now
  builds these paths via `Url::path_segments_mut()` and Kotlin via
  `encodeURLPathPart()` (the Go client uses `url.PathEscape`), encoding space as
  `%20` and `/` as `%2F`, across create / rollback-to / release savepoint and
  the commit / rollback / status endpoints. The Python binding inherits the Rust
  fix. Tests added per client.
- **Rust `delete_with_options` now percent-encodes its query.** It built the
  `transaction_id` / `bypass_ripple` query by raw string concatenation; it now
  uses `Url::query_pairs_mut()`, matching the find methods.
- **WebSocket `cancelChat` now carries a `messageId` (TypeScript, Kotlin).** The
  `CancelChat` frame had no correlation id, so a server ack could be misrouted
  to an unrelated pending request by the dispatcher's single-pending fallback.
  It now includes a unique messageId (same pattern as `unsubscribe`), so the ack
  is safely correlatable and ignorable. Tests added.

### Documentation

- **Refreshed `PARITY_MATRIX.md` (#143)** — replaced the blanket "full parity"
  claim with the actual state and recorded the v0.21.0 parity additions,
  including WebSocket `unsubscribe` now present on all five clients (the one
  previously known remaining difference, now resolved).

## [0.20.0] - 2026-06-04

### Added

- **Kotlin: query builder gains `startsWith` / `endsWith`** (#129). The Kotlin
  `QueryBuilder` only had `contains`, even though the README already showed an
  `.endsWith(...)` example and the server exposes `StartsWith`/`EndsWith` filter
  operators. The two methods are now implemented (matching the Rust, TypeScript,
  Python, and Go builders), so the regex-removal guidance ("use
  contains/startsWith/endsWith") is actually actionable in Kotlin. README API
  reference updated; tests added.
- **Kotlin: query builder gains logical operators, `page`, and `rawFilter`.**
  The Kotlin `QueryBuilder` was missing the `and` / `or` / `not` logical
  combinators, the `page(page, pageSize)` pagination helper, and the `rawFilter`
  escape hatch that the Rust, TypeScript, Python, and Go builders all expose —
  so a Kotlin caller could not express an OR query (or any nested logical group)
  through the builder at all and could only AND conditions implicitly. Added all
  of them, plus a `QueryBuilder.condition(field, operator, value)` companion
  factory (mirroring Python's `condition`) for constructing the standalone
  operands that `and` / `or` / `not` take. README API reference updated; tests
  added.

### Removed

- **Removed the query-builder `regex()` filter** from all clients — the server
  has no regex filter operator, so it 400'd (or, in Rust, silently fell back to
  substring `Contains`). Removed until server-side regex filtering is available
  (tracked internally). Breaking: callers using `regex()` should switch to
  `contains` / `startsWith` / `endsWith`. Also removed the unreachable
  `QueryOperator.Regex` variant from the Kotlin `types/Query.kt` sealed class so
  no client type advertises a server operator that does not exist.

### Fixed

- **Python WebSocket examples updated for `websockets` >= 14.** The raw
  `websockets` example scripts (`examples/python/client_websocket_subscribe.py`
  and `simple_websocket.py`) passed `extra_headers=` to `websockets.connect`,
  which was removed in `websockets` 14 (renamed to `additional_headers`), so
  they raised `TypeError: ... unexpected keyword argument 'extra_headers'` on
  the installed `websockets` 16. Switched to `additional_headers` and bumped the
  examples' `requirements.txt` floor to `websockets>=14.0` so the pin matches
  the code. (Examples only — the Python client library is a Rust/pyo3 binding
  and does not use the `websockets` package.)
- **TypeScript: base URLs with a trailing slash no longer break requests.** The
  client appended paths by plain string concatenation (`${baseURL}${path}` for
  REST, `wsURL + "/api/ws"` for WebSocket), so a base URL passed with a trailing
  slash (e.g. `wss://host/`) produced a double-slash path (`//api/ws`). The
  server matches WS on the exact `api / ws` route, so the empty leading segment
  caused the connection to fail (and some proxies reject `//api/...` for REST
  too). Both the `EkoDBClient` and `WebSocketClient` constructors now strip
  trailing slashes from the supplied URL via a shared linear-scan helper (rather
  than a `/\/+$/` regex, which CodeQL flags as polynomial-time backtracking on
  caller-supplied input). Tests assert the request path is `/api/ws` (and the
  REST auth URL has no `//api`) for trailing-slash inputs.
- **TypeScript: WebSocket subscriptions now auto-reconnect and requests no
  longer hang forever** (#127). The WS client previously snapshotted the auth
  token once at construction, never reconnected after a transient socket drop,
  and registered request/response promises with no timeout — a response that
  never arrived left the promise pending indefinitely. Now: (1) the token is
  re-evaluated on every (re)connect via the client's existing
  `getToken()`/`refreshToken()` path, so a reconnect after a token rotation uses
  the current token instead of a stale one; (2) an unexpected close/error
  (anything other than an explicit `close()`/`unsubscribe()`) triggers an
  automatic reconnect with capped exponential backoff plus jitter (200ms → ~5s)
  that re-sends the `Subscribe` frames so the same `EventStream` keeps
  delivering mutations; and (3) every request/response call has a configurable
  per-request timeout (default 30s) that rejects with a clear error, and all
  in-flight requests are rejected on disconnect so callers fail fast rather than
  hang. Reconnect/timeout tunables are configurable via the new
  `WebSocketClientOptions` argument to `client.websocket(url, options)`.

- **Rust: all network ops now route through token auto-refresh** (#131). A 401
  refreshes the token and retries the operation once instead of surfacing
  `TokenExpired` to the caller — previously only 18 of the high-level `Client`
  methods did this and the rest leaked the error. In the same fix,
  `should_retry(false)` is now honored by every op: the low-level `HttpClient`
  request methods called the retry policy directly, ignoring the gate, so
  retries always ran; they now go through `execute_with_retry`, which disables
  retries when `should_retry` is false.

- **Python: complex `FieldType` values now read and write as native Python
  types** (#122). On read, the binding Debug-stringified every variant beyond
  String/Integer/Float/Boolean/Array/Object, returning garbage like
  `"Binary([255, 216, ...])"`. It now returns faithful native types:
  `Binary`/`Bytes` → `bytes`, `DateTime` → timezone-aware `datetime.datetime`
  (UTC), `UUID` → `uuid.UUID`, `Decimal`/`Number(Decimal)` → `decimal.Decimal`
  (precision-preserving), `Duration` → `datetime.timedelta`,
  `Number(Integer/Float)` → `int`/`float`, `Set` → `set` (falling back to a
  `list` when an item is unhashable), and `Vector` → `list`. On write,
  `py_to_field_type` now accepts `bytes`/`bytearray` → `Binary`,
  `datetime.datetime` → `DateTime`, `uuid.UUID` → `UUID`, `decimal.Decimal` →
  `Decimal`, and `set`/`frozenset` → `Set`, in addition to the existing
  scalar/list/dict handling. Covered by Rust round-trip tests over a live
  interpreter.
- **Python: rate-limited (HTTP 429) operations now raise `RateLimitError`**
  (#123). The custom `RateLimitError` exception was exported but never thrown —
  every network op wrapped errors in a generic `RuntimeError`, so callers could
  not distinguish a 429 or read the retry-after. A new `map_client_err` helper
  maps `Error::RateLimit { retry_after_secs }` to `RateLimitError(retry_after)`
  (the retry-after is the first exception arg) and all other errors to
  `RuntimeError`, and it is wired into every network call site
  (insert/find/update/delete/batch/paginate/exists/upsert/search/chat/WS/etc.).
  Covered by unit tests asserting the exception type and retry-after.
- **TypeScript: `chatMessageStream` streams incrementally** (#125). It buffered
  the entire response via `await response.text()` before emitting, so `chunk`
  events only fired once the whole reply had arrived. It now reads
  `response.body` and emits each SSE event as it arrives (reassembling lines
  split across chunk boundaries), with a `text()` fallback for environments
  without a readable body stream. Regression test added.
- **TypeScript: retries use exponential backoff with jitter** (#126). The 503
  and network-error retries used fixed 10s / 3s delays; they now use a capped
  exponential schedule (0.2s → 5s) with full jitter, and the 429 `Retry-After`
  is capped at 60s. Covered by a backoff-bounds test.
- **`getValue` no longer corrupts user objects** (#134). Across the Rust,
  TypeScript, Python, and Kotlin clients, `getValue` unwrapped any object that
  had a `value` key; a legitimate object like `{ value: 1, currency: "USD" }`
  lost its sibling fields on read. In the Kotlin client this affected the raw
  `Map` path in `getValue` (the `FieldType.ObjectValue` path already guarded on
  both keys). The TypeScript `extractRecordId` helper had the same unguarded
  unwrap in a separate code path (it pulled `.value` off any object when
  resolving a record's id/alias) and is now held to the same `type`+`value`
  rule, matching how the Rust and Kotlin id extractors already delegate to the
  guarded `get_value`/`getValue`. All now only unwrap a genuine typed wrapper
  (both `type` and `value` present) and pass every other object through
  untouched. Regression tests added per language. (The Go client had the same
  `getValue` bug, fixed separately; Python and Go have no separate id-extractor
  helper.)
- **Rust: WebSocket request IDs are now collision-free** (#132).
  `gen_message_id` used a nanosecond wall-clock value, so two requests in the
  same tick could collide and hang/mis-route a caller. It now uses a
  process-wide monotonic atomic counter.
- **Rust: retry backoff is capped and overflow-safe** (#133). The exponential
  backoff could overflow (`2^attempt`) and an unbounded server `Retry-After` was
  honored verbatim. Backoff now uses a bounded exponent + saturating math
  clamped to 30s, and `Retry-After` is capped at 60s (`TestRetryPolicy` backoff
  test). Also replaced a network-path `.unwrap()` in `health_check` with error
  propagation and removed an `_`-prefixed binding.
- **TypeScript: `chatMessageStream` now awaits `getToken()`** (#124). The token
  was read without `await`, so the SSE chat request sent
  `Authorization: Bearer [object Promise]` and every streamed chat 401'd (the
  `if (!token)` refresh branch was also dead, since a Promise is always truthy).
  Added a regression test asserting the request carries the resolved Bearer
  token.
- **Kotlin: 401 retry now uses the refreshed token** (#128). Request methods
  captured the token once before `executeWithRetry`, so a 401 that triggered
  `refreshToken()` still retried with the stale token and never recovered.
  `executeWithRetry` now fetches the token fresh on every attempt and passes it
  into the request block, so the retried attempt carries the refreshed token.
  The same path also no longer swallows `CancellationException` (it is rethrown
  so structured coroutine cancellation keeps working), and the `Logging` plugin
  redacts the `Authorization` header as defense-in-depth (INFO level already
  omits headers and bodies). Regression tests added (401→refresh→retry asserts
  the new bearer token; cancellation rethrow asserts no retry).
- **Kotlin: `getRecordId` resolves `primary_key_alias` / `_id`** (#130). It
  hardcoded `record["id"]`, so collections with a custom primary-key alias
  returned `null`. A new overload accepts alias candidates and tries them in
  order, then `id`, then `_id`; the no-argument form now also falls back to
  `_id`. Unit tests added for alias, `_id`, wrapped-value, and plain-`id`
  resolution.

### Changed

- **Python client now requires Python >= 3.9** (was `>= 3.8`). Python 3.8
  reached end-of-life in October 2024, and the modern `websockets` library used
  by the examples dropped 3.8 in v14. Bumped `requires-python` and removed the
  `Python :: 3.8` classifier in `ekodb-client-py/pyproject.toml` so the
  published support matrix is accurate. The pyo3 binding itself is unaffected;
  this is a metadata/support-policy change.
- **Repository metadata, license, and hygiene** (#135): pointed the
  `ekodb_client` crate `repository` field at the public `ekoDB/ekodb-client`;
  corrected the declared license to `MIT` in the Rust and Python manifests (only
  a MIT `LICENSE` file ships, matching the TypeScript and Kotlin clients);
  removed two committed compiled Go example binaries and added ignore rules for
  them; removed internal server-path references from test comments; refreshed
  `PARITY_MATRIX.md` to the current 0.19.0 line (parity re-verification for
  0.19.0 noted as in progress).

## [0.19.0] - 2026-06-02

### Fixed — Function examples now save-or-update on `409 Conflict`

The ekoDB server now makes `POST /api/functions` create-only, returning **409
Conflict** when a `label` already exists (use `PUT /api/functions/:label` to
update). Examples that save a fixed-label stored function therefore failed on a
re-run against a server that already held the label
(`A function with label 'get_active_users' already exists ...`). Every affected
example across all six languages now does **save-or-update**: it `POST`s the
function, and on a 409 it `PUT`s the same definition by label and continues,
exercising both the create and update paths. Where the example later needs the
function id (for by-id management or cleanup), it resolves the id by label via
`GET /api/functions/:label` on the 409 path, so the existing end-of-example
cleanup is unchanged. This was applied to **every** function-saving example (95
files across `examples/{rust,python,typescript,javascript,go,kotlin}` — the
`client_functions*`, `http_functions`, `client_user_functions`,
`client_function_composition`,
`client_functions_{advanced,ai,complete,crud,kv_wrapped,search}`,
`client_{concurrency,crypto}_stages`, `client_jwt_auth_flow`,
`client_path_routed_function`, `client_edge_cache`, `client_swr_native`,
`client_swr_pattern`, and `swr_pattern` variants). Each per-language build /
typecheck passes (`cargo build --examples`, `tsc --noEmit`, `go build`,
`node --check`, `py_compile`, `gradlew compileKotlin`). No client-library code
changed; each example carries a small local `save_or_update` helper. A few
TypeScript examples that previously swallowed save errors with
`.catch(() => {})` now surface non-409 failures properly.

### Security — Bump `ws` to `^8.20.1` (TypeScript client + example projects)

Bumped the `ws` floor to `^8.20.1` (resolves to `ws` 8.21.0) in the TypeScript
client and both bundled example projects (`examples/typescript` was `^8.18.0`,
`examples/javascript` was `^8.5.0`), patching GHSA-58qx-3vcg-4xpx — a moderate
uninitialized-memory-disclosure issue affecting `ws` 8.0.0–8.20.0. `npm audit`
reports zero vulnerabilities across all three; the client build and full vitest
suite (381 tests) pass.

### Added — On-demand chat compaction: `compact_chat` (ekodb #43)

All clients gained a method to compact a chat session's history on demand via
the new server endpoint `POST /api/chat/{id}/compact`: it folds the older
messages into a summary message and marks the originals forgotten, reclaiming
context-window budget. Returns
`{folded, kept_recent, summary_chars, summary_message_id, already_compact}`.

- **Rust** (`ekodb_client`):
  `client.compact_chat(chat_id, keep_recent: Option<usize>)` →
  `CompactChatResponse` (new `CompactChatRequest` / `CompactChatResponse` types,
  exported from the crate root).
- **TypeScript**: `client.compactChat(chatId, keepRecent?)` →
  `CompactChatResponse`.
- **Python** (PyO3 binding): `client.compact_chat(chat_id, keep_recent=None)` →
  dict.
- **Kotlin**: `client.compactChat(chatId, keepRecent?)` → `CompactChatResponse`.

`keep_recent` defaults server-side to the session's `max_context_messages` (or
50); `0` compacts the entire history. Each client mirrors its existing
chat-method conventions (auth, retry, serialization) and ships with unit tests
for the new method.

### Fixed — Rust SWR `flexible_cache` example pointed at a non-resolving host (ekodb-client)

The Rust `client_swr_native` example's `flexible_cache` (dynamic-TTL) function
set its server-side SWR fetch URL to `https://api.ekodb.net/api/health`, a host
that does not resolve. The server's fetch failed with
`400 HTTP request failed: error sending request`, and because the example uses
`?` on the call it **aborted the entire Rust example run**
(`make test-examples-rust-client` exited non-zero), which is why a single bad
line cascaded into "a lot of fails". Every other language's `flexible_cache`
(Go, Python, TypeScript, JavaScript, Kotlin) already used
`https://jsonplaceholder.typicode.com/posts/{{resource_id}}`; the Rust example
(`examples/rust/examples/client_swr_native.rs:227`) now matches, restoring
cross-language parity and unblocking the suite. (Net change versus 0.18.2: the
URL went from `https://app.ekodb.io/api/health` → the broken `api.ekodb.net`
host → the reachable jsonplaceholder endpoint used everywhere else.)

Note: saved functions are keyed by `label` and resolved by first match, so the
stale Rust definition could win label resolution for later same-server runs,
surfacing the same `api.ekodb.net` error in the Python/TypeScript example logs.
Aligning the URL removes that cross-run poisoning.

### Fixed — Doc/test base URLs aligned to `.ekodb.net`

Two remaining `.ekodb.io` examples that referenced deployed-database URLs
(rather than external/marketing surfaces) were updated to `.ekodb.net`, matching
the convention used everywhere else in the client docs and the deployment
dashboard.

- `ekodb-client-kt/src/test/kotlin/io/ekodb/client/KVBatchOperationsTest.kt:17`
  and `EkoDBClientTest.kt:23` — test fixture `testBaseUrl` is now
  `https://test.ekodb.net`.

## [0.18.2] - 2026-05-26

### Security — Dependabot sweep (ekodb-client#118)

Lockfile bumps across all three workspaces (`Cargo.lock`,
`ekodb-client-py/Cargo.lock`, `examples/rust/Cargo.lock`) to clear 14 open
Dependabot alerts (7 HIGH severity). No source changes; transport / TLS stacks
pull patched versions transitively.

- **openssl 0.10.73 / 0.10.78 → 0.10.80** (with `openssl-sys` 0.9.114 / 0.9.109
  → 0.9.116). Resolves GHSA-xv59-967r-8726 (heap buffer overflow in AES
  key-wrap-with-padding, MEDIUM), GHSA-xp3w-r5p5-63rr (undefined behavior in
  `X509Ref::ocsp_responders` for non-UTF-8 OCSP URLs, HIGH), GHSA-pqf5-4pqq-29f5
  (`Deriver::derive` / `PkeyCtxRef::derive` buffer overflow on OpenSSL 1.1.1,
  HIGH), GHSA-xmgf-hq76-4vx2 (out-of-bounds read in PEM password callback, LOW),
  GHSA-8c75-8mhr-p7r9 (incorrect bounds assertion in AES key wrap, HIGH),
  GHSA-hppc-g8h3-xhp3 (PSK/cookie trampoline length leaks adjacent memory to
  peer, HIGH), GHSA-ghm9-cr32-g9qj (`MdCtxRef::digest_final` writes past caller
  buffer, HIGH).
- **rustls-webpki 0.103.10 → 0.103.13** in `examples/rust/Cargo.lock`. Resolves
  GHSA-82j2-j2ch-gfr8 (denial of service via panic on malformed CRL
  `BIT STRING`, HIGH).
- **rand 0.8.5 → 0.8.6** and **rand 0.9.2 → 0.9.4** in
  `examples/rust/Cargo.lock`. Resolves GHSA-cq8v-f236-94qc (unsound behavior
  with a custom logger using `rand::rng()`, LOW) on both major lines.

All bumps are transitive — pulled via `cargo update -p <pkg>` with no manifest
edits. `cargo check`, `cargo clippy -p ekodb_client -- -D warnings`, and
`make test-rust` (222 + 3 + 8 + 145 unit/integration + 28 doctests, all passing)
verified clean.

### Tests — un-ignored stale `#[ignore]` on `test_client_builder`

`tests/integration_test.rs::test_client_builder` was tagged
`#[ignore] // Ignore by default since it requires a running server` but the test
only exercises `Client::builder().base_url(...).api_key(...).build()` —
pure-local builder validation, no network I/O, no actual connection. The header
comment that justified the ignore covered a different test
(`test_insert_and_find`) that genuinely does need a running ekoDB server. The
stale ignore is removed so a regression in builder validation fails CI
immediately. The `test_insert_and_find` ignore stays — converting it requires
mocking the entire ekoDB wire protocol (auth, ID encryption, schema), which is
real scope.

## [0.18.1] - 2026-04-29

### Added

- **No-op semantics**: cancelling a `chat_id` with no in-flight stream is safe
  and does not error.
- **`WebSocketClient::cancel_chat()` auto-reconnects via `ensure_connected()`**
  so callers don't have to keep the original streaming WS handle alive just to
  send a cancel — matches the connection contract every other public WS-RPC
  method on `WebSocketClient` already follows.
- **Wire-format tests for `WebSocketRequest::CancelChat`** —
  `cancel_chat_request_serializes_with_expected_shape` pins the
  `type: "CancelChat"` tag and `payload.chat_id` field name (both load-bearing
  on the server), and `cancel_chat_payload_deserializes_from_wire` exercises the
  inverse path. Catches accidental rename / shape drift across version
  boundaries.

### Dependencies

- Lockfile + version-string sweep across `Cargo.lock`,
  `ekodb-client-py/Cargo.lock`, `ekodb-client-ts/package-lock.json`,
  `ekodb-client-kt/build.gradle.kts`, and the `examples/` lockfiles to pin to
  0.18.1.

## [0.18.0] - 2026-04-29

### Added — Server-side chat cancel

- **`WebSocketClient::cancel_chat(chat_id)`** new method that sends
  `WebSocketRequest::CancelChat { CancelChatPayload }` over the WS. The server
  fires the matching `CancellationToken` and the in-flight LLM call inside
  `chat_message_streaming` aborts via `tokio::select!` — the assistant message
  is NOT persisted. Pre-fix, dropping the receiver only halted client-side chunk
  delivery; the LLM kept generating server-side and the "cancelled" turn still
  landed in `/history`.
- New `CancelChatPayload { chat_id: String }` and `WebSocketRequest::CancelChat`
  variant. Server matches a process-wide token registry keyed by `chat_id`, so
  the cancel works regardless of which WS connection sends it (claw's typical
  pattern uses a fresh `connect_ws()` for cancel).

## [0.17.0] - 2026-04-12

### Added (2026-04-26 — crypto + concurrency stage variants)

- **11 new crypto stage variants** across Rust, TypeScript, Python, and Kotlin
  clients: `HmacSign`, `HmacVerify`, `AesEncrypt`, `AesDecrypt`, `UuidGenerate`,
  `TotpGenerate`, `TotpVerify`, `Base64Encode`, `Base64Decode`, `HexEncode`,
  `HexDecode`, `Slugify`. Each gained a builder helper:
  - **Rust**: `Function::HmacSign { ... }` etc. enum variants.
  - **TypeScript**: `Stage.hmacSign(...)`, `Stage.aesEncrypt(...)`,
    `Stage.uuidGenerate(...)`, `Stage.totpGenerate(...)`,
    `Stage.base64Encode(...)`, `Stage.hexEncode(...)`, `Stage.slugify(...)`,
    plus the matching verify/decode/decrypt builders.
  - **Python**: `Stage.hmac_sign(...)`, `Stage.aes_encrypt(...)`,
    `Stage.uuid_generate(...)`, `Stage.totp_generate(...)`,
    `Stage.base64_encode(...)`, `Stage.hex_encode(...)`, `Stage.slugify(...)`,
    etc.
  - **Kotlin**: `FunctionStageConfig.HmacSign` etc. sealed subclasses with
    `@SerialName`-tagged kotlinx.serialization encoding.
- **4 new concurrency stage variants** for idempotency, rate limiting, and
  distributed locks: `IdempotencyClaim`, `RateLimit`, `LockAcquire`,
  `LockRelease`. Builders mirror the crypto naming pattern across all four
  clients.
- **Tests** — 4 new test functions per client (~30 assertions total per client)
  cover happy-path serialization, optional-field omission, and JSON round-trip
  equivalence.

**Requires ekoDB >= 0.42.0** for any of these stages to execute on the server.
Older servers will reject the function definition with "unknown variant" at
insertion time.

### Added (2026-04-26 — JWT + EmailSend + path-routed function fields)

- **`Function::JwtSign` / `Function::JwtVerify` variants** — bindings for
  ekoDB's HMAC JWT stages (HS256 / HS384 / HS512). `JwtSign` takes a claims
  object, secret, optional `expires_in_secs` (auto-stamps `iat` + `exp`), and
  writes the token to `output_field`. `JwtVerify` writes either decoded claims
  or `null` to `output_field` so callers can branch with `If { FieldEquals }`.
- **`Function::EmailSend` variant** — binding for the SendGrid v3 `mail/send`
  integration stage. Carries `to`, `subject`, `body`, `from`, optional
  `reply_to`, `api_key` (use `{{env.SENDGRID_API_KEY}}`), optional `provider`
  (defaults to `"sendgrid"`), `html` flag, and `output_field`.
- **`http_method` + `http_path` on `UserFunction`** plus a
  `with_http_route(method, path)` builder. Lets a stored function answer to a
  REST-style URL (`GET /api/route/users/:id`) via the ekoDB server's path-routed
  dispatcher. Both fields are optional and serialize with
  `skip_serializing_if = "Option::is_none"`, preserving wire compatibility for
  existing definitions.
- **Tests** — 4 JWT round-trip / reject cases and 3 EmailSend shape cases.

### Added (2026-04-25)

- **`Attachment` struct + `attachments: Option<Vec<Attachment>>` on
  `ChatMessageRequest`** — pairs with ekoDB's Anthropic / OpenAI / Gemini File
  API support. Pure addition; existing callers unaffected (default `None`).
- **`ChatStreamEvent::ToolCall` SSE variant** — recognized when the server emits
  `event: tool_call` mid-stream (set by ekoDB's `TOOL_PROGRESS_TX` task-local).
  Lets streaming consumers display in-flight tool calls before the assistant
  token stream resumes.

### Added

- **Five new function stage variants across Rust, TypeScript, Python, and Kotlin
  clients** — `TryCatch`, `Parallel`, `Sleep`, `Return`, and `Validate` stages
  that the server already supported were missing from all client-side `Function`
  enums / stage builders. This caused `list_functions` to fail with
  `unknown variant 'Return'` when any stored function used these stages, because
  the client couldn't deserialize the server response.
  - **Rust**: `Function::TryCatch`, `Function::Parallel`, `Function::Sleep`,
    `Function::Return`, `Function::Validate` variants with full serde
    round-trip. 8 new unit tests.
  - **TypeScript**: `FunctionStageConfig` union members + `Stage.tryCatch()`,
    `Stage.parallel()`, `Stage.sleep()`, `Stage.returnResponse()`,
    `Stage.validate()` builders. 16 new tests.
  - **Python**: `Stage.try_catch()`, `Stage.parallel()`, `Stage.sleep()`,
    `Stage.return_response()`, `Stage.validate()` helpers. 12 new tests.
  - **Kotlin**: `FunctionStageConfig.TryCatch`, `.Parallel`, `.Sleep`,
    `.Return`, `.Validate` sealed subclasses with kotlinx.serialization. 10 new
    tests.

- **Improved `ParameterRef` type safety (TypeScript)** — `parameterRef()` and
  `Stage.param()` now return a `ParameterRef` interface
  (`{ type: "Parameter"; name: string }`) instead of `Record<string, string>`,
  catching misuse at compile time. Stage methods that accept records/updates now
  accept `Record<string, any> | ParameterRef`.

### Fixed

- **Wire-format test for `ttl: undefined` (TypeScript)** — The JSON
  serialization round-trip test asserted `ttl: undefined` in the wire object,
  but `JSON.parse(JSON.stringify(...))` drops `undefined` keys entirely.
  Replaced with explicit `stage.ttl` undefined check + `"ttl" in wire` absence
  check.

- **Three new crypto-primitive function stages across every language client** —
  Rust, TypeScript, Python, and Kotlin now expose typed bindings
  - builder helpers for ekoDB 0.41.0's new `BcryptHash`, `BcryptVerify`, and
    `RandomToken` stored-function stages. Lets callers build a pure
    stored-function auth flow
    (`users_register = Validate + BcryptHash + Insert`,
    `users_login = FindOne + BcryptVerify + If`) and have ekoDB do the password
    hashing, verification, and session-token minting instead of hosting those
    primitives in every app layer. All four helpers produce identical JSON on
    the wire. Helper API by language:
  * **Rust** (`ekodb_client`): new
    `Function::BcryptHash { plain, cost, output_field }`,
    `Function::BcryptVerify { plain, hash_field, output_field }`, and
    `Function::RandomToken { bytes, encoding, output_field }` variants. 6 new
    tests in `ekodb_client/tests/unit_tests.rs`
    (`test_bcrypt_hash_stage_serializes_with_text_placeholder`,
    `test_bcrypt_hash_stage_omits_cost_when_none`,
    `test_bcrypt_verify_stage_serializes`,
    `test_random_token_stage_serializes_with_hex_default`,
    `test_random_token_stage_omits_encoding_when_none`,
    `test_crypto_stages_roundtrip_through_serde`).
  * **TypeScript** (`@ekodb/ekodb-client`): new
    `Stage.bcryptHash(plain, output_field, cost?)`,
    `Stage.bcryptVerify(plain, hash_field, output_field)`, and
    `Stage.randomToken(bytes, output_field, encoding?)` builders plus the
    matching `FunctionStageConfig` union members. 9 new tests in
    `ekodb-client-ts/src/functions.test.ts` — full TS suite: 347/347 passing.
  * **Python** (`ekodb_client`): new
    `Stage.bcrypt_hash(plain, output_field, cost=None)`,
    `Stage.bcrypt_verify(plain, hash_field, output_field)`, and
    `Stage.random_token(bytes, output_field, encoding=None)` methods on
    `ekodb_client.stages.Stage`. 7 new tests in
    `ekodb-client-py/tests/test_stages.py`.
  * **Kotlin** (`io.ekodb.client.functions`): new
    `FunctionStageConfig.BcryptHash`, `FunctionStageConfig.BcryptVerify`, and
    `FunctionStageConfig.RandomToken` `@SerialName`'d data classes. 6 new tests
    in
    `ekodb-client-kt/src/test/kotlin/io/ekodb/client/functions/FunctionStagesTest.kt`
    — full suite: 13/13 passing.

  **Requires ekoDB >= 0.41.0.** Sensitive runtime inputs (the password the user
  just typed) flow through the existing text-level `"{{password}}"` placeholder
  substituted by `substitute_parameters` at stage-execution time. Operator-owned
  secrets (peppers, data keys) continue to use `"{{env.NAME}}"` sourced from
  ekoDB's `environment_vars` config whitelist.

- **Structural parameter placeholder helper added to every language client** —
  Rust, TypeScript, Python, and Kotlin now expose a helper that builds the
  `{"type": "Parameter", "name": <name>}` shape ekoDB's
  `resolve_json_parameters` recognizes inside `Insert.record`, `Update.updates`,
  `UpdateById.updates`, `FindOneAndUpdate.updates`, `BatchInsert.records`, and
  any `QueryExpression` filter value. This is the structural alternative to the
  text-level `"{{name}}"` placeholder form — use it when the parameter is a
  whole-object record or a value whose type would otherwise be lost on a
  raw-JSON round-trip (Binary, DateTime, UUID, Decimal, Duration, Number, Set,
  Vector). Requires ekoDB >= 0.41.0 for the mutation-stage parameter-resolution
  consistency fix. Helper API by language:
  - **Rust** (`ekodb_client`):
    `parameter_ref(name: impl Into<String>) -> serde_json::Value`, re-exported
    from the crate root. Covered by 7 new tests in
    `ekodb_client/tests/unit_tests.rs` (`test_parameter_ref_shape`,
    `test_parameter_ref_arbitrary_name`,
    `test_insert_function_accepts_structural_parameter`,
    `test_insert_function_accepts_per_field_placeholders`,
    `test_update_by_id_accepts_structural_parameter`,
    `test_update_with_structural_filter_and_updates`,
    `test_batch_insert_accepts_per_record_structural_parameters`), plus a
    doctest on the function itself.
  - **TypeScript** (`@ekodb/ekodb-client`): top-level `parameterRef(name)` and
    `Stage.param(name)` shorthand. Covered by 11 new tests in
    `ekodb-client-ts/src/functions.test.ts` spanning Insert, UpdateById, Update
    (filter-based), BatchInsert, and JSON wire-format round-trip.
  - **Python** (`ekodb_client`): top-level `parameter_ref(name)` and
    `Stage.param(name)` shorthand in `ekodb_client.stages`. Covered by 9 tests
    in `ekodb-client-py/tests/test_stages.py` mirroring the TS coverage.
  - **Kotlin** (`io.ekodb.client.functions`): top-level
    `parameterRef(name): JsonObject` in `FunctionStages.kt`. Covered by 7 tests
    in
    `ekodb-client-kt/src/test/kotlin/io/ekodb/client/functions/FunctionStagesTest.kt`.

  All four helpers produce identical JSON on the wire and are interoperable with
  any of the ekoDB client libraries — an app can define its stored functions in
  one language and call them from another.

## [0.16.0] - 2026-04-01

### Added

- **`agent_id` field on chat sessions** — `CreateChatSessionRequest` and
  `ChatSession` now include an optional `agent_id` field to associate a session
  with a named agent. Rust client includes a `.agent_id()` builder method. Added
  across all clients (Rust, TypeScript, Go, Kotlin, Python).

- **Client tool fields on `ChatMessageRequest`** — Added `client_tools`,
  `confirm_tools`, and `exclude_tools` optional fields plus `ClientToolDef`
  struct for HTTP/SSE chat message requests. When provided, ekoDB merges client
  tool definitions with built-in tools and routes calls back via
  `__client_tool_call` SSE events. Includes builder methods in Rust. Added
  across all clients (Rust, TypeScript, Go, Kotlin, Python).

- **`submit_chat_tool_result()`** — New HTTP method to submit a client tool
  result for an in-flight SSE chat stream (`POST /api/chat/:id/tool-result`),
  unblocking ekoDB's tool loop. Added across all clients.

- **`subscribe_sse()`** — Subscribe to collection mutations via SSE (Server-Sent
  Events). Returns a channel/stream of `MutationNotification` events. Use when
  WebSocket connections aren't available (e.g. behind reverse proxies). Supports
  `filter_field`/`filter_value` query params. Added across all clients (Rust,
  TypeScript, Go, Kotlin, Python).

- **`list_user_collections()`** — New method that lists collections while
  filtering out internal chat/system collections via `exclude_internal=true`
  query parameter. Rust client only.

### Changed

- **Dependency management** — `make deps-update` and `make deps-update-rust` now
  use `cargo upgrade` (from `cargo-edit`) to bump `Cargo.toml` constraints
  before running `cargo update`, instead of only updating within existing
  constraints.

- **Updated dependencies** — Bumped dependencies across Rust, Python bindings,
  and TypeScript client packages.

## [0.15.2] - 2026-03-28

### Fixed

- **HTTP status check sweep** — Added `json_body<T>` helper that checks HTTP
  status before deserializing. All chat, KV, search, collection, and transaction
  methods now return proper typed errors (`NotFound`, `TokenExpired`,
  `RateLimit`, `Api`) instead of attempting to deserialize error response bodies
  as success types. This fixes the "missing field `session`" crash when
  restoring a deleted chat, and `kv_exists` returning errors instead of `false`
  after `kv_delete`.

- **`ChatSessionResponse` backward compatibility** — Added `#[serde(default)]`
  to `session` and `message_count` fields as defense-in-depth for edge cases
  where the server response shape is unexpected.

- **Search score injection** — `hybrid_search()` and `text_search()` helper
  methods now inject `_score` into returned records. Previously the score was
  stripped when mapping `SearchResult` to `Record`, causing all scores to read
  as 0.000 in RAG examples. Fixed across all clients (Rust, TypeScript, Go,
  Kotlin; Python inherits from Rust).

- **Python SWR example** — Removed `create_collection("user_cache_py", None)`
  call that failed with "Schema must contain at least one field". ekoDB
  auto-creates collections on first insert.

## [0.15.1] - 2026-03-27

### Added

- **Full WebSocket CRUD parity** — 14 new methods on `WebSocketClient`:
  `insert`, `query`, `find_by_id`, `update`, `delete`, `batch_insert`,
  `batch_update`, `batch_delete`, `text_search`, `distinct_values`,
  `update_with_action`, `create_collection`, `list_collections`,
  `delete_collection`. All use `messageId` for concurrent request correlation.

- **Schema cache** — Opt-in in-memory LRU cache for collection schema metadata
  (`primary_key_alias`, version). Configurable TTL (default 5min), max entries
  (default 100). Auto-invalidated via WS `SchemaChanged` events. Enable with
  `Client::builder().schema_cache(true)`.

- **SSE subscriptions** —
  `client.subscribe_sse(collection, filter_field?, filter_value?)` for mutation
  events over Server-Sent Events. Works behind reverse proxies that block
  WebSocket. Auto-invalidates schema cache on `schema_changed` SSE events.

- **`extract_record_id()`** — Universal ID extractor in `utils.rs`. Handles
  custom `primary_key_alias` by trying extra candidates first, then `"id"`, then
  `"_id"`. Also handles typed wrapper format
  `{"type": "String", "value": "..."}`.

- **`client.extract_id(collection, record)`** — Cache-aware instance method that
  uses the schema cache's `primary_key_alias` for the collection.

- **`client.connect_ws()`** — Convenience method to create a `WebSocketClient`
  connected to the same instance. Derives WS URL from base URL (http→ws,
  https→wss), passes current auth token, and attaches schema cache for
  auto-invalidation.

- **`SchemaChanged` WS event handling** — Dispatcher automatically invalidates
  the schema cache when the server pushes a `SchemaChanged` event.

- **Concurrent WS dispatch** — `Success` and `Error` responses now carry
  top-level `messageId` for proper concurrent request correlation.
  Backward-compatible single-pending fallback preserved.

### Changed

- **`WebSocketResponse::Error` now includes `message_id`** — Enables per-request
  error routing instead of broadcast to any pending request.

## [0.15.0] - 2026-03-25

### Security

- **Fix rustls-webpki CRL vulnerability (3 Dependabot alerts)** — Updated
  `rustls-webpki` from 0.103.7/0.103.9 to 0.103.10 in the root `Cargo.lock`,
  `ekodb-client-py/Cargo.lock`, and `examples/rust/Cargo.lock`. Fixes faulty CRL
  Distribution Point matching logic that could cause CRLs to not be considered
  authoritative.

### Added

- **Per-message LLM model override** — `ChatMessageRequest` now supports
  `.llm_model("model-name")` to override the session's default model for a
  single message. Enables routing simple tool-calling steps through a faster
  model while keeping the primary model for interactive chat.

- **JWT expiry-based token caching in Kotlin client** — `getToken()` now decodes
  the JWT `exp` claim and proactively refreshes 60 seconds before expiry,
  matching the Rust client's `AuthManager`. Added `extractJWTExpiry()`
  (internal) for Base64-decoding the JWT payload. `clearTokenCache()` now also
  resets the expiry. Includes 8 new unit tests covering expiry extraction, cache
  reuse, proactive refresh, and cache clearing.

- **Proactive token refresh in `AuthManager`** — `get_token()` now decodes the
  JWT `exp` claim and refreshes 60 seconds before expiry. All callers get a
  valid token automatically without needing `execute_with_token_refresh`
  wrappers. Eliminates cascading "Token expired" failures across all client
  methods.

- **Server-side `execute_tool()`** —
  `Client::execute_tool(tool_name, params, chat_id)` now delegates to ekoDB's
  `POST /api/chat/tools/execute` endpoint instead of dispatching tools
  client-side. All collection filtering, permission enforcement, and internal
  collection blocking happen server-side. Accepts optional `chat_id` for
  memory-tool context. Returns `None` on 404/405 so callers can fall back to
  chat/LLM routing.

- **`execute_tool_remote()` HTTP method** — New
  `HttpClient::execute_tool_remote()` POSTs to `/api/chat/tools/execute` with
  `{tool, params, chat_id?}` and returns the raw server response.

- **`executeTool` in TypeScript client** —
  `EkoDBClient.executeTool(toolName, params, chatId?)` calls the server-side
  tool execute endpoint. Returns `null` on 404/405 for graceful fallback.

- **`executeTool` in Kotlin client** —
  `EkoDBClient.executeTool(toolName, params, chatId?)` suspend function with
  `executeWithRetry`. Returns `null` on 404/405.

- **`ExecuteTool` in Go client** —
  `Client.ExecuteTool(toolName, params, chatID)` with
  `ExecuteToolRequest`/`ExecuteToolResult` types. Returns `nil, nil` on 404/405.

- **`execute_tool` in Python client** — PyO3 binding delegates to
  `client.execute_tool()`. Returns `None` on 404/405.

### Changed

- **Kotlin dependency updates** — Ktor 3.3.3 → 3.4.1, kotlinx-serialization
  1.9.0 → 1.10.0. Python bindings: borsh 1.6.0 → 1.6.1, zerocopy 0.8.42 →
  0.8.47, winnow 0.7.15 → 1.0.0 (transitive). Kotlin stays at 2.3.0 (2.3.20
  breaks CodeQL java-kotlin analysis).

- **New `Error::ToolExecution` variant** — Tool execution failures now use a
  dedicated error variant instead of fabricating `Error::Api { code: 400 }`,
  which was misleading for downstream error handling.

### Fixed

- **`execute_tool()` 404/405 fallback was broken (all languages)** — The Rust
  implementation matched `Error::Api { code: 404 }` but `handle_response()`
  returns `Error::NotFound` for 404s, so the `None` fallback never triggered.
  Now correctly matches both `Error::NotFound` and `Error::Api { code: 405 }`.
  TypeScript and Kotlin used fragile `err.message.includes("404")` string
  matching which could false-positive on unrelated error bodies; now parses the
  status code from the known error message prefix. Go used
  `strings.Contains(err.Error(), "404")` instead of type-asserting `*HTTPError`;
  now uses `errors.As` with `StatusCode` check.

- **`execute_tool()` bypassed token refresh** — Calls went directly through
  `get_token()` without `execute_with_token_refresh`, so 401 responses weren't
  retried with a fresh token. Now wrapped in `execute_with_token_refresh` like
  all other client methods.

- **`execute_tool_remote()` missing `Accept` header** — Added
  `Accept: application/json` for consistency with other chat HTTP methods.

- **Token refresh on core CRUD methods** — `find_by_id`, `update`, `delete`,
  `batch_insert`, `batch_update`, `batch_delete`, `list_collections`,
  `delete_collection`, `get_schema`, `create_collection`, `update_with_action`
  now use `execute_with_token_refresh` (was only on `insert`, `find`,
  `distinct_values`).

- **`count_documents` no longer fetches all records** — Uses
  `select_fields: ["_id"]` to minimize data transfer. Still no dedicated server
  count endpoint, but network payload is now ~100x smaller for large
  collections.

- **`find()` respects `should_retry` flag** — Was calling
  `retry_policy.execute()` directly, bypassing the `no_retry()` configuration.
  Now uses `execute_with_retry()` like all other methods.

### Removed

- **`Error::Auth` variant** — Duplicate of `Error::Authentication`. All usages
  migrated to `Error::Authentication`.

## [0.14.0] - 2026-03-21

### Added

- **TypeScript unit tests: schedules, KV links, text/hybrid search** — Added
  three new `describe` blocks to `client.test.ts`: `EkoDBClient schedules` (7
  tests: create, list, get, update, delete, pause, resume),
  `EkoDBClient kv links` (3 tests: kvGetLinks, kvLink, kvUnlink), and
  `EkoDBClient text and hybrid search` (2 tests: textSearch, hybridSearch).

- **TypeScript integration example: Goals, Tasks & Agents** — New
  `client_goals_tasks_agents.ts` exercising the full lifecycle of goals, tasks,
  and agents matching the Rust example.

- **TypeScript integration example: Schedules** — New `client_schedules.ts`
  covering create, list, get, update, pause, resume, and delete schedule.

- **TypeScript integration example: KV Links** — New `client_kv_links.ts`
  demonstrating kvSet, kvLink, kvGetLinks, kvUnlink with document cleanup.

- **TypeScript integration example: Advanced CRUD** — New
  `client_advanced_crud.ts` covering updateWithAction (increment, push, clear),
  updateWithActionSequence, restoreRecord, and restoreCollection.

- **Integration example: Goals, Tasks & Agents** — New
  `client_goals_tasks_agents.rs` example exercising the full lifecycle of goals
  (create, list, get, update, search, complete, approve, reject, step
  start/complete/fail, delete), tasks (create, list, get, start, succeed, pause,
  resume, fail, due, delete), and agents (create, list, get, get_by_name,
  update, agents_by_deployment, delete).

- **Integration example: Schedules** — New `client_schedules.rs` example
  covering create_schedule, list_schedules, get_schedule, update_schedule,
  pause_schedule, resume_schedule, and delete_schedule.

- **Integration example: KV Links** — New `client_kv_links.rs` example
  demonstrating kv_set, kv_link, kv_get_links, kv_unlink with document
  insert/cleanup.

- **Integration example: Advanced CRUD** — New `client_advanced_crud.rs` example
  covering update_with_action (increment, decrement, multiply, push, append,
  pop, remove), update_with_action_sequence, restore_deleted, and
  restore_collection.

- **Kotlin `countDocuments` method** — Added `countDocuments(collection)` to the
  Kotlin client, returning the number of documents in a collection. Calls
  `GET /api/{collection}/count`. All 5 clients now have this method.

- **`rawCompletionStreamWithProgress` parity** — Added to Kotlin client (with
  `onToken` callback lambda) and Python client (with `on_token` callable). Both
  match the existing Go and TypeScript implementations. Enables real-time
  per-token progress display during stateless LLM completions.

- **Goal template CRUD methods** — New client methods for managing goal
  templates: `goal_template_create`, `goal_template_list`, `goal_template_get`,
  `goal_template_update`, `goal_template_delete`. Calls
  `/api/chat/goal-templates` endpoints on the ekoDB server. Wired through Python
  PyO3 bindings as async methods on the `EkoDbClient` class.

- **SSE chat message streaming** — New `chatMessageStream()` method in
  TypeScript and Kotlin clients (Rust: `chat_message_stream()`). Streams chat
  responses via Server-Sent Events over HTTP. TypeScript returns an
  `EventStream<ChatStreamEvent>`, Kotlin returns `Flow<ChatStreamEvent>`. Calls
  `POST /api/chat/{id}/messages/stream`. Works behind reverse proxies that don't
  support WebSocket upgrades. Python PyO3 binding added as
  `chat_message_stream()` on the `Client` class, returning a
  `ChatStreamReceiver` (same receiver type as WebSocket `chat_send`).

- **`context_window` field on `ChatStreamEvent::End`** — The end event now
  includes the model's context window size in tokens. Supported in all clients:
  Rust (`Option<u32>`), Python (dict key), TypeScript
  (`contextWindow?: number`), Kotlin (`contextWindow: Int?`), Go
  (`ContextWindow uint32`). Allows clients to display context usage and warn
  when approaching limits.

- **WebSocket unit tests for `context_window`** — Added deserialization and
  round-trip tests in Rust (6 tests), Go (2 tests), TypeScript (1 test), and
  Kotlin (2 tests).

### Removed

- **Query index management methods (all languages)** — Removed
  `create_query_index`, `list_query_indexes`, `delete_query_index`,
  `explain_query` from Rust, Python, TypeScript, and Kotlin clients. These
  endpoints require admin auth (`admin_filter`) and do not belong in the client
  library.

- **Search index management methods (all languages)** — Removed
  `create_search_index`, `explain_text_search`, `explain_vector_search`,
  `explain_hybrid_search` from Rust, Python, TypeScript, and Kotlin clients.
  These endpoints require admin auth (`admin_filter`) and do not belong in the
  client library.

### Added

- **Streaming raw completion with progress** — New
  `raw_completion_stream_with_progress()` (Rust),
  `rawCompletionStreamWithProgress()` (TypeScript) sends each LLM token through
  a channel/callback as it arrives via SSE, enabling real-time progress display
  during long-running calls (e.g., goal plan generation).

- **Search index management methods (Rust, Python, TypeScript, Kotlin)** —
  `create_search_index`, `explain_text_search`, `explain_vector_search`,
  `explain_hybrid_search` for creating search indexes and explaining search
  query execution plans. Added Rust HTTP/client layer and Python PyO3 bindings.

- **KV document linking methods (Rust, Python, TypeScript, Kotlin)** —
  `kv_get_links`, `kv_link`, `kv_unlink` for linking and unlinking documents to
  KV keys. Added Rust HTTP/client layer and Python PyO3 bindings.

- **Schedule management methods (Rust, Python, TypeScript, Kotlin)** —
  `create_schedule`, `list_schedules`, `get_schedule`, `update_schedule`,
  `delete_schedule`, `pause_schedule`, `resume_schedule` for full CRUD and
  lifecycle management of scheduled tasks. Added Rust HTTP/client layer and
  Python PyO3 bindings.

- **Goal/Task/Agent REST client methods (all languages)** — Full coverage of
  `/api/chat/goals`, `/api/chat/tasks`, and `/api/chat/agents` endpoints
  including CRUD, lifecycle transitions, goal step lifecycle, search, and
  deployment queries. Added to Rust, Python, TypeScript, Kotlin, and Go clients.

- **WebSocket raw completion (Kotlin & Python)** — Added `rawCompletion()` to
  the Kotlin WebSocket client and `raw_completion()` to the Python WebSocket
  client (PyO3 binding). Both send a `RawComplete` message over the persistent
  WSS connection, matching the existing Rust implementation.

### Fixed

- **HTTP client timeout no longer kills SSE streams** — Changed from full
  request timeout to connect-only timeout across Rust (`connect_timeout`),
  Kotlin (`connectTimeoutMillis` only), and Go (`net.Dialer.Timeout`).
  TypeScript uses `fetch()` which doesn't have this issue. Python inherits the
  Rust fix via PyO3 bindings.

## [0.13.0] - 2026-03-18

### Added

- **SSE streaming raw completion** — New `raw_completion_stream()` method across
  all client libraries (Rust, Python, TypeScript `rawCompletionStream()`, Go
  `RawCompletionStream()`, Kotlin `rawCompletionStream()`). Calls the new
  `POST /api/chat/complete/stream` SSE endpoint. Keeps the connection alive with
  heartbeat events, preventing reverse proxy timeouts on deployed instances.

- **WebSocket raw completion** — New `WebSocketClient::raw_completion()` in the
  Rust client. Sends a `RawComplete` message over an existing WSS connection,
  avoiding HTTP entirely. Preferred transport when a WebSocket connection is
  already established.

### Fixed

- **Go client auth in RawCompletionStream** — `RawCompletionStream()` was using
  the raw API key directly instead of exchanging it for a JWT token via
  `getToken()`/`refreshToken()`. This would have caused authentication failures
  on any real deployment.

- **TypeScript client token init in rawCompletionStream** —
  `rawCompletionStream()` now calls `refreshToken()` if no cached token exists,
  matching the behavior of all other methods that go through `makeRequest()`.

- **Atomic field actions** — New `update_with_action()` and
  `update_with_action_sequence()` methods across all client libraries (Rust,
  TypeScript, Python, Kotlin). These call the server's atomic field action
  endpoints (`PUT /api/update/{collection}/{id}/action/{action}` and
  `PUT /api/update/sequence/{collection}/{id}`) for safe concurrent
  modifications: increment/decrement counters, push/pop/shift/unshift arrays,
  multiply/divide/modulo arithmetic, append strings, remove array items, and
  clear fields. Sequence variant applies multiple actions atomically in a single
  request. 6 new Rust unit tests, 5 new TypeScript tests.

- **Full WebSocket dispatcher for TypeScript** — Rewrote `WebSocketClient` with
  a proper message dispatcher that routes incoming frames by type. New methods:
  `subscribe()` (returns `EventStream<MutationNotification>` for real-time
  collection change notifications), `chatSend()` (returns streaming
  `EventStream<ChatStreamEvent>` with chunk/end/toolCall/error events),
  `registerClientTools()` (registers client-side tool definitions for a chat
  session), and `sendToolResult()` (returns tool execution results to the
  server). New types: `MutationNotification`, `ChatStreamEvent`,
  `ClientToolDefinition`, `ChatSendOptions`, `SubscribeOptions`, `EventStream`.
  15 new unit tests with mock WebSocket server.

- **Full WebSocket dispatcher for Kotlin** — Expanded `WebSocketClient` with
  coroutine-based dispatcher using `Flow` for streaming. New methods:
  `subscribe()` (returns `Flow<MutationNotification>`), `chatSend()` (returns
  `Flow<ChatStreamEvent>`), `registerClientTools()`, and `sendToolResult()`. New
  sealed class `ChatStreamEvent` with `Chunk`, `End`, `ToolCall`, `Error`
  variants. New data classes: `MutationNotification`, `ClientToolDefinition`,
  `ChatSendOptions`, `SubscribeOptions`. 18 new unit tests.

- **WebSocket subscribe/chat/tools bindings for Python (PyO3)** — Added
  `subscribe()`, `chat_send()`, `register_client_tools()`, and
  `send_tool_result()` to the Python `WebSocketClient`. New wrapper classes
  `SubscriptionReceiver` and `ChatStreamReceiver` with async `recv()` methods
  that return dicts. 13 new API shape tests.

- **Token management for Python and TypeScript** — Python: added
  `refresh_token()` and `clear_token_cache()` async methods to `Client`.
  TypeScript: made `refreshToken()` public and added `clearTokenCache()`. 5 new
  tests.

- **`SchemaBuilder` and `JoinConfig` for Kotlin** — New `FieldTypeSchemaBuilder`
  and `SchemaBuilder` classes for fluent collection schema construction with
  constraints, indexes (text, vector, btree, hash), and validation. New
  `JoinConfig` data class with `single()` and `multi()` companion factories plus
  `toJsonObject()` and `toMap()` converters. 23 new tests.

- **`QueryBuilder`, `SchemaBuilder`, and `JoinConfig` for Python** — Pure Python
  fluent builder classes matching the Rust reference implementation. 52 new
  tests covering all operators, logical combinations, sorting, pagination,
  joins, field projection, and schema construction.

- **`RateLimitInfo` for Kotlin** — Data class with `isNearLimit()`,
  `isExceeded()`, and `remainingPercentage()` methods. Automatically parsed from
  `X-RateLimit-*` response headers in `executeWithRetry()`. Accessible via
  `getRateLimitInfo()` and `isNearRateLimit()`. 13 new tests.

- **`findByIdWithProjection()` for TypeScript and Kotlin** — Query a single
  record by ID with field selection/exclusion. TypeScript uses URL query
  parameters, Kotlin builds a filtered query with projection. 3 new TS tests.

- **Chat streaming integration examples** — New `client_websocket_chat_stream`
  examples for Python, TypeScript, Go, and Kotlin demonstrating streaming chat
  responses with tool calling via WebSocket.

- **`get_chat_tools()` method (all clients)** — Calls `GET /api/chat/tools` and
  returns the full list of built-in ekoDB server-side chat tool definitions.
  Returns `Vec<serde_json::Value>` (Rust), `object[]` (TypeScript), `list[dict]`
  (Python), `JsonArray` (Kotlin). Used by planning agents to dynamically
  discover all tools available in Chat steps.

- **`Query::select_fields()` and `Query::exclude_fields()` builder methods** —
  The `Query` struct already had `select_fields` and `exclude_fields` fields but
  no fluent builder API. These new methods allow callers to construct
  field-projection queries without manually instantiating the struct. Useful for
  reducing token usage when querying collections with large schemas: use
  `select_fields` to return only named fields, or `exclude_fields` to drop
  specific fields (e.g. large blobs) while returning everything else.

- **`RawCompletionRequest.max_tokens` and `raw_completion()` method** —
  Stateless raw LLM completion via `POST /api/chat/complete` added to all
  clients (Rust, TypeScript `rawCompletion`, Python `raw_completion`, Kotlin
  `rawCompletion`). `RawCompletionRequest` carries `system_prompt`, `message`,
  and optional `provider`, `model`, `max_tokens` fields. Useful for
  structured-output planning tasks that must be parsed programmatically without
  session/history overhead.

- **`distinct_values()` method** — New method for retrieving all unique values
  for a specific field across records in a collection. Supports optional filter
  expressions, `bypass_ripple`, and `bypass_cache` flags. Returns a
  `DistinctValuesResponse` with `collection`, `field`, `values` (sorted), and
  `count`. Available in Rust, TypeScript (`distinctValues`), Python
  (`distinct_values`), Go (`DistinctValues`), and Kotlin (`distinctValues`).

- **`DistinctValuesQuery` and `DistinctValuesResponse` types** — New types for
  the distinct values API, exported from all client libraries.

- **Integration examples: `client_distinct_values`** — Demonstrates distinct
  values queries with and without filters, added for Rust, Python, TypeScript,
  and Go.

## [0.12.0] - 2026-03-11

### Added

- **Rust example: `client_collection_utils`** — Demonstrates collection utility
  methods (`collection_exists`, `count_documents`, `list_collections`,
  `delete_collection`). Translated from the Python example.

- **Rust example: `client_kv_precision`** — Demonstrates float vs decimal
  precision in KV operations using `FieldType::decimal()` and `get_value`/
  `get_string_value` utilities. Translated from the Python example.

- **`POST /api/embed` direct endpoint support** — `embed()` now calls the
  server's `/api/embed` endpoint directly instead of creating temporary
  collections and scripts. Much faster and cleaner.

- **`embed_batch()` method** — New method for generating embeddings for multiple
  texts in a single request. Available in Rust, TypeScript (`embedBatch`),
  Python (`embed_batch`), Go (`EmbedBatch`), and Kotlin (`embedBatch`).

- **`EmbedRequest` and `EmbedResponse` types** — New types for the embed API,
  exported from all client libraries.

- **`ToolConfig` and `ToolChoice` types** — New types for configuring tool
  calling in chat sessions. `ToolConfig` controls enabled tools, allowed
  collections, max iterations, write permissions, and tool choice strategy.
  Exported from `ekodb_client` for use by all client languages.

- **`tool_config` on `CreateChatSessionRequest`** — Configure tool calling when
  creating a new chat session.

- **`max_tokens` and `temperature` on `CreateChatSessionRequest`** — Control LLM
  generation parameters per session, matching the server API.

- **`tool_config` on `ChatMessageRequest`** — Override session tool config on a
  per-message basis.

- **`max_context_messages` and `bypass_ripple` on `UpdateSessionRequest`** —
  Allow updating context window size and ripple sync settings on existing
  sessions.

- **`Interleaved` merge strategy** — Added `MergeStrategy::Interleaved` for
  round-robin message merging from source sessions.

- **`bypass_ripple` on `MergeSessionsRequest`** — Control ripple replication
  during session merge operations.

- **Python bindings: expanded parameters** — `create_chat_session` now accepts
  `max_context_messages`, `bypass_ripple`, `max_tokens`, `temperature`.
  `chat_message` now accepts `bypass_ripple`, `force_summarize`,
  `max_iterations`. `update_chat_session` now accepts `title`,
  `max_context_messages`, `bypass_ripple`. `merge_chat_sessions` now accepts
  `bypass_ripple` and `Interleaved` strategy.

- **TypeScript: `ToolConfig`, `ToolChoice` interfaces** — Added interfaces and
  `max_iterations`, `tool_config` to `ChatMessageRequest`; `bypass_ripple`,
  `title`, `memory` to `UpdateSessionRequest`; `Interleaved` to `MergeStrategy`;
  `bypass_ripple` to `MergeSessionsRequest`.

- **`memory` field on `UpdateSessionRequest`** — Allows updating the chat-scoped
  memory object when updating a session. Enables clients to directly set/modify
  the session memory without going through LLM tool calls.

- **Public token access** — New `get_token()` and `clear_token_cache()` methods
  on `Client` to expose JWT retrieval and cache invalidation for downstream
  consumers (e.g., WebSocket auth in embedding applications).

- **WebSocket chat streaming** — New `chat_send()` method on `WebSocketClient`
  sends a chat message over WSS and returns a receiver of `ChatStreamEvent`
  items (`Chunk`, `End`, `Error`) for real-time token streaming from the LLM.

- **Filtered WebSocket subscriptions** — New `subscribe()` method with optional
  `filter_field` / `filter_value` parameters to narrow mutation notifications to
  records matching a specific field value (e.g., `chat_id = X`).

- **New WebSocket response types** — `WebSocketResponse` now includes
  `ChatStreamChunk`, `ChatStreamEnd`, `ChatStreamError`, and
  `MutationNotification` variants for typed handling of server push messages.

- **Typed wrapper value extraction** — New `as_string()` and `as_bool()` methods
  on `FieldType` that transparently unwrap both direct values (`String("x")`)
  and ekoDB's typed wrapper format (`Object({"type": "String", "value": "x"})`).
  New `get_string()` and `get_bool()` convenience methods on `Record` combine
  field lookup with extraction in one call.

### Fixed

- **Kotlin `embed()` used legacy temp collection/script approach** — Updated to
  call `/api/embed` directly, matching all other client languages.

- **Rust RAG example `N/A` field extraction** — `rag_conversation_system.rs`
  used manual `FieldType::String` pattern matching which failed with typed
  wrappers. Replaced with `record.get_string()` which handles all variants.

- **Python `kv_get` precision example returned `None`** — `kv_get()` returns
  `{"value": "<json_string>"}`, but the example called `get_value()` directly on
  the wrapper dict. Fixed to parse the JSON string first.

- **Python `kv_delete` printed `None`** — `kv_delete()` returns `None` by
  design. Fixed example to not print the return value.

- **Kotlin chat merge printed `null` for chat_id** — The merge response contains
  `message_count`, not `chat_id`. Fixed to print `message_count`.

- **Kotlin client `executeWithRetry` silently returned 4xx error responses** —
  HTTP 4xx responses (e.g. 404 Not Found) were returned as successful results
  instead of throwing exceptions. This caused `upsert()` to return error records
  like `{error: "Record not found"}` instead of falling through to insert, and
  `getChatModel()` to fail with JSON parsing errors on 405 responses. Added 4xx
  status check to throw with the error body.

- **Rust `client_convenience_methods` upsert overwrote Alice's record** — The
  example upserted Bob's data into Alice's ID, then `find_one` for Alice's email
  correctly returned nothing. Fixed to use a separate ID for Bob's upsert.

- **Kotlin `ClientConvenienceMethods` used `toString()` for ID extraction** —
  `inserted["id"]?.toString()` produces `StringValue(value=...)` instead of the
  raw ID string. Fixed to use `getRecordId(inserted)` utility function.

- **WebSocket close handshake** — `close()` now sends a proper WS close frame
  via `SinkExt::close()` before dropping the connection, eliminating "Connection
  reset without closing handshake" warnings on the server side. Method signature
  changed from `&mut self` to `&self` for compatibility with shared references.

- **WebSocket deadlock during client tool calls** — `WebSocketClient` used a
  single `Mutex<Option<(WsWrite, WsRead)>>` for the connection. The spawned
  reader task held the lock while waiting for frames (`read.next().await`),
  blocking `send_tool_result()` from acquiring the lock to write. This caused
  24+ second delays on every client tool round-trip. Split into separate
  `writer` and `reader` mutexes so writes never block on reads. The reader task
  now drops the lock after each `read.next()` call before processing the
  message.

- **WebSocket reader contention between subscribe/chat tasks** — Multiple
  spawned reader tasks (subscriptions and chat streams) competed for the shared
  reader mutex, causing messages to be consumed by the wrong task. Replaced with
  a single dispatcher loop that demultiplexes incoming frames by message_id,
  chat_id, or subscription type to the correct channel.

- **WebSocket `find_all()` didn't match `message_id`** — Returned on the first
  `Success` response without verifying it matched the request's `message_id`.
  Now uses `send_and_wait()` with message_id correlation.

- **WebSocket `ensure_connected()` only checked writer half** — If the reader
  was cleared after a receive error but writer was still set, the client
  wouldn't reconnect. Now checks both writer presence and a `connected` flag
  maintained by the dispatcher.

- **WebSocket dispatcher held lock during async channel sends** — The dispatcher
  held the `DispatchState` mutex while awaiting `tx.send().await` on chat stream
  channels. If a channel was full, this blocked the entire dispatcher. Now
  clones/extracts senders while holding the lock, drops it, then performs async
  sends outside the critical section.

- **WebSocket subscription notifications broadcast to all subscribers** —
  `MutationNotification` events were sent to every subscription receiver
  regardless of collection. Multiple subscriptions to different collections
  received unrelated mutations. Now stores `(collection, sender)` tuples and
  only routes notifications to matching subscribers.

- **WebSocket `register_client_tools` used `pending_requests` without
  `messageId`** — The WS protocol for `RegisterClientTools` has no `messageId`
  field, so the ack was routed via the "single pending request" fallback and
  could misroute if another request was in-flight. Now uses a dedicated
  `register_tools_ack` oneshot channel in the dispatcher.

- **`embed()` HTTP status not checked before deserialization** — Non-2xx
  responses were deserialized as `EmbedResponse`, producing confusing
  serialization errors. Now checks status first and returns `Error::Api` with
  the status code and response body.

## [0.11.0] - 2026-02-08

### Added

- **Chat Models API** — Query available AI models across providers:
  `get_chat_models()` retrieves all available chat models;
  `get_chat_model(provider)` retrieves models for a specific provider. Available
  in all client languages.

- **User Functions API** — Reusable function sequences with lifecycle
  management: `save_user_function()`, `get_user_function()`,
  `list_user_functions()`, `update_user_function()`, `delete_user_function()`.
  Available in all client languages.

- **Collection utilities** — `collection_exists()` and `count_documents()` added
  to all client libraries.

- **`bypass_cache` on request parameters** — New option to bypass the read cache
  on find and query requests, forcing a fresh read from storage.

## [0.10.0] - 2026-01-27

### Added

- **TypeScript direct value return** — TypeScript client now returns field
  values directly instead of in a typed wrapper, matching server semantics.

- **KV precision examples** — New `client_kv_precision` examples demonstrating
  float vs decimal precision in KV operations across all languages.

- **Array response helpers** — New helper utilities for extracting array values
  from ekoDB responses.

### Changed

- **Breaking**: `kv_get()` return value semantics updated — Returns the value
  directly (`{"value": <data>}`) instead of a wrapped format. The `output_field`
  parameter has been removed.

## [0.9.0] - 2026-01-27

### Added

- **Field Projection** — `select_fields` and `exclude_fields` on query builder
  and find methods across all client languages. Control which fields are
  returned in query results.

- **KV Batch Operations** — `kv_batch_get()`, `kv_batch_set()`,
  `kv_batch_delete()` for efficient multi-key access in single requests.

- **StageSWR (Stale-While-Revalidate)** — New function stage for external API
  caching with automatic KV cache check → HTTP request → KV cache set workflow.
  Supports parameter substitution and configurable TTL.

- **ScriptCondition types** — Recursive condition system for function control
  flow: `ConditionHasRecords`, `ConditionFieldExists`, `ConditionFieldEquals`,
  `ConditionCountEquals`, `ConditionCountGreaterThan`, `ConditionCountLessThan`,
  `ConditionAnd`, `ConditionOr`, `ConditionNot`.

- **Query serialization improvements** — Enhanced query builder serialization
  for more reliable cross-language compatibility.

### Changed

- **Breaking**: `ScriptCondition` JSON serialization now uses adjacently-tagged
  format to match the Rust server's serde format.

### Fixed

- Collection, KV, and HTTP request data parameter consistency across all client
  languages.
- SWR client pattern now correctly uses `FieldExists` instead of `HasRecords`.
- WebSocket: use `CallFunction` parameter filter; add wait to check message.

## [0.8.0] - 2026-01-06

### Added

#### Core Features

- **Convenience methods** across all client libraries (Rust, TypeScript,
  JavaScript, Python, Kotlin, Go):
  - `upsert()` - Insert or update with automatic fallback (atomic
    insert-or-update semantics)
  - `findOne()` - Find single record by field value
  - `exists()` - Efficient existence check without fetching full record
  - `paginate()` - Simplified pagination with page/pageSize parameters
  - `textSearch()` - Full-text search helper (where supported)

#### API Improvements

- **Options structs** for cleaner method signatures:
  - `InsertOptions` - ttl, bypass_ripple, transaction_id, bypass_cache
  - `UpdateOptions` - bypass_ripple, transaction_id, bypass_cache
  - `UpsertOptions` - bypass_ripple, transaction_id
  - `DeleteOptions` - bypass_ripple, transaction_id
  - `FindOptions` - bypass_cache, transaction_id
- Builder pattern for all options structs

#### Examples

- **New bypass_ripple examples** demonstrating ripple control in multi-node
  deployments (all languages)
- **New convenience methods examples** showcasing ergonomic API helpers (all
  languages)
- **Enhanced schema examples** with proper error handling for existing schemas

#### Testing & Quality

- Comprehensive unit tests for all convenience methods (227+ new tests)
- Test coverage for options builders and edge cases
- Integration test suite improvements across all languages

### Fixed

- **Schema example error handling** in TypeScript/JavaScript:
  - Previously crashed with exit code 1 when schema already exists
  - Now logs warning and continues execution (matching Go behavior)
  - Prevents test suite failures on repeated runs
- Error handling consistency across all client implementations

### Changed

- Updated examples to use new convenience methods where appropriate
- Improved error messages and documentation
- Enhanced type safety with stricter option types

## [0.7.1] - 2026-01-03

### Fixed

- Kotlin client: JsonElement type handling for JsonObject, JsonArray,
  JsonPrimitive, and JsonNull
- Kotlin client: Record and Query serialization improvements
- Error handling messaging improvements
- Gradle wrapper and CI configuration issues
- Rust toolchain action naming
- Naming conventions standardization
- Kotlin version mismatch resolution

### Changed

- Updated dependencies:
  - tokio-tungstenite: 0.21.0 → 0.28.0
  - log: 0.4.28 → 0.4.29
  - rmp-serde: 1.3.0 → 1.3.1
  - mockito: 1.7.0 → 1.7.1
  - @msgpack/msgpack (TypeScript)
  - serde_json: 1.0.145 → 1.0.148
  - kotlinx-coroutines-core and kotlinx-coroutines-test
  - golang.org/x/net
  - ktor-client-core
- Re-ran test examples with updated configurations

## [0.7.0] - 2026-01-03

### Added

- Dependabot configuration for automated dependency management

### Fixed

- Utility function doc-tests
- Client transaction examples
- Document TTL examples

## [0.6.1] - 2026-01-02

### Added

- Type-specific getValue helpers for all client libraries
- getStringValue, getIntValue, getBoolValue, etc. utility functions

### Changed

- Python client: PyO3 upgrade from 0.20 to 0.27
- Re-ran examples with updated type utilities

### Fixed

- Code scanning workflow permissions

## [0.6.0] - 2025-12-31

### Added

- Functions and Scripts support across all clients
- Function tags and versioning (now optional)
- Chat completions examples
- Show function example

### Changed

- Re-ran all examples with Functions support
- Updated examples to demonstrate new functionality

### Fixed

- Python publish scripts

## [0.5.0] - 2025-12-21

### Added

- Self-improving RAG (Retrieval-Augmented Generation) examples
- Enhanced tag examples and documentation

### Changed

- Updated example execution locations and paths
- Improved example list validation

## [0.4.0] - 2025-12-10

### Added

- **Functions and Scripts** - Complete implementation across all client
  libraries
- Transaction support with examples
- Dynamic examples output
- Restore deleted records functionality
- Multiple function and script examples:
  - Basic function operations
  - Function composition
  - Complete CRUD functions
  - Advanced function patterns

### Changed

- FieldType JSON serialization (now uses fromValue)

## [0.3.0] - 2025-11-05

### Added

- **MessagePack serialization** support for binary data transfer
- **Gzip compression** for reduced bandwidth usage
- **Kotlin client library** with full feature parity
  - Maven publishing support
  - Comprehensive examples
  - Coroutine-based async API

### Changed

- Updated all clients to support MessagePack + Gzip
- Enhanced test examples with compression benchmarks
- Updated dependencies across all packages

### Fixed

- Kotlin publishing scripts

## [0.2.1] - 2025-10-14

### Changed

- Updated README with correct package locations
- Documentation improvements

## [0.2.0] - 2025-10-14

### Fixed

- Updated links to Go repository
- Repository reference corrections

## [0.1.8] - 2025-10-14

### Fixed

- Version bumping script now correctly updates ekodb_client dependency in Python
  client
- Dependency synchronization between Rust and Python packages

## [0.1.7] - 2025-10-14

### Added

- Initial multi-language client library release
- Rust client (ekodb_client)
- TypeScript/JavaScript client (@ekodb/ekodb-client)
- Python client (ekodb-client-py with PyO3 bindings)
- Go client (ekodb-client-go)
- Core CRUD operations: insert, find, update, delete, batch operations
- Query builder with filtering, sorting, pagination
- WebSocket support for real-time updates
- Schema management
- Collection management
- Full-text search capabilities
- Vector search support
- Authentication and token management
- Automatic retry with exponential backoff
- Comprehensive examples for all operations
- Type-safe APIs with strong typing
- Error handling with detailed error types
