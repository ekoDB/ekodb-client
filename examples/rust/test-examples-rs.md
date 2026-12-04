make test-examples-rust
🧪 Running Rust examples (direct HTTP/WebSocket)...
   Compiling form_urlencoded v1.2.3
   Compiling url v2.5.9
   Compiling serde_urlencoded v0.7.1
   Compiling tower-http v0.6.11
   Compiling reqwest v0.12.28
   Compiling ekodb_client v0.36.0 (ekoDB/ekodb-client/ekodb_client)
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.84s
     Running `target/debug/examples/simple_crud`
✓ Authentication successful

=== Insert Document ===
Inserted: Object {"id": String("Ngksm8tgUQtCYHo-jIqBRBJRuuDNNFLHmGgCifoqGPlqKzgWfEh2jJQJ_ZgL9oOA84BU4unZd1Su-KX6HFyMcg")}

=== Find by ID ===
Found: Object {"active": Object {"type": String("Boolean"), "value": Bool(true)}, "id": String("Ngksm8tgUQtCYHo-jIqBRBJRuuDNNFLHmGgCifoqGPlqKzgWfEh2jJQJ_ZgL9oOA84BU4unZd1Su-KX6HFyMcg"), "name": Object {"type": String("String"), "value": String("Test Record")}, "value": Object {"type": String("Integer"), "value": Number(42)}}

=== Find with Query ===
Found documents: Array [Object {"active": Object {"type": String("Boolean"), "value": Bool(true)}, "id": String("Ngksm8tgUQtCYHo-jIqBRBJRuuDNNFLHmGgCifoqGPlqKzgWfEh2jJQJ_ZgL9oOA84BU4unZd1Su-KX6HFyMcg"), "name": Object {"type": String("String"), "value": String("Test Record")}, "value": Object {"type": String("Integer"), "value": Number(42)}}]

=== Update Document ===
Updated: Object {"active": Object {"type": String("Boolean"), "value": Bool(true)}, "id": String("Ngksm8tgUQtCYHo-jIqBRBJRuuDNNFLHmGgCifoqGPlqKzgWfEh2jJQJ_ZgL9oOA84BU4unZd1Su-KX6HFyMcg"), "name": Object {"type": String("String"), "value": String("Updated Record")}, "value": Object {"type": String("Integer"), "value": Number(100)}}

=== Delete Document ===
Deleted document

✓ All CRUD operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.04s
     Running `target/debug/examples/simple_websocket`
✓ Authentication successful

=== Inserting Test Data ===
✓ Inserted test record: E9_Zuk7SqR1z9z5B9cMtFEX5nJwq-cEVKfOGRsWGSlOqZ26auWjV79_2gVxYvvCxSeeTdcecT1KeIqs9Q-rnrg

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
Response: {
  "messageId": "1796350307933510000",
  "payload": {
    "data": [
      {
        "active": {
          "type": "Boolean",
          "value": true
        },
        "id": "E9_Zuk7SqR1z9z5B9cMtFEX5nJwq-cEVKfOGRsWGSlOqZ26auWjV79_2gVxYvvCxSeeTdcecT1KeIqs9Q-rnrg",
        "name": {
          "type": "String",
          "value": "WebSocket Test Record"
        },
        "value": {
          "type": "Integer",
          "value": 42
        }
      }
    ]
  },
  "type": "Success"
}
✓ Retrieved 1 record(s) via WebSocket
✓ Deleted test collection

✓ WebSocket example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.74s
     Running `target/debug/examples/batch_operations`
✓ Authentication successful

=== Batch Insert ===
✓ Batch inserted 5 records
✓ Verified: Found 5 total records in collection

=== Creating test records for update/delete ===
Created 3 test records

=== Batch Update ===
✓ Batch updated 3 records
✓ Verified: Record updated with status="active"

=== Batch Delete ===
✓ Batch deleted 3 records
✓ Verified: Records successfully deleted (not found)

✓ All batch operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.66s
     Running `target/debug/examples/kv_operations`
✓ Authentication successful

=== KV Set ===
✓ Set key: session:user123

=== KV Get ===
Retrieved value: Object {"type": String("Object"), "value": Object {"userId": Number(123), "username": String("john_doe")}}

=== Set Multiple Keys ===
✓ Set 3 keys

=== Get Multiple Keys ===
kv_operations:direct:rs:cache:product:1: Object {"type": String("Object"), "value": Object {"name": String("Product 1"), "price": Number(29.99)}}
kv_operations:direct:rs:cache:product:2: Object {"type": String("Object"), "value": Object {"name": String("Product 2"), "price": Number(39.989999999999995)}}
kv_operations:direct:rs:cache:product:3: Object {"type": String("Object"), "value": Object {"name": String("Product 3"), "price": Number(49.989999999999995)}}

=== KV Delete ===
✓ Deleted key: session:user123
✓ Verified: Key successfully deleted (not found)

=== Delete Multiple Keys ===
✓ Deleted 3 keys

✓ All KV operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.90s
     Running `target/debug/examples/collection_management`
✓ Authentication successful

=== Create Collection (via insert) ===
Collection created with first record: "CT29xdk2Me4fiToA_Nfmf2OWq6rQimjrPEINgrIy1BRfKBUKPL0G8YWwjKdiYuDikTpdHxGm8BSX7XTuOpvufw"

=== List Collections ===
Total collections: 29
Sample collections: ["test_accounts", "chat_agent_configs__ek0_testing", "schema_users_client_ts", "chat_tasks__ek0_testing", "schema_documents_client_go", "schema_users_client_go", "schema_employees_client_go", "schema_employees_client_ts", "product_cache", "chat_goal_templates__ek0_testing", "demo_collection", "schedules__ek0_testing", "chat_raw_completions__ek0_testing", "chat_configurations__ek0_testing", "github_cache", "schema_documents_client_ts", "schema_products_client_ts", "audit__ek0_testing", "schema_products_client_go", "chat_goals__ek0_testing", "functions__ek0_testing", "agent_function_versions__ek0_testing", "chat_turns__ek0_testing", "chat_messages__ek0_testing", "test_collection", "schema_users_client_js", "schema_employees_client_js", "schema_documents_client_js", "schema_products_client_js"]

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.72s
     Running `target/debug/examples/document_ttl`
=== ekoDB Document TTL Example (Rust) ===
✓ Authentication successful

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: keFo0B1hH6ywjytyEFXUCmhU9HqX3E2815jIcjalY0vz5-MR52WAALov49RodgBp-eMuYXyJieaJ0rFIB5cs2w

=== Insert Document with TTL (5 minutes - integer) ===
✓ Inserted document: f-FGEvEsPt7cS7FeZkpZBmUALrrW4B0nOQcM2FagNMYAg2rbE-RFqBSVvkOahVGQTRJufuMnEPPoTy8VBqWXUw

=== Insert Document with TTL (30 minutes - duration string) ===
✓ Inserted document with duration string TTL: fr0IKs6dwrlDcd05ee2DSTuiNdmk-kI3PIcg8_DZjYYTSFccKW1Rg3xjSMCibv1XBqX5z2jvxv7366xPbg9mcw

=== Query Documents ===
✓ Found 3 documents with TTL

=== Update Document ===
✓ Updated document

=== Delete Document ===
✓ Deleted document

✓ All document TTL operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.23s
     Running `target/debug/examples/websocket_ttl`
✓ Authentication successful

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: String("zsZnOUE3e1bnBSTQAejlzuJtuCCzEdR5XEBS2Mm9TRgAdFmJIuxOBUraqbtLUuvsdunqNQNUl7qspCGWkwD7jA")

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved 1 record via WebSocket

Record 1:
  id: "zsZnOUE3e1bnBSTQAejlzuJtuCCzEdR5XEBS2Mm9TRgAdFmJIuxOBUraqbtLUuvsdunqNQNUl7qspCGWkwD7jA"
  name: {"type":"String","value":"WebSocket TTL Test"}
  ttl: "2026-12-04T03:11:54.238414Z"
  value: {"type":"Integer","value":42}

✓ WebSocket TTL example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.83s
     Running `target/debug/examples/http_functions`
🚀 ekoDB Functions Example (Rust/HTTP)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function with Filter

✅ Function saved: NIcfPvGyVSiBAsGtl3KlP12TFljH30Z8LISy8n-eGgp-u24cQhLepKKVWXwEkdSj-F1FgQdEnO5kejMwzDZ2Fw
📊 Found 5 active users

📝 Example 2: Parameterized Pagination with Limit/Skip

✅ Function saved: lqwo0EVKYDrW9MGDNCf919UPNOIizNWmgdidjFc8y-oWslBL_2PtXzYtjmXWn0YPxbpX3m3NgD1JLw_IBVghIA
📊 Page 1: Found 3 users (limit=3, skip=0)
📊 Page 2: Found 2 users (limit=3, skip=3)

📝 Example 3: Complex Filter with Multiple Conditions

✅ Function saved: -rCrS8clURNTsvKC7kkXWbI5qlD5-zpqHj-0k9EavB9kSUcjxON3n0_SXLxc_1_Y8wBAFshz3MJNh6AeqNiC0A
📊 Found 3 users (status=active, score>50, sorted by score)

📝 Example 4: Multi-Stage Pipeline (Query → Group → Calculate)

✅ Function saved: fcnwssyvP6LgTjj3PYe9Pcel65WKurU2BqnBpYnAtzN28RMKrjXI-SI73glLgPDC7YS2_6Yrc0IfbuGvja8NgQ
📊 Pipeline Results: Filtered (age>20) → Grouped by status → 2 groups
   {"avg_score":{"type":"Float","value":60.0},"count":{"type":"Integer","value":5},"max_score":{"type":"Integer","value":100},"status":{"type":"String","value":"active"}}
   {"avg_score":{"type":"Float","value":50.0},"count":{"type":"Integer","value":5},"max_score":{"type":"Integer","value":90},"status":{"type":"String","value":"inactive"}}

📝 Example 4: Function Management

📋 Total scripts: 16
🔍 Retrieved script: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE operations require the encrypted ID
ℹ️  Only CALL can use either ID or label

✅ All examples completed!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.82s
     Running `target/debug/examples/transactions`
✓ Authentication successful

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: UAjVDt770PlSpBpQj4fsdnwaYvq_yrX7MY6A4qDLj31oMPxtzpxGVLScNnPI7vt3FwCFVV_91I35IszZCKEx1A
Created Bob: $500 - ID: 160XLP9wjHOOY2Li77VWdcFrjnCNwdcuNRbxZn_KBWONw-fXnZD_huO8lBYY6pHDeKE_3NfB0TMBXpX0d0yinQ

=== Example 1: Begin Transaction ===
Transaction ID: 735e16e7-e3c0-4121-9f8d-4905f70d77e6

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: "Active"
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: {"type":"Integer","value":800}
Bob: {"type":"Integer","value":700}

=== Example 5: Rollback ===
New transaction: a61e077b-0bb9-43e7-9406-80d9a0b705e6
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: {"type":"Integer","value":700}

=== Cleanup ===
✓ Deleted test accounts

✓ All transaction examples completed
✅ Rust direct examples complete!
🛠️  Building client library...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.21s
✅ Client build complete!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.04s
     Running `target/debug/examples/client_admin`
Admin permissions read successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.97s
     Running `target/debug/examples/client_advanced_crud`
=== ekoDB Advanced CRUD Example (Rust) ===

