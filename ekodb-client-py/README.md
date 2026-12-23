# ekoDB Python Client

**ekoDB is the Agentic Development Platform:** documents, key-value, vector and
full-text search, real-time WebSockets, stored database and API functions, and
native MCP access, in one platform.

## Start in 60 seconds

1. Create a cloud instance at [app.ekodb.io](https://app.ekodb.io), or run the
   ekoDB server locally.
2. Install the Python client: `pip install ekodb-client`
3. Point the client at your instance and run a first example.

## What are you building?

Each solution has a runnable Python example. The
[solution-first catalog](https://github.com/ekoDB/ekodb-client/blob/main/examples/README.md#solution-first-catalog)
lists the same scenarios for every SDK:

- Stored functions, RAG and vector search, AI chat and streaming tools
- Agents, goals and schedules, transactions, CRUD and schemas
- Real-time WebSockets, key-value and caching, joins and queries

Browse the Python examples:
[examples/python](https://github.com/ekoDB/ekodb-client/tree/main/examples/python)

High-performance Python client for ekoDB, built with Rust for speed and safety.

This package wraps the `ekodb_client` Rust library using PyO3 to provide a
native Python interface.

## Features

- ✅ **Fast**: Built with Rust, leveraging the same client library as the Rust
  SDK
- ✅ **Type-safe**: Strong typing with Python type hints
- ✅ **Async/await**: Full async support using Python's asyncio
- ✅ **Easy to use**: Pythonic API that feels natural
- ✅ **Complete**: All ekoDB features supported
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

## Installation

```bash
pip install ekodb-client
```

Or install from source:

```bash
cd ekodb-client-py
pip install maturin
maturin develop
```

Python 3.10 or later is required. The native extension shares the Rust client's
TLS dependencies; updating Python packages alone does not update TLS code
embedded in an existing wheel. Rebuild source installations after refreshing
`ekodb-client-py/Cargo.lock`, or install a wheel built with the patched
lockfile. The binding lockfile selects `url` 2.5.9 and `rustix` 1.1.6; the URL
parser is part of the compiled Rust client, so this correction also requires a
rebuilt native extension.

For this repository's Python examples, install `examples/requirements.txt` in
the project virtual environment. Its security minimums cover aiohttp 3.14.4,
multidict 6.9.1, python-dotenv 1.2.2, requests 2.33.0, certifi 2026.10.19, and
urllib3 2.8.0. These are example dependencies; the native SDK does not declare
them as Python runtime dependencies.

## Quick Start

```python
import asyncio
from ekodb_client import Client, RateLimitError

async def main():
    # Create client with configuration
    client = Client.new(
        "http://localhost:8080",
        "your-api-key",
        should_retry=True,  # Enable automatic retries (default: True)
        max_retries=3,      # Maximum retry attempts (default: 3)
        timeout_secs=30     # Request timeout in seconds (default: 30)
    )

    try:
        # Insert a document
        record = await client.insert("users", {
            "name": "John Doe",
            "age": 30,
            "email": "john@example.com",
            "active": True
        })
        print(f"Inserted: {record['id']}")

        # Find by ID
        user = await client.find_by_id("users", record["id"])
        print(f"Found: {user}")

        # Find with query
        results = await client.find("users", limit=10)
        print(f"Found {len(results)} users")

        # Update
        updated = await client.update("users", record["id"], {
            "age": 31
        })
        print(f"Updated: {updated}")

        # Delete
        await client.delete("users", record["id"])
        print("Deleted")

    except RateLimitError as e:
        print(f"Rate limited! Retry after {e.retry_after_secs} seconds")

asyncio.run(main())
```

## Usage Examples

### Query Builder

```python
import asyncio
from ekodb_client import Client, QueryBuilder

async def main():
    client = Client.new("http://localhost:8080", "your-api-key")

    # Simple query with operators
    query = QueryBuilder() \
        .eq("status", "active") \
        .gte("age", 18) \
        .lt("age", 65) \
        .limit(10) \
        .build()

    results = await client.find("users", query)

    # Complex query with sorting and pagination
    query = QueryBuilder() \
        .in_array("status", ["active", "pending"]) \
        .contains("email", "@example.com") \
        .sort_desc("created_at") \
        .skip(20) \
        .limit(10) \
        .build()

    results = await client.find("users", query)

asyncio.run(main())
```

### Search Operations

```python
# Basic text search: the query text, then the options as keyword arguments
results = await client.search("articles", "programming", min_score=0.1, limit=10)
for result in results["results"]:
    print(f"Score: {result['score']:.4f} - {result['record']['title']}")

# Search with field weights: fields are comma-separated, weights are
# comma-separated "field:weight" pairs
results = await client.search(
    "articles",
    "rust database",
    fields="title,description",
    weights="title:2.0",
    limit=5,
)
```

For directional matching, store two indexed `Vector` fields per record:
`query_embedding` for a need and `document_embedding` for a complementary offer.
Search the same source vector with `vector_field="document_embedding"` to find
offers, or `vector_field="query_embedding"` to find similar needs. Both fields
need compatible dimensions and a shared dual-encoder model space. The orthogonal
vectors in [client_search.py](../examples/python/client_search.py) only
demonstrate field selection; its live searches assert different top records.

### Schema Management

```python
# Create a collection with schema
schema = {
    "fields": {
        "name": {
            "field_type": "String",
            "required": True,
            "regex": "^[a-zA-Z ]+$"
        },
        "email": {
            "field_type": "String",
            "required": True,
            "unique": True
        },
        "age": {
            "field_type": "Integer",
            "min": 0,
            "max": 150
        }
    }
}

await client.create_collection("users", schema)

# Get collection schema
schema = await client.get_schema("users")
```

### Join Operations

```python
# Single collection join
query = {
    "join": {
        "collections": ["departments"],
        "local_field": "department_id",
        "foreign_field": "id",
        "as_field": "department"
    },
    "limit": 10
}

results = await client.find("users", query)

# Multi-collection join
query = {
    "join": [
        {
            "collections": ["departments"],
            "local_field": "department_id",
            "foreign_field": "id",
            "as_field": "department"
        },
        {
            "collections": ["profiles"],
            "local_field": "id",
            "foreign_field": "id",
            "as_field": "profile"
        }
    ],
    "limit": 10
}

results = await client.find("users", query)
```

## API Reference

### Client

#### `Client.new(base_url: str, api_key: str | None = None, should_retry: bool = True, max_retries: int = 3, timeout_secs: int = 30, format: SerializationFormat | None = None, schema_cache: bool = False, schema_cache_ttl_secs: int | None = None, schema_cache_max: int | None = None, *, token_source: Callable[[], str | Awaitable[str]] | None = None) -> Client`

Create a new ekoDB client.

**Parameters:**

- `base_url`: The base URL of the ekoDB server
- `api_key`: Your API key. Give this or `token_source`, never both
- `token_source`: Keyword only. A callable that returns the current token, in
  place of an API key (see [Token source](#token-source))
- `should_retry`: Enable automatic retries (default: True)
- `max_retries`: Maximum number of retry attempts (default: 3)
- `timeout_secs`: Request timeout in seconds (default: 30)
- `format`: Serialization format for the routes that accept MessagePack (insert,
  update, delete and their batch forms). Default:
  `SerializationFormat.MessagePack`; pass `SerializationFormat.Json` to send
  JSON there too. Every other route always uses JSON.
- `schema_cache`, `schema_cache_ttl_secs`, `schema_cache_max`: The in-memory
  schema cache used to resolve record ids (default: off)

**Returns:**

- A new `Client` instance

#### Redirects

No request follows a redirect: not the token exchange, whose body is the API
key, and no other call or WebSocket upgrade, which carry the token. A server or
proxy that answers with a 301, 302, 303, 307, 308 or any other 3xx yields an
error, so use an address the server answers without a redirect.

The call raises `ApiError` with the redirect status, and it is not retried (the
`AdminClient` raises `RuntimeError` naming the status). The message names the
target without user information, query or fragment, and says
`redirects are not followed; use an address the server answers without a redirect`.
Every `AdminClient` refusal names the target's origin only, because an admin
path can hold a key. `health()` raises it for a redirected probe.
`health_status()` does not raise for that server, or for one it cannot reach,
and reports it as not reachable.

The server that answered with the redirect received the request and may already
have acted on it, so do not assume a refused write was not applied.

```python
from ekodb_client import ApiError

try:
    await client.list_collections()
except ApiError as error:
    if 300 <= error.status < 400:
        print(f"redirect refused: {error.message}")
```

#### `await client.cached_token() -> str | None`

The token the client holds, or `None`. It never contacts the server. The token
is returned as cached, even when it is about to expire or has expired. There is
none before the first exchange, after `clear_token_cache()`, and after a failed
`refresh_token()`, which clears the cache before it asks and which a request
also runs after a 401. A failed refresh of an expiring token leaves the old one
cached.

#### Token source

Give `token_source` in place of `api_key` when another service issues and renews
the token, so this application never holds the API key. The source is a callable
that returns the current token as a `str`. An `async def`, or any callable that
returns an awaitable, is awaited on the event loop that made the client call.

<!-- doc-snippets: given fetch_token_from_your_service -->

```python
async def current_token() -> str:
    return await fetch_token_from_your_service()

client = Client.new("https://your-instance.example.com", token_source=current_token)
```

- A client takes exactly one credential. `Client.new` raises `RuntimeError` when
  given both, or neither, and `TypeError` when `token_source` is not callable.
- The client never requests `/api/auth/token`. It calls the source when it has
  no token, when the cached one is within 60 seconds of its `exp` claim, and
  once after a 401. A token with no readable `exp` claim is kept for one hour.
- A 401 to a request, a stream open or a WebSocket handshake replaces the token
  once and sends once more. A second 401 is raised. Requests rejected together
  share one new token; a source that returns the rejected token again is asked
  again, at most once for each of them.
- If the source raises, or returns an empty token or anything but a `str`, the
  call raises. Nothing is sent and there is no fallback.
- `clear_token_cache()` makes the next call ask the source, and
  `refresh_token()` asks it at once. Each WebSocket connect and reconnect asks
  for the current token.
- The source must not call the client it was given to.

A client with an API key behaves as before. See
[client_token_source.py](https://github.com/ekoDB/ekodb-client/tree/main/examples/python/client_token_source.py).

### RateLimitInfo

Rate limit information is automatically tracked and logged by the client. The
client will automatically retry on rate limit errors using the server's
`Retry-After` header.

#### Properties

- `limit: int` - Maximum requests allowed per window
- `remaining: int` - Requests remaining in current window
- `reset: int` - Unix timestamp when the rate limit resets

#### Methods

- `is_near_limit() -> bool` - Check if approaching rate limit (<10% remaining)
- `is_exceeded() -> bool` - Check if the rate limit has been exceeded
- `remaining_percentage() -> float` - Get the percentage of requests remaining

### RateLimitError

Exception raised when rate limit is exceeded (if retries are disabled or
exhausted).

#### Properties

- `retry_after_secs: int` - Number of seconds to wait before retrying (also
  `args[0]`, for code written before the attribute existed)
- `status: int` - Always `429`

### ApiError

Exception raised for an HTTP error answer from the server (a `404`, `409`,
`500`, and so on). A subclass of `RuntimeError`, so an existing
`except RuntimeError` still catches it. A rate limit is raised as
`RateLimitError` instead.

#### Properties

- `status: int` - The HTTP status code
- `message: str` - The server's error message, or the client's description when
  it does not keep the server's (a `404`, or a `401` it could not refresh)
- `retryable: bool` - Whether trying again can succeed. For a call on an
  existing transaction (commit, rollback, or a savepoint call) it is the
  server's `retryable` flag (`False` when the answer does not carry one, or
  carries a non-boolean): `True` means begin a new transaction and run the work
  again. The client never re-sends those calls itself

```python
from ekodb_client import ApiError

try:
    await client.restore_collection("users")
except ApiError as e:
    if e.status == 404:
        print("No such collection")
    else:
        raise
```

#### `await client.insert(collection: str, record: dict) -> dict`

Insert a document into a collection.

**Parameters:**

- `collection`: The collection name
- `record`: A dictionary representing the document

**Returns:**

- The inserted document with ID

#### `await client.find_by_id(collection: str, id: str) -> dict`

Find a document by ID.

**Parameters:**

- `collection`: The collection name
- `id`: The document ID

**Returns:**

- The found document

#### `await client.find_by_id_with_projection(collection: str, id: str, select_fields: Optional[list] = None, exclude_fields: Optional[list] = None) -> dict`

Find a document by ID, returning only the projected fields.

**Parameters:**

- `collection`: The collection name
- `id`: The document ID
- `select_fields`: Optional list of fields to include
- `exclude_fields`: Optional list of fields to exclude

**Returns:**

- The found document with field projection applied

#### `await client.find(collection: str, query: Optional[dict] = None, limit: Optional[int] = None) -> List[dict]`

Find documents in a collection.

**Parameters:**

- `collection`: The collection name
- `query`: Optional query, as `QueryBuilder().build()` returns it
- `limit`: Optional limit on number of results

**Returns:**

- List of matching documents

#### `await client.update(collection: str, id: str, updates: dict) -> dict`

Update a document.

**Parameters:**

- `collection`: The collection name
- `id`: The document ID
- `updates`: Dictionary of fields to update
- `bypass_cache`: Optional cache bypass flag
- `select_fields`: Optional returned fields to include (plus the primary key)
- `exclude_fields`: Optional returned fields to omit

**Returns:**

- The updated document

#### `await client.delete(collection: str, id: str) -> None`

Delete a document.

**Parameters:**

- `collection`: The collection name
- `id`: The document ID

#### `await client.list_collections() -> List[str]`

List all collections.

**Returns:**

- List of collection names

#### `await client.delete_collection(collection: str) -> None`

Delete a collection.

**Parameters:**

- `collection`: The collection name to delete

#### `await client.search(collection: str, query: str, **options) -> dict`

Perform full-text search on a collection.

**Parameters:**

- `collection`: The collection name
- `query`: The text to search for
- `options`: Keyword arguments such as `fields` (comma-separated names),
  `weights` (comma-separated `field:weight` pairs), `min_score` and `limit`

**Returns:**

- Search results with scores and matched records

#### `await client.create_collection(collection: str, schema: dict) -> None`

Create a collection with a schema.

**Parameters:**

- `collection`: The collection name
- `schema`: Schema definition dictionary

#### `await client.get_schema(collection: str) -> dict`

Get the schema for a collection.

**Parameters:**

- `collection`: The collection name

**Returns:**

- Schema definition dictionary

#### `await client.get_collection(collection: str) -> dict`

Get collection metadata including schema.

**Parameters:**

- `collection`: The collection name

**Returns:**

- Collection metadata dictionary

#### `await client.collection_exists(collection: str) -> bool`

Check if a collection exists. It returns `False` only when the server answered
and the collection is not listed. Any other failure (a timeout, a 5xx, an
expired token, a refused connection) raises `ApiError` (or the matching client
error), so an outage is never read as an absent collection. The answer comes
from the full collection list, so each call is proportional to the number of
collections on the deployment.

**Parameters:**

- `collection`: The collection name

**Returns:**

- True if the collection exists, False if the server lists it as absent

**Raises:**

- `ApiError` when the server answers an error, and the request errors for a
  connection or timeout failure

#### `await client.count_documents(collection: str, filter: dict | None = None) -> int`

Count the documents in a collection exactly, however many there are, or only
those matching `filter`. Sends `POST /api/count/{collection}` and requires ekoDB
server 0.84.0 or later; an older server raises `ApiError` with status 404.

**Parameters:**

- `collection`: The collection name
- `filter`: Optional query expression, the same shape as a `find` query's
  `filter` (for example `QueryBuilder.condition("status", "Eq", "active")`)

**Returns:**

- Number of matching documents

### Batch Writes

`batch_insert`, `batch_update` and `batch_delete` return a dict with the same
shape as the TypeScript client's `BatchOperationResult`:

```python
result = await client.batch_insert("users", [{"name": "Alice"}, {"name": "Bob"}])
# {"successful": ["<id>", ...],
#  "failed": [{"id": "<id or None>", "error": "<reason>"}, ...]}
if result["failed"]:
    for row in result["failed"]:
        print(f"refused {row['id']}: {row['error']}")
```

A batch call does not raise when the server refuses some rows: check `failed`. A
refused row is never reported as written.

#### `await client.batch_insert(collection: str, records: list[dict], bypass_ripple: bool | None = None, transaction_id: str | None = None) -> dict`

Insert several records in one request. Returns `{"successful", "failed"}`.

#### `await client.batch_update(collection: str, updates: list[tuple[str, dict]], bypass_ripple: bool | None = None, transaction_id: str | None = None) -> dict`

Update several records, given as `(id, fields)` pairs. Returns
`{"successful", "failed"}`.

#### `await client.batch_delete(collection: str, ids: list[str], bypass_ripple: bool | None = None, transaction_id: str | None = None) -> dict`

Delete several records by ID. Returns `{"successful", "failed"}`.

**Breaking change** (see the CHANGELOG): these methods used to return a list of
records (insert and update) or an integer count (delete). Read
`result["successful"]` where the old code read the list or count.

### Chat Models

#### `await client.get_chat_models() -> dict`

Get all available chat models organized by provider.

**Returns:**

- Dictionary mapping provider names (`openai`, `anthropic`, `perplexity`,
  `gemini`) to lists of model names, plus a `providers` key: a dictionary of
  per-provider status (`status` one of `ok`, `not_configured`, `auth_failed`,
  `permission_denied`, `billing`, `rate_limited`, `unavailable`, `unreachable`,
  `request_error`; `verified`; `http_status`; `message`; `model_count`) so a
  rejected key is distinguishable from a missing one

#### `await client.get_chat_model(provider: str) -> list`

Get models for a specific provider.

**Parameters:**

- `provider`: The provider name (e.g., "openai", "anthropic")

**Returns:**

- List of model names for the provider

### User Functions

#### `await client.save_user_function(user_function: dict) -> str`

Create a new user function.

**Parameters:**

- `user_function`: Dictionary containing label, name, parameters, functions,
  etc.

**Returns:**

- The ID of the created user function

#### `await client.get_user_function(label: str) -> dict`

Get a user function by its label.

**Parameters:**

- `label`: The user function label

**Returns:**

- User function definition dictionary

#### `await client.list_user_functions(tags: Optional[list] = None) -> list`

List all user functions, optionally filtered by tags.

**Parameters:**

- `tags`: Optional list of tags to filter by

**Returns:**

- List of user function dictionaries

#### `await client.update_user_function(label: str, user_function: dict) -> None`

Update an existing user function.

**Parameters:**

- `label`: The user function label
- `user_function`: Updated user function definition

#### `await client.delete_user_function(label: str) -> None`

Delete a user function by its label.

**Parameters:**

- `label`: The user function label

### Key-Value

#### `await client.kv_set(key: str, value: dict, ttl: Optional[str] = None) -> None`

Set a key-value pair, optionally with an expiration.

**Parameters:**

- `key`: The key
- `value`: A dictionary value to store
- `ttl`: Optional expiration (e.g. `"60s"`)

#### `await client.kv_get(key: str) -> Optional[dict]`

Get a value by key.

**Parameters:**

- `key`: The key

**Returns:**

- The stored value, or `None` if the key does not exist

#### `await client.kv_delete(key: str) -> None`

Delete a key.

**Parameters:**

- `key`: The key

#### `await client.kv_clear() -> None`

Clear the entire KV store (all keys in the namespace).

### Collections

#### `await client.list_user_collections() -> List[str]`

List collections, excluding internal chat/system collections.

**Returns:**

- List of user collection names

### Transactions

Buffered, read-your-writes transactions. Operations issued with a
`transaction_id` kwarg (accepted on `insert`, `find`, `find_by_id`, `update`,
`delete`) are staged and applied atomically at commit.

#### `await client.begin_transaction(isolation_level: str | None = None) -> str`

Start a transaction and return its id. Omitting `isolation_level` uses the
server default. A begin refused with `429` or `503` started no transaction, so
it keeps the client's normal retry policy and error types: it is retried, and a
`429` that outlasts the retries raises `RateLimitError`.

#### `await client.commit_transaction(transaction_id: str) -> None`

Apply the staged writes. A failure raises `ApiError` with the server's `message`
and `retryable` flag. A conflict (HTTP 409) is `retryable`: begin a new
transaction and run the work again. A failed commit has already discarded its
transaction when the server answers, so the client never re-sends a commit,
whatever the status or flag; a re-sent commit could only come back `404` and
hide the real cause. Only a `401` is sent again, once, after refreshing the
token. The same applies to `rollback_transaction` and the three savepoint calls.
`begin_transaction` and `get_transaction_status` keep the normal retry policy
and error types.

```python
from ekodb_client import ApiError

tx_id = await client.begin_transaction()
# ... reads and writes that carry transaction_id=tx_id ...

try:
    await client.commit_transaction(tx_id)
except ApiError as e:
    if e.retryable:
        ...  # Begin a new transaction and run the work again.
    else:
        raise
```

#### `await client.rollback_transaction(transaction_id: str) -> None`

Discard the staged writes.

#### `await client.create_savepoint(transaction_id: str, name: str) -> None`

Create a savepoint within the transaction.

#### `await client.rollback_to_savepoint(transaction_id: str, name: str) -> None`

Roll the transaction back to a savepoint.

#### `await client.release_savepoint(transaction_id: str, name: str) -> None`

Release (forget) a savepoint.

## Chat-session completion budgets

`create_chat_session` and `branch_chat_session` accept an optional `max_tokens`
argument. Branching appends it after the existing `llm_model` argument,
preserving older positional calls. Omission or `None` leaves the wire field
absent.

```python
branched = await client.branch_chat_session(
    "parent-chat", 0, [("products", ["name"])], "openai",
    llm_model="gpt-6-luna", max_tokens=1024,
)
```

This requests a completion limit through the server; it is not a total billing
limit. See [AI example costs](../examples/README.md#ai-example-costs).

## Examples

See the
[examples directory](https://github.com/ekoDB/ekodb-client/tree/main/examples/python)
for complete working examples:

- `client_simple_crud.py` - Basic CRUD operations
- `client_query_builder.py` - Complex queries with QueryBuilder
- `client_search.py` - Full-text search operations
- `client_schema.py` - Schema management
- `client_joins.py` - Join operations
- `client_batch_operations.py` - Batch operations
- `client_kv_operations.py` - Key-value operations
- `client_chat_models.py` - Chat models API
- `client_user_functions.py` - User functions API
- And more...

## Development

### Building

```bash
# Install maturin
pip install maturin

# Build and install in development mode
maturin develop

# Build release wheel
maturin build --release
```

### Testing

```bash
# Run Python tests
pytest

# Run with coverage (needs the pytest-cov plugin)
pytest --cov=ekodb_client
```

### Goals, Tasks, and Agents

```python
import asyncio
from ekodb_client import Client

async def main():
    client = Client.new("http://localhost:8080", "your-api-key")

    # Goals
    goal = await client.goal_create({"title": "Migrate data", "status": "pending"})
    goals = await client.goal_list()
    await client.goal_complete("goal-id", {"summary": "Done"})

    # Tasks
    task = await client.task_create({"title": "Backup", "schedule": "0 0 * * *"})
    await client.task_start("task-id")

    # Agents
    agent = await client.agent_create({"name": "processor", "llm_model": "gpt-4.1"})

asyncio.run(main())
```

### Schedules

```python
# Create a schedule
sched = await client.create_schedule({
    "name": "nightly",
    "cron_expression": "0 0 2 * * *",
    "function_label": "nightly_backup",
})

# Pause a schedule
await client.pause_schedule("sched-id")

# Run immediately
await client.trigger_schedule("sched-id")

# How many schedules the server is running
stats = await client.get_schedule_stats()
print(stats["active_schedules"])
```

### WebSocket Operations

```python
ws = await client.websocket("ws://localhost:8080")

# Full CRUD over WebSocket (14 methods)
result = await ws.ws_insert("users", {"name": "Alice", "email": "a@b.com"})
results = await ws.ws_query("users", filter={
    "type": "Condition",
    "content": {"field": "status", "operator": "Eq", "value": "active"},
})
user = await ws.ws_find_by_id("users", "record-id")
await ws.ws_update("users", "record-id", {"name": "Updated"})
await ws.ws_delete("users", "record-id")

# Batch operations
await ws.ws_batch_insert("logs", [{"msg": "a"}, {"msg": "b"}])
await ws.ws_batch_update("logs", [("id1", {"msg": "x"}), ("id2", {"msg": "y"})])
await ws.ws_batch_delete("logs", ["id1", "id2"])

# Search + collection management
hits = await ws.ws_text_search("docs", "python async", limit=10)
collections = await ws.ws_list_collections()
await ws.ws_create_collection("new_coll")

# Atomic field actions
await ws.ws_update_with_action("counters", "views", "increment", "count", 1)

# Subscriptions + chat
await ws.ws_unsubscribe("users")
await ws.cancel_chat("chat-id")
```

### SSE Subscriptions

`subscribe_sse` streams mutation notifications over Server-Sent Events, for
networks where WebSocket upgrades are blocked. It returns a
`SubscriptionReceiver`; `recv()` returns `None` once the subscription ends.

<!-- doc-snippets: given done -->

```python
async with await client.subscribe_sse("orders") as sub:
    while (event := await sub.recv()) is not None:
        print(event["event"], event["collection"], event["record_ids"])
        if done(event):
            break
# Leaving the block closed the subscription and its HTTP stream.
```

To stop a subscription without `async with`, call `sub.close()`. It is safe to
call more than once, closes the HTTP stream at once even when no event is
arriving, and makes a `recv()` that is waiting (and every later one) return
`None`, discarding any events not yet received. `sub.closed` reports whether it
has been closed. Dropping the last reference to the receiver closes the stream
too. To cancel while the subscription is still being opened, cancel the task
awaiting `subscribe_sse`. On a receiver from `ws.subscribe(...)`, `close()`
stops local delivery only; call `ws.ws_unsubscribe(collection)` to tell the
server.

### WebSocket Chat Streaming

<!-- doc-snippets: given ws: WebSocketClient; chat_id: str -->

```python
stream = await ws.chat_send(chat_id, "What is the capital of France?")
while True:
    event = await stream.recv()
    if event is None:
        break

    if event["type"] == "chunk":
        print(event["content"], end="")
    elif event["type"] == "end":
        print(f"\nDone (context: {event.get('context_window')} tokens)")
        break
    elif event["type"] == "tool_call":
        print(f"[Tool] {event['tool_name']}")
        await ws.send_tool_result(
            chat_id, event["call_id"], True, {"result": "done"}
        )
    elif event["type"] == "error":
        print(f"Error: {event['error']}")
        break
```

## License

MIT

## Links

- [GitHub](https://github.com/ekoDB/ekodb-client)
- [Examples](https://github.com/ekoDB/ekodb-client/tree/main/examples/python)
- [PyPI Package](https://pypi.org/project/ekodb-client/)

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

Stored-function call grants (`function_permissions` at registration and
`list_`/`get_`/`put_`/`delete_api_key_function_permissions`) and the function
`run_as` / `created_by` fields are described in the shared contract's
[stored-function call grants](../ekodb-client-ts/ADMIN.md#stored-function-call-grants)
section.

<!-- doc-snippets: given base_url: str; api_key: str -->

```python
from ekodb_client.admin import AdminClient
admin = AdminClient(base_url, api_key)
permissions = await admin.get_permissions()
# update_api_key_collection_permissions accepts a dict: omit a field to keep,
# pass None to clear, or a list (including []) to replace.
```

This entry point uses the compiled Rust/PyO3 admin binding and returns Python
records; it is available through `ekodb_client.admin`.

See the matching `client_admin` scenario in [examples](../examples). It is
read-only by default; `EKODB_ADMIN_LIVE=1` enables a uniquely labeled disposable
key lifecycle with guarded revocation and verified cleanup.

## Hybrid TLS

Default builds of the extension prefer hybrid `X25519MLKEM768` key exchange and
fall back to classical groups (unreleased). `PYTHON_FEATURES=pqc` still builds,
and builds the same. TLS is compiled into the extension: updating Python's
OpenSSL does not change an installed wheel. See the [TLS guide](../TLS.md).
