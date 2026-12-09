# ekoDB Client Libraries

**ekoDB — The Agentic Development Platform.** Documents, key-value, vector and
full-text search, real-time WebSockets, stored database and API functions, and
native MCP access, in one platform. These are the official client libraries.

[![Examples](https://img.shields.io/badge/Examples-inventory-blue)](examples_list.txt)
[![Languages](https://img.shields.io/badge/Languages-6-blue)](examples/)
[![Client Libraries](https://img.shields.io/badge/Client_Libraries-5-purple)](examples/)

**🚀 Quick Stats:**

- **<!--ex:total-->344<!--/ex:total--> working examples** -
  <!--ex:client-->293<!--/ex:client--> client library +
  <!--ex:direct-->51<!--/ex:direct--> direct API examples
- **<!--ex:languages-->6<!--/ex:languages--> programming languages** - Rust,
  Python, Go, TypeScript, JavaScript, Kotlin
- **<!--ex:clients-->5<!--/ex:clients--> full-featured clients** - Shared
  contract checks across Rust, Python, Go, TypeScript, Kotlin
- **<!--ex:perclient-->52<!--/ex:perclient--> shared client-library scenarios
  per SDK** - CRUD, batch ops, queries, joins, search, WebSocket, AI/chat, and
  more; language-specific auxiliary examples may add to this total
- **Parity-gated** - Offline checks enforce the same scenario set and compile
  every client example; live runners require an ekoDB instance and credentials

## Start in 60 seconds

1. **Get an instance.** Create a cloud instance at
   [app.ekodb.io](https://app.ekodb.io), or run the ekoDB server locally.
2. **Connect your coding agent or your code.** The `eko` CLI's `eko setup`
   connects Claude Code, Codex, Copilot, Antigravity or any MCP client to your
   instance, so the agent can build collections and stored API functions.
3. **Install the SDK for your language** (see
   [Available Clients](#-available-clients)) and point it at the instance:

```bash
export API_BASE_URL=https://<your-instance>
export API_BASE_KEY=<your-api-key>
```

## What are you building?

Each entry opens working code in every SDK. The full index, with the same
scenarios per language, is the
[solution-first catalog](examples/README.md#solution-first-catalog).

- **Stored functions** - database and API functions, called from your app
- **RAG, vector and hybrid search** - search and retrieval grounded in your data
- **AI chat and streaming tools** - chat, streamed completions and tool calls
- **Agents, goals and schedules** - goals, tasks and recurring work
- **Transactions** - multi-step changes that commit or roll back together
- **CRUD and schemas** - collections, records, batches and validation
- **Real-time WebSockets** - live subscriptions to your data
- **Key-value and caching** - fast keys with optional expiry
- **Joins and queries** - query builders and joins across collections
- **Compounding business blueprints** - end-to-end apps that combine several
  primitives: a business command center, a multi-tenant AI SaaS, realtime
  dispatch over WebSockets, and self-healing functions tested before promotion

## 📦 Available Clients

### 🦀 Rust Client (`ekodb_client`)

[![Crates.io](https://img.shields.io/crates/v/ekodb_client)](https://crates.io/crates/ekodb_client)
[![docs.rs](https://docs.rs/ekodb_client/badge.svg)](https://docs.rs/ekodb_client)

```bash
cargo add ekodb_client
```

### 🐍 Python Client (`ekodb-client`)

[![PyPI](https://img.shields.io/pypi/v/ekodb-client)](https://pypi.org/project/ekodb-client/)
[![Python Version](https://img.shields.io/pypi/pyversions/ekodb-client)](https://pypi.org/project/ekodb-client/)

```bash
pip install ekodb-client
```

### 🔷 Go Client

[![Go Reference](https://pkg.go.dev/badge/github.com/ekoDB/ekodb-client-go.svg)](https://pkg.go.dev/github.com/ekoDB/ekodb-client-go)
[![Go Report Card](https://goreportcard.com/badge/github.com/ekoDB/ekodb-client-go)](https://goreportcard.com/report/github.com/ekoDB/ekodb-client-go)

```bash
go get github.com/ekoDB/ekodb-client-go
```

**Note:** Go client is maintained in a separate repository:
[github.com/ekoDB/ekodb-client-go](https://github.com/ekoDB/ekodb-client-go)

### 📘 TypeScript/JavaScript Client

[![npm](https://img.shields.io/npm/v/@ekodb/ekodb-client)](https://www.npmjs.com/package/@ekodb/ekodb-client)
[![npm downloads](https://img.shields.io/npm/dm/@ekodb/ekodb-client)](https://www.npmjs.com/package/@ekodb/ekodb-client)

```bash
npm install @ekodb/ekodb-client
```

### 🟣 Kotlin Client (`ekodb-client-kt`)

[![Maven Central](https://img.shields.io/maven-central/v/io.ekodb/ekodb-client-kt)](https://central.sonatype.com/artifact/io.ekodb/ekodb-client-kt)

```kotlin
// Gradle (Kotlin DSL)
implementation("io.ekodb:ekodb-client-kt:0.39.0")
```

**Features:**

- ✅ Full coroutines support
- ✅ Type-safe operations
- ✅ Fluent query builder with joins
- ✅ WebSocket real-time queries
- ✅ AI/Chat integration
- ✅ Schema management
- ✅ Full-text search
- ✅ <!--ex:perclient-->52<!--/ex:perclient--> shared client-library scenarios
  (+ language-specific auxiliary and RAG examples)

## Features

All clients provide:

- ✅ Type-safe database operations
- ✅ Comprehensive CRUD operations
- ✅ Batch operations (insert, update, delete)
- ✅ Authentication handling
- ✅ Query filtering and sorting with joins
- ✅ Schema management and validation
- ✅ Full-text search capabilities
- ✅ WebSocket real-time queries
- ✅ AI/Chat integration with context retrieval
- ✅ TTL (time-to-live) support
- ✅ Key-value operations
- ✅ Error handling and retries

`upsert(collection, id, record)` checks for the ID before writing. On a miss,
the ID argument is inserted into the record and wins over any conflicting
`record.id`; on a hit, the existing record is updated. This is a read followed
by a write, not an atomic server operation.

Each client also includes language-specific features:

- **Rust**: Tokio async runtime, strong type safety, zero-cost abstractions
- **Python**: Async/await support, type hints, modern Python 3.9+
- **Go**: Context support, idiomatic error handling, goroutines
- **TypeScript/JavaScript**: TypeScript support, Promises, Node.js compatibility
- **Kotlin**: Coroutines, null safety, extension functions, fluent APIs

## 📚 Documentation

- [Rust Client Documentation](https://docs.rs/ekodb_client)
- [Python Client Documentation](./ekodb-client-py/README.md)
- [Go Client Documentation](https://github.com/ekoDB/ekodb-client-go) - Separate
  repository
- [TypeScript Client Documentation](./ekodb-client-ts/README.md)
- [Kotlin Client Documentation](./ekodb-client-kt/README.md)
- [Examples](./examples/) - Code examples across all available languages
  (<!--ex:perclient-->52<!--/ex:perclient--> shared client-library scenarios per
  SDK)

## 🛠️ Development

See [COMMANDS.md](./COMMANDS.md) for detailed command reference.

### Quick Start

```bash
# Build Rust client
make build

# Build Python client
make build-python-client

# Build TypeScript client
make build-typescript-client

# Build Kotlin client
make build-kotlin-client

# Run all tests
make test

# Run examples for all languages
make test-examples

# Run Kotlin examples specifically
make test-examples-kt
```

### Deployment

```bash
# Deploy Rust client to crates.io
make deploy-client-rust

# Deploy Python client to PyPI
make bump-client-py      # Bump version
make deploy-client-py    # Build & publish (Linux + macOS + source)

# Deploy TypeScript client to npm
make deploy-client-ts

# Deploy Go client (via git tags)
make deploy-client-go

# Deploy Kotlin client to Maven Central
cd ekodb-client-kt && ./gradlew publish

```

## License

MIT

## API-key administration

Separate admin clients are available for Rust, Python, TypeScript and Kotlin;
the paired Go module exposes the same permission-resource operations. See the
[admin contract](ekodb-client-ts/ADMIN.md) and
[parity matrix](PARITY_MATRIX.md#api-key-administration) for entry points, tests
and runnable examples. Permission resources support server 0.80.0 and
capability-detected pre-cap builds; explicit legacy edits retain the 0.79.2
minimum.
