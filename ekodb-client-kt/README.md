# ekoDB Kotlin Client Library

**ekoDB is the Agentic Development Platform:** documents, key-value, vector and
full-text search, real-time WebSockets, stored database and API functions, and
native MCP access, in one platform.

## Start in 60 seconds

1. Create a cloud instance at [app.ekodb.io](https://app.ekodb.io), or run the
   ekoDB server locally.
2. Install the Kotlin client:
   `Gradle or Maven: see [Installation](#installation) below`
3. Point the client at your instance and run a first example.

## What are you building?

Each solution has a runnable Kotlin example. The
[solution-first catalog](https://github.com/ekoDB/ekodb-client/blob/main/examples/README.md#solution-first-catalog)
lists the same scenarios for every SDK:

- Stored functions, RAG and vector search, AI chat and streaming tools
- Agents, goals and schedules, transactions, CRUD and schemas
- Real-time WebSockets, key-value and caching, joins and queries

Browse the Kotlin examples:
[examples/kotlin/examples](https://github.com/ekoDB/ekodb-client/tree/main/examples/kotlin/examples)

Official Kotlin client library for [ekoDB](https://ekodb.io) - A
high-performance database with intelligent caching, real-time capabilities, AI
integration, and automatic optimization.

[![Maven Central](https://img.shields.io/maven-central/v/io.ekodb/ekodb-client-kt)](https://central.sonatype.com/artifact/io.ekodb/ekodb-client-kt)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Features

- ✅ **Coroutines**: Built on Kotlin coroutines for async operations
- ✅ **Type-Safe**: Leverages Kotlin's type system for compile-time safety
- ✅ **Auto-Retry**: Automatic retry with exponential backoff for transient
  failures
- ✅ **Connection Pooling**: Efficient HTTP connection management with Ktor
- ✅ **Query Builder**: Fluent API for building complex queries with joins
- ✅ **Batch Operations**: Efficient bulk inserts, updates, and deletes
- ✅ **TTL Support**: Automatic document expiration with time-to-live
- ✅ **Key-Value Operations**: Simple key-value store operations with TTL
- ✅ **Collection Management**: Create, list, count, and delete collections
- ✅ **Schema Management**: Define and validate collection schemas
- ✅ **Search**: Typed text, vector, and hybrid search with metadata filters
- ✅ **Join Operations**: Query related data across multiple collections
- ✅ **WebSocket Support**: Real-time data streaming and queries
- ✅ **AI/Chat Integration**: Built-in AI chat with context-aware responses
  - Chat sessions with message history
  - Message regeneration and editing
  - Context retrieval from collections
  - Session branching and merging

## Stored-function parameters

Function parameters accept `required`, `default`, and `description`.
`ParameterDefinition.paramType` remains available for source compatibility but
is deprecated and is not serialized. The raw `saveUserFunction` and
`updateUserFunction` methods also omit the retired `param_type` metadata from
parameter definitions. Defaults, including zero and explicit JSON null, and
fields inside default payloads are preserved.

## Installation

### Gradle (Kotlin DSL)

```kts
dependencies {
    implementation("io.ekodb:ekodb-client-kt:0.43.0")
}
```

### Gradle (Groovy)

```groovy
dependencies {
    implementation 'io.ekodb:ekodb-client-kt:0.43.0'
}
```

### Maven

```xml
<dependency>
    <groupId>io.ekodb</groupId>
    <artifactId>ekodb-client-kt</artifactId>
    <version>0.43.0</version>
</dependency>
```

## Quick Start

```kotlin
import io.ekodb.client.EkoDBClient
import io.ekodb.client.QueryBuilder
import io.ekodb.client.types.Record
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    // Create a client
    val client = EkoDBClient.builder()
        .baseUrl("http://localhost:8080")
        .apiKey("your-api-key")
        .build()

    // Insert a record
    val record = Record.new()
        .insert("name", "John Doe")
        .insert("age", 30)
        .insert("email", "john@example.com")

    val result = client.insert("users", record)
    println("Inserted: $result")

    // Query with the builder
    val query = QueryBuilder.new()
        .gte("age", 18)
        .eq("status", "active")
        .limit(10)
        .build()

    val users = client.find("users", query)
    println("Found ${users.size} users")

    // Clean up
    client.close()
}
```

## Examples

### CRUD Operations

```kotlin
import io.ekodb.client.EkoDBClient
import io.ekodb.client.types.FieldType
import io.ekodb.client.types.Record
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val client = EkoDBClient.builder()
        .baseUrl("http://localhost:8080")
        .apiKey("your-api-key")
        .build()

    // Insert
    val user = Record.new()
        .insert("name", "Alice")
        .insert("age", 25)
    val inserted = client.insert("users", user)

    // Extract ID
    val userId = (inserted["id"] as? FieldType.StringValue)?.value
        ?: error("No ID returned")

    // Find by ID
    val found = client.findById("users", userId)

    // Update
    val updates = Record.new()
        .insert("age", 26)
    val updated = client.update("users", userId, updates)

    // Delete
    client.delete("users", userId)

    client.close()
}
```

### Query Builder

```kotlin
import io.ekodb.client.QueryBuilder

// Simple queries
val query = QueryBuilder.new()
    .eq("status", "active")
    .gte("age", 18)
    .lt("age", 65)
    .build()

val results = client.find("users", query)

// Complex queries with sorting and pagination
val complexQuery = QueryBuilder.new()
    .inArray("status", listOf("active", "pending"))
    .endsWith("email", "@example.com")
    .sortDesc("created_at")
    .limit(20)
    .skip(0)
    .build()

val pagedResults = client.find("users", complexQuery)
```

### Batch Operations

```kotlin
// Create records for batch insert
val user1 = Record.new()
    .insert("name", "Alice")
    .insert("email", "alice@example.com")

val user2 = Record.new()
    .insert("name", "Bob")
    .insert("email", "bob@example.com")

// Batch insert
val result = client.batchInsert("users", listOf(user1, user2))
println("Batch completed: ${result.successful.size} successful, ${result.failed.size} failed")
```

`batchUpdate` also returns `BatchResult`. Inspect `failed` after either call:
each `BatchError` keeps the server's `id` and `error`. Its `index` is nullable
because the server may return no ID or an ID shared by multiple inputs.

### TTL (Time-To-Live) Support

```kotlin
// Insert with 1 hour TTL
val record = Record.new()
    .insert("name", "Session Data")
    .insert("token", "abc123")

client.insertWithTtl("sessions", record, "1h")

// Insert with 5 minutes TTL
val data = Record.new().insert("value", "computed")
client.insertWithTtl("cache", data, "5m")

// Supported TTL formats: "30s", "5m", "1h", "2d"
```

### Key-Value Operations

```kotlin
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

// Set a key-value pair
client.kvSet("session:user123", buildJsonObject {
    put("userId", 123)
    put("username", "john_doe")
})

// Get a value
val session = client.kvGet("session:user123")

// Delete a key
client.kvDelete("session:user123")

// Set with TTL
val productData = buildJsonObject { put("name", "Widget") }
client.kvSetWithTtl("cache:product:1", productData, "1h")
```

### Collection Management

```kotlin
// List all collections
val collections = client.listCollections()
println("Collections: $collections")

// Count documents in a collection: exact, however many there are
// (requires ekoDB server 0.84.0 or later)
val count = client.count("users")
println("Total users: $count")

// Count only the documents that match a filter
val active = client.countDocuments("users", QueryBuilder().eq("status", "active").build().filter!!)

// Check if collection exists
val exists = client.collectionExists("users")

// Delete a collection
client.deleteCollection("old_data")
```

### Schema Management

```kotlin
import io.ekodb.client.FieldTypeSchemaBuilder
import io.ekodb.client.SchemaBuilder

// Create a collection with schema
val schema = SchemaBuilder()
    .addField("email", FieldTypeSchemaBuilder("String").required())
    .addField("age", FieldTypeSchemaBuilder("Integer").range(min = 0))
    .addField("embedding", FieldTypeSchemaBuilder("Vector").vectorIndex())
    .build()

client.createCollection("users", schema)

// Get collection schema
val currentSchema = client.getSchema("users")
```

You can also pass a raw JSON schema:

```kotlin
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

val schema = buildJsonObject {
    putJsonObject("fields") {
        putJsonObject("email") {
            put("field_type", "String")
            put("required", true)
        }
        putJsonObject("age") {
            put("field_type", "Integer")
            put("required", false)
        }
    }
}

client.createCollection("users", schema)
```

Schema field types use server casing, such as `String`, `Integer`, `Boolean`,
`Vector`, and `Array`. Both `Vector` and `Array` support a vector index; the
index discriminator is lowercase `vector`. Raw JSON schemas must use these exact
names. The unreleased builder also normalizes known lowercase type names and
preserves unknown types for forward compatibility.

### Inserting Vector fields

For a schema field of type `Vector`, insert `FieldType.vector(List<Double>)` (or
`FieldType.VectorValue`) through `Record`. An ordinary `ArrayValue` has Array
semantics even when its elements are numeric.

```kotlin
import io.ekodb.client.FieldTypeSchemaBuilder
import io.ekodb.client.SchemaBuilder
import io.ekodb.client.types.FieldType
import io.ekodb.client.types.Record

client.createCollection("embeddings", SchemaBuilder()
    .addField("label", FieldTypeSchemaBuilder("String").required())
    .addField("embedding", FieldTypeSchemaBuilder("Vector").vectorIndex(metric = "cosine"))
    .build())
client.insert("embeddings", Record.new()
    .insert("label", "example")
    .insert("embedding", FieldType.vector(listOf(1.0, 0.0, 0.0))))
```

The unreleased fix emits `{"type":"Vector","value":[1.0,0.0,0.0]}` for the
record field. Earlier Kotlin versions emitted a plain array, rejected by an
explicit Vector schema with `expected Vector, got Array`. Insert, update, and
both upsert paths share the fix. Tagged Vector responses decode to
`VectorValue`, including nested values; ordinary JSON arrays remain
`ArrayValue`. Unknown envelopes and additional object fields remain supported.
An object tagged `{"type":"Vector"}` whose `value` is not a numeric array fails
decoding instead of falling back to `ObjectValue`; that tag is reserved for the
server envelope. The unconstrained live schema accepted an empty tagged vector;
this does not establish meaningful empty-vector search behavior. Default JSON
encoding still rejects nonfinite coordinates.

Search request `vector` is a separate `List<Double>` contract and remains
`"vector":[...]`. See the
[contract commands](../COMMANDS.md#search-and-schema-compatibility) for the
bounded live test and protocol evidence.

### Paired vectors for directional matching

For question-to-answer or need-to-offer retrieval, store both sides of each
record in separate, indexed `Vector` fields. Embed the source need into query
space, then select `document_embedding` to find a complementary offer. Searching
the same vector against `query_embedding` finds similar needs instead. Both
fields and the search vector must have compatible dimensions and model space;
use a dual-encoder trained for the direction you intend. The coordinates below
only demonstrate field selection, not learned semantic quality.

```kotlin
import io.ekodb.client.FieldTypeSchemaBuilder
import io.ekodb.client.SchemaBuilder
import io.ekodb.client.types.DistanceMetric
import io.ekodb.client.types.FieldType
import io.ekodb.client.types.Record
import io.ekodb.client.types.SearchQuery

val schema = SchemaBuilder()
    .addField("title", FieldTypeSchemaBuilder("String").required())
    .addField("query_embedding", FieldTypeSchemaBuilder("Vector").required()
        .vectorIndex(metric = "cosine", dimension = 3))
    .addField("document_embedding", FieldTypeSchemaBuilder("Vector").required()
        .vectorIndex(metric = "cosine", dimension = 3))
    .build()
client.createCollection("paired_search", schema)

client.insert("paired_search", Record.new()
    .insert("title", "Question")
    .insert("query_embedding", FieldType.vector(listOf(1.0, 0.0, 0.0)))
    .insert("document_embedding", FieldType.vector(listOf(0.0, 1.0, 0.0))))
client.insert("paired_search", Record.new()
    .insert("title", "Answer")
    .insert("query_embedding", FieldType.vector(listOf(0.0, 1.0, 0.0)))
    .insert("document_embedding", FieldType.vector(listOf(1.0, 0.0, 0.0))))

val sourceQuery = listOf(1.0, 0.0, 0.0)
val answers = client.search("paired_search", SearchQuery(
    vector = sourceQuery, vectorField = "document_embedding",
    vectorMetric = DistanceMetric.COSINE, vectorK = 2, limit = 2,
))
val similarQuestions = client.search("paired_search", SearchQuery(
    vector = sourceQuery, vectorField = "query_embedding",
    vectorMetric = DistanceMetric.COSINE, vectorK = 2, limit = 2,
))
```

See the assertions and cleanup in
[`ClientSearch.kt`](../examples/kotlin/examples/ClientSearch.kt).

### Typed text, vector, and hybrid search

Use `SearchQuery` or the search builder for text, vector, and hybrid requests.
These typed APIs were added after v0.26.0; older clients can use raw JSON
search.

```kotlin
import io.ekodb.client.types.DistanceMetric
import io.ekodb.client.types.SearchQuery

val text = client.search("articles", SearchQuery(query = "programming", limit = 10))
println("Found ${text.total} results in ${text.executionTimeMs} ms")
for (hit in text.results) {
    println("${hit.record["title"]}: ${hit.score}, fields=${hit.matchedFields}")
}

// Typed vector search: supply an embedding from your chosen embedding model.
val embedding = listOf(0.1, 0.2, 0.3) // Illustrative; match your stored vectors.
val vectors = client.search("articles", SearchQuery(
    vector = embedding,
    vectorField = "embedding",
    vectorMetric = DistanceMetric.COSINE,
    vectorK = 10,
    vectorThreshold = 0.25,
    limit = 10,
))

// Metadata-filtered vector search reuses the ordinary QueryBuilder filter.
val filtered = client.search("articles") {
    vector(embedding)
    vectorField("embedding")
    vectorMetric(DistanceMetric.COSINE)
    vectorK(10)
    filters { eq("category", "programming") }
}

// Hybrid search with explicit weights and projection.
val hybrid = client.search("articles", "programming") {
    vector(embedding)
    fields(listOf("title", "body"))
    weights(mapOf("title" to 2.0, "body" to 1.5))
    textWeight(0.7)
    vectorWeight(0.3)
    selectFields(listOf("title", "body"))
    limit(10)
}
```

`SearchQuery` exposes all Rust/TypeScript search request fields, including
`bypassCache` and `bypassRipple`. Kotlin properties serialize as snake_case.
Unset options are omitted; the vector-only request still includes `query: ""`.
Use `SearchQueryBuilder(...).build()` for standalone fluent construction, or
named constructor arguments and `copy()` for value-oriented code. The builder
normalizes field lists and numeric weight maps to the same strings as the
Rust/TypeScript builders. `filters` accepts the existing `Query.filter`
expression; the builder's `filters { ... }` avoids hand-writing its JSON.

Scores and matched fields are available on each `SearchResult`; total and
optional execution time are on `SearchResponse`. Records remain `JsonObject`
because document fields are dynamic, as in Rust/TypeScript. Unknown document
fields (including an existing `_score`) are preserved. Unknown response-envelope
fields are ignored by typed decoding, following the module's compatibility
policy; use raw search if you need those fields.

The existing `textSearch(collection, queryText, limit)` and
`hybridSearch(collection, queryText, queryVector, limit)` still return lists of
records with injected `_score`. Their defaults are unchanged: Kotlin's hybrid
helper leaves weights unset. Use typed `search` for custom weights, named vector
fields, metrics, thresholds, prefilters, and complete response metadata. Index
selection and ranking semantics belong to the server; these examples do not
certify recall, exactness, or threshold behavior.

#### Raw wire escape hatch

```kotlin
import kotlinx.serialization.json.*

val raw = client.search("articles", buildJsonObject {
    put("query", "programming")
    put("limit", 10)
})
println("Found ${raw["total"]} results")
```

The raw `search(collection, JsonObject): JsonObject` overload remains available
for future protocol fields and unmodeled response metadata. Both overloads use
JSON HTTP transport, including when the client's experimental MessagePack mode
is selected, matching Rust and TypeScript search.

### Join Operations

```kotlin
// Simple join with another collection
val query = QueryBuilder.new()
    .eq("status", "active")
    .joinWith(
        collection = "departments",
        localField = "department_id",
        foreignField = "id",
        alias = "department"
    )
    .limit(10)
    .build()

val usersWithDepts = client.find("users", query)

// Or use the generic join method
val joinQuery = QueryBuilder.new()
    .join(mapOf(
        "collection" to "departments",
        "local_field" to "department_id",
        "foreign_field" to "id",
        "as" to "department"
    ))
    .build()
```

### WebSocket Operations

```kotlin
// Create WebSocket client
val wsClient = client.websocket("ws://localhost:8080")

// Query via WebSocket
val query = QueryBuilder.new()
    .eq("status", "active")
    .build()

val response = wsClient.query("users", filter = query.filter, limit = 10)
println("WebSocket response: $response")

// Close WebSocket
wsClient.close()
```

### AI/Chat Integration

```kotlin
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

// Create a chat session
val sessionRequest = buildJsonObject {
    put("llm_provider", "openai")
    put("llm_model", "gpt-4.1")
    put("system_prompt", "You are a helpful assistant.")
    putJsonArray("collections") {
        add(buildJsonObject {
            put("collection_name", "products")
            putJsonArray("fields") {}
        })
    }
}

val session = client.createChatSession(sessionRequest)
val chatId = session["chat_id"]?.jsonPrimitive?.content ?: error("No chat_id")

// Send a message
val messageRequest = buildJsonObject {
    put("message", "What products are available?")
}

val response = client.chatMessage(chatId, messageRequest)
println("AI Response: ${response["responses"]}")
val messageId = response["message_id"]?.jsonPrimitive?.content ?: error("No message_id")

// Get message history
val history = client.getChatSessionMessages(chatId, buildJsonObject {
    put("limit", 10)
})

// Regenerate a message
val regenerated = client.regenerateChatMessage(chatId, messageId)

// Update a message
val updateRequest = buildJsonObject {
    put("content", "Updated message text")
}
client.updateChatMessage(chatId, messageId, updateRequest)

// Delete chat session
client.deleteChatSession(chatId)
```

## Complete Examples

For complete, runnable examples of all features, see the
[examples directory](../examples/kotlin/examples/):

- **ClientSimpleCrud.kt** - Basic CRUD operations
- **ClientBatchOperations.kt** - Batch inserts, updates, deletes
- **ClientQueryBuilder.kt** - Complex queries with filters and sorting
- **ClientKvOperations.kt** - Key-value store operations
- **ClientCollectionManagement.kt** - Collection management
- **ClientDocumentTtl.kt** - TTL and expiration
- **ClientSchemaManagement.kt** - Schema definition and validation
- **ClientSearch.kt** - Typed text/vector/hybrid search and raw escape hatch
- **ClientJoins.kt** - Join operations across collections
- **ClientSimpleWebsocket.kt** - WebSocket basics
- **ClientWebsocketTtl.kt** - WebSocket with TTL queries
- **ClientChatBasic.kt** - Basic AI chat
- **ClientChatSessions.kt** - Chat session management
- **ClientChatAdvanced.kt** - Advanced chat features
- **ClientChatModels.kt** - Chat models API
- **ClientUserFunctions.kt** - User functions API

## API Reference

### Client Methods

#### Document Operations

- `insert(collection, record)` - Insert a document
- `insertWithTtl(collection, record, ttl)` - Insert with expiration
- `findById(collection, id)` - Find document by ID
- `find(collection, query)` - Query documents with filters
- `findAll(collection)` - Get all documents in collection
- `update(collection, id, updates)` - Update a document
- `delete(collection, id)` - Delete a document

#### Batch Operations

- `batchInsert(collection, records)` - Bulk insert documents

#### Query Building

- `QueryBuilder.new()` - Create a new query builder
- `.eq(field, value)` - Equal to
- `.ne(field, value)` - Not equal to
- `.gt(field, value)` - Greater than
- `.gte(field, value)` - Greater than or equal
- `.lt(field, value)` - Less than
- `.lte(field, value)` - Less than or equal
- `.inArray(field, values)` - In array
- `.nin(field, values)` - Not in array
- `.contains(field, substring)` - Contains substring
- `.startsWith(field, prefix)` - String starts with prefix
- `.endsWith(field, suffix)` - String ends with suffix
- `.and(conditions)` / `.or(conditions)` - Combine conditions with AND / OR
- `.not(condition)` - Negate a condition
- `QueryBuilder.condition(field, operator, value)` - Build a standalone
  condition for use with `.and` / `.or` / `.not`
- `.rawFilter(filter)` - Add a pre-built filter expression
- `.sortAsc(field)` / `.sortDesc(field)` - Sorting
- `.sortAscending(field)` / `.sortDescending(field)` - Sorting (aliases)
- `.limit(n)` / `.skip(n)` - Pagination
- `.page(page, pageSize)` - Pagination by zero-based page number
- `.join(joinConfig)` - Add join configuration
- `.joinWith(collection, localField, foreignField, alias)` - Simple join helper
- `.build()` - Build the query

#### Key-Value Operations

- `kvSet(key, value)` - Set a key-value pair
- `kvSetWithTtl(key, value, ttl)` - Set with expiration
- `kvGet(key)` - Get value by key
- `kvDelete(key)` - Delete a key
- `kvClear()` - Clear the entire KV store

#### Collection Operations

- `listCollections()` - List all collections
- `listUserCollections()` - List collections excluding internal chat/system
  collections
- `count(collection)` / `countDocuments(collection)` - Count every document in a
  collection exactly (`POST /api/count`; requires ekoDB server 0.84.0 or later)
- `countDocuments(collection, filter)` - Count the documents matching a filter
  exactly (requires ekoDB server 0.84.0 or later)
- `collectionExists(collection)` - Check if collection exists. Returns `false`
  only when the server answered and the collection is absent; any other failure
  throws. It lists the deployment's collections, so each call is proportional to
  their number.
- `deleteCollection(collection)` - Delete entire collection
- `createCollection(collection, schema)` - Create with schema
- `getSchema(collection)` - Get collection schema

#### Search Operations

- `search(collection, SearchQuery)` / `search(collection, queryText) { ... }` -
  Typed text/vector/hybrid search
- `search(collection, JsonObject)` - Raw search request and response

#### Transactions

Buffered, read-your-writes transactions. Statements issued with a
`transactionId` are staged and applied atomically at commit.

- `beginTransaction(isolationLevel?)` - Start a transaction, returns its id
- `commitTransaction(transactionId)` - Apply staged writes (may throw a
  retryable HTTP 409 conflict; see [Error Handling](#error-handling))
- `rollbackTransaction(transactionId)` - Discard staged writes
- `createSavepoint(transactionId, name)` - Create a savepoint
- `rollbackToSavepoint(transactionId, name)` - Roll back to a savepoint
- `releaseSavepoint(transactionId, name)` - Release a savepoint

Pass the `transactionId` parameter on reads/writes (insert / update / delete /
find / findById) to read and write within the transaction (read-your-writes).

#### WebSocket Operations

- `websocket(wsUrl)` - Create WebSocket client
- WebSocket client methods (full CRUD, 14 methods):
  - `findAll(collection)` - Get all records
  - `insert(collection, record, bypassRipple?)` - Insert record
  - `query(collection, filter?, sort?, limit?, skip?)` - Query
  - `findById(collection, id)` - Find by ID
  - `update(collection, id, record, bypassRipple?)` - Update
  - `delete(collection, id, bypassRipple?)` - Delete
  - `batchInsert(collection, records, bypassRipple?)` - Batch insert
  - `batchUpdate(collection, updates, bypassRipple?)` - Batch update
  - `batchDelete(collection, ids, bypassRipple?)` - Batch delete
  - `textSearch(collection, query, fields?, limit?)` - Full-text search
  - `distinctValues(collection, field, filter?)` - Distinct values
  - `updateWithAction(collection, id, action, field, value?)` - Atomic op
  - `createCollection(name, schema?)` - Create collection
  - `listCollections()` - List collections
  - `deleteCollection(name)` - Delete collection
  - `subscribe(collection, ...)` - Subscribe to mutation notifications
  - `unsubscribe(collection)` - Tear down a subscription
  - `cancelChat(chatId)` - Cancel an in-flight streaming chat
  - `close()` - Close connection
- Schema cache:
  - `SchemaCache(enabled, maxEntries, ttlMs)` - LRU cache
  - `extractRecordId(record, extraCandidates)` - Alias-aware ID extraction
  - `ws.extractId(collection, record)` - Cache-aware extraction

#### AI/Chat Operations

- `createChatSession(request)` - Create new chat session
- `chatMessage(chatId, request)` - Send message to chat
- `getChatSessionMessages(chatId, query)` - Get message history
- `getChatSession(chatId)` - Get session details
- `updateChatSession(chatId, request)` - Update session configuration
- `deleteChatSession(chatId)` - Delete chat session
- `listChatSessions(query)` - List all chat sessions
- `branchChatSession(request)` - Create session branch
- `mergeChatSessions(request)` - Merge multiple sessions
- `regenerateChatMessage(chatId, messageId)` - Regenerate AI response
- `updateChatMessage(chatId, messageId, request)` - Edit message
- `deleteChatMessage(chatId, messageId)` - Delete message
- `toggleForgottenMessage(chatId, messageId, request)` - Toggle forgotten status

#### Chat Models

- `getChatModels()` - Get all available chat models organized by provider as the
  raw `JsonObject`; the `providers` object carries each provider's status (`ok`,
  `not_configured`, `auth_failed`, `permission_denied`, `billing`,
  `rate_limited`, `unavailable`, `unreachable`, `request_error`) so a rejected
  key is distinguishable from a missing one
- `chatModels()` - The same, typed: `ChatModels` with the four lists and
  `providers: Map<String, ChatProviderStatus>` (`status: ChatProviderState`,
  `verified`, `httpStatus`, `message`, `modelCount`, `isUsable`); a status this
  build does not know decodes to `ChatProviderState.UNKNOWN`
- `getChatModel(provider)` - Get models for a specific provider (e.g., "openai",
  "anthropic")

#### User Functions

- `saveUserFunction(userFunction)` - Create a new user function
- `getUserFunction(label)` - Get user function by its label
- `listUserFunctions(tags?)` - List all user functions (optionally filter by
  tags)
- `updateUserFunction(label, userFunction)` - Update existing user function
- `deleteUserFunction(label)` - Delete user function by label

## Best Practices

### Connection Management

<!-- doc-snippets: given baseUrl: String; apiKey: String -->

```kotlin
// Create one client instance and reuse it
val client = EkoDBClient.builder()
    .baseUrl(baseUrl)
    .apiKey(apiKey)
    .timeout(30)
    .maxRetries(3)
    .build()

// Use the client throughout your application
// Close it when done
client.close()
```

`timeout(seconds)` bounds connecting and each request, and is also set as the
socket timeout, which the default engine does not use. If you pass an
`HttpClient` to `httpClient(...)`, its engine and plugins remain yours to
configure: include content negotiation and any desired compression, logging, or
WebSocket plugins. The builder still applies its timeout to that client. Close
the original supplied client separately when finished.

### Default Engine

The clients the SDK creates use Ktor's Java engine (`ktor-client-java`), which
runs on the JDK's `HttpClient`. TLS is the running JDK's: JDK 27 or newer
prefers hybrid `X25519MLKEM768` with classical fallback, and earlier releases
negotiate classical TLS (see the [TLS guide](../TLS.md)).

Earlier releases used Ktor's CIO engine. When upgrading:

- `ktor-client-cio` is no longer a dependency of this library. Code that names
  `CIO` itself must declare it.
- With no proxy configured, the JDK's client follows the JVM's proxy system
  properties, such as `https.proxyHost`.
- Certificates are checked against the JDK's trust settings.
- `java.net.http` does not exist on Android. There, pass a client with an
  Android or OkHttp engine to `httpClient(...)` and to `EkoDBAdminClient`.

`insert(..., bypassCache = false)` and
`update(..., bypassCache = true, selectFields = listOf("name"), excludeFields = listOf("secret"))`
send these options as query parameters. Omitted options leave the server
defaults in effect.

### Redirects

No request follows a redirect: not the token exchange, whose body is the API
key, and no other call or WebSocket upgrade, which carry the token. A server or
proxy that answers with a 301, 302, 303, 307, 308 or any other 3xx yields an
error, so use an address the server answers without a redirect.

The error is an `EkoDBHttpException` with the redirect `statusCode`, and it is
not retried (the admin client throws `IllegalStateException` naming the status).
Its message names the target without user information, query or fragment, and
says
`redirects are not followed; use an address the server answers without a redirect`.
Every `EkoDBAdminClient` refusal names the target's origin only, because an
admin path can hold a key. `health()` throws it for a redirected probe.
`healthStatus()` does not throw for that server, or for one it cannot reach, and
reports it as not reachable.

A client passed to `httpClient(...)`, to `EkoDBAdminClient` or to a
`WebSocketClient` you construct is copied so that it follows no redirect, and a
`HttpRequestRetry` plugin on it does not send a refused request again. Close
such a `WebSocketClient` to release its copy. Two things act outside the
client's reach: a plugin of your own that sends a failed request again, and
redirects an engine follows by itself, below Ktor. Ktor's CIO engine has no such
setting, and its OkHttp, Java, Apache5 and Android engines do not follow
redirects unless told to: do not turn that on (`followRedirects` in the OkHttp,
Java or Apache5 engine configuration, `instanceFollowRedirects` in the Android
one).

The server that answered with the redirect received the request and may already
have acted on it, so do not assume a refused write was not applied.

### Cached Token

`client.getCachedToken()` returns the token the client holds, or `null`, and
never contacts the server. The token is returned as cached, even when it is
about to expire or has expired; a request is what refreshes it. There is none
before the first exchange, after `clearTokenCache()`, and after a failed
`refreshToken()`, which clears the cache before it asks and which a request also
runs after a 401. A failed refresh of an expiring token leaves the old one
cached.

### Token Source

Give the builder `tokenSource` in place of `apiKey` when another service issues
and renews the token, so this application never holds the API key. The source is
a `suspend () -> String` that returns the current token.

<!-- doc-snippets: given fetchTokenFromYourService: suspend () -> String -->

```kotlin
val client = EkoDBClient.builder()
    .baseUrl("https://your-instance.example.com")
    .tokenSource { fetchTokenFromYourService() }
    .build()
```

- A client takes exactly one credential. `build()` throws
  `IllegalArgumentException` for a builder given both, or neither.
- The client never requests `/api/auth/token`. It calls the source when it has
  no token, when the cached one is within 60 seconds of its `exp` claim, and
  once after a 401. A token with no readable `exp` claim is kept for one hour.
- A 401 to a request, a stream open or a WebSocket upgrade replaces the token
  once and sends once more. A second 401 is thrown. Requests rejected together
  share one new token; a source that returns the rejected token again is asked
  again, at most once for each of them.
- If the source throws, or returns a blank token, the call fails with
  `TokenSourceException` and is not retried. Nothing is sent and there is no
  fallback.
- `clearTokenCache()` makes the next call ask the source, and `refreshToken()`
  asks it at once. Each `WebSocketClient.connect()` asks for the current token.
- The source must not call the client it was given to.

A client with an API key behaves as before. See
[ClientTokenSource.kt](../examples/kotlin/examples/ClientTokenSource.kt).

### Error Handling

The unreleased client exposes terminal HTTP errors as `EkoDBHttpException`. Use
`statusCode` for handling and `responseBody` for server diagnostics. Redact
credentials and tokens before logging the body or exception message.

<!-- doc-snippets: given record: Record -->

```kotlin
import io.ekodb.client.EkoDBHttpException

try {
    val result = client.insert("users", record)
    // Handle success
} catch (e: EkoDBHttpException) {
    println("Request failed with HTTP ${e.statusCode}")
    // Inspect e.responseBody; redact sensitive values before logging.
} catch (e: Exception) {
    // Handle authentication, transport, or decoding failures.
    println("Request failed: ${e.javaClass.simpleName}")
}
```

Transient server errors are retried with exponential backoff. Terminal client
errors are thrown immediately, after any applicable authentication refresh or
rate-limit handling. Exhausted server errors also throw `EkoDBHttpException`.

The calls that act on an existing transaction (`commitTransaction`,
`rollbackTransaction`, `createSavepoint`, `rollbackToSavepoint` and
`releaseSavepoint`) are handled differently. A failure throws
`EkoDBHttpException` whose `message` is the server's error text (the raw body
when it is not the JSON error) and whose `retryable` is the server's `retryable`
flag (`false` when absent or not a boolean). `retryable: true` means begin a new
transaction and run the work again. The client never re-sends these calls,
whatever the status or flag: a failed commit has already discarded its
transaction when the server answers, so a re-sent commit could only come back
404 and hide the real cause. Only a 401 is sent again, once, after refreshing
the token. A transport failure on these calls is not retried either.
`beginTransaction` and `getTransactionStatus` keep the normal retry policy
above: a begin refused with 429 or 503 started no transaction, and a status read
changes nothing, so both are retried like any other call.

```kotlin
val txId = client.beginTransaction()
// ... reads and writes that carry `transactionId = txId` ...

try {
    client.commitTransaction(txId)
} catch (e: EkoDBHttpException) {
    if (e.retryable) {
        // Begin a new transaction and run the work again.
    } else {
        println("Commit failed with HTTP ${e.statusCode}: ${e.message}")
    }
}
```

### Performance Tips

1. **Use Batch Operations** - For multiple inserts/updates/deletes
2. **Reuse Client** - Create one client instance and reuse it
3. **Set Appropriate Timeouts** - Configure timeouts based on your use case
4. **Use Pagination** - For large result sets, use `.limit()` and `.skip()`

## Requirements

- Kotlin 1.9.22 or higher
- JVM 17 or higher
- Coroutines support

### Goals, Tasks, and Agents

```kotlin
import io.ekodb.client.EkoDBClient
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val client = EkoDBClient.builder()
        .baseUrl("http://localhost:8080")
        .apiKey("your-api-key")
        .build()

    // Goals
    val goal = client.goalCreate(buildJsonObject {
        put("title", "Migrate data")
        put("status", "pending")
    })
    val goals = client.goalList()
    client.goalComplete("goal-id", buildJsonObject { put("summary", "Done") })

    // Agents
    val agent = client.agentCreate(buildJsonObject {
        put("name", "processor")
        put("llm_model", "gpt-4.1")
    })

    client.close()
}
```

### Schedules

```kotlin
// Create a schedule
val sched = client.createSchedule(buildJsonObject {
    put("name", "nightly")
    put("cron_expression", "0 0 2 * * *")
    put("function_label", "nightly_backup")
})

// Pause a schedule
client.pauseSchedule("sched-id")

// Run immediately
client.triggerSchedule("sched-id")

// How many schedules the server is running
val stats = client.getScheduleStats()
println(stats.activeSchedules)
```

### WebSocket Chat Streaming

<!-- doc-snippets: given chatId: String -->

```kotlin
import io.ekodb.client.ChatStreamEvent

val ws = client.websocket("ws://localhost:8080")

val events = ws.chatSend(chatId, "What is the capital of France?")
events.collect { event ->
    when (event) {
        is ChatStreamEvent.Chunk -> print(event.content)
        is ChatStreamEvent.End -> println("\nDone (context: ${event.contextWindow} tokens)")
        is ChatStreamEvent.ToolCall -> {
            // Run the tool the server asked for, then send back what it returned.
            val result = buildJsonObject { put("tool", event.toolName) }
            ws.sendToolResult(chatId, event.callId, true, result)
        }
        is ChatStreamEvent.Error -> println("Error: ${event.error}")
    }
}

ws.close()
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file
for details.

## Resources

- [GitHub Repository](https://github.com/ekoDB/ekodb-client)
- [ekoDB Documentation](https://ekodb.io/docs)
- [API Reference](https://ekodb.io/docs/api)

## API-key administration

The separate admin client exposes API-key creation, listing, revocation,
current-key permissions, and collection/KV grant reads and edits. See the
[shared admin contract](../ekodb-client-ts/ADMIN.md) for exact methods and
compatibility. Version 0.80.0 moves permission routes under
`/api/auth/keys/{id}/permissions`. A cached route probe supports both
generations, including new-route prereleases and pre-cap builds that report
0.79.2. New methods target `id` (or `me`) and return `{before, after}` changes.
PATCH omission preserves a limit, null clears it, and arrays replace it,
including an empty array. `get_permissions`/`getPermissions` retain the existing
admin/collection fields and add KV grants. Explicit legacy collection edits
retain the old secret-targeted shape only for detected legacy servers >=0.79.2.
Registration and listing expose optional ids for compatibility with older
replies. Prefer ids for revocation. Never log key records.

Stored-function call grants (`function_permissions` at registration and the
list, get, put and delete function-grant methods) and the function `run_as` /
`created_by` fields are described in the shared contract's
[stored-function call grants](../ekodb-client-ts/ADMIN.md#stored-function-call-grants)
section.

Permission-facet names must be well-formed Unicode. Unpaired UTF-16 surrogates
fail before HTTP; U+FFFD and valid supplementary-character pairs remain
accepted.

<!-- doc-snippets: given baseUrl: String; apiKey: String -->

```kotlin
import io.ekodb.client.admin.EkoDBAdminClient
import io.ekodb.client.admin.PermissionEdit
EkoDBAdminClient(baseUrl, apiKey).use { admin ->
    val permissions = admin.getPermissions()
}
// Update requests use PermissionEdit.Keep, PermissionEdit.Clear,
// or PermissionEdit.Set(listOf(...)); Set(emptyList()) is an exact empty list.
```

See the matching `client_admin` scenario in [examples](../examples). It is
read-only by default; `EKODB_ADMIN_LIVE=1` enables a uniquely labeled disposable
key lifecycle with guarded revocation and verified cleanup.

On a fresh server with no admin key yet,
`EkoDBAdminClient.registerBootstrapApiKey` registers the first key with the
bootstrap key as the registration credential. It takes the same
`CreateApiKeyRequest` and returns an `ApiKey`, makes no token exchange, and
sends the request once. Non-2xx answers throw an `IllegalStateException` that
names the HTTP status only.

<!-- doc-snippets: given baseUrl: String; bootstrapKey: String -->

```kotlin
import io.ekodb.client.admin.CreateApiKeyRequest
import io.ekodb.client.admin.EkoDBAdminClient
val key = EkoDBAdminClient.registerBootstrapApiKey(
    baseUrl,
    bootstrapKey,
    CreateApiKeyRequest(label = "first-admin", isAdmin = true),
)
```

## Hybrid TLS

The default engine uses the JDK's TLS, so connections prefer hybrid
`X25519MLKEM768` on JDK 27 or newer and fall back to classical key exchange. A
client you supply keeps its own engine's TLS. See
[Default Engine](#default-engine) and the [TLS guide](../TLS.md).