--- Inserting base document ---
Inserted: Widget Counter (id: iBaPwzaS0I9SRGiN7VSUyfD-Du-RlOAU81l1paXY2q9FlwQvkkfRTjUKtebOLrclRNc_8PaqEgestwKTL8An_Q)

--- update_with_action: increment views by 10 ---
views after increment: Some(Object({"type": String("Integer"), "value": Integer(110)}))

--- update_with_action: decrement views by 3 ---
views after decrement: Some(Object({"type": String("Integer"), "value": Integer(107)}))

--- update_with_action: multiply score by 2 ---
score after multiply: Some(Object({"value": Float(9.0), "type": String("Float")}))

--- update_with_action: push 'ekodb' to tags ---
tags after push: Some(Object({"value": Array([String("rust"), String("database"), String("ekodb")]), "type": String("Array")}))

--- update_with_action: append '-suffix' to label ---
label after append: Some(Object({"type": String("String"), "value": String("prefix-suffix")}))

--- update_with_action: pop last element from tags ---
tags after pop: Some(Object({"type": String("Array"), "value": Array([String("rust"), String("database")])}))

--- update_with_action: remove 'rust' from tags ---
tags after remove: Some(Object({"type": String("Array"), "value": Array([String("database")])}))

--- update_with_action_sequence: increment views + push tag + append label ---
views after sequence: Some(Object({"type": String("Integer"), "value": Integer(157)}))
tags after sequence: Some(Object({"value": Array([String("database"), String("batch")]), "type": String("Array")}))
label after sequence: Some(Object({"value": String("prefix-suffix-v2"), "type": String("String")}))

--- Cleanup ---
Deleted collection

=== All advanced CRUD operations completed ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.09s
     Running `target/debug/examples/client_batch_operations`
✓ Client created

=== Batch Insert (via multiple inserts) ===
✓ Inserted 5 records
✓ Verified: Found 5 total records in collection

=== Update Records ===
✓ Updated 3 records

=== Delete Records ===
✓ Deleted 3 records

=== Cleanup ===
✓ Deleted collection

✓ All batch operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.21s
     Running `target/debug/examples/client_chat_advanced`
=== ekoDB Advanced Chat Features Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: sna4dKnTZe-VwHFlsxBL-lazYZz9wGmF4cgGeB3Y3nLeom9BHc0zNgzNFGLf9ffbVCZwZI11kYW0IfxoVzCeww

=== Sending Initial Message ===
✓ Message sent
  Response: The available product is **ekoDB** — a high-performance database product priced at **$99**.

✓ Second message sent
=== Feature 1: Regenerate AI Response ===
✓ Message regenerated
  New response: ekoDB costs **$99**.

=== Feature 2: Edit Message ===
✓ Message content updated

=== Feature 3: Mark Message as Forgotten ===
✓ Message marked as forgotten (excluded from LLM context)

✓ Message unmarked as forgotten

=== Feature 4: Merge Chat Sessions ===
✓ Created second session: zSYKuSsBGPt3-wPo5R9x_8tVf6dwuBNIA_trk8KeYn-E5VNOtAUT6c73UN6sbcL5f8y82mgicCkxRo65gU2DBw
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: zSYKuSsBGPt3-wPo5R9x_8tVf6dwuBNIA_trk8KeYn-E5VNOtAUT6c73UN6sbcL5f8y82mgicCkxRo65gU2DBw
✓ Deleted chat session: sna4dKnTZe-VwHFlsxBL-lazYZz9wGmF4cgGeB3Y3nLeom9BHc0zNgzNFGLf9ffbVCZwZI11kYW0IfxoVzCeww
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.96s
     Running `target/debug/examples/client_chat_basic`
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: W2v64iMpgctkjv_-HVlupdAUUzRanaOGhriiCFX2LZDH6Pb67zDmOrWpKFS2NHT4sZADuDVoKYFvUEDiuK1f6w

=== Sending Chat Message ===
Message ID: -XHlZwPTFitRNVGz1shAOnbO7R8C_ECS3iyltEBQOTkOzCj1u6cK_Tp81oCAsgCIsNnICkGdAG3PV5Gk59TY2w

=== AI Response ===
Response 1: ekoDB is a high-performance database with intelligent caching, real-time capabilities, and AI integration.

Its features include:
- **AI chat integration:** Ask questions about your database in natural language and get AI-powered responses with relevant context.
- **Search:** Full-text, vector, and hybrid search, with automatic context retrieval.

=== Context Used (3 snippets) ===

Snippet 1:
  Collection: client_chat_basic_rust
  Score: 0.6333
  Matched Fields: ["content", "title", "category"]
  Record: Object {"category": String("features"), "content": String("The chat feature allows you to query your database using natural language and get AI-powered responses with relevant context."), "id": String("KR6vuztaJAgiGClodHiqpW7ewogdS9-9E84_iNsoeRJr2p8xMUtj9pYT1jRu5QJX7U27hN_ZAOPizFq4UiygIg"), "title": String("AI Chat Integration")}

Snippet 2:
  Collection: client_chat_basic_rust
  Score: 0.5222
  Matched Fields: ["category", "content", "title"]
  Record: Object {"category": String("features"), "content": String("ekoDB supports full-text search, vector search, and hybrid search with automatic context retrieval."), "id": String("kVV3V_1yC2MQoEkiw9D5w1hFskDPoNbj-k1UnLEPPLC6Q-wMax-Cn37GRchOL8bwJ53U9HPLIWCfqAEyr2SLTA"), "title": String("Search Features")}

Snippet 3:
  Collection: client_chat_basic_rust
  Score: 0.5222
  Matched Fields: ["content", "title"]
  Record: Object {"category": String("documentation"), "content": String("ekoDB is a high-performance database with intelligent caching, real-time capabilities, and AI integration."), "id": String("mAVeRwhXrdd2L5KV_NcxM2rFPP-FSB7QMYRd6YBHbakVxhDLVt_vmC8f43a60VKNliBoMoOFv-Q8BuzQvzwntQ"), "title": String("Introduction to ekoDB")}

Execution Time: 853ms

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
     Running `target/debug/examples/client_chat_message_stream`
=== ekoDB Chat Message Stream (SSE) Example (Rust) ===

Created session: NWzWAXzTC9gHI5IUauIdxDbpgIGbbqutdcV5JCEIEgyIIi-WeOpF8zoqM-OtUV-DtXkwwwx-dpbbt5H8vX4oRg

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}ekoDB is an open-source, multi-model database project aimed at modern applications, including AI-driven ones. It’s designed to let developers store and query application data and relationships, with support for semantic or vector-style search alongside ordinary data queries.

The name isn’t a general database term, so if you mean a particular ekoDB product or link, share it and I can be more specific.

--- Stream complete ---
Message ID: LIIpMwAL0Oz8A3QPdB2lWSinQE8f3OxR1evmjKsoRGy68sW3iS8zDpHbgOa_lZJ86CxpMvUUCqNxSDmrDrIbpA
Execution time: 6290ms
Context window: 128000 tokens

✓ Chat message stream example completed
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.77s
     Running `target/debug/examples/client_chat_models`
✓ Client created

=== Get All Chat Models ===
Available chat models by provider:

OpenAI models (100):
  - gpt-5.4-mini-2026-03-17
  - gpt-image-2
  - gpt-5.4-pro
  - gpt-realtime-mini-2025-12-15
  - text-embedding-ada-002
  - gpt-4o-mini-tts
  - gpt-4o-2024-08-06
  - o3
  - gpt-realtime-2.1
  - gpt-4.1
  - gpt-5.5
  - text-embedding-3-large
  - gpt-6-sol
  - gpt-live-1.1
  - gpt-5-nano-2025-08-07
  - gpt-audio-mini
  - gpt-4o-mini-tts-2025-03-20
  - gpt-5.2
  - gpt-4.1-mini-2025-04-14
  - gpt-4.1-2025-04-14
  - gpt-4o-mini-2024-07-18
  - gpt-5.4-nano-2026-03-17
  - gpt-4o-transcribe
  - gpt-image-2.5-flare
  - gpt-6.1-sol
  - gpt-6.2-sol-healthcare
  - o3-2025-04-16
  - gpt-5.2-2025-12-11
  - gpt-4.1-mini
  - gpt-4o-mini
  - gpt-image-2.5-sunburst
  - gpt-image-2.5-flare-2026-09-08
  - gpt-6-luna
  - gpt-6-astra-healthcare
  - gpt-realtime-2.1-mini
  - tts-1
  - gpt-5-mini
  - omni-moderation-2024-09-26
  - gpt-5-mini-2025-08-07
  - gpt-realtime-2025-08-28
  - gpt-5.4-2026-03-05
  - gpt-live-transcribe
  - gpt-5-nano
  - gpt-5.6-luna
  - gpt-image-2.5-sunburst-2026-09-08
  - gpt-image-2.6-flare
  - gpt-4o-2024-11-20
  - omni-moderation-latest
  - gpt-realtime
  - tts-1-hd
  - gpt-realtime-1.5
  - gpt-realtime-2
  - gpt-5-search-api
  - gpt-5.5-2026-04-23
  - gpt-5.1
  - whisper-1
  - gpt-5.4-mini
  - gpt-5-pro
  - gpt-realtime-whisper
  - gpt-5.2-pro
  - gpt-live-1
  - gpt-image-2.6-sunburst
  - tts-1-hd-1106
  - gpt-realtime-mini
  - gpt-5.4
  - gpt-4o-transcribe-diarize
  - gpt-5.1-2025-11-13
  - gpt-5.6-terra
  - text-embedding-3-small
  - gpt-audio-1.5
  - gpt-6-astra
  - gpt-6.1-terra
  - gpt-6.1-sol-healthcare
  - gpt-6.2-sol
  - gpt-4o
  - gpt-4o-mini-tts-2025-12-15
  - gpt-image-2-2026-04-21
  - gpt-4o-mini-transcribe
  - gpt-audio
  - gpt-5.4-nano
  - gpt-5.3-codex
  - gpt-5
  - gpt-audio-mini-2025-12-15
  - gpt-transcribe
  - gpt-5-search-api-2025-10-14
  - gpt-4o-mini-transcribe-2025-12-15
  - gpt-5-2025-08-07
  - tts-1-1106
  - gpt-5.5-pro
  - gpt-5-pro-2025-10-06
  - chat-latest
  - gpt-5.2-pro-2025-12-11
  - gpt-4o-mini-transcribe-2025-03-20
  - gpt-audio-2025-08-28
  - gpt-5.4-pro-2026-03-05
  - gpt-realtime-translate
  - gpt-5.6-sol
  - gpt-5.5-pro-2026-04-23
  - gpt-6.2-astra
  - gpt-6.2-astra-healthcare

Anthropic models (14):
  - claude-fable-5-2
  - claude-haiku-5-5
  - claude-sonnet-5-5
  - claude-opus-5-5
  - claude-fable-5-1
  - claude-opus-5
  - claude-sonnet-5
  - claude-fable-5
  - claude-opus-4-8
  - claude-opus-4-7
  - claude-sonnet-4-6
  - claude-opus-4-6
  - claude-opus-4-5-20251101
  - claude-haiku-4-5-20251001

Perplexity models (0):

