# ekoDB Rust Client Library

**ekoDB is the Agentic Development Platform:** documents, key-value, vector and
full-text search, real-time WebSockets, stored database and API functions, and
native MCP access, in one platform.

## Start in 60 seconds

1. Create a cloud instance at [app.ekodb.io](https://app.ekodb.io), or run the
   ekoDB server locally.
2. Install the Rust client: `cargo add ekodb_client`
3. Point the client at your instance and run a first example.

## What are you building?

Each solution has a runnable Rust example. The
[solution-first catalog](https://github.com/ekoDB/ekodb-client/blob/main/examples/README.md#solution-first-catalog)
lists the same scenarios for every SDK:

- Stored functions, RAG and vector search, AI chat and streaming tools
- Agents, goals and schedules, transactions, CRUD and schemas
- Real-time WebSockets, key-value and caching, joins and queries

Browse the Rust examples:
[examples/rust/examples](https://github.com/ekoDB/ekodb-client/tree/main/examples/rust/examples)

Official Rust client library for [ekoDB](https://ekodb.io) - A high-performance
database with intelligent caching, real-time capabilities, AI integration, and
automatic optimization.

[![Crates.io](https://img.shields.io/crates/v/ekodb_client.svg)](https://crates.io/crates/ekodb_client)
[![Documentation](https://docs.rs/ekodb_client/badge.svg)](https://docs.rs/ekodb_client)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Features

- ✅ **Async/Await**: Built on Tokio for high-performance async operations
- ✅ **Type-Safe**: Strong typing with Rust's type system and comprehensive
  error handling
- ✅ **Auto-Retry**: Automatic retry with exponential backoff for transient
  failures (429, 503, timeouts)
- ✅ **Connection Pooling**: Efficient HTTP connection management
- ✅ **Query Builder**: Fluent API for building complex queries with operators,
  sorting, and pagination
- ✅ **Search**: Full-text search, vector search, and hybrid search with scoring
- ✅ **AI Chat**: Natural language queries with context-aware AI responses
  (OpenAI, Anthropic, Perplexity)
- ✅ **Schema Management**: Define and enforce data schemas with validation
- ✅ **WebSocket Support**: Real-time queries and subscriptions with automatic
  reconnection
- ✅ **Batch Operations**: Efficient bulk inserts, updates, and deletes
- ✅ **TTL Support**: Automatic document expiration with time-to-live
- ✅ **Key-Value Operations**: Simple key-value store operations
- ✅ **Collection Management**: Create, list, count, and delete collections
- ✅ **Token Caching**: Automatic authentication token management and refresh

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
ekodb_client = "0.42.0"
tokio = { version = "1", features = ["full"] }
```

The development lockfiles include rustls 0.23.48, rustls-webpki 0.103.16,
webpki-roots 1.0.10 or newer, and Tokio 1.53.3 or newer. Applications maintain
their own `Cargo.lock`: refresh these transitive TLS dependencies and rebuild
deployed binaries to pick up the certificate trust-store updates. The SDK also
requires `url` 2.5.9 or newer. The retained `rustix` entry in the root lockfile
is updated to 1.1.6.

## Quick Start

```rust
use ekodb_client::{Client, QueryBuilder, Record};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a client (automatically handles authentication)
    let client = Client::builder()
        .base_url("http://localhost:8080")
        .api_key("your-api-key")
        .build()?;

    // Insert a record
    let mut record = Record::new();
    record.insert("name", "John Doe");
    record.insert("age", 30);
    record.insert("email", "john@example.com");

    let result = client.insert("users", record, None).await?;
    println!("Inserted: {:?}", result);

    // Query with the builder
    let query = QueryBuilder::new()
        .gte("age", 18)
        .eq("status", "active")
        .limit(10)
        .build();

    let users = client.find("users", query, None).await?;
    println!("Found {} users", users.len());

    Ok(())
}
```

## Configuration

### Environment Variables

You can configure the client using environment variables:

```bash
export API_BASE_URL="http://localhost:8080"
export API_BASE_KEY="your-api-key"

# Run an example (from the repository root)
cargo run --manifest-path examples/rust/Cargo.toml --example client_simple_crud
```

```rust
use ekodb_client::Client;
use std::env;
use std::time::Duration;

let client = Client::builder()
    .base_url(env::var("API_BASE_URL")?)
    .api_key(env::var("API_BASE_KEY")?)
    .timeout(Duration::from_secs(30))
    .max_retries(3)
    .build()?;
```

### Redirects

No request follows a redirect: not the token exchange, whose body is the API
key, and no other call or WebSocket upgrade, which carry the token. A server or
proxy that answers with a 301, 302, 303, 307, 308 or any other 3xx yields an
error, so use an address the server answers without a redirect.

The error is `Error::Api` with the redirect status, and it is not retried. Its
message names the target without user information, query or fragment, and says
`redirects are not followed; use an address the server answers without a redirect`.
Every `AdminClient` refusal names the target's origin only, because an admin
path can hold a key. `health()` returns it for a redirected probe.
`health_status()` never fails: it reports that server, like one it cannot reach,
as not reachable.

The server that answered with the redirect received the request and may already
have acted on it, so do not assume a refused write was not applied.

```rust
use ekodb_client::Error;

if let Err(Error::Api { code: 300..=399, message }) = client.list_collections().await {
    eprintln!("redirect refused: {message}");
}
```

### Cached Token

`client.cached_token().await` returns the token the client holds, or `None`, and
never contacts the server. The token is returned as cached, even when it is
about to expire or has expired; `get_token()` is what refreshes it. There is
none before the first exchange, after `clear_token_cache()`, and after a failed
`refresh_token()`, which clears the cache before it asks and which a request
also runs after a 401. A failed refresh of an expiring token leaves the old one
cached. `AuthManager::cached_token` is the same reading.

```rust
if let Some(token) = client.cached_token().await {
    // Use it without asking the server for one.
}
```

### Token Source

Give the builder `token_source` in place of `api_key` when another service
issues and renews the token, so this application never holds the API key. The
source is an async function that returns the current token.

```rust
async fn current_token() -> Result<String, std::io::Error> {
    // Ask the service that issues the token.
    Ok("a.jwt.token".to_string())
}

let client = Client::builder()
    .base_url("https://your-instance.example.com")
    .token_source(current_token)
    .build()?;
```

- A client takes exactly one credential. `build()` returns
  `Error::InvalidConfig` for a builder given both, or neither.
- The client never requests `/api/auth/token`. It asks the source when it has no
  token, when the cached one is within 60 seconds of its `exp` claim, and once
  after a 401. A token with no readable `exp` claim is kept for one hour.
- A 401 to a request, a stream open or a WebSocket handshake replaces the token
  once and sends once more. A second 401 is returned. Requests rejected together
  share one new token; a source that returns the rejected token again is asked
  again, at most once for each of them.
- An error or an empty token from the source fails the call with
  `Error::Authentication`. Nothing is sent and there is no fallback.
- `clear_token_cache()` makes the next call ask the source, and
  `refresh_token()` asks it at once. Each WebSocket connect and reconnect asks
  for the current token.
- The source must not call the client it was given to.

A client with an API key behaves as before. See
[client_token_source.rs](../examples/rust/examples/client_token_source.rs).

## Examples

### CRUD Operations

```rust
use ekodb_client::{Client, FieldType, Record};

// Insert
let mut user = Record::new();
user.insert("name", "Alice");
user.insert("age", 25);
let inserted = client.insert("users", user, None).await?;

// Extract ID from response
let user_id = if let Some(FieldType::String(id)) = inserted.get("id") {
    id.clone()
} else {
    return Err("No ID returned".into());
};

// Find by ID
let user = client.find_by_id("users", &user_id, None).await?;

// Update
let mut updates = Record::new();
updates.insert("age", 26);
let updated = client.update("users", &user_id, updates, None).await?;

// Delete
client.delete("users", &user_id, None).await?;
```

### Query Builder

```rust
use ekodb_client::QueryBuilder;
use serde_json::json;

// Simple queries
let query = QueryBuilder::new()
    .eq("status", "active")
    .gte("age", 18)
    .lt("age", 65)
    .build();

let results = client.find("users", query, None).await?;

// Complex queries with sorting and pagination
let query = QueryBuilder::new()
    .in_array("status", vec![json!("active"), json!("pending")])
    .ends_with("email", "@example.com")
    .sort_desc("created_at")
    .limit(20)
    .skip(0)
    .build();

let results = client.find("users", query, None).await?;
```

### Batch Operations

```rust
use ekodb_client::BatchBuilder;

// Create records for batch insert
let mut user1 = Record::new();
user1.insert("name", "Alice");
user1.insert("email", "alice@example.com");

let mut user2 = Record::new();
user2.insert("name", "Bob");
user2.insert("email", "bob@example.com");

// Build and execute batch
let batch = BatchBuilder::new()
    .add(user1)
    .add(user2)
    .build();

// `successful` holds the IDs the server wrote. `failed` holds each refused row
// with the server's reason: a refused row is never reported as written.
let results = client.batch_insert("users", batch, None).await?;
println!("Batch completed: {} successful, {} failed",
    results.successful.len(), results.failed.len());
for failure in &results.failed {
    eprintln!("refused {:?}: {}", failure.id, failure.error);
}
```

### WebSocket Operations

```rust
// Connect via convenience method (derives WS URL, attaches schema cache)
let ws = client.connect_ws().await?;

// Full CRUD over WebSocket (14 methods — same as REST, zero HTTP overhead)
let record = ws.insert("users", json!({"name": "Alice", "email": "a@b.com"}), None).await?;
let results = ws.query("users", Some(json!({
    "type": "Condition",
    "content": {"field": "status", "operator": "Eq", "value": "active"}
})), None, None, None).await?;
let user = ws.find_by_id("users", "record_id").await?;
ws.update("users", "record_id", json!({"name": "Updated"}), None).await?;
ws.delete("users", "record_id", None).await?;

// Batch operations
ws.batch_insert("logs", vec![json!({"msg": "a"}), json!({"msg": "b"})], None).await?;
ws.batch_delete("logs", vec!["id1".into(), "id2".into()], None).await?;

// Search + collection management
let hits = ws.text_search("docs", "rust async", None, Some(10)).await?;
let collections = ws.list_collections().await?;
ws.create_collection("new_coll", None).await?;

// Atomic field actions
ws.update_with_action("counters", "page_views", "increment", "count", Some(json!(1))).await?;
```

### Schema Cache

```rust
// Enable at client creation — caches primary_key_alias per collection
let client = Client::builder()
    .base_url("https://your-instance.example.com")
    .api_key("key")
    .schema_cache(true)           // enable LRU cache (default: off)
    .schema_cache_ttl(300)        // TTL in seconds (default: 5 min)
    .schema_cache_max(100)        // max collections (default: 100)
    .build()?;

// Extract record IDs correctly regardless of primary_key_alias config
let record = json!({"id": "user-1", "name": "Alice"});
let id = client.extract_id("users", &record);

// Cache auto-invalidates via WS SchemaChanged events when connected
let ws = client.connect_ws().await?;  // attaches cache automatically
```

### SSE Subscriptions

```rust
// Subscribe to mutations via SSE (works behind reverse proxies that block WS)
let mut rx = client.subscribe_sse("orders", None, None).await?;
while let Some(event) = rx.recv().await {
    println!("Mutation: {} on {}", event.event, event.collection);
}
```

To stop a subscription, drop the receiver or call `rx.close()`. Either one ends
the background task and closes the HTTP stream at once, even when no event is
arriving; after `close()`, events already buffered can still be read and
`recv()` then returns `None`. To cancel while the subscription is still being
opened, drop the `subscribe_sse` future (for example with `tokio::time::timeout`
or `tokio::select!`).

```rust
let mut rx = client.subscribe_sse("orders", None, None).await?;
// ... later, from the code that owns `rx`:
rx.close(); // or drop(rx)
```

### TTL (Time-To-Live) Support

```rust
use ekodb_client::options::InsertOptions;

// Insert with 1 hour TTL
let record = Record::new()
    .field("name", "Session Data")
    .field("token", "abc123");

client
    .insert("sessions", record, Some(InsertOptions::new().ttl("1h")))
    .await?;

// Insert with 5 minutes TTL
let data = Record::new().field("value", "computed");
client
    .insert("cache", data, Some(InsertOptions::new().ttl("5m")))
    .await?;

// Supported TTL formats: "30s", "5m", "1h", "2d"
```

### Key-Value Operations

```rust
// Set a key-value pair (the last argument is an optional TTL)
client.kv_set("session:user123", json!({
    "userId": 123,
    "username": "john_doe"
}), None).await?;

// Get a value
let session = client.kv_get("session:user123").await?;

// Delete a key
client.kv_delete("session:user123").await?;

// Set with TTL
let product_data = json!({"name": "Widget", "price": 9.99});
client.kv_set("cache:product:1", product_data, Some("1h")).await?;
```

### Search Operations

```rust
use ekodb_client::SearchQuery;

// Basic text search
let search = SearchQuery::new("programming")
    .min_score(0.1)
    .limit(10);

let results = client.search("articles", search).await?;
for result in results.results {
    println!("Score: {:.4} - {:?}", result.score, result.record.get("title"));
}

// Search with field weights: fields are comma-separated, weights are
// comma-separated `field:weight` pairs
let search = SearchQuery::new("rust database")
    .fields("title,description")
    .weights("title:2.0,description:1.0")
    .limit(5);

let results = client.search("articles", search).await?;
```

For directional matching, store two indexed `Vector` fields per record:
`query_embedding` for a need and `document_embedding` for a complementary offer.
Use the same source query vector with `.vector_field("document_embedding")` to
find offers, or `.vector_field("query_embedding")` to find similar needs. Both
fields need compatible dimensions and a shared dual-encoder model space; the
orthogonal vectors in
[client_search.rs](../examples/rust/examples/client_search.rs) only demonstrate
field selection. That live example asserts different top records for the two
searches.

### AI Chat Integration

```rust
use ekodb_client::{ChatMessageRequest, CollectionConfig, CreateChatSessionRequest};

// Create a chat session
let session_request = CreateChatSessionRequest::new("openai")
    .model("gpt-4.1")
    .system_prompt("You are a helpful assistant.")
    .collection(CollectionConfig {
        collection_name: "documentation".to_string(),
        fields: vec![],
        search_options: None,
    })
    .max_context_messages(10);

let session = client.create_chat_session(session_request).await?;

// Send a message
let message = ChatMessageRequest::new("What is ekoDB?");
let response = client.chat_message(&session.chat_id, message).await?;

println!("AI Response: {}", response.responses[0]);
println!("Context snippets: {}", response.context_snippets.len());
```

### Chat Models API

```rust
// Get all available chat models by provider
let models = client.get_chat_models().await?;
println!("OpenAI models: {:?}", models.openai);
println!("Anthropic models: {:?}", models.anthropic);
println!("Perplexity models: {:?}", models.perplexity);
println!("Gemini models: {:?}", models.gemini);
// Why each list looks the way it does: a rejected key reports
// `auth_failed`, a missing one `not_configured`.
for (provider, status) in &models.providers {
    println!("{provider}: {} (verified: {})", status.status, status.verified);
}

// Get models for a specific provider
let openai_models = client.get_chat_model("openai").await?;
for model in openai_models {
    println!("  - {}", model);
}
```

### User Functions API

```rust
use ekodb_client::{Function, ParameterDefinition, UserFunction};

// Create a user function using the builder pattern
let user_func = UserFunction::new("get_active_users", "Get Active Users")
    .with_description("Fetches all users and filters by active status")
    .with_version("1.0.0")
    .with_parameter(ParameterDefinition {
        name: "collection".to_string(),
        required: true,
        description: Some("Collection to query".to_string()),
        default: None,
    })
    .with_function(Function::FindAll {
        collection: "{{collection}}".to_string(),
    })
    .with_tag("users")
    .with_tag("query");

let func_id = client.save_user_function(user_func).await?;
println!("Created user function: {}", func_id);

// Get a user function by label
let func = client.get_user_function("get_active_users").await?;
println!("Retrieved: {} - {}", func.label, func.name);

// List all user functions (optionally filter by tags)
let all_funcs = client.list_user_functions(None).await?;
let tagged = client.list_user_functions(Some(vec!["users".to_string()])).await?;

// Update a user function
let updated_func = UserFunction::new("get_active_users", "Get Active Users")
    .with_description("Updated description")
    .with_version("1.0.1");
client.update_user_function("get_active_users", updated_func).await?;

// Delete a user function
client.delete_user_function("get_active_users").await?;
```

### Schema Management

```rust
use ekodb_client::{FieldTypeSchema, Schema};

// Create a collection with schema
let schema = Schema::new()
    .add_field("title", FieldTypeSchema::new("String").required())
    .add_field("email", FieldTypeSchema::new("String").required())
    .add_field("age", FieldTypeSchema::new("Integer"))
    .add_field("status", FieldTypeSchema::new("String"));

client.create_collection("users", schema).await?;

// Get schema
let schema = client.get_schema("users").await?;
for (name, field) in &schema.fields {
    println!("Field: {} - Type: {}", name, field.field_type);
}
```

### Collection Management

```rust
// List all collections
let collections = client.list_collections().await?;
println!("Collections: {:?}", collections);

// Count documents in a collection: exact, however many there are
// (requires ekoDB server 0.84.0 or later)
let count = client.count_documents("users").await?;
println!("Total users: {}", count);

// Count only the documents that match a filter
let active = client
    .count_documents_where(
        "users",
        json!({
            "type": "Condition",
            "content": {"field": "status", "operator": "Eq", "value": "active"}
        }),
    )
    .await?;

// Check if collection exists
let exists = client.collection_exists("users").await?;

// Delete a collection
client.delete_collection("old_data").await?;
```

### Query Indexes

The query index helpers call admin-only endpoints, so they need an API key with
admin rights; an ordinary key cannot use them.

```rust
use ekodb_client::{QueryIndexRequest, QueryIndexType};

// A unique composite index: one membership per person per club.
// The server refuses it with a 409 that names the values, if stored
// records already repeat a combination.
let index = client
    .create_query_index(
        "memberships",
        &QueryIndexRequest {
            label: "one_membership_per_person".into(),
            fields: vec!["person_id".into(), "club_id".into()],
            index_type: QueryIndexType::Hash,
            unique: true,
            sparse: false,
        },
    )
    .await?;
println!("created {} on {:?}", index.label, index.fields);

// List the indexes on a collection, single-field and composite
for index in client.list_query_indexes("memberships").await? {
    println!("{}: {:?}", index.label, index.fields);
}

// A composite index is deleted by the same fields, in the order it was created
client
    .delete_query_index("memberships", &["person_id", "club_id"])
    .await?;
```

### Error Handling

```rust
use ekodb_client::Error;

let record = Record::new().field("name", "Alice");

match client.insert("users", record, None).await {
    Ok(result) => println!("Success: {:?}", result),
    Err(Error::RateLimit { retry_after_secs }) => {
        println!("Rate limited. Retry after {} seconds", retry_after_secs);
    }
    Err(Error::Authentication(msg)) => {
        println!("Authentication failed: {}", msg);
    }
    Err(Error::NotFound) => {
        println!("Record not found");
    }
    Err(e) => {
        println!("Error: {}", e);
    }
}
```

The calls that act on an existing transaction (`commit_transaction`,
`rollback_transaction`, `create_savepoint`, `rollback_to_savepoint` and
`release_savepoint`) return `Error::Transaction { code, message, retryable }` on
failure: the HTTP status, the server's error text (the raw body when it is not
the JSON error) and the server's `retryable` flag (`false` when absent or not a
boolean). `retryable: true` means begin a new transaction and run the work
again. The client never re-sends these calls, whatever the status or flag: a
failed commit has already discarded its transaction when the server answers, so
a re-sent commit could only come back 404 and hide the real cause.
`Error::is_retryable()` is therefore `false` for every `Error::Transaction`.
Only a `401` is sent again: it is still `Error::TokenExpired`, refreshed and
re-sent once. `begin_transaction` and `get_transaction_status` keep the normal
retry policy and error variants: a begin refused with `429` or `503` started no
transaction, and a status read changes nothing, so both are retried like any
other call and fail with `Error::RateLimit`, `Error::ServiceUnavailable`,
`Error::NotFound` or `Error::Api`.

```rust
let tx_id = client.begin_transaction(None).await?;
// ... reads and writes that carry `tx_id` ...

match client.commit_transaction(&tx_id).await {
    Ok(()) => println!("Committed"),
    Err(Error::Transaction { retryable: true, .. }) => {
        // Begin a new transaction and run the work again.
    }
    Err(Error::Transaction { code, message, .. }) => {
        println!("Commit failed ({}): {}", code, message);
    }
    Err(e) => println!("Error: {}", e),
}
```

## Supported Data Types

ekoDB supports the following data types:

### Primitive Types

- `String` - Text data
- `Integer` - 64-bit signed integers
- `Float` - 64-bit floating point numbers
- `Number` - Flexible numeric type (Integer, Float, or Decimal)
- `Boolean` - True/false values
- `Decimal` - High-precision decimal numbers for financial calculations
- `Null` - Explicit null values

### Date/Time Types

- `DateTime` - ISO-8601 formatted timestamps
- `Duration` - Time durations (e.g., "30s", "5m", "1h")

### Identifier Types

- `UUID` - Universally unique identifiers (auto-validated)

### Collection Types

- `Object` - Nested structures (HashMap)
- `Array` - Ordered collections
- `Set` - Unordered collections (automatically deduplicated by server)
- `Vector` - Vector embeddings for similarity search

### Binary Types

- `Binary` - Binary data (base64 encoded)
- `Bytes` - Raw byte arrays

## Running Examples

The repository includes runnable examples for each feature. They are a separate
package under `examples/rust`:

```bash
# Set environment variables
export API_BASE_URL="http://localhost:8080"
export API_BASE_KEY="your-api-key"

# Run individual examples
cd examples/rust
cargo run --example client_simple_crud
cargo run --example client_batch_operations
cargo run --example client_kv_operations
cargo run --example client_collection_management
cargo run --example client_document_ttl
cargo run --example client_simple_websocket
cargo run --example client_websocket_ttl
cargo run --example client_query_builder
cargo run --example client_search
cargo run --example client_schema
cargo run --example client_chat_basic
cargo run --example client_chat_sessions
cargo run --example client_chat_advanced
cargo run --example client_chat_models
cargo run --example client_user_functions
```

### Available Examples

#### Basic Operations

- **client_simple_crud** - Basic CRUD operations (Create, Read, Update, Delete)
- **client_batch_operations** - Bulk insert, update, and delete operations
- **client_kv_operations** - Key-value store operations with TTL
- **client_collection_management** - Collection listing, counting, and deletion
- **client_document_ttl** - Documents with automatic expiration

#### Real-time & WebSocket

- **client_simple_websocket** - Real-time queries via WebSocket
- **client_websocket_ttl** - WebSocket queries with TTL documents

#### Advanced Queries & Search

- **client_query_builder** - Complex queries with operators, sorting, and
  pagination
- **client_search** - Full-text search, vector search, and hybrid search

#### Schema & Data Modeling

- **client_schema** - Define and enforce data schemas

#### AI Chat Integration

- **client_chat_basic** - Simple AI chat with context search
- **client_chat_sessions** - Multi-turn conversations with session management
- **client_chat_advanced** - Advanced chat features with streaming and context
  control
- **client_chat_models** - List available AI models by provider

#### User Functions

- **client_user_functions** - CRUD operations for reusable user functions

All examples are located in `examples/rust/examples/` directory.

## API Reference

### Client Methods

#### Document Operations

- `insert(collection, record, options)` - Insert a document; `options` is an
  `Option<InsertOptions>`
- `InsertOptions::new().ttl(ttl)` - The insert option that sets an expiration
- `find_by_id(collection, id, bypass_ripple)` - Find document by ID
- `find_by_id_with_projection(collection, id, select_fields, exclude_fields)` -
  Find by ID with field projection
- `find(collection, query, bypass_ripple)` - Query documents with filters
- `find_all(collection, limit)` - Get up to `limit` documents of a collection
- `update(collection, id, record, options)` - Update a document; `options` is an
  `Option<UpdateOptions>`
- `delete(collection, id, bypass_ripple)` - Delete a document
- `delete_with_options(collection, id, options)` - Delete with options (e.g.
  bypass ripple, transaction id)

#### Batch Operations

- `batch_insert(collection, records, bypass_ripple)` - Bulk insert; returns a
  `BatchResult` with the written `successful` IDs and the refused `failed` rows
- `batch_update(collection, updates, bypass_ripple)` - Bulk update; returns a
  `BatchResult`
- `batch_delete(collection, ids, bypass_ripple)` - Bulk delete; returns a
  `BatchResult`

#### Query Building

- `QueryBuilder::new()` - Create a new query builder
- `.eq(field, value)` - Equal to
- `.ne(field, value)` - Not equal to
- `.gt(field, value)` - Greater than
- `.gte(field, value)` - Greater than or equal
- `.lt(field, value)` - Less than
- `.lte(field, value)` - Less than or equal
- `.in_array(field, values)` - In array
- `.nin(field, values)` - Not in array
- `.sort_asc(field)` / `.sort_desc(field)` - Sorting
- `.limit(n)` / `.skip(n)` - Pagination
- `.build()` - Build the query

#### Search Operations

- `search(collection, search_query)` - Full-text search
- `SearchQuery::new(query)` - Create search query
- `.fields(fields)` - Fields to search, comma-separated (`"title,description"`)
- `.weights(weights)` - Field weights for scoring, comma-separated
  `field:weight` pairs (`"title:2.0,description:1.0"`)
- `.min_score(score)` - Minimum relevance score
- `.limit(n)` - Maximum results

#### AI Chat Operations

- `create_chat_session(request)` - Create a new chat session
- `chat_message(chat_id, message)` - Send a chat message
- `get_chat_session_messages(chat_id, query)` - Get message history
- `list_chat_sessions(query)` - List all chat sessions
- `update_chat_session(chat_id, request)` - Update session configuration
- `delete_chat_session(chat_id)` - Delete a chat session

#### Chat Models

- `get_chat_models()` - Get all available chat models by provider, with a
  per-provider `providers` status map (`ok`, `not_configured`, `auth_failed`,
  `permission_denied`, `billing`, `rate_limited`, `unavailable`, `unreachable`,
  `request_error`) so a rejected key is distinguishable from a missing one
- `get_chat_model(provider)` - Get models for a specific provider (e.g.,
  "openai", "anthropic")

#### User Functions

- `save_user_function(user_function)` - Create a new user function
- `get_user_function(label)` - Get a user function by label
- `list_user_functions(tags)` - List all user functions (optionally filter by
  tags)
- `update_user_function(label, user_function)` - Update a user function
- `delete_user_function(label)` - Delete a user function

#### Schema Management

- `create_collection(collection, schema)` - Create collection with schema
- `get_schema(collection)` - Get collection schema
- `update_schema_constraints(collection, constraints)` - Update the constraints
  of fields in a collection schema
- `Schema::new()` - Create a new schema
- `.add_field(name, field_type)` - Add field to schema
- `FieldTypeSchema::new(type)` - Create field type
- `.required()` - Mark field as required

#### Key-Value Operations

- `kv_set(key, value, ttl)` - Set a key-value pair; `ttl` is `None` or
  `Some("1h")` for an expiration
- `kv_get(key)` - Get value by key
- `kv_delete(key)` - Delete a key
- `kv_clear()` - Clear the entire KV store

#### Collection Operations

- `list_collections()` - List all collections
- `list_user_collections()` - List collections excluding internal chat/system
  collections
- `count_documents(collection)` - Count every document in a collection exactly
  (`POST /api/count`; requires ekoDB server 0.84.0 or later)
- `count_documents_where(collection, filter)` - Count the documents matching a
  filter exactly (requires ekoDB server 0.84.0 or later)
- `collection_exists(collection)` - Check if a collection exists. `Ok(false)`
  only when the server answered without it; any other failure is an `Err`. It
  lists the deployment's collections, so each call is proportional to their
  number.
- `delete_collection(collection)` - Delete entire collection

#### Transactions

Buffered, read-your-writes transactions. Statements issued with a
`transaction_id` are staged and applied atomically at commit.

- `begin_transaction(isolation_level: Option<&str>)` - Start a transaction and
  return its id; pass `None` to use the server default
- `commit_transaction(transaction_id)` - Apply staged writes (may return a
  retryable HTTP 409 conflict as `Error::Transaction`)
- `rollback_transaction(transaction_id)` - Discard staged writes
- `create_savepoint(transaction_id, name)` - Create a savepoint
- `rollback_to_savepoint(transaction_id, name)` - Roll back to a savepoint
- `release_savepoint(transaction_id, name)` - Release a savepoint

Pass a `transaction_id` on reads/writes to read and write within the transaction
(read-your-writes).

#### WebSocket Operations

- `websocket(url)` - Connect to WebSocket endpoint
- `ws_client.query(collection, filter, sort, limit, skip)` - Query via WebSocket
- `ws_client.find_all(collection)` - Get all via WebSocket
- `ws_client.unsubscribe(collection)` - Tear down a subscription
- `ws_client.cancel_chat(chat_id)` - Cancel an in-flight streaming chat

### Goals, Tasks & Agents

```rust
use ekodb_client::Client;
use serde_json::json;

// Create a goal
let goal = client.goal_create(json!({
    "title": "Migrate user data",
    "description": "Move users from legacy to new schema",
    "status": "pending",
})).await?;

// List goals
let goals = client.goal_list().await?;

// Complete a goal (moves to pending_review)
client.goal_complete("goal-id", json!({
    "summary": "All records migrated"
})).await?;

// Approve or reject
client.goal_approve("goal-id").await?;
client.goal_reject("goal-id", json!({
    "reason": "Missing validation"
})).await?;

// Goal step lifecycle
client.goal_step_start("goal-id", 0).await?;
client.goal_step_complete("goal-id", 0, json!({
    "result": "done"
})).await?;

// Tasks
let task = client.task_create(json!({
    "title": "Backup DB",
    "schedule": "0 0 * * *",
})).await?;
client.task_start("task-id").await?;
client.task_succeed("task-id", json!({
    "records": 1500
})).await?;
client.task_pause("task-id").await?;
client.task_resume("task-id", json!({})).await?;

// Agents
let agent = client.agent_create(json!({
    "name": "data-processor",
    "llm_model": "gpt-4.1",
})).await?;
let agents = client.agent_list().await?;
client.agent_get_by_name("data-processor").await?;
client.agents_by_deployment("deploy-id").await?;
```

### Schedule Management

```rust
use serde_json::json;

// Create a schedule
let sched = client.create_schedule(json!({
    "name": "nightly-backup",
    "cron_expression": "0 0 2 * * *",
    "function_label": "nightly_backup",
})).await?;

// List, get, update
let schedules = client.list_schedules().await?;
client.get_schedule("sched-id").await?;
client.update_schedule("sched-id", json!({
    "cron_expression": "0 0 3 * * *"
})).await?;

// Pause and resume
client.pause_schedule("sched-id").await?;
client.resume_schedule("sched-id").await?;

// Run immediately
client.trigger_schedule("sched-id").await?;

// Delete
client.delete_schedule("sched-id").await?;

// How many schedules the server is running
let stats = client.get_schedule_stats().await?;
println!("{}", stats.active_schedules);
```

### WebSocket Chat Streaming

<!-- doc-snippets: given chat_id: &str -->

```rust
use ekodb_client::websocket::ChatStreamEvent;

// Connect to WebSocket
let ws = client.websocket("ws://localhost:8080/ws").await?;

// Send a chat message and stream events
let mut event_stream = ws
    .chat_send(chat_id, "What is the capital of France?")
    .await?;

while let Some(event) = event_stream.recv().await {
    match event {
        ChatStreamEvent::Chunk(text) => {
            print!("{}", text);
        }
        ChatStreamEvent::End { execution_time_ms, context_window, .. } => {
            println!(
                "\nDone in {}ms (context window: {:?} tokens)",
                execution_time_ms, context_window
            );
        }
        ChatStreamEvent::ToolCall { call_id, tool_name, arguments } => {
            // Run the tool the server asked for, then send back what it returned.
            let result = json!({"tool": tool_name, "arguments": arguments});
            ws.send_tool_result(chat_id, &call_id, true, Some(result), None)
                .await?;
        }
        ChatStreamEvent::Error(error) => {
            eprintln!("Error: {}", error);
        }
    }
}
```

## Best Practices

### Connection Management

<!-- doc-snippets: given base_url: String; api_key: String -->

```rust
// Create one client instance and reuse it
let client = Client::builder()
    .base_url(&base_url)
    .api_key(&api_key)
    .timeout(Duration::from_secs(30))
    .max_retries(3)
    .build()?;

// The client is thread-safe and can be cloned cheaply
let client_clone = client.clone();
```

### Handling Errors Gracefully

```rust
use ekodb_client::Error;

let record = Record::new().field("name", "Alice");

match client.insert("users", record, None).await {
    Ok(result) => {
        // Handle success
    }
    Err(Error::RateLimit { retry_after_secs }) => {
        // Wait and retry
        tokio::time::sleep(Duration::from_secs(retry_after_secs)).await;
    }
    Err(Error::Authentication(msg)) => {
        // Handle authentication error
    }
    Err(e) => {
        // Handle other errors
    }
}
```

### Performance Tips

1. **Use Batch Operations** - For multiple inserts/updates/deletes, use batch
   operations instead of individual calls
2. **Reuse Client** - Create one client instance and reuse it across your
   application
3. **Set Appropriate Timeouts** - Configure timeouts based on your use case
4. **Use Pagination** - For large result sets, use `.limit()` and `.skip()` to
   paginate
5. **Index Fields** - Use schema management to define indexes on frequently
   queried fields
6. **Cache Tokens** - The client automatically caches authentication tokens

### Collection Cleanup

All client examples follow a cleanup convention to prevent test pollution:

<!-- doc-snippets: given collection: &str -->

```rust
// At the end of your example/test
println!("\n=== Cleanup ===");
client.delete_collection(collection).await?;
println!("✓ Deleted collection");
```

## Troubleshooting

### Authentication Errors

If you see authentication errors:

- Verify your API key is correct
- Check that the ekoDB server is running
- Ensure the API key is registered with the server

### Connection Timeouts

If requests are timing out:

- Increase the timeout: `.timeout(Duration::from_secs(60))`
- Check network connectivity
- Verify the server URL is correct

### Rate Limiting

The client automatically retries on rate limits (429), but you can also handle
them manually:

```rust
let result = client.find_by_id("users", "user-1", None).await;

if let Err(Error::RateLimit { retry_after_secs }) = result {
    tokio::time::sleep(Duration::from_secs(retry_after_secs)).await;
    // Retry the operation
}
```

## License

This project is licensed under the MIT License ([LICENSE](LICENSE) or
[opensource.org/licenses/MIT](http://opensource.org/licenses/MIT)).

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Resources

- [API Reference](https://docs.rs/ekodb_client)
- [GitHub Repository](https://github.com/ekoDB/ekodb-client)
- [Examples](https://github.com/ekoDB/ekodb-client/tree/main/examples/rust/examples)
- [crates.io Package](https://crates.io/crates/ekodb_client)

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

<!-- doc-snippets: given base_url: String; api_key: String -->

```rust
use ekodb_client::admin::{AdminClient, PermissionEdit, UpdateApiKeyCollectionPermissionsRequest};
let admin = AdminClient::new(&base_url, &api_key)?;
let permissions = admin.get_permissions().await?;
// Update requests use PermissionEdit::Keep (omitted), ::Clear (null),
// or ::Set(Vec<String>) (an exact replacement, including an empty Vec).
```

See the matching `client_admin` scenario in [examples](../examples). It is
read-only by default; `EKODB_ADMIN_LIVE=1` enables a uniquely labeled disposable
key lifecycle with guarded revocation and verified cleanup.

## Hybrid TLS

By default, SDK-created HTTP and WebSocket connections use rustls with the
AWS-LC provider and prefer hybrid `X25519MLKEM768` key exchange, falling back to
classical groups (unreleased). The `pqc` feature remains as an alias, so builds
that name it keep working. With `native-tls` enabled and no `pqc`, connections
use the platform's native TLS. AWS-LC needs a C toolchain to build. See the
[TLS guide](../TLS.md) for build requirements, trust behavior and verification
limits.
