# Rust Examples for ekoDB

This directory contains Rust examples demonstrating ekoDB features using **two
approaches**:

1. **Raw HTTP/WebSocket** - Direct API calls using `reqwest` and
   `tokio-tungstenite`
2. **ekodb_client Library** - Type-safe client library with auto-retry and
   better ergonomics

## AI example costs

The matching chat, AI-function, RAG and raw-completion examples select Luna
models and bound completions, preserving the smaller existing raw-completion
limits. The WebSocket client-tool scenario uses GPT-5.6 Luna for compatibility.
See the shared [AI example cost policy](../README.md#ai-example-costs) before
executing live examples; compilation does not incur provider-generation charges.

## Prerequisites

- Rust 1.85 or higher
- Cargo package manager

## Building

```bash
cargo build
```

Use the committed lockfile for reproducible checks
(`cargo check --locked --examples`). It includes rustls 0.23.48, rustls-webpki
0.103.16, webpki-roots 1.0.12, and Tokio 1.53.3. The examples load `.env` files
with `dotenvy`. The examples and the client require `url` 2.5.9 or newer; the
standalone lockfile selects that corrected URL parser.

## Examples

### 🔧 Raw HTTP/WebSocket Examples

These examples show direct API usage without the client library:

- **[simple_crud.rs](examples/simple_crud.rs)** - CRUD operations with raw HTTP

  ```bash
  cargo run --example simple_crud
  ```

- **[batch_operations.rs](examples/batch_operations.rs)** - Batch
  insert/update/delete

  ```bash
  cargo run --example batch_operations
  ```

- **[kv_operations.rs](examples/kv_operations.rs)** - Key-value store operations

  ```bash
  cargo run --example kv_operations
  ```

- **[collection_management.rs](examples/collection_management.rs)** - Collection
  management

  ```bash
  cargo run --example collection_management
  ```

- **[simple_websocket.rs](examples/simple_websocket.rs)** - WebSocket
  subscriptions

  ```bash
  cargo run --example simple_websocket
  ```

- **[document_ttl.rs](examples/document_ttl.rs)** - Document TTL

  ```bash
  cargo run --example document_ttl
  ```

- **[websocket_ttl.rs](examples/websocket_ttl.rs)** - Real-time TTL events
  ```bash
  cargo run --example websocket_ttl
  ```

### 📦 ekodb_client Library Examples

These examples show the same operations using the type-safe client library:

- **[client_simple_crud.rs](examples/client_simple_crud.rs)** - CRUD with
  ekodb_client

  ```bash
  cargo run --example client_simple_crud
  ```

- **[client_batch_operations.rs](examples/client_batch_operations.rs)** - Batch
  operations

  ```bash
  cargo run --example client_batch_operations
  ```

- **[client_kv_operations.rs](examples/client_kv_operations.rs)** - KV
  operations (planned)

  ```bash
  cargo run --example client_kv_operations
  ```

- **[client_collection_management.rs](examples/client_collection_management.rs)** -
  Collections (planned)

  ```bash
  cargo run --example client_collection_management
  ```

- **[rag_conversation_system.rs](examples/rag_conversation_system.rs)** - RAG
  System (NEW)

  ```bash
  cargo run --example rag_conversation_system
  ```

  Complete RAG (Retrieval-Augmented Generation) example showing:
  - Message storage with automatic embeddings
  - Cross-conversation hybrid search
  - Context-aware AI responses
  - Self-improving knowledge base

- **[swr_pattern.rs](examples/swr_pattern.rs)** - Manual SWR Pattern (Legacy)

  ```bash
  cargo run --example swr_pattern
  ```

  Demonstrates the manual SWR (Stale-While-Revalidate) pattern using function
  composition:
  - FindById → If → HttpRequest → Insert pattern
  - Cache-aside implementation

- **[client_swr_pattern.rs](examples/client_swr_pattern.rs)** - Client SWR
  Pattern (Legacy)

  ```bash
  cargo run --example client_swr_pattern
  ```

  Similar to swr_pattern.rs but using the ekodb_client library

- **[client_swr_native.rs](examples/client_swr_native.rs)** - Native SWR
  Function (RECOMMENDED)

  ```bash
  cargo run --example client_swr_native
  ```

  Demonstrates the new native SWR function that simplifies cache-aside patterns:
  - Single function call (vs. 4 in manual pattern)
  - Duration string TTL support ("15m", "1h", "2h")
  - Optional audit trail collection
  - Automatic enriched parameter population
  - Works in both transactional and non-transactional contexts

## Running Examples

1. Start the ekoDB server
2. Set your JWT token in the example file or use environment variables
3. Run an example:

   ```bash
   cargo run --example document_ttl
   ```

## Important Notes

- Use `tokio` for async operations
- Always set `bypassCache: true` in WebSocket subscriptions for real-time data
- Use proper error handling in production code
- Check the [TTL Documentation](../../documentation/TTL.md) for best practices

## Hybrid TLS

The client library examples use the SDK's default, which prefers hybrid
`X25519MLKEM768` key exchange with classical fallback (unreleased). The raw
`reqwest` and `tokio-tungstenite` examples use rustls with its default AWS-LC
provider. `make check-pqc-examples` still compiles the CRUD and WebSocket
examples with the `pqc` alias. See the [TLS guide](../../TLS.md).
