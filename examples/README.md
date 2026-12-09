# ekoDB Examples

Back to [README](../README.md)

This directory contains runnable examples across six programming languages. The
generated [inventory](../examples_list.txt) is the source of truth for current
counts; do not copy a count into this guide.

- **Client Library Examples** - Using official client libraries (recommended)
- **Direct API Examples** - Raw HTTP/WebSocket calls for learning the API

The default gates enforce matching SDK scenario sets. `make build-examples`
provides the offline compilation check for every client example. Live execution
requires a running ekoDB instance and credentials; `make test-examples` provides
that behavior-level integration pass.

## Quick links by language

Each SDK implements the same scenario set, so a scenario name points at the same
behaviour in every language.

- **Rust** - [`rust/examples/`](rust/examples/) (`client_*.rs`)
- **TypeScript** - [`typescript/`](typescript/) (`client_*.ts`)
- **JavaScript** - [`javascript/`](javascript/) (runs the compiled TypeScript
  set plus handwritten direct examples)
- **Python** - [`python/`](python/) (`client_*.py`)
- **Go** - [`go/`](go/) (`client_*.go`)
- **Kotlin** - [`kotlin/examples/`](kotlin/examples/) (`Client*.kt`)
- **Direct HTTP/WebSocket API** - the raw-API examples in
  [`javascript/`](javascript/), [`python/`](python/), [`go/`](go/) and
  [`rust/examples/`](rust/examples/), explained in
  [Direct API Examples](#direct-api-examples-raw-httpwebsocket)
- **Generated inventory** - [`../examples_list.txt`](../examples_list.txt)

## Solution-first catalog

Find what you are solving, then open the scenario. The file name shown is the
TypeScript one; the same name exists in Rust, Python, Go and Kotlin.

| What you are solving                              | Scenarios                                                                                                                                                                                                                                                                                                                                                                                                          |
| ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Stored functions** (database and API functions) | [`client_functions_complete`](typescript/client_functions_complete.ts), [`client_functions_crud`](typescript/client_functions_crud.ts), [`client_user_functions`](typescript/client_user_functions.ts), [`client_function_composition`](typescript/client_function_composition.ts)                                                                                                                                 |
| **RAG, vector and hybrid search**                 | [`client_search`](typescript/client_search.ts), [`client_functions_search`](typescript/client_functions_search.ts), [`client_functions_ai`](typescript/client_functions_ai.ts), [`rag_conversation_system`](typescript/rag_conversation_system.ts) (direct API)                                                                                                                                                    |
| **AI chat and streaming tools**                   | [`client_chat_basic`](typescript/client_chat_basic.ts), [`client_chat_message_stream`](typescript/client_chat_message_stream.ts), [`client_websocket_chat_stream`](typescript/client_websocket_chat_stream.ts), [`client_raw_completion_stream`](typescript/client_raw_completion_stream.ts)                                                                                                                       |
| **Agents, goals and schedules**                   | [`client_goals_tasks_agents`](typescript/client_goals_tasks_agents.ts), [`client_goal_templates`](typescript/client_goal_templates.ts), [`client_schedules`](typescript/client_schedules.ts)                                                                                                                                                                                                                       |
| **Transactions**                                  | [`client_transactions`](typescript/client_transactions.ts)                                                                                                                                                                                                                                                                                                                                                         |
| **CRUD and schemas**                              | [`client_simple_crud`](typescript/client_simple_crud.ts), [`client_advanced_crud`](typescript/client_advanced_crud.ts), [`client_schema`](typescript/client_schema.ts), [`client_batch_operations`](typescript/client_batch_operations.ts)                                                                                                                                                                         |
| **Real-time WebSockets**                          | [`client_websocket_subscribe`](typescript/client_websocket_subscribe.ts), [`client_simple_websocket`](typescript/client_simple_websocket.ts), [`client_websocket_ttl`](typescript/client_websocket_ttl.ts)                                                                                                                                                                                                         |
| **Key-value and caching**                         | [`client_kv_operations`](typescript/client_kv_operations.ts), [`client_edge_cache`](typescript/client_edge_cache.ts)                                                                                                                                                                                                                                                                                               |
| **Joins and queries**                             | [`client_joins`](typescript/client_joins.ts), [`client_query_builder`](typescript/client_query_builder.ts)                                                                                                                                                                                                                                                                                                         |
| **Compounding business blueprints**               | [`client_blueprint_business_command_center`](typescript/client_blueprint_business_command_center.ts), [`client_blueprint_multi_tenant_ai_saas`](typescript/client_blueprint_multi_tenant_ai_saas.ts), [`client_blueprint_realtime_dispatch_wss`](typescript/client_blueprint_realtime_dispatch_wss.ts), [`client_blueprint_self_healing_functions_tdd`](typescript/client_blueprint_self_healing_functions_tdd.ts) |

The detailed catalog for each example type follows in
[Example Types](#-example-types) and [Example Catalog](#-example-catalog).

## 📋 Example Types

### Direct API Examples

Located in the main `{language}/` directories. These examples use raw
HTTP/WebSocket calls to demonstrate the API directly.

**Purpose:**

- Learn the ekoDB HTTP/WebSocket API
- Understand authentication flow
- See request/response formats
- Reference for custom client implementations

**Languages:** Rust, JavaScript, Python, Go

### Client Library Examples

Located in `{language}/client_*.{ext}` files or
`{language}/examples/Client*.{ext}`. These examples use official client
libraries for production use.

**Purpose:**

- Production-ready code patterns
- Best practices for client usage
- Advanced features (chat, search, schema management)
- Recommended for application development

**Languages:** Rust, Python, Go, TypeScript/JavaScript, Kotlin. The five SDK
implementations share a mechanically checked scenario set; JavaScript runs the
compiled TypeScript set because both use the same npm package.

**Key Difference:** Client examples automatically clean up test collections,
while direct examples use predictable collection names for learning purposes.

## 📚 Example Catalog

### Direct API Examples (Raw HTTP/WebSocket)

Direct examples are in the main language directories:

- **JavaScript** - `javascript/`
- **Python** - `python/`
- **Go** - `go/`
- **Rust** - `rust/examples/`

### Client Library Examples

- **Rust** - `client_*.rs` in `rust/examples/`
- **Python** - `client_*.py` in `python/`
- **Go** - `client_*.go` in `go/`
- **TypeScript** - `client_*.ts` in `typescript/`
- **JavaScript** - compiled from the TypeScript scenario set for parity, with
  additional handwritten examples in `javascript/`
- **Kotlin** - `Client*.kt` in `kotlin/examples/`

Kotlin examples select only the binary JAR matching the current Kotlin client
version. Rebuild it with `make build-kotlin-client` after changing the SDK;
older versions and sources/javadoc JARs are excluded from the example classpath.

### Feature Categories (Direct API Examples)

### 1. Basic CRUD Operations

- **JavaScript**: [simple_crud.js](./javascript/simple_crud.js)
- **Python**: [simple_crud.py](./python/simple_crud.py)
- **Go**: [simple_crud.go](./go/simple_crud.go)
- **Rust**: [simple_crud.rs](./rust/examples/simple_crud.rs)

### 2. WebSocket Real-time Queries

- **JavaScript**: [simple_websocket.js](./javascript/simple_websocket.js)
- **Python**: [simple_websocket.py](./python/simple_websocket.py)
- **Go**: [simple_websocket.go](./go/simple_websocket.go)
- **Rust**: [simple_websocket.rs](./rust/examples/simple_websocket.rs)

### 3. Batch Operations

- **JavaScript**: [batch_operations.js](./javascript/batch_operations.js)
- **Python**: [batch_operations.py](./python/batch_operations.py)
- **Go**: [batch_operations.go](./go/batch_operations.go)
- **Rust**: [batch_operations.rs](./rust/examples/batch_operations.rs)

### 4. Key-Value Store

- **JavaScript**: [kv_operations.js](./javascript/kv_operations.js)
- **Python**: [kv_operations.py](./python/kv_operations.py)
- **Go**: [kv_operations.go](./go/kv_operations.go)
- **Rust**: [kv_operations.rs](./rust/examples/kv_operations.rs)

### 5. Collection Management

- **JavaScript**:
  [collection_management.js](./javascript/collection_management.js)
- **Python**: [collection_management.py](./python/collection_management.py)
- **Go**: [collection_management.go](./go/collection_management.go)
- **Rust**: [collection_management.rs](./rust/examples/collection_management.rs)

### 6. Document TTL (Time-To-Live)

- **JavaScript**: [document_ttl.js](./javascript/document_ttl.js)
- **Python**: [document_ttl.py](./python/document_ttl.py)
- **Go**: [document_ttl.go](./go/document_ttl.go)
- **Rust**: [document_ttl.rs](./rust/examples/document_ttl.rs)

### 7. WebSocket with TTL

- **JavaScript**: [websocket_ttl.js](./javascript/websocket_ttl.js)
- **Python**: [websocket_ttl.py](./python/websocket_ttl.py)
- **Go**: [websocket_ttl.go](./go/websocket_ttl.go)
- **Rust**: [websocket_ttl.rs](./rust/examples/websocket_ttl.rs)

### 8. Scripts/Functions (Direct HTTP)

> **Saved scripts for reusable queries and multi-stage pipelines**

- **JavaScript**: [http_functions.js](./javascript/http_functions.js)
- **Python**: [http_functions.py](./python/http_functions.py)
- **Go**: [http_functions.go](./go/http_functions.go)
- **Rust**: [http_functions.rs](./rust/examples/http_functions.rs)

**Features demonstrated:**

- Save/call/update/delete scripts via direct HTTP API
- Parameterized scripts with defaults and explicit pagination values
- Multi-stage pipelines (query + aggregation)
- Script management (list, retrieve by ID/label)
- Group aggregations (count, average, etc.)

Stored-function parameter definitions use `required`, `default`, and
`description`. They do not declare a `type` or `param_type`; typed record values
are a separate contract. The pagination examples verify both omitted defaults
and explicit pages, including the order of returned scores.

### 9. Transactions

- **JavaScript**: [transactions.js](./javascript/transactions.js)
- **Python**: [transactions.py](./python/transactions.py)
- **Go**: [transactions.go](./go/transactions.go)
- **Rust**: [transactions.rs](./rust/examples/transactions.rs)
- **Kotlin**: [transactions.kt](./kotlin/transactions.kt)

**Features demonstrated:**

- Begin/commit/rollback transactions
- Operations within transactions (`transaction_id` parameter)
- Savepoints for partial rollback
- Multiple isolation levels (ReadCommitted, RepeatableRead, Serializable)
- Testing with different durability configurations

### 10. RAG Conversation System 🤖

> **NEW:** Complete example of building a self-improving AI system with ekoDB.
> Demonstrates how ekoDB can power RAG (Retrieval-Augmented Generation)
> applications with message history and cross-conversation search.

- **Rust**:
  [rag_conversation_system.rs](./rust/examples/rag_conversation_system.rs)
- **Python**: [rag_conversation_system.py](./python/rag_conversation_system.py)
- **TypeScript**:
  [rag_conversation_system.ts](./typescript/rag_conversation_system.ts)
- **Go**: [rag_conversation_system.go](./go/rag_conversation_system.go)
- **Kotlin**:
  [RagConversationSystem.kt](./kotlin/examples/RagConversationSystem.kt)

**Features demonstrated:**

- Store messages with automatic embeddings
- Hybrid search across all conversations (semantic + keyword)
- Use search results as context for AI responses (RAG)
- Dynamic search configurations per conversation
- Cross-conversation knowledge retrieval
- Self-improving knowledge base

**What this example shows:**

This demonstrates ekoDB as an **all-in-one backend for AI applications**:

- ✅ Vector search (semantic similarity via HNSW)
- ✅ Text search (keyword matching)
- ✅ Hybrid search (best of both worlds)
- ✅ AI functions (Chat, Embed)
- ✅ Flexible querying and filtering
- ✅ No external vector database needed

**Use cases:**

- AI chatbots that learn from conversation history
- Customer support systems with contextual responses
- Knowledge bases that surface related information
- Documentation search with semantic understanding

---

## AI example costs

AI examples use `gpt-6-luna` for plain chat, stored Chat stages, RAG and raw
completions. The WebSocket client-tool scenario uses `gpt-5.6-luna`: GPT-6 Luna
requires `reasoning_effort: "none"` for Chat Completions function calling, and
the current ekoDB request types do not expose that setting. Agent CRUD examples
only store a model choice; they do not verify agent execution.

Chat, chat-stream, RAG and stored Chat-stage examples set `max_tokens` to
**4,096**, because the server refuses a response that stops at the budget and
reasoning counts against it. Raw completion examples preserve their smaller
existing limits: **256**, **512** and **64** tokens. Custom sampling
temperatures are omitted for reasoning-model compatibility. AI-function
embedding stages explicitly select `text-embedding-3-small` instead of
inheriting a potentially expensive server default. Raw completions explicitly
select the OpenAI provider and Luna model.

These are request-side completion limits, **not a total spend cap**. Input and
reasoning tokens, embeddings, repeated requests and tool loops can all
contribute to the bill. The server/provider adapter must enforce the limit using
the provider's supported parameter; reasoning can consume the budget before
visible text appears. Live provider behavior and billing need a manual run.

`make build-examples` compiles without executing the examples.
`make test-examples` executes live requests and can incur provider charges. Read
the current official
[Luna model documentation](https://developers.openai.com/api/docs/models/gpt-6-luna),
[GPT-5.6 Luna documentation](https://developers.openai.com/api/docs/models/gpt-5.6-luna)
and [pricing](https://developers.openai.com/api/docs/pricing) before a live run.

## 🚀 Quick Start

### Prerequisites

1. **Start ekoDB server** (in another terminal):

   ```bash
   cargo run --release
   ```

   Server runs at `http://localhost:8080`

2. **Environment setup** (optional - defaults work for local testing):

   ```bash
   cp .env.example .env
   ```

### Run All Examples

```bash
# From repository root
make test-examples          # All examples (direct + client)
```

This will:

- Check server availability
- Install dependencies for each language
- Run every example discovered by the language runners
- Provide pass/fail summary

### Run via Makefile (Recommended)

```bash
# From repository root

# Run everything
make test-examples                    # All examples (direct + client)

# Run by type
make test-examples-direct             # Direct API examples only
make test-examples-client             # Client library examples only

# Run by language (both direct + client)
make test-examples-rust               # or: make test-examples-rs
make test-examples-python             # or: make test-examples-py
make test-examples-go
make test-examples-typescript         # or: make test-examples-ts
make test-examples-kotlin             # or: make test-examples-kt
make test-examples-javascript         # or: make test-examples-js

# Run specific language + type
make test-examples-rust-direct        # Rust direct API examples
make test-examples-rust-client        # Rust client library examples
make test-examples-python-direct      # Python direct API examples
make test-examples-python-client      # Python client library examples
# ... and so on for other languages
```

## 🏃 Running Examples

### Individual Examples

Each example can be run standalone:

#### JavaScript

```bash
cd javascript
node simple_crud.js
node simple_websocket.js
node batch_operations.js
node kv_operations.js
node collection_management.js
node document_ttl.js
node websocket_ttl.js
```

#### Python

```bash
cd python
python3 simple_crud.py
python3 simple_websocket.py
python3 batch_operations.py
python3 kv_operations.py
python3 collection_management.py
python3 document_ttl.py
python3 websocket_ttl.py
```

#### Go

```bash
cd go
go run simple_crud.go
go run simple_websocket.go
go run batch_operations.go
go run kv_operations.go
go run collection_management.go
go run document_ttl.go
go run websocket_ttl.go
```

#### Rust

```bash
cd rust
cargo run --example simple_crud
cargo run --example simple_websocket
cargo run --example batch_operations
cargo run --example kv_operations
cargo run --example collection_management
cargo run --example document_ttl
cargo run --example websocket_ttl
```

### Test Runners

The direct API directories retain language-specific test runners. Client SDK
examples use the repository-level discovery runner so a new `client_*` or
`Client*` scenario is included automatically.

#### JavaScript Test Runner

```bash
cd javascript
npm install  # First time only
node test-runner.js
```

**Features:**

- Automatic server health check
- Authentication token management
- Colored output (✓/✗)
- Summary statistics

#### Python Test Runner

```bash
cd python
pip install -r requirements.txt  # First time only
python3 test_runner.py
```

#### Go Test Runner

```bash
cd go
go mod download  # First time only
go run test_runner.go
```

#### Rust Examples

```bash
cd rust
cargo run --example simple_crud  # Run individually
```

### Makefile Commands

From the repository root:

#### Run All Integration Tests

```bash
make test-examples
```

Runs all discovered examples across Rust, Python, Go, TypeScript/JavaScript, and
Kotlin.

#### Run Language-Specific Tests

```bash
make test-examples-js       # JavaScript only
make test-examples-python   # Python only
make test-examples-go       # Go only
make test-examples-rust     # Rust only
make test-examples-typescript # TypeScript only
make test-examples-kotlin   # Kotlin only
```

#### Prerequisites for Makefile Commands

1. **ekoDB server must be running**:

   ```bash
   make run-release
   # or in another terminal:
   cargo run --release
   ```

2. **Dependencies** (handled automatically by test commands):
   - JavaScript: `npm install` (in examples/javascript)
   - Python: `pip install -r requirements.txt`
   - Go: `go mod download`
   - Rust: Cargo dependencies

#### Example Workflow

```bash
# Terminal 1: Start the server
make run-release

# Terminal 2: Run integration tests
make test-examples

# Or run specific language tests
make test-examples-js
make test-examples-python
make test-examples-go
make test-examples-rust
```

## 🧪 Integration Testing

### Architecture

The suite combines offline contract checks with live integration examples:

```
make example-parity-check     -> compare normalized SDK scenario sets
make check-client-examples    -> compile every SDK scenario without a server
make test-examples-client     -> run every SDK scenario against ekoDB
make test-examples-direct     -> run the direct HTTP/WebSocket examples
```

### What Gets Tested

Each language tests:

- ✅ **HTTP API**: Insert, Find, Update, Delete operations
- ✅ **WebSocket API**: Real-time queries with authentication
- ✅ **Authentication**: JWT token generation and usage
- ✅ **Batch Operations**: Bulk insert, update, delete
- ✅ **Key-Value Store**: Simple KV operations
- ✅ **Collection Management**: Create, list, delete
- ✅ **TTL Features**: Document and WebSocket TTL
- ✅ **Error Handling**: Proper error responses

### Test Output

Successful test run:

```
╔════════════════════════════════════════╗
║  ekoDB JavaScript Examples Test Suite ║
╚════════════════════════════════════════╝

=== Checking Server Connection ===
✓ Server is ready

=== Getting Authentication Token ===
✓ Authentication successful

=== Running Examples ===

=== Running simple_crud.js ===
✓ simple_crud.js completed successfully

=== Running simple_websocket.js ===
✓ simple_websocket.js completed successfully

[... remaining discovered examples ...]

╔════════════════════════════════════════╗
║           Test Summary                 ║
╚════════════════════════════════════════╝
Total: <discovered count>
Passed: <discovered count>
Failed: 0
```

### Output Features

- 🟢 **Green** - Success (✓)
- 🔴 **Red** - Failure (✗)
- 🟡 **Yellow** - Warnings
- 🔵 **Blue** - Info
- Summary statistics (Total, Passed, Failed)
- Detailed error messages if tests fail

## 🔐 Authentication

All examples use the ekoDB authentication system:

### Authentication Flow

```
1. Example starts
2. Reads API_BASE_KEY from environment (.env file)
3. Calls POST /api/auth/token with api_key
4. Receives JWT token
5. Uses token in Authorization header for all requests
```

### Test Credentials

- **API Key**: supply the key configured for the test instance. Some local-only
  examples fall back to `a-test-api-key-from-ekodb-0123456789`, but portable
  runners must not rely on that value.
- **Token Generation**: Automatic via `/api/auth/token`
- **Token Usage**: `Authorization: Bearer <token>` header

### Custom API Key

To use a different API key:

1. **Edit `.env`**:

   ```bash
   API_BASE_KEY=your-custom-key-here
   ```

2. **Or set environment variable**:

   ```bash
   export API_BASE_KEY=your-custom-key-here
   ```

### Token Management

Test runners handle authentication automatically:

```javascript
async function getAuthToken() {
  const response = await fetch(`${BASE_URL}/api/auth/token`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ api_key: API_KEY }),
  });
  const data = await response.json();
  return data.token;
}
```

## ⚙️ Environment Configuration

### Environment Variables

| Variable          | Default                 | Description                     |
| ----------------- | ----------------------- | ------------------------------- |
| `API_BASE_URL`    | `http://localhost:8080` | ekoDB server URL                |
| `API_BASE_KEY`    | required                | API authentication key          |
| `WS_BASE_URL`     | `ws://localhost:8080`   | WebSocket server URL            |
| `REQUEST_TIMEOUT` | `30000`                 | Request timeout in milliseconds |

### Configuration File

Live examples read these values from the environment; many runners also load a
repository-root `.env` file:

```bash
# .env file
API_BASE_URL=http://localhost:8080
API_BASE_KEY=a-test-api-key-from-ekodb-0123456789
WS_BASE_URL=ws://localhost:8080
REQUEST_TIMEOUT=30000
```

### Registering the example API key

`API_BASE_KEY` must be a key the server has registered; a key that was never
registered is rejected with `401`. Register one with `POST /api/auth/register`,
passing the existing admin key in the `api_key` body field and the new secret in
the optional `key` field. Omit `key` to let the server generate a secret.
Version 0.80.0 requires a supplied `key` to have at least 32 characters and at
least 8 distinct characters, and rejects a value shaped like an id (32 lowercase
hexadecimal characters). Invalid keys return `400`; a key already registered
returns `409`.

```bash
curl -X POST "$API_BASE_URL/api/auth/register" \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"api_key": "'"$ADMIN_KEY"'", "key": "'"$API_BASE_KEY"'", "label": "examples", "is_admin": true}'
```

The full contract is in the
[authentication guide](https://docs.ekodb.io/authentication).

### Setup

```bash
# Copy example file
cp .env.example .env

# Edit with credentials for the test instance
vim .env
```

## 🧹 Collection Cleanup

### Client Library Examples

All client library examples follow a **cleanup convention** to prevent test
pollution:

```javascript
// Collection naming pattern
const collection = "client_{example_name}_{language}";

// Cleanup section before completion
console.log("\n=== Cleanup ===");
await client.deleteCollection(collection);
console.log("✓ Deleted collection");
```

**Benefits:**

- ✅ No test pollution between runs
- ✅ Predictable collection names
- ✅ Easy to identify test collections
- ✅ Clean database state after tests

### Direct API Examples

Direct API examples use **predictable collection names** for learning purposes:

- `test_collection` - CRUD examples
- `batch_users` - Batch operations
- `websocket_test` - WebSocket examples
- `ttl_cache` - TTL examples
- `ws_ttl_test` - WebSocket TTL examples

These collections are **not automatically deleted** to allow inspection after
running examples. You can manually clean them up if needed:

```bash
# Using the API
curl -X DELETE http://localhost:8080/api/collection/test_collection \
  -H "Authorization: Bearer YOUR_TOKEN"

# Or restart the server with a fresh database
```

## 🚀 CI/CD Integration

These examples can be used in CI/CD pipelines for automated integration testing.

### GitHub Actions Example

```yaml
name: Integration Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest

    steps:
      - uses: actions/checkout@v3

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable

      - name: Build ekoDB
        run: cargo build --release

      - name: Start ekoDB Server
        run: |
          cargo run --release &
          echo $! > server.pid

      - name: Wait for Server
        run: |
          for i in {1..30}; do
            if curl -s http://localhost:8080/api/health > /dev/null; then
              echo "Server ready"
              break
            fi
            sleep 1
          done

      - name: Run Integration Tests
        run: cd examples && ./run_tests.sh

      - name: Stop Server
        if: always()
        run: kill $(cat server.pid)
```

### GitLab CI Example

```yaml
integration_tests:
  stage: test
  script:
    - cargo build --release
    - cargo run --release &
    - sleep 5
    - cd examples && ./run_tests.sh
  after_script:
    - pkill ekodb || true
```

### Benefits

#### For Developers

- ✅ Verify API changes don't break examples
- ✅ Test locally before committing
- ✅ Examples stay up-to-date with API

#### For Users

- ✅ Working code examples
- ✅ Can run examples immediately
- ✅ Learn by running real code

#### For CI/CD

- ✅ Automated integration testing
- ✅ Catch regressions early
- ✅ Verify deployment health

### Comparison with Benchmarks

| Feature      | Examples (Integration Tests) | Benchmarks              |
| ------------ | ---------------------------- | ----------------------- |
| **Purpose**  | Functional correctness       | Performance measurement |
| **Speed**    | Fast (seconds)               | Slow (minutes)          |
| **Focus**    | API usage patterns           | Throughput & latency    |
| **Output**   | Pass/Fail                    | Metrics & graphs        |
| **Use Case** | CI/CD, development           | Performance tuning      |

## 🔧 Troubleshooting

### Server Not Running

**Error:**

```
✗ Server not responding at http://localhost:8080
```

**Solution:**

```bash
# Start the ekoDB server
cargo run --release

# Or use Makefile
make run-release
```

### Authentication Failed

**Error:**

```
✗ Authentication failed: 401
```

**Solution:**

- Check that your API key is registered with the server
- Configure `API_BASE_KEY` with an authorized test key; synthetic fallback keys
  are not automatically registered. See
  [Registering the example API key](#registering-the-example-api-key).
- If using custom key, ensure it's registered

### WebSocket Connection Failed

**Error:**

```
Error: WebSocket connection failed
```

**Solution:**

- Ensure server is running
- Check that WebSocket endpoint is `/api/ws` (not `/ws`)
- Verify firewall settings
- Check that `WS_BASE_URL` is set correctly in `.env`

### Timeout Errors

**Error:**

```
✗ Example timed out
```

**Solution:**

```bash
# Increase timeout in .env
REQUEST_TIMEOUT=60000  # 60 seconds
```

### Dependency Installation Fails

**JavaScript:**

```bash
cd javascript
rm -rf node_modules package-lock.json
npm install
```

**Python:**

```bash
pip install --upgrade pip
pip install -r requirements.txt
```

**Go:**

```bash
go clean -modcache
go mod download
```

**Rust:**

```bash
cargo clean
cargo build
```

### Port Already in Use

**Error:**

```
Error: Address already in use (port 8080)
```

**Solution:**

```bash
# Find process using port 8080
lsof -i :8080

# Kill the process
kill -9 <PID>

# Or use different port
export API_BASE_URL=http://localhost:8081
export WS_BASE_URL=ws://localhost:8081
```

## ➕ Adding New Examples

To add a new example that works with the test runner:

### 1. Create Example File

Create your example in the appropriate language directory:

```bash
# JavaScript
touch javascript/my_new_example.js

# Python
touch python/my_new_example.py

# Go
touch go/my_new_example.go

# Rust
touch rust/examples/my_new_example.rs
```

### 2. Use Environment Variables

```javascript
// JavaScript
const BASE_URL = process.env.API_BASE_URL || "http://localhost:8080";
const API_KEY =
  process.env.API_BASE_KEY || "a-test-api-key-from-ekodb-0123456789";
```

```python
# Python
BASE_URL = os.getenv('API_BASE_URL', 'http://localhost:8080')
API_KEY = os.getenv('API_BASE_KEY', 'a-test-api-key-from-ekodb-0123456789')
```

```go
// Go
baseURL := os.Getenv("API_BASE_URL")
apiKey := os.Getenv("API_BASE_KEY")
```

```rust
// Rust
let base_url = env::var("API_BASE_URL").unwrap_or_else(|_| "http://localhost:8080".to_string());
let api_key = env::var("API_BASE_KEY").unwrap_or_else(|_| "a-test-api-key-from-ekodb-0123456789".to_string());
```

### 3. Implement Authentication

```javascript
// JavaScript
const response = await fetch(`${BASE_URL}/api/auth/token`, {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ api_key: API_KEY }),
});
const { token } = await response.json();
```

### 4. Add to Test Runner

Update the test runner's example list:

```javascript
// JavaScript: test-runner.js
const examples = [
  "simple_crud.js",
  "my_new_example.js", // Add here
  // ...
];
```

### 5. Test It

```bash
# Test individually
node javascript/my_new_example.js

# Test with runner
cd javascript && node test-runner.js

# Test all languages
./run_tests.sh
```

### 6. Update Documentation

Add your example to this README under the appropriate category.

## 📖 Additional Documentation

For detailed API documentation and guides, see the official ekoDB documentation
at [docs.ekodb.io](https://docs.ekodb.io) (or your ekoDB server instance's
documentation)

## 📊 Summary

- **Current counts**: generated in [examples_list.txt](../examples_list.txt)
- **Transaction Examples**: available across all languages
- **Languages**: JavaScript, TypeScript, Python, Go, Rust, Kotlin
- **Offline Coverage**: scenario parity and compilation via
  `make example-parity-check` and `make check-client-examples`
- **Live Coverage**: `make test-examples` against a configured ekoDB instance
- **Documentation**: Self-documenting code examples
- **Cleanup**: Client examples auto-cleanup, direct examples use predictable
  names
- **Feature Parity**: the shared client scenario set is checked mechanically

### Quick Reference

| Command                            | Description                        |
| ---------------------------------- | ---------------------------------- |
| `make test-examples`               | Run all discovered examples        |
| `make test-examples-direct`        | Run direct API examples            |
| `make test-examples-client`        | Run all client library examples    |
| `make test-examples-{lang}`        | Run all examples for a language    |
| `make test-examples-{lang}-direct` | Run direct examples for a language |
| `make test-examples-{lang}-client` | Run client examples for a language |

**Supported language aliases:** `rust`/`rs`, `python`/`py`, `typescript`/`ts`,
`javascript`/`js`, `go`, `kotlin`/`kt`

### API-key administration

`client_admin` is available in Rust, Python, TypeScript, Go and Kotlin. It reads
current-token permissions by default. With explicit authorization and
`EKODB_ADMIN_LIVE=1`, it creates one uniquely labeled non-admin key, verifies
set/keep/clear/empty restriction edits through fresh authentication, and revokes
only that key with a final absence check. Requires `API_BASE_URL`,
`API_BASE_KEY`. A cached capability probe chooses modern per-key permission
routes or explicit legacy edits (server >=0.79.2). Modern runs verify key ids
from registration and listing, collection and KV grant changes, and revoke by
id. Modern facet operations need the 0.80.0 route generation, including pre-cap
builds that still report 0.79.2. The example does not perform data operations.