Gemini models (67):
  - gemini-2.5-flash-preview-tts
  - gemini-2.5-pro-preview-tts
  - gemma-4-26b-a4b-it
  - gemma-4-31b-it
  - gemini-flash-latest
  - gemini-flash-lite-latest
  - gemini-pro-latest
  - gemini-2.5-pro
  - gemini-2.5-flash
  - gemini-2.5-flash-lite
  - gemini-2.5-flash-image
  - gemini-3-flash-preview
  - gemini-3.1-pro-preview
  - gemini-3.1-pro-preview-customtools
  - gemini-3.1-flash-lite-preview
  - gemini-3.1-flash-lite
  - gemini-3-pro-image-preview
  - gemini-3-pro-image
  - nano-banana-pro-preview
  - gemini-3.1-flash-image-preview
  - gemini-3.1-flash-image
  - gemini-3.1-flash-lite-image
  - gemini-nano-banana-2.1
  - gemini-3.5-flash
  - gemini-3.5-flash-lite
  - gemini-omni-flash-preview
  - gemini-omni-1.1-flash
  - gemini-omni-1.2-flash
  - gemini-3.5-transcribe
  - gemini-3.6-flash
  - gemini-3.7-flash
  - gemini-3.8-flash
  - gemini-4-argon
  - gemini-4-carbon
  - gemini-4-hydrogen
  - gemini-4-neon
  - lyria-3-clip-preview
  - lyria-3-pro-preview
  - lyria-3.5
  - gemini-3.1-flash-tts-preview
  - gemini-3.8-flash-tts
  - gemini-3.8-flash-lite-tts
  - gemini-robotics-er-2-preview
  - gemini-2.5-computer-use-preview-10-2025
  - antigravity-preview-05-2026
  - antigravity-preview-09-2026
  - antigravity-preview-latest
  - deep-research-max-preview-04-2026
  - deep-research-preview-04-2026
  - gemini-embedding-001
  - gemini-embedding-2-preview
  - gemini-embedding-2
  - aqa
  - gemini-3.5-transcribe-live
  - gemini-2.5-flash-native-audio-latest
  - gemini-2.5-flash-native-audio-preview-09-2025
  - gemini-2.5-flash-native-audio-preview-12-2025
  - gemini-3.1-flash-live-preview
  - gemini-3.8-live
  - gemini-3.8-live-extended-thinking
  - gemini-4-live
  - genie-4
  - gemini-robotics-er-2-streaming-preview
  - gemini-3.5-live-translate-preview
  - gemini-4-live-translate
  - lyria-realtime-exp
  - gemini-decision-1

Provider status:
  anthropic: ok 14 models
  gemini: ok 67 models
  openai: ok 100 models
  perplexity: not_configured (unverified) No Perplexity API Key

=== Get Models for Specific Provider ===

openai models (100):
  - gpt-5.4-mini-2026-03-17
  - gpt-image-2
  - gpt-5.4-pro
  - gpt-realtime-mini-2025-12-15
  - text-embedding-ada-002
  ... and 95 more

anthropic models (14):
  - claude-fable-5-2
  - claude-haiku-5-5
  - claude-sonnet-5-5
  - claude-opus-5-5
  - claude-fable-5-1
  ... and 9 more
GetChatModel(perplexity) error: Record not found

✓ Chat Models API example complete
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.02s
     Running `target/debug/examples/client_chat_sessions`
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: X4H5JbzXYLD9_0uW3qBZhsiQXStfUj5Cxh8j9HdA8hbuiQPBMEtiZmIECgXHclXVpIk-O0FskHcTL0dPsy59WQ
=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, a high-performance database with AI capabilities, priced at **$99**.

