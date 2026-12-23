# ekoDB TypeScript Client

**ekoDB is the Agentic Development Platform:** documents, key-value, vector and
full-text search, real-time WebSockets, stored database and API functions, and
native MCP access, in one platform.

## Start in 60 seconds

1. Create a cloud instance at [app.ekodb.io](https://app.ekodb.io), or run the
   ekoDB server locally.
2. Install the TypeScript client: `npm install @ekodb/ekodb-client`
3. Point the client at your instance and run a first example.

## What are you building?

Each solution has a runnable TypeScript example. The
[solution-first catalog](https://github.com/ekoDB/ekodb-client/blob/main/examples/README.md#solution-first-catalog)
lists the same scenarios for every SDK:

- Stored functions, RAG and vector search, AI chat and streaming tools
- Agents, goals and schedules, transactions, CRUD and schemas
- Real-time WebSockets, key-value and caching, joins and queries

Browse the TypeScript examples:
[examples/typescript](https://github.com/ekoDB/ekodb-client/tree/main/examples/typescript)

Official TypeScript/JavaScript client library for ekoDB.

## Installation

```bash
npm install @ekodb/ekodb-client
```

## Usage

### TypeScript

```typescript
import { EkoDBClient, RateLimitError } from "@ekodb/ekodb-client";

async function main() {
  // Create and initialize client with configuration
  const client = new EkoDBClient({
    baseURL: "http://localhost:8080",
    apiKey: "your-api-key",
    shouldRetry: true, // Enable automatic retries (default: true)
    maxRetries: 3, // Maximum retry attempts (default: 3)
    timeout: 30000, // Request timeout in ms (default: 30000)
  });
  await client.init();

  // Or use the simple constructor (backward compatible)
  // const client = new EkoDBClient("http://localhost:8080", "your-api-key");

  try {
    // Insert a document
    const record = {
      name: "John Doe",
      email: "john@example.com",
      age: 30,
    };

    const inserted = await client.insert("users", record);
    console.log("Inserted:", inserted);

    // Check rate limit status
    const rateLimitInfo = client.getRateLimitInfo();
    if (rateLimitInfo) {
      console.log(
        `Rate limit: ${rateLimitInfo.remaining}/${rateLimitInfo.limit} remaining`,
      );
    }

    // Find documents
    const results = await client.find("users", { limit: 10 });
    console.log(`Found ${results.length} documents`);
  } catch (error) {
    if (error instanceof RateLimitError) {
      console.log(`Rate limited! Retry after ${error.retryAfterSecs} seconds`);
      // Handle rate limiting manually if needed
    } else {
      throw error;
    }
  }
}

main();
```

### JavaScript

```javascript
const { EkoDBClient } = require("@ekodb/ekodb-client");

async function main() {
  const client = new EkoDBClient("http://localhost:8080", "your-api-key");
  await client.init();

  const record = {
    name: "John Doe",
    email: "john@example.com",
    age: 30,
  };

  const inserted = await client.insert("users", record);
  console.log("Inserted:", inserted);
}

main();
```

## Usage Examples

### Query Builder

```typescript
import { EkoDBClient, QueryBuilder } from "@ekodb/ekodb-client";

const client = new EkoDBClient("http://localhost:8080", "your-api-key");
await client.init();

// Simple query with operators
const query = new QueryBuilder()
  .eq("status", "active")
  .gte("age", 18)
  .lt("age", 65)
  .limit(10)
  .build();

const results = await client.find("users", query);

// Complex query with sorting and pagination
const complexQuery = new QueryBuilder()
  .in("status", ["active", "pending"])
  .contains("email", "@example.com")
  .sortDesc("created_at")
  .skip(20)
  .limit(10)
  .build();

const users = await client.find("users", complexQuery);
```

### Search Operations

```typescript
import { SearchQuery } from "@ekodb/ekodb-client";

// Basic text search
const searchQuery: SearchQuery = {
  query: "programming",
  min_score: 0.1,
  limit: 10,
};

const results = await client.search("articles", searchQuery);
for (const result of results.results) {
  console.log(`Score: ${result.score.toFixed(4)} - ${result.record.title}`);
}

// Search with field weights
const weightedSearch: SearchQuery = {
  query: "rust database",
  fields: ["title", "description"],
  weights: { title: 2.0 },
  limit: 5,
};

const searchResults = await client.search("articles", weightedSearch);
```

For directional matching, store two indexed `Vector` fields per record:
`query_embedding` for a need and `document_embedding` for a complementary offer.
Select `vector_field: "document_embedding"` to find offers, or
`vector_field: "query_embedding"` to find similar needs using the same source
vector. Both fields need compatible dimensions and a shared dual-encoder model
space. The orthogonal vectors in
[client_search.ts](../examples/typescript/client_search.ts) only demonstrate
field selection; its live searches assert different top records.

### Schema Management

```typescript
import { SchemaBuilder, FieldTypeSchemaBuilder } from "@ekodb/ekodb-client";

// Create a collection with schema
const schema = new SchemaBuilder()
  .addField(
    "name",
    new FieldTypeSchemaBuilder("String").required().pattern("^[a-zA-Z ]+$"),
  )
  .addField("email", new FieldTypeSchemaBuilder("String").required().unique())
  .addField("age", new FieldTypeSchemaBuilder("Integer").range(0, 150))
  .build();

await client.createCollection("users", schema);

// Get collection schema
const retrievedSchema = await client.getSchema("users");
```

### Join Operations

```typescript
import { JoinBuilder } from "@ekodb/ekodb-client";

// Single collection join
const join = JoinBuilder.single(
  "departments",
  "department_id",
  "id",
  "department",
);

const query = new QueryBuilder().join(join).limit(10).build();

const results = await client.find("users", query);

// Multi-collection join
const multiJoin = JoinBuilder.multi(
  ["departments", "profiles"],
  "department_id",
  "id",
  "related_data",
);

const multiQuery = new QueryBuilder().join(multiJoin).build();

const joinResults = await client.find("users", multiQuery);
```

## Features

- ✅ Full TypeScript support with type definitions
- ✅ CRUD operations
- ✅ Batch operations
- ✅ Key-value operations
- ✅ Collection management
- ✅ WebSocket support
- ✅ TTL support
- ✅ Automatic token management
- ✅ **Query Builder** - Fluent API for complex queries with operators, sorting,
  and pagination
- ✅ **Search** - Full-text search, fuzzy search, and field-specific search with
  scoring
- ✅ **Schema Management** - Define and enforce data schemas with validation
- ✅ **Join Operations** - Single and multi-collection joins with queries
- ✅ **Rate limiting with automatic retry** (429, 503, network errors)
- ✅ **Rate limit tracking** (`X-RateLimit-*` headers)
- ✅ **Configurable retry behavior**
- ✅ **Retry-After header support**

## API Reference

### Client Methods

#### Constructor

- `new EkoDBClient(config: ClientConfig | string, apiKey?: string)` - Create
  client with config object or legacy (baseURL, apiKey) signature

#### Redirects

No request follows a redirect: not the token exchange, whose body is the API
key, and no other call or WebSocket upgrade, which carry the token. A server or
proxy that answers with a 301, 302, 303, 307, 308 or any other 3xx yields an
error, so use an address the server answers without a redirect.

The error is an `EkoDBApiError` with the redirect `status` (the stream calls
report it as their error event), and it is not retried; a subscription whose
reconnect is redirected reports it and closes. Its message names the target
without user information, query or fragment, and says
`redirects are not followed; use an address the server answers without a redirect`.
Every `EkoDBAdminClient` refusal names the target's origin only, because an
admin path can hold a key. `health()` throws it for a redirected probe or token
exchange. `healthStatus()` never throws: it reports that server, like one it
cannot reach, as not reachable.

A browser hides a redirect's status and target from the page, so there the error
has `status` `0` and names no target.

The client asks `fetch` not to follow (`redirect: "manual"`). A `fetch` you put
in place of the platform's may ignore that setting and follow. The client then
refuses the answer, with `status` `0`, when it reports `redirected`, or a `url`
other than the one requested; the token exchange and `health()` are refused the
same way, and nothing is retried. It cannot un-send the first request, and what
the replacement sent after it has gone too. A replacement that reports neither
is not detected. An answer from another address is refused however it came
about, a platform that rewrites an `http` address to `https` included, so
configure the address that answers.

The server that answered with the redirect received the request and may already
have acted on it, so do not assume a refused write was not applied.

```typescript
try {
  await client.listCollections();
} catch (error) {
  if (
    error instanceof EkoDBApiError &&
    error.status >= 300 &&
    error.status < 400
  ) {
    console.error(`redirect refused: ${error.message}`);
  }
}
```

#### Configuration

- `init(): Promise<void>` - Initialize and get auth token
- `getCachedToken(): string | null` - The cached token, without contacting the
  server (see [Cached token](#cached-token))
- `getRateLimitInfo(): RateLimitInfo | null` - Get current rate limit
  information
- `isNearRateLimit(): boolean` - Check if approaching rate limit (<10%
  remaining)

#### Cached token

`getCachedToken()` returns the token the client holds, or `null`, and never
contacts the server. The token is returned as cached, even when it is about to
expire or has expired; `getToken()` is what refreshes it. There is none before
the first exchange and after `clearTokenCache()`. A failed refresh, the one a
request runs after a 401 included, does not clear the cache, so the token cached
before it is still returned. The exception is a client with a
[token source](#token-source): a token the server refused is not kept when the
source cannot replace it.

#### Token source

Give `tokenSource` in place of `apiKey` when another service issues and renews
the token, so this application never holds the API key. The source is a function
that returns the current token, or a promise of it.

<!-- doc-snippets: given fetchTokenFromYourService: () => Promise<string> -->

```typescript
const client = new EkoDBClient({
  baseURL: "https://your-instance.example.com",
  tokenSource: async () => fetchTokenFromYourService(),
});
```

- A client takes exactly one credential. The constructor throws when given both,
  or neither, and a `TypeError` when `tokenSource` is not a function.
- The client never requests `/api/auth/token`. It calls the source when it has
  no token, when the cached one is within 60 seconds of its `exp` claim, and
  once after a 401. A token with no readable `exp` claim is kept for one hour.
- A 401 to a request, a stream open or a WebSocket upgrade replaces the token
  once and sends once more. A second 401 is returned. Requests rejected together
  share one new token; a source that returns the rejected token again is asked
  again, at most once for each of them.
- If the source throws, or returns anything but a non-empty string, the call
  fails. Nothing is sent and there is no fallback: a token the server refused is
  not kept, so the next call asks the source again.
- `clearTokenCache()` makes the next call ask the source, and `refreshToken()`
  asks it at once. Each WebSocket connect and reconnect asks for the current
  token.
- The source must not call the client it was given to.

A client with an API key behaves as before. See
[client_token_source.ts](https://github.com/ekoDB/ekodb-client/tree/main/examples/typescript/client_token_source.ts).

#### CRUD Operations

- `insert(collection: string, record: Record, options?: InsertOptions): Promise<Record>`
- `find(collection: string, query?: Query | QueryBuilder): Promise<Record[]>`
- `findById(collection: string, id: string): Promise<Record>`
- `update(collection: string, id: string, record: Record): Promise<Record>`
- `delete(collection: string, id: string): Promise<void>`

#### Batch Operations

- `batchInsert(collection: string, records: Record[]): Promise<BatchOperationResult>`
- `batchUpdate(collection: string, updates: Array<{id: string, data: Record}>): Promise<BatchOperationResult>`
- `batchDelete(collection: string, ids: string[]): Promise<BatchOperationResult>`

#### Key-Value Operations

- `kvSet(key: string, value: any, ttl?: number): Promise<void>`
- `kvGet(key: string): Promise<any>`
- `kvDelete(key: string): Promise<void>`
- `kvClear(): Promise<void>` - Clear the entire KV store

#### Query Builder

- `new QueryBuilder()` - Create a new query builder
- `.eq(field, value)` - Equal to
- `.ne(field, value)` - Not equal to
- `.gt(field, value)` - Greater than
- `.gte(field, value)` - Greater than or equal
- `.lt(field, value)` - Less than
- `.lte(field, value)` - Less than or equal
- `.in(field, values)` - In array
- `.nin(field, values)` - Not in array
- `.contains(field, value)` - String contains
- `.startsWith(field, value)` - String starts with
- `.endsWith(field, value)` - String ends with
- `.sortAsc(field)` / `.sortDesc(field)` - Sorting
- `.limit(n)` / `.skip(n)` - Pagination
- `.join(joinConfig)` - Add join configuration
- `.build()` - Build the query

#### Search Operations

- `search(collection: string, query: SearchQuery): Promise<SearchResponse>` -
  Full-text search

#### Schema Management

- `createCollection(collection: string, schema: Schema): Promise<void>` - Create
  collection with schema
- `getSchema(collection: string): Promise<Schema>` - Get collection schema
- `getCollection(collection: string): Promise<CollectionMetadata>` - Get
  collection metadata

#### Join Operations

- `JoinBuilder.single(collection, localField, foreignField, as)` - Single
  collection join
- `JoinBuilder.multi(collections, localField, foreignField, as)` -
  Multi-collection join

#### Collection Management

- `listCollections(): Promise<string[]>`
- `listUserCollections(): Promise<string[]>` - List collections excluding
  internal chat/system collections
- `deleteCollection(collection: string): Promise<void>`
- `collectionExists(collection: string): Promise<boolean>` - Check if collection
  exists. Resolves `false` only when the server answered and the collection is
  absent; any other failure rejects. It lists the deployment's collections, so
  each call is proportional to their number.
- `countDocuments(collection: string, filter?: QueryExpression): Promise<number>` -
  Count every document in a collection, or only those matching `filter`, exactly
  (`POST /api/count`; requires ekoDB server 0.84.0 or later)

#### Chat Models

- `getChatModels(): Promise<ChatModels>` - Get all available chat models by
  provider (`openai`, `anthropic`, `perplexity`, `gemini`), plus a per-provider
  `providers` status map (`ok`, `not_configured`, `auth_failed`,
  `permission_denied`, `billing`, `rate_limited`, `unavailable`, `unreachable`,
  `request_error`) so a rejected key is distinguishable from a missing one
- `getChatModel(provider: string): Promise<string[]>` - Get models for a
  specific provider

#### User Functions

- `saveUserFunction(userFunction: object): Promise<string>` - Create a new user
  function
- `getUserFunction(label: string): Promise<object>` - Get user function by label
- `listUserFunctions(tags?: string[]): Promise<object[]>` - List all user
  functions (optionally filter by tags)
- `updateUserFunction(label: string, userFunction: object): Promise<void>` -
  Update existing user function
- `deleteUserFunction(label: string): Promise<void>` - Delete user function

#### WebSocket

- `websocket(wsURL: string): WebSocketClient`

### WebSocket Methods

**Full CRUD (14 methods):**

- `findAll(collection): Promise<Record[]>`
- `insert(collection, record, bypassRipple?): Promise<any>`
- `query(collection, options?): Promise<any[]>`
- `findById(collection, id): Promise<any>`
- `update(collection, id, record, bypassRipple?): Promise<any>`
- `delete(collection, id, bypassRipple?): Promise<void>`
- `batchInsert(collection, records, bypassRipple?): Promise<any>`
- `batchUpdate(collection, updates, bypassRipple?): Promise<any>`
- `batchDelete(collection, ids, bypassRipple?): Promise<void>`
- `textSearch(collection, query, fields?, limit?): Promise<any[]>`
- `distinctValues(collection, field, filter?): Promise<any>`
- `updateWithAction(collection, id, action, field, value?): Promise<any>`
- `createCollection(name, schema?): Promise<void>`
- `listCollections(): Promise<string[]>`
- `deleteCollection(name): Promise<void>`
- `close(): void`

**Subscriptions & chat:**

- `subscribe(collection, options?): Promise<EventStream<MutationNotification>>`
  - Subscribe to a collection's mutation notifications
- `unsubscribe(collection): void` - Tear down a subscription (not replayed on
  reconnect)
- `cancelChat(chatId): Promise<void>` - Cancel an in-flight streaming chat

**Schema Cache:**

<!-- doc-snippets: given ws: WebSocketClient; record: { id?: string } -->

```typescript
import {
  SchemaCache,
  WebSocketClient,
  extractRecordId,
} from "@ekodb/ekodb-client";

const cache = new SchemaCache({ enabled: true, ttlSeconds: 300 });
ws.setSchemaCache(cache);

// Extract IDs correctly with custom primary_key_alias
const id = extractRecordId(record); // tries "id", "_id"
const id2 = ws.extractId("users", record); // uses cache
```

### Transactions

Buffered, read-your-writes transactions. Statements issued with a
`transactionId` are staged and applied atomically at commit.

- `beginTransaction(isolationLevel?): Promise<string>` - Start a transaction and
  return its id
- `commitTransaction(transactionId): Promise<void>` - Apply staged writes. May
  reject with a retryable conflict (HTTP 409)
- `rollbackTransaction(transactionId): Promise<void>` - Discard staged writes
- `createSavepoint(transactionId, name): Promise<void>`
- `rollbackToSavepoint(transactionId, name): Promise<void>`
- `releaseSavepoint(transactionId, name): Promise<void>`

The calls that act on an existing transaction (`commitTransaction`,
`rollbackTransaction`, `createSavepoint`, `rollbackToSavepoint` and
`releaseSavepoint`) reject with `EkoDBApiError` on failure: `status`, the
server's error text as `message` (the raw body when it is not the JSON error)
and the server's `retryable` flag (`false` when absent or not a boolean).
`retryable: true` means begin a new transaction and run the work again. The
client never re-sends these calls, whatever the status or flag: a failed commit
has already discarded its transaction when the server answers, so a re-sent
commit could only come back 404 and hide the real cause. Only a 401 is sent
again, once, after refreshing the token. A network error on these calls is not
retried either.

`beginTransaction` and `getTransactionStatus` keep the client's normal retry
policy and error types: a begin refused with 429 or 503 started no transaction,
and a status read changes nothing, so both are retried like any other call, and
a 429 that outlasts the retries rejects with `RateLimitError`.

```typescript
import { EkoDBApiError } from "@ekodb/ekodb-client";

const txId = await client.beginTransaction();
// ... reads and writes that carry `transactionId: txId` ...

try {
  await client.commitTransaction(txId);
} catch (error) {
  if (error instanceof EkoDBApiError && error.retryable) {
    // Begin a new transaction and run the work again.
  } else {
    throw error;
  }
}
```

Pass `transactionId` in the options of `insert` / `update` / `delete` / `find` /
`findById` to read and write within the transaction (read-your-writes).

## Examples

See the
[examples directory](https://github.com/ekoDB/ekodb-client/tree/main/examples/typescript)
for complete working examples:

- `client_simple_crud.ts` - Basic CRUD operations
- `client_query_builder.ts` - Complex queries with QueryBuilder
- `client_search.ts` - Full-text search operations
- `client_schema.ts` - Schema management
- `client_joins.ts` - Join operations
- `client_batch_operations.ts` - Batch operations
- `client_kv_operations.ts` - Key-value operations
- `client_chat_models.ts` - Chat models API
- `client_user_functions.ts` - User functions API
- And more...

### Goals, Tasks, and Agents

```typescript
import { EkoDBClient } from "@ekodb/ekodb-client";

const client = new EkoDBClient("http://localhost:8080", "your-api-key");
await client.init();

// Goals
const goal = await client.goalCreate({
  title: "Migrate data",
  status: "pending",
});
const goals = await client.goalList();
await client.goalComplete("goal-id", { summary: "Done" });
await client.goalApprove("goal-id");

// Tasks
const task = await client.taskCreate({
  title: "Backup",
  schedule: "0 0 * * *",
});
await client.taskStart("task-id");
await client.taskSucceed("task-id", { records: 1500 });

// Agents
const agent = await client.agentCreate({
  name: "processor",
  llm_model: "gpt-4.1",
});
const agents = await client.agentList();
```

### Schedules

```typescript
// Create a schedule
const sched = await client.createSchedule({
  name: "nightly",
  cron_expression: "0 0 2 * * *",
  function_label: "nightly_backup",
});

// Pause a schedule
await client.pauseSchedule("sched-id");

// Run immediately
await client.triggerSchedule("sched-id");

// How many schedules the server is running
const { active_schedules } = await client.getScheduleStats();
```

### WebSocket Chat Streaming

<!-- doc-snippets: given chatId: string -->

```typescript
const ws = client.websocket("ws://localhost:8080");

const stream = await ws.chatSend(chatId, "What is the capital of France?");
stream.on("event", (event) => {
  switch (event.type) {
    case "chunk":
      process.stdout.write(event.content);
      break;
    case "end":
      console.log(`\nDone (context: ${event.contextWindow} tokens)`);
      break;
    case "toolCall": {
      // Run the tool the server asked for, then send back what it returned.
      const result = { tool: event.toolName };
      ws.sendToolResult(chatId, event.callId, true, result);
      break;
    }
    case "error":
      console.error(event.error);
      break;
  }
});
```

## API-key administration

Import `EkoDBAdminClient` from `@ekodb/ekodb-client/admin` for typed API-key
creation, listing, revocation, permission reads and collection/KV grant edits.
Modern methods address server-generated key ids and return before/after grants;
a cached capability probe preserves explicit legacy compatibility. See
[admin usage and contract verification](ADMIN.md).

## License

MIT

## Links

- [GitHub Repository](https://github.com/ekoDB/ekodb-client)
- [Examples](https://github.com/ekoDB/ekodb-client/tree/main/examples/typescript)
- [npm Package](https://www.npmjs.com/package/@ekodb/ekodb-client)

## Hybrid TLS

HTTP `fetch` and Node WebSocket connections use the executing Node's TLS. Run
Node 24 or newer with OpenSSL 3.5 or newer (`process.versions.openssl`) to
prefer hybrid `X25519MLKEM768` key exchange with classical fallback. Older Node
releases still connect, with classical key exchange, so the package declares no
`engines` floor. See the [TLS guide](../TLS.md) for custom-transport and browser
limits.

## Canceling an SSE subscription (unreleased)

Pass an `AbortSignal` to stop connection setup or an active subscription,
including an idle stream:

```typescript
const controller = new AbortController();
const stream = client.subscribeSSE("orders", {
  filterField: "status",
  filterValue: "pending",
  signal: controller.signal,
});
stream.on("event", (notification) => console.log(notification));
stream.on("error", (error) => console.error(error));
stream.on("close", () => console.log("Subscription ended"));

// On navigation or component disposal:
controller.abort();
// Alternatively, stream.close() stops this subscription directly.
```

Cancellation aborts the HTTP request, cancels the response reader, and emits
`close` exactly once without emitting `error`. Repeated `close()` calls are
safe. An already-aborted signal prevents connection setup; attach listeners
immediately after calling `subscribeSSE` to observe its close notification. No
server update is required. See the
[real-time documentation](https://docs.ekodb.io/real-time).
