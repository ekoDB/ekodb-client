# Client Library Parity Matrix

**Last Updated:** November 29, 2026

**Published client version:** See the
[latest release](https://github.com/ekoDB/ekodb-client/releases/latest). The
changes under `[Unreleased]` are on the current development branches. Go is
maintained in the separate `ekodb-client-go` repository.

> Renamed from `MISSING_FEATURES.md` (April 28, 2026) to reflect the current
> intent: a parity tracker, not a missing-features checklist. Inbound links from
> `AUDIT_*.md` files are historical snapshots and intentionally left pointing at
> the old path. A duplicate companion checklist was removed in the same pass
> because it had fallen behind this canonical matrix.

## Status: Core and stored-function contract parity

### SSE subscription cancellation (unreleased)

Stopping an SSE subscription ends its reader and closes the HTTP stream at once,
including while the stream is idle or carries only events the caller never sees
(schema changes, heartbeats). Cancelling while the subscription is still being
opened abandons the request. No server API change is required. After Rust's
`Receiver::close`, events already in the channel are still returned before
`None`; Python's `close()` discards them, and every `recv()` after it returns
`None`.

| SDK        | Cancellation path                                                         | Tests / behavior evidence                                                                                                               |
| ---------- | ------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| TypeScript | `AbortSignal` or public `EventStream.close()` (idempotent)                | `ekodb-client-ts/src/sse-cancellation.test.ts`: pre-connect, idle and mid-stream abort, real HTTP disconnect, repeated close, EOF/error |
| Rust       | Drop the receiver, or `Receiver::close`; during setup, drop the future    | `ekodb_client/tests/sse_cancellation.rs`: synthetic event stream on a local socket verifying immediate server-side connection close     |
| Python     | `SubscriptionReceiver.close()` (repeatable), `async with`, or drop; setup | `ekodb-client-py/tests/test_sse_cancellation.py`: synthetic event stream verifying immediate close and undelivered-event discard        |
| Kotlin     | Cancel the coroutine collecting the cold `Flow`                           | Scoped `prepareGet(...).execute` and suspending channel reads provide cancellation; dedicated idle-cancellation test not yet added      |
| Go         | Cancel caller `context.Context` (`ekodb-client-go#153` / `#154`)          | Backpressured and idle/partial HTTP reads unblock and close both channels without requiring consumer drain                              |

### Redirects are not followed (unreleased)

No SDK follows a redirect: not the token exchange, whose body is the API key,
and no other request or WebSocket upgrade. A 3xx answer is an error carrying the
status, the target without user information, query or fragment (an admin
client's refusal names the target's origin only) and the reason
`redirects are not followed; use an address the server answers without a redirect`,
and it is not retried. The redirect policy option of 0.35.0 is removed. A
browser hides a redirect's status and target, so TypeScript reports status 0
there. `health()` returns the refusal of a redirected probe in each SDK;
`health_status` / `healthStatus` does not raise and reports that server as not
reachable. TypeScript also refuses an answer a replaced `fetch` brings back from
a redirect it followed, when the answer reports `redirected` or another `url`;
it cannot un-send the first request. A Kotlin caller who turns redirect
following on in the HTTP engine itself, below Ktor, is outside this, as is a
caller's own plugin that sends a failed request again. Each row is tested
against local mock servers on ephemeral ports.

| SDK                   | Error                                                 | Tests                                     |
| --------------------- | ----------------------------------------------------- | ----------------------------------------- |
| Rust                  | `Error::Api`                                          | `ekodb_client/tests/redirects.rs`         |
| Python                | `ApiError` (`AdminClient`: `RuntimeError`)            | `ekodb-client-py/tests/test_redirects.py` |
| TypeScript/JavaScript | `EkoDBApiError` (status 0 in a browser)               | `ekodb-client-ts/src/redirects.test.ts`   |
| Kotlin                | `EkoDBHttpException` (admin: `IllegalStateException`) | `RedirectTest.kt`                         |
| Go                    | in `ekodb-client-go`, in a separate pull request      |                                           |

### Cached token (unreleased)

Each SDK reads the token it holds, or nothing, without contacting the server.
The token is returned as cached, even when it is about to expire or has expired.
The Go accessor ships in a separate pull request in `ekodb-client-go`.

| SDK                   | Accessor                                            | After a failed refresh                   | Tests                                     |
| --------------------- | --------------------------------------------------- | ---------------------------------------- | ----------------------------------------- |
| Rust                  | `Client::cached_token`, `AuthManager::cached_token` | none after `refresh_token`, which clears | `ekodb_client/tests/redirects.rs`         |
| Python                | `await client.cached_token()`                       | none after `refresh_token`, which clears | `ekodb-client-py/tests/test_redirects.py` |
| TypeScript/JavaScript | `getCachedToken()`                                  | the old token, until `clearTokenCache`   | `ekodb-client-ts/src/redirects.test.ts`   |
| Kotlin                | `getCachedToken()`                                  | none after `refreshToken`, which clears  | `RedirectTest.kt`                         |

### Token source (unreleased)

A client takes exactly one credential: an API key, or a caller-supplied source
of tokens. With a source it never requests `/api/auth/token`. It asks the source
when it has no token, when the cached one is within 60 seconds of its `exp`
claim (a token with no readable `exp` is kept for one hour), and once after a
401 to a request, a stream open or a WebSocket upgrade, which is then sent once
more. A second 401 is returned, and requests rejected together share one new
token; a source that returns the rejected token again is asked again, at most
once for each of them. A source that fails or gives no token fails the call:
nothing is sent, there is no fallback, and a token the server refused is not
kept. Tokens stay out of errors and logs. A client with an API key behaves as
before. Admin clients take an API key only. Each row is tested against local
servers on ephemeral ports.

| SDK                   | Option                                           | A source that gives no token     | Tests                                        |
| --------------------- | ------------------------------------------------ | -------------------------------- | -------------------------------------------- |
| Rust                  | `ClientBuilder::token_source`                    | `Error::Authentication`          | `ekodb_client/tests/token_source.rs`         |
| Python                | `Client.new(..., token_source=callable)`         | the call raises                  | `ekodb-client-py/tests/test_token_source.py` |
| TypeScript/JavaScript | `tokenSource` in `ClientConfig`                  | the call rejects with an `Error` | `ekodb-client-ts/src/token-source.test.ts`   |
| Kotlin                | `EkoDBClient.Builder.tokenSource`                | `TokenSourceException`           | `TokenSourceTest.kt`                         |
| Go                    | in `ekodb-client-go`, in a separate pull request |                                  |                                              |

### Stored-function parameter metadata (unreleased)

Parameter definitions carry `required`, `default`, and `description`. A raw HTTP
definition must not add `type` or `param_type` metadata. The direct Rust,
Python, JavaScript and Go pagination examples use the same supported fields and
assert default and explicit pages, including row order.

| SDK                   | Parameter implementation and transport                                                                                                                                                                                                               |
| --------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust                  | `ParameterDefinition` exposes the supported fields; typed save and update serialize that model.                                                                                                                                                      |
| Python                | Save and update dictionaries are converted through Rust's parameter model by the compiled binding.                                                                                                                                                   |
| TypeScript/JavaScript | The compatibility `param_type` property is stripped by `functionRequestBody` on save and update.                                                                                                                                                     |
| Kotlin                | The deprecated `paramType` constructor property is transient; raw JSON save/update remove only parameter-level `param_type`. HTTP boundary tests assert whole requests and preserve zero, explicit null, omitted defaults and nested payload fields. |
| Go                    | `ParameterDefinition` exposes the supported fields and the public save/update methods marshal the typed model.                                                                                                                                       |

The matching live example suite is the integration check; offline parity and
compilation remain separate checks. Live verification results are recorded on
the change's PR rather than captured in repository example transcripts.

### Convenience-example fixture isolation (unreleased)

The Rust convenience example uses fresh collection and record identities for
each run. It checks insert-path ID preservation, update read-back, the exact
record count and page sizes, then verifies collection absence after cleanup. Go
already uses a fresh insert-path ID, TypeScript and Kotlin use per-run
collections, and Python inserts records with generated IDs. Their public upsert
transport paths were inspected; this example correction changes no SDK API.

### AI example model and cost maintenance (unreleased)

All five SDK example sets explicitly select GPT-6 Luna for plain chat and raw
completions, and GPT-5.6 Luna for the WebSocket client-tool scenario.
Chat-session and stored Chat-stage requests carry a 1,024-token completion
limit; raw completions retain their existing 256/512/64-token limits. Custom
sampling temperatures are omitted. Agent CRUD examples store the model choice
without running an agent. The Go examples consume the released sibling Go SDK;
no Go SDK source or version changes are required.

| SDK                   | Example request path                                                            | Session / stored-stage limit                                                       |
| --------------------- | ------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| Rust                  | Typed chat-session builder and stored Chat variant; raw HTTP WebSocket setup    | `max_tokens(1024)` or `Some(1024)`; raw session JSON carries `max_tokens`          |
| Python                | Compiled chat-session/branch/raw-completion binding; Python stored-stage helper | `max_tokens=1024`; remove the helper's default temperature before saving           |
| TypeScript/JavaScript | Public chat-session/raw-completion client and Stage helper                      | `max_tokens: 1024`; optional Chat temperature omitted                              |
| Kotlin                | Public JSON chat-session client, typed Chat stage and raw completion            | Session JSON and Chat-stage `max_tokens` set to 1024; nullable temperature omitted |
| Go                    | Released typed session/raw-completion requests and public Chat-stage data map   | `MaxTokens` or stage data `max_tokens` set to 1024; nil temperature                |

These are request-side limits; live provider enforcement, visible output under
reasoning budgets and total billing remain unverified by offline checks. See
[AI example costs](examples/README.md#ai-example-costs).

Matching AI-function examples load their articles before the Embed stage. The Go
example now uses `FindAll` followed by embedding `content`, and verifies chat
text, the expected article count and nonempty vectors. This fixes its former
zero-record embedding pipeline and unconditional success report; no Go SDK API
change is required.

### Security dependency maintenance (unreleased)

The TypeScript/JavaScript SDK and both npm example manifests require `ws` 8.23.0
or newer within major 8. Their lockfiles select the patched release; this
changes dependency minimums only. Rust, Python, Kotlin and Go dependency graphs
and public wire contracts are unchanged by this npm correction.

| SDK                   | Transport dependency surface                    | Maintenance scope                                                                                                                                                                                          |
| --------------------- | ----------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust                  | reqwest and tokio-tungstenite with rustls       | Root and Rust-example lockfiles include rustls 0.23.48, rustls-webpki 0.103.16, webpki-roots 1.0.10 or newer, and Tokio 1.53.3 or newer.                                                                   |
| Python                | PyO3 extension wrapping the Rust client         | The binding's separate Cargo lockfile carries the same patches. Example dependency floors preserve Python 3.10 support. Rebuild native wheels to update embedded TLS dependencies.                         |
| TypeScript/JavaScript | Node fetch and `ws`                             | Existing npm dependency graph retained; CI uses patched Node 24.22.1 LTS.                                                                                                                                  |
| Kotlin                | Ktor Java engine on the JVM                     | JVM TLS and trust-store maintenance remain an application responsibility.                                                                                                                                  |
| Go                    | Standard-library HTTP/TLS and Gorilla WebSocket | Go examples declare SDK v0.31.1 through the sibling checkout. The SDK and examples require Go 1.27.3 or newer for GO-2026-6809. Go module verification remains separate from the four-language suite here. |

This maintenance changes dependency resolutions and minimums without changing
the public API or wire contract. Offline tests exercise existing HTTP/WebSocket
fixtures; they do not prove production certificate-store or deployment state.

The Rust SDK and direct Rust examples require `url` 2.5.9 or newer. All three
Cargo lockfiles select that patch; root and Python lockfiles also retain
`rustix` 1.1.6 entries. Python receives the URL correction through its compiled
Rust binding and requires rebuilt wheels. TypeScript, Kotlin and Go retain their
existing dependencies and transport behavior for this correction.

The core parity baseline below was verified at v0.21.0. Search API coverage was
updated through v0.26.4; the current stored-function and example-parity work is
documented below. Language-specific differences are noted separately.

> The v0.21.0 parity pass closed a set of per-client method gaps. Newly brought
> to parity:
>
> - **`kv_clear`** — now on Rust, Python, TypeScript, Kotlin, and Go.
> - **`find_by_id_with_projection`** — added to Rust and Python (already in
>   TypeScript, Kotlin, Go).
> - **WebSocket `cancelChat`** — added to TypeScript, Kotlin, and Python
>   (already in Rust and Go).
> - **`list_user_collections`** — now on all five clients: Python, TypeScript,
>   Kotlin, and Go (`ListUserCollections`, passing `exclude_internal=true`);
>   already in Rust.
> - **Python WebSocket `ws_batch_update`** — added (WS find-all is already
>   provided by the existing `find_all`, so no `ws_find_all` alias was added).
> - **WebSocket `unsubscribe`** — added to Rust, Python (`ws_unsubscribe`), and
>   Kotlin (already in TypeScript and Go). All five clients now send the
>   server-side `Unsubscribe` frame (`{type, messageId, payload.collection}`) in
>   addition to tearing down the local subscription, so subscriptions are
>   stopped explicitly rather than only on receiver drop / connection close.
> - **WebSocket msgpack binary transport** — all five clients now perform the
>   additive `Hello`/`Welcome` handshake and transparently switch to binary
>   msgpack frames when the server welcomes it (else stay JSON text). Internal,
>   back-compatible, no public API change.
> - **`extract_record_id`** — added to Python (already in Rust, TypeScript, Go,
>   Kotlin), so all five resolve a record's id by alias → `id` → `_id`.
> - **WebSocket `close()`** — added to Python (already in Rust, TypeScript, Go,
>   Kotlin) for deterministic teardown.
> - **Schema cache** — now first-class in Python (`Client.new(schema_cache=…)`)
>   and Kotlin (`Builder.schemaCache(…)`), each auto-wiring the cache into the
>   WebSocket client; matches the enable-then-auto-wire ergonomics of Rust/Go.
> - **`refresh_token`** — added to Go as public `RefreshToken` (already in Rust,
>   TypeScript, Python, Kotlin), so all five expose an eager token refresh.
>
> Note: the query-builder `regex()` filter has been removed from all clients
> until server-side regex filtering is available (tracked internally). Use
> `contains` / `startsWith` / `endsWith` instead.

All core features are implemented across all client libraries (Rust, Python,
TypeScript, Go, Kotlin). This includes:

- `upsert` preserves the caller-supplied ID on a miss in Rust, Python,
  TypeScript, Kotlin, and Go. The ID argument wins over a conflicting record
  field. Every client performs a read followed by a write, so concurrent upserts
  still need coordination.

- Core CRUD, batch operations, transactions
- Search (text, vector, hybrid), KV store, document TTL
- Chat sessions, models, streaming, branching, merging
- User Functions, Scripts, Query Builder, Schema Builder
- Goals, Tasks, Agents (full lifecycle)
- Schedule management (CRUD + pause/resume + immediate trigger)
- KV document linking
- WebSocket: full CRUD parity (14 methods), subscriptions, chat streaming
- SSE subscriptions (for clients behind reverse proxies that block WS)
- Schema cache (in-memory LRU with TTL, realtime invalidation via SchemaChanged)
- `extractRecordId()` / `ExtractRecordID()` with custom `primary_key_alias`
  support
- Utility functions, field builders, value extractors
- Crypto stages: HMAC sign/verify, AES-256-GCM encrypt/decrypt, UUID v4, TOTP
  generate/verify, Base64/Hex encode/decode, Slugify (v0.18.0)
- Concurrency stages: IdempotencyClaim (SETNX + TTL), RateLimit (fixed-window
  via atomic increment), LockAcquire/Release (token-fenced)

**Admin-only endpoints intentionally excluded from clients:** `explain_query`
and the three search-index explain helpers (`explain_text_search`,
`explain_vector_search`, `explain_hybrid_search`). These live on the server-side
admin surface. Query index management is also admin-only, and the clients expose
it to admin keys (see section 1 below).

**Atomic KV primitives intentionally not exposed as direct client methods:**
`kv_increment` and `kv_set_if_absent` exist on the server but are reachable only
through stored-function concurrency stages (`IdempotencyClaim`, `RateLimit`,
`LockAcquire`). The stage path bundles TTL, fence-token, and idempotent-retry
semantics that direct client access would lose. Revisit if a customer asks.

## Search API

- Text, vector, and hybrid search — Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅
  | JavaScript ✅ | Kotlin ✅
- Kotlin provides `SearchQuery`, `SearchQueryBuilder`,
  `SearchResult`/`SearchResponse`, and typed `search` overloads. The request
  model covers the Rust/TypeScript search fields, including metadata filters,
  named vector fields, projections, and custom hybrid weights.
- Rust, Python, TypeScript, Kotlin, and Go expose optional HNSW `ef_search` on
  both vector search requests and vector index configuration. A request value
  overrides the index default; omission leaves the server's choice in effect.
- Rust, Python, TypeScript, Kotlin, and Go expose an optional vector index
  `dimension`, the vector length the index enforces from the first write. It is
  omitted when unset; the server refuses a non-positive value.
- Kotlin raw JSON search and record-list helpers remain available. Typed results
  expose scores, matched fields, totals, and optional execution time.
- Search uses JSON HTTP transport in Rust, TypeScript, and Kotlin, including
  when Kotlin's experimental MessagePack format is selected.

**Known API differences:** Rust emits unset cache flags and limit as null;
TypeScript and Kotlin omit them. Kotlin and TypeScript hybrid helpers leave
weights unset, while Rust's helper sets 0.5/0.5. Kotlin reuses the existing
`QueryBuilder` filter representation. Dynamic record fields are preserved;
unknown response-envelope fields require Kotlin's raw search overload.

Shared fixtures in `test-fixtures/search-requests.json` verify four complete
Rust/TypeScript/Kotlin request shapes. The Kotlin search example also passed a
live integration smoke test during
[#208](https://github.com/ekoDB/ekodb-client/pull/208#issuecomment-5580501554);
ranking, index selection, and ANN recall are not covered by those checks. See
[Testing Commands](COMMANDS.md#search-and-schema-compatibility).

### Kotlin API Differences and Follow-ups

- HTTP search uses the full `SearchQuery` model. WebSocket text search and
  stored-function search stages have separate request contracts.
- Kotlin's search model stores `fields` and `weights` as strings; its builder
  accepts lists/maps and normalizes them. Alternate JSON representations can be
  sent through raw search. Typed decoding requires `matched_fields`, while
  execution time is optional.
- Chat operations, transaction status, and WebSocket responses still expose raw
  JSON in parts of the Kotlin API. Typed search does not imply identical
  response modeling across every client operation.
- The existing query builder uses `JsonElement` filters and dynamic inputs.
  Vector-index algorithm and metric options remain strings in Kotlin.

## Chat Models API

- `getChatModels()` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅ | JavaScript
  ✅ | Kotlin ✅ (incl. `gemini` and the per-provider `providers` status map;
  Kotlin's typed form is `chatModels()`, beside the raw `getChatModels()`)
- `getChatModel(name)` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅ |
  JavaScript ✅ | Kotlin ✅
- `getChatMessage(chatId, msgId)` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅
  | JavaScript ✅ | Kotlin ✅

Kotlin's `FieldSearchOptions.field` serializes as `field_name`, matching the
server contract. The Kotlin property name is unchanged.

## User Functions API

- `saveUserFunction()` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅ |
  JavaScript ✅ | Kotlin ✅
- `getUserFunction()` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅ | JavaScript
  ✅ | Kotlin ✅
- `listUserFunctions()` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅ |
  JavaScript ✅ | Kotlin ✅
- `updateUserFunction()` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅ |
  JavaScript ✅ | Kotlin ✅
- `deleteUserFunction()` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅ |
  JavaScript ✅ | Kotlin ✅

### Stored-function wire contract

- The five SDK implementations preserve `transaction_config`; omitting its
  isolation level uses the server default.
- Rust, Python, TypeScript, and Kotlin share a generated 67-stage fixture that
  covers every modeled stage and field. It includes typed query-expression
  filters, field-comparison conditions, the complete group-operation set, and
  the current mutation/search/HTTP stage shapes.
- The Go client models the same server contract in its separate repository and
  its public examples compile against that checkout through a configurable
  worktree path.
- `scripts/check-example-parity.py` enforces the same client-example scenario
  set across Rust, Python, Go, TypeScript, and Kotlin. JavaScript executes the
  compiled TypeScript set because both languages use the same npm SDK.

## Batch Write Results

Batch insert, update and delete return the rows the server wrote and the rows it
refused, each refused row with the server's reason. A refused row is never
reported as written.

- Rust ✅ (`BatchResult`: `successful`, `failed`) | Python ✅ (dict:
  `successful`, `failed`) | TypeScript ✅ (`BatchOperationResult`) | JavaScript
  ✅ (same as TypeScript) | Kotlin ✅ (`BatchResult`)
- Go ❌ (returns only the written rows; tracked in ekoDB/ekodb-client-go#150)

## Collection Operations

- `collectionExists()` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅ |
  JavaScript ✅ | Kotlin ✅
  - Returns `false` only when the server answered and the collection is absent.
    Every other failure is an error in every SDK (ekoDB/ekodb-client#491).
  - Lists the deployment's collections, so each call is proportional to their
    number. The server's single-collection route answers 404 for any failure
    while loading the schema, so a 404 cannot prove absence and is not used.
- `countDocuments()` - Rust ✅ | Go ✅ | Python ✅ | TypeScript ✅ | JavaScript
  ✅ | Kotlin ✅

**Exact document count (unreleased, #405):** every SDK counts with
`POST /api/count/{collection}` (ekoDB server 0.84.0 or later) and returns the
server's `count`, so a collection larger than one page of records is counted
exactly. The body is `{}` to count everything or
`{"filter": <query expression>}` to count matches. A 404 from an older server is
reported as an error with the message
`count requires ekoDB server 0.84.0 or later (POST /api/count is not available on this server)`;
no SDK falls back to counting a page of records. Every other failure keeps each
SDK's typed HTTP error.

| SDK        | Count everything                      | Count matches                                | Older server (404)                     |
| ---------- | ------------------------------------- | -------------------------------------------- | -------------------------------------- |
| Rust       | `count_documents(c) -> Result<usize>` | `count_documents_where(c, filter: Value)`    | `Error::Api { code: 404, message }`    |
| Python     | `count_documents(c) -> int`           | `count_documents(c, filter=dict)`            | `ApiError`, `status` 404               |
| TypeScript | `countDocuments(c): Promise<number>`  | `countDocuments(c, filter: QueryExpression)` | `EkoDBApiError`, `status` 404          |
| Kotlin     | `countDocuments(c): Long`, `count(c)` | `countDocuments(c, filter: JsonElement)`     | `EkoDBHttpException`, `statusCode` 404 |
| Go         | `CountDocuments(c) (int, error)`      | `CountDocumentsWhere(c, filter interface{})` | `*HTTPError`, `StatusCode` 404         |

### Schema Compatibility

Schema field types are case-sensitive. Server 0.72.2 accepts both `Vector` and
`Array` with a vector index; lowercase `vector`, `string`, `integer`, and
`boolean` are rejected. Index configuration uses lowercase `type: "vector"`.
Python, Go, and TypeScript schema examples use `Array`; Kotlin's schema example
uses canonical scalar types.

**Kotlin (unreleased):** `FieldTypeSchemaBuilder` normalizes known type names to
server casing, retaining canonical inputs and unknown types. Regression tests
cover the accepted schema types. Python's builder still passes type strings
through, so callers must use canonical names despite its lowercase documentation
examples.

**Vector record values:** Rust and Kotlin `FieldType.vector`, TypeScript
`Field.vector`, and Python `field_vector` emit the server-accepted type/value
envelope, distinct from ordinary arrays. The Rust golden test exercises its
vector helper directly. The Kotlin live contract verifies insertion, named-field
cosine search, one Boolean filter, upsert visibility, and cleanup; it does not
establish broad prefilter or ANN semantics. Earlier schema-only validation did
not test record insertion. See
[contract commands and evidence](COMMANDS.md#search-and-schema-compatibility).

**HTTP errors carry the status (unreleased):** every SDK lets a caller branch on
the HTTP status of an error answer without parsing a message.

| SDK        | Error type and status field                                           | Rate limit (429)                                        |
| ---------- | --------------------------------------------------------------------- | ------------------------------------------------------- |
| Rust       | `Error::Api { code, message }` (and `NotFound`, `ServiceUnavailable`) | `Error::RateLimit { retry_after_secs }`                 |
| Python     | `ApiError` (a `RuntimeError`): `status`, `message`                    | `RateLimitError`: `retry_after_secs`, `status` 429      |
| TypeScript | `EkoDBApiError`: `status`, `body`                                     | `RateLimitError` (an `EkoDBApiError`): `retryAfterSecs` |
| Kotlin     | `EkoDBHttpException`: `statusCode`, `responseBody`                    | `EkoDBHttpException` with `statusCode` 429              |
| Go         | `HTTPError`: `StatusCode` (`errors.As`)                               | `RateLimitError`                                        |

See the [Kotlin error-handling guide](ekodb-client-kt/README.md#error-handling).

**Transaction errors carry the server's `retryable` flag (unreleased, #406):**
every SDK reports a failed call on an existing transaction (commit, rollback,
create savepoint, rollback to savepoint, release savepoint) with its status, the
server's `error` text and the server's `retryable` flag, and never re-sends the
call (only a 401 is sent again after a token refresh). `retryable == true` means
begin a new transaction and run the work again. Begin and status keep each SDK's
normal retry policy and error types: a refused begin started no transaction, and
a status read changes nothing.

| SDK        | Error type: status, message, flag                                                                    |
| ---------- | ---------------------------------------------------------------------------------------------------- |
| Rust       | `Error::Transaction { code, message, retryable }`                                                    |
| Python     | `ApiError`: `status`, `message`, `retryable`                                                         |
| TypeScript | `EkoDBApiError`: `status`, `message`, `retryable`                                                    |
| Kotlin     | `EkoDBHttpException`: `statusCode`, `message`, `retryable`                                           |
| Go         | `HTTPError`: `StatusCode`, `Message`, `Retryable` (`errors.As`), in ekoDB/ekodb-client-go#123 (open) |

**Collection restore counts (unreleased):** restoring a whole collection reports
two counts that can differ: tombstones cleared and records actually recovered
(absent on servers before 0.72.7). The existing restore method in every SDK
keeps returning the cleared count (TypeScript as `clearedCount`, with the
deprecated `recordsRestored` carrying the same value). The new method returns
both:

| SDK        | Method                      | Returns                                                                                                |
| ---------- | --------------------------- | ------------------------------------------------------------------------------------------------------ |
| Rust       | `restore_collection_counts` | `RestoreCollectionResult { cleared_count, records_restored: Option }`                                  |
| Python     | `restore_collection_counts` | `dict` with `cleared_count` and `records_restored` (or `None`)                                         |
| TypeScript | `restoreCollectionCounts`   | `{ clearedCount, recordsRestored: number \| null }`                                                    |
| Kotlin     | `restoreCollectionCounts`   | `RestoreCollectionResult(clearedCount, recordsRestored: Long?)`                                        |
| Go         | `RestoreCollectionCounts`   | `*RestoreCollectionResult{ClearedCount, RecordsRestored *int}`, in the paired `ekodb-client-go` change |

---

## Completed Implementations - January 2026

**Go Client:**

- GetChatModels(), GetChatModel(name) - Chat Models API
- CollectionExists(collection), CountDocuments(collection) - Collection
  utilities
- Unit tests: `client_test.go`
- Integration examples: `examples/go/client_chat_models.go`,
  `examples/go/client_collection_utils.go`

**Python Client:**

- get_chat_models(), get_chat_model(name), get_chat_message() - Chat Models API
- save_user_function(), get_user_function(), list_user_functions(),
  update_user_function(), delete_user_function() - User Functions API
- collection_exists(), count_documents() - Collection utilities
- Unit tests: `tests/test_chat_user_functions.py`
- Integration examples: `examples/python/client_chat_models.py`,
  `examples/python/client_user_functions.py`,
  `examples/python/client_collection_utils.py`

**TypeScript/JavaScript Client:**

- getChatModels(), getChatModel(name), getChatMessage() - Chat Models API
- saveUserFunction(), getUserFunction(), listUserFunctions(),
  updateUserFunction(), deleteUserFunction() - User Functions API
- collectionExists(), countDocuments() - Collection utilities
- Unit tests: `src/client.test.ts` (17 new tests)
- Integration examples: `examples/typescript/client_chat_models.ts`,
  `examples/typescript/client_user_functions.ts`,
  `examples/typescript/client_collection_utils.ts`

**Kotlin Client:**

- saveUserFunction(), getUserFunction(), listUserFunctions(),
  updateUserFunction(), deleteUserFunction() - User Functions API
- Unit tests: `EkoDBClientTest.kt` (6 new tests)

---

## Administrative Surface (intentionally excluded)

Search-index administration and query explain plans belong to server tooling
rather than the application SDKs. The endpoint inventory is retained here to
explain the boundary; the signatures in older revisions were proposals, not
shipped client methods. Query index management is a supported client surface for
admin keys (section 1).

---

## 1. Query Index Management

### Description

Query indexes optimize database queries by pre-building indexes on specific
fields. A query index is single-field or composite (several fields, in order),
Hash or BTree, and may be `unique`, which refuses a write that repeats an
existing combination of values. The three query index endpoints are admin-only,
so the clients need an API key with admin rights to use them. Query execution
plan analysis (`explain`) is not a client surface.

### Server Endpoints

```
POST   /api/query/{collection}/explain          - Explain query execution plan (not a client surface)
POST   /api/indexes/query/{collection}          - Create query index (fields, index_type, unique, sparse)
GET    /api/indexes/query/{collection}          - List all query indexes
DELETE /api/indexes/query/{collection}/{key}    - Delete a query index; a composite key is its fields joined with '+'
```

### Client status

| Language   | Create                       | List                 | Delete               | Status                                               |
| ---------- | ---------------------------- | -------------------- | -------------------- | ---------------------------------------------------- |
| Rust       | `Client::create_query_index` | `list_query_indexes` | `delete_query_index` | Implemented                                          |
| Python     | `create_query_index`         | `list_query_indexes` | `delete_query_index` | Implemented (PyO3 binding over Rust)                 |
| TypeScript | `createQueryIndex`           | `listQueryIndexes`   | `deleteQueryIndex`   | Implemented                                          |
| Kotlin     | `createQueryIndex`           | `listQueryIndexes`   | `deleteQueryIndex`   | Implemented                                          |
| Go         | —                            | —                    | —                    | Not yet implemented (ekodb-client-go ticket pending) |

A duplicate index, or a unique index over stored records that already repeat a
combination, is refused by the server with 409; the message names the values.
Validation (a blank label, no fields, an empty field name, or a field name
containing `+`) is refused in the client before any request is sent.

### Use Cases

- **Performance Optimization:** Create indexes on frequently queried fields
- **Query Analysis:** Understand query execution plans before running expensive
  queries
- **Index Management:** List and remove unused indexes to free resources

---

## 2. Search Index Management ⛔ (Admin-only — not for client library)

### Description

Search indexes enable full-text search and vector search capabilities. The
server supports creating text/vector indexes and explaining search execution
plans.

### Server Endpoints

```
POST /api/indexes/search/{collection}           - Create search index (text or vector)
POST /api/search/text/{collection}/explain      - Explain text search execution
POST /api/search/vector/{collection}/explain    - Explain vector search execution
POST /api/search/hybrid/{collection}/explain    - Explain hybrid search execution
```

### Client status

These methods are intentionally not exposed by the application clients. Normal
text, vector, and hybrid search operations remain available in every SDK; only
index administration and explain endpoints are excluded.

### Use Cases

- **Search Setup:** Dynamically create text/vector indexes for collections
- **Performance Tuning:** Analyze search query execution before running
- **Index Configuration:** Configure HNSW parameters, BM25 settings, etc.

---

## 3. KV Document Linking ✅ (Implemented March 2026 — uses regular auth)

### Description

Document linking allows KV store entries to reference collection documents,
creating relationships between KV cache data and persistent documents.

### Server Endpoints

```
GET    /api/kv/{key}/links                                  - Get all linked documents for key
POST   /api/kv/{key}/links/{collection}/{document_id}      - Create link. A body MUST be sent; its fields (keys/field_path/metadata) are all optional, so `{}` is valid
DELETE /api/kv/{key}/links/{collection}/{document_id}      - Remove link
```

### Current Client Methods

All five SDKs expose:

```typescript
// TypeScript/JavaScript
kvGetLinks(key: string): Promise<Record[]>
kvLink(key: string, collection: string, documentId: string, linkData?: LinkData): Promise<null>
kvUnlink(key: string, collection: string, documentId: string): Promise<null>
```

```go
// Go
KVGetLinks(key string) ([]map[string]interface{}, error)
KVLink(key, collection, documentId string) (map[string]interface{}, error)
KVUnlink(key, collection, documentId string) (map[string]interface{}, error)
```

```rust
// Rust
pub async fn kv_get_links(&self, key: &str) -> Result<serde_json::Value>
pub async fn kv_link(&self, key: &str, collection: &str, document_id: &str) -> Result<serde_json::Value>
pub async fn kv_unlink(&self, key: &str, collection: &str, document_id: &str) -> Result<serde_json::Value>
```

```python
# Python
await client.kv_get_links(key)
await client.kv_link(key, collection, document_id)
await client.kv_unlink(key, collection, document_id)
```

```kotlin
// Kotlin
suspend fun kvGetLinks(key: String): JsonArray
suspend fun kvLink(key: String, collection: String, documentId: String, linkData: JsonObject = buildJsonObject {}): JsonNull
suspend fun kvUnlink(key: String, collection: String, documentId: String): JsonNull
```

### Use Cases

- **Cache Relationships:** Link cached data to source documents
- **Invalidation:** Track which documents are referenced by cache keys
- **Consistency:** Maintain relationships between KV store and collections

---

## 4. Schedule Management (Cron Jobs) ✅

### Description

Schedules run saved functions on a cron schedule. Full CRUD and immediate
triggering are available on the server; these routes require admin
authentication.

### Server Endpoints

```
POST   /api/schedules                           - Create schedule
GET    /api/schedules                           - List all schedules
GET    /api/schedules/{id}                      - Get schedule details
PUT    /api/schedules/{id}                      - Update schedule
DELETE /api/schedules/{id}                      - Delete schedule
POST   /api/schedules/{id}/trigger              - Run a schedule now
GET    /api/schedules/stats                     - Schedule summary: {"active_schedules": N}

NOTE: there is no /pause or /resume endpoint. Pause and resume are a partial
update - PUT /api/schedules/{id} with {"enabled": false|true} - which is what
the client pauseSchedule/resumeSchedule helpers do. This file previously listed
POST .../pause and .../resume, and every client implemented them literally; all
of them 404'd. Keep this table matched to the server's actual route table.
```

### Client Methods

All languages expose:

- `createSchedule(config)` - Create cron job
- `listSchedules()` - List all schedules
- `getSchedule(id)` - Get schedule details
- `updateSchedule(id, config)` - Update schedule
- `deleteSchedule(id)` - Delete schedule
- `pauseSchedule(id)` - Pause execution
- `resumeSchedule(id)` - Resume execution
- `triggerSchedule(id)` - Run immediately
- `getScheduleStats()` - How many schedules the server is running
  (`get_schedule_stats` in Rust and Python, `GetScheduleStats` in Go; Go's is in
  the paired `ekodb-client-go` change, unreleased)

### Use Cases

- **Automated Tasks:** Run cleanup, aggregations, reports on schedule
- **Data Processing:** Periodic ETL jobs, batch processing
- **Maintenance:** Scheduled backups, cache warming

---

## 5. Advanced Schema Features ✅

### Description

Schema constraint management beyond basic collection operations. Record
validation is applied automatically by the server during writes; there is no
separate record-validation route.

### Server Endpoints

```
PUT /api/schemas/{collection}                   - Update schema constraints
```

### Client status

- `updateSchemaConstraints(collection, constraints)` is implemented in Rust,
  Python, TypeScript, Kotlin, and Go.
- Current servers replace a named field's constraints rather than merging them:
  each update must carry `unique`, `required` and `enums`, `max`, `min` and
  `regex` are cleared when omitted, and `default` and `field_type` change only
  when sent. Every SDK's docs say so, and the `client_schema` example in every
  language runs an update and reads it back.

### Use Cases

- **Data Quality:** Enforce strict validation rules
- **Migration Safety:** Validate data before schema changes
- **Compliance:** Ensure data meets regulatory requirements

---

## 6. WAL (Write-Ahead Log) Operations ⛔ (Admin-only)

### Description

The WAL is an internal persistence and replication mechanism, not an
application-client API.

### Server surface

`POST /api/replication/wal` receives peer WAL shipments on the internal/admin
replication surface. There are no public WAL health, rotation, or entry-listing
routes.

### Client status

Direct WAL controls are intentionally not exposed by the application clients.
Operational health and debugging stay in server-side tooling.

---

## Remaining Roadmap

KV document linking, schedule management (including trigger), and schema
constraint updates are implemented. Query/search index administration and WAL
operations remain deliberately outside the application SDK surface; future
server contract additions should be evaluated against that boundary.

---

## API-key administration

All five SDKs expose separate admin entry points for key lifecycle and
collection/KV permissions. A cached permission-route probe selects modern 0.80.0
resources (including pre-cap and prerelease servers) or legacy routes. Modern
targets are key ids or `me`; edits return before/after grants. Explicit legacy
collection updates retain their secret-targeted request and >=0.79.2 health
gate. Modern methods never send key values in permission URLs/bodies. The
historical fixtures remain in place; the synthetic
`test-fixtures/admin-contract-0.80.0.json` adds modern facet cases. Each SDK
must exercise public HTTP entry points, not just shared serializers. Matching
`client_admin` examples use disposable keys only when `EKODB_ADMIN_LIVE=1` and
verify registration/list ids, modern KV edits and cleanup. Live server evidence
is separate from fixture coverage: the current pre-cap modern server is the live
acceptance target, while legacy behavior is covered by offline contracts.

| SDK        | Entry point                              | Contract tests                                                                       | Example                                   |
| ---------- | ---------------------------------------- | ------------------------------------------------------------------------------------ | ----------------------------------------- |
| Rust       | `ekodb_client::admin::AdminClient`       | `ekodb_client/tests/admin_contract.rs`, `admin_permission_resources.rs`              | `examples/rust/examples/client_admin.rs`  |
| Python     | `ekodb_client.admin.AdminClient` (PyO3)  | `ekodb-client-py/tests/test_admin_contract.py`, `test_admin_permission_resources.py` | `examples/python/client_admin.py`         |
| TypeScript | `@ekodb/ekodb-client/admin`              | `admin.test.ts`, `admin-permission-resources.test.ts`                                | `examples/typescript/client_admin.ts`     |
| Kotlin     | `io.ekodb.client.admin.EkoDBAdminClient` | `AdminContractTest.kt`, `AdminPermissionResourcesTest.kt`                            | `examples/kotlin/examples/ClientAdmin.kt` |
| Go         | `ekodb.AdminClient` in `ekodb-client-go` | `admin_permission_parity_test.go`, `admin_key_permissions_test.go` in that module    | `examples/go/client_admin.go`             |

See [ADMIN.md](ekodb-client-ts/ADMIN.md) for the common contract and
language-specific READMEs for construction and request types. This table
describes this feature branch; release availability depends on the corresponding
SDK release.

### Bootstrap registration (unreleased)

A deployment with only its bootstrap admin key can register the first API key
through the SDK. `POST /api/auth/register` authenticates from the body's
`api_key` alone and ignores any bearer header, and the bootstrap key is a
registration credential that the token endpoint refuses. Each SDK's bootstrap
call therefore exchanges no token, sends no `Authorization` header, sends the
POST once with no retry, takes the same `CreateApiKeyRequest` as create, and
returns a redacted error that never carries the key or a response body. Errors
never echo the bootstrap key.

| SDK        | Entry point                                                               | Contract tests                                                                  | Example                                   |
| ---------- | ------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | ----------------------------------------- |
| Rust       | `AdminClient::register_bootstrap_api_key` (and `_with_timeout`)           | `ekodb_client/tests/admin_bootstrap_register.rs`                                | `examples/rust/examples/client_admin.rs`  |
| Python     | `ekodb_client.admin.AdminClient.register_bootstrap_api_key` (PyO3 static) | `ekodb-client-py/tests/test_admin_bootstrap_register.py`                        | `examples/python/client_admin.py`         |
| TypeScript | `registerBootstrapApiKey` from `@ekodb/ekodb-client/admin`                | `ekodb-client-ts/src/admin-bootstrap-register.test.ts`                          | `examples/typescript/client_admin.ts`     |
| Kotlin     | `EkoDBAdminClient.registerBootstrapApiKey` (companion)                    | `ekodb-client-kt/src/test/kotlin/io/ekodb/client/AdminBootstrapRegisterTest.kt` | `examples/kotlin/examples/ClientAdmin.kt` |
| Go         | `ekodb.RegisterBootstrapAPIKey` in `ekodb-client-go`                      | `admin_bootstrap_register_test.go` in that module                               | `examples/go/client_admin.go`             |

Live use sits behind `EKODB_ADMIN_LIVE=1` with `EKODB_BOOTSTRAP_ADMIN_KEY` set:
each example registers one disposable non-admin key with the bootstrap key,
checks it is neither admin nor either supplied key, and revokes it with the
owner admin key. The Go SDK lives in `ekodb-client-go`, so its example compiles
only once that SDK change is released.

### Permission-name validation and legacy health recovery

Rust, the compiled Python binding, TypeScript and Kotlin share
`test-fixtures/admin-permission-names.json`; Go vendors the identical fixture so
its module can test as a standalone clone. All five public collection/KV facet
operations reject empty names, `.` and `..`, Unicode Cc controls, and exactly
U+00AD, U+061C, U+180E, U+200B–U+200F, U+2028–U+202E, U+2060–U+2064,
U+2066–U+2069 and U+FEFF. Other format characters are accepted. Kotlin checks
Unicode code points rather than individual UTF-16 units. The same fixture drives
accepted HTTP requests and rejected requests that must never reach HTTP.

All five SDKs require well-formed Unicode facet names before HTTP. Rust uses
safe UTF-8 strings; compiled Python validates through PyO3 string extraction or
JSON parsing, TypeScript handles URI-encoding errors, Kotlin rejects unpaired
UTF-16 surrogates, and Go rejects invalid UTF-8. U+FFFD and supplementary
characters remain valid names, with language-specific boundary tests.

All five SDKs cache only successful, parseable stable legacy health versions.
Failed, malformed and prerelease reads can be retried; a valid unsupported
stable version remains cached and refused. HTTP/JSON failures propagate through
the existing sanitized error paths.

The matching Go changes are on the
[Go permission branch](https://github.com/ekoDB/ekodb-client-go/pull/113).
`TestAdminPermissionNamesMatchSharedContract` exercises all eight named facet
methods against the fixture, while `TestAdminLegacyHealthFailureRecovery` and
`TestAdminProbeRefreshFailureDoesNotSelectLegacy` pin retry behavior and prevent
wrapped token-refresh 404/405 failures from selecting legacy routes. The opt-in
Go lifecycle also verifies every accepted fixture name as collection and KV
grants. These are development-branch parity claims; published availability
depends on the corresponding SDK releases.

### Stored-function call grants and function authorship

All five SDKs expose the server's function call grants: `function_permissions`
at key registration (`pattern -> ["call"]`), grants on key records and in the
aggregate permission read, and list, read, give (`PUT {"call": true}`) and
remove (`DELETE`) per-pattern methods addressed by key id. A pattern is an exact
label, a label prefix ending in one `*`, or `*`; every SDK rejects an empty,
over-256-byte, control/invisible-character or mid-string-`*` pattern, and the
bare segments `.` and `..` (a bare dot segment cannot be addressed in a URL
path; the server refuses them as grant patterns too, since ekoDB 0.81.1), before
HTTP, and encodes the pattern as one path segment. Stored-function definitions
carry `run_as` (`caller` or `author`; any other value is rejected before a
definition is sent and when one is read, on the typed and the raw function
methods alike) and the read-only server-set `created_by`; schedules are untyped
in every SDK, so their server-set `created_by` is returned unchanged. A function
call refused for want of a grant (403) surfaces as each SDK's ordinary HTTP
error. The common contract and per-language method names are in
[ADMIN.md](ekodb-client-ts/ADMIN.md#stored-function-call-grants). The recorded
cases are the synthetic `test-fixtures/admin-function-permissions-contract.json`
(vendored unchanged by the Go module), not a server response capture.

| SDK        | Behavior tests (public HTTP boundary)                      | Example                                   |
| ---------- | ---------------------------------------------------------- | ----------------------------------------- |
| Rust       | `ekodb_client/tests/admin_function_permissions.rs`         | `examples/rust/examples/client_admin.rs`  |
| Python     | `ekodb-client-py/tests/test_admin_function_permissions.py` | `examples/python/client_admin.py`         |
| TypeScript | `ekodb-client-ts/src/admin-function-permissions.test.ts`   | `examples/typescript/client_admin.ts`     |
| Kotlin     | `AdminFunctionPermissionsTest.kt`                          | `examples/kotlin/examples/ClientAdmin.kt` |
| Go         | `admin_function_permissions_test.go` in `ekodb-client-go`  | `examples/go/client_admin.go`             |

The `client_admin` example's disposable-key lifecycle (`EKODB_ADMIN_LIVE=1`)
registers a function grant, then lists, reads, gives and removes one more. The
Go example needs a Go module that carries the function-grant methods: CI builds
it against the same-named `ekodb-client-go` branch, or that repository's default
branch when none exists, so the Go module's change must reach its default branch
before this repository's change does; offline fixture tests are distinct from
live verification, which needs a server that supports function grants.

---

## Testing Requirements

Each new feature must include:

1. **Unit Tests**
   - Success scenarios
   - Error handling (404, 401, 400)
   - Edge cases (empty results, invalid input)

2. **Integration Tests**
   - End-to-end workflows
   - Cross-feature interactions
   - Performance under load

3. **Examples**
   - Basic usage example
   - Advanced usage with all options
   - Real-world use case demonstration

4. **Documentation**
   - Method signatures
   - Parameter descriptions
   - Return value documentation
   - Usage examples in README

---

## Contributing

When changing a client contract, all agents (Codex, Claude and Copilot) must
first read the canonical [SDK parity skill](.agents/skills/sdk-parity/SKILL.md).
Record source, behavior, tests, examples and documentation evidence per SDK in
the issue and draft PR. Verify and ticket gaps before implementation, and take
them In Progress. Missing or unassessed required rows block a full-parity claim.

Then:

1. **Verify the server contract** - Confirm routes and wire fields against the
   authorized public contract, fixtures and API documentation. Respect any
   server-source inspection restriction.
2. **Compare every SDK** - Check Rust, Python, TypeScript, Kotlin, and Go rather
   than inferring parity from one implementation.
3. **Follow existing patterns** - Match each language's established API style.
4. **Test thoroughly** - Add unit tests, integration coverage where permitted,
   and matching examples.
5. **Update docs** - Keep language-specific READMEs and this matrix aligned.

---

## Questions?

- **Server API Documentation:** See the ekoDB server documentation
- **Current Client Status:** See this parity matrix
- **Implementation Examples:** Review existing methods in client source files

## Hybrid post-quantum TLS by default (unreleased)

Each SDK's own connections, with no option set. Classical fallback is kept in
all of them, wire contracts are unchanged, and a client or transport the
application supplies keeps its own TLS. See [TLS guidance](TLS.md).

| SDK                   | Implementation                    | Hybrid preference                   | Handshake test in its repository                                                     |
| --------------------- | --------------------------------- | ----------------------------------- | ------------------------------------------------------------------------------------ |
| Rust                  | rustls with AWS-LC                | Yes                                 | Hybrid and classical peers, certificate and hostname refusal                         |
| Python                | The Rust SDK through PyO3         | Yes                                 | Offered groups, classical-only peer, certificate refusal                             |
| TypeScript/JavaScript | Node `fetch` and `ws`             | Node 24+ with OpenSSL 3.5+          | Offered groups on HTTP and WebSocket                                                 |
| Kotlin                | Ktor Java engine on the JDK's TLS | JDK 27+                             | TLS 1.3 and 1.2 offered, certificate refusal                                         |
| Go                    | Standard-library `crypto/tls`     | Yes on Go 1.27.3, unless overridden | None yet: [ekodb-client-go#142](https://github.com/ekoDB/ekodb-client-go/issues/142) |

None of these tests is evidence of what a deployed connection negotiates.