✓ Message 2 sent
  Response: ekoDB costs **$99**.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: kLkttcFjPFHg-roqAsf127hlICOJK3HqexERfQ3FyBdvxhH5f2V_Dyb8N13FrGnxme6GYdctIMEx_A0pbS0LjQ
  Parent: X4H5JbzXYLD9_0uW3qBZhsiQXStfUj5Cxh8j9HdA8hbuiQPBMEtiZmIECgXHclXVpIk-O0FskHcTL0dPsy59WQ

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: kLkttcFjPFHg-roqAsf127hlICOJK3HqexERfQ3FyBdvxhH5f2V_Dyb8N13FrGnxme6GYdctIMEx_A0pbS0LjQ (Untitled)
  Session 2: X4H5JbzXYLD9_0uW3qBZhsiQXStfUj5Cxh8j9HdA8hbuiQPBMEtiZmIECgXHclXVpIk-O0FskHcTL0dPsy59WQ (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: kLkttcFjPFHg-roqAsf127hlICOJK3HqexERfQ3FyBdvxhH5f2V_Dyb8N13FrGnxme6GYdctIMEx_A0pbS0LjQ

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.88s
     Running `target/debug/examples/client_collection_management`
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: "aHPGTM4T-DAXzhipIvveEXjv1NVL9iC0GmSurOYqI0YhbxtbZsSdRbIsIcuuo8slZaTqr3uZQAOQJNElDpvp_A"

=== List Collections ===
Total collections: 29
Sample collections: ["test_accounts", "chat_agent_configs__ek0_testing", "schema_users_client_ts", "chat_tasks__ek0_testing", "schema_documents_client_go"]

=== Count Documents ===
Document count: 1

=== Check Collection Exists ===
Collection exists: true

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.85s
     Running `target/debug/examples/client_collection_utils`
✓ Client created

=== Check Collection Exists (Before Creation) ===
Collection 'collection_utils_test_rust' exists: false

=== Creating Test Documents ===
Created 5 test documents

=== Check Collection Exists (After Creation) ===
Collection 'collection_utils_test_rust' exists: true

=== Count Documents ===
Document count in 'collection_utils_test_rust': 5

=== List Collections ===
Total collections: 29
  - test_accounts
  - chat_agent_configs__ek0_testing
  - schema_users_client_ts
  - chat_tasks__ek0_testing
  - schema_documents_client_go
  - schema_users_client_go
  - schema_employees_client_go
  - schema_employees_client_ts
  - product_cache
  - chat_goal_templates__ek0_testing
  - schedules__ek0_testing
  - chat_raw_completions__ek0_testing
  - chat_configurations__ek0_testing
  - github_cache
  - schema_documents_client_ts
  - schema_products_client_ts
  - audit__ek0_testing
  - collection_utils_test_rust <-- our test
  - schema_products_client_go
  - chat_goals__ek0_testing
  - functions__ek0_testing
  - agent_function_versions__ek0_testing
  - chat_turns__ek0_testing
  - chat_messages__ek0_testing
  - test_collection
  - schema_users_client_js
  - schema_employees_client_js
  - schema_documents_client_js
  - schema_products_client_js

=== Check Non-Existent Collection ===
Collection 'nonexistent_collection_xyz' exists: false

=== Cleanup ===
Deleted collection 'collection_utils_test_rust'

✓ Collection Utilities example complete
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.84s
     Running `target/debug/examples/client_concurrency_stages`
✓ Client created
✓ conc_demo_pay saved
✓ conc_demo_rl_fail saved
✓ conc_demo_rl_skip saved
✓ conc_demo_lock saved

Invoke them like:
  POST /api/functions/conc_demo_pay        { "idempotency_key": "...", "amount": 100 }
  POST /api/functions/conc_demo_rl_fail    { "user_id": 42 }
  POST /api/functions/conc_demo_rl_skip    { "user_id": 42 }
  POST /api/functions/conc_demo_lock       { "resource": "queue:drain" }

✓ Cleaned up demo functions
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.09s
     Running `target/debug/examples/client_convenience_methods`
=== ekoDB Convenience Methods Example ===

=== Record Builder Pattern ===
✓ Created record with fluent builder: Record({"id": String("4FyjegKaZWcXJbLN_7T0qcrE7rDfYkPo735pYmx6xD_OVl5U_rnsneTBhg78yplS-2UREcgZcRZhGk0a39ZKNQ")})

=== Upsert Operation ===
✓ First upsert (insert): Record({"id": String("bob-b27e4a52cef14729a35d947f36698ab0")})
✓ Second upsert (update): Record({"email": Object({"type": String("String"), "value": String("bob.smith@newdomain.com")}), "id": String("bob-b27e4a52cef14729a35d947f36698ab0"), "name": Object({"value": String("Bob Smith"), "type": String("String")}), "age": Object({"type": String("Integer"), "value": Integer(36)})})

=== Find One Operation ===
✓ Found user by email: Record({"email": Object({"type": String("String"), "value": String("alice@example.com")}), "name": Object({"type": String("String"), "value": String("Alice Johnson")}), "id": String("4FyjegKaZWcXJbLN_7T0qcrE7rDfYkPo735pYmx6xD_OVl5U_rnsneTBhg78yplS-2UREcgZcRZhGk0a39ZKNQ"), "active": Object({"value": Boolean(true), "type": String("Boolean")}), "age": Object({"type": String("Integer"), "value": Integer(28)})})
✓ User not found (as expected)

=== Exists Check ===
✓ Record exists: true
✓ Fake record exists: false (should be false)

=== Pagination ===
✓ Inserted 25 records for pagination
✓ Page 1: 10 records (expected 10)
✓ Page 2: 10 records (expected 10)
✓ Page 3: 7 records (expected 7)

=== Cleanup ===
✓ Deleted collection

✅ All convenience methods demonstrated successfully!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.88s
     Running `target/debug/examples/client_crypto_stages`
✓ Client created
✓ crypto_demo_hmac_rs saved
✓ crypto_demo_aes_rs saved
✓ crypto_demo_uuid_rs saved
✓ crypto_demo_totp_rs saved
✓ crypto_demo_encoding_rs saved

All crypto-stage demos defined. Invoke any of them with:
  POST /api/functions/crypto_demo_hmac_rs { "payload": "hi" }
  POST /api/functions/crypto_demo_aes_rs { "plaintext": "secret" }
  POST /api/functions/crypto_demo_uuid_rs
  POST /api/functions/crypto_demo_totp_rs
  POST /api/functions/crypto_demo_encoding_rs { "title": "Héllo World" }

✓ Cleaned up demo functions
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.02s
     Running `target/debug/examples/client_distinct_values`
=== ekoDB Distinct Values Example ===

=== Inserting Sample Products ===
Inserted 8 products

=== Distinct Categories (all products) ===
Found 3 distinct categories:
  - {"type":"String","value":"books"}
  - {"type":"String","value":"clothing"}
  - {"type":"String","value":"electronics"}

=== Distinct Statuses (all products) ===
Found 3 distinct statuses:
  - {"type":"String","value":"active"}
  - {"type":"String","value":"archived"}
  - {"type":"String","value":"discontinued"}

=== Distinct Statuses in Electronics ===
Found 2 distinct statuses for electronics:
  - {"type":"String","value":"active"}
  - {"type":"String","value":"discontinued"}

Cleanup done.
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.99s
     Running `target/debug/examples/client_document_ttl`
✓ Client created

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: "Q-tmkRZ_LkGA6lWbuU2fDs6iR-P7fil19p7fwCTsUJtQeHFlLlnbQqm2QkA2VAvE6PJxex6DrCcnlaoWKwk00A"

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: Some(String("sChGePQzOtxmizMAQG_pAkFrT4zfHeQS3qqIbwDZJ8Sxq1MqHovDTqepWHbb_kuVcgble-dWKCMEeIy2s1yJ7w"))

=== Query Documents ===
✓ Found 2 documents with TTL

=== Update Document ===
✓ Updated document

=== Delete Document ===
✓ Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All document TTL operations completed successfully

💡 Note: Documents with TTL will automatically expire after the specified duration
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.45s
     Running `target/debug/examples/client_edge_cache`
=== ekoDB as Edge Cache - Simple Example ===

Setting up edge cache collection...
✓ Cache entry created

Creating edge cache lookup script...
✓ Edge cache script created: Rv2YPLWhAkZkKbfVC-sQ_nejR3ZF2UJ6sv97NZ_oSxn0RgcZkQFpWBP7vqoBzuPHqgfIpPuObuy8XWemcKrSKQ

Call 1: Cache lookup
Response time: 0ms
Found 1 cached entries

Call 2: Cache lookup (connection warm)
Response time: 0ms
Found 1 cached entries

=== The Magic ===
- Your DATABASE is your EDGE
- No Redis needed
- No CDN needed
- No cache invalidation logic needed (TTL handles it)
- With ripples: All nodes auto-sync cache
- One service: Database + Cache + Edge Functions

🧹 Cleaning up...
✓ Cleanup complete

✓ Example complete!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.61s
     Running `target/debug/examples/client_function_composition`
=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user_rs
✅ Saved composed function: get_user_wrapper_rs (calls fetch_user_rs + projects fields)

📊 Result from composed function:
   Records: 1
   Name: User 1
   Department: engineering

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user_rs (uses KV)
✅ Saved SWR function using composition: swr_user_rs

First call (cache miss - will fetch from API):
   ⏱️  Duration: 82.417875ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "website": "hildegard.org",
      "name": "Leanne Graham",
      "username": "Bret",
      "phone": "1-770-736-8031 x56442",
      "email": "Sincere@april.biz",
   ...

Second call (cache hit - from cache):
   ⏱️  Duration: 4.516625ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "name": "Leanne Graham",
      "id": 1,
      "company": {
        "bs": "harness real-time e-markets",
        "name": "Romaguera-Crona",
   ...
   🚀 Cache speedup: 18.2x faster!

📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user_rs
✅ Level 2 function: fetch_slim_user_rs (calls validate_user_rs)
✅ Level 3 function: get_verified_user_rs (calls fetch_slim_user_rs)

📊 Result from 3-level nested composition:
   Records: 1
   Name: User 1
   Department: engineering

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_enriched_user: Used in 50 workflows
   - get_engineering_user: Specific workflow


✅ Cleanup complete
✅ All composition examples completed!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.50s
     Running `target/debug/examples/client_function_contract`
client_function_contract: ok
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.52s
     Running `target/debug/examples/client_functions_advanced`
🚀 ekoDB Rust Advanced Functions Example

📋 Setting up test data...
✅ Created 8 products

📝 Example 1: List All Products

✅ Function saved
📊 Found 8 products
⏱️  Execution time: 0ms

📝 Example 2: Group Products by Category

✅ Function saved
📊 Category breakdown:
   Record({"count": Object({"type": String("Integer"), "value": Integer(3)}), "avg_price": Object({"type": String("Float"), "value": Float(365.6666666666667)}), "category": Object({"value": String("Furniture"), "type": String("String")})})
   Record({"count": Object({"type": String("Integer"), "value": Integer(5)}), "avg_price": Object({"type": String("Float"), "value": Float(367.0)}), "category": Object({"type": String("String"), "value": String("Electronics")})})
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All advanced script examples finished!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.63s
     Running `target/debug/examples/client_functions_ai`
🚀 ekoDB Rust AI Functions Example

📋 Setting up test data...
✅ Created 2 articles

📝 Example 1: Simple Chat Completion

✅ Chat script saved
🤖 AI Response:
   Vector databases store embeddings—numerical representations of text, images, audio, and other data—and make it efficient to find items that are *similar in meaning or content*, not just exact matches.

Key benefits include:

- **Semantic search:** Finds relevant results even when they don’t share the query’s exact words.
- **Fast similarity search at scale:** Uses specialized indexing to search large collections of vectors efficiently.
- **Support for AI applications:** Helps power recommendation systems, image and audio search, and retrieval-augmented generation (RAG).
- **Metadata filtering:** Can narrow similarity results by attributes such as date, category, or permissions.
- **Flexible data use:** Works well with unstructured content that traditional keyword or relational queries may not handle as naturally.

They’re most useful when similarity search is central; traditional databases may be simpler for exact-match queries and structured transactions.
⏱️  Execution time: 0ms

📝 Example 2: Generate Embeddings

✅ Embed script saved
📊 Generated 2 embeddings
   Dimensions: 1536
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All AI script examples finished!

💡 This example demonstrates:
   ✅ Chat completions with system/user messages
   ✅ Embedding generation for text
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.53s
     Running `target/debug/examples/client_functions_complete`
🚀 ekoDB Rust Complete Functions Example

📋 Demonstrates: FindAll, Group, Count, Multi-stage Pipelines

📋 Setting up complete test data...
✅ Created 5 products

📝 Example 1: FindAll + Group (Simple Aggregation)

✅ Function saved: jZTnXsBClHsjJwf4gLb202t6uoh9jP7OrGZ8YRt5yVygWCQvT3zYcT7fc25OHY_SDyAzD8GOukpznpPBqX-M2Q
📊 Found 2 product groups
   Record({"avg_price": Object({"type": String("Float"), "value": Float(474.0)}), "count": Object({"type": String("Integer"), "value": Integer(2)}), "category": Object({"value": String("Furniture"), "type": String("String")})})
   Record({"avg_price": Object({"value": Float(575.6666666666666), "type": String("Float")}), "category": Object({"value": String("Electronics"), "type": String("String")}), "count": Object({"value": Integer(3), "type": String("Integer")})})
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   Record({"count": Object({"value": Integer(3), "type": String("Integer")}), "category": Object({"value": String("Electronics"), "type": String("String")})})
   Record({"category": Object({"type": String("String"), "value": String("Furniture")}), "count": Object({"value": Integer(2), "type": String("Integer")})})
⏱️  Execution time: 0ms

📝 Example 4: High Rating Products

✅ Function saved
📊 Found 3 products
⏱️  Execution time: 0ms

📝 Example 5: function with Parameter Definition

✅ Function saved
📊 Found 3 products
⏱️  Execution time: 0ms

📝 Example 6: Multi-Stage Pipeline (FindAll → Group → Count)

✅ Function saved
📊 Pipeline executed 3 stages
⏱️  Total execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All complete script examples finished!

💡 This example demonstrates ekoDB's function system:
   ✅ FindAll operations
   ✅ Group aggregations (Count, Average)
   ✅ Multi-stage pipelines (FindAll → Group → Count)
   ✅ Parameter definitions
   ✅ Function management (save, call, delete)
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.61s
     Running `target/debug/examples/client_functions_crud`
🚀 ekoDB Rust CRUD Functions Example

📋 Setting up test data...
✅ Created 10 test users

📝 Example 1: List All Users

✅ Function saved
📊 Found 10 users
⏱️  Execution time: 0ms

📝 Example 2: Count Users by Status

✅ Function saved
📊 User counts by status:
   Record({"count": Object({"type": String("Integer"), "value": Integer(3)}), "status": Object({"type": String("String"), "value": String("inactive")})})
   Record({"count": Object({"type": String("Integer"), "value": Integer(7)}), "status": Object({"value": String("active"), "type": String("String")})})
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All CRUD script examples finished!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.82s
     Running `target/debug/examples/client_functions_kv_wrapped`
🚀 ekoDB Rust KV Store & Wrapped Types Example

📋 Demonstrates:
   • Wrapped type field builders (UUID, Decimal, DateTime, etc.)
   • KV store operations (get, set, delete, exists, query)
   • KV operations within scripts
   • Combined wrapped types + KV workflows

📝 Example 1: Inserting Records with Wrapped Types

✅ Inserted order: Some(String("GDk7t63whqAU1V_R_9Y1_VwAzDV-K7WnhfjzMwrFaeXFu9E8zWJRdNNMEVUiZehWhrgMoCek1UCBLaso17vUZA"))
✅ Inserted 2 products with wrapped types

📝 Example 2: function with Wrapped Type Parameters

✅ Function saved: DPZ3EOHY5CD96OuGuElGVfkVErp04VzdIIS2Y-KUwFZ2OXgAsxf3KS6PXoaRAYrEdUg-0o1hAH_HAX3oBdnPNg
📊 function executed
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: Some(Object {"type": String("Object"), "value": Object {"role": String("admin"), "userId": String("user_abc")}})
🔍 Key exists: true
✅ Set cached data
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: 8pSmnKsR_Ok5B95kXl69qBV0YPYpy6wR3bSU8ad-nsD9D6MWq0HlH85NolDr9wJRMs60XEkpaAi-G11EmfrjYg
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: Combined Wrapped Types + KV Function

✅ Function saved: p-ZrIEFFz2a7Vshn77bMS4B_UnvndUtOVvINZMCNgYO5hsN8_pUnVieP_Xj6QhKFcXXKYWjycMaCt2N_xGOGZA
📊 Processed order with caching
⏱️  Stages executed: 1
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All KV & Wrapped Types examples completed!

💡 Key takeaways:
   ✅ Use FieldType variants for type-safe wrapped values
   ✅ FieldType::Decimal preserves precision (no floating point errors)
   ✅ KV store is great for caching and quick lookups
   ✅ KV operations work within scripts
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.70s
     Running `target/debug/examples/client_functions_search`
🚀 ekoDB Rust Search Functions Example

📋 Setting up test data...
✅ Inserted 5 documents

📝 Example 1: List All Documents

✅ Function saved
📊 Found 5 documents
   1. Natural Language Processing (AI)
   2. Introduction to Machine Learning (AI)
   3. Getting Started with ekoDB (Database)
   4. Vector Databases Explained (Database)
   5. Database Design Principles (Database)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   Record({"category": Object({"type": String("String"), "value": String("AI")}), "count": Object({"type": String("Integer"), "value": Integer(2)})})
   Record({"count": Object({"type": String("Integer"), "value": Integer(3)}), "category": Object({"type": String("String"), "value": String("Database")})})
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search script examples finished!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.59s
     Running `target/debug/examples/client_functions`
=== ekoDB Rust Client - Functions Example ===

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

✅ Function saved: v9tm61u07v5qtoPMI69EOUKJlgdHP1bdQViMsxLt9AB121A8RBPZidS6OrxFa-AOX4vIndmmteIiHrDV2C8_Sg
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: ZoBInSaPJqj4fdyf8P3LDCoQ-SeWgJW0mrg0TKnXy2AugyR7yyUJFyrJoACTYY1YPJg_Qe86HJonc4J3KuGJtg
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: _LceTy91yERZK9kYf30Fv6a3deYwnhTMobk_3QJ7yPTw4qPfE2SSvHKLzcciL_2Sg3HIqSrx5qWB_bYaP5b2yQ
📊 Statistics: 2 groups

📝 Example 4: Function Management

📋 Total functions: 15
🔍 Retrieved function: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.


✅ All examples completed!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.02s
     Running `target/debug/examples/client_goal_templates`
=== ekoDB Goal Template CRUD Example (Rust) ===

--- Creating goal template ---
Created template: Data Migration (id: Tabh3dX405H4vC95PTJTgPGftp72tCCFiV0CdOs-YKqMmWdp3AAqdCfhIjWAeJ5JT842-O3gnEjD07DPW2EAOQ)

--- Listing templates ---
Templates: {"count":1,"items":[{"description":{"type":"String","value":"Template for migrating data between schemas"},"id":"Tabh3dX405H4vC95PTJTgPGftp72tCCFiV0CdOs-YKqMmWdp3AAqdCfhIjWAeJ5JT842-O3gnEjD07DPW2EAOQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"steps":{"type":"Array","value":[{"description":"Analyze source schema"},{"description":"Create target schema"},{"description":"Migrate records"},{"description":"Validate results"}]},"title":{"type":"String","value":"Data Migration"}}],"total":1}

--- Getting template ---
Fetched: {"type":"String","value":"Data Migration"}

--- Updating template ---
Updated description: {"type":"String","value":"Updated: comprehensive data migration workflow"}

--- Deleting template ---
Template deleted successfully

✓ Goal template CRUD example completed
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.00s
     Running `target/debug/examples/client_goals_tasks_agents`
=== ekoDB Goals, Tasks & Agents Integration Example (Rust) ===

--- Goal: create ---
Created goal: "Deploy v2.0 to production" (id: BrqBrzYhsbCYs_Q0eWX7dW0HRNSxe2D3fMOI0lo6-H-3i7hgtrUUofsxt5gef9BHGYTGng6EwN5y9xJEkisqKQ)

--- Goal: list ---
Goals: {"count":1,"goals":[{"created_at":{"type":"DateTime","value":"2026-12-04T02:13:03.705660+00:00"},"description":{"type":"String","value":"Full release cycle for version 2.0"},"id":"BrqBrzYhsbCYs_Q0eWX7dW0HRNSxe2D3fMOI0lo6-H-3i7hgtrUUofsxt5gef9BHGYTGng6EwN5y9xJEkisqKQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"pending"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.705660+00:00"}}],"total":1}

--- Goal: get ---
Fetched goal: {"type":"String","value":"Deploy v2.0 to production"}

--- Goal: update ---
Updated description: {"type":"String","value":"Updated: full v2.0 release with rollback plan"}

--- Goal: search ---
Search results: {"count":1,"items":[{"_score":12.87,"created_at":{"type":"DateTime","value":"2026-12-04T02:13:03.705660+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"BrqBrzYhsbCYs_Q0eWX7dW0HRNSxe2D3fMOI0lo6-H-3i7hgtrUUofsxt5gef9BHGYTGng6EwN5y9xJEkisqKQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"pending"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.711246+00:00"}}]}

--- Goal step: start (step 0) ---
Step 0 started: {"created_at":{"type":"DateTime","value":"2026-12-04T02:13:03.705660+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"BrqBrzYhsbCYs_Q0eWX7dW0HRNSxe2D3fMOI0lo6-H-3i7hgtrUUofsxt5gef9BHGYTGng6EwN5y9xJEkisqKQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"in_progress"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"status\":\"InProgress\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.716155+00:00"}}

--- Goal step: complete (step 0) ---
Step 0 completed: {"created_at":{"type":"DateTime","value":"2026-12-04T02:13:03.705660+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"BrqBrzYhsbCYs_Q0eWX7dW0HRNSxe2D3fMOI0lo6-H-3i7hgtrUUofsxt5gef9BHGYTGng6EwN5y9xJEkisqKQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"in_progress"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"result\":\"All 247 tests passed\",\"status\":\"Completed\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.730142+00:00"}}

--- Goal step: start (step 1) ---
Step 1 started

--- Goal step: fail (step 1) ---
Step 1 failed: {"created_at":{"type":"DateTime","value":"2026-12-04T02:13:03.705660+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"BrqBrzYhsbCYs_Q0eWX7dW0HRNSxe2D3fMOI0lo6-H-3i7hgtrUUofsxt5gef9BHGYTGng6EwN5y9xJEkisqKQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"in_progress"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"result\":\"All 247 tests passed\",\"status\":\"Completed\"},{\"description\":\"Build release artifacts\",\"error\":\"Build timeout after 300s\",\"status\":\"Failed\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.738794+00:00"}}

--- Goal: complete ---
Goal completed (pending review): {"completed_at":{"type":"DateTime","value":"2026-12-04T02:13:03.743179+00:00"},"created_at":{"type":"DateTime","value":"2026-12-04T02:13:03.705660+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"BrqBrzYhsbCYs_Q0eWX7dW0HRNSxe2D3fMOI0lo6-H-3i7hgtrUUofsxt5gef9BHGYTGng6EwN5y9xJEkisqKQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"pending_review"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"result\":\"All 247 tests passed\",\"status\":\"Completed\"},{\"description\":\"Build release artifacts\",\"error\":\"Build timeout after 300s\",\"status\":\"Failed\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"summary":{"type":"String","value":"Partial completion — step 1 failed"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.743179+00:00"}}

--- Goal: approve ---
Goal approved: {"completed_at":{"type":"DateTime","value":"2026-12-04T02:13:03.743179+00:00"},"created_at":{"type":"DateTime","value":"2026-12-04T02:13:03.705660+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"BrqBrzYhsbCYs_Q0eWX7dW0HRNSxe2D3fMOI0lo6-H-3i7hgtrUUofsxt5gef9BHGYTGng6EwN5y9xJEkisqKQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"in_progress"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"result\":\"All 247 tests passed\",\"status\":\"Completed\"},{\"description\":\"Build release artifacts\",\"error\":\"Build timeout after 300s\",\"status\":\"Failed\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"summary":{"type":"String","value":"Partial completion — step 1 failed"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.747641+00:00"}}

--- Goal: create (for rejection) ---
Created goal2: "Refactor auth module" (id: IVl35v0Z6HXweHxz_5glFtHz2X9Dy5LQoTxgcn2KOceR15RuLoBpUTKAaMBZqhDVdyMvucuDdRBoHjf_POQZkQ)

--- Goal: complete (goal2) ---

--- Goal: reject ---
Goal rejected: {"completed_at":{"type":"DateTime","value":"2026-12-04T02:13:03.761991+00:00"},"created_at":{"type":"DateTime","value":"2026-12-04T02:13:03.752100+00:00"},"description":{"type":"String","value":"Rewrite JWT handling"},"id":"IVl35v0Z6HXweHxz_5glFtHz2X9Dy5LQoTxgcn2KOceR15RuLoBpUTKAaMBZqhDVdyMvucuDdRBoHjf_POQZkQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"reason":{"type":"String","value":"Breaks backward compatibility"},"status":{"type":"String","value":"failed"},"steps":{"type":"String","value":"[]"},"summary":{"type":"String","value":"Completed refactor"},"title":{"type":"String","value":"Refactor auth module"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.761991+00:00"}}

--- Task: create ---
Created task: Nightly backup (id: IG2bltDUtHDTvBQqMtMpZE3Estr-i7gUpi0r0pMank20sz_-WWoO4wPBKiPqqdPH_bV8ZRlHnfXWRQ0e-p8WQQ)

--- Task: list ---
Tasks: {"count":1,"items":[{"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"IG2bltDUtHDTvBQqMtMpZE3Estr-i7gUpi0r0pMank20sz_-WWoO4wPBKiPqqdPH_bV8ZRlHnfXWRQ0e-p8WQQ","max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"schedule":{"type":"String","value":"0 2 * * *"},"title":{"type":"String","value":"Nightly backup"}}],"total":1}

--- Task: get ---
Fetched task: {"type":"String","value":"Nightly backup"}

--- Task: start ---
Task started: {"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"IG2bltDUtHDTvBQqMtMpZE3Estr-i7gUpi0r0pMank20sz_-WWoO4wPBKiPqqdPH_bV8ZRlHnfXWRQ0e-p8WQQ","max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"running"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.774858+00:00"}}

--- Task: succeed ---
Task succeeded: {"consecutive_failures":{"type":"Integer","value":0},"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"IG2bltDUtHDTvBQqMtMpZE3Estr-i7gUpi0r0pMank20sz_-WWoO4wPBKiPqqdPH_bV8ZRlHnfXWRQ0e-p8WQQ","last_error":{"type":"Null","value":null},"last_run":{"type":"DateTime","value":"2026-12-04T02:13:03.779221+00:00"},"max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_count":{"type":"Integer","value":1},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"active"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.779221+00:00"}}

--- Task: start (round 2) ---

--- Task: pause ---
Task paused: {"consecutive_failures":{"type":"Integer","value":0},"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"IG2bltDUtHDTvBQqMtMpZE3Estr-i7gUpi0r0pMank20sz_-WWoO4wPBKiPqqdPH_bV8ZRlHnfXWRQ0e-p8WQQ","last_error":{"type":"Null","value":null},"last_run":{"type":"DateTime","value":"2026-12-04T02:13:03.779221+00:00"},"max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_count":{"type":"Integer","value":1},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"paused"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.787914+00:00"}}

--- Task: resume ---
Task resumed: {"consecutive_failures":{"type":"Integer","value":0},"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"IG2bltDUtHDTvBQqMtMpZE3Estr-i7gUpi0r0pMank20sz_-WWoO4wPBKiPqqdPH_bV8ZRlHnfXWRQ0e-p8WQQ","last_error":{"type":"Null","value":null},"last_run":{"type":"DateTime","value":"2026-12-04T02:13:03.779221+00:00"},"max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_count":{"type":"Integer","value":1},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"active"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.794068+00:00"}}

--- Task: fail ---
Task failed: {"consecutive_failures":{"type":"Integer","value":1},"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"IG2bltDUtHDTvBQqMtMpZE3Estr-i7gUpi0r0pMank20sz_-WWoO4wPBKiPqqdPH_bV8ZRlHnfXWRQ0e-p8WQQ","last_error":{"type":"String","value":"S3 bucket access denied"},"last_run":{"type":"DateTime","value":"2026-12-04T02:13:03.798750+00:00"},"max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_count":{"type":"Integer","value":1},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"active"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-12-04T02:13:03.798750+00:00"}}

--- Task: due ---
Due tasks: {"count":0,"items":[]}

--- Task: delete ---
Task deleted

--- Agent: create ---
Created agent: backup-agent (id: fr2jMT0ScHP07f4VTZ7RXBw45sCMzC06gSePwg27Dev19ElvgPJIfbGoK4ZH4XCYcDsEC9NXVadYtpRIo2u8Nw)

--- Agent: list ---
Agents: {"count":1,"items":[{"capabilities":{"type":"Array","value":["backup","restore","verify"]},"deployment_id":{"type":"String","value":"deploy-abc-123"},"description":{"type":"String","value":"Handles nightly backups and restores"},"id":"fr2jMT0ScHP07f4VTZ7RXBw45sCMzC06gSePwg27Dev19ElvgPJIfbGoK4ZH4XCYcDsEC9NXVadYtpRIo2u8Nw","llm_model":{"type":"String","value":"gpt-6-luna"},"name":{"type":"String","value":"backup-agent"},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_policy":{"type":"String","value":"{\"trigger\":{\"allow_write_operations\":false,\"write_tools\":[]},\"eval\":{\"allow_write_operations\":false,\"write_tools\":[]},\"customer\":{\"allow_write_operations\":false,\"write_tools\":[]}}"}}],"total":1}

--- Agent: get ---
Fetched agent: {"type":"String","value":"backup-agent"}

--- Agent: get_by_name ---
Found by name: {"type":"String","value":"backup-agent"}

--- Agent: update ---
Updated agent description: {"type":"String","value":"Handles backups, restores, and disaster recovery"}

--- Agent: agents_by_deployment ---
Agents in deployment: {"count":0,"items":[]}
WARNING: agents_by_deployment omitted created agent fr2jMT0ScHP07f4VTZ7RXBw45sCMzC06gSePwg27Dev19ElvgPJIfbGoK4ZH4XCYcDsEC9NXVadYtpRIo2u8Nw; TODO: check/fix the server-side deployment lookup

--- Agent: delete ---
Agent deleted

--- Goal: delete ---
Goal 1 deleted
Goal 2 deleted

=== All goals, tasks & agents operations completed ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.04s
     Running `target/debug/examples/client_joins`
=== ekoDB Rust Client - Join Operations Example ===

=== Setting up sample data ===
✓ Sample data created

=== Example 1: Single collection join (users with departments) ===
✓ Found 2 users with department data
  - user 1: name present=true, joined departments=1
  - user 2: name present=true, joined departments=1

=== Example 2: Join with filtering ===
✓ Found 1 users in Engineering
  - user 1: name present=true, department location present=true

=== Example 3: Join with user profiles ===
✓ Found 2 users with profile data
  - user 1: name present=true, profile bio present=true
  - user 2: name present=true, profile bio present=true

=== Example 4: Join orders with user data ===
✓ Found 2 completed orders
  - order 1: product present=true, amount present=true, joined user name present=true
  - order 2: product present=true, amount present=true, joined user name present=true

=== Example 5: Complex join with multiple conditions ===
✓ Found 2 users with example.com emails
  - user 1: name present=true, email domain matched=true, joined departments=1
  - user 2: name present=true, email domain matched=true, joined departments=1

=== Cleanup ===
✓ Deleted test collections

✓ Join operations example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.88s
     Running `target/debug/examples/client_jwt_auth_flow`
✓ Client created
✓ rs_users_register saved
✓ rs_users_login saved
✓ rs_users_verify_token saved

=== Auth flow defined as pure stored functions ===
Call them like:
  POST /api/functions/rs_users_register { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/rs_users_login    { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/rs_users_verify_token { "token": "<jwt>" }

Set JWT_SECRET in ekoDB's environment_vars whitelist before invoking — the {{env.JWT_SECRET}} placeholder reads from that whitelist, NEVER from the function definition.

✓ Cleaned up demo functions
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.98s
     Running `target/debug/examples/client_kv_links`
=== ekoDB KV Document Linking Example (Rust) ===

--- Inserting documents ---
Inserted doc1: Project Alpha (id: -bfxeBy9tzR7U1pblRvyMyOxg6j1d4Ed0hP1RcJauQt4ysZ7TCVsfiMRVUCiwTY9u4-LVTksMV222SDRWnjplw)
Inserted doc2: Project Beta (id: PpWho7qenQGIrmr7Nt-zKqwzQtJIMKpXd4sbp4IUr9Gn_qiJ4m8YUnQ-QS-YZuFgQhrhTbgIYBq7BBADrlHOfA)

--- Setting KV key ---
Set key: kv_links:rs:user:alice:projects

--- Linking documents ---
Linked doc1: null
Linked doc2: null

--- Getting links ---
Links for kv_links:rs:user:alice:projects: [{"collection":"kv_links_example_rs","created_at":"2026-12-04T02:13:08.088197Z","document_id":"PpWho7qenQGIrmr7Nt-zKqwzQtJIMKpXd4sbp4IUr9Gn_qiJ4m8YUnQ-QS-YZuFgQhrhTbgIYBq7BBADrlHOfA","field_path":null,"last_accessed":"2026-12-04T02:13:08.088574Z","metadata":{}},{"collection":"kv_links_example_rs","created_at":"2026-12-04T02:13:08.087860Z","document_id":"-bfxeBy9tzR7U1pblRvyMyOxg6j1d4Ed0hP1RcJauQt4ysZ7TCVsfiMRVUCiwTY9u4-LVTksMV222SDRWnjplw","field_path":null,"last_accessed":"2026-12-04T02:13:08.088574Z","metadata":{}}]

--- Unlinking doc1 ---
Unlinked doc1: null

--- Verifying remaining links ---
Remaining links: [{"collection":"kv_links_example_rs","created_at":"2026-12-04T02:13:08.088197Z","document_id":"PpWho7qenQGIrmr7Nt-zKqwzQtJIMKpXd4sbp4IUr9Gn_qiJ4m8YUnQ-QS-YZuFgQhrhTbgIYBq7BBADrlHOfA","field_path":null,"last_accessed":"2026-12-04T02:13:08.089342Z","metadata":{}}]

--- Cleanup ---
Unlinked remaining document
Deleted KV key
Deleted documents
Deleted collection

=== All KV linking operations completed ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.87s
     Running `target/debug/examples/client_kv_operations`
✓ Client created

=== KV Set ===
✓ Set key: session:user123

=== KV Get ===
Retrieved value: Object {"type": String("Object"), "value": Object {"userId": Number(123), "username": String("john_doe")}}

=== KV Batch Set ===
✓ Batch set 3 keys
  kv_operations:rs:cache:product:1: success
  kv_operations:rs:cache:product:2: success
  kv_operations:rs:cache:product:3: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  kv_operations:rs:cache:product:1: Record({"name": String("Product 1"), "price": Float(29.99)})
  kv_operations:rs:cache:product:2: Record({"price": Float(39.989999999999995), "name": String("Product 2")})
  kv_operations:rs:cache:product:3: Record({"price": Float(49.989999999999995), "name": String("Product 3")})

=== KV Exists ===
Key exists: true

=== KV Find (Pattern Query) ===
Found 3 keys matching 'cache:product:.*'

=== KV Query (Alias for Find) ===
Total keys in store: 4

=== KV Delete ===
✓ Deleted key: session:user123
✓ Verified: Key exists after delete: false

=== KV Batch Delete ===
✓ Batch deleted 3 keys
  kv_operations:rs:cache:product:1: deleted
  kv_operations:rs:cache:product:2: deleted
  kv_operations:rs:cache:product:3: deleted

✓ All KV operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.87s
     Running `target/debug/examples/client_kv_precision`
=== KV Precision: Float vs Decimal ===

=== Test 1: Using f64 Floats (MAY LOSE PRECISION) ===
Stored products with float prices

Retrieved float prices:
  Widget A: $29.99 (expected $29.99) OK
  Widget B: $39.99 (expected $39.99) OK
  Widget C: $49.99 (expected $49.99) OK

=== Test 2: Using FieldType::decimal() (PRESERVES PRECISION) ===
Stored products with decimal prices

Retrieved decimal prices:
  Widget A: $29.99 (expected $29.99) OK
  Widget B: $39.99 (expected $39.99) OK
  Widget C: $49.99 (expected $49.99) OK

=== Test 3: Sum Calculation Comparison ===
  Float sum: $119.97 (expected $119.97)
  Decimal sum: $119.97 (expected $119.97)

=== Test 4: Extreme Precision Example ===
  Float 0.1 + 0.2 = 0.30000000000000004 (should be 0.3)
  Decimal "0.30" = 0.30 (exact!)

=== Cleanup ===
Cleaned up test keys

=== Summary ===
Use FieldType::decimal() for monetary values, percentages, and
any case where floating-point errors are unacceptable.
Decimal values are stored as exact strings internally,
preserving precision across all operations.
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.86s
     Running `target/debug/examples/client_path_routed_function`
✓ Client created
✓ rs_route_admin → GET /api/route/users/admin
✓ rs_route_user_by_id → GET /api/route/users/:id
✓ rs_route_user_posts → GET /api/route/users/:id/posts/:post_id
✓ rs_route_org_create_member → POST /api/route/orgs/:org/members

Try them with curl:
  curl http://localhost:8080/api/route/users/admin
  curl http://localhost:8080/api/route/users/42
  curl http://localhost:8080/api/route/users/42/posts/7
  curl -X POST http://localhost:8080/api/route/orgs/acme/members \
       -H 'Content-Type: application/json' -d '{"name":"alice"}'

✓ Cleaned up demo functions
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.94s
     Running `target/debug/examples/client_query_builder`
=== ekoDB Query Builder Example ===

=== Inserting Sample Data ===
✓ Inserted 5 users

=== Simple Equality Query ===
✓ Found 3 active users
  - Some(Object({"value": String("David"), "type": String("String")}))
  - Some(Object({"value": String("Alice"), "type": String("String")}))
  - Some(Object({"type": String("String"), "value": String("Bob")}))

=== Range Query (age >= 28 AND age < 35) ===
✓ Found 3 users in age range
  - Some(Object({"type": String("String"), "value": String("David")}))
  - Some(Object({"type": String("String"), "value": String("Eve")}))
  - Some(Object({"value": String("Bob"), "type": String("String")}))

=== IN Operator ===
✓ Found 4 users with status active or pending
  - Some(Object({"value": String("David"), "type": String("String")}))
  - Some(Object({"value": String("Alice"), "type": String("String")}))
  - Some(Object({"type": String("String"), "value": String("Eve")}))
  - Some(Object({"type": String("String"), "value": String("Bob")}))

=== NOT IN Operator ===
✓ Found 4 users not inactive

=== String Pattern Matching ===
✓ Found 5 users with @example.com email

=== Prefix Query (StartsWith) ===
✓ Found 1 users with names starting with A
  - Some(Object({"type": String("String"), "value": String("Alice")}))

=== Complex Query (active AND age >= 28 AND score > 1500) ===
✓ Found 2 users matching all conditions
  - Some(Object({"type": String("String"), "value": String("David")}))
  - Some(Object({"value": String("Bob"), "type": String("String")}))

=== OR Query ===
✓ Found 2 users with age < 28 OR age > 32
  - Some(Object({"type": String("String"), "value": String("Alice")}))
  - Some(Object({"value": String("Charlie"), "type": String("String")}))

=== Sorted Query (by score descending) ===
✓ Top 3 users by score:
  1. Some(Object({"value": String("Bob"), "type": String("String")}))
  2. Some(Object({"type": String("String"), "value": String("David")}))
  3. Some(Object({"type": String("String"), "value": String("Alice")}))

=== Pagination (page 2, size 2) ===
✓ Page 2 results:
  - Some(Object({"type": String("String"), "value": String("Charlie")}))
  - Some(Object({"value": String("David"), "type": String("String")}))

=== NOT Operator ===
✓ Found 4 users NOT inactive

=== Complex Chained Query ===
✓ Found 3 users with all conditions

=== Cleanup ===
✓ Deleted collection

✓ All query builder operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.80s
     Running `target/debug/examples/client_raw_completion_stream`
=== ekoDB Raw Completion Stream (SSE) Example ===

--- Basic SSE Raw Completion ---
Response: It depends on the context: **red, yellow, and blue** are the traditional paint primaries; **red, green, and blue** are the primaries of light.

--- Structured Output via SSE ---
JSON response: [
  {"name": "Earth", "diameter_km": 12742},
  {"name": "Mars", "diameter_km": 6779},
  {"name": "Jupiter", "diameter_km": 139820}
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello! I hope you’re having a great day.

=== Done ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.98s
     Running `target/debug/examples/client_schedules`
=== ekoDB Schedule Management Example (Rust) ===

--- Creating schedule ---
Created schedule: "nightly-cleanup" (id: 7853c930-dbed-4031-9923-5dc32ec5e99c)

--- Listing schedules ---
Schedules: {"count":1,"schedules":[{"created_at":"2026-12-04T02:13:18.983246Z","created_by":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"},"cron_expression":"0 0 3 * * *","description":"Remove expired sessions and temp files","enabled":true,"function_label":"schedule_noop_rust_19572","id":"7853c930-dbed-4031-9923-5dc32ec5e99c","last_execution":null,"name":"nightly-cleanup","next_execution":"2026-12-04T03:00:00Z","parameters":{},"stats":{"avg_execution_time_ms":0.0,"failed_executions":0,"last_error":null,"successful_executions":0,"total_executions":0},"timezone":"UTC","updated_at":"2026-12-04T02:13:18.983246Z"}]}

--- Schedule stats ---
Active schedules: 0

--- Getting schedule ---
Fetched schedule: "nightly-cleanup"

--- Updating schedule ---
Updated cron: "0 0 4 * * *"
Updated description: "Remove expired sessions, temp files, and orphaned uploads"

--- Triggering schedule ---
Trigger response: {"schedule_id":"7853c930-dbed-4031-9923-5dc32ec5e99c","status":"triggered"}

--- Pausing schedule ---
Schedule paused: {"created_at":"2026-12-04T02:13:18.983246Z","created_by":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"},"cron_expression":"0 0 4 * * *","description":"Remove expired sessions, temp files, and orphaned uploads","enabled":false,"function_label":"schedule_noop_rust_19572","id":"7853c930-dbed-4031-9923-5dc32ec5e99c","last_execution":"2026-12-04T02:13:18.986109Z","name":"nightly-cleanup","next_execution":null,"parameters":{"type":"Object","value":{}},"stats":{"avg_execution_time_ms":0.0,"failed_executions":0,"last_error":null,"successful_executions":1,"total_executions":1},"timezone":"UTC","updated_at":"2026-12-04T02:13:18.986610Z"}

--- Resuming schedule ---
Schedule resumed: {"created_at":"2026-12-04T02:13:18.983246Z","created_by":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"},"cron_expression":"0 0 4 * * *","description":"Remove expired sessions, temp files, and orphaned uploads","enabled":true,"function_label":"schedule_noop_rust_19572","id":"7853c930-dbed-4031-9923-5dc32ec5e99c","last_execution":"2026-12-04T02:13:18.986109Z","name":"nightly-cleanup","next_execution":"2026-12-04T04:00:00Z","parameters":{"type":"Object","value":{}},"stats":{"avg_execution_time_ms":0.0,"failed_executions":0,"last_error":null,"successful_executions":1,"total_executions":1},"timezone":"UTC","updated_at":"2026-12-04T02:13:18.987247Z"}

--- Deleting schedule ---
Schedule deleted successfully

=== All schedule operations completed ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.02s
     Running `target/debug/examples/client_schema`
=== ekoDB Schema Management Example ===

=== Creating Collection with Schema ===
✓ Created collection 'schema_client_rust' with schema

=== Inserting Valid Documents ===
✓ Inserted user 1: Some(String("kQbwqP3nGS9-F7zt6eynTTKYy6ptPfIP4UW0zZUNEfBokBd2smZwF-OGn7voZkYfE21QvRhZR6exuDYqMGLYKA"))
✓ Inserted user 2: Some(String("x6SMXCKjx2PeuG5mzXdq_IQGxDFZBmHfovTFB6Ve1BOUClgLHzI6VSlqGtxKs0hd_HxESBXX8687JziaKMSO6Q"))

=== Getting Schema ===
✓ Schema for schema_client_rust:
  - email: String
    (required)
  - title: String
    (required)
  - age: Integer
  - status: String

=== Listing Collections ===
✓ Total collections: 29
  Sample: ["test_accounts", "chat_agent_configs__ek0_testing", "schema_users_client_ts", "chat_tasks__ek0_testing", "schema_client_rust"]

=== Updating Constraints on an Existing Field ===
✓ status: required = true, enums = [String("active"), String("pending")]
✓ status after clearing: enums = []

=== Cleanup ===
✓ Deleted collection

✓ All schema management operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.99s
     Running `target/debug/examples/client_search`
=== ekoDB Search Example ===

=== Inserting Sample Documents ===
✓ Inserted 5 sample documents

=== Basic Text Search ===
✓ Found 3 results for 'programming'
  1. Score: 26.4000 - Some(Object {"type": String("String"), "value": String("Rust Programming")})
  2. Score: 13.2000 - Some(Object {"type": String("String"), "value": String("JavaScript Web Development")})
  3. Score: 13.2000 - Some(Object {"type": String("String"), "value": String("Python for Data Science")})

=== Fuzzy Search ===
✓ Found 3 results for 'progamming' (typo)
  1. Score: 2.2000 - Some(Object {"type": String("String"), "value": String("Rust Programming")})
  2. Score: 1.1000 - Some(Object {"type": String("String"), "value": String("JavaScript Web Development")})
  3. Score: 1.1000 - Some(Object {"type": String("String"), "value": String("Python for Data Science")})

=== Field-Specific Search ===
✓ Found 4 results in title/description
  1. Score: 2.0000
     Title: Some(Object {"type": String("String"), "value": String("Machine Learning Basics")})
     Matched: ["title", "description"]
  2. Score: 1.0000
     Title: Some(Object {"type": String("String"), "value": String("Python for Data Science")})
     Matched: ["description"]
  3. Score: 0.5000
     Title: Some(Object {"type": String("String"), "value": String("Rust Programming")})
     Matched: ["description"]
  4. Score: 0.5000
     Title: Some(Object {"type": String("String"), "value": String("Database Design")})
     Matched: ["description"]

=== Weighted Search ===
✓ Found 2 results with field weights
  1. Score: 23.1000 - Some(Object {"type": String("String"), "value": String("Python for Data Science")})
  2. Score: 3.3000 - Some(Object {"type": String("String"), "value": String("Machine Learning Basics")})

=== Advanced Search Options ===
✓ Found 1 results with stemming
  1. Score: 26.4000 - Some(Object {"type": String("String"), "value": String("Database Design")})

=== Search with Limit ===
✓ Limited to 2 results (requested 2)
  1. Score: 26.4000 - Some(Object {"type": String("String"), "value": String("Rust Programming")})
  2. Score: 13.2000 - Some(Object {"type": String("String"), "value": String("JavaScript Web Development")})

=== Search with a metadata pre-filter (category = programming) ===
✓ Found 2 results in category 'programming' (database/ai excluded)
  1. Some(Object {"type": String("String"), "value": String("Rust Programming")}) (category: Some(Object {"type": String("String"), "value": String("programming")}))
  2. Some(Object {"type": String("String"), "value": String("Python for Data Science")}) (category: Some(Object {"type": String("String"), "value": String("programming")}))

Execution time: 0ms
Paired vector search: document=Some("Rust Programming Answer"), query=Some("Rust Programming Question")
=== Cleanup ===
✓ Deleted collection

✓ All search operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.97s
     Running `target/debug/examples/client_simple_crud`
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: Record({"id": String("71H9XK_43vliIIaezKJzyBcA1BAHqdVCpCmDNOHFzBBlTr_xnit9aEw7sA68ZoKm7VV62YOyc81-zyDIf0SoNw")})

=== Find by ID ===
Found: Record({"tags": Object({"type": String("Array"), "value": Array([String("tag1"), String("tag2"), String("tag3")])}), "metadata": Object({"value": Object({"key": String("value"), "nested": Object({"deep": Boolean(true)})}), "type": String("Object")}), "data": Object({"type": String("String"), "value": String("aGVsbG8gd29ybGQ=")}), "value": Object({"type": String("Integer"), "value": Integer(42)}), "id": String("71H9XK_43vliIIaezKJzyBcA1BAHqdVCpCmDNOHFzBBlTr_xnit9aEw7sA68ZoKm7VV62YOyc81-zyDIf0SoNw"), "price": Object({"type": String("Float"), "value": Float(99.99)}), "embedding": Vector([Float(0.1), Float(0.2), Float(0.3), Float(0.4), Float(0.5)]), "categories": Object({"value": Array([String("electronics"), String("computers")]), "type": String("Array")}), "name": Object({"value": String("Test Record"), "type": String("String")}), "created_at": Object({"type": String("String"), "value": String("2026-12-04T02:13:23.383027+00:00")}), "active": Object({"value": Boolean(true), "type": String("Boolean")}), "user_id": Object({"type": String("String"), "value": String("550e8400-e29b-41d4-a716-446655440000")})})

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Some("Test Record")
  value (Integer): Some(42)
  active (Boolean): Some(true)
  price (Decimal): Some(99.99)
  created_at (DateTime): Some("2026-12-04T02:13:23.383027+00:00")
  user_id (UUID): Some("550e8400-e29b-41d4-a716-446655440000")
  tags (Array): 3 items
  metadata (Object): 2 keys
  embedding (Vector): 5 dims
  categories (Set): 2 items
  data (Bytes): 11 bytes

=== Find with Query ===
Found documents: [Record({"tags": Object({"value": Array([String("tag1"), String("tag2"), String("tag3")]), "type": String("Array")}), "id": String("71H9XK_43vliIIaezKJzyBcA1BAHqdVCpCmDNOHFzBBlTr_xnit9aEw7sA68ZoKm7VV62YOyc81-zyDIf0SoNw"), "categories": Object({"type": String("Array"), "value": Array([String("electronics"), String("computers")])}), "value": Object({"type": String("Integer"), "value": Integer(42)}), "name": Object({"type": String("String"), "value": String("Test Record")}), "metadata": Object({"value": Object({"key": String("value"), "nested": Object({"deep": Boolean(true)})}), "type": String("Object")}), "user_id": Object({"type": String("String"), "value": String("550e8400-e29b-41d4-a716-446655440000")}), "data": Object({"value": String("aGVsbG8gd29ybGQ="), "type": String("String")}), "active": Object({"value": Boolean(true), "type": String("Boolean")}), "created_at": Object({"value": String("2026-12-04T02:13:23.383027+00:00"), "type": String("String")}), "embedding": Vector([Float(0.1), Float(0.2), Float(0.3), Float(0.4), Float(0.5)]), "price": Object({"type": String("Float"), "value": Float(99.99)})})]

=== Update Document ===
Updated: Record({"created_at": Object({"type": String("String"), "value": String("2026-12-04T02:13:23.383027+00:00")}), "metadata": Object({"type": String("Object"), "value": Object({"key": String("value"), "nested": Object({"deep": Boolean(true)})})}), "user_id": Object({"type": String("String"), "value": String("550e8400-e29b-41d4-a716-446655440000")}), "data": Object({"value": String("aGVsbG8gd29ybGQ="), "type": String("String")}), "value": Object({"value": Integer(100), "type": String("Integer")}), "tags": Object({"value": Array([String("tag1"), String("tag2"), String("tag3")]), "type": String("Array")}), "embedding": Vector([Float(0.1), Float(0.2), Float(0.3), Float(0.4), Float(0.5)]), "id": String("71H9XK_43vliIIaezKJzyBcA1BAHqdVCpCmDNOHFzBBlTr_xnit9aEw7sA68ZoKm7VV62YOyc81-zyDIf0SoNw"), "name": Object({"type": String("String"), "value": String("Updated Record")}), "price": Object({"value": Float(99.99), "type": String("Float")}), "categories": Object({"value": Array([String("electronics"), String("computers")]), "type": String("Array")}), "active": Object({"type": String("Boolean"), "value": Boolean(true)})})

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.27s
     Running `target/debug/examples/client_simple_websocket`
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: TH1fT5t4_Ew2j5y_p0f9XgCh4mfeoo4heF9etZFeMc_yQDHblOGrZVFVlMJPfdDXtl9o3OQLoxiQ4-hNwjj27g

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
✓ Retrieved 1 record(s) via WebSocket

Record 1:
  active: true
  id: "TH1fT5t4_Ew2j5y_p0f9XgCh4mfeoo4heF9etZFeMc_yQDHblOGrZVFVlMJPfdDXtl9o3OQLoxiQ4-hNwjj27g"
  name: "WebSocket Test Record"
  value: 42

=== Cleanup ===
✓ Deleted collection

✓ WebSocket example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.43s
     Running `target/debug/examples/client_swr_native`
=== ekoDB Native SWR Function ===

This example shows the new simplified SWR function that replaces
the manual FindById → If → HttpRequest → Insert pattern.

Example 1: Basic GitHub User Cache with Native SWR
─────────────────────────────────────────────────────

✓ Created native SWR script: github_user_native_rs (7-OG6WLHmEneUzNhZrQmvkxNQcMIBGvC5XDgeXz4bXcmPxqSSWIRGm80zoSMjaaJh5Nb7zXEPSt-3JFRsrYjcw)

First call (cache miss - will fetch from GitHub API):
  Response time: 144ms
  Records returned: 1
  ✓ Data fetched from API and cached with 15m TTL

Second call (cache hit - instant from KV store):
  Response time: 2ms
  Speedup: 72.0x faster
  ✓ Lightning fast cache hit


Example 2: SWR with Audit Trail Collection
─────────────────────────────────────────────────────

✓ Created SWR script with audit trail: product_swr_audit_rs (u36ib3f5P6RkGKTyE6ZqFtrznyFJXeEnznuznIGCYe4WmXcWJidi-lpUdYPAkyM2kj0JEAw3iYKAbEauNdO74Q)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_rs' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
─────────────────────────────────────────────────────

Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_rs (3yuD6sCprXC8yx52WIBaZxk9oBLdhKwLMGLwt3Mbt0RFJdnipvtcPwzwKBGelr2-LCP4g4yoCRH7BcOY1bDEqA)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_rs' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
─────────────────────────────────────────────────────

✓ Created dynamic TTL script: flexible_cache_rs (SB4LfxmtuaLOakpG432oEkgycL2Ra8tGeaznDqehTEN8fhMlTK4yzDe_asCix2wVBjks86gTG-urY-nv7rgtjw)
  ✓ Cached with TTL: 5m (5 minutes)
  ✓ Cached with TTL: 1h (1 hour)
  ✓ Cached with TTL: 30s (30 seconds)

=== Key Benefits of Native SWR Function ===
✅ Simpler: One function instead of 4 (FindById → If → HttpRequest → Insert)
✅ Duration strings: Use '15m', '1h', '2h' instead of calculating seconds
✅ Built-in audit: Optional collection parameter for automatic logging
✅ Auto-enrichment: output_field populates params for downstream functions
✅ Transactional: Works correctly in both transactional and non-transactional contexts
✅ KV-optimized: Uses native KV store with proper TTL handling

=== Performance Comparison ===
Old pattern (manual):  ~4 function calls, complex script logic
New pattern (native):  ~1 function call, handled by server
Result: Simpler code, faster execution, easier maintenance

🧹 Cleaning up test data...
✓ Cleanup complete

=== Summary ===
The native SWR function provides a production-ready cache-aside pattern
with minimal code and maximum flexibility. Use it for:
  • API gateway caching
  • External API aggregation
  • Microservice response caching
  • Edge computing patterns
  • Real-time data enrichment pipelines

   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.46s
     Running `target/debug/examples/client_swr_pattern`
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_api_user_rs (2nNbdamjQ_UcksIG5jeffbtoNNtih1c4HrCCx_Uf8zwK1rRc0SWEWt5gixgnafjQd4NEBTX7agzu6_e0b3SyEg)

Step 2: First call - Cache miss, fetches from API
Result: FunctionStats { input_count: 0, output_count: 1, execution_time_ms: 0, stages_executed: 2, stage_stats: [] }
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 3ms (served from cache)
✓ Lightning fast cache hit

🧹 Cleaning up...
✓ Cleanup complete

=== SWR Pattern Summary ===
✅ Cache miss → Fetch from API → Store in ekoDB
✅ Cache hit → Instant response from ekoDB
✅ TTL handles automatic cache invalidation
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.80s
     Running `target/debug/examples/client_token_source`
=== ekoDB Token Source Example ===

✓ Listed 28 collections with a token from the source
✓ Asked the source for a new token after clearing the cache

✓ Token source example complete
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.04s
     Running `target/debug/examples/client_transactions`
✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: Worv-yr6xdptca49Ia6b9wC_-pi0eb8d5TIMVaZd3S0yQbNEadWef9UAuX7KwXtlPdxPePH3YwH7qLTox3fF9A
Created Bob: $500 - ID: _Gk0j_9EbLSfBXQehF2VqgRwxfpzS460RI61CtTD6At0Jpv01dCPAaTS19SwoaspWJRgTNknJjMxacKC0uSB2A

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): 35b3e419-656d-4eee-91d3-80f5f4e0513d

=== Example 2: Operations within Transaction ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: "Active"
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

✓ Verified committed balances: Alice=$800, Bob=$700

=== Example 5: Rollback Demo ===
New transaction: df7b7ae6-1e0a-4736-b602-6bdb5da209d5
Updated Bob: $700 → $600 (in transaction)
Status before rollback: "Active"
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.37s
     Running `target/debug/examples/client_user_functions`
✓ Client created

=== Create User Function ===
Created user function with ID: 6jtOA8Bk7OLOyGxJNL0xh-mkN9qeCFv1Y_4BwOH20QrpVw_c8_pXMHdnaQhH-hq2FdiioPlZi_XjkHfYcoFoSg

=== Get User Function ===
Retrieved: get_active_users_rs - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 13 user functions:
  - fetch_product_enriched: Fetch Product with Enrichment
  - conc_demo_rl_fail_ts_86599_1795969362882: Rate-limit (fail mode)
  - get_active_users_rs: Get Active Users
  - fetch_github_user: Fetch GitHub User with Cache
  - fetch_product_reviews_ts_89580_1795969374673: Fetch Product with Reviews (Multi-API)
  - fetch_product_reviews_ts_62433_1795969270788: Fetch Product with Reviews (Multi-API)
  - fetch_product_reviews_ts_35513_1795969942249: Fetch Product with Reviews (Multi-API)
  - conc_demo_rl_skip_ts_86599_1795969362882: Rate-limit (skip mode)
  - conc_demo_rl_skip_ts_56246_1795969248887: Rate-limit (skip mode)
  - get_active_users_client_ts: Get Active Users (Updated)
  - conc_demo_rl_fail_ts_56246_1795969248887: Rate-limit (fail mode)
  - get_active_users_client_js: Get Active Users (Updated)
  - client_functions_get_active_users_kt: Get Active Users (Updated)

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
     Running `target/debug/examples/client_websocket_chat_stream`
=== WebSocket Chat Streaming Example (Rust) ===

✓ Authentication successful
✓ Created chat session: qlpQjlD5aPPfEZaAZ-JQxCDgc0hoGdWuBHhDXA-TlL8nAioK_qm3Lk2dQ97l2rfs_YZxSnL4TRcEJeHKSdzpEw

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Sending message: 'What is the capital of France?' ===
✓ Message accepted, streaming...

{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: "gleqYxhlbi2Qi1oLK7X-4DjlzUVA8pxryqvOHZpj0Z2iLlHGOG7li0IrniaKHcU0N4C1wRpa2q2vDUVs2gUn8A"
Execution time: 558ms
Token usage: {"cached_input_tokens":0,"completion_tokens":13,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":36}
Context window: 128000 tokens

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....

✓ WebSocket chat streaming example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.28s
     Running `target/debug/examples/client_websocket_subscribe`
✓ Authentication successful

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_rs' ===
✓ Subscribed (subscription_id: sub_7b8f92b3c2b84470ad4a2fef3cdd1017)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: q7ypYHL9o3RDeT0-EuuAq0NvUC0uG6NDISwRdoespeRTtx6eKO6czyMmb0lXHQJVrp3psgUw_tq-Lo8nSIqkrQ

  📡 Notification received:
     Event:      "insert"
     Collection: "ws_subscribe_example_rs"
     Record IDs: ["q7ypYHL9o3RDeT0-EuuAq0NvUC0uG6NDISwRdoespeRTtx6eKO6czyMmb0lXHQJVrp3psgUw_tq-Lo8nSIqkrQ"]
     Timestamp:  "2026-12-04T02:13:37.436651+00:00"

Inserting record 2...
✓ Inserted: IIAHCvE_iIOiwF5ERtlmnH-Q2x9oM0O1SQNpGzCOYUjvlipavMs8B3cWRb5G2FdoiTWiq358vMbERnUc8d2Gaw

  📡 Notification received:
     Event:      "insert"
     Record IDs: ["IIAHCvE_iIOiwF5ERtlmnH-Q2x9oM0O1SQNpGzCOYUjvlipavMs8B3cWRb5G2FdoiTWiq358vMbERnUc8d2Gaw"]

=== Unsubscribing ===
✓ Unsubscribed

=== Cleanup ===
✓ Deleted collection 'ws_subscribe_example_rs'

✓ WebSocket subscription example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.22s
     Running `target/debug/examples/client_websocket_ttl`
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: Some(String("MyYVWahTWMAxYZUrsqszt7ArnsfnczBk4ZC18LBMJCTqAB4kyV6AKUuokBgOnOjA5qZwknFUjZ3zJBtmZ-gVuw"))

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 4 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket TTL example completed successfully

💡 Note: Documents with TTL will automatically expire after the specified duration
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.96s
     Running `target/debug/examples/bypass_ripple_example`
=== Bypass Ripple Example ===

1. Basic insert (ripple enabled):
   Inserted with ripple: Record({"id": String("S0-0tTibY4r2NkPq0L73wofUtFOg5hRoAc4Q6tuoIGNIy776-b72fNENthUpE-fuEo3N5fmN98pFZ1-xYZXTcA")})

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: Record({"id": String("Y3UK0Qe6PT7dbMZUbig2pKTjCcHZD7e8RcvaoF6ANV5szBiV6ec-j2AK6KyskPTzPRq17iU7OKYP7KutHIqEpA")})

3. Update with bypass_ripple:
   Updated with bypass_ripple: Record({"id": String("S0-0tTibY4r2NkPq0L73wofUtFOg5hRoAc4Q6tuoIGNIy776-b72fNENthUpE-fuEo3N5fmN98pFZ1-xYZXTcA"), "name": Object({"type": String("String"), "value": String("Product 1")}), "price": Object({"type": String("Integer"), "value": Integer(150)})})

4. Delete with bypass_ripple:
   Deleted with bypass_ripple

5. Batch insert with bypass_ripple:
   Batch inserted with bypass_ripple: 2 records

6. Upsert with bypass_ripple:
   Upserted with bypass_ripple: Record({"id": String("custom-id")})

✅ All bypass_ripple operations completed successfully!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.93s
     Running `target/debug/examples/projection_example`
Client created

Setting up test data...
Inserted 4 test users

Example 1: Select specific fields (id, name, email only)
  Found 3 active users
  Fields returned: ["email", "id", "name"]

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: ["email", "name", "avatar_url", "created_at", "age", "id", "bio", "status", "user_role"]

Example 3: Complex query with projection (active users, ages 18-65)
  Found 3 active users (ages 18-65)

Example 4: Query inactive users with profile fields
  Found 1 inactive users

Example 5: Compare full vs projected data
  Full query:
    - 12 fields per record
    - Fields: ["password", "age", "email", "bio", "user_role", "name", "created_at", "api_key", "status", "avatar_url", "id", "secret_token"]
  Projected query:
    - 3 fields per record
    - Fields: ["email", "id", "name"]
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
