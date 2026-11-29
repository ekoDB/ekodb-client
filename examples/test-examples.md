make test-examples
🧪 Running Rust examples (direct HTTP/WebSocket)...
   Compiling ekodb_client v0.35.0 (ekoDB/ekodb-client/ekodb_client)
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.48s
     Running `target/debug/examples/simple_crud`
✓ Authentication successful

=== Insert Document ===
Inserted: Object {"id": String("2t3UtVv6VBauYpr1DO5ex6MnQ4U1bzWlKGoEUkbdfka15RmDtp06g7ycC_2PFos6Qa3TsolOiLjsfV_dlJK8Fw")}

=== Find by ID ===
Found: Object {"active": Object {"type": String("Boolean"), "value": Bool(true)}, "id": String("2t3UtVv6VBauYpr1DO5ex6MnQ4U1bzWlKGoEUkbdfka15RmDtp06g7ycC_2PFos6Qa3TsolOiLjsfV_dlJK8Fw"), "name": Object {"type": String("String"), "value": String("Test Record")}, "value": Object {"type": String("Integer"), "value": Number(42)}}

=== Find with Query ===
Found documents: Array [Object {"active": Object {"type": String("Boolean"), "value": Bool(true)}, "id": String("2t3UtVv6VBauYpr1DO5ex6MnQ4U1bzWlKGoEUkbdfka15RmDtp06g7ycC_2PFos6Qa3TsolOiLjsfV_dlJK8Fw"), "name": Object {"type": String("String"), "value": String("Test Record")}, "value": Object {"type": String("Integer"), "value": Number(42)}}]

=== Update Document ===
Updated: Object {"active": Object {"type": String("Boolean"), "value": Bool(true)}, "id": String("2t3UtVv6VBauYpr1DO5ex6MnQ4U1bzWlKGoEUkbdfka15RmDtp06g7ycC_2PFos6Qa3TsolOiLjsfV_dlJK8Fw"), "name": Object {"type": String("String"), "value": String("Updated Record")}, "value": Object {"type": String("Integer"), "value": Number(100)}}

=== Delete Document ===
Deleted document

✓ All CRUD operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.03s
     Running `target/debug/examples/simple_websocket`
✓ Authentication successful

=== Inserting Test Data ===
✓ Inserted test record: -EMk6w3OQK_8pxH6ZYRfahmCxlVRxAhzy5aS54VFDRbm0ukexPM1q-Z1043ExoVkgzeeWxoQG-rPQ7m6Uh8yMA

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
Response: {
  "messageId": "1795968949493032000",
  "payload": {
    "data": [
      {
        "active": {
          "type": "Boolean",
          "value": true
        },
        "id": "-EMk6w3OQK_8pxH6ZYRfahmCxlVRxAhzy5aS54VFDRbm0ukexPM1q-Z1043ExoVkgzeeWxoQG-rPQ7m6Uh8yMA",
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.64s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.63s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.60s
     Running `target/debug/examples/collection_management`
✓ Authentication successful

=== Create Collection (via insert) ===
Collection created with first record: "llxqP7OV1cYsTrR2ESOQtxBbCxcy-sw-RL9S5a-Y6AoGht_tO45muRgwivrot0Qn9q6Zlo6nCx1zV_KoHLegsQ"

=== List Collections ===
Total collections: 2
Sample collections: ["demo_collection", "audit__ek0_testing"]

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.63s
     Running `target/debug/examples/document_ttl`
=== ekoDB Document TTL Example (Rust) ===
✓ Authentication successful

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: YaysfgIa8xLPX0ynpiGcMrjUBklcXlsfB42ODs8SJYQ5zDpxjSDOWGXV6Z_kiGfS1m7xjYG8ttgZF5cjzUcq0A

=== Insert Document with TTL (5 minutes - integer) ===
✓ Inserted document: 0lOktX28TudMLuJ_qZJGXIK-58AB4V7j86HUFNhjkJi9C1Vyx-v3WNZ6F_u_ICx3L9_nN3i2FGczk6ISrEhssw

=== Insert Document with TTL (30 minutes - duration string) ===
✓ Inserted document with duration string TTL: Hux66j4YPPHGxQ4e1h__1Z2H8gklpNzob8-XkGzSH-S3Bl2oakgAWLlAPy41Z7uRm4NCmygJMoThn15Bjp_BEQ

=== Query Documents ===
✓ Found 3 documents with TTL

=== Update Document ===
✓ Updated document

=== Delete Document ===
✓ Deleted document

✓ All document TTL operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.19s
     Running `target/debug/examples/websocket_ttl`
✓ Authentication successful

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: String("m2CS7m9rIceCcKBVEkqzmb-r9PSKEHevTkVL8V2xDAWIi44ssCsIIgz8dfBLJwV--7wml098jS95HG2FQy0qUw")

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved 1 record via WebSocket

Record 1:
  id: "m2CS7m9rIceCcKBVEkqzmb-r9PSKEHevTkVL8V2xDAWIi44ssCsIIgz8dfBLJwV--7wml098jS95HG2FQy0qUw"
  name: {"type":"String","value":"WebSocket TTL Test"}
  ttl: "2026-11-29T17:15:55.411553Z"
  value: {"type":"Integer","value":42}

✓ WebSocket TTL example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.80s
     Running `target/debug/examples/http_functions`
🚀 ekoDB Functions Example (Rust/HTTP)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function with Filter

✅ Function saved: 1YQK6wg42bGrknM6syIGJDNkel7xT5mOEmTnXVqKpxxTEmwmHe5dCEHrTt8SzLKgjrq1yoniGtMexDmCqYvnOw
📊 Found 5 active users

📝 Example 2: Parameterized Pagination with Limit/Skip

✅ Function saved: TU52oJ87QCzDqF6cpaIu4f0iXU0SrDStiBrX3g72V5lu4nVafIEd0JOuqJoqsylVhG38WmjEYlK5nudXx9pwzA
📊 Page 1: Found 3 users (limit=3, skip=0)
📊 Page 2: Found 2 users (limit=3, skip=3)

📝 Example 3: Complex Filter with Multiple Conditions

✅ Function saved: -rgK7KQjKSuIyySmu7586lqCfGsNLAyPhir23XIOaeeBg_q_wX7VD7DUfz6Npk9ImTo-RF3sRjng9CRKaIvvFw
📊 Found 3 users (status=active, score>50, sorted by score)

📝 Example 4: Multi-Stage Pipeline (Query → Group → Calculate)

✅ Function saved: niBepE53Fi41MSUs1XztCTT2oGuRMp4Qdy1LFuGPshlCl4Y2DL-GtihZTi68Pp7RmEzIhX0ZXh1Q6WyjFY1FOw
📊 Pipeline Results: Filtered (age>20) → Grouped by status → 2 groups
   {"avg_score":{"type":"Float","value":50.0},"count":{"type":"Integer","value":5},"max_score":{"type":"Integer","value":90},"status":{"type":"String","value":"inactive"}}
   {"avg_score":{"type":"Float","value":60.0},"count":{"type":"Integer","value":5},"max_score":{"type":"Integer","value":100},"status":{"type":"String","value":"active"}}

📝 Example 4: Function Management

📋 Total scripts: 4
🔍 Retrieved script: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE operations require the encrypted ID
ℹ️  Only CALL can use either ID or label

✅ All examples completed!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.73s
     Running `target/debug/examples/transactions`
✓ Authentication successful

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: ivKQz-EcLEVJP0jRrv03vwfjApZNv03RNYlWa1tdp_B7oIfqKSN_HSmLe5DpF5PWh6ZJwmzrKr3ZDS1CwFZEoA
Created Bob: $500 - ID: vfDiUv9_Qh75mdvSfsXnSUvq2eTOAsPgiPtGLKQp1Ulutnp6k8S3-7301IwyPJnu_KYB8Xim_hEcGaCTYJwAQg

=== Example 1: Begin Transaction ===
Transaction ID: c2f72426-d36c-4da6-8a46-f7aa6f9d5eb3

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
New transaction: 30793f79-419e-48c0-a5d2-6617e1fba1ca
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: {"type":"Integer","value":700}

=== Cleanup ===
✓ Deleted test accounts

✓ All transaction examples completed
✅ Rust direct examples complete!
🛠️  Building client library...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.17s
✅ Client build complete!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.92s
     Running `target/debug/examples/client_admin`
Admin permissions read successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.00s
     Running `target/debug/examples/client_advanced_crud`
=== ekoDB Advanced CRUD Example (Rust) ===

--- Inserting base document ---
Inserted: Widget Counter (id: aaon9EjwF8XORpohzM1A-j9xvcbrR5XyjNFkxhihqaDkwcmad3L00bD8XnWWznJTGkfhQene0Qiu5ZSBUlkMDQ)

--- update_with_action: increment views by 10 ---
views after increment: Some(Object({"value": Integer(110), "type": String("Integer")}))

--- update_with_action: decrement views by 3 ---
views after decrement: Some(Object({"type": String("Integer"), "value": Integer(107)}))

--- update_with_action: multiply score by 2 ---
score after multiply: Some(Object({"type": String("Float"), "value": Float(9.0)}))

--- update_with_action: push 'ekodb' to tags ---
tags after push: Some(Object({"value": Array([String("rust"), String("database"), String("ekodb")]), "type": String("Array")}))

--- update_with_action: append '-suffix' to label ---
label after append: Some(Object({"type": String("String"), "value": String("prefix-suffix")}))

--- update_with_action: pop last element from tags ---
tags after pop: Some(Object({"value": Array([String("rust"), String("database")]), "type": String("Array")}))

--- update_with_action: remove 'rust' from tags ---
tags after remove: Some(Object({"value": Array([String("database")]), "type": String("Array")}))

--- update_with_action_sequence: increment views + push tag + append label ---
views after sequence: Some(Object({"type": String("Integer"), "value": Integer(157)}))
tags after sequence: Some(Object({"type": String("Array"), "value": Array([String("database"), String("batch")])}))
label after sequence: Some(Object({"type": String("String"), "value": String("prefix-suffix-v2")}))

--- Cleanup ---
Deleted collection

=== All advanced CRUD operations completed ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.04s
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
✓ Created session: _tqD3TBpWMpBr07B7A5PcxH7o2mrp1-jRl_75ti0coC_72IJ1Od5LvmJP5DJrVqxrp-3jlhi5yq63vssZF1RBg

=== Sending Initial Message ===
✓ Message sent
  Response: The available product is **ekoDB**, a high-performance database product, priced at **$99**.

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
✓ Created second session: eO4TfemRTezmq7tVX-NGmeGFpWtsjOMZN2sIl2icua40eUVQSoih7PqGHT2U8itmDEeMnJmvpUvbV6cOwMW8LA
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: eO4TfemRTezmq7tVX-NGmeGFpWtsjOMZN2sIl2icua40eUVQSoih7PqGHT2U8itmDEeMnJmvpUvbV6cOwMW8LA
✓ Deleted chat session: _tqD3TBpWMpBr07B7A5PcxH7o2mrp1-jRl_75ti0coC_72IJ1Od5LvmJP5DJrVqxrp-3jlhi5yq63vssZF1RBg
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.45s
     Running `target/debug/examples/client_chat_basic`
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: 7pr04QCDI8U_i-UClN0qsEmcPP4wf1OmRLG856CQCYaOgtZk1TI7gdR_OV0Vv0owrzjlpiDCjs9Wl1qdxKbYvg

=== Sending Chat Message ===
Message ID: 8lH0gl6cxTKDENKajXaSudRt5LvNDvocKBkd0xnZT2Vca_-84Zi9zUfiz_XXwqQhxb6pkiBzoUJuVmEMrOYByA

=== AI Response ===
Response 1: ekoDB is a high-performance database with intelligent caching, real-time capabilities, and AI integration.

Its features include:
- **AI chat integration:** Query your database in natural language and get AI-powered responses with relevant context.
- **Search:** Full-text, vector, and hybrid search, with automatic context retrieval.

=== Context Used (3 snippets) ===

Snippet 1:
  Collection: client_chat_basic_rust
  Score: 0.6333
  Matched Fields: ["title", "category", "content"]
  Record: Object {"category": String("features"), "content": String("The chat feature allows you to query your database using natural language and get AI-powered responses with relevant context."), "id": String("Vzqz7Dysw3Y0UPSpeEP0DEIzQ0Mv2dkUDCfpQDbCIguUwhdj2BQ9SM3LDVX0LVKu6lTu6DTbPVazO2hVUOSCow"), "title": String("AI Chat Integration")}

Snippet 2:
  Collection: client_chat_basic_rust
  Score: 0.5222
  Matched Fields: ["category", "content", "title"]
  Record: Object {"category": String("features"), "content": String("ekoDB supports full-text search, vector search, and hybrid search with automatic context retrieval."), "id": String("JUjAvEYfC9QEIyAdzIdQROq_GKMP_hkoC_5Qek3SdD2dYuKgvtlKRjqCHYgkfo5pn0mJp9NawMT5rKWMqzqihg"), "title": String("Search Features")}

Snippet 3:
  Collection: client_chat_basic_rust
  Score: 0.5222
  Matched Fields: ["content", "title"]
  Record: Object {"category": String("documentation"), "content": String("ekoDB is a high-performance database with intelligent caching, real-time capabilities, and AI integration."), "id": String("W4tMgeqtGqGjlBbfA_jMvTTgpoXKm8_JhHO2cRW9s7LZy_7IqkHZpOqXwUqSkOG56VHT1KBdOGPh91Wx8DHT_A"), "title": String("Introduction to ekoDB")}

Execution Time: 1301ms

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.91s
     Running `target/debug/examples/client_chat_message_stream`
=== ekoDB Chat Message Stream (SSE) Example (Rust) ===

Created session: 2gVMJ_feuYxyoH_smcC2girrF8QVjR7nhP2gyCLRPbEMgKeduVL0LgKvbs0NoUjQ0ugTuYNkDwXIj2OdKh1t0Q

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}**ekoDB** is the name of a database project/platform for building applications. It’s generally described as a developer-friendly, real-time database, though the exact features depend on which ekoDB project or product you mean. If you share a link or where you encountered the name, I can identify the specific one.

--- Stream complete ---
Message ID: rKWwWpVhGzvDU6sJK1b0OePY0RltNSucXKIBUDSXDwDPlbExaKfmYEGtCgU1tKYtmZ1bBns87NSD2_iBbHkmMQ
Execution time: 4332ms
Context window: 128000 tokens

✓ Chat message stream example completed
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.79s
     Running `target/debug/examples/client_chat_models`
✓ Client created

=== Get All Chat Models ===
Available chat models by provider:

OpenAI models (103):
  - tts-1-hd-1106
  - gpt-realtime-mini
  - gpt-5.4
  - gpt-4o-transcribe-diarize
  - gpt-image-1-mini
  - gpt-image-1.5
  - gpt-5.1-2025-11-13
  - gpt-5.6-terra
  - text-embedding-3-small
  - gpt-audio-1.5
  - gpt-6-astra
  - gpt-6.1-terra
  - gpt-6.1-sol-healthcare
  - gpt-6.2-sol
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
  - o3-2025-04-16
  - gpt-5.2-2025-12-11
  - chatgpt-image-latest
  - gpt-4.1-mini
  - gpt-4o-mini
  - gpt-image-2.5-sunburst
  - gpt-image-2.5-flare-2026-09-08
  - gpt-6-luna
  - gpt-6-astra-healthcare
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

Anthropic models (15):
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
  - claude-sonnet-4-5-20250929

Perplexity models (0):

Gemini models (65):
  - gemini-2.5-flash
  - gemini-2.5-pro
  - gemini-2.5-flash-preview-tts
  - gemini-2.5-pro-preview-tts
  - gemma-4-26b-a4b-it
  - gemma-4-31b-it
  - gemini-flash-latest
  - gemini-flash-lite-latest
  - gemini-pro-latest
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
  - genie-4
  - gemini-robotics-er-2-streaming-preview
  - gemini-3.5-live-translate-preview
  - lyria-realtime-exp
  - gemini-decision-1

Provider status:
  anthropic: ok 15 models
  gemini: ok 65 models
  openai: ok 103 models
  perplexity: not_configured (unverified) No Perplexity API Key

=== Get Models for Specific Provider ===

openai models (103):
  - tts-1-hd-1106
  - gpt-realtime-mini
  - gpt-5.4
  - gpt-4o-transcribe-diarize
  - gpt-image-1-mini
  ... and 98 more

anthropic models (15):
  - claude-fable-5-2
  - claude-haiku-5-5
  - claude-sonnet-5-5
  - claude-opus-5-5
  - claude-fable-5-1
  ... and 10 more
GetChatModel(perplexity) error: Record not found

✓ Chat Models API example complete
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.07s
     Running `target/debug/examples/client_chat_sessions`
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: R1oYjcC0qJtaMpRBrcvY7TUAbpbVhIScveCnZF60j30XCh6VXJK-RSwzXrOi0kMjpNw-Qus0gC--gUrk2FPLuw
=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB** — a high-performance database with AI capabilities, priced at **$99**.

✓ Message 2 sent
  Response: ekoDB is priced at **$99**.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: l9-AEGLFjG09QyDyMcbrrwo65-MkMMbo2hOrP7JywlCQ5-9UNQ49H4HYwWgRvGbQyD-53obkXWMGOoMxuWsjsQ
  Parent: R1oYjcC0qJtaMpRBrcvY7TUAbpbVhIScveCnZF60j30XCh6VXJK-RSwzXrOi0kMjpNw-Qus0gC--gUrk2FPLuw

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: l9-AEGLFjG09QyDyMcbrrwo65-MkMMbo2hOrP7JywlCQ5-9UNQ49H4HYwWgRvGbQyD-53obkXWMGOoMxuWsjsQ (Untitled)
  Session 2: R1oYjcC0qJtaMpRBrcvY7TUAbpbVhIScveCnZF60j30XCh6VXJK-RSwzXrOi0kMjpNw-Qus0gC--gUrk2FPLuw (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: l9-AEGLFjG09QyDyMcbrrwo65-MkMMbo2hOrP7JywlCQ5-9UNQ49H4HYwWgRvGbQyD-53obkXWMGOoMxuWsjsQ

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
     Running `target/debug/examples/client_collection_management`
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: "ZGuHKzSsyRCltFpismuRkasXUH0e5oTUCVIiAn8u8LooHpaB4mSI7SRHf-4RZGPfsbDuOjyS6IK6mQBQ8zU1oA"

=== List Collections ===
Total collections: 6
Sample collections: ["agent_function_versions__ek0_testing", "client_collection_management_rust", "functions__ek0_testing", "chat_configurations__ek0_testing", "chat_messages__ek0_testing"]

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.94s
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
Total collections: 6
  - agent_function_versions__ek0_testing
  - collection_utils_test_rust <-- our test
  - functions__ek0_testing
  - chat_configurations__ek0_testing
  - chat_messages__ek0_testing
  - audit__ek0_testing

=== Check Non-Existent Collection ===
Collection 'nonexistent_collection_xyz' exists: false

=== Cleanup ===
Deleted collection 'collection_utils_test_rust'

✓ Collection Utilities example complete
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.90s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.03s
     Running `target/debug/examples/client_convenience_methods`
=== ekoDB Convenience Methods Example ===

=== Record Builder Pattern ===
✓ Created record with fluent builder: Record({"id": String("EZwRC0KkcOKFvao4NWZ0gz-RghxvI383eQVI_9i_n1XXK7Gv_hXpbVOt1SOIVlmX4LAsf49hzhuANq6PSBV_Bg")})

=== Upsert Operation ===
✓ First upsert (insert): Record({"id": String("bob-bf763d084b534716bf0707c654e2af90")})
✓ Second upsert (update): Record({"age": Object({"value": Integer(36), "type": String("Integer")}), "name": Object({"type": String("String"), "value": String("Bob Smith")}), "email": Object({"type": String("String"), "value": String("bob.smith@newdomain.com")}), "id": String("bob-bf763d084b534716bf0707c654e2af90")})

=== Find One Operation ===
✓ Found user by email: Record({"name": Object({"type": String("String"), "value": String("Alice Johnson")}), "id": String("EZwRC0KkcOKFvao4NWZ0gz-RghxvI383eQVI_9i_n1XXK7Gv_hXpbVOt1SOIVlmX4LAsf49hzhuANq6PSBV_Bg"), "email": Object({"type": String("String"), "value": String("alice@example.com")}), "active": Object({"type": String("Boolean"), "value": Boolean(true)}), "age": Object({"value": Integer(28), "type": String("Integer")})})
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.92s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.93s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.13s
     Running `target/debug/examples/client_document_ttl`
✓ Client created

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: "U8YRYHqC_ivLrDjnsAuqVo8kIDKXjB9fWCNMNiQ-jSZbKZB3pmowGKG9Z7aNPoFjTPwHgw-XcIVwt9BXkjWOew"

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: Some(String("sNUpBQKshD9o2HwHoviiK-qDWRjS-yfRcW7XMjjiSbJMB7DpDMNt-PtJegXqaXAPocGQ9rqW7cCKC1QxUgMJkg"))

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.77s
     Running `target/debug/examples/client_edge_cache`
=== ekoDB as Edge Cache - Simple Example ===

Setting up edge cache collection...
✓ Cache entry created

Creating edge cache lookup script...
✓ Edge cache script created: JmnHwPywVPNjhn4I5B0jexcDfrWIX76Mz-tvh21QhNlUQDj9Chpp-OMAgd-s4fDRRHXlb-p1y6I_n6u5GQnzqQ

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.90s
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
   ⏱️  Duration: 110.487416ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "email": "Sincere@april.biz",
      "address": {
        "suite": "Apt. 556",
        "city": "Gwenborough",
        "geo": {
          "lng": "81.1496",
          ...

Second call (cache hit - from cache):
   ⏱️  Duration: 1.170542ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "company": {
        "name": "Romaguera-Crona",
        "bs": "harness real-time e-markets",
        "catchPhrase": "Multi-layered client-serv...
   🚀 Cache speedup: 94.4x faster!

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.53s
     Running `target/debug/examples/client_function_contract`
client_function_contract: ok
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.35s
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
   Record({"category": Object({"type": String("String"), "value": String("Electronics")}), "count": Object({"value": Integer(5), "type": String("Integer")}), "avg_price": Object({"value": Float(367.0), "type": String("Float")})})
   Record({"category": Object({"type": String("String"), "value": String("Furniture")}), "count": Object({"value": Integer(3), "type": String("Integer")}), "avg_price": Object({"type": String("Float"), "value": Float(365.6666666666667)})})
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All advanced script examples finished!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.15s
     Running `target/debug/examples/client_functions_ai`
🚀 ekoDB Rust AI Functions Example

📋 Setting up test data...
✅ Created 2 articles

📝 Example 1: Simple Chat Completion

✅ Chat script saved
🤖 AI Response:
   Vector databases store and search **embeddings**—numerical representations of text, images, audio, and other data. Their main benefits are:

- **Semantic search:** Find items by meaning, not just exact keywords.
- **Similarity matching:** Quickly retrieve the most relevant items, such as related documents, products, or images.
- **AI application support:** Make it easier to build retrieval-augmented generation (RAG), recommendations, and anomaly-detection systems.
- **Scale:** Specialized indexing helps search large collections of vectors efficiently.
- **Flexible retrieval:** Many support metadata filters and hybrid search that combines vector similarity with keyword search.

They’re best suited to similarity-based retrieval; they generally complement rather than replace relational databases.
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.76s
     Running `target/debug/examples/client_functions_complete`
🚀 ekoDB Rust Complete Functions Example

📋 Demonstrates: FindAll, Group, Count, Multi-stage Pipelines

📋 Setting up complete test data...
✅ Created 5 products

📝 Example 1: FindAll + Group (Simple Aggregation)

✅ Function saved: zkILuKCdvKUgVz3_ZSSK9lFkH2p5ZWKTWEJxTlG7B2XsOCCyVtPurTRYIRKzwYbvmbZ5tsnpEXgiDiYHMsseQQ
📊 Found 2 product groups
   Record({"category": Object({"type": String("String"), "value": String("Electronics")}), "count": Object({"type": String("Integer"), "value": Integer(3)}), "avg_price": Object({"value": Float(575.6666666666666), "type": String("Float")})})
   Record({"count": Object({"type": String("Integer"), "value": Integer(2)}), "avg_price": Object({"type": String("Float"), "value": Float(474.0)}), "category": Object({"value": String("Furniture"), "type": String("String")})})
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   Record({"category": Object({"value": String("Electronics"), "type": String("String")}), "count": Object({"value": Integer(3), "type": String("Integer")})})
   Record({"category": Object({"value": String("Furniture"), "type": String("String")}), "count": Object({"type": String("Integer"), "value": Integer(2)})})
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.93s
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
   Record({"status": Object({"value": String("active"), "type": String("String")}), "count": Object({"type": String("Integer"), "value": Integer(7)})})
   Record({"status": Object({"value": String("inactive"), "type": String("String")}), "count": Object({"type": String("Integer"), "value": Integer(3)})})
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All CRUD script examples finished!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.16s
     Running `target/debug/examples/client_functions_kv_wrapped`
🚀 ekoDB Rust KV Store & Wrapped Types Example

📋 Demonstrates:
   • Wrapped type field builders (UUID, Decimal, DateTime, etc.)
   • KV store operations (get, set, delete, exists, query)
   • KV operations within scripts
   • Combined wrapped types + KV workflows

📝 Example 1: Inserting Records with Wrapped Types

✅ Inserted order: Some(String("VnJ9nHiR-Wn7MwNN7R5X5deuMVWIOVNN0z3O4ti30ghVa6ASPK2SP8fbmN9QFNA04K5H1P3or1SR9mTE9SwBnA"))
✅ Inserted 2 products with wrapped types

📝 Example 2: function with Wrapped Type Parameters

✅ Function saved: hsODwCNukyYktGJC0v3iPqqUn0YKs78hqGOGaamkHo24WMsMtVLpa8sdIhMdovMmQxgzlFjMyWSxDbLeANUegg
📊 function executed
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: Some(Object {"type": String("Object"), "value": Object {"role": String("admin"), "userId": String("user_abc")}})
🔍 Key exists: true
✅ Set cached data
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: ZJn3TjpPA3ypHiqMMjEXNyCOLuBAEvGicUfRcVoqY6TD1nLFdKpujnLEx4NMcu5DJahwIEHxUDPi1dBHiDD4-A
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: Combined Wrapped Types + KV Function

✅ Function saved: uqfArTdQfSKJE1X6cEnfTLpEa5OLYnaHOrJYm7V1uzruYtvwd91tEMobkBPwX8tKoB28BO0SGVEE9MGJ45WmXA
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.64s
     Running `target/debug/examples/client_functions_search`
🚀 ekoDB Rust Search Functions Example

📋 Setting up test data...
✅ Inserted 5 documents

📝 Example 1: List All Documents

✅ Function saved
📊 Found 5 documents
   1. Getting Started with ekoDB (Database)
   2. Vector Databases Explained (Database)
   3. Natural Language Processing (AI)
   4. Introduction to Machine Learning (AI)
   5. Database Design Principles (Database)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   Record({"category": Object({"type": String("String"), "value": String("AI")}), "count": Object({"value": Integer(2), "type": String("Integer")})})
   Record({"count": Object({"value": Integer(3), "type": String("Integer")}), "category": Object({"value": String("Database"), "type": String("String")})})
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

✅ Function saved: Hj3DYRM3p21J8MCADKfcDoYnKdWJCLlLyIaS4Q-B6FiSvCfE4WPOt3myWZ3kOuIQDw447LYA_h6QIISJAPuw1w
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: nhj6XtCcE5VokBsaHvtTF8bOViOakqBRu_hC98pmCR1x6EHUDB8DNis9YS_HA9urAFwJf2OYBWxN0-vikUUEiw
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: S1YMNKTyrPkbnPYOk_s_w9ebzr9On8msxp6Msk6gX0SyN6zJXB8QdCBrrORq8n2S58g8eEfHfKrTZ0rWACyIiQ
📊 Statistics: 2 groups

📝 Example 4: Function Management

📋 Total functions: 3
🔍 Retrieved function: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.


✅ All examples completed!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.74s
     Running `target/debug/examples/client_goal_templates`
=== ekoDB Goal Template CRUD Example (Rust) ===

--- Creating goal template ---
Created template: Data Migration (id: BNDWxvIl98PXhUmA4PwXthQFhAxPFxkh4D2oALou_z-RZ8sELxeTBAL3-AbSMnPvM9QYq77YykG0_F6M_0m7DQ)

--- Listing templates ---
Templates: {"count":1,"items":[{"description":{"type":"String","value":"Template for migrating data between schemas"},"id":"BNDWxvIl98PXhUmA4PwXthQFhAxPFxkh4D2oALou_z-RZ8sELxeTBAL3-AbSMnPvM9QYq77YykG0_F6M_0m7DQ","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"steps":{"type":"Array","value":[{"description":"Analyze source schema"},{"description":"Create target schema"},{"description":"Migrate records"},{"description":"Validate results"}]},"title":{"type":"String","value":"Data Migration"}}],"total":1}

--- Getting template ---
Fetched: {"type":"String","value":"Data Migration"}

--- Updating template ---
Updated description: {"type":"String","value":"Updated: comprehensive data migration workflow"}

--- Deleting template ---
Template deleted successfully

✓ Goal template CRUD example completed
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
     Running `target/debug/examples/client_goals_tasks_agents`
=== ekoDB Goals, Tasks & Agents Integration Example (Rust) ===

--- Goal: create ---
Created goal: "Deploy v2.0 to production" (id: errDFzNipaUavrO7EPI0UICNA5QxIC7cluH-ZE45eji8NR5QZnU7ZoAKJzwjWX0QyLzt2aFzLdirC8h03Dq05w)

--- Goal: list ---
Goals: {"count":1,"goals":[{"created_at":{"type":"DateTime","value":"2026-11-29T16:17:07.123878+00:00"},"description":{"type":"String","value":"Full release cycle for version 2.0"},"id":"errDFzNipaUavrO7EPI0UICNA5QxIC7cluH-ZE45eji8NR5QZnU7ZoAKJzwjWX0QyLzt2aFzLdirC8h03Dq05w","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"pending"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.123878+00:00"}}],"total":1}

--- Goal: get ---
Fetched goal: {"type":"String","value":"Deploy v2.0 to production"}

--- Goal: update ---
Updated description: {"type":"String","value":"Updated: full v2.0 release with rollback plan"}

--- Goal: search ---
Search results: {"count":1,"items":[{"_score":12.87,"created_at":{"type":"DateTime","value":"2026-11-29T16:17:07.123878+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"errDFzNipaUavrO7EPI0UICNA5QxIC7cluH-ZE45eji8NR5QZnU7ZoAKJzwjWX0QyLzt2aFzLdirC8h03Dq05w","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"pending"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.152062+00:00"}}]}

--- Goal step: start (step 0) ---
Step 0 started: {"created_at":{"type":"DateTime","value":"2026-11-29T16:17:07.123878+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"errDFzNipaUavrO7EPI0UICNA5QxIC7cluH-ZE45eji8NR5QZnU7ZoAKJzwjWX0QyLzt2aFzLdirC8h03Dq05w","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"in_progress"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"status\":\"InProgress\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.157150+00:00"}}

--- Goal step: complete (step 0) ---
Step 0 completed: {"created_at":{"type":"DateTime","value":"2026-11-29T16:17:07.123878+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"errDFzNipaUavrO7EPI0UICNA5QxIC7cluH-ZE45eji8NR5QZnU7ZoAKJzwjWX0QyLzt2aFzLdirC8h03Dq05w","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"in_progress"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"result\":\"All 247 tests passed\",\"status\":\"Completed\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.161334+00:00"}}

--- Goal step: start (step 1) ---
Step 1 started

--- Goal step: fail (step 1) ---
Step 1 failed: {"created_at":{"type":"DateTime","value":"2026-11-29T16:17:07.123878+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"errDFzNipaUavrO7EPI0UICNA5QxIC7cluH-ZE45eji8NR5QZnU7ZoAKJzwjWX0QyLzt2aFzLdirC8h03Dq05w","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"in_progress"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"result\":\"All 247 tests passed\",\"status\":\"Completed\"},{\"description\":\"Build release artifacts\",\"error\":\"Build timeout after 300s\",\"status\":\"Failed\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.169918+00:00"}}

--- Goal: complete ---
Goal completed (pending review): {"completed_at":{"type":"DateTime","value":"2026-11-29T16:17:07.174298+00:00"},"created_at":{"type":"DateTime","value":"2026-11-29T16:17:07.123878+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"errDFzNipaUavrO7EPI0UICNA5QxIC7cluH-ZE45eji8NR5QZnU7ZoAKJzwjWX0QyLzt2aFzLdirC8h03Dq05w","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"pending_review"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"result\":\"All 247 tests passed\",\"status\":\"Completed\"},{\"description\":\"Build release artifacts\",\"error\":\"Build timeout after 300s\",\"status\":\"Failed\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"summary":{"type":"String","value":"Partial completion — step 1 failed"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.174298+00:00"}}

--- Goal: approve ---
Goal approved: {"completed_at":{"type":"DateTime","value":"2026-11-29T16:17:07.174298+00:00"},"created_at":{"type":"DateTime","value":"2026-11-29T16:17:07.123878+00:00"},"description":{"type":"String","value":"Updated: full v2.0 release with rollback plan"},"id":"errDFzNipaUavrO7EPI0UICNA5QxIC7cluH-ZE45eji8NR5QZnU7ZoAKJzwjWX0QyLzt2aFzLdirC8h03Dq05w","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"in_progress"},"steps":{"type":"String","value":"[{\"description\":\"Run integration tests\",\"result\":\"All 247 tests passed\",\"status\":\"Completed\"},{\"description\":\"Build release artifacts\",\"error\":\"Build timeout after 300s\",\"status\":\"Failed\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"},"summary":{"type":"String","value":"Partial completion — step 1 failed"},"title":{"type":"String","value":"Deploy v2.0 to production"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.189586+00:00"}}

--- Goal: create (for rejection) ---
Created goal2: "Refactor auth module" (id: EIJvmvGoPyofa5KnZ9TNDoiR-H1FSVX43O0gRcR4uUmOdfqzNkx3i492xzIFy5LBhkFwuYXFf03Bq621oTSXNA)

--- Goal: complete (goal2) ---

--- Goal: reject ---
Goal rejected: {"completed_at":{"type":"DateTime","value":"2026-11-29T16:17:07.202657+00:00"},"created_at":{"type":"DateTime","value":"2026-11-29T16:17:07.193935+00:00"},"description":{"type":"String","value":"Rewrite JWT handling"},"id":"EIJvmvGoPyofa5KnZ9TNDoiR-H1FSVX43O0gRcR4uUmOdfqzNkx3i492xzIFy5LBhkFwuYXFf03Bq621oTSXNA","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"reason":{"type":"String","value":"Breaks backward compatibility"},"status":{"type":"String","value":"failed"},"steps":{"type":"String","value":"[]"},"summary":{"type":"String","value":"Completed refactor"},"title":{"type":"String","value":"Refactor auth module"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.202657+00:00"}}

--- Task: create ---
Created task: Nightly backup (id: GV7ploNGG4bRJMY5IDROIbSgw16Wp2U14e2qwsKHI77t-9m3hygxVyR_-dPn-8Xd459tTP3DcxDrV-r-3ZkNsA)

--- Task: list ---
Tasks: {"count":1,"items":[{"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"GV7ploNGG4bRJMY5IDROIbSgw16Wp2U14e2qwsKHI77t-9m3hygxVyR_-dPn-8Xd459tTP3DcxDrV-r-3ZkNsA","max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"schedule":{"type":"String","value":"0 2 * * *"},"title":{"type":"String","value":"Nightly backup"}}],"total":1}

--- Task: get ---
Fetched task: {"type":"String","value":"Nightly backup"}

--- Task: start ---
Task started: {"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"GV7ploNGG4bRJMY5IDROIbSgw16Wp2U14e2qwsKHI77t-9m3hygxVyR_-dPn-8Xd459tTP3DcxDrV-r-3ZkNsA","max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"running"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.239064+00:00"}}

--- Task: succeed ---
Task succeeded: {"consecutive_failures":{"type":"Integer","value":0},"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"GV7ploNGG4bRJMY5IDROIbSgw16Wp2U14e2qwsKHI77t-9m3hygxVyR_-dPn-8Xd459tTP3DcxDrV-r-3ZkNsA","last_error":{"type":"Null","value":null},"last_run":{"type":"DateTime","value":"2026-11-29T16:17:07.265313+00:00"},"max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_count":{"type":"Integer","value":1},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"active"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.265313+00:00"}}

--- Task: start (round 2) ---

--- Task: pause ---
Task paused: {"consecutive_failures":{"type":"Integer","value":0},"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"GV7ploNGG4bRJMY5IDROIbSgw16Wp2U14e2qwsKHI77t-9m3hygxVyR_-dPn-8Xd459tTP3DcxDrV-r-3ZkNsA","last_error":{"type":"Null","value":null},"last_run":{"type":"DateTime","value":"2026-11-29T16:17:07.265313+00:00"},"max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_count":{"type":"Integer","value":1},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"paused"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.289926+00:00"}}

--- Task: resume ---
Task resumed: {"consecutive_failures":{"type":"Integer","value":0},"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"GV7ploNGG4bRJMY5IDROIbSgw16Wp2U14e2qwsKHI77t-9m3hygxVyR_-dPn-8Xd459tTP3DcxDrV-r-3ZkNsA","last_error":{"type":"Null","value":null},"last_run":{"type":"DateTime","value":"2026-11-29T16:17:07.265313+00:00"},"max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_count":{"type":"Integer","value":1},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"active"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.295541+00:00"}}

--- Task: fail ---
Task failed: {"consecutive_failures":{"type":"Integer","value":1},"description":{"type":"String","value":"Full database backup to S3"},"due_at":{"type":"String","value":"2026-03-22T02:00:00Z"},"id":"GV7ploNGG4bRJMY5IDROIbSgw16Wp2U14e2qwsKHI77t-9m3hygxVyR_-dPn-8Xd459tTP3DcxDrV-r-3ZkNsA","last_error":{"type":"String","value":"S3 bucket access denied"},"last_run":{"type":"DateTime","value":"2026-11-29T16:17:07.302368+00:00"},"max_retries":{"type":"Integer","value":3},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_count":{"type":"Integer","value":1},"schedule":{"type":"String","value":"0 2 * * *"},"status":{"type":"String","value":"active"},"title":{"type":"String","value":"Nightly backup"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:17:07.302368+00:00"}}

--- Task: due ---
Due tasks: {"count":0,"items":[]}

--- Task: delete ---
Task deleted

--- Agent: create ---
Created agent: backup-agent (id: kFSH5-valbAQMUdfylAh6SqgpGdVN6lu_OWDTkNgwoekclYk4S-jdt0vb-X_zt8Pcf99J1LrPR_qE0YjUcJWMA)

--- Agent: list ---
Agents: {"count":1,"items":[{"capabilities":{"type":"Array","value":["backup","restore","verify"]},"deployment_id":{"type":"String","value":"deploy-abc-123"},"description":{"type":"String","value":"Handles nightly backups and restores"},"id":"kFSH5-valbAQMUdfylAh6SqgpGdVN6lu_OWDTkNgwoekclYk4S-jdt0vb-X_zt8Pcf99J1LrPR_qE0YjUcJWMA","llm_model":{"type":"String","value":"gpt-6-luna"},"name":{"type":"String","value":"backup-agent"},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_policy":{"type":"String","value":"{\"trigger\":{\"allow_write_operations\":false,\"write_tools\":[]},\"eval\":{\"allow_write_operations\":false,\"write_tools\":[]},\"customer\":{\"allow_write_operations\":false,\"write_tools\":[]}}"}}],"total":1}

--- Agent: get ---
Fetched agent: {"type":"String","value":"backup-agent"}

--- Agent: get_by_name ---
Found by name: {"type":"String","value":"backup-agent"}

--- Agent: update ---
Updated agent description: {"type":"String","value":"Handles backups, restores, and disaster recovery"}

--- Agent: agents_by_deployment ---
Agents in deployment: {"count":0,"items":[]}
WARNING: agents_by_deployment omitted created agent kFSH5-valbAQMUdfylAh6SqgpGdVN6lu_OWDTkNgwoekclYk4S-jdt0vb-X_zt8Pcf99J1LrPR_qE0YjUcJWMA; TODO: check/fix the server-side deployment lookup

--- Agent: delete ---
Agent deleted

--- Goal: delete ---
Goal 1 deleted
Goal 2 deleted

=== All goals, tasks & agents operations completed ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.96s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.89s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
     Running `target/debug/examples/client_kv_links`
=== ekoDB KV Document Linking Example (Rust) ===

--- Inserting documents ---
Inserted doc1: Project Alpha (id: witadvat-rDZVieEiKadtXs5kxf_klRlBHJMlT-z-RWrNnXGh1SGn1w6bo2KzMQuOy_41AoFA-aLEaabdnIx0g)
Inserted doc2: Project Beta (id: r_oEfR9Hf8Ex1pZg5YJQA6-MimQbNzWj0XBBtzMEzwZ9qXvasc2iPFc8YO5ikPawWzug1lVkOlOci_qftkI5Gw)

--- Setting KV key ---
Set key: kv_links:rs:user:alice:projects

--- Linking documents ---
Linked doc1: null
Linked doc2: null

--- Getting links ---
Links for kv_links:rs:user:alice:projects: [{"collection":"kv_links_example_rs","created_at":"2026-11-29T16:17:11.463387Z","document_id":"r_oEfR9Hf8Ex1pZg5YJQA6-MimQbNzWj0XBBtzMEzwZ9qXvasc2iPFc8YO5ikPawWzug1lVkOlOci_qftkI5Gw","field_path":null,"last_accessed":"2026-11-29T16:17:11.463695Z","metadata":{}},{"collection":"kv_links_example_rs","created_at":"2026-11-29T16:17:11.463073Z","document_id":"witadvat-rDZVieEiKadtXs5kxf_klRlBHJMlT-z-RWrNnXGh1SGn1w6bo2KzMQuOy_41AoFA-aLEaabdnIx0g","field_path":null,"last_accessed":"2026-11-29T16:17:11.463695Z","metadata":{}}]

--- Unlinking doc1 ---
Unlinked doc1: null

--- Verifying remaining links ---
Remaining links: [{"collection":"kv_links_example_rs","created_at":"2026-11-29T16:17:11.463387Z","document_id":"r_oEfR9Hf8Ex1pZg5YJQA6-MimQbNzWj0XBBtzMEzwZ9qXvasc2iPFc8YO5ikPawWzug1lVkOlOci_qftkI5Gw","field_path":null,"last_accessed":"2026-11-29T16:17:11.464955Z","metadata":{}}]

--- Cleanup ---
Unlinked remaining document
Deleted KV key
Deleted documents
Deleted collection

=== All KV linking operations completed ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.88s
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
  kv_operations:rs:cache:product:1: Record({"price": Float(29.99), "name": String("Product 1")})
  kv_operations:rs:cache:product:2: Record({"name": String("Product 2"), "price": Float(39.989999999999995)})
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.88s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.90s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.96s
     Running `target/debug/examples/client_query_builder`
=== ekoDB Query Builder Example ===

=== Inserting Sample Data ===
✓ Inserted 5 users

=== Simple Equality Query ===
✓ Found 3 active users
  - Some(Object({"type": String("String"), "value": String("David")}))
  - Some(Object({"value": String("Alice"), "type": String("String")}))
  - Some(Object({"value": String("Bob"), "type": String("String")}))

=== Range Query (age >= 28 AND age < 35) ===
✓ Found 3 users in age range
  - Some(Object({"value": String("David"), "type": String("String")}))
  - Some(Object({"type": String("String"), "value": String("Eve")}))
  - Some(Object({"type": String("String"), "value": String("Bob")}))

=== IN Operator ===
✓ Found 4 users with status active or pending
  - Some(Object({"type": String("String"), "value": String("David")}))
  - Some(Object({"type": String("String"), "value": String("Alice")}))
  - Some(Object({"type": String("String"), "value": String("Eve")}))
  - Some(Object({"value": String("Bob"), "type": String("String")}))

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
  - Some(Object({"type": String("String"), "value": String("Bob")}))

=== OR Query ===
✓ Found 2 users with age < 28 OR age > 32
  - Some(Object({"type": String("String"), "value": String("Alice")}))
  - Some(Object({"value": String("Charlie"), "type": String("String")}))

=== Sorted Query (by score descending) ===
✓ Top 3 users by score:
  1. Some(Object({"type": String("String"), "value": String("Bob")}))
  2. Some(Object({"value": String("David"), "type": String("String")}))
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.78s
     Running `target/debug/examples/client_raw_completion_stream`
=== ekoDB Raw Completion Stream (SSE) Example ===

--- Basic SSE Raw Completion ---
Response: In traditional painting, the primary colors are **red, yellow, and blue**. For light and screens, they’re **red, green, and blue (RGB)**.

--- Structured Output via SSE ---
JSON response: [
  {
    "name": "Earth",
    "diameter_km": 12742
  },
  {
    "name": "Mars",
    "diameter_km": 6779
  },
  {
    "name": "Jupiter",
    "diameter_km": 139820
  }
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello!

=== Done ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.05s
     Running `target/debug/examples/client_schedules`
=== ekoDB Schedule Management Example (Rust) ===

--- Creating schedule ---
Created schedule: "nightly-cleanup" (id: 6d4e5b37-a823-4eeb-af5e-2980b83043d1)

--- Listing schedules ---
Schedules: {"count":1,"schedules":[{"created_at":"2026-11-29T16:17:23.286025Z","created_by":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"},"cron_expression":"0 0 3 * * *","description":"Remove expired sessions and temp files","enabled":true,"function_label":"schedule_noop_rust_79147","id":"6d4e5b37-a823-4eeb-af5e-2980b83043d1","last_execution":null,"name":"nightly-cleanup","next_execution":"2026-11-30T03:00:00Z","parameters":{},"stats":{"avg_execution_time_ms":0.0,"failed_executions":0,"last_error":null,"successful_executions":0,"total_executions":0},"timezone":"UTC","updated_at":"2026-11-29T16:17:23.286025Z"}]}

--- Schedule stats ---
Active schedules: 0

--- Getting schedule ---
Fetched schedule: "nightly-cleanup"

--- Updating schedule ---
Updated cron: "0 0 4 * * *"
Updated description: "Remove expired sessions, temp files, and orphaned uploads"

--- Triggering schedule ---
Trigger response: {"schedule_id":"6d4e5b37-a823-4eeb-af5e-2980b83043d1","status":"triggered"}

--- Pausing schedule ---
Schedule paused: {"created_at":"2026-11-29T16:17:23.286025Z","created_by":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"},"cron_expression":"0 0 4 * * *","description":"Remove expired sessions, temp files, and orphaned uploads","enabled":false,"function_label":"schedule_noop_rust_79147","id":"6d4e5b37-a823-4eeb-af5e-2980b83043d1","last_execution":"2026-11-29T16:17:23.307850Z","name":"nightly-cleanup","next_execution":null,"parameters":{"type":"Object","value":{}},"stats":{"avg_execution_time_ms":0.0,"failed_executions":0,"last_error":null,"successful_executions":1,"total_executions":1},"timezone":"UTC","updated_at":"2026-11-29T16:17:23.308531Z"}

--- Resuming schedule ---
Schedule resumed: {"created_at":"2026-11-29T16:17:23.286025Z","created_by":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"},"cron_expression":"0 0 4 * * *","description":"Remove expired sessions, temp files, and orphaned uploads","enabled":true,"function_label":"schedule_noop_rust_79147","id":"6d4e5b37-a823-4eeb-af5e-2980b83043d1","last_execution":"2026-11-29T16:17:23.307850Z","name":"nightly-cleanup","next_execution":"2026-11-30T04:00:00Z","parameters":{"type":"Object","value":{}},"stats":{"avg_execution_time_ms":0.0,"failed_executions":0,"last_error":null,"successful_executions":1,"total_executions":1},"timezone":"UTC","updated_at":"2026-11-29T16:17:23.309350Z"}

--- Deleting schedule ---
Schedule deleted successfully

=== All schedule operations completed ===
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.16s
     Running `target/debug/examples/client_schema`
=== ekoDB Schema Management Example ===

=== Creating Collection with Schema ===
✓ Created collection 'schema_client_rust' with schema

=== Inserting Valid Documents ===
✓ Inserted user 1: Some(String("-zqVyKMPaXrf4Ec8RpC7l4qF3qoGk_TjRVHqURxUNtOJ3B9Ow-nvgBy7FJ3Gcr9i82faSzFdvzeS_AsHWDzEhQ"))
✓ Inserted user 2: Some(String("HrmSIxUUn1cDeB-FIgSMBtcWgdOVPUD_XLAUrwUpTGC_9P0NrI8KaU_GrjAgO33-MoVAbry1gJQoqPWjV6L50Q"))

=== Getting Schema ===
✓ Schema for schema_client_rust:
  - email: String
    (required)
  - age: Integer
  - title: String
    (required)
  - status: String

=== Listing Collections ===
✓ Total collections: 12
  Sample: ["chat_tasks__ek0_testing", "schedules__ek0_testing", "chat_agent_configs__ek0_testing", "agent_function_versions__ek0_testing", "chat_goals__ek0_testing"]

=== Updating Constraints on an Existing Field ===
✓ status: required = true, enums = [String("active"), String("pending")]
✓ status after clearing: enums = []

=== Cleanup ===
✓ Deleted collection

✓ All schema management operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.06s
     Running `target/debug/examples/client_search`
=== ekoDB Search Example ===

=== Inserting Sample Documents ===
✓ Inserted 5 sample documents

=== Basic Text Search ===
✓ Found 3 results for 'programming'
  1. Score: 26.4000 - Some(Object {"type": String("String"), "value": String("Rust Programming")})
  2. Score: 13.2000 - Some(Object {"type": String("String"), "value": String("Python for Data Science")})
  3. Score: 13.2000 - Some(Object {"type": String("String"), "value": String("JavaScript Web Development")})

=== Fuzzy Search ===
✓ Found 3 results for 'progamming' (typo)
  1. Score: 2.2000 - Some(Object {"type": String("String"), "value": String("Rust Programming")})
  2. Score: 1.1000 - Some(Object {"type": String("String"), "value": String("Python for Data Science")})
  3. Score: 1.1000 - Some(Object {"type": String("String"), "value": String("JavaScript Web Development")})

=== Field-Specific Search ===
✓ Found 4 results in title/description
  1. Score: 2.0000
     Title: Some(Object {"type": String("String"), "value": String("Machine Learning Basics")})
     Matched: ["description", "title"]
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
  2. Score: 13.2000 - Some(Object {"type": String("String"), "value": String("Python for Data Science")})

=== Search with a metadata pre-filter (category = programming) ===
✓ Found 2 results in category 'programming' (database/ai excluded)
  1. Some(Object {"type": String("String"), "value": String("Python for Data Science")}) (category: Some(Object {"type": String("String"), "value": String("programming")}))
  2. Some(Object {"type": String("String"), "value": String("Rust Programming")}) (category: Some(Object {"type": String("String"), "value": String("programming")}))

Execution time: 0ms
Paired vector search: document=Some("Rust Programming Answer"), query=Some("Rust Programming Question")
=== Cleanup ===
✓ Deleted collection

✓ All search operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.98s
     Running `target/debug/examples/client_simple_crud`
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: Record({"id": String("cJX_YbgEWiyAsdSYddpPfGrIeQEUqhzpOyZiNKUJv1Nu2efC1ROrKIgbPJf_n0RB-1j-BPOhp-clPtQC14xpqA")})

=== Find by ID ===
Found: Record({"created_at": Object({"type": String("String"), "value": String("2026-11-29T16:17:27.835846+00:00")}), "name": Object({"type": String("String"), "value": String("Test Record")}), "value": Object({"type": String("Integer"), "value": Integer(42)}), "embedding": Vector([Float(0.1), Float(0.2), Float(0.3), Float(0.4), Float(0.5)]), "active": Object({"value": Boolean(true), "type": String("Boolean")}), "id": String("cJX_YbgEWiyAsdSYddpPfGrIeQEUqhzpOyZiNKUJv1Nu2efC1ROrKIgbPJf_n0RB-1j-BPOhp-clPtQC14xpqA"), "metadata": Object({"value": Object({"key": String("value"), "nested": Object({"deep": Boolean(true)})}), "type": String("Object")}), "categories": Object({"type": String("Array"), "value": Array([String("electronics"), String("computers")])}), "tags": Object({"type": String("Array"), "value": Array([String("tag1"), String("tag2"), String("tag3")])}), "price": Object({"value": Float(99.99), "type": String("Float")}), "user_id": Object({"value": String("550e8400-e29b-41d4-a716-446655440000"), "type": String("String")}), "data": Object({"type": String("String"), "value": String("aGVsbG8gd29ybGQ=")})})

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Some("Test Record")
  value (Integer): Some(42)
  active (Boolean): Some(true)
  price (Decimal): Some(99.99)
  created_at (DateTime): Some("2026-11-29T16:17:27.835846+00:00")
  user_id (UUID): Some("550e8400-e29b-41d4-a716-446655440000")
  tags (Array): 3 items
  metadata (Object): 2 keys
  embedding (Vector): 5 dims
  categories (Set): 2 items
  data (Bytes): 11 bytes

=== Find with Query ===
Found documents: [Record({"data": Object({"type": String("String"), "value": String("aGVsbG8gd29ybGQ=")}), "price": Object({"type": String("Float"), "value": Float(99.99)}), "tags": Object({"type": String("Array"), "value": Array([String("tag1"), String("tag2"), String("tag3")])}), "name": Object({"type": String("String"), "value": String("Test Record")}), "user_id": Object({"type": String("String"), "value": String("550e8400-e29b-41d4-a716-446655440000")}), "metadata": Object({"type": String("Object"), "value": Object({"key": String("value"), "nested": Object({"deep": Boolean(true)})})}), "embedding": Vector([Float(0.1), Float(0.2), Float(0.3), Float(0.4), Float(0.5)]), "id": String("cJX_YbgEWiyAsdSYddpPfGrIeQEUqhzpOyZiNKUJv1Nu2efC1ROrKIgbPJf_n0RB-1j-BPOhp-clPtQC14xpqA"), "active": Object({"type": String("Boolean"), "value": Boolean(true)}), "created_at": Object({"type": String("String"), "value": String("2026-11-29T16:17:27.835846+00:00")}), "value": Object({"type": String("Integer"), "value": Integer(42)}), "categories": Object({"value": Array([String("electronics"), String("computers")]), "type": String("Array")})})]

=== Update Document ===
Updated: Record({"categories": Object({"type": String("Array"), "value": Array([String("electronics"), String("computers")])}), "embedding": Vector([Float(0.1), Float(0.2), Float(0.3), Float(0.4), Float(0.5)]), "id": String("cJX_YbgEWiyAsdSYddpPfGrIeQEUqhzpOyZiNKUJv1Nu2efC1ROrKIgbPJf_n0RB-1j-BPOhp-clPtQC14xpqA"), "name": Object({"value": String("Updated Record"), "type": String("String")}), "user_id": Object({"value": String("550e8400-e29b-41d4-a716-446655440000"), "type": String("String")}), "data": Object({"value": String("aGVsbG8gd29ybGQ="), "type": String("String")}), "created_at": Object({"value": String("2026-11-29T16:17:27.835846+00:00"), "type": String("String")}), "price": Object({"type": String("Float"), "value": Float(99.99)}), "metadata": Object({"value": Object({"key": String("value"), "nested": Object({"deep": Boolean(true)})}), "type": String("Object")}), "tags": Object({"type": String("Array"), "value": Array([String("tag1"), String("tag2"), String("tag3")])}), "value": Object({"value": Integer(100), "type": String("Integer")}), "active": Object({"type": String("Boolean"), "value": Boolean(true)})})

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.24s
     Running `target/debug/examples/client_simple_websocket`
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: aG1qHsNbzHZpgh-_JcFwSJHiHUXkfkR2Tx36ps1zrdMsvIMGBxI0MM8CA9lYzZHWpxG5Pn0YFRRfkkxJnCSoyA

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
✓ Retrieved 1 record(s) via WebSocket

Record 1:
  active: true
  name: "WebSocket Test Record"
  id: "aG1qHsNbzHZpgh-_JcFwSJHiHUXkfkR2Tx36ps1zrdMsvIMGBxI0MM8CA9lYzZHWpxG5Pn0YFRRfkkxJnCSoyA"
  value: 42

=== Cleanup ===
✓ Deleted collection

✓ WebSocket example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.48s
     Running `target/debug/examples/client_swr_native`
=== ekoDB Native SWR Function ===

This example shows the new simplified SWR function that replaces
the manual FindById → If → HttpRequest → Insert pattern.

Example 1: Basic GitHub User Cache with Native SWR
─────────────────────────────────────────────────────

✓ Created native SWR script: github_user_native_rs (YPc1vzh7w7eI9jDkYXbq9G5EDkitkZb_fKCprvf3woJ1oFc3p_jwXTsQcChuntmjhAbGv8-WngFY1MtyKl2GEg)

First call (cache miss - will fetch from GitHub API):
  Response time: 181ms
  Records returned: 1
  ✓ Data fetched from API and cached with 15m TTL

Second call (cache hit - instant from KV store):
  Response time: 2ms
  Speedup: 90.5x faster
  ✓ Lightning fast cache hit


Example 2: SWR with Audit Trail Collection
─────────────────────────────────────────────────────

✓ Created SWR script with audit trail: product_swr_audit_rs (5iJjwNr5_jA4gt_LvusxcPcB5A2Ijw_bah6dRc13qiGQ3us0IfjJUBr1ibmQAn-oXdWsFla-mFd_z63Fh5LXUQ)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_rs' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
─────────────────────────────────────────────────────

Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_rs (Sv3UNk0LDy_NlhbOrKWGNX7ZJxL6xGMi55yqa5pI3pZduV0IK3nQjM-nn00D-4QDY1-dLiswxYDBkdrhsaLgxQ)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_rs' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
─────────────────────────────────────────────────────

✓ Created dynamic TTL script: flexible_cache_rs (zvVHdxLcRlnrw0FOemyuBPjpXtZdKqSSoZ8XFkH0mNyWKMnSpGSFrXebX6ZC3WJnDYtbpghScCKD4IY8rNEl1A)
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.55s
     Running `target/debug/examples/client_swr_pattern`
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_api_user_rs (NR0JJywvklDb3vkvMkE3gTdz3Sp5HCMcWswELRaIhM1Wtv4P1D78rlc7Cg22GBB823hBjpAmTdbY9wQeuGlCPg)

Step 2: First call - Cache miss, fetches from API
Result: FunctionStats { input_count: 0, output_count: 1, execution_time_ms: 0, stages_executed: 2, stage_stats: [] }
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 2ms (served from cache)
✓ Lightning fast cache hit

🧹 Cleaning up...
✓ Cleanup complete

=== SWR Pattern Summary ===
✅ Cache miss → Fetch from API → Store in ekoDB
✅ Cache hit → Instant response from ekoDB
✅ TTL handles automatic cache invalidation
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
     Running `target/debug/examples/client_transactions`
✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: CevRkfYya2lEf2eAZ_mNqt3eDVU9ugLnPOkulKssD7z6icRttHSrWp3QrJQzR3vs1AGKBdtIFNBGAYsmgDEfIg
Created Bob: $500 - ID: ToR7UeJd9A7TPUwyFPZtzno0vX7yFsGJmjylUa9pNSUQLMQrR7l9713JhoKywUW8UZZ802aWhA6nk_Dh2mtnEw

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): 74f551f8-e9c6-499e-9419-17eda545c36a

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
New transaction: 306fb2dd-7c43-4a9c-8e59-b7369fe3f45c
Updated Bob: $700 → $600 (in transaction)
Status before rollback: "Active"
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.39s
     Running `target/debug/examples/client_user_functions`
✓ Client created

=== Create User Function ===
Created user function with ID: 3sgX_su8OhUnAa3Hb43qTZ-eM38tmV8QtMFQdDIaJ8MBaWrmY7wG9POX3dwYy1-RTrCSHSLIp7oRVbuBN-sqiA

=== Get User Function ===
Retrieved: get_active_users_rs - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 1 user functions:
  - get_active_users_rs: Get Active Users

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.02s
     Running `target/debug/examples/client_websocket_chat_stream`
=== WebSocket Chat Streaming Example (Rust) ===

✓ Authentication successful
✓ Created chat session: akIhXrRqzG0lLupatcqwnXcjSramwq4noTQNqUy-MS8mh8g6CG_E45PJH_JHwOMHaOsN8p92S56d3TBOmL-Rew

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Sending message: 'What is the capital of France?' ===
✓ Message accepted, streaming...

{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: "9ief112baOy3_F4Bfz6OX8P8hhLB4eIymyKDgmapjlBC8-3D6YdbuhYkxIzlZ7epGqiyfZ0CAK0N2TpF--NUFA"
Execution time: 761ms
Token usage: {"cached_input_tokens":0,"completion_tokens":13,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":36}
Context window: 128000 tokens

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....

✓ WebSocket chat streaming example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.96s
     Running `target/debug/examples/client_websocket_subscribe`
✓ Authentication successful

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_rs' ===
✓ Subscribed (subscription_id: sub_eb4365756cf84f25b147a70e3537006b)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: NGpdkWp8v4HEtvqbwG0XNJ9Js3jSlPI6oiOF6pInHc4oeSCzE1xASdHCJUPPlCMQIpRbs4ijeYWpu8-7pDFbjg

  📡 Notification received:
     Event:      "insert"
     Collection: "ws_subscribe_example_rs"
     Record IDs: ["NGpdkWp8v4HEtvqbwG0XNJ9Js3jSlPI6oiOF6pInHc4oeSCzE1xASdHCJUPPlCMQIpRbs4ijeYWpu8-7pDFbjg"]
     Timestamp:  "2026-11-29T16:17:40.677503+00:00"

Inserting record 2...
✓ Inserted: RpgA_qUpTmO2jowwIubbgE72dgWoynOvOwdX4GGR-BKvM7lnb46VOlWDepiup0zl0F77j5PtrPqQzWagKEZqZA

  📡 Notification received:
     Event:      "insert"
     Record IDs: ["RpgA_qUpTmO2jowwIubbgE72dgWoynOvOwdX4GGR-BKvM7lnb46VOlWDepiup0zl0F77j5PtrPqQzWagKEZqZA"]

=== Unsubscribing ===
✓ Unsubscribed

=== Cleanup ===
✓ Deleted collection 'ws_subscribe_example_rs'

✓ WebSocket subscription example completed successfully
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.29s
     Running `target/debug/examples/client_websocket_ttl`
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: Some(String("bpL3HcFDkhZypceGLzxSnzRcY4eXhljoVWdBRu_FdsZ6kXDEp48hfIJ_livnOxb666Y8kBi6sgXDL1ZIJf81zQ"))

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 4 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket TTL example completed successfully

💡 Note: Documents with TTL will automatically expire after the specified duration
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.99s
     Running `target/debug/examples/bypass_ripple_example`
=== Bypass Ripple Example ===

1. Basic insert (ripple enabled):
   Inserted with ripple: Record({"id": String("WUVoy3B4cJpWTAz4d9TXVdXrsbQ2RS_gKHUEqFsHNT_lxnnX4Jg6_D8paduZt6KuOzwDntDIJYOsrkbMg-aGBA")})

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: Record({"id": String("e8qjZG_2_nNACiCsjb_mcFFs0MncqoYtYo2nPK9kUrAeGWmCEwrSY12c6r4g7oqAcZV-EruQeT0H6WJFhwp5Qw")})

3. Update with bypass_ripple:
   Updated with bypass_ripple: Record({"id": String("WUVoy3B4cJpWTAz4d9TXVdXrsbQ2RS_gKHUEqFsHNT_lxnnX4Jg6_D8paduZt6KuOzwDntDIJYOsrkbMg-aGBA"), "name": Object({"type": String("String"), "value": String("Product 1")}), "price": Object({"type": String("Integer"), "value": Integer(150)})})

4. Delete with bypass_ripple:
   Deleted with bypass_ripple

5. Batch insert with bypass_ripple:
   Batch inserted with bypass_ripple: 2 records

6. Upsert with bypass_ripple:
   Upserted with bypass_ripple: Record({"id": String("custom-id")})

✅ All bypass_ripple operations completed successfully!
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.01s
     Running `target/debug/examples/projection_example`
Client created

Setting up test data...
Inserted 4 test users

Example 1: Select specific fields (id, name, email only)
  Found 3 active users
  Fields returned: ["email", "name", "id"]

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: ["age", "status", "user_role", "id", "created_at", "name", "bio", "email", "avatar_url"]

Example 3: Complex query with projection (active users, ages 18-65)
  Found 3 active users (ages 18-65)

Example 4: Query inactive users with profile fields
  Found 1 inactive users

Example 5: Compare full vs projected data
  Full query:
    - 12 fields per record
    - Fields: ["status", "password", "age", "id", "user_role", "name", "api_key", "bio", "created_at", "avatar_url", "secret_token", "email"]
  Projected query:
    - 3 fields per record
    - Fields: ["email", "id", "name"]
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
✅ All Rust integration tests complete!
🐍 Building Python client package...
🔧 Ensuring maturin is available in .venv...
🔨 Building wheel...
🍹 Building a mixed python/rust project
🐍 Found CPython 3.15 at /Users/tek/.local/bin/python3
🔗 Found pyo3 bindings with abi3-py3.8 support
💻 Using `MACOSX_DEPLOYMENT_TARGET=11.0` for aarch64-apple-darwin by default
    Finished `release` profile [optimized] target(s) in 0.18s
📦 Built wheel for abi3 Python ≥ 3.8 to ekoDB/ekodb-client/ekodb-client-py/target/wheels/ekodb_client-0.35.0-cp38-abi3-macosx_11_0_arm64.whl
📦 Installing Python wheel into .venv...
Processing ./ekodb-client-py/target/wheels/ekodb_client-0.35.0-cp38-abi3-macosx_11_0_arm64.whl
Installing collected packages: ekodb-client
  Attempting uninstall: ekodb-client
    Found existing installation: ekodb_client 0.35.0
    Uninstalling ekodb_client-0.35.0:
      Successfully uninstalled ekodb_client-0.35.0
Successfully installed ekodb-client-0.35.0
🧪 Ensuring test dependencies (pytest) in .venv...
✅ Python client package built and installed!
📦 Ensuring Python example dependencies in .venv...
🧪 Running Python examples (direct HTTP/WebSocket)...
=== Simple CRUD Operations (Direct HTTP) ===

✓ Authentication successful

=== Insert Document ===
Inserted: {'id': 'rXd10p68_PqcHNr6P28xOj86yTlDFpE5XahEkjI32zW9jqbKsxmymHfYwaiJztARrbACwqKHlnCa_F4-mtdHXw'}

=== Find by ID ===
Found: {'value': {'value': 42, 'type': 'Integer'}, 'id': 'rXd10p68_PqcHNr6P28xOj86yTlDFpE5XahEkjI32zW9jqbKsxmymHfYwaiJztARrbACwqKHlnCa_F4-mtdHXw', 'name': {'type': 'String', 'value': 'Test Record'}, 'active': {'value': True, 'type': 'Boolean'}}

=== Find with Query ===
Found documents: [{'value': {'value': 42, 'type': 'Integer'}, 'active': {'value': True, 'type': 'Boolean'}, 'id': 'rXd10p68_PqcHNr6P28xOj86yTlDFpE5XahEkjI32zW9jqbKsxmymHfYwaiJztARrbACwqKHlnCa_F4-mtdHXw', 'name': {'type': 'String', 'value': 'Test Record'}}]

=== Update Document ===
Updated: {'active': {'type': 'Boolean', 'value': True}, 'id': 'rXd10p68_PqcHNr6P28xOj86yTlDFpE5XahEkjI32zW9jqbKsxmymHfYwaiJztARrbACwqKHlnCa_F4-mtdHXw', 'name': {'type': 'String', 'value': 'Updated Record'}, 'value': {'type': 'Integer', 'value': 100}}

=== Delete Document ===
Deleted document

✓ All CRUD operations completed successfully
=== Simple WebSocket Operations (Direct API) ===

✓ Authentication successful

=== Inserting Test Data ===
✓ Inserted test record: 6wNaatbDSxrYHQhAw0tj8o37-8BluS0rcXiEQh-edCoLF-yPRJFPMrdtEOLeFnu3YRRUEnUUdqI6sBPfxS3vrg

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
Response: {
  "type": "Success",
  "payload": {
    "data": [
      {
        "name": {
          "type": "String",
          "value": "WebSocket Test Record"
        },
        "active": {
          "value": true,
          "type": "Boolean"
        },
        "id": "6wNaatbDSxrYHQhAw0tj8o37-8BluS0rcXiEQh-edCoLF-yPRJFPMrdtEOLeFnu3YRRUEnUUdqI6sBPfxS3vrg",
        "value": {
          "value": 42,
          "type": "Integer"
        }
      }
    ]
  },
  "messageId": "516349134"
}
✓ Retrieved 1 record via WebSocket

✓ WebSocket example completed successfully
🚀 ekoDB Functions Example (Python/HTTP)

✓ Authentication successful

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function with Filter

✅ Function saved: LKSqWLJdOO7ksRu_K-p3A4b-24spupzxe2MklhjVsEmtdbCl33in5tsqoNe-s_5pjNKynKz8hRjcbfancrFY4Q
📊 Found 5 active users

📝 Example 2: Parameterized Pagination with Limit/Skip

✅ Function saved: cwFVua0fnUSNrQHpxMvaGEU1Q_LW9ERjtdYWLtqpZRUb7TTEKHubOlYr5pYNzWQp9FhncPxdyvJ3fYthejFCkw
📊 Page 1: Found 3 users (limit=3, skip=0)

📊 Page 2: Found 2 users (limit=3, skip=3)

📝 Example 3: Multi-Stage Pipeline (Query → Group → Calculate)

✅ Function saved: 8hPAyCVwR1AjtkZ8Ob4y2ly27AOtea4wmsGAvwlqQaUWanmW3Z1ScEyIOBhdLtT56jy5hJIhF1siz90c-7uVFA
📊 Pipeline Results: Filtered (age>20) → Grouped by status → 2 groups
   {'status': {'type': 'String', 'value': 'inactive'}, 'avg_score': {'type': 'Float', 'value': 50.0}, 'count': {'type': 'Integer', 'value': 5}, 'max_score': {'type': 'Integer', 'value': 90}}
   {'count': {'type': 'Integer', 'value': 5}, 'max_score': {'value': 100, 'type': 'Integer'}, 'status': {'type': 'String', 'value': 'active'}, 'avg_score': {'type': 'Float', 'value': 60.0}}

📝 Example 4: Function Management

📋 Total scripts: 3
🔍 Retrieved script: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE operations require the encrypted ID
ℹ️  Only CALL can use either ID or label

✅ All examples completed!
=== Batch Operations (Direct HTTP) ===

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
=== Key-Value Operations (Direct HTTP) ===

✓ Authentication successful

=== KV Set ===
✓ Set key: session:user123

=== KV Get ===
Retrieved value: {'type': 'Object', 'value': {'userId': 123, 'username': 'john_doe'}}

=== Set Multiple Keys ===
✓ Set 3 keys

=== Get Multiple Keys ===
kv_operations:direct:py:cache:product:1: {'type': 'Object', 'value': {'name': 'Product 1', 'price': 29.99}}
kv_operations:direct:py:cache:product:2: {'value': {'price': 39.989999999999995, 'name': 'Product 2'}, 'type': 'Object'}
kv_operations:direct:py:cache:product:3: {'value': {'name': 'Product 3', 'price': 49.989999999999995}, 'type': 'Object'}

=== KV Delete ===
✓ Deleted key: session:user123
✓ Verified: Key successfully deleted (not found)

=== Delete Multiple Keys ===
✓ Deleted 3 keys

✓ All KV operations completed successfully
=== Collection Management (Direct HTTP) ===

✓ Authentication successful

=== Create Collection (via insert) ===
Collection created with first record: AT47i6hsIe12ujDO4DYgrauE0gCRPs5K9PT1HaQeiZ-f4I-dx6YBr6c2sj5-9GugjP4KC7PbfRU5oV5ZtDhoqw

=== List Collections ===
Total collections: 12
Sample collections: ['chat_tasks__ek0_testing', 'schedules__ek0_testing', 'chat_agent_configs__ek0_testing', 'agent_function_versions__ek0_testing', 'chat_goals__ek0_testing']

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: False

✓ All collection management operations completed successfully
✓ Authentication successful

📋 Getting original configuration...
   Original durable_operations: True


============================================================
🔥 TEST 1: Original Config (durable=True)
============================================================

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: BGU0FAxCm5x9tnyarsLDPSNyV9oebn0AAjCEiZUqi5P-Rh0iOD70cR8HE7b8SzlvBi0CryRkeiEx0fHftYSIEg
Created Bob: $500 - ID: W5iXdbsFtaKQCwRz2pYqLkvux46zmgWtrBuebGvRwy0s8g_FTytWMAO4rLKz5ARCtVx0O4C13N5yZ9VZBlA3yQ

=== Example 1: Begin Transaction ===
Transaction ID: 3962bc16-e867-4dc4-b002-aa4a0f03efaf

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: ${'type': 'Integer', 'value': 800}
Bob: ${'value': 700, 'type': 'Integer'}

=== Example 5: Rollback ===
New transaction: b8aac932-1e69-4721-9466-8d547e678f91
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: ${'type': 'Integer', 'value': 700}

=== Cleanup ===
✓ All transaction examples completed
=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: NkznYcRy_YdhpnUtIa8ago6EsELFqiFCtWCEPIPWLSequFueDSr_rHPnQc97GgfEbvk0TWv9fg68-8Rly0ONkw
Created Bob: $500 - ID: lR2R-p6tzTOdCLnr2Y1WWC1fLCzaAUCASp1UvBNE8gtcbPByGNxBz09hysLfY-qPM8cyuKW5C5jnydbXcRAaFw

=== Example 1: Begin Transaction ===
Transaction ID: a06c8b5b-c2ee-46df-9d5d-27eb45b81292

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: ${'value': 800, 'type': 'Integer'}
Bob: ${'value': 700, 'type': 'Integer'}

=== Cleanup ===
✓ Deleted test accounts


🔄 Switching to NON-DURABLE mode...
   ✓ Config updated: durable_operations=false


============================================================
🔥 TEST 2: Non-Durable Mode (durable=false)
============================================================

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: H7iOgUo6UHa7vj4M3mk3BTnxVABcNDXGEwXkQi7fki5gGja868RqhtwKpWie_OQyP2Z919YM5JqRRUHiD7rh9w
Created Bob: $500 - ID: _tUG6H7wCiGdmiysFFvVGuxWmC_wb5IfoSTQ2Wb074v1n78tkdzcB2UPYeDlgz2kqt5RkocIU3UmkyG7UgMGjg

=== Example 1: Begin Transaction ===
Transaction ID: 831504cf-568e-49d0-ac0a-ad248eb7dbd5

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: ${'value': 800, 'type': 'Integer'}
Bob: ${'value': 700, 'type': 'Integer'}

=== Example 5: Rollback ===
New transaction: 448b1895-75fe-4e25-bf80-8cb80808ceb3
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: ${'type': 'Integer', 'value': 700}

=== Cleanup ===
✓ All transaction examples completed
=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: jvmChpfvQvo5MWTeDvd8brROErL6fAmRtEjL0M-3AQCNPYIDf4fe8pff-dwcqFAosjF9PGiko-wE679H0ZZAFA
Created Bob: $500 - ID: uYc4mDOKq5qku1UIdfsXB7MDCvoimm7z55QAxKSnnuR8WhdIz3F1iY5Y5SqRKaFbrdy1K3qDckvvuYKCEtErRA

=== Example 1: Begin Transaction ===
Transaction ID: 15b3ad3b-df24-44b0-825b-9cf64a45d680

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: ${'value': 800, 'type': 'Integer'}
Bob: ${'value': 700, 'type': 'Integer'}

=== Cleanup ===
✓ Deleted test accounts


🔄 Switching to DURABLE mode...
   ✓ Config updated: durable_operations=true


============================================================
🔥 TEST 3: Durable Mode (durable=true)
============================================================

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: KTWncLuRuxP5WnGZn4ugvkA7C2ZCCCs6IFWkj64r1yXt0XEx81BRcSExX7FZck1VQ2kY_fDJBgzzkQOAtRWFmQ
Created Bob: $500 - ID: k-xV2b1Vhz5NwsgWj6bfhLaFVH3RQf_MpCPxPP-fFx1b9VVbQSgobF1ACf7lfdC-BN5sA5mL1Tpb4gJ0EMN9bA

=== Example 1: Begin Transaction ===
Transaction ID: f488642e-6805-4735-81e0-9ee587fa504b

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: ${'value': 800, 'type': 'Integer'}
Bob: ${'value': 700, 'type': 'Integer'}

=== Example 5: Rollback ===
New transaction: c41e21b1-f824-441a-82d8-edd473f30edf
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: ${'type': 'Integer', 'value': 700}

=== Cleanup ===
✓ All transaction examples completed
=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: wAbqIA4x9LMyZatFvaHoUguCNsH9l9uddvur075FCX_NiR5DsTHjMwE1qCYw1iXTWrr-a2uwAQ52E00sBnS1ZA
Created Bob: $500 - ID: vNuNap2SWstwTaCwT8ct1uvsqnelP9Ov0_iJt_D5pf2W_sCxgC7kVDHbtoKHwhzTRwdz1Ig2DlxJxboz84-1Ow

=== Example 1: Begin Transaction ===
Transaction ID: 6358705f-0e6e-4b51-9748-f4b7e84cfd71

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: ${'value': 800, 'type': 'Integer'}
Bob: ${'value': 700, 'type': 'Integer'}

=== Cleanup ===
✓ Deleted test accounts


🔄 Restoring original configuration...
   ✓ Config restored: durable_operations=True


============================================================
✅ ALL TESTS PASSED - Transactions successful
============================================================

🚀 ekoDB Complete CRUD Functions Example
============================================================
Demonstrates:
  • Insert + Verify (using Query)
  • Query + Update Status + Verify
  • Query + Update Credits + Verify
  • Query Before Delete + Delete + Verify Gone

Each function shows Functions chaining with proper verification
============================================================

============================================================
🧹 Cleanup
============================================================
   ✅ Deleted collection: crud_functions_users_py
============================================================
📝 function 1: Insert + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: dhTS1XZan6ch8qEr4-b3L0EHmPxqc6YCRID-2jM5uZy2XZNpfPfJlGvPa-BU9joFYjxtzeLFKq2BfsMjZbobiA

2️⃣ Calling function (Insert + Verify)...
   ✅ function executed: 2 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 User ID: SJArV2yEDhDNF64ybNF3EB8S-lN5MKx0Q0lmFvGxey-qBNEA7C8mErNHKrhaJvWBh9SKMUC7VVwxvPvBKIZHvw
   📋 Name: {'type': 'String', 'value': 'Alice Smith'}
   📋 Email: {'type': 'String', 'value': 'alice@example.com'}
   📋 Status: {'type': 'String', 'value': 'pending'}
   📋 Credits: {'type': 'Integer', 'value': 0}

============================================================
📝 function 2: Query + Update + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: EYFD-WC32Gc3OZO4oP7yqMwTi31IfCO_dW2ph59w-omV27JskRYTmN8VwFL5y78XBMfx_HFCKMh6PUnbQ_6m4Q

2️⃣ Calling function (Query + Update + Verify)...
   ✅ function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Status updated to: {'type': 'String', 'value': 'active'}
   📋 Name: {'type': 'String', 'value': 'Alice Smith'}

============================================================
📝 function 3: Query + Update Credits + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: -JYUaAnGdwoGRU0XYxvJMYQUeoQaNcEZoRnlj9U_Tq5KcR4VEFvUW35v5t3ti2XgwBre2srI98tGQIgKfOLvGw

2️⃣ Calling function (Query + Update Credits + Verify)...
   ✅ function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Credits updated to: {'value': 100, 'type': 'Integer'}
   📋 Status: {'value': 'active', 'type': 'String'}
   📋 Name: {'value': 'Alice Smith', 'type': 'String'}

============================================================
📝 function 4: Query Before Delete + Delete + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: 4REjNN9oGNKJXfcQGvRBwcB7cxn3uQ8u7Le3aslzz004Oqb7V9tbQncln6ine_ayhgWAjlyelvT03WLokJDCmw

2️⃣ Calling function (Query + Delete + Verify)...
   ✅ function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   📊 Before delete: Record existed (verified by first Query)
   ✅ After delete: Record successfully deleted (Query returned 0 records)

============================================================
🧹 Cleanup
============================================================
   ✅ Deleted script: dhTS1XZan6ch8qEr4-b3...
   ✅ Deleted script: EYFD-WC32Gc3OZO4oP7y...
   ✅ Deleted script: -JYUaAnGdwoGRU0XYxvJ...
   ✅ Deleted script: 4REjNN9oGNKJXfcQGvRB...
   ✅ Deleted collection: crud_functions_users_py

============================================================
✅ Complete CRUD Functions Example Finished!
============================================================

💡 Key Takeaways:
   ✅ Functions chain Functions together
   ✅ Each function demonstrates operation + verification
   ✅ Parameters make functions reusable
   ✅ Verification is built into the function itself
   ✅ Complete CRUD lifecycle in 4 focused functions
╔════════════════════════════════════════════════════════╗
║     TTL EXPIRATION VERIFICATION TEST                   ║
╚════════════════════════════════════════════════════════╝

This test verifies that document TTL expiration works correctly.
We will insert documents with short TTL and verify they expire.

✓ Client connected

═══════════════════════════════════════════════════════════
TEST 1: Document TTL Expiration
═══════════════════════════════════════════════════════════

[Step 1] Insert document with 3 second TTL
  Input: {name: 'TTL Test', value: 'should expire'}
  TTL: 3s
  Output: Document ID = t3YcM4JD3tMEUXoO6qta30mBncFCLQhe6Z9qTg4afpxtXkEFMjj4VuWo3ta3Xl5FWIL7HdLiiS5gE_vS-9X70g
  ✓ PASS: Document inserted

[Step 2] Verify document exists immediately
  Input: find_by_id(t3YcM4JD3tMEUXoO6qta30mBncFCLQhe6Z9qTg4afpxtXkEFMjj4VuWo3ta3Xl5FWIL7HdLiiS5gE_vS-9X70g)
  Output: Found document with name = TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Verify document has expired
  Input: find_by_id(t3YcM4JD3tMEUXoO6qta30mBncFCLQhe6Z9qTg4afpxtXkEFMjj4VuWo3ta3Xl5FWIL7HdLiiS5gE_vS-9X70g)
  Output: Error (expected) - Find failed: Record not found
  ✓ PASS: Document expired (not found error)

═══════════════════════════════════════════════════════════
CLEANUP
═══════════════════════════════════════════════════════════
✓ Deleted test collection

╔════════════════════════════════════════════════════════╗
║              ALL TTL TESTS PASSED ✓                    ║
╚════════════════════════════════════════════════════════╝

TTL expiration is working correctly:
  • Documents with TTL expire after the specified time
  • Documents without TTL persist indefinitely
  • Different TTL durations are handled correctly
╔════════════════════════════════════════════════════════╗
║   WEBSOCKET TTL EXPIRATION VERIFICATION TEST           ║
╚════════════════════════════════════════════════════════╝

This test verifies TTL expiration works via WebSocket connections.
We will use WebSocket to insert, query, and verify TTL expiration.

✓ Client connected

═══════════════════════════════════════════════════════════
TEST: WebSocket TTL Expiration
═══════════════════════════════════════════════════════════

[Step 1] Insert document with 3 second TTL
  Input: {name: 'WS TTL Test', value: 'should expire'}
  TTL: 3s
  Output: Document ID = jBHB6HxhSpxij7SHHcQ22kHhAObpE5lkwyPH05nXE6srogsOrqsZByN_kwm7QxIUQFXUhwRmaDAEfksGPMiTeQ
  ✓ PASS: Document inserted

[Step 2] Query to verify document exists
  Input: find_by_id(jBHB6HxhSpxij7SHHcQ22kHhAObpE5lkwyPH05nXE6srogsOrqsZByN_kwm7QxIUQFXUhwRmaDAEfksGPMiTeQ)
  Output: Found document with name = WS TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Query to verify document has expired
  Input: find_by_id(jBHB6HxhSpxij7SHHcQ22kHhAObpE5lkwyPH05nXE6srogsOrqsZByN_kwm7QxIUQFXUhwRmaDAEfksGPMiTeQ)
  Output: Error (expected) - Find failed: Record not found
  ✓ PASS: Document expired (not found error)

═══════════════════════════════════════════════════════════
CLEANUP
═══════════════════════════════════════════════════════════
✓ Deleted test collection

╔════════════════════════════════════════════════════════╗
║          WEBSOCKET TTL TEST PASSED ✓                   ║
╚════════════════════════════════════════════════════════╝

WebSocket TTL expiration is working correctly:
  • Documents with TTL inserted via client expire correctly
  • Queries correctly return None for expired documents

╔════════════════════════════════════════╗
║   ekoDB Python Examples Test Suite    ║
╚════════════════════════════════════════╝

=== Checking Server Connection ===
✓ Server is ready

=== Getting Authentication Token ===
✓ Authentication successful

=== Running 10 Examples ===

=== Running simple_crud.py ===
✓ simple_crud.py completed successfully

=== Running simple_websocket.py ===
✓ simple_websocket.py completed successfully

=== Running http_functions.py ===
✓ http_functions.py completed successfully

=== Running batch_operations.py ===
✓ batch_operations.py completed successfully

=== Running kv_operations.py ===
✓ kv_operations.py completed successfully

=== Running collection_management.py ===
✓ collection_management.py completed successfully

=== Running transactions.py ===
✓ transactions.py completed successfully

=== Running crud_functions.py ===
✓ crud_functions.py completed successfully

=== Running document_ttl.py ===
✓ document_ttl.py completed successfully

=== Running websocket_ttl.py ===
✓ websocket_ttl.py completed successfully

╔════════════════════════════════════════╗
║           Test Summary                 ║
╚════════════════════════════════════════╝
Total: 10
Passed: 10
Failed: 0
✅ Python direct examples complete!
Admin permissions read successfully
=== ekoDB Advanced CRUD Example (Python) ===

--- insert ---
Inserted: wWhu_AgcrJ3AsCKsD6ww-EkvZoTsMVIlx-jlw-9j80oY5lQVsCy-nsxiU0eLbSfjhuPBnYHI4rMiBcE542pyXw

--- update_with_action (increment) ---
After increment count by 5: {'score': {'value': 50.0, 'type': 'Float'}, 'id': 'wWhu_AgcrJ3AsCKsD6ww-EkvZoTsMVIlx-jlw-9j80oY5lQVsCy-nsxiU0eLbSfjhuPBnYHI4rMiBcE542pyXw', 'count': {'type': 'Integer', 'value': 15}, 'tags': {'type': 'Array', 'value': ['initial']}, 'name': {'type': 'String', 'value': 'Counter Record'}}

--- update_with_action (decrement) ---
After decrement score by 10: {'count': {'type': 'Integer', 'value': 15}, 'id': 'wWhu_AgcrJ3AsCKsD6ww-EkvZoTsMVIlx-jlw-9j80oY5lQVsCy-nsxiU0eLbSfjhuPBnYHI4rMiBcE542pyXw', 'tags': {'type': 'Array', 'value': ['initial']}, 'score': {'value': 40.0, 'type': 'Float'}, 'name': {'type': 'String', 'value': 'Counter Record'}}

--- update_with_action_sequence ---
After action sequence: {'id': 'wWhu_AgcrJ3AsCKsD6ww-EkvZoTsMVIlx-jlw-9j80oY5lQVsCy-nsxiU0eLbSfjhuPBnYHI4rMiBcE542pyXw', 'tags': {'value': ['initial', 'sequenced'], 'type': 'Array'}, 'name': {'type': 'String', 'value': 'Counter Record'}, 'score': {'type': 'Float', 'value': 40.0}, 'count': {'value': 115, 'type': 'Integer'}}

--- cleanup ---
Cleaned up collection

=== Advanced CRUD example completed ===
✓ Client created

=== Batch Insert ===
✓ Batch inserted 5 records
✓ Verified: Found 5 total records in collection

=== Batch Update ===
✓ Batch updated 3 records

=== Batch Delete ===
✓ Batch deleted 3 records

=== Cleanup ===
✓ Deleted collection

✓ All batch operations completed successfully
=== ekoDB Advanced Chat Features Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: g4NNsI-gooLiljn3xERI7yrGFi3VMnuD02TOksXXiWzt04qn2PNchabHJOs4htgMYxnPqwCSTCK4pZLRlVedcA

=== Sending Initial Message ===
✓ Message sent
  Response: The available product is **ekoDB**, described as a high-performance database product. Its listed price is **99**.

✓ Second message sent

Debug: Found 4 messages
Debug: First message keys: dict_keys(['context_snippets', 'llm_model', 'token_usage', 'llm_provider', 'updated_at', 'chat_id', 'id', 'created_at', 'author', 'content', 'role'])
Debug: First message role: {'type': 'String', 'value': 'assistant'}
=== Feature 1: Regenerate AI Response ===
✓ Message regenerated
  New response: ekoDB costs **99**.

=== Feature 2: Edit Message ===
✓ Message content updated

=== Feature 3: Mark Message as Forgotten ===
✓ Message marked as forgotten (excluded from LLM context)

✓ Message unmarked as forgotten

=== Feature 4: Merge Chat Sessions ===
✓ Created second session: FCul7Q4_stuT27v5e05ZZ9d7yRVwrhLZmQqRtR6S9XvfA48t49PySNGGj9QuyD5tVjY8VVvf-nw20Ffg0tQruQ
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: FCul7Q4_stuT27v5e05ZZ9d7yRVwrhLZmQqRtR6S9XvfA48t49PySNGGj9QuyD5tVjY8VVvf-nw20Ffg0tQruQ
✓ Deleted chat session: g4NNsI-gooLiljn3xERI7yrGFi3VMnuD02TOksXXiWzt04qn2PNchabHJOs4htgMYxnPqwCSTCK4pZLRlVedcA
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: BsR4_qtCzy-sjStvPMfossD9z39_mK4p-8Z4gHu85oOqiPs9Vu5C-cW2pTTrvORhgk62DdFf36VzJNCC4iwHGA

=== Sending Chat Message ===
Message ID: 7zfSWQf2P63ZxdROGuXr1StVFaPf5SaEcmlxaOvUQ9zZ-dDjCSI9dNq9PsEKBialAmkkns_UdpTiw4NPtv92jg

=== AI Response ===
- **ekoDB Pro** — 299
- **ekoDB** — 99
- **ekoDB Cloud** — 499

Prices are listed without a currency.

Execution Time: 962ms

=== Token Usage ===
Prompt tokens: 13715
Completion tokens: 40
Total tokens: 13755

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
=== ekoDB Chat Message Stream (SSE) Example (Python) ===

Created session: oopA-wXwcln7b5t4UWGjaiL3Y6dximanfLQkldUu3IZ7VcxFr-90gviicuwtwKOKXwrgw0MzphAYIoGLaw3hBg

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}**ekoDB** is a name used by database projects and services, so its exact meaning depends on where you encountered it. In general, it refers to a backend for storing and retrieving application data. Share a link or a bit of context and I can identify the specific ekoDB.

--- Stream complete ---
Message ID: uS4QTGrb4up_lN1BjXlpN-EAKIFWbEcXiUvizonrL3NUdjvhKq50XXVkKjQrIJeZOXXcKknB4qlFFwQno5B_Fw
Execution time: 7782ms
Context window: 128000 tokens

✓ Chat message stream example completed
✓ Client created

=== Get All Chat Models ===
OpenAI models: ['tts-1-hd-1106', 'gpt-realtime-mini', 'gpt-5.4', 'gpt-4o-transcribe-diarize', 'gpt-image-1-mini', 'gpt-image-1.5', 'gpt-5.1-2025-11-13', 'gpt-5.6-terra', 'text-embedding-3-small', 'gpt-audio-1.5', 'gpt-6-astra', 'gpt-6.1-terra', 'gpt-6.1-sol-healthcare', 'gpt-6.2-sol', 'gpt-4o-mini-transcribe-2025-12-15', 'gpt-5-2025-08-07', 'tts-1-1106', 'gpt-5.5-pro', 'gpt-5-pro-2025-10-06', 'chat-latest', 'gpt-5.2-pro-2025-12-11', 'gpt-4o-mini-transcribe-2025-03-20', 'gpt-audio-2025-08-28', 'gpt-5.4-pro-2026-03-05', 'gpt-realtime-translate', 'gpt-5.6-sol', 'gpt-5.5-pro-2026-04-23', 'gpt-6.2-astra', 'gpt-6.2-astra-healthcare', 'gpt-realtime-2.1-mini', 'tts-1', 'gpt-5-mini', 'omni-moderation-2024-09-26', 'gpt-5-mini-2025-08-07', 'gpt-realtime-2025-08-28', 'gpt-5.4-2026-03-05', 'gpt-live-transcribe', 'gpt-5-nano', 'gpt-5.6-luna', 'gpt-image-2.5-sunburst-2026-09-08', 'gpt-image-2.6-flare', 'gpt-5.4-mini-2026-03-17', 'gpt-image-2', 'gpt-5.4-pro', 'gpt-realtime-mini-2025-12-15', 'text-embedding-ada-002', 'gpt-4o-mini-tts', 'gpt-4o-2024-08-06', 'o3', 'gpt-realtime-2.1', 'gpt-4.1', 'gpt-5.5', 'text-embedding-3-large', 'gpt-6-sol', 'gpt-live-1.1', 'o3-2025-04-16', 'gpt-5.2-2025-12-11', 'chatgpt-image-latest', 'gpt-4.1-mini', 'gpt-4o-mini', 'gpt-image-2.5-sunburst', 'gpt-image-2.5-flare-2026-09-08', 'gpt-6-luna', 'gpt-6-astra-healthcare', 'gpt-5-nano-2025-08-07', 'gpt-audio-mini', 'gpt-4o-mini-tts-2025-03-20', 'gpt-5.2', 'gpt-4.1-mini-2025-04-14', 'gpt-4.1-2025-04-14', 'gpt-4o-mini-2024-07-18', 'gpt-5.4-nano-2026-03-17', 'gpt-4o-transcribe', 'gpt-image-2.5-flare', 'gpt-6.1-sol', 'gpt-6.2-sol-healthcare', 'gpt-4o-2024-11-20', 'omni-moderation-latest', 'gpt-realtime', 'tts-1-hd', 'gpt-realtime-1.5', 'gpt-realtime-2', 'gpt-5-search-api', 'gpt-5.5-2026-04-23', 'gpt-5.1', 'whisper-1', 'gpt-5.4-mini', 'gpt-5-pro', 'gpt-realtime-whisper', 'gpt-5.2-pro', 'gpt-live-1', 'gpt-image-2.6-sunburst', 'gpt-4o', 'gpt-4o-mini-tts-2025-12-15', 'gpt-image-2-2026-04-21', 'gpt-4o-mini-transcribe', 'gpt-audio', 'gpt-5.4-nano', 'gpt-5.3-codex', 'gpt-5', 'gpt-audio-mini-2025-12-15', 'gpt-transcribe', 'gpt-5-search-api-2025-10-14']
Anthropic models: ['claude-fable-5-2', 'claude-haiku-5-5', 'claude-sonnet-5-5', 'claude-opus-5-5', 'claude-fable-5-1', 'claude-opus-5', 'claude-sonnet-5', 'claude-fable-5', 'claude-opus-4-8', 'claude-opus-4-7', 'claude-sonnet-4-6', 'claude-opus-4-6', 'claude-opus-4-5-20251101', 'claude-haiku-4-5-20251001', 'claude-sonnet-4-5-20250929']
Perplexity models: []
Gemini models: []

=== Get OpenAI Models ===
OpenAI models: ['tts-1-hd-1106', 'gpt-realtime-mini', 'gpt-5.4', 'gpt-4o-transcribe-diarize', 'gpt-image-1-mini', 'gpt-image-1.5', 'gpt-5.1-2025-11-13', 'gpt-5.6-terra', 'text-embedding-3-small', 'gpt-audio-1.5', 'gpt-6-astra', 'gpt-6.1-terra', 'gpt-6.1-sol-healthcare', 'gpt-6.2-sol', 'gpt-4o-mini-transcribe-2025-12-15', 'gpt-5-2025-08-07', 'tts-1-1106', 'gpt-5.5-pro', 'gpt-5-pro-2025-10-06', 'chat-latest', 'gpt-5.2-pro-2025-12-11', 'gpt-4o-mini-transcribe-2025-03-20', 'gpt-audio-2025-08-28', 'gpt-5.4-pro-2026-03-05', 'gpt-realtime-translate', 'gpt-5.6-sol', 'gpt-5.5-pro-2026-04-23', 'gpt-6.2-astra', 'gpt-6.2-astra-healthcare', 'gpt-realtime-2.1-mini', 'tts-1', 'gpt-5-mini', 'omni-moderation-2024-09-26', 'gpt-5-mini-2025-08-07', 'gpt-realtime-2025-08-28', 'gpt-5.4-2026-03-05', 'gpt-live-transcribe', 'gpt-5-nano', 'gpt-5.6-luna', 'gpt-image-2.5-sunburst-2026-09-08', 'gpt-image-2.6-flare', 'gpt-5.4-mini-2026-03-17', 'gpt-image-2', 'gpt-5.4-pro', 'gpt-realtime-mini-2025-12-15', 'text-embedding-ada-002', 'gpt-4o-mini-tts', 'gpt-4o-2024-08-06', 'o3', 'gpt-realtime-2.1', 'gpt-4.1', 'gpt-5.5', 'text-embedding-3-large', 'gpt-6-sol', 'gpt-live-1.1', 'o3-2025-04-16', 'gpt-5.2-2025-12-11', 'chatgpt-image-latest', 'gpt-4.1-mini', 'gpt-4o-mini', 'gpt-image-2.5-sunburst', 'gpt-image-2.5-flare-2026-09-08', 'gpt-6-luna', 'gpt-6-astra-healthcare', 'gpt-5-nano-2025-08-07', 'gpt-audio-mini', 'gpt-4o-mini-tts-2025-03-20', 'gpt-5.2', 'gpt-4.1-mini-2025-04-14', 'gpt-4.1-2025-04-14', 'gpt-4o-mini-2024-07-18', 'gpt-5.4-nano-2026-03-17', 'gpt-4o-transcribe', 'gpt-image-2.5-flare', 'gpt-6.1-sol', 'gpt-6.2-sol-healthcare', 'gpt-4o-2024-11-20', 'omni-moderation-latest', 'gpt-realtime', 'tts-1-hd', 'gpt-realtime-1.5', 'gpt-realtime-2', 'gpt-5-search-api', 'gpt-5.5-2026-04-23', 'gpt-5.1', 'whisper-1', 'gpt-5.4-mini', 'gpt-5-pro', 'gpt-realtime-whisper', 'gpt-5.2-pro', 'gpt-live-1', 'gpt-image-2.6-sunburst', 'gpt-4o', 'gpt-4o-mini-tts-2025-12-15', 'gpt-image-2-2026-04-21', 'gpt-4o-mini-transcribe', 'gpt-audio', 'gpt-5.4-nano', 'gpt-5.3-codex', 'gpt-5', 'gpt-audio-mini-2025-12-15', 'gpt-transcribe', 'gpt-5-search-api-2025-10-14']

=== Get Anthropic Models ===
Anthropic models: ['claude-fable-5-2', 'claude-haiku-5-5', 'claude-sonnet-5-5', 'claude-opus-5-5', 'claude-fable-5-1', 'claude-opus-5', 'claude-sonnet-5', 'claude-fable-5', 'claude-opus-4-8', 'claude-opus-4-7', 'claude-sonnet-4-6', 'claude-opus-4-6', 'claude-opus-4-5-20251101', 'claude-haiku-4-5-20251001', 'claude-sonnet-4-5-20250929']

✓ Chat Models API example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: DSPhdZCkobB9-R84u-Q0qwEW14dLzeI9eFIqU8UzmaqZghh5GKFr1_j26rn1hGRnQ9BvTQsOOvFZMF3orT9deQ

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB** — a high-performance database product, priced at **$99**.

✓ Message 2 sent
  Response: The listed price is **99**.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: XxZhWsa1-vesBFP_md6X56iPsX-GErhcSHAbMpd6VO7c4e9VU3kxlqt7aB84_q2xYsvpe4B1Ob-zTo48AwQmsg
  Parent: DSPhdZCkobB9-R84u-Q0qwEW14dLzeI9eFIqU8UzmaqZghh5GKFr1_j26rn1hGRnQ9BvTQsOOvFZMF3orT9deQ

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: XxZhWsa1-vesBFP_md6X56iPsX-GErhcSHAbMpd6VO7c4e9VU3kxlqt7aB84_q2xYsvpe4B1Ob-zTo48AwQmsg (Untitled)
  Session 2: DSPhdZCkobB9-R84u-Q0qwEW14dLzeI9eFIqU8UzmaqZghh5GKFr1_j26rn1hGRnQ9BvTQsOOvFZMF3orT9deQ (Untitled)

=== Deleting Branch Session ===
✓ Deleted branch session: XxZhWsa1-vesBFP_md6X56iPsX-GErhcSHAbMpd6VO7c4e9VU3kxlqt7aB84_q2xYsvpe4B1Ob-zTo48AwQmsg

=== Cleanup ===
✓ Deleted sessions and collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: "h0fwpS-4SBE8SUosoPCNJUUEaljuR8tWeHqh0505qtQ6ArjQMczXqyQsZv1CLgKVW3Bh8TM2NHyTuSzLqWZWFw"

=== List Collections ===
Total collections: 12
Sample collections: ['chat_tasks__ek0_testing', 'schedules__ek0_testing', 'chat_agent_configs__ek0_testing', 'agent_function_versions__ek0_testing', 'chat_goals__ek0_testing']

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: False

✓ All collection management operations completed successfully
✓ Client created

=== Check Collection Exists (Before Creation) ===
Collection 'collection_utils_test_py' exists: False

=== Creating Test Documents ===
Created 5 test documents

=== Check Collection Exists (After Creation) ===
Collection 'collection_utils_test_py' exists: True

=== Count Documents ===
Document count in 'collection_utils_test_py': 5

=== Check Non-Existent Collection ===
Collection 'nonexistent_collection_xyz' exists: False

=== Cleanup ===
Deleted collection 'collection_utils_test_py'

✓ Collection Utilities example complete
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
=== ekoDB Convenience Methods Example ===

=== Native Dict Creation ===
✓ Created record with plain dict: {'id': 'ye6XOIsox5xYHb9TtgQKbkDg-aycvhSXmx8TnrJtVKxdId2F0k5VIcY6A7ObWpIlpWGfKTMIN1yjDeCQWPwBiA'}

=== Upsert Operation ===
✓ Upsert (update existing record): ye6XOIsox5xYHb9TtgQKbkDg-aycvhSXmx8TnrJtVKxdId2F0k5VIcY6A7ObWpIlpWGfKTMIN1yjDeCQWPwBiA
✓ Inserted second record: BOza4rVPACNPa0Cwr34D8ikjGiJG8f5TI_63zfDMw-sgb6VqZRE9jebpa6A2Npm8m0zoT5GA2qTA4lpdYfhXnQ
✓ Upsert (update second record): BOza4rVPACNPa0Cwr34D8ikjGiJG8f5TI_63zfDMw-sgb6VqZRE9jebpa6A2Npm8m0zoT5GA2qTA4lpdYfhXnQ

=== Find One Operation ===
✓ Found user by email: {'age': {'type': 'Integer', 'value': 29}, 'email': {'value': 'alice.j@newdomain.com', 'type': 'String'}, 'id': 'ye6XOIsox5xYHb9TtgQKbkDg-aycvhSXmx8TnrJtVKxdId2F0k5VIcY6A7ObWpIlpWGfKTMIN1yjDeCQWPwBiA', 'name': {'value': 'Alice Johnson', 'type': 'String'}, 'active': {'type': 'Boolean', 'value': True}}
✓ User not found (as expected)

=== Exists Check ===
✓ Record exists: True
✓ Fake record exists: False (should be False)

=== Pagination ===
✓ Inserted 25 records for pagination
✓ Page 1: 10 records (expected 10)
✓ Page 2: 10 records (expected 10)
✓ Page 3: 7 records (expected ~7)

=== Cleanup ===
✓ Deleted collection

✅ All convenience methods demonstrated successfully!
✓ Client created
✓ crypto_demo_hmac_py saved
✓ crypto_demo_aes_py saved
✓ crypto_demo_uuid_py saved
✓ crypto_demo_totp_py saved
✓ crypto_demo_encoding_py saved

Invoke them with:
  POST /api/functions/crypto_demo_hmac_py { "payload": "hi" }
  POST /api/functions/crypto_demo_aes_py { "plaintext": "secret" }
  POST /api/functions/crypto_demo_uuid_py
  POST /api/functions/crypto_demo_totp_py
  POST /api/functions/crypto_demo_encoding_py { "title": "Héllo World" }

✓ Cleaned up demo functions
=== Distinct Values Example ===

Inserting sample products...
Inserted 8 products

=== Distinct Categories (all products) ===
Found 3 distinct categories:
  - {'type': 'String', 'value': 'books'}
  - {'type': 'String', 'value': 'clothing'}
  - {'type': 'String', 'value': 'electronics'}

=== Distinct Statuses (all products) ===
Found 3 distinct statuses:
  - {'type': 'String', 'value': 'active'}
  - {'type': 'String', 'value': 'archived'}
  - {'type': 'String', 'value': 'discontinued'}

=== Distinct Statuses in Electronics ===
Found 2 distinct statuses for electronics:
  - {'type': 'String', 'value': 'active'}
  - {'type': 'String', 'value': 'discontinued'}

Cleanup done.
✓ Client created

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: ySK6BHY7Vvye3ZOirdHHl3l5bflzaBAlhtpuUsCU43fP_W3Jn3TzoJAn8RowFGtcYhvm8U4FSAwDdL_CvCxnpQ

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: Rop-GKx-cWoSjlt6W9qn1V0SZFCwuEsfYFwAM9-B2JOaJHFUujifOLuPTpI2rRzS7sU0thiHmUypn7zUAPbe9g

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
=== ekoDB as Edge Cache - Simple Example ===

Creating edge cache function...
✓ Edge cache script created: mFfVRZ8ZMUDofBvJuL_eLzF2Q9hG6UpW8isZHo81ltwDBfA4ZxbP-gVt14jNOyjsCYN5XURNPyS1iSH63y7Dxw

Call 1: Cache miss (fetches from API)
Response time: 153ms
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "current": {
            "interval": 900,
            "temperature_2m": 10.3,
            "time": "2026-11-29T16:15"
          },
          "current_units": {
            "interval": "seconds",
            "temperature_2m": "\u00b0C",
            "time": "iso8601"
          },
          "elevation": 32.0,
          "generationtime_ms": 0.032782554626464844,
          "latitude": 40.710335,
          "longitude": -73.99308,
          "timezone": "GMT",
          "timezone_abbreviation": "GMT",
          "utc_offset_seconds": 0
        }
      }
    }
  ],
  "stats": {
    "execution_time_ms": 0,
    "input_count": 0,
    "output_count": 1,
    "stage_stats": [],
    "stages_executed": 2
  }
}

Call 2: Cache hit (served from ekoDB)
Response time: 1ms (252.4x faster!)
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "current": {
            "interval": 900,
            "temperature_2m": 10.3,
            "time": "2026-11-29T16:15"
          },
          "current_units": {
            "interval": "seconds",
            "temperature_2m": "\u00b0C",
            "time": "iso8601"
          },
          "elevation": 32.0,
          "generationtime_ms": 0.032782554626464844,
          "latitude": 40.710335,
          "longitude": -73.99308,
          "timezone": "GMT",
          "timezone_abbreviation": "GMT",
          "utc_offset_seconds": 0
        }
      }
    }
  ],
  "stats": {
    "execution_time_ms": 0,
    "input_count": 0,
    "output_count": 1,
    "stage_stats": [],
    "stages_executed": 2
  }
}

=== The Magic ===
- Your DATABASE is your EDGE
- No Redis needed
- No CDN needed
- No cache invalidation logic needed (TTL handles it)
- With ripples: All nodes auto-sync cache
- One service: Database + Cache + Edge Functions

✓ Example complete!

=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user_py
✅ Saved composed function: get_user_wrapper_py (calls fetch_user_py + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"type": "String", "value": "User 1"}
   Department: {"type": "String", "value": "engineering"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user_py (uses KV)
✅ Saved SWR function using composition: swr_user_py

First call (cache miss - will fetch from API):
   ⏱️  Duration: 58.7ms
   📊 Records: 1
   📦 Data: {
      "value": {
            "type": "Object",
            "value": {
                  "address": {
                        "city": "Gwenborough",
                        "geo": {
                 ...

Second call (cache hit - from cache):
   ⏱️  Duration: 0.6ms
   📊 Records: 1
   📦 Data: {
      "value": {
            "type": "Object",
            "value": {
                  "address": {
                        "city": "Gwenborough",
                        "geo": {
                 ...
   🚀 Cache speedup: 92.9x faster!

📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user_py
✅ Level 2 function: fetch_slim_user_py (calls validate_user_py)
✅ Level 3 function: get_verified_user_py (calls fetch_slim_user_py)

📊 Result from 3-level nested composition:
   Records: 1
   Name: User 1
   Department: engineering

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow


✅ Cleanup complete
✅ All composition examples completed!
client_function_contract: ok
🚀 ekoDB Python Advanced Functions Example

📋 Setting up test data...
✅ Created 8 products

📝 Example 1: List All Products

✅ Function saved
📊 Found 8 products
⏱️  Execution time: 0ms

📝 Example 2: Group Products by Category

✅ Function saved
📊 Category breakdown:
   {'avg_price': {'type': 'Float', 'value': 367.0}, 'category': {'type': 'String', 'value': 'Electronics'}, 'count': {'type': 'Integer', 'value': 5}}
   {'avg_price': {'type': 'Float', 'value': 365.6666666666667}, 'category': {'type': 'String', 'value': 'Furniture'}, 'count': {'type': 'Integer', 'value': 3}}
⏱️  Execution time: 0ms

📝 Example 3: Count Total Products

✅ Function saved
📊 Total products: [{'total': {'type': 'Integer', 'value': 8}}]
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All advanced script examples finished!
🚀 ekoDB Python AI Functions Example

📋 Setting up test data...
✅ Created 2 articles

📝 Example 1: Simple Chat Completion

✅ Chat script saved
🤖 AI Response:
   Vector databases store and search numerical embeddings—representations of text, images, audio, or other data—so they’re useful when “similar in meaning” matters more than exact matches.

Key benefits include:

- **Semantic search:** Find relevant content even when the query uses different words.
- **Fast similarity search at scale:** Specialized indexes make nearest-neighbor searches practical across large collections.
- **Retrieval-augmented generation (RAG):** Retrieve relevant documents to give AI models useful context.
- **Multimodal search:** Compare items such as text and images in a shared embedding space.
- **Metadata filtering:** Combine similarity search with filters like date, category, or access permissions.
- **Purpose-built workflows:** Often simplify storing, updating, and querying embeddings compared with building the search layer from scratch.

They’re not a replacement for every database: traditional databases are generally better for exact lookups, transactions, and structured data. Many systems use both.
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
🚀 ekoDB Python Complete Functions Example

📋 Demonstrates: FindAll, Group, Count, Multi-stage Pipelines

📋 Setting up complete test data...
✅ Created 5 products

📝 Example 1: FindAll + Group (Simple Aggregation)

✅ Function saved: jyXqXMwN9JniOV8gd9-qDt2tsYH4AaVTY0gur194UyxKU1J_Ak9LiqHvBiP4v8V0Re8TXDD-SOxiKpmeZXac8w
📊 Found 2 product groups
   {'avg_price': {'type': 'Float', 'value': 575.6666666666666}, 'category': {'type': 'String', 'value': 'Electronics'}, 'count': {'type': 'Integer', 'value': 3}}
   {'avg_price': {'type': 'Float', 'value': 474.0}, 'category': {'type': 'String', 'value': 'Furniture'}, 'count': {'type': 'Integer', 'value': 2}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {'category': {'type': 'String', 'value': 'Electronics'}, 'count': {'type': 'Integer', 'value': 3}}
   {'category': {'type': 'String', 'value': 'Furniture'}, 'count': {'type': 'Integer', 'value': 2}}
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

✅ All complete script examples finished!

💡 This example demonstrates ekoDB's function system:
   ✅ FindAll operations
   ✅ Group aggregations (Count, Average)
   ✅ Multi-stage pipelines (FindAll → Group → Count)
   ✅ Parameter definitions
   ✅ Function management (save, call, delete)
🧹 Cleaning up...
✅ Cleanup complete

🚀 ekoDB Python CRUD Functions Example

📋 Setting up test data...
✅ Created 10 test users

📝 Example 1: List All Users

✅ Function saved
📊 Found 10 users
⏱️  Execution time: 0ms

📝 Example 2: Count Users by Status

✅ Function saved
📊 User counts by status:
   active: 7 users
   inactive: 3 users
⏱️  Execution time: 0ms

📝 Example 3: Average Score by Role

✅ Function saved
📊 Average score by role:
   {'avg_score': {'type': 'Float', 'value': 70.0}, 'count': {'type': 'Integer', 'value': 7}, 'role': {'type': 'String', 'value': 'user'}}
   {'avg_score': {'type': 'Float', 'value': 20.0}, 'count': {'type': 'Integer', 'value': 3}, 'role': {'type': 'String', 'value': 'admin'}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All CRUD script examples finished!
🚀 ekoDB Python KV Store & Wrapped Types Example

📋 Demonstrates:
   • Wrapped type field builders (UUID, Decimal, DateTime, etc.)
   • KV store operations (get, set, delete, exists, query)
   • Combined wrapped types + KV workflows

📝 Example 1: Inserting Records with Wrapped Types

✅ Inserted order: Y43Xeib_0l24FG56eGM-YhtxuHZPYUMU81I2SboAyUpyCNAUenaeDpUo7tQOGZ2Beg7zfeIP9BIumV3Tkp-fhA
✅ Inserted 2 products with wrapped types

📝 Example 2: Querying and Extracting Wrapped Types

📊 Found 2 products
   • Laptop Pro
   • Wireless Mouse

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {'value': '{"type":"Object","value":{"role":"admin","userId":"user_abc"}}'}
🔍 Key exists: True
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 5: Combined Wrapped Types + KV Usage

✅ Inserted order: IKSbVjeAlnpFQxIxldoJAXLff7Gd9gDB1WASrhHN7PQmCEH1C0CbyHqdL-tYgdzsyHva047ag18TIVyFPoJuSw
✅ Cached order status
📊 Quick status lookup: {'value': '{"type":"Object","value":{"status":"processing","updated_at":"2026-11-29T16:18:48.212913+00:00"}}'}

🧹 Cleaning up...
✅ Cleanup complete

✅ All KV & Wrapped Types examples completed!

💡 Key takeaways:
   ✅ Use field_* helpers for type-safe wrapped values
   ✅ field_decimal() preserves precision (no floating point errors)
   ✅ KV store is great for caching and quick lookups
   ✅ Combine KV caching with collection inserts for real workflows
🚀 ekoDB Python Search Functions Example

📋 Setting up test data...
✅ Inserted 5 documents

📝 Example 1: List All Documents

✅ Function saved
📊 Found 5 documents
   1. Vector Databases Explained (Database)
   2. Getting Started with ekoDB (Database)
   3. Introduction to Machine Learning (AI)
   4. Database Design Principles (Database)
   5. Natural Language Processing (AI)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   {'category': {'type': 'String', 'value': 'Database'}, 'count': {'type': 'Integer', 'value': 3}}
   {'category': {'type': 'String', 'value': 'AI'}, 'count': {'type': 'Integer', 'value': 2}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search script examples finished!
🚀 ekoDB Functions Example (Python)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

✅ Function saved: h_4Np0eWvoRwOKGL9fIaAoyx6QiaQMDcN3SV2tkFjIIe0Eo0GA9ITRBpDDBiO8B4ceUPzLCwKlIF6vr9nfqMkQ
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: iuMhMUcluyqiYGCemKVsl27COUNSfAsBXy7uhGkisxbbDdNat9Bn2YQzcQ12hfNIpFRHAP5uTcUpnHPD4QFmww
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: bDuZ-pJQ78g5aqeh9CiG5BbZMZSmeDoF6vsV8ZVvYMw4z6uB7nEBb_Ihfi1S4LEKCNiOtaxVHPM2-IxEUST8Rg
📊 Statistics: 2 groups
   {'avg_score': {'type': 'Float', 'value': 50.0}, 'count': {'type': 'Integer', 'value': 5}, 'status': {'type': 'String', 'value': 'inactive'}}

   {'avg_score': {'type': 'Float', 'value': 60.0}, 'count': {'type': 'Integer', 'value': 5}, 'status': {'type': 'String', 'value': 'active'}}

📝 Example 4: Function Management

📋 Total functions: 3
🔍 Retrieved function: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.

✅ All examples completed!
=== ekoDB Goal Template CRUD Example (Python) ===

--- Creating goal template ---
Created template: Data Migration (id: 1FMkc-OOvBT_kseqdzlT0pXwMQLeLQ3Q6PMGVjbz2SzuGARmxGyEjkSYniR8GeONSKA4RWFDhnPH_7EpXvZ7tQ)

--- Listing templates ---
Templates: {'count': 1, 'items': [{'description': {'type': 'String', 'value': 'Template for migrating data between schemas'}, 'id': '1FMkc-OOvBT_kseqdzlT0pXwMQLeLQ3Q6PMGVjbz2SzuGARmxGyEjkSYniR8GeONSKA4RWFDhnPH_7EpXvZ7tQ', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'steps': {'type': 'Array', 'value': [{'description': 'Analyze source schema'}, {'description': 'Create target schema'}, {'description': 'Migrate records'}, {'description': 'Validate results'}]}, 'title': {'type': 'String', 'value': 'Data Migration'}}], 'total': 1}

--- Getting template ---
Fetched: {'type': 'String', 'value': 'Data Migration'}

--- Updating template ---
Updated description: {'type': 'String', 'value': 'Updated: comprehensive data migration workflow'}

--- Deleting template ---
Template deleted successfully

✓ Goal template CRUD example completed
=== ekoDB Goals / Tasks / Agents Integration Example (Python) ===

--- goal_create ---
Created goal: Deploy v3 (id: _ceqirQNbHNcutMkBlpRJcEOi8-zDjRfQIRL8655WCy10QkxV0noMyi1mwIr_fl309WuhgOG1_EFl4XJnRmHbg)

--- goal_list ---
Goals: {'count': 1, 'goals': [{'created_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.842762+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production'}, 'id': '_ceqirQNbHNcutMkBlpRJcEOi8-zDjRfQIRL8655WCy10QkxV0noMyi1mwIr_fl309WuhgOG1_EFl4XJnRmHbg', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'pending'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","status":"pending"},{"description":"Run migrations","status":"pending"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.842762+00:00'}}], 'total': 1}

--- goal_get ---
Fetched: {'type': 'String', 'value': 'Deploy v3'}

--- goal_update ---
Updated description: {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}

--- goal_search ---
Search results: {'count': 1, 'items': [{'_score': 13.2, 'created_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.842762+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}, 'id': '_ceqirQNbHNcutMkBlpRJcEOi8-zDjRfQIRL8655WCy10QkxV0noMyi1mwIr_fl309WuhgOG1_EFl4XJnRmHbg', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'pending'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","status":"pending"},{"description":"Run migrations","status":"pending"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.848027+00:00'}}]}

--- goal_step_start (step 0) ---
Step 0 started: {'created_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.842762+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}, 'id': '_ceqirQNbHNcutMkBlpRJcEOi8-zDjRfQIRL8655WCy10QkxV0noMyi1mwIr_fl309WuhgOG1_EFl4XJnRmHbg', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'in_progress'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","status":"InProgress"},{"description":"Run migrations","status":"pending"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.852752+00:00'}}

--- goal_step_complete (step 0) ---
Step 0 completed: {'created_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.842762+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}, 'id': '_ceqirQNbHNcutMkBlpRJcEOi8-zDjRfQIRL8655WCy10QkxV0noMyi1mwIr_fl309WuhgOG1_EFl4XJnRmHbg', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'in_progress'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","result":"Docker image built: sha256:abc123","status":"Completed"},{"description":"Run migrations","status":"pending"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.856879+00:00'}}

--- goal_step_fail (step 1) ---
Step 1 failed: {'created_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.842762+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}, 'id': '_ceqirQNbHNcutMkBlpRJcEOi8-zDjRfQIRL8655WCy10QkxV0noMyi1mwIr_fl309WuhgOG1_EFl4XJnRmHbg', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'in_progress'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","result":"Docker image built: sha256:abc123","status":"Completed"},{"description":"Run migrations","error":"Migration failed: column already exists","status":"Failed"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.860987+00:00'}}

--- goal_complete ---
Goal completed: {'type': 'String', 'value': 'pending_review'}

--- goal_approve ---
Goal approved: {'type': 'String', 'value': 'in_progress'}

--- goal_reject ---
Goal rejected: {'type': 'String', 'value': 'failed'}

--- task_create ---
Created task: Nightly Backup (id: FE-sMPV6LizlZA7FrEmH7M97bR6OhjeNy4H0EYziD7xZ-JwV5hBcc1XWls_b1fPTf-97T0-6CJxybAT4GkHanQ)

--- task_list ---
Tasks: {'count': 1, 'items': [{'cron': {'type': 'String', 'value': '0 2 * * *'}, 'description': {'type': 'String', 'value': 'Backup all databases nightly'}, 'id': 'FE-sMPV6LizlZA7FrEmH7M97bR6OhjeNy4H0EYziD7xZ-JwV5hBcc1XWls_b1fPTf-97T0-6CJxybAT4GkHanQ', 'max_consecutive_failures': {'type': 'Integer', 'value': 3}, 'name': {'type': 'String', 'value': 'Nightly Backup'}, 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}}], 'total': 1}

--- task_get ---
Fetched: {'type': 'String', 'value': 'Nightly Backup'}

--- task_start ---
Task started: {'type': 'String', 'value': 'running'}

--- task_succeed ---
Task succeeded: {'consecutive_failures': {'type': 'Integer', 'value': 0}, 'cron': {'type': 'String', 'value': '0 2 * * *'}, 'description': {'type': 'String', 'value': 'Backup all databases nightly'}, 'id': 'FE-sMPV6LizlZA7FrEmH7M97bR6OhjeNy4H0EYziD7xZ-JwV5hBcc1XWls_b1fPTf-97T0-6CJxybAT4GkHanQ', 'last_error': {'type': 'Null', 'value': None}, 'last_run': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.899955+00:00'}, 'max_consecutive_failures': {'type': 'Integer', 'value': 3}, 'name': {'type': 'String', 'value': 'Nightly Backup'}, 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'run_count': {'type': 'Integer', 'value': 1}, 'status': {'type': 'String', 'value': 'active'}, 'updated_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.899955+00:00'}}

--- task_pause ---
Task paused: {'type': 'String', 'value': 'paused'}

--- task_resume ---
Task resumed: {'type': 'String', 'value': 'active'}

--- task_fail ---
Task failed: {'consecutive_failures': {'type': 'Integer', 'value': 1}, 'cron': {'type': 'String', 'value': '0 2 * * *'}, 'description': {'type': 'String', 'value': 'Backup all databases nightly'}, 'id': 'FE-sMPV6LizlZA7FrEmH7M97bR6OhjeNy4H0EYziD7xZ-JwV5hBcc1XWls_b1fPTf-97T0-6CJxybAT4GkHanQ', 'last_error': {'type': 'String', 'value': 'Disk full'}, 'last_run': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.929378+00:00'}, 'max_consecutive_failures': {'type': 'Integer', 'value': 3}, 'name': {'type': 'String', 'value': 'Nightly Backup'}, 'next_run': {'type': 'String', 'value': '2026-03-22T02:00:00Z'}, 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'run_count': {'type': 'Integer', 'value': 1}, 'status': {'type': 'String', 'value': 'active'}, 'updated_at': {'type': 'DateTime', 'value': '2026-11-29T16:18:48.929378+00:00'}}

--- task_due ---
Due tasks: {'count': 0, 'items': []}

--- task_delete ---
Task deleted

--- agent_create ---
Created agent: CodeReviewer (id: O7KT-SrS4Yk3nNo_u4vBr2Mrwk7z5Od1_eE8m41OInN1UsDfFv8V4FOVZIjTLz4SQ_jvHVyzG9bzlAfiJNXRWA)

--- agent_list ---
Agents: {'count': 1, 'items': [{'deployment_id': {'type': 'String', 'value': 'deploy_test'}, 'id': 'O7KT-SrS4Yk3nNo_u4vBr2Mrwk7z5Od1_eE8m41OInN1UsDfFv8V4FOVZIjTLz4SQ_jvHVyzG9bzlAfiJNXRWA', 'llm_model': {'type': 'String', 'value': 'gpt-6-luna'}, 'name': {'type': 'String', 'value': 'CodeReviewer'}, 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'run_policy': {'type': 'String', 'value': '{"trigger":{"allow_write_operations":false,"write_tools":[]},"eval":{"allow_write_operations":false,"write_tools":[]},"customer":{"allow_write_operations":false,"write_tools":[]}}'}, 'system_prompt': {'type': 'String', 'value': 'You review code for correctness and style.'}, 'tools': {'type': 'Array', 'value': ['web_search', 'file_read']}}], 'total': 1}

--- agent_get ---
Fetched: {'type': 'String', 'value': 'CodeReviewer'}

--- agent_get_by_name ---
By name: {'type': 'String', 'value': 'CodeReviewer'}

--- agent_update ---
Updated agent prompt: {'type': 'String', 'value': 'You review code. Be concise.'}

--- agents_by_deployment ---
Agents in deploy_test: {'count': 0, 'items': []}
WARNING: agents_by_deployment omitted created agent O7KT-SrS4Yk3nNo_u4vBr2Mrwk7z5Od1_eE8m41OInN1UsDfFv8V4FOVZIjTLz4SQ_jvHVyzG9bzlAfiJNXRWA; TODO: check/fix the server-side deployment lookup

--- agent_delete ---
Agent deleted

--- cleanup ---
Goals cleaned up

=== All goals/tasks/agents operations completed successfully ===
=== Join Operations Examples ===

Setting up sample data...
✅ Sample data created

1. Single collection join (users with departments):
Found 2 users with department data:
  - Bob Smith: Sales
  - Alice Johnson: Engineering

2. Join with filtering:
Found 1 users in Engineering:
  - Alice Johnson: Building A

3. Join with user profiles:
Found 2 users with profile data:
  - Bob Smith: Sales Manager
  - Alice Johnson: Senior Software Engineer

4. Join orders with user data:
Found 2 completed orders:
  - Mouse ($25) by Alice Johnson
  - Laptop ($1200) by Alice Johnson

5. Complex join with multiple conditions:
Found 2 users with example.com emails:
  - Alice Johnson (alice@example.com): Building A
  - Bob Smith (bob@example.com): Building B

=== Cleanup ===
✅ Deleted test collections

✅ Join operations examples completed!
✓ Client created
✓ py_users_register saved
✓ py_users_login saved
✓ py_users_verify_token saved

=== Auth flow defined as pure stored functions ===
Call them like:
  POST /api/functions/py_users_register { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/py_users_login    { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/py_users_verify_token { "token": "<jwt>" }

✓ Cleaned up demo functions
=== ekoDB KV Links Example (Python) ===

--- kv_set ---
Set KV key: app:config

--- insert document ---
Inserted document: kvSuKAg2bbxgInLQ3MKGnt539K1zQ7yl4vILiPopFrGlddRexsHDTi5Ln1SRbdh1tzykDoxpt4j19Bia49ZWUg

--- kv_link ---
Linked: None

--- kv_get_links ---
Links for app:config: [{'collection': 'kv_links_example_py', 'created_at': '2026-11-29T16:18:49.481294Z', 'document_id': 'kvSuKAg2bbxgInLQ3MKGnt539K1zQ7yl4vILiPopFrGlddRexsHDTi5Ln1SRbdh1tzykDoxpt4j19Bia49ZWUg', 'field_path': None, 'last_accessed': '2026-11-29T16:18:49.481558Z', 'metadata': {}}]

--- kv_unlink ---
Unlinked: None

--- kv_get_links (verify empty) ---
Links after unlink: []

--- cleanup ---
Cleaned up KV key and collection

=== KV links example completed ===
✓ Client created

=== KV Set ===
✓ Set key: session:user123

=== KV Get ===
Retrieved value: {'value': '{"type":"Object","value":{"userId":123,"username":"john_doe"}}'}

=== KV Batch Set ===
✓ Batch set 3 keys
  kv_operations:py:cache:product:1: success
  kv_operations:py:cache:product:2: success
  kv_operations:py:cache:product:3: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  kv_operations:py:cache:product:1: {'name': 'Product 1', 'price': 29.99}
  kv_operations:py:cache:product:2: {'price': 39.99, 'name': 'Product 2'}
  kv_operations:py:cache:product:3: {'name': 'Product 3', 'price': 49.99}

=== KV Exists ===
Key exists: True

=== KV Find (Pattern Query) ===
Found 3 keys matching 'cache:product:.*'

=== KV Query (Alias for Find) ===
Total keys in store: 4

=== KV Delete ===
✓ Deleted key: session:user123
✓ Verified: Key exists after delete: False

=== KV Batch Delete ===
✓ Batch deleted 3 keys
  kv_operations:py:cache:product:1: deleted
  kv_operations:py:cache:product:2: deleted
  kv_operations:py:cache:product:3: deleted

✓ All KV operations completed successfully
=== KV Precision: Float vs Decimal ===

=== Test 1: Using Python Floats (LOSES PRECISION) ===
✓ Stored products with float prices

Retrieved float prices:
  Widget A: $29.99 (expected $29.99) ✓
  Widget B: $39.99 (expected $39.99) ✓
  Widget C: $49.99 (expected $49.99) ✓

=== Test 2: Using field_decimal() (PRESERVES PRECISION) ===
✓ Stored products with decimal prices

Retrieved decimal prices:
  Widget A: $29.99 (expected $29.99) ✓
  Widget B: $39.99 (expected $39.99) ✓
  Widget C: $49.99 (expected $49.99) ✓

=== Test 3: Sum Calculation Comparison ===
  Float sum: $119.97 (expected $119.97)
  Decimal sum: $119.97 (expected $119.97)

=== Test 4: Extreme Precision Example ===
  Float 0.1 + 0.2 = 0.30000000000000004 (should be 0.3)
  Decimal "0.30" = 0.30 (exact!)

=== Cleanup ===
✓ Cleaned up test keys

=== Summary ===
✅ Use field_decimal() for monetary values, percentages, and
   any case where floating-point errors are unacceptable.
✅ field_decimal() stores values as strings internally,
   preserving exact precision across all operations.
✓ Client created
✓ py_route_admin saved
✓ py_route_user_by_id saved
✓ py_route_user_posts saved
✓ py_route_org_create_member saved

Try them with curl:
  curl http://localhost:8080/api/route/users/admin
  curl http://localhost:8080/api/route/users/42
  curl http://localhost:8080/api/route/users/42/posts/7
  curl -X POST http://localhost:8080/api/route/orgs/acme/members \
       -H 'Content-Type: application/json' -d '{"name":"alice"}'

✓ Cleaned up demo functions
=== Query Builder Examples ===

Setting up test data...
✅ Test data created

1. Simple equality query:
Found 2 active users

2. Range query with sorting:
Found 3 users aged 18-65

3. String operations:
Found 2 users with @example.com emails

4. IN operator:
Found 2 privileged users

5. Complex query with multiple conditions:
Found 1 active US users over 21

6. Pagination:
Page 1: 2 users

7. NOT IN operator:
Found 2 valid users

8. Using bypass flags:
Found 2 users (bypassed cache)

=== Cleanup ===
✅ Deleted test collection

✅ Query Builder examples completed!
=== ekoDB Raw Completion Stream (SSE) Example ===

--- Basic SSE Raw Completion ---
Response: For traditional art, the primary colors are **red, yellow, and blue**. For light and digital screens, they’re **red, green, and blue (RGB)**.

--- Structured Output via SSE ---
JSON response: [
  {"name": "Earth", "diameter_km": 12742},
  {"name": "Jupiter", "diameter_km": 139820},
  {"name": "Mars", "diameter_km": 6779}
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello!

=== Done ===
=== ekoDB Schedule Management Example (Python) ===

--- create_schedule ---
Created schedule: Nightly Report (id: 65133fc8-bd83-419d-97ae-ca5660f78bcb)

--- list_schedules ---
Schedules: {'count': 1, 'schedules': [{'created_at': '2026-11-29T16:18:53.345755Z', 'created_by': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}, 'cron_expression': '0 0 0 * * *', 'description': 'Generate and email nightly analytics report', 'enabled': True, 'function_label': 'schedule_noop_python_13974', 'id': '65133fc8-bd83-419d-97ae-ca5660f78bcb', 'last_execution': None, 'name': 'Nightly Report', 'next_execution': '2026-11-30T00:00:00Z', 'parameters': {}, 'stats': {'avg_execution_time_ms': 0.0, 'failed_executions': 0, 'last_error': None, 'successful_executions': 0, 'total_executions': 0}, 'timezone': 'UTC', 'updated_at': '2026-11-29T16:18:53.345755Z'}]}

--- get_schedule_stats ---
Active schedules: 0

--- get_schedule ---
Fetched: Nightly Report cron=0 0 0 * * *

--- update_schedule ---
Updated cron: 0 30 1 * * *

--- trigger_schedule ---
Triggered: {'schedule_id': '65133fc8-bd83-419d-97ae-ca5660f78bcb', 'status': 'triggered'}

--- pause_schedule ---
Paused: enabled=False

--- resume_schedule ---
Resumed: enabled=True
Schedule deleted successfully

=== Schedule management example completed ===
=== Schema Management Examples ===

1. Creating user schema with basic fields:
✅ User schema created

2. Creating product schema with text index:
✅ Product schema with indexes created

3. Creating document schema with vector index:
✅ Document schema with vector index created

4. Retrieving collection schema:
Schema fields: ['age', 'email', 'name', 'status']
Schema version: 1

5. Retrieving collection metadata:
Collection has 4 fields

6. Creating employee schema with all constraint types:
✅ Employee schema with all constraints created

7. Updating constraints on an existing field:
status: required = True, enums = ['active', 'pending']
status after clearing: enums = []
✅ Constraints updated and read back

✅ Schema management examples completed!
=== Search Examples ===

Setting up test data...
✅ Test data created

1. Basic full-text search:
Found 2 results
  1. Score: 12.870, Matched: name, email
  2. Score: 6.270, Matched: name

2. Fuzzy search (typo tolerance):
Found 4 results with fuzzy matching
  1. Score: 13.200, Matched: title, bio
  2. Score: 13.200, Matched: title, bio
  3. Score: 13.200, Matched: title, bio
  4. Score: 13.200, Matched: bio, title

3. Search with field weights:
Found 4 results with weighted fields
  1. Score: 26.400, Matched: bio, title
  2. Score: 26.400, Matched: title, bio
  3. Score: 26.400, Matched: title, bio
  4. Score: 26.400, Matched: bio, title

4. Search with minimum score threshold:
Found 2 results with score >= 0.3
  1. Score: 6.600, Matched: bio
  2. Score: 6.600, Matched: bio

5. Search with stemming and exact match boosting:
Found 2 results (matches: run, running, runs)
  1. Score: 6.600, Matched: bio
  2. Score: 6.600, Matched: bio

6. Vector search (semantic search):
Found 3 semantically similar documents
  1. Score: 0.755
  2. Score: 0.742
  3. Score: 0.742

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.377, Matched: title, content
  2. Score: 0.871, Matched: content, title
  3. Score: 0.371, Matched:

8. Case-sensitive search:
Found 1 results (case-sensitive)
  1. Score: 6.600, Matched: title

9. Vector search with a metadata pre-filter (category = ml):
Found 2 documents in category "ml" (NLP excluded)
  1. Introduction to Machine Learning (category: ml)
  2. Deep Learning Fundamentals (category: ml)

Paired vector search: document=Rust Programming Answer, query=Rust Programming Question
=== Cleanup ===
✅ Deleted test collections

✅ Search examples completed!
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: {'id': 'HG8KhXEfuxj1_5W05-OrOsrJPKx4InTbC_RFVr9k2W5-2vVXDsBOcKNQW1P3R68fm7cP99UUL2HvG0QcXEd9ew'}

=== Find by ID ===
Found: {'active': {'type': 'Boolean', 'value': True}, 'data': {'value': 'aGVsbG8gd29ybGQ=', 'type': 'String'}, 'tags': {'value': ['tag1', 'tag2', 'tag3'], 'type': 'Array'}, 'id': 'HG8KhXEfuxj1_5W05-OrOsrJPKx4InTbC_RFVr9k2W5-2vVXDsBOcKNQW1P3R68fm7cP99UUL2HvG0QcXEd9ew', 'metadata': {'value': {'key': 'value', 'nested': {'deep': True}}, 'type': 'Object'}, 'created_at': {'type': 'String', 'value': '2026-11-29T11:18:54.003862'}, 'user_id': {'value': '550e8400-e29b-41d4-a716-446655440000', 'type': 'String'}, 'price': {'value': 99.99, 'type': 'Float'}, 'value': {'type': 'Integer', 'value': 42}, 'embedding': {'value': [0.1, 0.2, 0.3, 0.4, 0.5], 'type': 'Array'}, 'categories': {'type': 'Array', 'value': ['electronics', 'computers']}, 'name': {'type': 'String', 'value': 'Test Record'}}

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Test Record
  value (Integer): 42
  active (Boolean): True
  price (Decimal): 99.99
  created_at (DateTime): 2026-11-29 11:18:54.003862
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): ['tag1', 'tag2', 'tag3']
  metadata (Object): {'key': 'value', 'nested': {'deep': True}}
  embedding (Vector): [0.1, 0.2, 0.3, 0.4, 0.5]
  categories (Set): ['electronics', 'computers']
  data (Bytes): 11 bytes
Plain record: {'active': True, 'data': 'aGVsbG8gd29ybGQ=', 'tags': ['tag1', 'tag2', 'tag3'], 'id': 'HG8KhXEfuxj1_5W05-OrOsrJPKx4InTbC_RFVr9k2W5-2vVXDsBOcKNQW1P3R68fm7cP99UUL2HvG0QcXEd9ew', 'metadata': {'key': 'value', 'nested': {'deep': True}}, 'created_at': '2026-11-29T11:18:54.003862', 'user_id': '550e8400-e29b-41d4-a716-446655440000', 'price': 99.99, 'value': 42, 'embedding': [0.1, 0.2, 0.3, 0.4, 0.5], 'categories': ['electronics', 'computers'], 'name': 'Test Record'}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {'user_id': {'type': 'String', 'value': '550e8400-e29b-41d4-a716-446655440000'}, 'price': {'value': 99.99, 'type': 'Float'}, 'id': 'HG8KhXEfuxj1_5W05-OrOsrJPKx4InTbC_RFVr9k2W5-2vVXDsBOcKNQW1P3R68fm7cP99UUL2HvG0QcXEd9ew', 'name': {'value': 'Updated Record', 'type': 'String'}, 'categories': {'type': 'Array', 'value': ['electronics', 'computers']}, 'data': {'value': 'aGVsbG8gd29ybGQ=', 'type': 'String'}, 'metadata': {'value': {'key': 'value', 'nested': {'deep': True}}, 'type': 'Object'}, 'embedding': {'value': [0.1, 0.2, 0.3, 0.4, 0.5], 'type': 'Array'}, 'active': {'value': True, 'type': 'Boolean'}, 'value': {'type': 'Integer', 'value': 100}, 'created_at': {'type': 'String', 'value': '2026-11-29T11:18:54.003862'}, 'tags': {'value': ['tag1', 'tag2', 'tag3'], 'type': 'Array'}}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: PFhlq3zYA__D02PC68ITmVQGs9E6knkVagvm9X9ewPhbtoPENHcliAgS6lb-oYg7_NAxKPxMfPlmGwaaUnX9Jg

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 4 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket example completed successfully
🚀 ekoDB Python Client - Native SWR Function Examples

📋 Demonstrates:
   • Single-function SWR pattern (replaces 4-step pipeline)
   • Automatic cache checking, HTTP fetching, and cache setting
   • Built-in audit trail support
   • Duration string TTLs ('15m', '1h', '30s')
   • Multi-function pipeline integration
   • Dynamic TTL configuration


🧹 Cleaning up...
✓ Deleted 0 test scripts and owned SWR resources

Example 1: Basic Native SWR
────────────────────────────────────────────────────────────────────────────────
Single function replaces KvGet → If → HttpRequest → KvSet pipeline
✓ Created native SWR script: github_user_native_py (JZutp57WRdhx5rVwdvv8DsYJSMC5GkVsOwwocsNAY90vc1EzkhxY2V_8GNN3MKOxiSI_kMX68NlxjQVOjBYLpw)

First call (cache miss - will fetch from GitHub API):
  Response time: 153ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 1ms
  Speedup: 235.9x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_py (iM6lZfOwgx00sP4M2lF3UsEgs9m-59WgSQ-W6_7Bh8Nzv_4zVsejMA3DKEr5BOPn3f3pFR9QwDgovT_cu7dszA)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_py' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_py (4oymEm8QDYEu27VccF2_X_tr-qazxSR9UjUQPQr2mEw566NlqgyPoABaGDaSnTWn-W0Py_ZSHxhyOOJJ_SYHFg)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_py' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_py (oEJoF-xDZlAOPr_9vHzzVx2nnvWex-I2IB0GRUOniSLdreCrZx70hhyu2lfhryrolo-jlmu_708BkbfqaplqJg)
  ✓ Cached with TTL: 5m (5 minutes)
  ✓ Cached with TTL: 1h (1 hour)
  ✓ Cached with TTL: 30s (30 seconds)

================================================================================
✅ Key Benefits of Native SWR:
✅ Single function: Replaces 4-function cache-aside pattern
✅ Duration strings: Use '15m', '1h', '2h' instead of calculating seconds
✅ Built-in audit: Optional collection parameter for automatic logging
✅ Auto-enrichment: output_field populates params for downstream functions
✅ Transactional: Works correctly in both transactional and non-transactional contexts
✅ KV-optimized: Uses native KV store with proper TTL handling

=== Performance Comparison ===
Legacy Pattern: KvGet → If → HttpRequest → KvSet → Insert (5 functions)
Native SWR:     SWR → Insert (2 functions)
Result:         60% fewer functions, cleaner code, same behavior 🎯

🧹 Cleaning up...
✓ Deleted 4 test scripts and owned SWR resources

✅ All examples completed!
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_api_user_py (uvJ50c_t7wiuGMST6msmTRYoqvqeGUz9aRgBJI9UGL70bl393tVrm3rvpQfTLVxHStU678-0_xwbajwLoNZbmw)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "address": {
            "city": "Gwenborough",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "street": "Kulas Light",
            "suite": "Apt. 556",
            "zipcode": "92998-3874"
          },
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "email": "Sincere@april.biz",
          "id": 1,
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "username": "Bret",
          "website": "hildegard.org"
        }
      }
    }
  ],
  "stats": {
    "execution_time_ms": 0,
    "input_count": 0,
    "output_count": 1,
    "stage_stats": [],
    "stages_executed": 2
  }
}
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 1ms (served from cache)
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "address": {
            "city": "Gwenborough",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "street": "Kulas Light",
            "suite": "Apt. 556",
            "zipcode": "92998-3874"
          },
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "email": "Sincere@april.biz",
          "id": 1,
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "username": "Bret",
          "website": "hildegard.org"
        }
      }
    }
  ],
  "stats": {
    "execution_time_ms": 0,
    "input_count": 0,
    "output_count": 1,
    "stage_stats": [],
    "stages_executed": 2
  }
}
✓ Lightning fast cache hit

🧹 Cleaning up...
✓ Cleanup complete

=== SWR Pattern Summary ===
✅ Cache miss → Fetch from API → Store in ekoDB
✅ Cache hit → Instant response from ekoDB
✅ TTL handles automatic cache invalidation
✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: 3BVDeyexFrpVC0VDfAU6gMr7TAkbnHd-vFdORUHQg66NgPRl2Ku3VytroJT43ow8ChHVkspmLRWwxRgKexqUzw
Created Bob: $500 - ID: mdIPHIIbVKSkr12f0dVz8iR2x3THdv7VOYAFQNJ-z277l6R5JkUi8WK2xAT5X4iLWwZl-ytUE7Nf4WGUQq2cqQ

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): 0a7390d8-6965-40b2-8273-e206ec35777c

=== Example 2: Operations within Transaction ===
Alice in transaction: {'id': '3BVDeyexFrpVC0VDfAU6gMr7TAkbnHd-vFdORUHQg66NgPRl2Ku3VytroJT43ow8ChHVkspmLRWwxRgKexqUzw', 'account_id': {'type': 'String', 'value': 'ACC001'}, 'balance': {'value': 800, 'type': 'Integer'}, 'name': {'type': 'String', 'value': 'Alice'}}
Bob in transaction: {'name': {'type': 'String', 'value': 'Bob'}, 'balance': {'type': 'Integer', 'value': 700}, 'account_id': {'type': 'String', 'value': 'ACC002'}, 'id': 'mdIPHIIbVKSkr12f0dVz8iR2x3THdv7VOYAFQNJ-z277l6R5JkUi8WK2xAT5X4iLWwZl-ytUE7Nf4WGUQq2cqQ'}
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

✓ Verified committed balances: Alice=$800, Bob=$700

=== Example 5: Rollback Demo ===
New transaction: 2bb91ac2-af18-4897-a849-8792a657d1e6
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Create User Function ===
Created user function with ID: y2XP7oqfNBc7g8D4mIGyDNOKwpQiZZcwL0XMoL1SxyLRKh9kfH5mDLb32Ok_WI3WiZiQMdefH5Md7lEYkbuoRg

=== Get User Function ===
Retrieved: get_active_users_py - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 1 user functions:
  - get_active_users_py: Get Active Users

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
=== WebSocket Chat Streaming Example (Python) ===

Created chat session: ihBrjNDsTj4NeGy1sH354NxNU3SKhsJrFOvfTpEyUlGFrb2uCQlLLCcaVjyy1QOSnuLzHf4q8dvl5MTCDNjE1Q

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: z90N7NnHzY1tyu-9R3YHdEsneC1hL0OL1abq5nqTM4rnjQW2ppwG3zw2W7ytvYrOJ7lJXCdVyG2AAKyl5esl9Q
Execution time: 1024ms
Token usage: {'cached_input_tokens': 0, 'completion_tokens': 13, 'prompt_tokens': 23, 'thinking_tokens': 0, 'total_tokens': 36}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....
=== WebSocket Subscription Example (Python) ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_py' ===
✓ Subscribed (subscription_id: sub_a5653fce1c434e8eba8f383c3aac3ac7)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: t4VreOxaZV9WxmCbZAxusGD2z3dRpxcs9UWCXlc9qaW6JpkON2tKVhbY3AQQTMqbpPQVD9TmJn0Z4Wta45lAHQ

  📡 Notification received:
     Event:      insert
     Collection: ws_subscribe_example_py
     Record IDs: t4VreOxaZV9WxmCbZAxusGD2z3dRpxcs9UWCXlc9qaW6JpkON2tKVhbY3AQQTMqbpPQVD9TmJn0Z4Wta45lAHQ
     Timestamp:  2026-11-29T16:18:56.985351+00:00

Inserting record 2...
✓ Inserted: U_zUgATfOyOjY1DsLmWTnnhyE1KfNLUNrf9rk-dunfJ3WnsKEXHYiD62zrBADnHptJ7lNdSNECgdFZibBdY13Q

  📡 Notification received:
     Event:      insert
     Record IDs: U_zUgATfOyOjY1DsLmWTnnhyE1KfNLUNrf9rk-dunfJ3WnsKEXHYiD62zrBADnHptJ7lNdSNECgdFZibBdY13Q

=== Unsubscribing ===
✓ Unsubscribed: {'collection': 'ws_subscribe_example_py', 'found': True, 'unsubscribed': True}

=== Cleanup ===
✓ Deleted collection 'ws_subscribe_example_py'

✓ WebSocket subscription example completed successfully
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: E8ZWPvnDtmtf-qv-svDYNzPWtLsIeQJHHruHJGpVdGeOKx0Y3c1U1oL1xKaHGkoMSZFFZu-9ijFp9KJwERjgWw

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 5 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket TTL example completed successfully

💡 Note: Documents with TTL will automatically expire after the specified duration
=== Bypass Ripple Example ===

1. Basic insert (ripple enabled):
   Inserted with ripple: {'id': 'wwLG0SGjYopDLql5IMW3UgPFmbcqMIsuA3G1R7bIjkHW1r-Up7cR1W7p3igctv2E9-UFmmmQg_Alzq7VaBuFMQ'}

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: {'id': 'NAEjNyIYz_XUqKSZeNoRsx1q92ZXgOyPpjfgSKAgvml4C2z2fHGF015NwLBJcM-4cBir_uHmHG_9ae00LCdghQ'}

3. Update with bypass_ripple:
   Updated with bypass_ripple: {'price': {'type': 'Integer', 'value': 150}, 'id': 'wwLG0SGjYopDLql5IMW3UgPFmbcqMIsuA3G1R7bIjkHW1r-Up7cR1W7p3igctv2E9-UFmmmQg_Alzq7VaBuFMQ', 'name': {'value': 'Product 1', 'type': 'String'}}

4. Delete with bypass_ripple:
   Deleted with bypass_ripple

5. Batch insert with bypass_ripple:
   Batch inserted with bypass_ripple: 2 records

6. Upsert with bypass_ripple:
   Upserted with bypass_ripple: {'id': 'wwLG0SGjYopDLql5IMW3UgPFmbcqMIsuA3G1R7bIjkHW1r-Up7cR1W7p3igctv2E9-UFmmmQg_Alzq7VaBuFMQ', 'name': {'value': 'Upsert Product', 'type': 'String'}, 'price': {'type': 'Integer', 'value': 500}}

✅ All bypass_ripple operations completed successfully!
Client created

Setting up test data...
Inserted 4 test users

Example 1: Select specific fields (id, name, email only)
  Found 3 active users
  Fields returned: ['id', 'email', 'name']
  First user: {'value': 'Alice Johnson', 'type': 'String'} <{'type': 'String', 'value': 'alice@example.com'}>

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: ['avatar_url', 'user_role', 'name', 'age', 'email', 'status', 'bio', 'created_at', 'id']

Example 3: Complex query with projection (active users, ages 18-65)
  Found 3 active users (ages 18-65)
    - {'value': 'Dave Brown', 'type': 'String'} (age {'type': 'Integer', 'value': 45})
    - {'type': 'String', 'value': 'Alice Johnson'} (age {'type': 'Integer', 'value': 30})
    - {'type': 'String', 'value': 'Bob Smith'} (age {'type': 'Integer', 'value': 25})

Example 4: Query inactive users with profile fields
  Found 1 inactive users
    - {'type': 'String', 'value': 'Carol White'}: {'value': 'Manager', 'type': 'String'}

Example 5: Compare full vs projected data
  Full query:
    - 12 fields per record
    - Fields: ['avatar_url', 'user_role', 'created_at', 'age', 'password', 'id', 'bio', 'status', 'email', 'secret_token', 'api_key', 'name']
  Projected query:
    - 3 fields per record
    - Fields: ['id', 'name', 'email']
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
✅ All Python integration tests complete!
🧪 Running Go examples (direct HTTP/WebSocket)...

╔════════════════════════════════════════╗
║     ekoDB Go Examples Test Suite      ║
╚════════════════════════════════════════╝

=== Checking Server Connection ===
✓ Server is ready

=== Running 10 Examples ===

=== Running simple_crud.go ===
=== Simple CRUD Operations (Direct HTTP) ===

✓ Authentication successful

=== Insert Document ===
Inserted: map[id:6QWKuxIIk7xyCmpNLTgcCTwSahVpHxB-IlA4Iwla0cNafZDM2n5vEpeCSEawj4YJsvl6dzaOiMt8a6WzGsWVZw]

=== Find by ID ===
Found: map[active:map[type:Boolean value:true] id:6QWKuxIIk7xyCmpNLTgcCTwSahVpHxB-IlA4Iwla0cNafZDM2n5vEpeCSEawj4YJsvl6dzaOiMt8a6WzGsWVZw name:map[type:String value:Test Record] value:map[type:Integer value:42]]

=== Find with Query ===
Found documents: [map[active:map[type:Boolean value:true] id:6QWKuxIIk7xyCmpNLTgcCTwSahVpHxB-IlA4Iwla0cNafZDM2n5vEpeCSEawj4YJsvl6dzaOiMt8a6WzGsWVZw name:map[type:String value:Test Record] value:map[type:Integer value:42]]]

=== Update Document ===
Updated: map[active:map[type:Boolean value:true] id:6QWKuxIIk7xyCmpNLTgcCTwSahVpHxB-IlA4Iwla0cNafZDM2n5vEpeCSEawj4YJsvl6dzaOiMt8a6WzGsWVZw name:map[type:String value:Updated Record] value:map[type:Integer value:100]]

=== Delete Document ===
Deleted document

✓ All CRUD operations completed successfully
✓ simple_crud.go completed successfully

=== Running simple_websocket.go ===
=== Simple WebSocket Operations (Direct API) ===

✓ Authentication successful

=== Inserting Test Data ===
✓ Inserted test record: p_lK848RqGe0ppSGqpen25jFo75S2XVsbLECpGftlZgu4eAepWFFPWhu3DRQrZWFZFLBup12ltN8ZchjvvO4rQ

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
Response: {
  "messageId": "1795969140037767000",
  "payload": {
    "data": [
      {
        "active": {
          "type": "Boolean",
          "value": true
        },
        "id": "p_lK848RqGe0ppSGqpen25jFo75S2XVsbLECpGftlZgu4eAepWFFPWhu3DRQrZWFZFLBup12ltN8ZchjvvO4rQ",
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
✓ Retrieved 1 record via WebSocket

✓ WebSocket example completed successfully
✓ simple_websocket.go completed successfully

=== Running http_functions.go ===
🚀 ekoDB Functions Example (Go/HTTP)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function with Filter

✅ Function saved: Cjrb9Dt31unR81_302fkDS0i6CVPhx0IfwVV71IyHvcoaR3DbVmIBMem66YW_VSFqbNpaSNFj9xV85vO2zwv-w
📊 Found 5 active users

📝 Example 2: Parameterized Pagination with Limit/Skip

✅ Function saved: LHloHtWCpgkCp_lh0U5WYB_5qtjU-FyEz425_OLY6dtQ6NuMZa0UG0O0q22dnqopdmUjxd7PyYZSab2gL6ryBQ
📊 Page 1: Found 3 users (limit=3, skip=0)
📊 Page 2: Found 2 users (limit=3, skip=3)

📝 Example 3: Multi-Stage Pipeline (Query → Group → Calculate)

✅ Function saved: HTvK5Ntb1CDA6fNJslzS-piT6kOMaznoyxUTQlwF6paLmh_h0ZrK6LH0UK3r7lwTuikEkZY0BbkcWjm5jRkeww
📊 Pipeline Results: Filtered (age>20) → Grouped by status → 2 groups
   {"avg_score":{"type":"Float","value":50},"count":{"type":"Integer","value":5},"max_score":{"type":"Integer","value":90},"status":{"type":"String","value":"inactive"}}
   {"avg_score":{"type":"Float","value":60},"count":{"type":"Integer","value":5},"max_score":{"type":"Integer","value":100},"status":{"type":"String","value":"active"}}

📝 Example 4: Function Management

📋 Total functions: 3
🔍 Retrieved function: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE operations require the encrypted ID
ℹ️  Only CALL can use either ID or label

✅ All examples completed!
✓ http_functions.go completed successfully

=== Running batch_operations.go ===
=== Batch Operations (Direct HTTP) ===

✓ Authentication successful

=== Batch Insert ===
✓ Batch inserted 5 records

=== Creating test records for update/delete ===
Created 3 test records

=== Batch Update ===
✓ Batch updated 3 records

=== Batch Delete ===
✓ Batch deleted 3 records
✓ Verified: Records successfully deleted (not found)

✓ All batch operations completed successfully
✓ batch_operations.go completed successfully

=== Running kv_operations.go ===
=== Key-Value Operations (Direct HTTP) ===

✓ Authentication successful

=== KV Set ===
✓ Set key: session:user123:go

=== KV Get ===
Retrieved value: map[type:Object value:map[userId:123 username:john_doe]]

=== Set Multiple Keys ===
✓ Set 3 keys

=== Get Multiple Keys ===
cache:product:1:go: map[type:Object value:map[name:Product 1 price:29.99]]
cache:product:2:go: map[type:Object value:map[name:Product 2 price:39.989999999999995]]
cache:product:3:go: map[type:Object value:map[name:Product 3 price:49.989999999999995]]

=== KV Delete ===
✓ Deleted key: session:user123:go
✓ Verified: Key successfully deleted (not found)

=== Delete Multiple Keys ===
✓ Deleted 3 keys

✓ All KV operations completed successfully
✓ kv_operations.go completed successfully

=== Running collection_management.go ===
=== Collection Management (Direct HTTP) ===

✓ Authentication successful

=== Create Collection (via insert) ===
Collection created with first record: MT2bRGL-KMY1Cx4QVAg2H-78J1-um8e6PWW7B28N-1e5Ij-weEJDPN5Lw7BSf3mdFLsZwapCbiUHWd-iHEoYpQ

=== List Collections ===
Total collections: 12
Sample collections: [chat_tasks__ek0_testing schedules__ek0_testing chat_agent_configs__ek0_testing agent_function_versions__ek0_testing chat_goals__ek0_testing]

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
✓ collection_management.go completed successfully

=== Running transactions.go ===
✓ Authentication successful

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: nDbXNyC-q7BTGVqeVaXxqzXlJsfSmQTCPB8uQ-_eW44hJOWCjqDf9efAd9PwURepiGMFFjRRKljp1J4OLLP1lQ
Created Bob: $500 - ID: E9rOuNGsNWxBwXR7lgZtwV9WoH8D1x3feUQfvsZxkKvKD579JqUroF2IZBr0pPd2FJ4K3eY-HZmwEPBAR6qE2Q

=== Example 1: Begin Transaction ===
Transaction ID: 66f7b271-ee9d-43ac-a5e5-646959cc24d5

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: map[type:Integer value:800]
Bob: map[type:Integer value:700]

=== Example 5: Rollback ===
New transaction: bb1d7564-8c94-409d-99ff-adb674ff95b2
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: map[type:Integer value:700]

=== Cleanup ===
✓ Deleted test accounts

✓ All transaction examples completed
✓ transactions.go completed successfully

=== Running crud_functions.go ===
🚀 ekoDB Complete CRUD Functions Example
============================================================
Demonstrates:
  • Insert + Verify (using Query)
  • Query + Update Status + Verify
  • Query + Update Credits + Verify
  • Query Before Delete + Delete + Verify Gone

Each function shows Functions chaining with proper verification
============================================================

============================================================
🧹 Cleanup
============================================================
   ✅ Deleted collection: crud_functions_users_go

============================================================
📝 function 1: Insert + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: LV91TiHqIUAOzc9Oi25GAwYgljAEI-NNhcN1gcpe95JnBsTpweYevoSUlzEbz98Arc4yriMTb4iQJTqS_KNDFg

2️⃣ Calling function (Insert + Verify)...
   ✅ function executed: 2 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 User ID: 3l8R7XAOCjdf3JUqxc1eeMuDhlzDvF-TyCmiDlpWMU_lWDYD0gtxruTdHvzbk8itb-mwPRVr8v5kVpCA6z18Hg
   📋 Name: map[type:String value:Alice Smith]
   📋 Email: map[type:String value:alice@example.com]
   📋 Status: map[type:String value:pending]
   📋 Credits: map[type:Integer value:0]

============================================================
📝 function 2: Query + Update + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: RiEkcRppZi_uPhoFyaHPNsmu-5xCf-0boIy5GA8AFHVg4mwU7DeKzYLGfT5RnW1c_0eMsxHyE7eJJlBc0RdIxA

2️⃣ Calling function (Query + Update + Verify)...
   ✅ function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Status updated to: map[type:String value:active]
   📋 Name: map[type:String value:Alice Smith]

============================================================
📝 function 3: Query + Update Credits + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: GPBcCHfuQ-xvnTRSsgfdOTJMf83EqD2iUJdEpU4ei-GHqkI49epvy0Yav2mzJvCkcwOZFyIsYGrjfah9x9BYYg

2️⃣ Calling function (Query + Update Credits + Verify)...
   ✅ function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Credits updated to: map[type:Integer value:100]
   📋 Status: map[type:String value:active]
   📋 Name: map[type:String value:Alice Smith]

============================================================
📝 function 4: Query Before Delete + Delete + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: uS-rGt_WEz8Gryp758_hxBETOU4F8i3-b986pvRgZFx0BO0Dzf5HsX_oh6deBD9omOOnYg7acW4Rh6yWZ7N3mg

2️⃣ Calling function (Query + Delete + Verify)...
   ✅ function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   📊 Before delete: Record existed (verified by first Query)
   ✅ After delete: Record successfully deleted (Query returned 0 records)

============================================================
🧹 Cleanup
============================================================
   ✅ Deleted script: LV91TiHqIUAOzc9Oi25G...
   ✅ Deleted script: RiEkcRppZi_uPhoFyaHP...
   ✅ Deleted script: GPBcCHfuQ-xvnTRSsgfd...
   ✅ Deleted script: uS-rGt_WEz8Gryp758_h...
   ✅ Deleted collection: crud_functions_users_go

============================================================
✅ Complete CRUD Functions Example Finished!
============================================================

💡 Key Takeaways:
   ✅ Functions chain steps together
   ✅ Each function demonstrates operation + verification
   ✅ Parameters make functions reusable
   ✅ Verification is built into the function itself
   ✅ Complete CRUD lifecycle in 4 focused functions
✓ crud_functions.go completed successfully

=== Running document_ttl.go ===
╔════════════════════════════════════════════════════════╗
║     TTL EXPIRATION VERIFICATION TEST                   ║
╚════════════════════════════════════════════════════════╝

This test verifies that document TTL expiration works correctly.
We will insert documents with short TTL and verify they expire.

✓ Client connected

═══════════════════════════════════════════════════════════
TEST 1: Document TTL Expiration
═══════════════════════════════════════════════════════════

[Step 1] Insert document with 3 second TTL
  Input: {name: 'TTL Test', value: 'should expire'}
  TTL: 3s
  Output: Document ID = rRS4pGHL7CxdS4s3ZQNuY9FniDksIz8jTYekU7k1LxxbU_kE3TFAL4ixpHn1hlnnsuJZ7aFeNBpI4lmlKdgjBA
  ✓ PASS: Document inserted

[Step 2] Verify document exists immediately
  Input: FindByID(rRS4pGHL7CxdS4s3ZQNuY9FniDksIz8jTYekU7k1LxxbU_kE3TFAL4ixpHn1hlnnsuJZ7aFeNBpI4lmlKdgjBA)
  Output: Found document with name = map[type:String value:TTL Test]
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Verify document has expired
  Input: FindByID(rRS4pGHL7CxdS4s3ZQNuY9FniDksIz8jTYekU7k1LxxbU_kE3TFAL4ixpHn1hlnnsuJZ7aFeNBpI4lmlKdgjBA)
  Output: Error (expected) - request failed with status 404: {"error":"Record not found (expired)"}
  ✓ PASS: Document expired (not found error)

═══════════════════════════════════════════════════════════
CLEANUP
═══════════════════════════════════════════════════════════

╔════════════════════════════════════════════════════════╗
║              ALL TTL TESTS PASSED ✓                    ║
╚════════════════════════════════════════════════════════╝

TTL expiration is working correctly:
  • Documents with TTL expire after the specified time
  • Documents without TTL persist indefinitely
  • Different TTL durations are handled correctly
✓ Deleted test collection
✓ document_ttl.go completed successfully

=== Running websocket_ttl.go ===
╔════════════════════════════════════════════════════════╗
║   WEBSOCKET TTL EXPIRATION VERIFICATION TEST           ║
╚════════════════════════════════════════════════════════╝

This test verifies TTL expiration works via WebSocket connections.
We will use WebSocket to insert, query, and verify TTL expiration.

✓ Client connected

═══════════════════════════════════════════════════════════
TEST: WebSocket TTL Expiration
═══════════════════════════════════════════════════════════

[Step 1] Insert document with 3 second TTL
  Input: {name: 'WS TTL Test', value: 'should expire'}
  TTL: 3s
  Output: Document ID = 66OSsldkR-dNVnt0_FJwwtsB8eskLwBNZr8QpdPqLUJbU-PbLcFtNU8bUd5M9CHy4IJIMHU_K-NL_ll9bguYHA
  ✓ PASS: Document inserted

[Step 2] Query to verify document exists
  Input: FindByID(66OSsldkR-dNVnt0_FJwwtsB8eskLwBNZr8QpdPqLUJbU-PbLcFtNU8bUd5M9CHy4IJIMHU_K-NL_ll9bguYHA)
  Output: Found document with name = map[type:String value:WS TTL Test]
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Query to verify document has expired
  Input: FindByID(66OSsldkR-dNVnt0_FJwwtsB8eskLwBNZr8QpdPqLUJbU-PbLcFtNU8bUd5M9CHy4IJIMHU_K-NL_ll9bguYHA)
  Output: Error (expected) - request failed with status 404: {"error":"Record not found (expired)"}
  ✓ PASS: Document expired (not found error)

═══════════════════════════════════════════════════════════
CLEANUP
═══════════════════════════════════════════════════════════

╔════════════════════════════════════════════════════════╗
║          WEBSOCKET TTL TEST PASSED ✓                   ║
╚════════════════════════════════════════════════════════╝

WebSocket TTL expiration is working correctly:
  • Documents with TTL inserted via client expire correctly
  • Queries correctly return nil for expired documents
✓ Deleted test collection
✓ websocket_ttl.go completed successfully

╔════════════════════════════════════════╗
║           Test Summary                 ║
╚════════════════════════════════════════╝
Total: 10
Passed: 10
Failed: 0
✅ Go direct examples complete!
Admin permissions read successfully
=== ekoDB Advanced CRUD Integration Example (Go) ===

--- Inserting base record ---
Inserted record: 1BL4geNWN8tqMCOsGxWHB8JrCShkfs_UzyRN5Ooj0U3gk3h238g18CxkAzG5FGsTqaAfN2C4wg-xxuENunTpwA

--- UpdateWithAction: increment ---
After increment by 5: count = map[type:Integer value:5]
After increment by 3: count = map[type:Integer value:8]

--- UpdateWithAction: push ---
After push 'new-tag': tags = map[type:Array value:[initial new-tag]]
After push 30.0: scores = map[type:Array value:[10 20 30]]

--- UpdateWithAction: decrement ---
After decrement by 2: count = map[type:Integer value:6]

--- UpdateWithActionSequence ---
After sequence: count=map[type:Integer value:16], tags=map[type:Array value:[initial new-tag batch-added]], scores=map[type:Array value:[10 20 30 99.9]]

--- Cleanup ---
Cleaned up all resources

=== All advanced CRUD operations completed successfully ===
✓ Client created

=== Batch Insert ===
✓ Batch inserted 5 records
✓ Verified: Found 5 total records in collection

=== Batch Update ===
✓ Batch updated 3 records

=== Batch Delete ===
✓ Batch deleted 3 records

=== Cleanup ===
✓ Deleted collection

✓ All batch operations completed successfully
=== ekoDB Advanced Chat Features Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: k9DR-P65pgLKkyPJZcIrMg3vC8_K40Z0rx2uyOWUuVsIrHK_5Pc7UWFToLJnbxuWEnH7hSr96RBK61biejMsNg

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
✓ Created second session: -Nf2Lm4cHocX8XiiDnmoMHcgTANhDCcLVQWgPXloStcirGbBP72y32EEp1cXs11QItn6P0K7PbQ8c_7JO2W6WQ
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: -Nf2Lm4cHocX8XiiDnmoMHcgTANhDCcLVQWgPXloStcirGbBP72y32EEp1cXs11QItn6P0K7PbQ8c_7JO2W6WQ
✓ Deleted chat session: k9DR-P65pgLKkyPJZcIrMg3vC8_K40Z0rx2uyOWUuVsIrHK_5Pc7UWFToLJnbxuWEnH7hSr96RBK61biejMsNg
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: 6-FARzxdrfbCtAo_BM_LsMxo0xWwHs30W5Kj6VmAuinyv3dYtxNLOV9EnVWbLyKFT6cnYUAtEpSHnKFqnTCV1A

=== Sending Chat Message ===
Message ID: kZCrrcLizCFqEjgvQQugvuIc8CVuTJjGqiwfTIsay7kaqx83TFT2o65IRZ2IM0HmDvZ9x_MNLzfpzdqHrouYUg

=== AI Response ===
- **ekoDB** — 99
- **ekoDB Pro** — 299
- **ekoDB Cloud** — 499

=== Context Used (3 snippets) ===
  Snippet 1: map[collection:client_chat_basic_go matched_fields:[description] record:map[description:A high-performance database product with AI capabilities id:K-uumgB9XukDOSRQCZw15kHE5hTz0ixESERNVyza2qqRnOPYHvOCatZCge8iKYU0mFVzt1Ew7jfHFX_wfqefzQ name:ekoDB price:99] score:0.1111111111111111]
  Snippet 2: map[collection:client_chat_basic_go matched_fields:[description] record:map[description:Fully managed cloud database service product id:StSfm1KfmBUpSuH-g25-abBBG5MLL0K3zkW6c5lt8_7LSgIpoWgDo8LiObeCp9g1kJt2JHYDbwjwx7zf6loAcA name:ekoDB Cloud price:499] score:0.1111111111111111]
  Snippet 3: map[collection:client_chat_basic_go matched_fields:[description] record:map[description:Enterprise edition product with advanced features id:TdCbCdFYlEDJOhVk0rJCO24BAUfLEZTjnu3fQ5p96gowrfeBHAYrwQHRFIcOmiamg8zzZuEORYwZNBTm86CDoA name:ekoDB Pro price:299] score:0.1111111111111111]

Execution Time: 876ms

=== Token Usage ===
Prompt tokens: 13714
Completion tokens: 32
Total tokens: 13746

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
=== ekoDB Chat Message Stream (SSE) Example (Go) ===

Created session: 61K6NP7S_jXotW6dp-scFK09PUpc1BEtZEmawhqVJjhxgCbzN3UDPt1SMtwsv0F2Nw0nScOHnL__jLlHY0CVNA

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}“ekoDB” isn’t a uniquely recognized database name; several projects or products may use it. If you share a link or where you saw the term, I can explain the specific one.

--- Stream complete ---
Message ID: 9NisVZzgEuOM1kE0KaKI8gPoDjn3AJrbHItG2hGTnSKT0svu1zk4Selw-4cJgvh4grnrYLooDHxdDVHbmv0Auw
Execution time: 8807ms
Context window: 128000 tokens

✓ Chat message stream example completed
✓ Client created

=== Get All Chat Models ===
OpenAI models: [tts-1-hd-1106 gpt-realtime-mini gpt-5.4 gpt-4o-transcribe-diarize gpt-image-1-mini gpt-image-1.5 gpt-5.1-2025-11-13 gpt-5.6-terra text-embedding-3-small gpt-audio-1.5 gpt-6-astra gpt-6.1-terra gpt-6.1-sol-healthcare gpt-6.2-sol gpt-4o-mini-transcribe-2025-12-15 gpt-5-2025-08-07 tts-1-1106 gpt-5.5-pro gpt-5-pro-2025-10-06 chat-latest gpt-5.2-pro-2025-12-11 gpt-4o-mini-transcribe-2025-03-20 gpt-audio-2025-08-28 gpt-5.4-pro-2026-03-05 gpt-realtime-translate gpt-5.6-sol gpt-5.5-pro-2026-04-23 gpt-6.2-astra gpt-6.2-astra-healthcare gpt-realtime-2.1-mini tts-1 gpt-5-mini omni-moderation-2024-09-26 gpt-5-mini-2025-08-07 gpt-realtime-2025-08-28 gpt-5.4-2026-03-05 gpt-live-transcribe gpt-5-nano gpt-5.6-luna gpt-image-2.5-sunburst-2026-09-08 gpt-image-2.6-flare gpt-5.4-mini-2026-03-17 gpt-image-2 gpt-5.4-pro gpt-realtime-mini-2025-12-15 text-embedding-ada-002 gpt-4o-mini-tts gpt-4o-2024-08-06 o3 gpt-realtime-2.1 gpt-4.1 gpt-5.5 text-embedding-3-large gpt-6-sol gpt-live-1.1 o3-2025-04-16 gpt-5.2-2025-12-11 chatgpt-image-latest gpt-4.1-mini gpt-4o-mini gpt-image-2.5-sunburst gpt-image-2.5-flare-2026-09-08 gpt-6-luna gpt-6-astra-healthcare gpt-5-nano-2025-08-07 gpt-audio-mini gpt-4o-mini-tts-2025-03-20 gpt-5.2 gpt-4.1-mini-2025-04-14 gpt-4.1-2025-04-14 gpt-4o-mini-2024-07-18 gpt-5.4-nano-2026-03-17 gpt-4o-transcribe gpt-image-2.5-flare gpt-6.1-sol gpt-6.2-sol-healthcare gpt-4o-2024-11-20 omni-moderation-latest gpt-realtime tts-1-hd gpt-realtime-1.5 gpt-realtime-2 gpt-5-search-api gpt-5.5-2026-04-23 gpt-5.1 whisper-1 gpt-5.4-mini gpt-5-pro gpt-realtime-whisper gpt-5.2-pro gpt-live-1 gpt-image-2.6-sunburst gpt-4o gpt-4o-mini-tts-2025-12-15 gpt-image-2-2026-04-21 gpt-4o-mini-transcribe gpt-audio gpt-5.4-nano gpt-5.3-codex gpt-5 gpt-audio-mini-2025-12-15 gpt-transcribe gpt-5-search-api-2025-10-14]
Anthropic models: [claude-fable-5-2 claude-haiku-5-5 claude-sonnet-5-5 claude-opus-5-5 claude-fable-5-1 claude-opus-5 claude-sonnet-5 claude-fable-5 claude-opus-4-8 claude-opus-4-7 claude-sonnet-4-6 claude-opus-4-6 claude-opus-4-5-20251101 claude-haiku-4-5-20251001 claude-sonnet-4-5-20250929]
Perplexity models: []
Gemini models: [gemini-2.5-flash gemini-2.5-pro gemini-2.5-flash-preview-tts gemini-2.5-pro-preview-tts gemma-4-26b-a4b-it gemma-4-31b-it gemini-flash-latest gemini-flash-lite-latest gemini-pro-latest gemini-2.5-flash-lite gemini-2.5-flash-image gemini-3-flash-preview gemini-3.1-pro-preview gemini-3.1-pro-preview-customtools gemini-3.1-flash-lite-preview gemini-3.1-flash-lite gemini-3-pro-image-preview gemini-3-pro-image nano-banana-pro-preview gemini-3.1-flash-image-preview gemini-3.1-flash-image gemini-3.1-flash-lite-image gemini-nano-banana-2.1 gemini-3.5-flash gemini-3.5-flash-lite gemini-omni-flash-preview gemini-omni-1.1-flash gemini-omni-1.2-flash gemini-3.5-transcribe gemini-3.6-flash gemini-3.7-flash gemini-3.8-flash gemini-4-argon gemini-4-carbon gemini-4-hydrogen gemini-4-neon lyria-3-clip-preview lyria-3-pro-preview lyria-3.5 gemini-3.1-flash-tts-preview gemini-3.8-flash-tts gemini-3.8-flash-lite-tts gemini-robotics-er-2-preview gemini-2.5-computer-use-preview-10-2025 antigravity-preview-05-2026 antigravity-preview-09-2026 antigravity-preview-latest deep-research-max-preview-04-2026 deep-research-preview-04-2026 gemini-embedding-001 gemini-embedding-2-preview gemini-embedding-2 aqa gemini-3.5-transcribe-live gemini-2.5-flash-native-audio-latest gemini-2.5-flash-native-audio-preview-09-2025 gemini-2.5-flash-native-audio-preview-12-2025 gemini-3.1-flash-live-preview gemini-3.8-live gemini-3.8-live-extended-thinking genie-4 gemini-robotics-er-2-streaming-preview gemini-3.5-live-translate-preview lyria-realtime-exp gemini-decision-1]
  anthropic: ok 15 models
  gemini: ok 65 models
  openai: ok 103 models
  perplexity: not_configured (unverified) No Perplexity API Key

=== Get OpenAI Models ===
OpenAI models: [tts-1-hd-1106 gpt-realtime-mini gpt-5.4 gpt-4o-transcribe-diarize gpt-image-1-mini gpt-image-1.5 gpt-5.1-2025-11-13 gpt-5.6-terra text-embedding-3-small gpt-audio-1.5 gpt-6-astra gpt-6.1-terra gpt-6.1-sol-healthcare gpt-6.2-sol gpt-4o-mini-transcribe-2025-12-15 gpt-5-2025-08-07 tts-1-1106 gpt-5.5-pro gpt-5-pro-2025-10-06 chat-latest gpt-5.2-pro-2025-12-11 gpt-4o-mini-transcribe-2025-03-20 gpt-audio-2025-08-28 gpt-5.4-pro-2026-03-05 gpt-realtime-translate gpt-5.6-sol gpt-5.5-pro-2026-04-23 gpt-6.2-astra gpt-6.2-astra-healthcare gpt-realtime-2.1-mini tts-1 gpt-5-mini omni-moderation-2024-09-26 gpt-5-mini-2025-08-07 gpt-realtime-2025-08-28 gpt-5.4-2026-03-05 gpt-live-transcribe gpt-5-nano gpt-5.6-luna gpt-image-2.5-sunburst-2026-09-08 gpt-image-2.6-flare gpt-5.4-mini-2026-03-17 gpt-image-2 gpt-5.4-pro gpt-realtime-mini-2025-12-15 text-embedding-ada-002 gpt-4o-mini-tts gpt-4o-2024-08-06 o3 gpt-realtime-2.1 gpt-4.1 gpt-5.5 text-embedding-3-large gpt-6-sol gpt-live-1.1 o3-2025-04-16 gpt-5.2-2025-12-11 chatgpt-image-latest gpt-4.1-mini gpt-4o-mini gpt-image-2.5-sunburst gpt-image-2.5-flare-2026-09-08 gpt-6-luna gpt-6-astra-healthcare gpt-5-nano-2025-08-07 gpt-audio-mini gpt-4o-mini-tts-2025-03-20 gpt-5.2 gpt-4.1-mini-2025-04-14 gpt-4.1-2025-04-14 gpt-4o-mini-2024-07-18 gpt-5.4-nano-2026-03-17 gpt-4o-transcribe gpt-image-2.5-flare gpt-6.1-sol gpt-6.2-sol-healthcare gpt-4o-2024-11-20 omni-moderation-latest gpt-realtime tts-1-hd gpt-realtime-1.5 gpt-realtime-2 gpt-5-search-api gpt-5.5-2026-04-23 gpt-5.1 whisper-1 gpt-5.4-mini gpt-5-pro gpt-realtime-whisper gpt-5.2-pro gpt-live-1 gpt-image-2.6-sunburst gpt-4o gpt-4o-mini-tts-2025-12-15 gpt-image-2-2026-04-21 gpt-4o-mini-transcribe gpt-audio gpt-5.4-nano gpt-5.3-codex gpt-5 gpt-audio-mini-2025-12-15 gpt-transcribe gpt-5-search-api-2025-10-14]

=== Get Anthropic Models ===
Anthropic models: [claude-fable-5-2 claude-haiku-5-5 claude-sonnet-5-5 claude-opus-5-5 claude-fable-5-1 claude-opus-5 claude-sonnet-5 claude-fable-5 claude-opus-4-8 claude-opus-4-7 claude-sonnet-4-6 claude-opus-4-6 claude-opus-4-5-20251101 claude-haiku-4-5-20251001 claude-sonnet-4-5-20250929]

✓ Chat Models API example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: TIXapvGLx5Xbd04CnEZQEPFp5KVqZh3uLE2NZF-sxSUoOZRR5qKuywzKG9hOjctKgh0bnmlExpPAvQrFy4IzDw

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, priced at **$99**. It’s described as a high-performance database product.

✓ Message 2 sent
  Response: ekoDB is priced at **99**. The currency isn’t specified in the product information.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: aRIcMqFO9Ia3M3f-fXG1cIVvLd9MnFGTmttYgdWDJGaxqyhpICxEkSRxLuVIYl4FhdQUnTIJKihTL3s_WYHePA
  Parent: TIXapvGLx5Xbd04CnEZQEPFp5KVqZh3uLE2NZF-sxSUoOZRR5qKuywzKG9hOjctKgh0bnmlExpPAvQrFy4IzDw

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: aRIcMqFO9Ia3M3f-fXG1cIVvLd9MnFGTmttYgdWDJGaxqyhpICxEkSRxLuVIYl4FhdQUnTIJKihTL3s_WYHePA (Untitled)
  Session 2: TIXapvGLx5Xbd04CnEZQEPFp5KVqZh3uLE2NZF-sxSUoOZRR5qKuywzKG9hOjctKgh0bnmlExpPAvQrFy4IzDw (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: aRIcMqFO9Ia3M3f-fXG1cIVvLd9MnFGTmttYgdWDJGaxqyhpICxEkSRxLuVIYl4FhdQUnTIJKihTL3s_WYHePA

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: xL2_wUPMG6cLudLqVXaLZJnTz8r3NOCE8qFcpJALBy4YrXLJBec05SAgHwwrybhonZwtGbTgUOqEEn_cd8NtYA

=== List Collections ===
Total collections: 13
Sample collections: [chat_turns__ek0_testing chat_tasks__ek0_testing schedules__ek0_testing chat_agent_configs__ek0_testing client_collection_management_go]

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
✓ Client created

=== Check Collection Exists (Before Creation) ===
Collection 'collection_utils_test_go' exists: false

=== Creating Test Documents ===
Created 5 test documents

=== Check Collection Exists (After Creation) ===
Collection 'collection_utils_test_go' exists: true

=== Count Documents ===
Document count in 'collection_utils_test_go': 5

=== Check Non-Existent Collection ===
Collection 'nonexistent_collection_xyz' exists: false

=== Cleanup ===
Deleted collection 'collection_utils_test_go'

✓ Collection Utilities example complete
✓ Client created
✓ conc_demo_pay_go saved
✓ conc_demo_rl_fail_go saved
✓ conc_demo_rl_skip_go saved
✓ conc_demo_lock_go saved

Invoke them like:
  POST /api/functions/conc_demo_pay_go        { "idempotency_key": "...", "amount": 100 }
  POST /api/functions/conc_demo_rl_fail_go    { "user_id": 42 }
  POST /api/functions/conc_demo_rl_skip_go    { "user_id": 42 }
  POST /api/functions/conc_demo_lock_go       { "resource": "queue:drain" }

✓ Cleaned up demo functions
=== ekoDB Convenience Methods Example ===

=== Native Map Creation ===
✓ Created record with native map: map[id:vYhPwCvliLgsVDkqBacNzSEppVVuPT8cJDVLQi-u0LlxeKC1oL2H2GKvY1XEGRzrJmmbS_FW_likcInFZbM3fA]

=== Upsert Operation ===
✓ First upsert (update): map[active:map[type:Boolean value:true] age:map[type:Integer value:29] email:map[type:String value:alice.j@newdomain.com] id:vYhPwCvliLgsVDkqBacNzSEppVVuPT8cJDVLQi-u0LlxeKC1oL2H2GKvY1XEGRzrJmmbS_FW_likcInFZbM3fA name:map[type:String value:Alice Johnson]]
✓ Second upsert (insert): map[id:new-user-1795969197312436000]

=== Find One Operation ===
✓ Found user by email: map[active:map[type:Boolean value:true] age:map[type:Integer value:29] email:map[type:String value:alice.j@newdomain.com] id:vYhPwCvliLgsVDkqBacNzSEppVVuPT8cJDVLQi-u0LlxeKC1oL2H2GKvY1XEGRzrJmmbS_FW_likcInFZbM3fA name:map[type:String value:Alice Johnson]]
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
✓ Client created
✓ crypto_demo_hmac_go saved
✓ crypto_demo_aes_go saved
✓ crypto_demo_uuid_go saved
✓ crypto_demo_totp_go saved
✓ crypto_demo_encoding_go saved

Invoke them with:
  POST /api/functions/crypto_demo_hmac_go     { "payload": "hi" }
  POST /api/functions/crypto_demo_aes_go      { "plaintext": "secret" }
  POST /api/functions/crypto_demo_uuid_go
  POST /api/functions/crypto_demo_totp_go
  POST /api/functions/crypto_demo_encoding_go { "title": "Héllo World" }

✓ Cleaned up demo functions
=== Distinct Values Example ===

Inserting sample products...
Inserted 8 products

=== Distinct Categories (all products) ===
Found 3 distinct categories:
  - map[type:String value:books]
  - map[type:String value:clothing]
  - map[type:String value:electronics]

=== Distinct Statuses (all products) ===
Found 3 distinct statuses:
  - map[type:String value:active]
  - map[type:String value:archived]
  - map[type:String value:discontinued]

=== Distinct Statuses in Electronics ===
Found 2 distinct statuses for electronics:
  - map[type:String value:active]
  - map[type:String value:discontinued]

Cleanup done.
✓ Client created

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: tm_gLOXKOBxmJr-AbSt8W1gFtFv71K1XSHEGxCypVrCkEt1Lh_EHq7DDb15h9Pl0Am_2UHKW_UrUdMDXtwfNPA

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: HskWqXcGipssBR9LXm_tQSsYKu4pavClij4BTGK1TMELFdo-tNBcyPVSocTqPAATqKF2ACrv9ZXpAAWdseoIPA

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
=== ekoDB as Edge Cache - Simple Example ===

Setting up edge cache collection...
✓ Cache entry created

Creating edge cache lookup script...
✓ Edge cache script created: 7jeDio_NMkUc_phJAMB2nU-RMDL7ea1896P-sKBbJ626lfy1g_7C9mKgV6V4HCPGknJoHAgSXkXDgDfHtkM6Mw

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

✓ Example complete!

🧹 Cleaning up...
✓ Cleanup complete
=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user
✅ Saved composed function: get_user_wrapper (calls fetch_user + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"type":"String","value":"User 1"}
   Department: {"type":"String","value":"engineering"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user (uses KV)
✅ Saved SWR function using composition: swr_user

First call (cache miss - will fetch from API):
   ⏱️  Duration: 64.462167ms
   📊 Records: 1
   📦 Data: {
        "value": {
          "type": "Object",
          "value": {
            "address": {
              "city": "Gwenborough",
              "geo": {
                "lat": "-37.3159",
          ...

Second call (cache hit - from cache):
   ⏱️  Duration: 489.833µs
   📊 Records: 1
   📦 Data: {
        "value": {
          "type": "Object",
          "value": {
            "address": {
              "city": "Gwenborough",
              "geo": {
                "lat": "-37.3159",
          ...
📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user
✅ Level 2 function: fetch_slim_user (calls validate_user)
✅ Level 3 function: get_verified_user (calls fetch_slim_user)

📊 Result from 3-level nested composition:
   Records: 1
   Name: {"type":"String","value":"User 1"}
   Department: {"type":"String","value":"engineering"}

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow


✅ All composition examples completed!
client_function_contract: ok
🚀 ekoDB Go Advanced Functions Example

📋 Setting up test data...
✅ Created 8 products

📝 Example 1: List All Products

✅ Function saved
📊 Found 8 products
⏱️  Execution time: 0ms

📝 Example 2: Group Products by Category

✅ Function saved
📊 Category breakdown:
   map[avg_price:map[type:Float value:367] category:map[type:String value:Electronics] count:map[type:Integer value:5]]
   map[avg_price:map[type:Float value:365.6666666666667] category:map[type:String value:Furniture] count:map[type:Integer value:3]]
⏱️  Execution time: 0ms

✅ All advanced script examples finished!
🧹 Cleaning up...
✅ Cleanup complete
🚀 ekoDB Go AI Functions Example

📋 Setting up test data...
✅ Created 2 articles

📝 Example 1: Simple Chat Completion

✅ Chat script saved
🤖 AI Response:
   Vector databases store and search high-dimensional embeddings, which represent the meaning or features of data. Their main benefits are:

- **Semantic search:** Find items by meaning, even when they don’t share the same keywords.
- **Fast similarity matching:** Retrieve the nearest vectors efficiently across large collections.
- **Better AI applications:** Provide relevant context for retrieval-augmented generation (RAG), recommendations, and image or audio search.
- **Flexible data types:** Search embeddings of text, images, audio, and other content—sometimes together.
- **Metadata filtering:** Combine similarity search with filters such as date, category, or access permissions.
- **Scalability:** Specialized indexing and storage help support large embedding collections.

They complement traditional databases rather than replacing them: relational databases are generally better for exact lookups, transactions, and structured queries.
⏱️  Execution time: 0ms

📝 Example 2: Generate Embeddings

✅ Embed script saved
📊 Generated 2 embeddings
   Dimensions: 1536
⏱️  Execution time: 0ms

✅ All AI script examples finished!

💡 This example demonstrates:
   ✅ Chat completions with system/user messages
   ✅ Embedding generation for text
🧹 Cleaning up...
✅ Cleanup complete
🚀 ekoDB Go Complete Functions Example

📋 Demonstrates: FindAll, Group, Count, Multi-stage Pipelines

📋 Setting up complete test data...
✅ Created 5 products

📝 Example 1: FindAll + Group (Simple Aggregation)

✅ Function saved: Ildk-5bO5FbVcjPaHI4FiCyJYlPaf0iCrWMShM_RitUzKlIThDrCjpAntCRptI6Hj9QxHHpVMT9QAyrm6gJE7w
📊 Found 2 category stats

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories

📝 Example 4: Multi-Stage Pipeline (FindAll → Group → Count)

✅ Function saved
📊 Pipeline executed 3 stages


✅ All complete script examples finished!

💡 This example demonstrates ekoDB's function system:
   ✅ FindAll operations
   ✅ Group aggregations (Count, Average)
   ✅ Multi-stage pipelines (FindAll → Group → Count)
   ✅ Function management (save, call, delete)
🧹 Cleaning up...
✅ Cleanup complete
🚀 ekoDB Go CRUD Functions Example

📋 Setting up test data...
✅ Created 10 test users

📝 Example 1: List All Users

✅ Function saved
📊 Found 10 users
⏱️  Execution time: 0ms

📝 Example 2: Count Users by Status

✅ Function saved
📊 User counts by status:
   map[count:map[type:Integer value:7] status:map[type:String value:active]]
   map[count:map[type:Integer value:3] status:map[type:String value:inactive]]
⏱️  Execution time: 0ms

✅ All CRUD script examples finished!
🧹 Cleaning up...
✅ Cleanup complete
🚀 ekoDB Go KV Store & Wrapped Types Example

📋 Demonstrates:
   • Wrapped type field builders (UUID, Decimal, DateTime, etc.)
   • KV store operations (get, set, delete, exists, query)
   • KV operations within scripts
   • Combined wrapped types + KV workflows

📝 Example 1: Inserting Records with Wrapped Types

✅ Inserted order: focYY_ErcCVwbGLzGI42EIUVYiw02MtXeq3oEMm0gTdihEagr5vJrQp98qnteZB9ZeckRz0Oe6yD4v87lHHqSA
✅ Inserted 2 products with wrapped types

📝 Example 2: function with Wrapped Type Parameters

✅ Function saved: JtEZVReJo_zK88QxAFbyCkyl6hdN9_mqWos4Hgdfs2Uddw7QfGdrxcVgLF-8QyE9B8MRGI0HYBkcnSlHhu5lBg
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: map[type:Object value:map[role:admin userId:user_abc]]
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session
📝 Example 4: KV Operations in Functions

✅ Function saved: IFwsQiE2M_O3_i-_QigPD72qdickFRqUBij87veBd8mEKjOaE_tje2tb3TVMXQ6LMxXmeBw3su3h7vGKacub2w
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: Combined Wrapped Types + KV Function

✅ Function saved: Ai0aO3-RZhb3q7vcxDokI6-m6-xaraXRwIa66jVjaTqQ9-loIkncoEuFy7s_RyQlTgDEMN5T5MHSHLsaqlqTTQ
📊 Processed order with caching
⏱️  Stages executed: 3
⏱️  Execution time: 0ms

✅ All KV & Wrapped Types examples completed!

💡 Key takeaways:
   ✅ Use Field* helpers for type-safe wrapped values
   ✅ FieldDecimal() preserves precision (no floating point errors)
   ✅ KV store is great for caching and quick lookups
   ✅ StageKv*() functions work within scripts
🧹 Cleaning up...
✅ Cleanup complete

🚀 ekoDB Go Search Functions Example

📋 Setting up test data...
✅ Inserted 5 documents

📝 Example 1: List All Documents

✅ Function saved
📊 Found 5 documents
   1. map[type:String value:Getting Started with ekoDB] (map[type:String value:Database])
   2. map[type:String value:Introduction to Machine Learning] (map[type:String value:AI])
   3. map[type:String value:Database Design Principles] (map[type:String value:Database])
   4. map[type:String value:Vector Databases Explained] (map[type:String value:Database])
   5. map[type:String value:Natural Language Processing] (map[type:String value:AI])
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   map[category:map[type:String value:AI] count:map[type:Integer value:2]]
   map[category:map[type:String value:Database] count:map[type:Integer value:3]]
⏱️  Execution time: 0ms

✅ All search script examples finished!
🧹 Cleaning up...
✅ Cleanup complete
🚀 ekoDB Functions Example (Go Client)

✅ Client initialized

🧹 Cleaning up...
✅ Deleted collection
✅ Deleted test scripts

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

✅ Function saved: 3HDArrK4xrYkHCeJvmbb2VDRNacseWi43xFhf763VRbG5LbMRZ1WbtdQrrAt015Ap5ANUFCkolvrRmQ8O8ZbTg
📊 Found 5 records
⏱️  Execution time: 0ms

📝 Example 2: Parameterized Function

✅ Function saved
📊 Found 3 users (limited)
⏱️  Execution time: 0ms

📝 Example 3: Aggregation Function

✅ Function saved
📊 Statistics: 2 groups
   map[avg_score:map[type:Float value:60] count:map[type:Integer value:5] status:map[type:String value:active]]
   map[avg_score:map[type:Float value:50] count:map[type:Integer value:5] status:map[type:String value:inactive]]
⏱️  Execution time: 0ms

📝 Example 4: Function Management

📋 Total functions: 3
🔍 Retrieved function: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE operations require the encrypted ID
ℹ️  Only CALL can use either ID or label

📝 Example 5: Multi-Stage Pipeline

✅ Multi-stage script saved
📊 Pipeline executed 2 stages
⏱️  Total execution time: 0ms
📈 Stage breakdown:

📝 Example 6: Count Users

✅ Count script saved
📊 Total user count: 10
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Deleted collection
✅ Deleted test scripts

✅ All examples completed successfully!

💡 Key Advantages of Using the Client:
   • Automatic token management
   • Type-safe Stage builders
   • Built-in error handling
=== ekoDB Goal Template CRUD Example (Go) ===

--- Creating goal template ---
Created template: Data Migration (id: ilPE1pSA36atgxo7ksFu2SBV9LyOoD_7V1hbKKeWwLghZvRzW6GuGzu5h-WWySgh5sxGFtZ2RHX1Jp22HOxN0g)

--- Listing templates ---
Templates: map[count:1 items:[map[description:map[type:String value:Template for migrating data between schemas] id:ilPE1pSA36atgxo7ksFu2SBV9LyOoD_7V1hbKKeWwLghZvRzW6GuGzu5h-WWySgh5sxGFtZ2RHX1Jp22HOxN0g owner:map[type:Object value:map[key_id:3a0cdba0da7c060610042783cc758f1f key_label:default_admin]] steps:map[type:Array value:[map[description:Analyze source schema] map[description:Create target schema] map[description:Migrate records] map[description:Validate results]]] title:map[type:String value:Data Migration]]] total:1]

--- Getting template ---
Fetched: Data Migration

--- Updating template ---
Updated description: Updated: comprehensive data migration workflow

--- Deleting template ---
Template deleted successfully

✓ Goal template CRUD example completed
=== ekoDB Goals, Tasks & Agents Integration Example (Go) ===

--- Creating goal ---
Created goal: Deploy v2.0 (id: 9nFT7pU0nORfKNojN6QoR_e8U15GQHfHDUQU00cDlForW7qDMpv7pgwps3lzBP-o3S5b0NRIBrfhwHHfaDMcsQ)

--- Listing goals ---
Goals response: map[count:1 goals:[map[created_at:map[type:DateTime value:2026-11-29T16:20:07.920188+00:00] description:map[type:String value:Ship the v2.0 release to production] id:9nFT7pU0nORfKNojN6QoR_e8U15GQHfHDUQU00cDlForW7qDMpv7pgwps3lzBP-o3S5b0NRIBrfhwHHfaDMcsQ owner:map[type:Object value:map[key_id:3a0cdba0da7c060610042783cc758f1f key_label:default_admin]] status:map[type:String value:pending] steps:map[type:String value:[{"description":"Run integration tests"},{"description":"Build release artifacts"},{"description":"Deploy to staging"}]] title:map[type:String value:Deploy v2.0] updated_at:map[type:DateTime value:2026-11-29T16:20:07.920188+00:00]]] total:1]

--- Getting goal ---
Fetched goal: Deploy v2.0

--- Updating goal ---
Updated description: Ship the v2.0 release to production (with hotfix)

--- Searching goals ---
Search result: map[count:1 items:[map[_score:12.870000000000001 created_at:map[type:DateTime value:2026-11-29T16:20:07.920188+00:00] description:map[type:String value:Ship the v2.0 release to production (with hotfix)] id:9nFT7pU0nORfKNojN6QoR_e8U15GQHfHDUQU00cDlForW7qDMpv7pgwps3lzBP-o3S5b0NRIBrfhwHHfaDMcsQ owner:map[type:Object value:map[key_id:3a0cdba0da7c060610042783cc758f1f key_label:default_admin]] status:map[type:String value:pending] steps:map[type:String value:[{"description":"Run integration tests"},{"description":"Build release artifacts"},{"description":"Deploy to staging"}]] title:map[type:String value:Deploy v2.0] updated_at:map[type:DateTime value:2026-11-29T16:20:07.925375+00:00]]]]

--- Goal step lifecycle ---
Step 0 started
Step 0 completed
Step 1 started
Step 1 failed

--- Completing and approving goal ---
Goal status after complete: pending_review
Goal status after approve: in_progress

--- Testing GoalReject ---
Goal status after reject: failed

--- Creating task ---
Created task: Run benchmarks (id: pBh2PvmlI7X4WeheDw5fw9QDV82PtJDGz_LomdpzLKK0LnMD5oLGXvuSu5CkmDRcUCg2D_Lx53Gm3q3jrNI52Q)

--- Listing tasks ---
Tasks: map[count:1 items:[map[description:map[type:String value:Execute YCSB benchmarks against staging] due_at:map[type:String value:2026-11-30T11:20:07-05:00] id:pBh2PvmlI7X4WeheDw5fw9QDV82PtJDGz_LomdpzLKK0LnMD5oLGXvuSu5CkmDRcUCg2D_Lx53Gm3q3jrNI52Q name:map[type:String value:Run benchmarks] owner:map[type:Object value:map[key_id:3a0cdba0da7c060610042783cc758f1f key_label:default_admin]]]] total:1]

--- Getting task ---
Fetched task: Run benchmarks

--- Task lifecycle: start -> succeed ---
Task status: running
Task status: active

--- Task lifecycle: pause -> resume -> fail ---
Task status after pause: paused
Task status after resume: active
Task failed successfully

--- Due tasks ---
Due tasks: map[count:0 items:[]]

--- Deleting tasks ---
Tasks deleted

--- Creating agent ---
Created agent: benchmark-runner (id: mA4QR_aYHVPBrKuQb1TF1BhoRX5u2KI7XSpX1KNSN8ZheCi3J-H3zfMLRciBEc510pF0fcc2PobvCIzBUPFnJA)

--- Listing agents ---
Agents: map[count:1 items:[map[deployment_id:map[type:String value:deploy_prod_1] description:map[type:String value:Runs periodic benchmarks] id:mA4QR_aYHVPBrKuQb1TF1BhoRX5u2KI7XSpX1KNSN8ZheCi3J-H3zfMLRciBEc510pF0fcc2PobvCIzBUPFnJA llm_model:map[type:String value:gpt-6-luna] name:map[type:String value:benchmark-runner] owner:map[type:Object value:map[key_id:3a0cdba0da7c060610042783cc758f1f key_label:default_admin]] run_policy:map[type:String value:{"trigger":{"allow_write_operations":false,"write_tools":[]},"eval":{"allow_write_operations":false,"write_tools":[]},"customer":{"allow_write_operations":false,"write_tools":[]}}]]] total:1]

--- Getting agent by ID ---
Fetched agent: benchmark-runner

--- Getting agent by name ---
Agent by name: benchmark-runner

--- Updating agent ---
Updated agent description: Runs hourly YCSB benchmarks

--- Agents by deployment ---
Agents in deploy_prod_1: map[count:0 items:[]]

--- Deleting agent ---
Agent deleted

--- Deleting goal ---
Goal deleted

=== All goals, tasks & agents operations completed successfully ===
=== Join Operations Examples ===

Setting up sample data...
✅ Sample data created

1. Single collection join (users with departments):
Found 2 users with department data
  - Bob Smith: Sales
  - Alice Johnson: Engineering

2. Join with filtering:
Found 1 users in Engineering
  - Alice Johnson: Building A

3. Join with user profiles:
Found 2 users with profile data
  - Bob Smith: Sales Manager
  - Alice Johnson: Senior Software Engineer

4. Join orders with user data:
Found 2 completed orders
  - Laptop ($1200) by Alice Johnson
  - Mouse ($25) by Alice Johnson

5. Complex join with multiple conditions:
Found 2 users with example.com emails
  - Alice Johnson (alice@example.com): Building A
  - Bob Smith (bob@example.com): Building B

=== Cleanup ===
✅ Deleted test collections

✅ Join operations examples completed!
✓ Client created
✓ go_users_register saved
✓ go_users_login saved
✓ go_users_verify_token saved

=== Auth flow defined as pure stored functions ===
Call them like:
  POST /api/functions/go_users_register { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/go_users_login    { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/go_users_verify_token { "token": "<jwt>" }

✓ Cleaned up demo functions
=== ekoDB KV Links Integration Example (Go) ===

--- Inserting documents ---
Inserted doc1: Cvje2V9oX0TwRQ8w8bAvQBa2xGmC_0xdzndCfoZ2xrJvK1PS3qpArO6FJz6Pk1zqwdkArJ20hDo6ncO6_ipXvw
Inserted doc2: h2gzSCODtqCOCZpEBO8DmEtzcxEPr8Fp4pLr81HO6zAHfBspqAut5GHl1KVCI7DrgPFXG2uFTcCkf6DB9tgJFA

--- Setting KV entry ---
KV entry set: team:engineering:go

--- Linking KV key to documents ---
Linked doc1: map[]
Linked doc2: map[]

--- Getting links ---
Links for team:engineering:go: [map[collection:kv_links_example_go created_at:2026-11-29T16:20:09.424948Z document_id:h2gzSCODtqCOCZpEBO8DmEtzcxEPr8Fp4pLr81HO6zAHfBspqAut5GHl1KVCI7DrgPFXG2uFTcCkf6DB9tgJFA field_path:<nil> last_accessed:2026-11-29T16:20:09.425145Z metadata:map[]] map[collection:kv_links_example_go created_at:2026-11-29T16:20:09.424659Z document_id:Cvje2V9oX0TwRQ8w8bAvQBa2xGmC_0xdzndCfoZ2xrJvK1PS3qpArO6FJz6Pk1zqwdkArJ20hDo6ncO6_ipXvw field_path:<nil> last_accessed:2026-11-29T16:20:09.425145Z metadata:map[]]]

--- Unlinking doc2 ---
Unlink result: map[]

--- Verifying links after unlink ---
Links after unlink: [map[collection:kv_links_example_go created_at:2026-11-29T16:20:09.424659Z document_id:Cvje2V9oX0TwRQ8w8bAvQBa2xGmC_0xdzndCfoZ2xrJvK1PS3qpArO6FJz6Pk1zqwdkArJ20hDo6ncO6_ipXvw field_path:<nil> last_accessed:2026-11-29T16:20:09.425522Z metadata:map[]]]

--- Cleanup ---
Cleaned up all resources

=== All KV link operations completed successfully ===
✓ Client created

=== KV Set ===
✓ Set key: session:user123:go

=== KV Get ===
Retrieved value: map[type:Object value:map[userId:123 username:john_doe]]

=== KV Batch Set ===
✓ Batch set 3 keys
  cache:product:1:go: success
  cache:product:2:go: success
  cache:product:3:go: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  cache:product:1:go: map[name:Product 1 price:29.99]
  cache:product:2:go: map[name:Product 2 price:39.99]
  cache:product:3:go: map[name:Product 3 price:49.99]

=== KV Exists ===
Key exists: true

=== KV Find (Pattern Query) ===
Found 3 keys matching 'cache:product:.*:go'

=== KV Query (Alias for Find) ===
Total keys in store: 4

=== KV Delete ===
✓ Deleted key: session:user123:go
✓ Verified: Key exists after delete: false

=== KV Batch Delete ===
✓ Batch deleted 3 keys
  cache:product:1:go: deleted
  cache:product:2:go: deleted
  cache:product:3:go: deleted

✓ All KV operations completed successfully
=== KV Precision: Float vs Decimal ===

=== Test 1: Using Go Floats (LOSES PRECISION) ===
✓ Stored products with float prices

Retrieved float prices:
  Widget A: $29.99 (expected $29.99) ✓
  Widget B: $39.99 (expected $39.99) ✓
  Widget C: $49.99 (expected $49.99) ✓

=== Test 2: Using FieldDecimal() (PRESERVES PRECISION) ===
✓ Stored products with decimal prices

Retrieved decimal prices:
  Widget A: $29.99 (expected $29.99) ✓
  Widget B: $39.99 (expected $39.99) ✓
  Widget C: $49.99 (expected $49.99) ✓

=== Test 3: Sum Calculation Comparison ===
  Float sum: $119.97 (expected $119.97)
  Decimal sum: $119.97 (expected $119.97)

=== Test 4: Extreme Precision Example ===
  Float 0.1 + 0.2 = 0.29999999999999999 (should be 0.3)
  Decimal "0.30" = 0.30 (exact!)

=== Summary ===
✅ Use FieldDecimal() for monetary values, percentages, and
   any case where floating-point errors are unacceptable.
✅ FieldDecimal() stores values as strings internally,
   preserving exact precision across all operations.

=== Cleanup ===
✓ Cleaned up test keys
✓ Client created
✓ go_route_admin saved
✓ go_route_user_by_id saved
✓ go_route_user_posts saved
✓ go_route_org_create_member saved

Try them with curl:
  curl http://localhost:8080/api/route/users/admin
  curl http://localhost:8080/api/route/users/42
  curl http://localhost:8080/api/route/users/42/posts/7
  curl -X POST http://localhost:8080/api/route/orgs/acme/members \
       -H 'Content-Type: application/json' -d '{"name":"alice"}'

✓ Cleaned up demo functions
=== Query Builder Examples ===

Setting up test data...
✅ Test data created

1. Simple equality query:
Found 2 active users

2. Range query with sorting:
Found 3 users aged 18-65

3. String operations:
Found 2 users with @example.com emails

4. IN operator:
Found 2 privileged users

5. Complex query with multiple conditions:
Found 1 active US users over 21

6. Pagination:
Page 1: 2 users

7. NOT IN operator:
Found 3 valid users

8. Using bypass flags:
Found 2 users (bypassed cache)

=== Cleanup ===
✅ Deleted test collection

✅ Query Builder examples completed!
=== ekoDB Raw Completion Stream (SSE) Example ===

--- Basic SSE Raw Completion ---
Response: It depends on the context: **red, yellow, and blue** are the traditional primary colors for paint; **red, green, and blue** are the primary colors of light.

--- Structured Output via SSE ---
JSON response: [
  {"name": "Earth", "diameter_km": 12742},
  {"name": "Mars", "diameter_km": 6779},
  {"name": "Venus", "diameter_km": 12104}
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello!

=== Done ===
=== ekoDB Schedules Integration Example (Go) ===

--- Creating schedule ---
Created schedule: nightly-backup (id: cd14e4b2-8811-4c98-b5e7-5d048c449ee8)

--- Listing schedules ---
Schedules: map[count:1 schedules:[map[created_at:2026-11-29T16:20:14.879994Z created_by:map[key_id:3a0cdba0da7c060610042783cc758f1f key_label:default_admin] cron_expression:0 0 0 * * * description:Runs a database backup every night at midnight enabled:true function_label:schedule_noop_go_47052 id:cd14e4b2-8811-4c98-b5e7-5d048c449ee8 last_execution:<nil> name:nightly-backup next_execution:2026-11-30T00:00:00Z parameters:map[] stats:map[avg_execution_time_ms:0 failed_executions:0 last_error:<nil> successful_executions:0 total_executions:0] timezone:UTC updated_at:2026-11-29T16:20:14.879994Z]]]

--- Schedule stats ---
Active schedules: 0

--- Getting schedule ---
Fetched schedule: nightly-backup (cron: 0 0 0 * * *)

--- Updating schedule ---
Updated cron: 0 0 2 * * *

--- Triggering schedule ---
Trigger response: map[schedule_id:cd14e4b2-8811-4c98-b5e7-5d048c449ee8 status:triggered]

--- Pausing schedule ---
Schedule enabled: false

--- Resuming schedule ---
Schedule enabled: true

--- Deleting schedule ---
Schedule deleted

=== All schedule operations completed successfully ===
=== Schema Management Examples ===

1. Creating user schema with basic fields:
✅ User schema created

2. Creating product schema with text index:
✅ Product schema with indexes created

3. Creating document schema with vector index:
✅ Document schema with vector index created

4. Retrieving collection schema:
Schema fields: 4 fields
Schema version: 1

5. Retrieving collection metadata:
Collection has 4 fields

6. Creating employee schema with all constraint types:
✅ Employee schema with all constraints created

7. Updating constraints on an existing field:
status: required = true, enums = [active pending]
status after clearing: enums = []
✅ Constraints updated and read back

✅ Schema management examples completed!
=== Search Examples ===

Setting up test data...
✅ Test data created

1. Basic full-text search:
Found 2 results
  1. Score: 12.870
  2. Score: 6.270

2. Fuzzy search (typo tolerance):
Found 4 results with fuzzy matching
  1. Score: 13.200
  2. Score: 13.200
  3. Score: 13.200
  4. Score: 13.200

3. Search with field weights:
Found 4 results with weighted fields
  1. Score: 26.400
  2. Score: 26.400
  3. Score: 26.400
  4. Score: 26.400

4. Search with minimum score threshold:
Found 2 results with score >= 0.3
  1. Score: 6.600
  2. Score: 6.600

5. Search with stemming and exact match boosting:
Found 1 results (matches: work, working, worked)
  1. Score: 6.600

6. Vector search (semantic search):
Found 3 semantically similar documents
  1. Score: 0.757
  2. Score: 0.753
  3. Score: 0.721

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.501
  2. Score: 0.903
  3. Score: 0.288

8. Case-sensitive search:
Found 1 results (case-sensitive)
  1. Score: 13.200

9. Vector search with a metadata pre-filter (category = ml):
Found 2 documents in category "ml" (NLP excluded)
  1. Deep Learning Fundamentals (category: ml)
  2. Introduction to Machine Learning (category: ml)

Paired vector search: document=Rust Programming Answer, query=Rust Programming Question
Document search execution path: index
Query search execution path: index

✅ Search examples completed!
=== Cleanup ===
✅ Deleted test collections
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: map[id:ISUGKvQjHntH-ATo6PvnumCRcP6vQH4y0EyFNwXPWpce9cE8zsVQmxBSc2_bMLDUmOWfYP6dgQEx426f0qvIWg]

=== Find by ID ===
Found: map[active:map[type:Boolean value:true] categories:map[type:Array value:[electronics computers]] created_at:map[type:String value:2026-11-29T11:20:16-05:00] data:map[type:String value:aGVsbG8gd29ybGQ=] embedding:map[type:Array value:[0.1 0.2 0.3 0.4 0.5]] id:ISUGKvQjHntH-ATo6PvnumCRcP6vQH4y0EyFNwXPWpce9cE8zsVQmxBSc2_bMLDUmOWfYP6dgQEx426f0qvIWg metadata:map[type:Object value:map[key:value nested:map[deep:true]]] name:map[type:String value:Test Record] price:map[type:Float value:99.99] tags:map[type:Array value:[tag1 tag2 tag3]] user_id:map[type:String value:550e8400-e29b-41d4-a716-446655440000] value:map[type:Integer value:42]]

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Test Record
  value (Integer): 42
  active (Boolean): true
  price (Decimal): 99.990000
  created_at (DateTime): 2026-11-29 11:20:16 -0500 EST
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): [tag1 tag2 tag3]
  metadata (Object): map[key:value nested:map[deep:true]]
  embedding (Vector): [0.1 0.2 0.3 0.4 0.5]
  categories (Set): [electronics computers]
  data (Bytes): 11 bytes
Plain record: map[active:true categories:[electronics computers] created_at:2026-11-29T11:20:16-05:00 data:aGVsbG8gd29ybGQ= embedding:[0.1 0.2 0.3 0.4 0.5] id:ISUGKvQjHntH-ATo6PvnumCRcP6vQH4y0EyFNwXPWpce9cE8zsVQmxBSc2_bMLDUmOWfYP6dgQEx426f0qvIWg metadata:map[key:value nested:map[deep:true]] name:Test Record price:99.99 tags:[tag1 tag2 tag3] user_id:550e8400-e29b-41d4-a716-446655440000 value:42]

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: map[active:map[type:Boolean value:true] categories:map[type:Array value:[electronics computers]] created_at:map[type:String value:2026-11-29T11:20:16-05:00] data:map[type:String value:aGVsbG8gd29ybGQ=] embedding:map[type:Array value:[0.1 0.2 0.3 0.4 0.5]] id:ISUGKvQjHntH-ATo6PvnumCRcP6vQH4y0EyFNwXPWpce9cE8zsVQmxBSc2_bMLDUmOWfYP6dgQEx426f0qvIWg metadata:map[type:Object value:map[key:value nested:map[deep:true]]] name:map[type:String value:Updated Record] price:map[type:Float value:99.99] tags:map[type:Array value:[tag1 tag2 tag3]] user_id:map[type:String value:550e8400-e29b-41d4-a716-446655440000] value:map[type:Integer value:100]]

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: veX1o0mCQkZBJ8TBJg9SKFljn5BTRtcmgclQGkcuhGkJ8ukqt55K4TimQwpU3V_b4B2d23jS_6eX92cJNzNiVg

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 4 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket example completed successfully
🚀 ekoDB Go Client - Native SWR Function Examples

📋 Demonstrates:
   • Single-function SWR pattern (replaces 4-step pipeline)
   • Automatic cache checking, HTTP fetching, and cache setting
   • Built-in audit trail support
   • Duration string TTLs ('15m', '1h', '30s')
   • Multi-function pipeline integration
   • Dynamic TTL configuration


Example 1: Basic Native SWR
────────────────────────────────────────────────────────────────────────────────
Single function replaces KvGet → If → HttpRequest → KvSet pipeline
✓ Created native SWR script: github_user_native_go (GmgfppyihIf3tl8KfE0Pu_MEnHYP2hF5UkUS8_1qKqVAlu5hSGouEgBYvIfQZpuRpmasMRS_9vBRNwlJzw0jbw)

First call (cache miss - will fetch from GitHub API):
  Response time: 121ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 0ms
  Speedup: 0.0x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_go (QR5R56l3M57GBrrdqXH2PARmtolCD5CT_oqdGmlW9kRbEp5-xXUsoc1OqXrd78sEYyE_jZAzVShZqiKFqCn_CA)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_go' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_go (KeDbyoWtCOhhsdB2zcYOqzfXvchijGSIWdULj4O1K98dSbg5Ys4i2G7YdtNckBLDsrkxpPkgz337O9RXrRejiw)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_go' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_go (sOpRCfigGQPu1Pi1GTfcTcCy9I1rD9W1v9zFeQ4yvx4oYX0fSg2umEwmwtW4Fv0wzBrrEZFjWuTlN5a93hRdkg)
  ✓ Cached with TTL: 5m (5 minutes)
  ✓ Cached with TTL: 1h (1 hour)
  ✓ Cached with TTL: 30s (30 seconds)

================================================================================
✅ Key Benefits of Native SWR:
✅ Single function: Replaces 4-function cache-aside pattern
✅ Duration strings: Use '15m', '1h', '2h' instead of calculating seconds
✅ Built-in audit: Optional collection parameter for automatic logging
✅ Auto-enrichment: output_field populates params for downstream functions
✅ Transactional: Works correctly in both transactional and non-transactional contexts
✅ KV-optimized: Uses native KV store with proper TTL handling

=== Performance Comparison ===
Legacy Pattern: KvGet → If → HttpRequest → KvSet → Insert (5 functions)
Native SWR:     SWR → Insert (2 functions)
Result:         60% fewer functions, cleaner code, same behavior 🎯

🧹 Cleaning up...
✓ Deleted 4 test scripts

✅ All examples completed!
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_api_user_go (E1CDhNwCAO1ezmFh6TnacIXZ23dpiS69rrVPYBilHKd-mf2zFTyPJxIHFZFhmGln59NJA3BkG1LyCnVZU38OPA)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "cached_at": {
        "type": "DateTime",
        "value": "2026-11-29T16:20:18+00:00"
      },
      "data": {
        "type": "Object",
        "value": {
          "address": {
            "city": "Gwenborough",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "street": "Kulas Light",
            "suite": "Apt. 556",
            "zipcode": "92998-3874"
          },
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "email": "Sincere@april.biz",
          "id": 1,
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "username": "Bret",
          "website": "hildegard.org"
        }
      },
      "id": "1"
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 0ms (served from cache)
✓ Lightning fast cache hit

=== SWR Pattern Summary ===
✅ Cache miss → Fetch from API → Store in ekoDB
✅ Cache hit → Instant response from ekoDB
✅ TTL handles automatic cache invalidation
🧹 Cleaning up...
✓ Cleanup complete

✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: pwnIpjthDwMzs4OQ1M3SmCb8hH7eDn2OQ63CqMqs00rsuSDcbkeAX2Yd4R5oq_ddVDMr0Wjfd7O9lDLUcobC3g
Created Bob: $500 - ID: hdI4Q_m6ZiPL8bbsRrQbeypDmkXnuawPzjCm1yqjcoyfTViokdsbdD-Xk7GOygUEYUQhQjSr-PlNz0pqeFz1rQ

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): 97410f99-03e5-4bc8-a649-adb6911c036f

=== Example 2: Operations within Transaction ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

✓ Verified committed balances: Alice=$800, Bob=$700

=== Example 5: Rollback Demo ===
New transaction: 79682fea-14c7-4bfe-bd3b-20a31a675314
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Create User Function ===
Created user function with ID: bmUrfFNtLC_KIR7zYes7L2KhcQeKJPpgeq1eH9Tfgc7E0YkfWpFtzQD1ZEh55pXJUo1bQCkgpzHB-f-A67ro5Q

=== Get User Function ===
Retrieved: get_active_users_go - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 1 user functions:
  - get_active_users_go: Get Active Users

=== List User Functions by Tag ===
Found 1 user functions with 'users' tag:
  - get_active_users_go

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
=== WebSocket Chat Streaming Example (Go) ===

Created chat session: Cv-kZKR2er9uZVu_acrwht2FJgzkeB_k9aDrt90fUGokiJtUIZmHAp6ufjrFo8ux4Aha5TywL5Tw85E1A2N2tA

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is Paris.

--- Stream ended ---
Message ID: 8TksksDh2EDSpnckA99GXSW1h6OYWJPiggD2K4GgRMImexLOX6tmwKrpkCoJFSgCxCzT3_F-zVYPPuahlbhT3g
Execution time: 798ms
Token usage: {"cached_input_tokens":0,"completion_tokens":11,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":34}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is Paris....
=== WebSocket Subscription Example (Go) ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_go' ===
✓ Subscribed (subscription_id: sub_4e29b5078f074df2abcbe28db46ba160)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: dk65XzG4C3x7T6Fvdgpk-MUdPVtx4hz8Q1-_ts7If17br-TauBbD6o8jJtyyjxfl_t4zb79zFNyyZmkE3R92hQ

  📡 Notification received:
     Event:      insert
     Collection: ws_subscribe_example_go
     Record IDs: [dk65XzG4C3x7T6Fvdgpk-MUdPVtx4hz8Q1-_ts7If17br-TauBbD6o8jJtyyjxfl_t4zb79zFNyyZmkE3R92hQ]
     Timestamp:  2026-11-29T16:20:20.850911+00:00

Inserting record 2...
✓ Inserted: NwvrbGdLeQB8IAKyY9pPXpT_L7lOBCSJsdfDAFZHT1aRihcByAZXq_a2UiK7YYbn01C0GKGzAmnR-r4TgUr7Hg

  📡 Notification received:
     Event:      insert
     Record IDs: [NwvrbGdLeQB8IAKyY9pPXpT_L7lOBCSJsdfDAFZHT1aRihcByAZXq_a2UiK7YYbn01C0GKGzAmnR-r4TgUr7Hg]

=== Unsubscribing ===
✓ Unsubscribed

✓ WebSocket subscription example completed successfully
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: mfPOY1QCa6CInThWdRfeD2HuItjtS8S4jpo0e4cgtOZgRodIPYKooFpd1P_mr52yWAVnmxx92gpweY37pf2akA

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 5 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket TTL example completed successfully

💡 Note: Documents with TTL will automatically expire after the specified duration
Inserted with ripple: map[id:y8Wc-ufxXqupVw26zvIoxb9PyW-2-t_TCf0DqaMPdrhVU7Xl6UeWOwfkcZRmAu91o8bVdYRMcFOBz2_JNCud1g]
Inserted with bypass_ripple: map[id:KdE4oktqLdRiaRXTzt0xjyVUZ2vxOcgnekT6fh7Nj5f0aQdG9WKn0tPvqyEDNRUwduJpxu0-BvTigK7z7QUgwg]
Inserted with TTL and bypass_ripple: map[id:3s9KXyDOSGEqDIO3jrLxtUD_xAwm3QReifT18RJnkWfYgTH7TnS8DFVWyCztpMwmq1fJY8Cu1SlM0GZK3FWD7g]
Updated with bypass_ripple: map[id:y8Wc-ufxXqupVw26zvIoxb9PyW-2-t_TCf0DqaMPdrhVU7Xl6UeWOwfkcZRmAu91o8bVdYRMcFOBz2_JNCud1g name:map[type:String value:Product 1] price:map[type:Integer value:150]]
Deleted with bypass_ripple
Batch inserted with bypass_ripple: 2 records
Upserted with bypass_ripple: map[id:custom-id]
Client created

Setting up test data...
Inserted 4 test users

Example 1: Select specific fields (id, name, email only)
  Found 3 active users
  Fields returned: [email id name]
  First user: Dave Brown <dave@example.com>

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: [age avatar_url bio created_at email id name status user_role]

Example 3: Complex query with projection (active users, ages 18-65)
  Found 3 active users (ages 18-65)
    - Dave Brown (age 45)
    - Alice Johnson (age 30)
    - Bob Smith (age 25)

Example 4: Query inactive users with profile fields
  Found 1 inactive users
    - Carol White: Manager

Example 5: Compare full vs projected data
  Full query:
    - 12 fields per record
    - Fields: [age api_key avatar_url bio created_at email id name password secret_token status user_role]
  Projected query:
    - 3 fields per record
    - Fields: [email id name]
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
✅ All Go integration tests complete!
📦 Building TypeScript client library...

> @ekodb/ekodb-client@0.35.0 prepare
> npm run build


> @ekodb/ekodb-client@0.35.0 build
> tsc


up to date, audited 44 packages in 891ms

12 packages are looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

> @ekodb/ekodb-client@0.35.0 build
> tsc

✅ TypeScript client built!

added 1 package, removed 1 package, and audited 13 packages in 699ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 3 packages have install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.35.0 (prepare: npm run build)
npm warn install-scripts   esbuild@0.28.1 (postinstall: node install.js)
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.
Admin permissions read successfully
=== ekoDB Advanced CRUD Example (TypeScript) ===

--- Inserting base record ---
Inserted: yScsqELMC1SaqAGl7L5-YU8Om9yf88bzLwGjZgYDacZ0rebr0xDQADWVi0vTwqqwZQ3js-W1y1mI-MkvL6dfnQ

--- updateWithAction: increment ---
Score after increment: 150

--- updateWithAction: push ---
Tags after push: ["beginner","pro"]

--- updateWithAction: clear ---
temp_data after clear: null

--- updateWithActionSequence: multiple atomic actions ---
After sequence - score: 160, lives: 2, tags: ["beginner","pro","veteran"]

--- Cleanup ---
Deleted collection

=== All advanced CRUD operations completed ===
✓ Client created

=== Batch Insert ===
✓ Batch inserted 5 records
✓ Verified: Found 5 total records in collection

=== Batch Update ===
✓ Batch updated 3 records

=== Batch Delete ===
✓ Batch deleted 3 records

=== Cleanup ===
✓ Deleted collection

✓ All batch operations completed successfully
=== ekoDB Advanced Chat Features Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: Re0KT833XL-Lgn8Fn77uo2ruMyF0-XkWU1kLtogCaElN9Dvfebct0Vz7MBj8jotIfHfgse6k0cGws0W08Lj80Q

=== Sending Initial Message ===
✓ Message sent
  Response: The available product is **ekoDB**, described as a high-performance database product, priced at **$99**.

✓ Second message sent

=== Feature 1: Regenerate AI Response ===
✓ Message regenerated
  New response: ekoDB is priced at **99**. The context doesn’t specify a currency.

=== Feature 2: Edit Message ===
✓ Message content updated

=== Feature 3: Mark Message as Forgotten ===
✓ Message marked as forgotten (excluded from LLM context)

✓ Message unmarked as forgotten

=== Feature 4: Merge Chat Sessions ===
✓ Created second session: G11HkIgb1xZtDnNJERftq_yWak2uaOpcPSC2cXfYFaZluIINP2mI6lOtYWKg54UyWlDQ-vvXuSsXH3WXh5T7tQ
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: G11HkIgb1xZtDnNJERftq_yWak2uaOpcPSC2cXfYFaZluIINP2mI6lOtYWKg54UyWlDQ-vvXuSsXH3WXh5T7tQ
✓ Deleted chat session: Re0KT833XL-Lgn8Fn77uo2ruMyF0-XkWU1kLtogCaElN9Dvfebct0Vz7MBj8jotIfHfgse6k0cGws0W08Lj80Q
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: 2058GRlUnslx2c4ybl5o-L9IL-8kLg87kfbD8-xazB8BxEayBJRoSHV0I1AWkkjqVpuwY-8ayrFpwbAc08t-qQ

=== Sending Chat Message ===
Message ID: 6sLGb7Q6KeGkA6m4N3nLKNQpwLElxq3ePOr9nwy3QFzuDyyTpFGQgMO52C5MyPcYErdomfrlgnCEXNVOuEEInQ

=== AI Response ===
- **ekoDB** — $99
- **ekoDB Pro** — $299
- **ekoDB Cloud** — $499

=== Context Used (3 snippets) ===
  Snippet 1: {
  collection: 'client_chat_basic_ts',
  record: {
    id: 'CE-Hb_Nd_SMK7q2nH_iLwZCs3FGrQrdV7rDWheqnRTj-_1xtr33vaVVy9_a9AuBxZA4b8qTMnOWseOKEqAEydQ',
    description: 'Enterprise edition product with advanced features',
    price: 299,
    name: 'ekoDB Pro'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 2: {
  collection: 'client_chat_basic_ts',
  record: {
    description: 'A high-performance database product with AI capabilities',
    id: 'f8MFST7n2IJFLkOfvTn0g2rfNDd47JHYj5nwJtfOWJ3Yda27tS3cEMeraVcoOmFNZV0aiCUX__AOsG_p2ry1PQ',
    name: 'ekoDB',
    price: 99
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 3: {
  collection: 'client_chat_basic_ts',
  record: {
    id: 'iJ6J97w00nnOKaKMRh1w9kX5NjipP3QZMCJRQ7WiYFygLZy4nLHs3NmkwnQxFIM49xpXRc67uC2GM1SdN1YDUg',
    name: 'ekoDB Cloud',
    description: 'Fully managed cloud database service product',
    price: 499
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}

Execution Time: 732ms

=== Token Usage ===
Prompt tokens: 13726
Completion tokens: 32
Total tokens: 13758

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
=== ekoDB Chat Message Stream (SSE) Example (TypeScript) ===

Created session: dZjlmZWjOeES0h-DmEAKz1iwCzPUK_LUzlr6maCktfBTo4ntevDVHqSAydx73BPSrooJNvbxbq6dVFYq-YF52g

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}**ekoDB** is a database/backend platform for applications. It’s generally described as a real-time, NoSQL-style service: apps can store and retrieve data through an API, without managing a traditional database server themselves.

There are multiple projects with similar names, so if you share where you encountered “ekoDB,” I can identify the specific one.

--- Stream complete ---
Message ID: lFZzLnF8TEzCBx2jgqEFXwWuFvs5ORSS9QQ9T3X0yUd80NcRtyNao62BdIyacua55_QbVCLSINDjHVYlLIl7mQ
Execution time: 5983ms
Context window: 128000 tokens

✓ Chat message stream example completed
✓ Client created

=== List Chat Models ===
Available chat models by provider:
  openai:
    - tts-1-hd-1106
    - gpt-realtime-mini
    - gpt-5.4
    - gpt-4o-transcribe-diarize
    - gpt-image-1-mini
    - gpt-image-1.5
    - gpt-5.1-2025-11-13
    - gpt-5.6-terra
    - text-embedding-3-small
    - gpt-audio-1.5
    - gpt-6-astra
    - gpt-6.1-terra
    - gpt-6.1-sol-healthcare
    - gpt-6.2-sol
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
    - o3-2025-04-16
    - gpt-5.2-2025-12-11
    - chatgpt-image-latest
    - gpt-4.1-mini
    - gpt-4o-mini
    - gpt-image-2.5-sunburst
    - gpt-image-2.5-flare-2026-09-08
    - gpt-6-luna
    - gpt-6-astra-healthcare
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
  anthropic:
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
    - claude-sonnet-4-5-20250929
  gemini:
    - gemini-2.5-flash
    - gemini-2.5-pro
    - gemini-2.5-flash-preview-tts
    - gemini-2.5-pro-preview-tts
    - gemma-4-26b-a4b-it
    - gemma-4-31b-it
    - gemini-flash-latest
    - gemini-flash-lite-latest
    - gemini-pro-latest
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
    - genie-4
    - gemini-robotics-er-2-streaming-preview
    - gemini-3.5-live-translate-preview
    - lyria-realtime-exp
    - gemini-decision-1
Provider status:
  anthropic: ok 15 models
  gemini: ok 65 models
  openai: ok 103 models
  perplexity: not_configured (unverified) No Perplexity API Key

=== Get Specific Provider Models ===
OpenAI models: tts-1-hd-1106, gpt-realtime-mini, gpt-5.4, gpt-4o-transcribe-diarize, gpt-image-1-mini, gpt-image-1.5, gpt-5.1-2025-11-13, gpt-5.6-terra, text-embedding-3-small, gpt-audio-1.5, gpt-6-astra, gpt-6.1-terra, gpt-6.1-sol-healthcare, gpt-6.2-sol, gpt-4o-mini-transcribe-2025-12-15, gpt-5-2025-08-07, tts-1-1106, gpt-5.5-pro, gpt-5-pro-2025-10-06, chat-latest, gpt-5.2-pro-2025-12-11, gpt-4o-mini-transcribe-2025-03-20, gpt-audio-2025-08-28, gpt-5.4-pro-2026-03-05, gpt-realtime-translate, gpt-5.6-sol, gpt-5.5-pro-2026-04-23, gpt-6.2-astra, gpt-6.2-astra-healthcare, gpt-realtime-2.1-mini, tts-1, gpt-5-mini, omni-moderation-2024-09-26, gpt-5-mini-2025-08-07, gpt-realtime-2025-08-28, gpt-5.4-2026-03-05, gpt-live-transcribe, gpt-5-nano, gpt-5.6-luna, gpt-image-2.5-sunburst-2026-09-08, gpt-image-2.6-flare, gpt-5.4-mini-2026-03-17, gpt-image-2, gpt-5.4-pro, gpt-realtime-mini-2025-12-15, text-embedding-ada-002, gpt-4o-mini-tts, gpt-4o-2024-08-06, o3, gpt-realtime-2.1, gpt-4.1, gpt-5.5, text-embedding-3-large, gpt-6-sol, gpt-live-1.1, o3-2025-04-16, gpt-5.2-2025-12-11, chatgpt-image-latest, gpt-4.1-mini, gpt-4o-mini, gpt-image-2.5-sunburst, gpt-image-2.5-flare-2026-09-08, gpt-6-luna, gpt-6-astra-healthcare, gpt-5-nano-2025-08-07, gpt-audio-mini, gpt-4o-mini-tts-2025-03-20, gpt-5.2, gpt-4.1-mini-2025-04-14, gpt-4.1-2025-04-14, gpt-4o-mini-2024-07-18, gpt-5.4-nano-2026-03-17, gpt-4o-transcribe, gpt-image-2.5-flare, gpt-6.1-sol, gpt-6.2-sol-healthcare, gpt-4o-2024-11-20, omni-moderation-latest, gpt-realtime, tts-1-hd, gpt-realtime-1.5, gpt-realtime-2, gpt-5-search-api, gpt-5.5-2026-04-23, gpt-5.1, whisper-1, gpt-5.4-mini, gpt-5-pro, gpt-realtime-whisper, gpt-5.2-pro, gpt-live-1, gpt-image-2.6-sunburst, gpt-4o, gpt-4o-mini-tts-2025-12-15, gpt-image-2-2026-04-21, gpt-4o-mini-transcribe, gpt-audio, gpt-5.4-nano, gpt-5.3-codex, gpt-5, gpt-audio-mini-2025-12-15, gpt-transcribe, gpt-5-search-api-2025-10-14

=== Get Anthropic Models ===
Anthropic models: claude-fable-5-2, claude-haiku-5-5, claude-sonnet-5-5, claude-opus-5-5, claude-fable-5-1, claude-opus-5, claude-sonnet-5, claude-fable-5, claude-opus-4-8, claude-opus-4-7, claude-sonnet-4-6, claude-opus-4-6, claude-opus-4-5-20251101, claude-haiku-4-5-20251001, claude-sonnet-4-5-20250929

=== Get Non-Existent Provider ===
Expected error for non-existent provider: EkoDBApiError: Request failed with status 404: {"error":"Unknown provider 'nonexistent_provider_xyz'","error_kind":"unknown_provider"}

✓ Chat Models example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: TwfAL6ZWAK4HUNtv0TqAkjtAhHC66Gca9kVjvItAluTdi8his_2g6ukaadBTkBuqh1Vbs7FSd3rqVdhX_fz09A

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, a high-performance database product, priced at **$99**.

✓ Message 2 sent
  Response: ekoDB is priced at **$99**.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: SmwqvZFZBZ5AodvF8h3E9TVhcC7HDwGs8ltl9pSxDS1w8_4p8TJ6KtZMsJaY6S02Ikp8j5Tuc5bAHA1lqvzlFA
  Parent: TwfAL6ZWAK4HUNtv0TqAkjtAhHC66Gca9kVjvItAluTdi8his_2g6ukaadBTkBuqh1Vbs7FSd3rqVdhX_fz09A

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: SmwqvZFZBZ5AodvF8h3E9TVhcC7HDwGs8ltl9pSxDS1w8_4p8TJ6KtZMsJaY6S02Ikp8j5Tuc5bAHA1lqvzlFA (Untitled)
  Session 2: TwfAL6ZWAK4HUNtv0TqAkjtAhHC66Gca9kVjvItAluTdi8his_2g6ukaadBTkBuqh1Vbs7FSd3rqVdhX_fz09A (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: SmwqvZFZBZ5AodvF8h3E9TVhcC7HDwGs8ltl9pSxDS1w8_4p8TJ6KtZMsJaY6S02Ikp8j5Tuc5bAHA1lqvzlFA

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: ICDvPD7KpCtjvm1yj2XdVbJw2pHKUBj64_EFG3PBDi9w95jVx1A6dzg4lNCpsi7dGvdSIFujlKx_JqUq4O476Q

=== List Collections ===
Total collections: 17
Sample collections: chat_turns__ek0_testing,chat_tasks__ek0_testing,schema_employees_client_go,schedules__ek0_testing,chat_agent_configs__ek0_testing

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
✓ Client created

=== Check Collection Exists (Before Creation) ===
Collection 'collection_utils_test_ts' exists: false

=== Creating Test Documents ===
Created 5 test documents

=== Check Collection Exists (After Creation) ===
Collection 'collection_utils_test_ts' exists: true

=== Count Documents ===
Document count in 'collection_utils_test_ts': 5

=== Check Non-Existent Collection ===
Collection 'nonexistent_collection_xyz' exists: false

=== Cleanup ===
Deleted collection 'collection_utils_test_ts'

✓ Collection Utilities example complete
✓ Client created
✓ conc_demo_pay saved
✓ conc_demo_rl_fail saved
✓ conc_demo_rl_skip saved
✓ conc_demo_lock saved

Invoke them like:
  POST /api/functions/conc_demo_pay_ts_56246_1795969248887 { "idempotency_key": "...", "amount": 100 }
  POST /api/functions/conc_demo_rl_fail_ts_56246_1795969248887 { "user_id": 42 }
  POST /api/functions/conc_demo_rl_skip_ts_56246_1795969248887 { "user_id": 42 }
  POST /api/functions/conc_demo_lock_ts_56246_1795969248887 { "resource": "queue:drain" }

✓ Cleaned up demo functions
=== ekoDB Convenience Methods Example ===

=== Native Object Creation ===
✓ Created record with plain object: {
  id: 'kZ4TR-PY3ZlfPNeigq4Y-WWSgI0JyEq0y6VC2dp6Hups7T8pXLWvb9X-zDpPQTb9vaO_WT6xbIXcfgCct_a9cQ'
}

=== Upsert Operation ===
✓ First upsert (update): {
  email: { type: 'String', value: 'alice.j@newdomain.com' },
  age: { type: 'Integer', value: 29 },
  active: { type: 'Boolean', value: true },
  name: { type: 'String', value: 'Alice Johnson' },
  id: 'kZ4TR-PY3ZlfPNeigq4Y-WWSgI0JyEq0y6VC2dp6Hups7T8pXLWvb9X-zDpPQTb9vaO_WT6xbIXcfgCct_a9cQ'
}
✓ Second upsert (insert): { id: 'new-user-id' }

=== Find One Operation ===
✓ Found user by email: {
  name: { value: 'Alice Johnson', type: 'String' },
  email: { value: 'alice.j@newdomain.com', type: 'String' },
  id: 'kZ4TR-PY3ZlfPNeigq4Y-WWSgI0JyEq0y6VC2dp6Hups7T8pXLWvb9X-zDpPQTb9vaO_WT6xbIXcfgCct_a9cQ',
  age: { type: 'Integer', value: 29 },
  active: { value: true, type: 'Boolean' }
}
✓ User not found (as expected)

=== Exists Check ===
✓ Record exists: true
✓ Fake record exists: false (should be false)

=== Pagination ===
✓ Inserted 25 records for pagination
✓ Page 1: 10 records (expected 10)
✓ Page 2: 10 records (expected 10)
✓ Page 3: 7 records (expected ~7)

=== Cleanup ===
✓ Deleted collection

✅ All convenience methods demonstrated successfully!
✓ Client created
✓ crypto_demo_hmac_ts saved
✓ crypto_demo_aes_ts saved
✓ crypto_demo_uuid_ts saved
✓ crypto_demo_totp_ts saved
✓ crypto_demo_encoding_ts saved

Invoke them with:
  POST /api/functions/crypto_demo_hmac_ts { "payload": "hi" }
  POST /api/functions/crypto_demo_aes_ts { "plaintext": "secret" }
  POST /api/functions/crypto_demo_uuid_ts
  POST /api/functions/crypto_demo_totp_ts
  POST /api/functions/crypto_demo_encoding_ts { "title": "Héllo World" }

✓ Cleaned up demo functions
=== Distinct Values Example ===

Inserting sample products...
Inserted 8 products

=== Distinct Categories (all products) ===
Found 3 distinct categories:
  - books
  - clothing
  - electronics

=== Distinct Statuses (all products) ===
Found 3 distinct statuses:
  - active
  - archived
  - discontinued

=== Distinct Statuses in Electronics ===
Found 2 distinct statuses for electronics:
  - active
  - discontinued

Cleanup done.
✓ Client created

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: YAE0E_73Y0VHNI1WXoA-ZeWc2rNOvUbttxhK_2vGb5j-Rtz149agpOToO8dUjQDU-P3hw6Ca4EYkgAX_C4y5vg

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: rW9dJ-wk1GSLSId-AKP0GwBzAXVcDkHU7_UQFXk2Dftazi_IRf1XSDtj2jJpCQdaNp3R_ZEC6MqMnEgI_54hAQ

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
=== ekoDB as Edge Cache - Simple Example ===

Creating edge cache function...
✓ Edge cache script created: V4-_UOv40Jo8mVRqZ52FkiPR1StiTqpvceVyR1ZH0WMLXs4sDgVwYyDyJhvegVvmWGrjwn2nexBA5Rqx5QCGeA

Call 1: Cache miss (fetches from API)
Response time: 74ms
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "name": "Leanne Graham",
          "username": "Bret",
          "website": "hildegard.org",
          "company": {
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets"
          },
          "address": {
            "street": "Kulas Light",
            "suite": "Apt. 556",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "city": "Gwenborough",
            "zipcode": "92998-3874"
          },
          "phone": "1-770-736-8031 x56442",
          "id": 1,
          "email": "Sincere@april.biz"
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}

Call 2: Cache hit (served from ekoDB)
Response time: 1ms (74x faster!)
Result: {
  "records": [
    {
      "value": {
        "value": {
          "name": "Leanne Graham",
          "username": "Bret",
          "website": "hildegard.org",
          "company": {
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets"
          },
          "address": {
            "street": "Kulas Light",
            "suite": "Apt. 556",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "city": "Gwenborough",
            "zipcode": "92998-3874"
          },
          "phone": "1-770-736-8031 x56442",
          "id": 1,
          "email": "Sincere@april.biz"
        },
        "type": "Object"
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}

=== The Magic ===
- Your DATABASE is your EDGE
- No Redis needed
- No CDN needed
- No cache invalidation logic needed (TTL handles it)
- With ripples: All nodes auto-sync cache
- One service: Database + Cache + Edge Functions

✓ Example complete!

=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user
✅ Saved composed function: get_user_wrapper (calls fetch_user + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"value":"User 1","type":"String"}
   Department: {"type":"String","value":"engineering"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user (uses KV)
✅ Saved SWR function using composition: swr_user

First call (cache miss - will fetch from API):
   ⏱️  Duration: 63ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "website": "hildegard.org",
      "email": "Sincere@april.biz",
      "company": {
        "catchPhrase": "Multi-layered client-server neural-net",
        "name": ...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "website": "hildegard.org",
      "email": "Sincere@april.biz",
      "company": {
        "catchPhrase": "Multi-layered client-server neural-...
   🚀 Cache speedup: 63.0x faster!

📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user
✅ Level 2 function: fetch_slim_user (calls validate_user)
✅ Level 3 function: get_verified_user (calls fetch_slim_user)

📊 Result from 3-level nested composition:
   Records: 1
   Name: User 1
   Department: engineering

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow


✅ All composition examples completed!
client_function_contract: ok
🚀 ekoDB TypeScript Advanced Functions Example

📋 Setting up test data...
✅ Created 8 products

📝 Example 1: List All Products

✅ Function saved
📊 Found 8 products
⏱️  Execution time: 0ms

📝 Example 2: Group Products by Category

✅ Function saved
📊 Category breakdown:
   {"avg_price":{"type":"Float","value":365.6666666666667},"count":{"type":"Integer","value":3},"category":{"type":"String","value":"Furniture"}}
   {"count":{"type":"Integer","value":5},"category":{"type":"String","value":"Electronics"},"avg_price":{"value":367,"type":"Float"}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All advanced script examples finished!
🚀 ekoDB TypeScript AI Functions Example

📋 Setting up test data...
✅ Created 2 articles

📝 Example 1: Simple Chat Completion

✅ Chat script saved
🤖 AI Response:
   Vector databases are designed to store and search **embeddings**—numerical representations of text, images, audio, or other data. Their main benefits include:

- **Semantic search:** Find items with similar meaning, even when they don’t share the same keywords.
- **Fast similarity search at scale:** Efficiently search large collections of high-dimensional vectors.
- **Support for AI applications:** Make it easier to build retrieval-augmented generation (RAG), recommendations, image search, and deduplication systems.
- **Metadata filtering:** Narrow similarity searches by attributes such as date, category, or access permissions.
- **Flexible data types:** Search across embeddings from text, images, audio, and other sources.

They’re usually best used alongside a traditional database: the vector database handles similarity search, while a relational or document database handles structured data and transactions.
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
🚀 ekoDB TypeScript Complete Functions Example

📋 Demonstrates: FindAll, Group, Count, Multi-stage Pipelines

📋 Setting up complete test data...
✅ Created 5 products

📝 Example 1: FindAll + Group (Simple Aggregation)

✅ Function saved: PVLRAA0rUEtP69gtsSDsYzYrNM9-NcpsCi2ZCRtZnzmp-gehnuUSQipptPTioQ7x33gVToKqHWPmWhwNJnwOtg
📊 Found 2 product groups
   {"avg_price":{"type":"Float","value":474},"category":{"type":"String","value":"Furniture"},"count":{"value":2,"type":"Integer"}}
   {"avg_price":{"type":"Float","value":575.6666666666666},"category":{"value":"Electronics","type":"String"},"count":{"type":"Integer","value":3}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {"category":{"value":"Electronics","type":"String"},"count":{"type":"Integer","value":3}}
   {"count":{"type":"Integer","value":2},"category":{"value":"Furniture","type":"String"}}
⏱️  Execution time: 0ms

📝 Example 4: High Rating Products

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 5: UserFunction with Parameter Definition

✅ Function saved
📊 Found 5 products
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
🚀 ekoDB TypeScript CRUD Functions Example

📋 Setting up test data...
✅ Created 10 test users

📝 Example 1: List All Users

✅ Function saved
📊 Found 10 users
⏱️  Execution time: 0ms

📝 Example 2: Count Users by Status

✅ Function saved
📊 User counts by status:
   active: 7 users
   inactive: 3 users
⏱️  Execution time: 0ms

📝 Example 3: Average Score by Role

✅ Function saved
📊 Average score by role:
   {"role":{"value":"user","type":"String"},"count":{"type":"Integer","value":7},"avg_score":{"value":70,"type":"Float"}}
   {"count":{"value":3,"type":"Integer"},"role":{"value":"admin","type":"String"},"avg_score":{"type":"Float","value":20}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All CRUD script examples finished!
🚀 ekoDB TypeScript KV Store & Wrapped Types Example

📋 Demonstrates:
   • Wrapped type field builders (UUID, Decimal, DateTime, etc.)
   • KV store operations (get, set, delete, exists, query)
   • KV operations within scripts
   • Combined wrapped types + KV workflows

📝 Example 1: Inserting Records with Wrapped Types

✅ Inserted order: fo8kE6QmScDaI2hBJiFVbqdzDHts5Yv6pqFNry4WUy6q4zppAc9PznUM9xAgb8KEvrUrLgHFEzveC2uQOys8WQ
✅ Inserted 2 products with wrapped types

📝 Example 2: UserFunction with Wrapped Type Parameters

✅ Function saved: B243ucVRisrwfxWDfl1WpSUCanQ0OruNiqJ4MBKU1n85Ymnpp0o3lIyZfXf5AGpf5LYPbacLvSXF4KUtDUkD2g
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"value":{"role":"admin","userId":"user_abc"},"type":"Object"}
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: 9n9F3rKjbqBrAFSikJMaHhYdvPoNE6R7cxhf_M_3IWilKTF0Jte5-6w-GjK-ZVJXmMeyOWrQorDb-EmEwCUpCQ
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 6: Combined Wrapped Types + KV Function

✅ Function saved: YwmZU7vJx7YNSNowY08H2ZCVymJLzzg0aLJURvOdQwnoZUnFriBN_A_9S55GTZVe5gZ4ahqqgl5mhRCSCdEp0A
📊 Processed order with caching
⏱️  Stages executed: 3
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All KV & Wrapped Types examples completed!

💡 Key takeaways:
   ✅ Use Field.* helpers for type-safe wrapped values
   ✅ Field.decimal() preserves precision (no floating point errors)
   ✅ KV store is great for caching and quick lookups
   ✅ Stage.kv*() functions work within scripts
   ✅ Combine KV caching with collection inserts for real workflows
🚀 ekoDB TypeScript Search Functions Example

📋 Setting up test data...
✅ Inserted 5 documents

📝 Example 1: List All Documents

✅ Function saved
📊 Found 5 documents
   1. Database Design Principles (Database)
   2. Getting Started with ekoDB (Database)
   3. Introduction to Machine Learning (AI)
   4. Natural Language Processing (AI)
   5. Vector Databases Explained (Database)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   {"count":{"type":"Integer","value":3},"category":{"value":"Database","type":"String"}}
   {"count":{"value":2,"type":"Integer"},"category":{"value":"AI","type":"String"}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search script examples finished!
🚀 ekoDB Functions Example (TypeScript)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

✅ Function saved: ZZLOYj1AHu95Zyg5FXz6sJuX-JzmvSnrIZqc7MfCIaVB2M0LFUNJHm49y5yVjTsFjqBKfkSSSeORGuLubIq6Xg
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: B_Ve2ztlpqyzMwg12TTtFtVKRm0hdeEg28p0OTblQjTC-Y11i9lOSPxG3wNB1FTLMlneupDK1RxuxMPAKfOkHQ
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: kXRYAno1GhwViF7xKne8uXw1tKRfFWpzYEcH0N2qAiRQDuP1zF4UExY7QFaUlqOnZaDyt8ovTpWj4USVzZC8WQ
📊 Statistics: 2 groups
   {"count":{"value":5,"type":"Integer"},"status":{"value":"inactive","type":"String"},"avg_score":{"value":50,"type":"Float"}}
   {"count":{"type":"Integer","value":5},"status":{"value":"active","type":"String"},"avg_score":{"value":60,"type":"Float"}}

📝 Example 4: UserFunction Management

📋 Total scripts: 5
🔍 Retrieved script: Get Active Users
✏️  function updated
🗑️  function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.

✅ All examples completed!
=== ekoDB Goal Template CRUD Example (TypeScript) ===

--- Creating goal template ---
Created template: Data Migration (id: JO9BDzP5fZ0dRlQHUHFmAzJJul6ZLB9_zDub20gEJS_tVquvPJSU2XT8EQLVkGExMQrM-uVZoPNT1uQl5mLm7w)

--- Listing templates ---
Templates: {
  count: 1,
  items: [
    {
      description: [Object],
      id: 'JO9BDzP5fZ0dRlQHUHFmAzJJul6ZLB9_zDub20gEJS_tVquvPJSU2XT8EQLVkGExMQrM-uVZoPNT1uQl5mLm7w',
      owner: [Object],
      steps: [Object],
      title: [Object]
    }
  ],
  total: 1
}

--- Getting template ---
Fetched: Data Migration

--- Updating template ---
Updated description: Updated: comprehensive data migration workflow

--- Deleting template ---
Template deleted successfully

✓ Goal template CRUD example completed
=== ekoDB Goals, Tasks & Agents Example (TypeScript) ===

--- Creating goal ---
Created goal: Deploy v2.0 (id: 5BEc7BNVcif8WQvQ2-c92jK1QX-ywxgMgkoNz6uyvuJXDhOigT48Iv7GMlEGl_2qspVcz0sOjtG6Ph7nX7rGKg)

--- Listing goals ---
Goals: {
  "count": 1,
  "goals": [
    {
      "created_at": {
        "type": "DateTime",
        "value": "2026-11-29T16:20:59.670696+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 to production"
      },
      "id": "5BEc7BNVcif8WQvQ2-c92jK1QX-ywxgMgkoNz6uyvuJXDhOigT48Iv7GMlEGl_2qspVcz0sOjtG6Ph7nX7rGKg",
      "owner": {
        "type": "Object",
        "value": {
          "key_id": "3a0cdba0da7c060610042783cc758f1f",
          "key_label": "default_admin"
        }
      },
      "status": {
        "type": "String",
        "value": "pending"
      },
      "steps": {
        "type": "String",
        "value": "[{\"description\":\"Run test suite\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"
      },
      "title": {
        "type": "String",
        "value": "Deploy v2.0"
      },
      "updated_at": {
        "type": "DateTime",
        "value": "2026-11-29T16:20:59.670696+00:00"
      }
    }
  ],
  "total": 1
}

--- Getting goal ---
Fetched: Deploy v2.0

--- Updating goal ---
Updated description: Ship version 2.0 with hot-fix patches

--- Searching goals ---
Search results: {
  "count": 1,
  "items": [
    {
      "_score": 12.870000000000001,
      "created_at": {
        "type": "DateTime",
        "value": "2026-11-29T16:20:59.670696+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 with hot-fix patches"
      },
      "id": "5BEc7BNVcif8WQvQ2-c92jK1QX-ywxgMgkoNz6uyvuJXDhOigT48Iv7GMlEGl_2qspVcz0sOjtG6Ph7nX7rGKg",
      "owner": {
        "type": "Object",
        "value": {
          "key_id": "3a0cdba0da7c060610042783cc758f1f",
          "key_label": "default_admin"
        }
      },
      "status": {
        "type": "String",
        "value": "pending"
      },
      "steps": {
        "type": "String",
        "value": "[{\"description\":\"Run test suite\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"
      },
      "title": {
        "type": "String",
        "value": "Deploy v2.0"
      },
      "updated_at": {
        "type": "DateTime",
        "value": "2026-11-29T16:20:59.678074+00:00"
      }
    }
  ]
}

--- Goal step: start step 0 ---
Step 0 started on goal 5BEc7BNVcif8WQvQ2-c92jK1QX-ywxgMgkoNz6uyvuJXDhOigT48Iv7GMlEGl_2qspVcz0sOjtG6Ph7nX7rGKg
--- Goal step: complete step 0 ---
Step 0 completed on goal 5BEc7BNVcif8WQvQ2-c92jK1QX-ywxgMgkoNz6uyvuJXDhOigT48Iv7GMlEGl_2qspVcz0sOjtG6Ph7nX7rGKg
--- Goal step: fail step 1 ---
Step 1 failed on goal 5BEc7BNVcif8WQvQ2-c92jK1QX-ywxgMgkoNz6uyvuJXDhOigT48Iv7GMlEGl_2qspVcz0sOjtG6Ph7nX7rGKg

--- Completing goal ---
Goal status: pending_review
--- Approving goal ---
Goal status after approve: in_progress

--- Creating goal to reject ---
--- Rejecting goal ---
Goal status after reject: failed


--- Creating task ---
Created task: Hourly Health Check (id: EAph3JqpsmDwJgEqFEDJ_QfbV3lo0PIO11fpyADAjUsxrKA9YUr_sL5FLyIPOESJCZBgtq4-UGz9s2-QKl0PWQ)

--- Listing tasks ---
Tasks: {
  "count": 1,
  "items": [
    {
      "action": {
        "type": "String",
        "value": "health_check"
      },
      "config": {
        "type": "Object",
        "value": {
          "endpoint": "/health"
        }
      },
      "cron": {
        "type": "String",
        "value": "0 * * * *"
      },
      "id": "EAph3JqpsmDwJgEqFEDJ_QfbV3lo0PIO11fpyADAjUsxrKA9YUr_sL5FLyIPOESJCZBgtq4-UGz9s2-QKl0PWQ",
      "name": {
        "type": "String",
        "value": "Hourly Health Check"
      },
      "owner": {
        "type": "Object",
        "value": {
          "key_id": "3a0cdba0da7c060610042783cc758f1f",
          "key_label": "default_admin"
        }
      }
    }
  ],
  "total": 1
}

--- Getting task ---
Fetched: Hourly Health Check

--- Starting task ---
Task status: running

--- Succeeding task ---
Task status after succeed: active

--- Pausing task ---
Task status after pause: paused

--- Resuming task ---
Task status after resume: active

--- Failing task ---
Task status after fail: active

--- Getting due tasks ---
Due tasks: {
  "count": 0,
  "items": []
}

--- Deleting task ---
Task deleted successfully


--- Creating agent ---
Created agent: SupportBot (id: QFeJZp7mtiodwJwTBeu4FPWx57lPt65AGV_Wjer_cABMiSmEiS0hCWwrdBFQtjOXrX6YV3vA4ZDrBhUh3_y48g)

--- Listing agents ---
Agents: {
  "count": 1,
  "items": [
    {
      "deployment_id": {
        "type": "String",
        "value": "deploy_prod_1"
      },
      "id": "QFeJZp7mtiodwJwTBeu4FPWx57lPt65AGV_Wjer_cABMiSmEiS0hCWwrdBFQtjOXrX6YV3vA4ZDrBhUh3_y48g",
      "llm_model": {
        "type": "String",
        "value": "gpt-6-luna"
      },
      "name": {
        "type": "String",
        "value": "SupportBot"
      },
      "owner": {
        "type": "Object",
        "value": {
          "key_id": "3a0cdba0da7c060610042783cc758f1f",
          "key_label": "default_admin"
        }
      },
      "run_policy": {
        "type": "String",
        "value": "{\"trigger\":{\"allow_write_operations\":false,\"write_tools\":[]},\"eval\":{\"allow_write_operations\":false,\"write_tools\":[]},\"customer\":{\"allow_write_operations\":false,\"write_tools\":[]}}"
      },
      "system_prompt": {
        "type": "String",
        "value": "You are a helpful customer support agent."
      }
    }
  ],
  "total": 1
}

--- Getting agent by ID ---
Fetched: SupportBot

--- Getting agent by name ---
By name: SupportBot (id: QFeJZp7mtiodwJwTBeu4FPWx57lPt65AGV_Wjer_cABMiSmEiS0hCWwrdBFQtjOXrX6YV3vA4ZDrBhUh3_y48g)

--- Updating agent ---
Updated agent: SupportBot

--- Getting agents by deployment ---
Agents in deployment: {
  "count": 0,
  "items": []
}
WARNING: agents-by-deployment omitted created agent QFeJZp7mtiodwJwTBeu4FPWx57lPt65AGV_Wjer_cABMiSmEiS0hCWwrdBFQtjOXrX6YV3vA4ZDrBhUh3_y48g; TODO: check/fix the server-side deployment lookup

--- Deleting agent ---
Agent deleted successfully

--- Cleanup: deleting goals ---
Goals deleted successfully

=== All goals, tasks & agents operations completed ===
=== Join Operations Examples ===

Setting up sample data...
✅ Sample data created

1. Single collection join (users with departments):
Found 2 users with department data:
  - Alice Johnson: Engineering
  - Bob Smith: Sales

2. Join with filtering:
Found 1 users in Engineering:
  - Alice Johnson: Building A

3. Join with user profiles:
Found 2 users with profile data:
  - Alice Johnson: Senior Software Engineer
  - Bob Smith: Sales Manager

4. Join orders with user data:
Found 2 completed orders:
  - Laptop ($1200) by Alice Johnson
  - Mouse ($25) by Alice Johnson

5. Complex join with multiple conditions:
Found 2 users with example.com emails:
  - Alice Johnson (alice@example.com): Building A
  - Bob Smith (bob@example.com): Building B


✅ Join operations examples completed!
=== Cleanup ===
✅ Deleted test collections
✓ Client created
✓ ts_users_register saved
✓ ts_users_login saved
✓ ts_users_verify_token saved

=== Auth flow defined as pure stored functions ===
Call them like:
  POST /api/functions/jwt_register_ts_59660_1795969260782 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_login_ts_59660_1795969260782 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_verify_ts_59660_1795969260782 { "token": "<jwt>" }

Set JWT_SECRET in ekoDB's environment_vars whitelist before invoking.

✓ Cleaned up demo functions
=== ekoDB KV Document Linking Example (TypeScript) ===

--- Setup: creating KV key and documents ---
Set KV key: session:admin
Inserted document 1: d9LZdLZLuxw3wewDz41aYk4lKT1NcM_bqRj-GAhFr9sISUjm8jjKlzvp6xcYCAQodeSaCKvqpLkgAe0VI6b9gg
Inserted document 2: _DLRbdGL4kHhi6-fkt20k29VhHe5Wus3eJ1UXrTCoGNlSvyBrF9xO2xUU-2tey1h141TCoeOe6riT2j-mSyF0w

--- Linking documents to KV key ---
Linked doc d9LZdLZLuxw3wewDz41aYk4lKT1NcM_bqRj-GAhFr9sISUjm8jjKlzvp6xcYCAQodeSaCKvqpLkgAe0VI6b9gg: null
Linked doc _DLRbdGL4kHhi6-fkt20k29VhHe5Wus3eJ1UXrTCoGNlSvyBrF9xO2xUU-2tey1h141TCoeOe6riT2j-mSyF0w: null

--- Getting links for KV key ---
Links: [
  {
    "collection": "kv_links_example_ts_59800_1795969261216",
    "document_id": "d9LZdLZLuxw3wewDz41aYk4lKT1NcM_bqRj-GAhFr9sISUjm8jjKlzvp6xcYCAQodeSaCKvqpLkgAe0VI6b9gg",
    "field_path": null,
    "created_at": "2026-11-29T16:21:01.287958Z",
    "last_accessed": "2026-11-29T16:21:01.289647Z",
    "metadata": {}
  },
  {
    "collection": "kv_links_example_ts_59800_1795969261216",
    "document_id": "_DLRbdGL4kHhi6-fkt20k29VhHe5Wus3eJ1UXrTCoGNlSvyBrF9xO2xUU-2tey1h141TCoeOe6riT2j-mSyF0w",
    "field_path": null,
    "created_at": "2026-11-29T16:21:01.288761Z",
    "last_accessed": "2026-11-29T16:21:01.289647Z",
    "metadata": {}
  }
]

--- Unlinking document ---
Unlinked doc _DLRbdGL4kHhi6-fkt20k29VhHe5Wus3eJ1UXrTCoGNlSvyBrF9xO2xUU-2tey1h141TCoeOe6riT2j-mSyF0w: null

--- Verifying remaining links ---
Remaining links: [
  {
    "collection": "kv_links_example_ts_59800_1795969261216",
    "document_id": "d9LZdLZLuxw3wewDz41aYk4lKT1NcM_bqRj-GAhFr9sISUjm8jjKlzvp6xcYCAQodeSaCKvqpLkgAe0VI6b9gg",
    "field_path": null,
    "created_at": "2026-11-29T16:21:01.287958Z",
    "last_accessed": "2026-11-29T16:21:01.290906Z",
    "metadata": {}
  }
]

=== All KV linking operations completed ===

--- Cleanup ---
Cleanup complete
✓ Client created

=== KV Set ===
✓ Set key: session:user123

=== KV Get ===
Retrieved value: { type: 'Object', value: { userId: 123, username: 'john_doe' } }

=== KV Batch Set ===
✓ Batch set 3 keys
  kv_ops_ts_59939_1795969261728:cache:product:1: success
  kv_ops_ts_59939_1795969261728:cache:product:2: success
  kv_ops_ts_59939_1795969261728:cache:product:3: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  kv_ops_ts_59939_1795969261728:cache:product:1: { price: 29.99, name: 'Product 1' }
  kv_ops_ts_59939_1795969261728:cache:product:2: { name: 'Product 2', price: 39.99 }
  kv_ops_ts_59939_1795969261728:cache:product:3: { price: 49.99, name: 'Product 3' }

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
  kv_ops_ts_59939_1795969261728:cache:product:1: deleted
  kv_ops_ts_59939_1795969261728:cache:product:2: deleted
  kv_ops_ts_59939_1795969261728:cache:product:3: deleted

✓ All KV operations completed successfully
=== KV Precision: Float vs Decimal ===

=== Test 1: Using JavaScript Floats (LOSES PRECISION) ===
✓ Stored products with float prices

Retrieved float prices:
  Widget A: $29.99 (expected $29.99) ✓
  Widget B: $39.99 (expected $39.99) ✓
  Widget C: $49.99 (expected $49.99) ✓

=== Test 2: Using Field.decimal() (PRESERVES PRECISION) ===
✓ Stored products with decimal prices

Retrieved decimal prices:
  Widget A: $29.99 (expected $29.99) ✓
  Widget B: $39.99 (expected $39.99) ✓
  Widget C: $49.99 (expected $49.99) ✓

=== Test 3: Sum Calculation Comparison ===
  Float sum: $119.97 (expected $119.97)
  Decimal sum: $119.97 (expected $119.97)

=== Test 4: Extreme Precision Example ===
  Float 0.1 + 0.2 = 0.30000000000000004 (should be 0.3)
  Decimal "0.30" = 0.30 (exact!)

=== Cleanup ===

=== Summary ===
✅ Use Field.decimal() for monetary values, percentages, and
   any case where floating-point errors are unacceptable.
✅ Field.decimal() stores values as strings internally,
   preserving exact precision across all operations.

=== Cleanup ===
✓ Cleaned up test keys
✓ Client created
✓ ts_route_admin → GET /api/route/users/admin
✓ ts_route_user_by_id → GET /api/route/users/:id
✓ ts_route_user_posts → GET /api/route/users/:id/posts/:post_id
✓ ts_route_org_create_member → POST /api/route/orgs/:org/members

Try them with curl:
  curl http://localhost:8080/api/route/users/admin
  curl http://localhost:8080/api/route/users/42
  curl http://localhost:8080/api/route/users/42/posts/7
  curl -X POST http://localhost:8080/api/route/orgs/acme/members \
       -H 'Content-Type: application/json' -d '{"name":"alice"}'

✓ Cleaned up demo functions
=== Query Builder Examples ===

Setting up test data...
✅ Test data created

1. Simple equality query:
Found 2 active users

2. Range query with sorting:
Found 3 users aged 18-65

3. String operations:
Found 2 users with @example.com emails

4. IN operator:
Found 2 privileged users

5. Complex query with multiple conditions:
Found 1 active US users over 21

6. Pagination:
Page 1: 2 users

7. NOT IN operator:
Found 3 valid users

8. Using bypass flags:
Found 2 users (bypassed cache)

=== Cleanup ===
✅ Deleted test collection

✅ Query Builder examples completed!
=== ekoDB Raw Completion Stream (SSE) Example ===

--- Basic SSE Raw Completion ---
Response: Traditionally, the primary colors are **red, yellow, and blue**. For light, they’re **red, green, and blue**.

--- Structured Output via SSE ---
JSON response: [
  {"name": "Earth", "diameter_km": 12742},
  {"name": "Mars", "diameter_km": 6779},
  {"name": "Venus", "diameter_km": 12104}
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello!

=== Done ===
=== ekoDB Schedule Management Example (TypeScript) ===

--- Creating schedule ---
Created schedule: Nightly Database Backup (id: 17a861e8-7b2b-4af6-9c48-ff518cdebfe4, cron: 0 0 2 * * *)

--- Listing schedules ---
Schedules: {
  "count": 1,
  "schedules": [
    {
      "created_at": "2026-11-29T16:21:06.976962Z",
      "created_by": {
        "key_id": "3a0cdba0da7c060610042783cc758f1f",
        "key_label": "default_admin"
      },
      "cron_expression": "0 0 2 * * *",
      "description": null,
      "enabled": true,
      "function_label": "schedule_noop_typescript_61331_1795969266946",
      "id": "17a861e8-7b2b-4af6-9c48-ff518cdebfe4",
      "last_execution": null,
      "name": "Nightly Database Backup",
      "next_execution": "2026-11-30T02:00:00Z",
      "parameters": {},
      "stats": {
        "avg_execution_time_ms": 0,
        "failed_executions": 0,
        "last_error": null,
        "successful_executions": 0,
        "total_executions": 0
      },
      "timezone": "UTC",
      "updated_at": "2026-11-29T16:21:06.976962Z"
    }
  ]
}

--- Schedule stats ---
Active schedules: 0

--- Getting schedule ---
Fetched: Nightly Database Backup (cron: 0 0 2 * * *)

--- Updating schedule ---
Updated: Nightly Full Backup (new cron: 0 0 3 * * *)

--- Triggering schedule ---
Trigger response: {
  "schedule_id": "17a861e8-7b2b-4af6-9c48-ff518cdebfe4",
  "status": "triggered"
}

--- Pausing schedule ---
Schedule enabled after pause: false

--- Resuming schedule ---
Schedule enabled after resume: true

--- Deleting schedule ---
Schedule deleted successfully

=== All schedule operations completed ===
=== Schema Management Examples ===

1. Creating user schema with basic fields:
✅ User schema created

2. Creating product schema with text index:
✅ Product schema with indexes created

3. Creating document schema with vector index:
✅ Document schema with vector index created

4. Retrieving collection schema:
Schema fields: [ 'age', 'email', 'name', 'status' ]
Schema version: 1

5. Retrieving collection metadata:
Collection has 4 fields

6. Creating employee schema with all constraint types:
✅ Employee schema with all constraints created

7. Updating constraints on an existing field:
status: required = true , enums = [ 'active', 'pending' ]
status after clearing: enums = []
✅ Constraints updated and read back

✅ Schema management examples completed!
=== Search Examples ===

Setting up test data...
✅ Test data created

1. Basic full-text search:
Found 2 results
  1. Score: 12.870, Matched: email, name
  2. Score: 6.270, Matched: name

2. Fuzzy search (typo tolerance):
Found 4 results with fuzzy matching
  1. Score: 13.200, Matched: title, bio
  2. Score: 13.200, Matched: bio, title
  3. Score: 13.200, Matched: bio, title
  4. Score: 13.200, Matched: bio, title

3. Search with field weights:
Found 4 results with weighted fields
  1. Score: 26.400, Matched: bio, title
  2. Score: 26.400, Matched: bio, title
  3. Score: 26.400, Matched: bio, title
  4. Score: 26.400, Matched: title, bio

4. Search with minimum score threshold:
Found 2 results with score >= 0.3
  1. Score: 6.600, Matched: bio
  2. Score: 6.600, Matched: bio

5. Search with stemming and exact match boosting:
Found 1 results (matches: work, working, worked)
  1. Score: 6.600, Matched: bio

6. Vector search (semantic search):
Found 3 semantically similar documents
  1. Score: 0.776, Matched:
  2. Score: 0.752, Matched:
  3. Score: 0.738, Matched:

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.510, Matched: title, content
  2. Score: 0.901, Matched: title, content
  3. Score: 0.295, Matched:

8. Case-sensitive search:
Found 1 results (case-sensitive)
  1. Score: 13.200, Matched: skills, bio

9. Vector search with a metadata pre-filter (category = ml):
Found 2 documents in category "ml" (NLP excluded)
  1. Introduction to Machine Learning (category: ml)
  2. Deep Learning Fundamentals (category: ml)

Paired vector search: document=Rust Programming Answer, query=Rust Programming Question

✅ Search examples completed!
=== Cleanup ===
✅ Deleted test collections
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: {
  id: 'uOCwqGWNfJhsNyQZF9EZBZ4e_K62TBnhN9ug1XgYY1rYYnMXIcGbLeKfUgoFahOM9Lw37enxhBO54PnH65LB8g'
}

=== Find by ID ===
Found: {
  value: { value: 42, type: 'Integer' },
  created_at: { value: '2026-11-29T16:21:08.560Z', type: 'String' },
  metadata: { value: { nested: [Object], key: 'value' }, type: 'Object' },
  name: { value: 'Test Record', type: 'String' },
  active: { type: 'Boolean', value: true },
  user_id: { type: 'String', value: '550e8400-e29b-41d4-a716-446655440000' },
  embedding: { type: 'Array', value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ] },
  categories: { value: [ 'electronics', 'computers' ], type: 'Array' },
  data: { value: 'aGVsbG8gd29ybGQ=', type: 'String' },
  id: 'uOCwqGWNfJhsNyQZF9EZBZ4e_K62TBnhN9ug1XgYY1rYYnMXIcGbLeKfUgoFahOM9Lw37enxhBO54PnH65LB8g',
  tags: { value: [ 'tag1', 'tag2', 'tag3' ], type: 'Array' },
  price: { type: 'Float', value: 99.99 }
}

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Test Record
  value (Integer): 42
  active (Boolean): true
  price (Decimal): 99.99
  created_at (DateTime): 2026-11-29T16:21:08.560Z
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): [ 'tag1', 'tag2', 'tag3' ]
  metadata (Object): { nested: { deep: true }, key: 'value' }
  embedding (Vector): [ 0.1, 0.2, 0.3, 0.4, 0.5 ]
  categories (Set): [ 'electronics', 'computers' ]
  data (Bytes): 11 bytes
Plain record: {
  value: 42,
  created_at: '2026-11-29T16:21:08.560Z',
  metadata: { nested: { deep: true }, key: 'value' },
  name: 'Test Record',
  active: true,
  user_id: '550e8400-e29b-41d4-a716-446655440000',
  embedding: [ 0.1, 0.2, 0.3, 0.4, 0.5 ],
  categories: [ 'electronics', 'computers' ],
  data: 'aGVsbG8gd29ybGQ=',
  id: 'uOCwqGWNfJhsNyQZF9EZBZ4e_K62TBnhN9ug1XgYY1rYYnMXIcGbLeKfUgoFahOM9Lw37enxhBO54PnH65LB8g',
  tags: [ 'tag1', 'tag2', 'tag3' ],
  price: 99.99
}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {
  name: { type: 'String', value: 'Updated Record' },
  embedding: { value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ], type: 'Array' },
  tags: { type: 'Array', value: [ 'tag1', 'tag2', 'tag3' ] },
  value: { value: 100, type: 'Integer' },
  price: { value: 99.99, type: 'Float' },
  created_at: { type: 'String', value: '2026-11-29T16:21:08.560Z' },
  metadata: { value: { nested: [Object], key: 'value' }, type: 'Object' },
  categories: { value: [ 'electronics', 'computers' ], type: 'Array' },
  user_id: { value: '550e8400-e29b-41d4-a716-446655440000', type: 'String' },
  active: { value: true, type: 'Boolean' },
  data: { value: 'aGVsbG8gd29ybGQ=', type: 'String' },
  id: 'uOCwqGWNfJhsNyQZF9EZBZ4e_K62TBnhN9ug1XgYY1rYYnMXIcGbLeKfUgoFahOM9Lw37enxhBO54PnH65LB8g'
}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: HZ_t-iIEwF_y8PuwXSq2_X76euRVwZz-7sjAtwz6L_PYcx5VZNZDRQ4A2TVjbhir8Nz1xDKRlOHEVEDVE-Nafw

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 4 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket example completed successfully
🚀 ekoDB TypeScript Client - Native SWR Function Examples

📋 Demonstrates:
   • Single-function SWR pattern (replaces 4-step pipeline)
   • Automatic cache checking, HTTP fetching, and cache setting
   • Built-in audit trail support
   • Duration string TTLs ('15m', '1h', '30s')
   • Multi-function pipeline integration
   • Dynamic TTL configuration


🧹 Cleaning up...
✓ Deleted 0 test scripts and owned SWR resources

Example 1: Basic Native SWR
────────────────────────────────────────────────────────────────────────────────
Single function replaces KvGet → If → HttpRequest → KvSet pipeline
✓ Created native SWR script: github_user_native_ts (aDZHo-4DCKnOBV_i9ZGReSem7fZH4UpSJ8u77Nj8KTIWJiqRkh5upocYlcI282hbnInGPD-A6MJtBxNsU18Gww)

First call (cache miss - will fetch from GitHub API):
  Response time: 162ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 1ms
  Speedup: 162.0x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_ts (DWp_VaYTJiudkOcl8ntqZmOvMTVNOQabITFhtctnEOJ5O7x_vrf9bqGhF_PrIw73OFRQsVVCB0AhTSXHoSBAug)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_ts' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_ts (HkPcaobBJs9pht1_ywV_3XQj0K5hJOCLS1dghoDROTllEwhBJUP76eFZSpH4xeY3Xk3zkJNNmFwoSkWvAe1rGA)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_ts' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_ts (kNsFFapXJYzsLyZrLxPS_OL5_MBSMMVAIXCS4F2lYK1JBfu6Ad-3dX6_yEoc3heYmpQ2r4XCr0pxke5Znxw5Pg)
  ✓ Cached with TTL: 5m (5 minutes)
  ✓ Cached with TTL: 1h (1 hour)
  ✓ Cached with TTL: 30s (30 seconds)

================================================================================
✅ Key Benefits of Native SWR:
✅ Single function: Replaces 4-function cache-aside pattern
✅ Duration strings: Use '15m', '1h', '2h' instead of calculating seconds
✅ Built-in audit: Optional collection parameter for automatic logging
✅ Auto-enrichment: output_field populates params for downstream functions
✅ Transactional: Works correctly in both transactional and non-transactional contexts
✅ KV-optimized: Uses native KV store with proper TTL handling

=== Performance Comparison ===
Legacy Pattern: KvGet → If → HttpRequest → KvSet → Insert (5 functions)
Native SWR:     SWR → Insert (2 functions)
Result:         60% fewer functions, cleaner code, same behavior 🎯

🧹 Cleaning up...
✓ Deleted 4 test scripts and owned SWR resources

✅ All examples completed!
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_api_user_ts_62433_1795969270788 (6XMWY8reNuZdAD0LaOSBzsccM8TCy8hN4lDfkBVxyYt8_Hs7-qCPcLry7SiguzseQEcyomjhigHCR0XuDTkk2Q)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "id": 1,
          "email": "Sincere@april.biz",
          "company": {
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net"
          },
          "phone": "1-770-736-8031 x56442",
          "username": "Bret",
          "website": "hildegard.org",
          "address": {
            "suite": "Apt. 556",
            "street": "Kulas Light",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            },
            "zipcode": "92998-3874",
            "city": "Gwenborough"
          },
          "name": "Leanne Graham"
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 1ms (served from cache)
Result (cached): {
  "records": [
    {
      "value": {
        "value": {
          "id": 1,
          "email": "Sincere@april.biz",
          "company": {
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net"
          },
          "phone": "1-770-736-8031 x56442",
          "username": "Bret",
          "website": "hildegard.org",
          "address": {
            "suite": "Apt. 556",
            "street": "Kulas Light",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            },
            "zipcode": "92998-3874",
            "city": "Gwenborough"
          },
          "name": "Leanne Graham"
        },
        "type": "Object"
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment script: fetch_product_reviews_ts_62433_1795969270788 (XhLQzy0Xpvmz--ChOZC_xRhuTnqTzM8rofvOcwZaWcmzFKeLwd04wi5R2_ETHmnbQbmWHVvVR0mAyq_ya4bAVA)

Step 4: Call enrichment function - Fetches from 2 APIs + stores merged result
Enriched data: {
  "records": [
    {
      "value": {
        "value": {
          "category": "beauty",
          "availabilityStatus": "In Stock",
          "brand": "Essence",
          "discountPercentage": 10.48,
          "images": [
            "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
          ],
          "shippingInformation": "Ships in 3-5 business days",
          "sku": "BEA-ESS-ESS-001",
          "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
          "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
          "title": "Essence Mascara Lash Princess",
          "warrantyInformation": "1 week warranty",
          "weight": 4,
          "returnPolicy": "No return policy",
          "minimumOrderQuantity": 48,
          "dimensions": {
            "height": 13.08,
            "width": 15.14,
            "depth": 22.99
          },
          "stock": 99,
          "tags": [
            "beauty",
            "mascara"
          ],
          "rating": 2.56,
          "id": 1,
          "price": 9.99,
          "meta": {
            "updatedAt": "2026-05-23T11:27:41.868Z",
            "qrCode": "https://cdn.dummyjson.com/public/qr-code.png",
            "barcode": "5784719087687",
            "createdAt": "2025-10-09T14:47:01.588Z"
          },
          "reviews": [
            {
              "date": "2025-04-30T09:41:02.053Z",
              "comment": "Would not recommend!",
              "rating": 3,
              "reviewerName": "Eleanor Collins",
              "reviewerEmail": "eleanor.collins@x.dummyjson.com"
            },
            {
              "reviewerEmail": "lucas.gordon@x.dummyjson.com",
              "date": "2025-04-30T09:41:02.053Z",
              "rating": 4,
              "comment": "Very satisfied!",
              "reviewerName": "Lucas Gordon"
            },
            {
              "reviewerName": "Eleanor Collins",
              "rating": 5,
              "date": "2025-04-30T09:41:02.053Z",
              "reviewerEmail": "eleanor.collins@x.dummyjson.com",
              "comment": "Highly impressed!"
            }
          ]
        },
        "type": "Object"
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Multi-API data fetched, merged, and cached atomically

=== Why This Is Powerful ===

✓ No separate cache layer (Redis, Memcached) needed
✓ No manual cache invalidation (TTL handles it)
✓ No separate edge infrastructure (ekoDB IS the edge)
✓ Atomic operations (function executes as transaction)
✓ With multi-node + ripples: Auto-sync across all nodes
✓ Sub-millisecond cache hits from internal storage
✓ One service instead of many (cache + API gateway + database)

=== Real-World Use Cases ===

1. API Gateway Pattern:
   - Client → ekoDB Function → Check cache → Call microservices → Merge → Cache

2. Database Federation:
   - Query multiple DBs (Postgres, MongoDB) + external APIs
   - Merge results in one function call

3. IoT Data Enrichment:
   - Sensor data + weather API + location API
   - Enrich and cache in one atomic operation

4. E-commerce Product Pages:
   - Product info + reviews + inventory + pricing
   - All from different sources, cached together

✓ Example complete - Your database IS your edge!

✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: XzKu2my7ktB_XdzR14NKfRwFN091iz-vlpkHpViTDd1Vn15HycBFIclu31VkmJplRFTKVLPVl8S7gQ7t80FcMg
Created Bob: $500 - ID: S1pyscrAdVG-kia-hWKRMSnL236FZ6G2LsKGiA_TuzdaRr_s2u523g65_0tXWtB-qQUoLUA05bGEeB0RJKBgCA

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): cd2abe16-30e6-498a-83aa-aba1d611dbf8

=== Example 2: Operations within Transaction ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

✓ Verified committed balances: Alice=$800, Bob=$700

=== Example 5: Rollback Demo ===
New transaction: ccde636f-77ed-4b9a-8510-3d237e8c1b40
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Create User Function ===
Created user function with ID: i0YhiZvReAEyk9-idNDxsv7fgy7fES8MAhv_m4_PkMCnsaTjRulescyCusjIrQFOSg-fxW6I0Wo05xhNXq5crw

=== Get User Function ===
Retrieved: get_active_users_ts - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 5 user functions:
  - fetch_product_reviews_ts_62433_1795969270788: Fetch Product with Reviews (Multi-API)
  - conc_demo_rl_skip_ts_56246_1795969248887: Rate-limit (skip mode)
  - conc_demo_rl_fail_ts_56246_1795969248887: Rate-limit (fail mode)
  - get_active_users_ts: Get Active Users
  - get_active_users_client_ts: Get Active Users (Updated)

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
=== WebSocket Chat Streaming Example (TypeScript) ===

Created chat session: TndaBcEIcCOWiJMu2jzQQXe66amWr_uINkZ7YYxTku1UJiIfcI7i68bMdS_sg467RNiKBIZUWGzffJlr49p4tw

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: CMhcmbcMBtvr0ZFaQCAPWr-L0m8t2alNZXgkj9TedR2fOTozwr2l9vmQqsX03LRJkfijtBDw4q2-iDVtKV2gRw
Execution time: 708ms
Token usage: {"cached_input_tokens":0,"completion_tokens":13,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":36}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....
=== WebSocket Subscription Example ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_ts' ===
✓ Subscribed (subscription_id: sub_419a235b202d44c998987872cc7cfaee)

=== Performing mutations to trigger notifications ===
Inserting a record...
✓ Inserted record: hEoTrwfgiESgadR-P6ofPvsigneLKL_DDgHLtneXQcOC2lCRV6rzC5bbyMZov0dgXxhUFdpULbSyqcbD1u2FQw
  📡 Notification received for hEoTrwfgiESgadR-P6ofPvsigneLKL_DDgHLtneXQcOC2lCRV6rzC5bbyMZov0dgXxhUFdpULbSyqcbD1u2FQw

Inserting another record...
✓ Inserted record: nqZe4hem2OQBSLeuzKZhCrIyWX_9uz_HmmQNwP43INiJZW_jYNRCWq3SV5s6XO8Dc4RVEJkiJIJ2KnaKUPjLOg
  📡 Notification received for nqZe4hem2OQBSLeuzKZhCrIyWX_9uz_HmmQNwP43INiJZW_jYNRCWq3SV5s6XO8Dc4RVEJkiJIJ2KnaKUPjLOg

=== Unsubscribing ===
✓ Unsubscribed: {"collection":"ws_subscribe_example_ts","found":true,"unsubscribed":true}

✓ WebSocket subscription example completed successfully
✓ Deleted collection 'ws_subscribe_example_ts'
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: b4B5o6M26xnCvIDlbwMnHySQr3mzrx3RuRLqoka7d4xRYlQIgl6lykCrge51qio1UxBVvkTEL4nafmZOIy1b3Q

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 5 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket TTL example completed successfully

💡 Note: Documents with TTL will automatically expire after the specified duration
=== Bypass Ripple Example ===

1. Basic insert (ripple enabled):
   Inserted with ripple: {"id":"uIoX_1fI1pjDcj7q7uhX1APW0qXGjgWclE7cXiozEgW72B5KptulJwtQObcJT1sQVLlyl8KOsK4W4MTcsbmV5g"}

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: {"id":"4YrkV4gxicw4kVrHUtk2oqVWM6uESEygqA8-8iqIC3MotI4yrUk_DJDnhVVCCoj-fABuPjYaJopsLyMtnYyIog"}

3. Update with bypass_ripple:
   Updated with bypass_ripple: {"id":"uIoX_1fI1pjDcj7q7uhX1APW0qXGjgWclE7cXiozEgW72B5KptulJwtQObcJT1sQVLlyl8KOsK4W4MTcsbmV5g","price":{"type":"Integer","value":150},"name":{"type":"String","value":"Product 1"}}

4. Delete with bypass_ripple:
   Deleted with bypass_ripple

5. Batch insert with bypass_ripple:
   Batch inserted with bypass_ripple: 2 records

6. Upsert with bypass_ripple:
   Upserted with bypass_ripple: {"id":"custom-id"}

✅ All bypass_ripple operations completed successfully!
Client created

Setting up test data...
Inserted 4 test users

Example 1: Select specific fields (id, name, email only)
  Found 3 active users
  Fields returned: ["email","id","name"]
  First user: Bob Smith <bob@example.com>

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: ["email","user_role","status","id","avatar_url","name","created_at","age","bio"]

Example 3: Complex query with projection (active users, ages 18-65)
  Found 3 active users (ages 18-65)
    - Dave Brown (age 45)
    - Alice Johnson (age 30)
    - Bob Smith (age 25)

Example 4: Query inactive users with profile fields
  Found 1 inactive users
    - Carol White: Manager

Example 5: Compare full vs projected data
  Full query:
    - 12 fields per record
    - Fields: ["bio","secret_token","id","email","age","created_at","name","avatar_url","status","api_key","password","user_role"]
  Projected query:
    - 3 fields per record
    - Fields: ["email","id","name"]
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
✅ All TypeScript integration tests complete!
🧪 Running JavaScript examples (direct HTTP/WebSocket)...

added 1 package, removed 1 package, and audited 9 packages in 462ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.35.0 (prepare: npm run build)
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

╔════════════════════════════════════════╗
║  ekoDB JavaScript Examples Test Suite ║
╚════════════════════════════════════════╝

=== Checking Server Connection ===
✓ Server is ready

=== Getting Authentication Token ===
✓ Authentication successful

=== Running 10 Examples ===

=== Running ekoDB/ekodb-client/examples/javascript/simple_crud.js ===
=== Simple CRUD Operations (Direct HTTP) ===

✓ Authentication successful

=== Insert Document ===
Inserted: {
  id: 'ikjAbKSVAxPxuh74p7icenYfvY1DsrFKGyYGZMs27JoP_ASFdV0QpMk067mp3UESzrzddtJy8a2Oa6Zunr8ghA'
}

=== Find by ID ===
Found: {
  active: { type: 'Boolean', value: true },
  name: { type: 'String', value: 'Test Record' },
  value: { type: 'Integer', value: 42 },
  id: 'ikjAbKSVAxPxuh74p7icenYfvY1DsrFKGyYGZMs27JoP_ASFdV0QpMk067mp3UESzrzddtJy8a2Oa6Zunr8ghA'
}

=== Find with Query ===
Found documents: [
  {
    active: { value: true, type: 'Boolean' },
    id: 'ikjAbKSVAxPxuh74p7icenYfvY1DsrFKGyYGZMs27JoP_ASFdV0QpMk067mp3UESzrzddtJy8a2Oa6Zunr8ghA',
    name: { type: 'String', value: 'Test Record' },
    value: { value: 42, type: 'Integer' }
  }
]

=== Update Document ===
Updated: {
  id: 'ikjAbKSVAxPxuh74p7icenYfvY1DsrFKGyYGZMs27JoP_ASFdV0QpMk067mp3UESzrzddtJy8a2Oa6Zunr8ghA',
  name: { value: 'Updated Record', type: 'String' },
  active: { value: true, type: 'Boolean' },
  value: { value: 100, type: 'Integer' }
}

=== Delete Document ===
Deleted document

✓ All CRUD operations completed successfully
✓ simple_crud.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/simple_websocket.js ===
=== Simple WebSocket Operations (Direct API) ===

✓ Authentication successful

=== Inserting Test Data ===
✓ Inserted test record: 04tJXsNHDs6LKvud0t2JeQTrtP8wBVwWJjzwJ06qQ8R-sDmVW9hSOUIODlSeACNS1chFBozaeJSGrOHWPYeiXQ

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
Response: {
  "type": "Success",
  "payload": {
    "data": [
      {
        "id": "04tJXsNHDs6LKvud0t2JeQTrtP8wBVwWJjzwJ06qQ8R-sDmVW9hSOUIODlSeACNS1chFBozaeJSGrOHWPYeiXQ",
        "active": {
          "type": "Boolean",
          "value": true
        },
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
  "messageId": "1795969277955"
}
✓ Retrieved 1 record via WebSocket

✓ WebSocket example completed successfully
WebSocket closed
✓ simple_websocket.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/http_functions.js ===
🚀 ekoDB Functions Example (JavaScript/HTTP)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function with Filter

✅ Function saved: lJSPCk2qOr09tTaZrBPrMG1V2WivcrnSsktMbkGwZhonSZcLoRayiYL4Lf27TUU4j0-QXDBnz0hvL7diEj0Dtg
📊 Found 5 active users

📝 Example 2: Parameterized Pagination with Limit/Skip

✅ Function saved: JAJVzmhxd6MMWB2h3KPBzDxR87gW7izoORLu4xtFge6dkCcLE5zGHwCczTV2-cqMOJFbbL31loplsYVXn76nug
📊 Page 1: Found 3 users (limit=3, skip=0)
📊 Page 2: Found 2 users (limit=3, skip=3)

📝 Example 3: Multi-Stage Pipeline (Query → Group → Calculate)

✅ Function saved: NQq07571WNfux9qlk8c40vswn_pDP82KNCnoZeO3O249aVOpybJyhTR1mpi0eXBhwG_c-_V7jVlwtcZOymbLBA
📊 Pipeline Results: Filtered (age>20) → Grouped by status → 2 groups
   {"avg_score":{"value":50,"type":"Float"},"status":{"type":"String","value":"inactive"},"max_score":{"value":90,"type":"Integer"},"count":{"type":"Integer","value":5}}
   {"status":{"type":"String","value":"active"},"max_score":{"value":100,"type":"Integer"},"avg_score":{"value":60,"type":"Float"},"count":{"type":"Integer","value":5}}

📝 Example 4: Function Management

📋 Total functions: 7
🔍 Retrieved function: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE operations require the encrypted ID
ℹ️  Only CALL can use either ID or label

✅ All examples completed!
✓ http_functions.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/batch_operations.js ===
=== Batch Operations (Direct HTTP) ===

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
✓ batch_operations.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/kv_operations.js ===
=== Key-Value Operations (Direct HTTP) ===

✓ Authentication successful

=== KV Set ===
✓ Set key: session:user123

=== KV Get ===
Retrieved value: { type: 'Object', value: { username: 'john_doe', userId: 123 } }

=== Set Multiple Keys ===
✓ Set 3 keys

=== Get Multiple Keys ===
cache:product:1: { value: { name: 'Product 1', price: 29.99 }, type: 'Object' }
cache:product:2: {
  value: { name: 'Product 2', price: 39.989999999999995 },
  type: 'Object'
}
cache:product:3: {
  type: 'Object',
  value: { name: 'Product 3', price: 49.989999999999995 }
}

=== KV Delete ===
✓ Deleted key: session:user123
✓ Verified: Key successfully deleted (not found)

=== Delete Multiple Keys ===
✓ Deleted 3 keys

✓ All KV operations completed successfully
✓ kv_operations.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/collection_management.js ===
=== Collection Management (Direct HTTP) ===

✓ Authentication successful

=== Create Collection (via insert) ===
Collection created with first record: bsLOtbuIN0zUTcuyMVnjMnNJ0nF_grTJfMaFdcTwzXCSKN7tCwkBYF6bolcL826Up7jJqT4ZSVkG2cc-9rHyiQ

=== List Collections ===
Total collections: 22
Sample collections: [
  'chat_turns__ek0_testing',
  'chat_tasks__ek0_testing',
  'schema_employees_client_go',
  'schedules__ek0_testing',
  'chat_agent_configs__ek0_testing'
]

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
✓ collection_management.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/transactions.js ===
✓ Authentication successful

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: MN5o3y2X8hycVLqqidooSMXM_9oKP4D412BTfqlS44gkGdiVoDboOHQCbiFVnhlh72htoh1K8MAELS9DztlT3A
Created Bob: $500 - ID: l-cSlsfJeYRmeozf9Pra1jgusxR-he5xmB1ZtFgowyt5Xd_Y43PvfKMwSFL9AQsDHggKm5XwY9QoCmrE3hNYRA

=== Example 1: Begin Transaction ===
Transaction ID: 86602b52-da95-4c2c-b8e0-220cdf027bab

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: {"value":800,"type":"Integer"}
Bob: {"type":"Integer","value":700}

=== Example 5: Rollback ===
New transaction: 4889a44f-0b78-453b-a855-181dac5aaa2e
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: {"type":"Integer","value":700}

=== Cleanup ===
✓ Deleted test accounts

✓ All transaction examples completed
✓ transactions.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/crud_functions.js ===
🚀 ekoDB Complete CRUD Functions Example
============================================================
Demonstrates:
  • Insert + Verify (using Query)
  • Query + Update Status + Verify
  • Query + Update Credits + Verify
  • Query Before Delete + Delete + Verify Gone

Each function shows Functions chaining with proper verification
============================================================

============================================================
🧹 Cleanup
============================================================
   ✅ Deleted collection: crud_functions_users_js

============================================================
📝 Function 1: Insert + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: hOhKRYcavVjXrP78gi8BV5BG3nNeT7mMYrJ5iAYkNW-XkYK5QJ-AuD4RCQGzYzQ0I4MDCkxYfJUF7eBRMNzceQ

2️⃣ Calling Function (Insert + Verify)...
   ✅ Function executed: 2 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Name: Alice Smith
   📋 Email: alice@example.com
   📋 Status: pending
   📋 Credits: 0

============================================================
📝 Function 2: Query + Update + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: AwrhznheRj2zMWGC-HDJSNMh3hQnEYuIwRtTxDrzpjFWJmE0te8ILyyuz7pR8UfL-3lGw1utN_oFjEWYyQ2yhg

2️⃣ Calling Function (Query + Update + Verify)...
   ✅ Function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Status updated to: {"type":"String","value":"active"}
   📋 Name: {"type":"String","value":"Alice Smith"}

============================================================
📝 Function 3: Query + Update Credits + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: FnkKjygTcQyAyd90AiC-_t-tmDSaa7nierLxSvVcteqw81IR1D79qaTxI1tjBgNj6mMCZTh6BymhfiVBjrFnTA

2️⃣ Calling Function (Query + Update Credits + Verify)...
   ✅ Function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Credits updated to: {"type":"Integer","value":100}
   📋 Status: {"type":"String","value":"active"}
   📋 Name: {"type":"String","value":"Alice Smith"}

============================================================
📝 Function 4: Query Before Delete + Delete + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: FWHrB9NHSi6-BuK7uI05A3eFCja-REuLgqdyLkrWnwyO4JAX2Ytwkbj7EvhCM8aY_VtF6RH2spbC4G-Q97zROQ

2️⃣ Calling Function (Query + Delete + Verify)...
   ✅ Function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   📊 Before delete: Record existed (verified by first Query)
   ✅ After delete: Record successfully deleted (Query returned 0 records)

============================================================
🧹 Cleanup
============================================================
   ✅ Deleted function: hOhKRYcavVjXrP78gi8B...
   ✅ Deleted function: AwrhznheRj2zMWGC-HDJ...
   ✅ Deleted function: FnkKjygTcQyAyd90AiC-...
   ✅ Deleted function: FWHrB9NHSi6-BuK7uI05...
   ✅ Deleted collection: crud_functions_users_js

============================================================
✅ Complete CRUD Functions Example Finished!
============================================================

💡 Key Takeaways:
   ✅ Functions chain Functions together
   ✅ Each function demonstrates operation + verification
   ✅ Parameters make functions reusable
   ✅ Verification is built into the function itself
   ✅ Complete CRUD lifecycle in 4 focused functions
✓ crud_functions.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/document_ttl.js ===
╔════════════════════════════════════════════════════════╗
║     TTL EXPIRATION VERIFICATION TEST                   ║
╚════════════════════════════════════════════════════════╝

This test verifies that document TTL expiration works correctly.
We will insert documents with short TTL and verify they expire.

✓ Client connected

═══════════════════════════════════════════════════════════
TEST 1: Document TTL Expiration
═══════════════════════════════════════════════════════════

[Step 1] Insert document with 3 second TTL
  Input: {name: 'TTL Test', value: 'should expire'}
  TTL: 3s
  Output: Document ID = LOkk0qcrYB86DbYClkspZ3b1jyTbLQppxViS2fJjri5tNVQ9PnPFlC-Zx_2yFFSlV4Tx7HL2lXZQ1Noiq6qO_Q
  ✓ PASS: Document inserted

[Step 2] Verify document exists immediately
  Input: findById(LOkk0qcrYB86DbYClkspZ3b1jyTbLQppxViS2fJjri5tNVQ9PnPFlC-Zx_2yFFSlV4Tx7HL2lXZQ1Noiq6qO_Q)
  Output: Found document with name = TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Verify document has expired
  Input: findById(LOkk0qcrYB86DbYClkspZ3b1jyTbLQppxViS2fJjri5tNVQ9PnPFlC-Zx_2yFFSlV4Tx7HL2lXZQ1Noiq6qO_Q)
  Output: Error (expected) - Request failed with status 404: {"error":"Record not found (expired)"}
  ✓ PASS: Document expired (not found error)

═══════════════════════════════════════════════════════════
CLEANUP
═══════════════════════════════════════════════════════════
✓ Deleted test collection

╔════════════════════════════════════════════════════════╗
║              ALL TTL TESTS PASSED ✓                    ║
╚════════════════════════════════════════════════════════╝

TTL expiration is working correctly:
  • Documents with TTL expire after the specified time
  • Documents without TTL persist indefinitely
  • Different TTL durations are handled correctly
✓ document_ttl.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/websocket_ttl.js ===
╔════════════════════════════════════════════════════════╗
║   WEBSOCKET TTL EXPIRATION VERIFICATION TEST           ║
╚════════════════════════════════════════════════════════╝

This test verifies TTL expiration works via WebSocket connections.
We will use WebSocket to insert, query, and verify TTL expiration.

✓ Client connected

═══════════════════════════════════════════════════════════
TEST: WebSocket TTL Expiration
═══════════════════════════════════════════════════════════

[Step 1] Insert document with 3 second TTL
  Input: {name: 'WS TTL Test', value: 'should expire'}
  TTL: 3s
  Output: Document ID = tV1TP8gaS73VudWjQJ0ycTLHEfGlE5ar8NwlOlxGoFtEiw_xHU0N4Ut9VcXFsfW7CnnezB8JxleA3ediivMZRg
  ✓ PASS: Document inserted

[Step 2] Query to verify document exists
  Input: findById(tV1TP8gaS73VudWjQJ0ycTLHEfGlE5ar8NwlOlxGoFtEiw_xHU0N4Ut9VcXFsfW7CnnezB8JxleA3ediivMZRg)
  Output: Found document with name = WS TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Query to verify document has expired
  Input: findById(tV1TP8gaS73VudWjQJ0ycTLHEfGlE5ar8NwlOlxGoFtEiw_xHU0N4Ut9VcXFsfW7CnnezB8JxleA3ediivMZRg)
  Output: Error (expected) - Request failed with status 404: {"error":"Record not found (expired)"}
  ✓ PASS: Document expired (not found error)

═══════════════════════════════════════════════════════════
CLEANUP
═══════════════════════════════════════════════════════════
✓ Deleted test collection

╔════════════════════════════════════════════════════════╗
║          WEBSOCKET TTL TEST PASSED ✓                   ║
╚════════════════════════════════════════════════════════╝

WebSocket TTL expiration is working correctly:
  • Documents with TTL inserted via client expire correctly
  • Queries correctly return null for expired documents
✓ websocket_ttl.js completed successfully

╔════════════════════════════════════════╗
║           Test Summary                 ║
╚════════════════════════════════════════╝
Total: 10
Passed: 10
Failed: 0
✅ JavaScript direct examples complete!
📦 Building TypeScript client library...

> @ekodb/ekodb-client@0.35.0 prepare
> npm run build


> @ekodb/ekodb-client@0.35.0 build
> tsc


up to date, audited 44 packages in 714ms

12 packages are looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

> @ekodb/ekodb-client@0.35.0 build
> tsc

✅ TypeScript client built!

added 1 package, removed 1 package, and audited 9 packages in 451ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.35.0 (prepare: npm run build)
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

added 1 package, removed 1 package, and audited 13 packages in 460ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 3 packages have install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.35.0 (prepare: npm run build)
npm warn install-scripts   esbuild@0.28.1 (postinstall: node install.js)
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

> ekodb-typescript-examples@1.0.0 build
> tsc

✓ Client created

=== Batch Insert ===
✓ Batch inserted 5 records
✓ Verified: Found 5 total records in collection

=== Batch Update ===
✓ Batch updated 3 records

=== Batch Delete ===
✓ Batch deleted 3 records

=== Cleanup ===
✓ Deleted collection

✓ All batch operations completed successfully
=== ekoDB Advanced Chat Features Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: MF5KUDpGt9yFiW9LtiMxyxHpkPUf4imB8LnO-VLnasWOBtE58LFWgohw-dZr5F5AonsX7HVNoBjT8IDJYLDC2A

=== Sending Initial Message ===
✓ Message sent
  Response: The available product is **ekoDB**, a high-performance database product, priced at **$99**.

✓ Second message sent

=== Feature 1: Regenerate AI Response ===
✓ Message regenerated
  New response: ekoDB costs $99.

=== Feature 2: Edit Message ===
✓ Message content updated

=== Feature 3: Mark Message as Forgotten ===
✓ Message marked as forgotten (excluded from LLM context)

✓ Message unmarked as forgotten

=== Feature 4: Merge Chat Sessions ===
✓ Created second session: 2cNeH4GUF3srxwzg83vfcTGETNinYjOtEtppJxDbMfIRUMUwYAPEOcjr2gZogHVgbPK88-r4a4qqFnu35rPaTA
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted second session
✓ Deleted session
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: kJtlvfF7zG8J56wZO6P6MKSIwV-Akud3PV42OQffRW23h9egZteQSE-iQMAB4vEtAGou5A8bJXPZ5UDCEMXRTg

=== Sending Chat Message ===
Message ID: 1TfR9WrL0DkrkXyRr16pjc8BpHvjG06BM-DdOH-TXr4I0XJUN13vZSdP1Gzg1_UlDlS8x_NqyMMmY_oZj2xXyA

=== AI Response ===
- **ekoDB Cloud** — $499
- **ekoDB Pro** — $299
- **ekoDB** — $99

=== Context Used (3 snippets) ===
  Snippet 1: {
  collection: 'client_chat_basic_js',
  record: {
    id: '93dNm7NlmS2cOKq6rNu4slxclKd90355W1mdqDuMYtZlxg_HSc5pA8KxGo-A6_wPjkhQhUXX5V7jb9Di3A-qRg',
    description: 'Fully managed cloud database service product',
    name: 'ekoDB Cloud',
    price: 499
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 2: {
  collection: 'client_chat_basic_js',
  record: {
    name: 'ekoDB Pro',
    price: 299,
    description: 'Enterprise edition product with advanced features',
    id: 'A6Qw2iIvLtR2h4R9U4tYsRIm-3rjW6_GaUTIR0-5ymGO7vWJO3tPKCxoHM7KNjJDTn_stJQ0Z802iCHjZcI39Q'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 3: {
  collection: 'client_chat_basic_js',
  record: {
    description: 'A high-performance database product with AI capabilities',
    price: 99,
    name: 'ekoDB',
    id: 'n8PXCRF_zdVvnSap9RbejEzLIavYd7e--UFglxBennN9E3R5faB9XrUsO6SPubK15DLn6sEkVesxBupatSbO5A'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}

Execution Time: 1145ms

=== Token Usage ===
Prompt tokens: 13730
Completion tokens: 32
Total tokens: 13762

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
✓ Client created

=== List Chat Models ===
Available chat models by provider:
  openai:
    - tts-1-hd-1106
    - gpt-realtime-mini
    - gpt-5.4
    - gpt-4o-transcribe-diarize
    - gpt-image-1-mini
    - gpt-image-1.5
    - gpt-5.1-2025-11-13
    - gpt-5.6-terra
    - text-embedding-3-small
    - gpt-audio-1.5
    - gpt-6-astra
    - gpt-6.1-terra
    - gpt-6.1-sol-healthcare
    - gpt-6.2-sol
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
    - o3-2025-04-16
    - gpt-5.2-2025-12-11
    - chatgpt-image-latest
    - gpt-4.1-mini
    - gpt-4o-mini
    - gpt-image-2.5-sunburst
    - gpt-image-2.5-flare-2026-09-08
    - gpt-6-luna
    - gpt-6-astra-healthcare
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
  anthropic:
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
    - claude-sonnet-4-5-20250929
  gemini:
    - gemini-2.5-flash
    - gemini-2.5-pro
    - gemini-2.5-flash-preview-tts
    - gemini-2.5-pro-preview-tts
    - gemma-4-26b-a4b-it
    - gemma-4-31b-it
    - gemini-flash-latest
    - gemini-flash-lite-latest
    - gemini-pro-latest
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
    - genie-4
    - gemini-robotics-er-2-streaming-preview
    - gemini-3.5-live-translate-preview
    - lyria-realtime-exp
    - gemini-decision-1
Provider status:
  anthropic: ok 15 models
  gemini: ok 65 models
  openai: ok 103 models
  perplexity: not_configured (unverified) No Perplexity API Key

=== Get Specific Provider Models ===
OpenAI models: tts-1-hd-1106, gpt-realtime-mini, gpt-5.4, gpt-4o-transcribe-diarize, gpt-image-1-mini, gpt-image-1.5, gpt-5.1-2025-11-13, gpt-5.6-terra, text-embedding-3-small, gpt-audio-1.5, gpt-6-astra, gpt-6.1-terra, gpt-6.1-sol-healthcare, gpt-6.2-sol, gpt-4o-mini-transcribe-2025-12-15, gpt-5-2025-08-07, tts-1-1106, gpt-5.5-pro, gpt-5-pro-2025-10-06, chat-latest, gpt-5.2-pro-2025-12-11, gpt-4o-mini-transcribe-2025-03-20, gpt-audio-2025-08-28, gpt-5.4-pro-2026-03-05, gpt-realtime-translate, gpt-5.6-sol, gpt-5.5-pro-2026-04-23, gpt-6.2-astra, gpt-6.2-astra-healthcare, gpt-realtime-2.1-mini, tts-1, gpt-5-mini, omni-moderation-2024-09-26, gpt-5-mini-2025-08-07, gpt-realtime-2025-08-28, gpt-5.4-2026-03-05, gpt-live-transcribe, gpt-5-nano, gpt-5.6-luna, gpt-image-2.5-sunburst-2026-09-08, gpt-image-2.6-flare, gpt-5.4-mini-2026-03-17, gpt-image-2, gpt-5.4-pro, gpt-realtime-mini-2025-12-15, text-embedding-ada-002, gpt-4o-mini-tts, gpt-4o-2024-08-06, o3, gpt-realtime-2.1, gpt-4.1, gpt-5.5, text-embedding-3-large, gpt-6-sol, gpt-live-1.1, o3-2025-04-16, gpt-5.2-2025-12-11, chatgpt-image-latest, gpt-4.1-mini, gpt-4o-mini, gpt-image-2.5-sunburst, gpt-image-2.5-flare-2026-09-08, gpt-6-luna, gpt-6-astra-healthcare, gpt-5-nano-2025-08-07, gpt-audio-mini, gpt-4o-mini-tts-2025-03-20, gpt-5.2, gpt-4.1-mini-2025-04-14, gpt-4.1-2025-04-14, gpt-4o-mini-2024-07-18, gpt-5.4-nano-2026-03-17, gpt-4o-transcribe, gpt-image-2.5-flare, gpt-6.1-sol, gpt-6.2-sol-healthcare, gpt-4o-2024-11-20, omni-moderation-latest, gpt-realtime, tts-1-hd, gpt-realtime-1.5, gpt-realtime-2, gpt-5-search-api, gpt-5.5-2026-04-23, gpt-5.1, whisper-1, gpt-5.4-mini, gpt-5-pro, gpt-realtime-whisper, gpt-5.2-pro, gpt-live-1, gpt-image-2.6-sunburst, gpt-4o, gpt-4o-mini-tts-2025-12-15, gpt-image-2-2026-04-21, gpt-4o-mini-transcribe, gpt-audio, gpt-5.4-nano, gpt-5.3-codex, gpt-5, gpt-audio-mini-2025-12-15, gpt-transcribe, gpt-5-search-api-2025-10-14

=== Get Anthropic Models ===
Anthropic models: claude-fable-5-2, claude-haiku-5-5, claude-sonnet-5-5, claude-opus-5-5, claude-fable-5-1, claude-opus-5, claude-sonnet-5, claude-fable-5, claude-opus-4-8, claude-opus-4-7, claude-sonnet-4-6, claude-opus-4-6, claude-opus-4-5-20251101, claude-haiku-4-5-20251001, claude-sonnet-4-5-20250929

=== Get Non-Existent Provider ===
Expected error for non-existent provider: EkoDBApiError: Request failed with status 404: {"error":"Unknown provider 'nonexistent_provider_xyz'","error_kind":"unknown_provider"}

✓ Chat Models example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: fhOOqhFe0wBAdshNx6oVT3brpGWBUNM7ryGmU-G-xLrJFDr9JEgvIGM_12M7s4SJ0pJffWzRgLc5bl6mXBs4Og

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, a high-performance database product, priced at **$99**.

✓ Message 2 sent
  Response: ekoDB costs **$99**.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: pHxNs86HKn3s5K7pyr2z9C-Gd2wLS3x-dKWIFgoa0nJKCDXtU_RrRbpNBQA3gYwsGN70T3pflQUDPIBEbJsNsA
  Parent: fhOOqhFe0wBAdshNx6oVT3brpGWBUNM7ryGmU-G-xLrJFDr9JEgvIGM_12M7s4SJ0pJffWzRgLc5bl6mXBs4Og

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: pHxNs86HKn3s5K7pyr2z9C-Gd2wLS3x-dKWIFgoa0nJKCDXtU_RrRbpNBQA3gYwsGN70T3pflQUDPIBEbJsNsA (Untitled)
  Session 2: fhOOqhFe0wBAdshNx6oVT3brpGWBUNM7ryGmU-G-xLrJFDr9JEgvIGM_12M7s4SJ0pJffWzRgLc5bl6mXBs4Og (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: pHxNs86HKn3s5K7pyr2z9C-Gd2wLS3x-dKWIFgoa0nJKCDXtU_RrRbpNBQA3gYwsGN70T3pflQUDPIBEbJsNsA

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: cv2jo-dYqmfNmGiGw6hkGIfkHz5u7vjugT8Fw-Xc2mwm0M_7o0bK0GuQs4v0XD33pRhenlIWsNG9GPCSIt4T0g

=== List Collections ===
Total collections: 23
Sample collections: chat_turns__ek0_testing,chat_tasks__ek0_testing,schema_employees_client_go,schedules__ek0_testing,chat_agent_configs__ek0_testing

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
✓ Client created

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: mkw3-YfDCCBYWoN8uCDJTappO7Hf5CvmXb-4MSNp1UPeaq0Aw99r9qpfDbIW2grFyLQOnLyWkqYwvvgZTZ5KBg

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: Q1JyaIaJKhQMxdhZq5cCvu9pt2R5fUbcjDFgBsq5o9ApWAmsGRrusTAChqbIYF4ln1uSU5KT5ci2Y21Q4ednIA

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
=== ekoDB as Edge Cache - Simple Example ===

Creating edge cache function...
✓ Edge cache script created: ZPWJSENbKII6Fypb7JXz5IAX2746o7TFktbl5rsoWqrConaZFTUvCC43h0vZfaAQsNOgaLEI95l51cF_kGyMUg

Call 1: Cache miss (fetches from API)
Response time: 123ms
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "elevation": 32,
          "latitude": 40.710335,
          "timezone": "GMT",
          "utc_offset_seconds": 0,
          "generationtime_ms": 0.02086162567138672,
          "current_units": {
            "time": "iso8601",
            "temperature_2m": "°C",
            "interval": "seconds"
          },
          "longitude": -73.99308,
          "current": {
            "time": "2026-11-29T16:15",
            "interval": 900,
            "temperature_2m": 10.3
          },
          "timezone_abbreviation": "GMT"
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}

Call 2: Cache hit (served from ekoDB)
Response time: 1ms (123x faster!)
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "elevation": 32,
          "latitude": 40.710335,
          "timezone": "GMT",
          "utc_offset_seconds": 0,
          "generationtime_ms": 0.02086162567138672,
          "current_units": {
            "time": "iso8601",
            "temperature_2m": "°C",
            "interval": "seconds"
          },
          "longitude": -73.99308,
          "current": {
            "time": "2026-11-29T16:15",
            "interval": 900,
            "temperature_2m": 10.3
          },
          "timezone_abbreviation": "GMT"
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}

=== The Magic ===
- Your DATABASE is your EDGE
- No Redis needed
- No CDN needed
- No cache invalidation logic needed (TTL handles it)
- With ripples: All nodes auto-sync cache
- One service: Database + Cache + Edge Functions

✓ Example complete!

=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user
✅ Saved composed function: get_user_wrapper (calls fetch_user + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"value":"User 1","type":"String"}
   Department: {"type":"String","value":"engineering"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user (uses KV)
✅ Saved SWR function using composition: swr_user

First call (cache miss - will fetch from API):
   ⏱️  Duration: 55ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "website": "hildegard.org",
      "name": "Leanne Graham",
      "phone": "1-770-736-8031 x56442",
      "id": 1,
      "address": {
        "...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "website": "hildegard.org",
      "name": "Leanne Graham",
      "phone": "1-770-736-8031 x56442",
      "id": 1,
      "address": {
        "...
   🚀 Cache speedup: 55.0x faster!

📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user
✅ Level 2 function: fetch_slim_user (calls validate_user)
✅ Level 3 function: get_verified_user (calls fetch_slim_user)

📊 Result from 3-level nested composition:
   Records: 1
   Name: User 1
   Department: engineering

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow


✅ All composition examples completed!
🚀 ekoDB Advanced Functions Example

📋 Setting up test data...
✅ Created 10 products

📝 Example 1: List All Products

✅ Function saved
📊 Found 10 products
⏱️  Execution time: 0ms

📝 Example 2: Group Products by Category

✅ Function saved
📊 Found 2 categories
   Electronics: 6 items (avg $325.67)
   Furniture: 4 items (avg $294.00)
⏱️  Execution time: 0ms

📝 Example 3: Count All Products

✅ Function saved
📊 Total products: 10
⏱️  Execution time: 0ms

📝 Example 4: Multi-Stage Aggregation

✅ Function saved
📊 Category analysis (2 categories):
   Furniture:
      Products: 4 | Stock: 43 | Avg Rating: ⭐4.26
   Electronics:
      Products: 6 | Stock: 232 | Avg Rating: ⭐4.52

⏱️  Total execution time: 0ms
📈 Pipeline stages:

📝 Example 5: Project Specific Fields

✅ Function saved
📊 Product summaries (10 items, showing first 3):
   1. Office Lamp - $79 (⭐4.05)
   2. Wireless Mouse - $29 (⭐4.5)
   3. Desk Chair - $349 (⭐4.2)
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All advanced function examples completed!
🚀 ekoDB AI Functions Example

⚠️  Note: These examples require AI API credentials (OpenAI, etc.)

📋 Setting up test data...
✅ Created 3 articles

📝 Example 1: Simple Chat Completion

✅ Chat function saved
🤖 AI Response:
   Vector databases store embeddings—numeric representations of text, images, audio, or other data—and make it efficient to find items that are *similar in meaning or content*, not just exact matches.

Key benefits:

- **Semantic search:** Finds relevant results even when they use different wording from the query.
- **Fast nearest-neighbor retrieval:** Indexes such as HNSW or IVF can search large embedding collections efficiently.
- **Retrieval-augmented generation (RAG):** Retrieves relevant documents or passages to provide context to language models.
- **Recommendations and matching:** Finds similar products, users, documents, or other items.
- **Multimodal search:** Can support similarity search across images, audio, and other data when they are represented as vectors.
- **Metadata filtering:** Narrows similarity results by attributes such as date, category, or access permissions.
- **Operational support:** Many systems provide persistence, indexing, updates, and scaling for vector workloads.

They complement rather than replace traditional databases: exact lookups, transactions, and relational queries are often better handled by conventional databases, and vector search quality depends on the embedding model and index settings.
⏱️  Execution time: 0ms

📝 Example 2: Generate Embeddings

✅ Embedding function saved
📊 Generated embeddings for 3 articles
   1. "Getting Started with ekoDB" - 1536D vector
   2. "Advanced Query Patterns" - 1536D vector
   3. "Draft Article" - 1536D vector
⏱️  Execution time: 0ms

📝 Example 3: List All Articles

✅ Function saved
📊 Found 3 articles
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All AI examples completed!
🚀 ekoDB JavaScript Complete Functions Example

📋 Demonstrates: FindAll, Group, Count, Multi-stage Pipelines

📋 Setting up complete test data...
✅ Created 5 products

📝 Example 1: FindAll + Group (Simple Aggregation)

✅ Function saved: Wgd7X_mHzTyHkFuXIzSlywEOGG4rJvZUr3pY_bshUnuKa_M4P2h8uCsWasyZZmPF1e5KVzyEOnXLBqzqtVn7_Q
📊 Found 2 product groups
   {"count":{"value":2,"type":"Integer"},"avg_price":{"type":"Float","value":474},"category":{"type":"String","value":"Furniture"}}
   {"category":{"value":"Electronics","type":"String"},"avg_price":{"type":"Float","value":575.6666666666666},"count":{"value":3,"type":"Integer"}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {"count":{"type":"Integer","value":2},"category":{"type":"String","value":"Furniture"}}
   {"count":{"type":"Integer","value":3},"category":{"type":"String","value":"Electronics"}}
⏱️  Execution time: 0ms

📝 Example 4: High Rating Products

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 5: Function with Parameter Definition

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 6: Multi-Stage Pipeline (FindAll → Group → Count)

✅ Function saved
📊 Pipeline executed 3 stages
⏱️  Total execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All complete function examples finished!

💡 This example demonstrates ekoDB's Function system:
   ✅ FindAll operations
   ✅ Group aggregations (Count, Average)
   ✅ Multi-stage pipelines (FindAll → Group → Count)
   ✅ Parameter definitions
   ✅ Function management (save, call, delete)
🚀 ekoDB CRUD Functions Example

📋 Setting up test data...
✅ Created 10 test users

📝 Example 1: List All Users

✅ Function saved
📊 Found 10 users
⏱️  Execution time: 0ms

📝 Example 2: Count Users by Status

✅ Function saved
📊 User counts by status:
   inactive: 3 users
   active: 7 users
⏱️  Execution time: 0ms

📝 Example 3: Average Score by Role

✅ Function saved
📊 Average scores by role:
   admin: 20.0 (3 users)
   user: 70.0 (7 users)
⏱️  Execution time: 0ms

📝 Example 4: Top Users by Score

✅ Function saved
📊 Users (showing first 5 of 10):
   1. User 8 - Score: 80
   2. User 2 - Score: 20
   3. User 10 - Score: 100
   4. User 3 - Score: 30
   5. User 1 - Score: 10
⏱️  Execution time: 0ms

📝 Example 5: User Summary Statistics

✅ Function saved
📊 User summary (2 groups):
   active: 7 users, Total Score: 370
   inactive: 3 users, Total Score: 180
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All CRUD function examples completed!
🚀 ekoDB JavaScript KV Store & Wrapped Types Example

📋 Demonstrates:
   • Wrapped type field builders (UUID, Decimal, DateTime, etc.)
   • KV store operations (get, set, delete, exists, query)
   • KV operations within scripts
   • Combined wrapped types + KV workflows

📝 Example 1: Inserting Records with Wrapped Types

✅ Inserted order: C3kbUXXREJMuMWGJdzAweCJ_BjskMkBwDHJz5GNNoELEDkE3oSMGPSTk8b7sbEg60b1eiklr_EGFozppBjqnNw
✅ Inserted 2 products with wrapped types

📝 Example 2: Function with Wrapped Type Parameters

✅ Function saved: GxydgmOUsR57YOuCkhVS38rYguGOa3IiU_WfXOOSJ5p6i8rjMeHjeg_Va_EAmzaxz0kFLh3o2zLkPh3bZH_TaA
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"type":"Object","value":{"role":"admin","userId":"user_abc"}}
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: OZmXxF9ss-tS2Q5SHWGBVhnr7EBIEtf-yAqxXqAqrOGhmt7GXmhYec1mo8mCuJDbB-PNg_RooMh9ojW9aAuchA
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 6: Combined Wrapped Types + KV Function

✅ Function saved: vBmDEOvTN3fPsFDJedSrEeWJLf-aVejg7MmzERfWb2ymsbczJsuGlzPbNl1V_UDjfe4ZHmfukG160qM0B44g1Q
📊 Processed order with caching
⏱️  Stages executed: 3
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All KV & Wrapped Types examples completed!

💡 Key takeaways:
   ✅ Use Field.* helpers for type-safe wrapped values
   ✅ Field.decimal() preserves precision (no floating point errors)
   ✅ KV store is great for caching and quick lookups
   ✅ Stage.kv*() functions work within scripts
   ✅ Combine KV caching with collection inserts for real workflows
🚀 ekoDB Search Functions Example

📋 Setting up test data...
✅ Inserted 5 documents

📝 Example 1: List All Documents

✅ Function saved
📊 Found 5 documents
   1. Natural Language Processing (AI)
   2. Vector Databases Explained (Database)
   3. Database Design Principles (Database)
   4. Introduction to Machine Learning (AI)
   5. Getting Started with ekoDB (Database)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   AI: 2 documents
   Database: 3 documents
⏱️  Execution time: 0ms

📝 Example 3: Select Specific Fields

✅ Function saved
📊 Document titles (5 docs):
   1. Natural Language Processing
   2. Vector Databases Explained
   3. Database Design Principles
   4. Introduction to Machine Learning
   5. Getting Started with ekoDB
⏱️  Execution time: 0ms

📝 Example 4: Project Document Fields

✅ Function saved
📊 Projected documents (showing first 3):
   1. Natural Language Processing
   2. Vector Databases Explained
   3. Database Design Principles
⏱️  Execution time: 0ms

📝 Example 5: All Document Fields

✅ Function saved
📊 All documents (5 total, showing first 2):
   1. Natural Language Processing (AI)
   2. Vector Databases Explained (Database)
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search function examples completed!
🚀 ekoDB Functions Example (JavaScript Client)

✅ Client initialized (token exchange automatic)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

✅ Function saved: QHxm7PLrBjP8o6EarVFq23tsRYGL6SIxztZQD7GH7ciSFDAoY6fB4ZYWO3i0uQNVRo_1aMDCDF5Tw0J-TIMESA
📊 Found 5 records
⏱️  Execution time: 0ms

📝 Example 2: Parameterized Function

✅ Function saved
📊 Found 3 users (limited)
⏱️  Execution time: 0ms

📝 Example 3: Aggregation Function

✅ Function saved
📊 Statistics: 2 groups
   {"count":{"type":"Integer","value":5},"avg_score":{"type":"Float","value":50},"status":{"type":"String","value":"inactive"}}
   {"count":{"value":5,"type":"Integer"},"status":{"type":"String","value":"active"},"avg_score":{"type":"Float","value":60}}
⏱️  Execution time: 0ms

📝 Example 4: Function Management

📋 Total functions: 7
🔍 Retrieved function: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE operations require the encrypted ID
ℹ️  Only CALL can use either ID or label

📝 Example 5: Multi-Stage Pipeline

✅ Multi-stage function saved
📊 Pipeline executed 2 stages
⏱️  Total execution time: 0ms
📈 Stage breakdown:

📝 Example 6: Count Users

✅ Count function saved
📊 Total user count: 10
⏱️  Execution time: 0ms

✅ All examples completed successfully!

💡 Key Advantages of Using the Client:
   • Automatic token management
   • Type-safe Stage builders
   • ChatMessage helpers
   • Cleaner, more maintainable code
   • Built-in error handling
🧹 Cleaning up...
✅ Deleted collection
✅ Deleted test functions

=== Join Operations Examples ===

Setting up sample data...
✅ Sample data created

1. Single collection join (users with departments):
Found 2 users with department data:
  - Bob Smith: Sales
  - Alice Johnson: Engineering

2. Join with filtering:
Found 1 users in Engineering:
  - Alice Johnson: Building A

3. Join with user profiles:
Found 2 users with profile data:
  - Bob Smith: Sales Manager
  - Alice Johnson: Senior Software Engineer

4. Join orders with user data:
Found 2 completed orders:
  - Laptop ($1200) by Alice Johnson
  - Mouse ($25) by Alice Johnson

5. Complex join with multiple conditions:
Found 2 users with example.com emails:
  - Alice Johnson (alice@example.com): Building A
  - Bob Smith (bob@example.com): Building B

=== Cleanup ===
✅ Deleted test collections

✅ Join operations examples completed!
✓ Client created

=== KV Set ===
✓ Set key: session:user123

=== KV Get ===
Retrieved value: { type: 'Object', value: { userId: 123, username: 'john_doe' } }

=== Set Multiple Keys ===
✓ Set 3 keys

=== Get Multiple Keys ===
cache:product:1: { type: 'Object', value: { name: 'Product 1', price: 29.99 } }
cache:product:2: {
  value: { name: 'Product 2', price: 39.989999999999995 },
  type: 'Object'
}
cache:product:3: {
  value: { name: 'Product 3', price: 49.989999999999995 },
  type: 'Object'
}

=== KV Exists ===
Key exists: true

=== KV Find (Pattern Query) ===
Found 3 keys matching 'cache:product:.*'

=== KV Query (Alias for Find) ===
Total keys in store: 4

=== KV Delete ===
✓ Deleted key: session:user123
✓ Verified: Key exists after delete: false

=== Delete Multiple Keys ===
✓ Deleted 3 keys

✓ All KV operations completed successfully
=== Query Builder Examples ===

Setting up test data...
✅ Test data created

1. Simple equality query:
Found 2 active users

2. Range query with sorting:
Found 3 users aged 18-65

3. String operations:
Found 2 users with @example.com emails

4. IN operator:
Found 2 privileged users

5. Complex query with multiple conditions:
Found 1 active US users over 21

6. Pagination:
Page 1: 2 users

7. NOT IN operator:
Found 3 valid users

8. Using bypass flags:
Found 2 users (bypassed cache)

=== Cleanup ===
✅ Deleted test collection

✅ Query Builder examples completed!
=== Schema Management Examples ===

1. Creating user schema with basic fields:
✅ User schema created

2. Creating product schema with text index:
✅ Product schema with indexes created

3. Creating document schema with vector index:
✅ Document schema with vector index created

4. Retrieving collection schema:
Schema fields: [ 'age', 'email', 'name', 'status' ]
Schema version: 1

5. Retrieving collection metadata:
Collection has 4 fields

6. Creating employee schema with all constraint types:
✅ Employee schema with all constraints created

7. Updating constraints on an existing field:
status: required = true , enums = [ 'active', 'pending' ]
status after clearing: enums = []
✅ Constraints updated and read back

✅ Schema management examples completed!
=== Search Examples ===

Setting up test data...
✅ Test data created

1. Basic full-text search:
Found 2 results
  1. Score: 12.870, Matched: name, email
  2. Score: 6.270, Matched: name

2. Fuzzy search (typo tolerance):
Found 4 results with fuzzy matching
  1. Score: 13.200, Matched: title, bio
  2. Score: 13.200, Matched: bio, title
  3. Score: 13.200, Matched: bio, title
  4. Score: 13.200, Matched: title, bio

3. Search with field weights:
Found 4 results with weighted fields
  1. Score: 26.400, Matched: title, bio
  2. Score: 26.400, Matched: title, bio
  3. Score: 26.400, Matched: title, bio
  4. Score: 26.400, Matched: title, bio

4. Search with minimum score threshold:
Found 2 results with score >= 0.3
  1. Score: 6.600, Matched: bio
  2. Score: 6.600, Matched: bio

5. Search with stemming and exact match boosting:
Found 1 results (matches: work, working, worked)
  1. Score: 6.600, Matched: bio

6. Vector search (semantic search):
Found 3 semantically similar documents
  1. Score: 0.780, Matched:
  2. Score: 0.774, Matched:
  3. Score: 0.735, Matched:

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.509, Matched: content, title
  2. Score: 0.912, Matched: title, content
  3. Score: 0.294, Matched:

8. Case-sensitive search:
Found 1 results (case-sensitive)
  1. Score: 13.200, Matched: bio, skills

=== Cleanup ===
✅ Deleted test collections

✅ Search examples completed!
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: {
  id: '1_FjVl8j54_j9k2pXDmTcScaky6YiGkNFFV1vkUk0XLOIYS5300e9XDJQMHy3tt6JUVlKDIjaFTNl-K9xvVPgw'
}

=== Find by ID ===
Found: {
  value: { type: 'Integer', value: 42 },
  id: '1_FjVl8j54_j9k2pXDmTcScaky6YiGkNFFV1vkUk0XLOIYS5300e9XDJQMHy3tt6JUVlKDIjaFTNl-K9xvVPgw',
  active: { value: true, type: 'Boolean' },
  name: { type: 'String', value: 'Test Record' }
}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {
  value: { type: 'Integer', value: 100 },
  active: { type: 'Boolean', value: true },
  name: { type: 'String', value: 'Updated Record' },
  id: '1_FjVl8j54_j9k2pXDmTcScaky6YiGkNFFV1vkUk0XLOIYS5300e9XDJQMHy3tt6JUVlKDIjaFTNl-K9xvVPgw'
}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: KDP-jOtIZw0nE2laKKAwq0qGgBDvYZm_WWrMkeMoKDW_59u_Lh93kE8jMmESr8AUVWRMFqSNyQBahxDqku6KKg

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 4 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket example completed successfully
🚀 ekoDB JavaScript Client - Native SWR Function Examples

📋 Demonstrates:
   • Single-function SWR pattern (replaces 4-step pipeline)
   • Automatic cache checking, HTTP fetching, and cache setting
   • Built-in audit trail support
   • Duration string TTLs ('15m', '1h', '30s')
   • Multi-function pipeline integration
   • Dynamic TTL configuration


🧹 Cleaning up...
✓ Deleted 0 test functions and owned SWR resources

Example 1: Basic Native SWR
────────────────────────────────────────────────────────────────────────────────
Single function replaces KvGet → If → HttpRequest → KvSet pipeline
✓ Created native SWR script: github_user_native_js (NNsWaDMi1ccWW2CgF61pDVmK50jlLUu_cHPPMOYDmlrB-3JC3QCq05y5oQLf7A3mVwnSnEYl36hJvDdi6dOfVg)

First call (cache miss - will fetch from GitHub API):
  Response time: 240ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 5ms
  Speedup: 48.0x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_js (cx-vVxmCL8vSATzj-jiunwwgkrk4nayEfeui-Po2SZmzr4Co4dzIIczw4w1OoL_cQpHQJiWKuZE-a3Et86KH2Q)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_js' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_js (41gw4BI-NAAn6vm7sI_ZmGdoIOM2WNI-t8jjJX1-1uhKAQXnjm09AJXi5njI5XWCt_-JeKqyAtOYBbisxLr9zA)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_js' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_js (W29TsyJJ5Sh6GaezOJ13HmGlWO9l6uol1Et40o_7AEibhKtabSxX9kQ3vzP59PFCRfFXTswUvWI4p5GXMLyePQ)
  ✓ Cached with TTL: 5m (5 minutes)
  ✓ Cached with TTL: 1h (1 hour)
  ✓ Cached with TTL: 30s (30 seconds)

================================================================================
✅ Key Benefits of Native SWR:
✅ Single function: Replaces 4-function cache-aside pattern
✅ Duration strings: Use '15m', '1h', '2h' instead of calculating seconds
✅ Built-in audit: Optional collection parameter for automatic logging
✅ Auto-enrichment: output_field populates params for downstream functions
✅ Transactional: Works correctly in both transactional and non-transactional contexts
✅ KV-optimized: Uses native KV store with proper TTL handling

=== Performance Comparison ===
Legacy Pattern: KvGet → If → HttpRequest → KvSet → Insert (5 functions)
Native SWR:     SWR → Insert (2 functions)
Result:         60% fewer functions, cleaner code, same behavior 🎯

🧹 Cleaning up...
✓ Deleted 4 test functions and owned SWR resources

✅ All examples completed!
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_api_user_js_81217_1795969341458 (pSb4uNXLaG5WOxtFZUXg1NyI82zLq6pWSC3nuIqAkLrG1zmDWIylBYMoojBwGcCqwXCLocaGhcxiKj7kVMMaCw)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "website": "hildegard.org",
          "id": 1,
          "email": "Sincere@april.biz",
          "phone": "1-770-736-8031 x56442",
          "address": {
            "suite": "Apt. 556",
            "city": "Gwenborough",
            "street": "Kulas Light",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "zipcode": "92998-3874"
          },
          "username": "Bret",
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "name": "Leanne Graham"
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 1ms (served from cache)
✓ Lightning fast cache hit

=== SWR Pattern Summary ===
✅ Cache miss → Fetch from API → Store in ekoDB
✅ Cache hit → Instant response from ekoDB
✅ TTL handles automatic cache invalidation
🧹 Cleaning up...
✓ Cleanup complete

✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: 8RGxS43SCROMEK0KVjP-gYvvmYHQKxyyKc7y2YF57gP_56wWRe6gD41Gh4vh3CGEjpNM1EtYQ2xLMB4_6_aFGQ
Created Bob: $500 - ID: VDFFSF68NpQ2KIjYYHdgmeu0a6fy0mEyEZNTqkij4yAo72Df9Pkr8jS1GwXAvqjl4ygasSfkqBhmWtMWr1teWw

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): 3e140c4f-e05c-478b-87d0-fe2ab1524088

=== Example 2: Operations within Transaction ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

✓ Verified committed balances: Alice=$800, Bob=$700

=== Example 5: Rollback Demo ===
New transaction: 318e3fcd-6bf1-43ae-9b16-8d626e7163c7
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: tuCoEGu_Zo_M4kgTtc75hehXo4-L4IFKeC_tn7AwK5wzSzqpxaQOn58V5AQd9IthaFJehn7VWAIVl8ZDCdDMpA

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 4 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket TTL example completed successfully

💡 Note: Documents with TTL will automatically expire after the specified duration
Admin permissions read successfully
=== ekoDB Advanced CRUD Example (TypeScript) ===

--- Inserting base record ---
Inserted: hX7zw4TTLUiZbzt3DfDH9T-xgzA-5scpOqramdedgnV664_U7_6Y2tykGBi2mhyNhDG3UukbJaVWoUfQfx60vg

--- updateWithAction: increment ---
Score after increment: 150

--- updateWithAction: push ---
Tags after push: ["beginner","pro"]

--- updateWithAction: clear ---
temp_data after clear: null

--- updateWithActionSequence: multiple atomic actions ---
After sequence - score: 160, lives: 2, tags: ["beginner","pro","veteran"]

--- Cleanup ---
Deleted collection

=== All advanced CRUD operations completed ===
✓ Client created

=== Batch Insert ===
✓ Batch inserted 5 records
✓ Verified: Found 5 total records in collection

=== Batch Update ===
✓ Batch updated 3 records

=== Batch Delete ===
✓ Batch deleted 3 records

=== Cleanup ===
✓ Deleted collection

✓ All batch operations completed successfully
=== ekoDB Advanced Chat Features Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: xygxiucM6jA-NImhutb8ivlpFd81sbs4uJKJWy1uSzeXlwF-phCrYn59cqIGLyWh1wSiaoE56aKqZPjKPz2Few

=== Sending Initial Message ===
✓ Message sent
  Response: The available product is **ekoDB**, a high-performance database product, priced at **$99**.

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
✓ Created second session: B3eaq5ybZemEVXaHAJPta3I8hYlcepVtAW6yEahudNi4hfU907MrZRZCMKiz-0NzGeTm0KxGSUP1tWWwSaEyuw
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: xygxiucM6jA-NImhutb8ivlpFd81sbs4uJKJWy1uSzeXlwF-phCrYn59cqIGLyWh1wSiaoE56aKqZPjKPz2Few
✓ Deleted chat session: B3eaq5ybZemEVXaHAJPta3I8hYlcepVtAW6yEahudNi4hfU907MrZRZCMKiz-0NzGeTm0KxGSUP1tWWwSaEyuw
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: G1KvGLw1IdLbm1uO6wefVAVffkaT1Fu7Alm-N-GDCAQcsAbjGs8ZfV98b9AYm_lEDn9tBDw_r2iyyAFSyL18rA

=== Sending Chat Message ===
Message ID: -mNuIg1maUF7mD7xIkHJ6n2MZLsexo_yz7e9pl_eN928vx8nQWkIgcWt2exXWD9Nrym8tRGXV1aBvZth1ygKvA

=== AI Response ===
Available products and prices:

- **ekoDB** — 99
- **ekoDB Pro** — 299
- **ekoDB Cloud** — 499

The currency wasn’t specified.

=== Context Used (3 snippets) ===
  Snippet 1: {
  collection: 'client_chat_basic_ts',
  record: {
    description: 'A high-performance database product with AI capabilities',
    id: 'Nd8dhoUKVo1gomGyPjvKJufTX2epijP3qXGSOmQ15gneQpPtbcW_nfKKLowymRJIw80NMvfjmBeOo6eYc0lrGA',
    name: 'ekoDB',
    price: 99
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 2: {
  collection: 'client_chat_basic_ts',
  record: {
    description: 'Enterprise edition product with advanced features',
    id: '_W3tcGHhZQEXfPCtidurpMHH2qQRxaL2P2AkMMOe1FfKfgb_9yrcaL4xlaRm_QbEl2ecK6AYLjoXcyvu8qQ6WA',
    price: 299,
    name: 'ekoDB Pro'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 3: {
  collection: 'client_chat_basic_ts',
  record: {
    name: 'ekoDB Cloud',
    price: 499,
    description: 'Fully managed cloud database service product',
    id: 'sy-KYDrk5yzYDPzKKM1L03lMS_6Vt3nYMmz_CbBjkHT7trp7kCvKLsZI6mz8ZLMY0_G__85zNYBeTIMDCxS0Rg'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}

Execution Time: 4756ms

=== Token Usage ===
Prompt tokens: 41586
Completion tokens: 189
Total tokens: 41775

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
=== ekoDB Chat Message Stream (SSE) Example (TypeScript) ===

Created session: LnOuvWa0B9SupderbrGFc0PlBTPymZCvvZ52NguQsv9s1SegOlL5O3G8Gv_cvx8PpwzOhLmt-06OVdtsV5Drwg

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}ekoDB is a lightweight **NoSQL, document-oriented database** associated with the Go ecosystem. It stores flexible, JSON-like records rather than requiring a fixed relational schema. The exact features and deployment model depend on which ekoDB project or version you mean.

--- Stream complete ---
Message ID: qNC-Pl8cD35WU4RlcMvRZrHWO1T-j2YOtr6Qk2hznAQIGOccWOxciqiyKTMsz_AyTlgR0uFcEDPcbKQgKBLpVQ
Execution time: 4148ms
Context window: 128000 tokens

✓ Chat message stream example completed
✓ Client created

=== List Chat Models ===
Available chat models by provider:
  openai:
    - tts-1-hd-1106
    - gpt-realtime-mini
    - gpt-5.4
    - gpt-4o-transcribe-diarize
    - gpt-image-1-mini
    - gpt-image-1.5
    - gpt-5.1-2025-11-13
    - gpt-5.6-terra
    - text-embedding-3-small
    - gpt-audio-1.5
    - gpt-6-astra
    - gpt-6.1-terra
    - gpt-6.1-sol-healthcare
    - gpt-6.2-sol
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
    - o3-2025-04-16
    - gpt-5.2-2025-12-11
    - chatgpt-image-latest
    - gpt-4.1-mini
    - gpt-4o-mini
    - gpt-image-2.5-sunburst
    - gpt-image-2.5-flare-2026-09-08
    - gpt-6-luna
    - gpt-6-astra-healthcare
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
  anthropic:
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
    - claude-sonnet-4-5-20250929
  gemini:
    - gemini-2.5-flash
    - gemini-2.5-pro
    - gemini-2.5-flash-preview-tts
    - gemini-2.5-pro-preview-tts
    - gemma-4-26b-a4b-it
    - gemma-4-31b-it
    - gemini-flash-latest
    - gemini-flash-lite-latest
    - gemini-pro-latest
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
    - genie-4
    - gemini-robotics-er-2-streaming-preview
    - gemini-3.5-live-translate-preview
    - lyria-realtime-exp
    - gemini-decision-1
Provider status:
  anthropic: ok 15 models
  gemini: ok 65 models
  openai: ok 103 models
  perplexity: not_configured (unverified) No Perplexity API Key

=== Get Specific Provider Models ===
OpenAI models: tts-1-hd-1106, gpt-realtime-mini, gpt-5.4, gpt-4o-transcribe-diarize, gpt-image-1-mini, gpt-image-1.5, gpt-5.1-2025-11-13, gpt-5.6-terra, text-embedding-3-small, gpt-audio-1.5, gpt-6-astra, gpt-6.1-terra, gpt-6.1-sol-healthcare, gpt-6.2-sol, gpt-4o-mini-transcribe-2025-12-15, gpt-5-2025-08-07, tts-1-1106, gpt-5.5-pro, gpt-5-pro-2025-10-06, chat-latest, gpt-5.2-pro-2025-12-11, gpt-4o-mini-transcribe-2025-03-20, gpt-audio-2025-08-28, gpt-5.4-pro-2026-03-05, gpt-realtime-translate, gpt-5.6-sol, gpt-5.5-pro-2026-04-23, gpt-6.2-astra, gpt-6.2-astra-healthcare, gpt-realtime-2.1-mini, tts-1, gpt-5-mini, omni-moderation-2024-09-26, gpt-5-mini-2025-08-07, gpt-realtime-2025-08-28, gpt-5.4-2026-03-05, gpt-live-transcribe, gpt-5-nano, gpt-5.6-luna, gpt-image-2.5-sunburst-2026-09-08, gpt-image-2.6-flare, gpt-5.4-mini-2026-03-17, gpt-image-2, gpt-5.4-pro, gpt-realtime-mini-2025-12-15, text-embedding-ada-002, gpt-4o-mini-tts, gpt-4o-2024-08-06, o3, gpt-realtime-2.1, gpt-4.1, gpt-5.5, text-embedding-3-large, gpt-6-sol, gpt-live-1.1, o3-2025-04-16, gpt-5.2-2025-12-11, chatgpt-image-latest, gpt-4.1-mini, gpt-4o-mini, gpt-image-2.5-sunburst, gpt-image-2.5-flare-2026-09-08, gpt-6-luna, gpt-6-astra-healthcare, gpt-5-nano-2025-08-07, gpt-audio-mini, gpt-4o-mini-tts-2025-03-20, gpt-5.2, gpt-4.1-mini-2025-04-14, gpt-4.1-2025-04-14, gpt-4o-mini-2024-07-18, gpt-5.4-nano-2026-03-17, gpt-4o-transcribe, gpt-image-2.5-flare, gpt-6.1-sol, gpt-6.2-sol-healthcare, gpt-4o-2024-11-20, omni-moderation-latest, gpt-realtime, tts-1-hd, gpt-realtime-1.5, gpt-realtime-2, gpt-5-search-api, gpt-5.5-2026-04-23, gpt-5.1, whisper-1, gpt-5.4-mini, gpt-5-pro, gpt-realtime-whisper, gpt-5.2-pro, gpt-live-1, gpt-image-2.6-sunburst, gpt-4o, gpt-4o-mini-tts-2025-12-15, gpt-image-2-2026-04-21, gpt-4o-mini-transcribe, gpt-audio, gpt-5.4-nano, gpt-5.3-codex, gpt-5, gpt-audio-mini-2025-12-15, gpt-transcribe, gpt-5-search-api-2025-10-14

=== Get Anthropic Models ===
Anthropic models: claude-fable-5-2, claude-haiku-5-5, claude-sonnet-5-5, claude-opus-5-5, claude-fable-5-1, claude-opus-5, claude-sonnet-5, claude-fable-5, claude-opus-4-8, claude-opus-4-7, claude-sonnet-4-6, claude-opus-4-6, claude-opus-4-5-20251101, claude-haiku-4-5-20251001, claude-sonnet-4-5-20250929

=== Get Non-Existent Provider ===
Expected error for non-existent provider: EkoDBApiError: Request failed with status 404: {"error":"Unknown provider 'nonexistent_provider_xyz'","error_kind":"unknown_provider"}

✓ Chat Models example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: emBjhUXdbbsbZzFImPYWa9cXmKRFc0JxiHJ5kgfJNoyTPJxO84T9qWkD6YRIZ3p3ZlkIeFCx7_tJKNOVgXTKNg

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, described as a high-performance database product. It costs **$99**.

✓ Message 2 sent
  Response: ekoDB is priced at **99**; no currency was specified.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: c1RstY1zdHdJbtbuZq44GBWRl59cqvRlgvoC3K7yAKohWQRLk1tPQiq687h-9g_9RDIYLKXB7nHDXdpmdA5mBg
  Parent: emBjhUXdbbsbZzFImPYWa9cXmKRFc0JxiHJ5kgfJNoyTPJxO84T9qWkD6YRIZ3p3ZlkIeFCx7_tJKNOVgXTKNg

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: c1RstY1zdHdJbtbuZq44GBWRl59cqvRlgvoC3K7yAKohWQRLk1tPQiq687h-9g_9RDIYLKXB7nHDXdpmdA5mBg (Untitled)
  Session 2: emBjhUXdbbsbZzFImPYWa9cXmKRFc0JxiHJ5kgfJNoyTPJxO84T9qWkD6YRIZ3p3ZlkIeFCx7_tJKNOVgXTKNg (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: c1RstY1zdHdJbtbuZq44GBWRl59cqvRlgvoC3K7yAKohWQRLk1tPQiq687h-9g_9RDIYLKXB7nHDXdpmdA5mBg

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: blLI-wnQpcepWpPmhZ_FwSIJPXvF6Vq0yNu0S4UXdWPCo6v9S958be8uly3RHgduJGbyVYpqWTbyykw3Y89BHw

=== List Collections ===
Total collections: 27
Sample collections: chat_turns__ek0_testing,chat_tasks__ek0_testing,schema_products_client_js,schema_employees_client_go,schedules__ek0_testing

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
✓ Client created

=== Check Collection Exists (Before Creation) ===
Collection 'collection_utils_test_ts' exists: false

=== Creating Test Documents ===
Created 5 test documents

=== Check Collection Exists (After Creation) ===
Collection 'collection_utils_test_ts' exists: true

=== Count Documents ===
Document count in 'collection_utils_test_ts': 5

=== Check Non-Existent Collection ===
Collection 'nonexistent_collection_xyz' exists: false

=== Cleanup ===
Deleted collection 'collection_utils_test_ts'

✓ Collection Utilities example complete
✓ Client created
✓ conc_demo_pay saved
✓ conc_demo_rl_fail saved
✓ conc_demo_rl_skip saved
✓ conc_demo_lock saved

Invoke them like:
  POST /api/functions/conc_demo_pay_ts_86599_1795969362882 { "idempotency_key": "...", "amount": 100 }
  POST /api/functions/conc_demo_rl_fail_ts_86599_1795969362882 { "user_id": 42 }
  POST /api/functions/conc_demo_rl_skip_ts_86599_1795969362882 { "user_id": 42 }
  POST /api/functions/conc_demo_lock_ts_86599_1795969362882 { "resource": "queue:drain" }

✓ Cleaned up demo functions
=== ekoDB Convenience Methods Example ===

=== Native Object Creation ===
✓ Created record with plain object: {
  id: '3ZqsjOAxoHdMc8g1bnXWb6lxqoQTXLBcnbdt0GQdW-JU4T3XsocU2V6j2RRIHt_y7YK2vj0jWA5DaTcf7ITRow'
}

=== Upsert Operation ===
✓ First upsert (update): {
  email: { type: 'String', value: 'alice.j@newdomain.com' },
  active: { value: true, type: 'Boolean' },
  name: { type: 'String', value: 'Alice Johnson' },
  id: '3ZqsjOAxoHdMc8g1bnXWb6lxqoQTXLBcnbdt0GQdW-JU4T3XsocU2V6j2RRIHt_y7YK2vj0jWA5DaTcf7ITRow',
  age: { type: 'Integer', value: 29 }
}
✓ Second upsert (insert): { id: 'new-user-id' }

=== Find One Operation ===
✓ Found user by email: {
  email: { type: 'String', value: 'alice.j@newdomain.com' },
  name: { value: 'Alice Johnson', type: 'String' },
  id: '3ZqsjOAxoHdMc8g1bnXWb6lxqoQTXLBcnbdt0GQdW-JU4T3XsocU2V6j2RRIHt_y7YK2vj0jWA5DaTcf7ITRow',
  age: { value: 29, type: 'Integer' },
  active: { value: true, type: 'Boolean' }
}
✓ User not found (as expected)

=== Exists Check ===
✓ Record exists: true
✓ Fake record exists: false (should be false)

=== Pagination ===
✓ Inserted 25 records for pagination
✓ Page 1: 10 records (expected 10)
✓ Page 2: 10 records (expected 10)
✓ Page 3: 7 records (expected ~7)

=== Cleanup ===
✓ Deleted collection

✅ All convenience methods demonstrated successfully!
✓ Client created
✓ crypto_demo_hmac_ts saved
✓ crypto_demo_aes_ts saved
✓ crypto_demo_uuid_ts saved
✓ crypto_demo_totp_ts saved
✓ crypto_demo_encoding_ts saved

Invoke them with:
  POST /api/functions/crypto_demo_hmac_ts { "payload": "hi" }
  POST /api/functions/crypto_demo_aes_ts { "plaintext": "secret" }
  POST /api/functions/crypto_demo_uuid_ts
  POST /api/functions/crypto_demo_totp_ts
  POST /api/functions/crypto_demo_encoding_ts { "title": "Héllo World" }

✓ Cleaned up demo functions
=== Distinct Values Example ===

Inserting sample products...
Inserted 8 products

=== Distinct Categories (all products) ===
Found 3 distinct categories:
  - books
  - clothing
  - electronics

=== Distinct Statuses (all products) ===
Found 3 distinct statuses:
  - active
  - archived
  - discontinued

=== Distinct Statuses in Electronics ===
Found 2 distinct statuses for electronics:
  - active
  - discontinued

Cleanup done.
✓ Client created

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: Pe9lIvNGBFsOfa8h_khpYdNXGx4gZJH9sTxMyP5cBouNig5zzeOc4wGVKVPzN16TNjzJWo6l3Cp9NoKOGynFGg

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: IXHnMCfASh7AC3npfCjXP_88OwnhXTPgzHPDOV60cW4R0zmwrl8qt82xEjLKFOZJVrbSZdwBQoZHxGN4Orqb3A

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
=== ekoDB as Edge Cache - Simple Example ===

Creating edge cache function...
✓ Edge cache script created: 9PSQnqNxIqEu-yXz08j6LWnfTAc7uVyJehrMp19PfF4an9_iMiA9i_u0GLNnGDgyDB6qxkO8hc_zgh6_xG6hyA

Call 1: Cache miss (fetches from API)
Response time: 61ms
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "website": "hildegard.org",
          "username": "Bret",
          "phone": "1-770-736-8031 x56442",
          "email": "Sincere@april.biz",
          "address": {
            "street": "Kulas Light",
            "city": "Gwenborough",
            "zipcode": "92998-3874",
            "suite": "Apt. 556",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            }
          },
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "id": 1,
          "name": "Leanne Graham"
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}

Call 2: Cache hit (served from ekoDB)
Response time: 1ms (61x faster!)
Result: {
  "records": [
    {
      "value": {
        "value": {
          "website": "hildegard.org",
          "username": "Bret",
          "phone": "1-770-736-8031 x56442",
          "email": "Sincere@april.biz",
          "address": {
            "street": "Kulas Light",
            "city": "Gwenborough",
            "zipcode": "92998-3874",
            "suite": "Apt. 556",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            }
          },
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "id": 1,
          "name": "Leanne Graham"
        },
        "type": "Object"
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}

=== The Magic ===
- Your DATABASE is your EDGE
- No Redis needed
- No CDN needed
- No cache invalidation logic needed (TTL handles it)
- With ripples: All nodes auto-sync cache
- One service: Database + Cache + Edge Functions

✓ Example complete!

=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user
✅ Saved composed function: get_user_wrapper (calls fetch_user + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"type":"String","value":"User 1"}
   Department: {"type":"String","value":"engineering"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user (uses KV)
✅ Saved SWR function using composition: swr_user

First call (cache miss - will fetch from API):
   ⏱️  Duration: 49ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "id": 1,
      "address": {
        "geo": {
          "lng": "81.1496",
          "lat": "-37.3159"
        },
        "suite": "Apt. 556",
        "street": "Kula...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "id": 1,
      "address": {
        "geo": {
          "lng": "81.1496",
          "lat": "-37.3159"
        },
        "suite": "Apt. 556",
        "street": "Kula...
   🚀 Cache speedup: 49.0x faster!

📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user
✅ Level 2 function: fetch_slim_user (calls validate_user)
✅ Level 3 function: get_verified_user (calls fetch_slim_user)

📊 Result from 3-level nested composition:
   Records: 1
   Name: User 1
   Department: engineering

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow


✅ All composition examples completed!
client_function_contract: ok
🚀 ekoDB TypeScript Advanced Functions Example

📋 Setting up test data...
✅ Created 8 products

📝 Example 1: List All Products

✅ Function saved
📊 Found 8 products
⏱️  Execution time: 0ms

📝 Example 2: Group Products by Category

✅ Function saved
📊 Category breakdown:
   {"count":{"value":5,"type":"Integer"},"avg_price":{"value":367,"type":"Float"},"category":{"type":"String","value":"Electronics"}}
   {"category":{"value":"Furniture","type":"String"},"avg_price":{"type":"Float","value":365.6666666666667},"count":{"value":3,"type":"Integer"}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All advanced script examples finished!
🚀 ekoDB TypeScript AI Functions Example

📋 Setting up test data...
✅ Created 2 articles

📝 Example 1: Simple Chat Completion

✅ Chat script saved
🤖 AI Response:
   Vector databases store and search high-dimensional embeddings, which represent the meaning or features of text, images, audio, and other data. Their main benefits are:

- **Semantic search:** Find items that are similar in meaning, even when they don’t share exact keywords.
- **Fast similarity search at scale:** Specialized indexes make nearest-neighbor searches practical across large collections.
- **AI application support:** They’re commonly used for retrieval-augmented generation (RAG), recommendations, image search, and deduplication.
- **Metadata filtering:** Narrow similarity results by attributes such as date, category, or access permissions.
- **Flexible data handling:** Embeddings can represent many kinds of unstructured or multimodal content.

They complement rather than replace traditional databases, which are generally better for exact lookups, transactions, and structured queries.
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
🚀 ekoDB TypeScript Complete Functions Example

📋 Demonstrates: FindAll, Group, Count, Multi-stage Pipelines

📋 Setting up complete test data...
✅ Created 5 products

📝 Example 1: FindAll + Group (Simple Aggregation)

✅ Function saved: 5o2sSKnYA7FKGGJSMiCMWBtLapHlHyZPvfWrDkU3C_Br71HxStrjfYDrZgIpfRrfZskFBE7qVtS2gszt1H4esQ
📊 Found 2 product groups
   {"category":{"type":"String","value":"Furniture"},"avg_price":{"type":"Float","value":474},"count":{"type":"Integer","value":2}}
   {"count":{"type":"Integer","value":3},"avg_price":{"type":"Float","value":575.6666666666666},"category":{"value":"Electronics","type":"String"}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {"category":{"type":"String","value":"Furniture"},"count":{"value":2,"type":"Integer"}}
   {"count":{"type":"Integer","value":3},"category":{"value":"Electronics","type":"String"}}
⏱️  Execution time: 0ms

📝 Example 4: High Rating Products

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 5: UserFunction with Parameter Definition

✅ Function saved
📊 Found 5 products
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
🚀 ekoDB TypeScript CRUD Functions Example

📋 Setting up test data...
✅ Created 10 test users

📝 Example 1: List All Users

✅ Function saved
📊 Found 10 users
⏱️  Execution time: 0ms

📝 Example 2: Count Users by Status

✅ Function saved
📊 User counts by status:
   inactive: 3 users
   active: 7 users
⏱️  Execution time: 0ms

📝 Example 3: Average Score by Role

✅ Function saved
📊 Average score by role:
   {"count":{"value":3,"type":"Integer"},"avg_score":{"value":20,"type":"Float"},"role":{"type":"String","value":"admin"}}
   {"avg_score":{"value":70,"type":"Float"},"count":{"type":"Integer","value":7},"role":{"type":"String","value":"user"}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All CRUD script examples finished!
🚀 ekoDB TypeScript KV Store & Wrapped Types Example

📋 Demonstrates:
   • Wrapped type field builders (UUID, Decimal, DateTime, etc.)
   • KV store operations (get, set, delete, exists, query)
   • KV operations within scripts
   • Combined wrapped types + KV workflows

📝 Example 1: Inserting Records with Wrapped Types

✅ Inserted order: nQJ8C9ErkVL7-hy5TY100XYap7DXGwDUvcYBjijQhKyOSDOL70mvjyTu5dBU4pNZ0qbIP00jEFTCcrOEOMA6AA
✅ Inserted 2 products with wrapped types

📝 Example 2: UserFunction with Wrapped Type Parameters

✅ Function saved: ozM_UFWGc4hbWnLWanFmxneavDaHuikgoLxoi9lVOR0TJx3wPzW9DS7gIzaC2sEnIamYPguUzcFWtkQ6_1qOaA
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"type":"Object","value":{"role":"admin","userId":"user_abc"}}
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: NAao2jiZjt5Wf9UuUV9FdGP8bhvOPKi6gbWiaBaA5jnR_QmGRNdNF1c0vLsOjPACWl14_YsGNtYeOujmL2WkCw
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 6: Combined Wrapped Types + KV Function

✅ Function saved: 3hfD8QmA4HabFzI6nK2llMgEp4SxdzEsKzSdsf1WgoURmqydq9YrYm20KdiaLx5brMwRNZmlGCgtrEs7dURNxg
📊 Processed order with caching
⏱️  Stages executed: 3
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All KV & Wrapped Types examples completed!

💡 Key takeaways:
   ✅ Use Field.* helpers for type-safe wrapped values
   ✅ Field.decimal() preserves precision (no floating point errors)
   ✅ KV store is great for caching and quick lookups
   ✅ Stage.kv*() functions work within scripts
   ✅ Combine KV caching with collection inserts for real workflows
🚀 ekoDB TypeScript Search Functions Example

📋 Setting up test data...
✅ Inserted 5 documents

📝 Example 1: List All Documents

✅ Function saved
📊 Found 5 documents
   1. Database Design Principles (Database)
   2. Getting Started with ekoDB (Database)
   3. Natural Language Processing (AI)
   4. Introduction to Machine Learning (AI)
   5. Vector Databases Explained (Database)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   {"count":{"value":3,"type":"Integer"},"category":{"type":"String","value":"Database"}}
   {"count":{"type":"Integer","value":2},"category":{"type":"String","value":"AI"}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search script examples finished!
🚀 ekoDB Functions Example (TypeScript)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

ℹ️  Function 'get_active_users_client_ts' already existed — updated instead
✅ Function saved: 95sI0CjFbybjcL0RcNbCp7q1WcifFliYSVa4ISokOQ-PBQp0htPLgggoU2c-0XspXtYP789ARg0LU_dHwUNxNw
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: 4OnbcduCX_4rnvQD7JGEzsINVr2Abt-eIT-AQTPxYUBno4KkfLKdBA8aRh71Vd5GAqwO72IAX4-k05PF0BcjAQ
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: Tm5Iy4hRRozCjaeMsklXYbiLMSIpO4d8ZTORDp6eA6aERhU6icSo7N3Pk1VQeQvBDrqZ3ixsoTCSdnGgYUEXKw
📊 Statistics: 2 groups
   {"avg_score":{"value":50,"type":"Float"},"count":{"type":"Integer","value":5},"status":{"type":"String","value":"inactive"}}
   {"status":{"value":"active","type":"String"},"avg_score":{"type":"Float","value":60},"count":{"value":5,"type":"Integer"}}

📝 Example 4: UserFunction Management

📋 Total scripts: 9
🔍 Retrieved script: Get Active Users
✏️  function updated
🗑️  function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.

✅ All examples completed!
=== ekoDB Goal Template CRUD Example (TypeScript) ===

--- Creating goal template ---
Created template: Data Migration (id: U0rKv_yT1Zzj76mM-wuCA9TJ3qgWjDqwaAPqBtwptpEaVNUFqLECHo0PQ-dbkU6Elcygh6V6FLCMLDjgHhGBOg)

--- Listing templates ---
Templates: {
  count: 1,
  items: [
    {
      description: [Object],
      id: 'U0rKv_yT1Zzj76mM-wuCA9TJ3qgWjDqwaAPqBtwptpEaVNUFqLECHo0PQ-dbkU6Elcygh6V6FLCMLDjgHhGBOg',
      owner: [Object],
      steps: [Object],
      title: [Object]
    }
  ],
  total: 1
}

--- Getting template ---
Fetched: Data Migration

--- Updating template ---
Updated description: Updated: comprehensive data migration workflow

--- Deleting template ---
Template deleted successfully

✓ Goal template CRUD example completed
=== ekoDB Goals, Tasks & Agents Example (TypeScript) ===

--- Creating goal ---
Created goal: Deploy v2.0 (id: -Ad1tiDxk4Si64WOxL9Pd0_c2VXycwCgcgxBVEZubbgVM9prF1fKkUCA_73Uuze4vs3uo88DivE4wXznOZlZ-Q)

--- Listing goals ---
Goals: {
  "count": 1,
  "goals": [
    {
      "created_at": {
        "type": "DateTime",
        "value": "2026-11-29T16:22:48.018080+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 to production"
      },
      "id": "-Ad1tiDxk4Si64WOxL9Pd0_c2VXycwCgcgxBVEZubbgVM9prF1fKkUCA_73Uuze4vs3uo88DivE4wXznOZlZ-Q",
      "owner": {
        "type": "Object",
        "value": {
          "key_id": "3a0cdba0da7c060610042783cc758f1f",
          "key_label": "default_admin"
        }
      },
      "status": {
        "type": "String",
        "value": "pending"
      },
      "steps": {
        "type": "String",
        "value": "[{\"description\":\"Run test suite\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"
      },
      "title": {
        "type": "String",
        "value": "Deploy v2.0"
      },
      "updated_at": {
        "type": "DateTime",
        "value": "2026-11-29T16:22:48.018080+00:00"
      }
    }
  ],
  "total": 1
}

--- Getting goal ---
Fetched: Deploy v2.0

--- Updating goal ---
Updated description: Ship version 2.0 with hot-fix patches

--- Searching goals ---
Search results: {
  "count": 1,
  "items": [
    {
      "_score": 12.870000000000001,
      "created_at": {
        "type": "DateTime",
        "value": "2026-11-29T16:22:48.018080+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 with hot-fix patches"
      },
      "id": "-Ad1tiDxk4Si64WOxL9Pd0_c2VXycwCgcgxBVEZubbgVM9prF1fKkUCA_73Uuze4vs3uo88DivE4wXznOZlZ-Q",
      "owner": {
        "type": "Object",
        "value": {
          "key_id": "3a0cdba0da7c060610042783cc758f1f",
          "key_label": "default_admin"
        }
      },
      "status": {
        "type": "String",
        "value": "pending"
      },
      "steps": {
        "type": "String",
        "value": "[{\"description\":\"Run test suite\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to staging\"},{\"description\":\"Deploy to production\"}]"
      },
      "title": {
        "type": "String",
        "value": "Deploy v2.0"
      },
      "updated_at": {
        "type": "DateTime",
        "value": "2026-11-29T16:22:48.026270+00:00"
      }
    }
  ]
}

--- Goal step: start step 0 ---
Step 0 started on goal -Ad1tiDxk4Si64WOxL9Pd0_c2VXycwCgcgxBVEZubbgVM9prF1fKkUCA_73Uuze4vs3uo88DivE4wXznOZlZ-Q
--- Goal step: complete step 0 ---
Step 0 completed on goal -Ad1tiDxk4Si64WOxL9Pd0_c2VXycwCgcgxBVEZubbgVM9prF1fKkUCA_73Uuze4vs3uo88DivE4wXznOZlZ-Q
--- Goal step: fail step 1 ---
Step 1 failed on goal -Ad1tiDxk4Si64WOxL9Pd0_c2VXycwCgcgxBVEZubbgVM9prF1fKkUCA_73Uuze4vs3uo88DivE4wXznOZlZ-Q

--- Completing goal ---
Goal status: pending_review
--- Approving goal ---
Goal status after approve: in_progress

--- Creating goal to reject ---
--- Rejecting goal ---
Goal status after reject: failed


--- Creating task ---
Created task: Hourly Health Check (id: uGdeUSME6Z4eCULXNMxwE_Dx50Idk7ui5ip0Hw7mV8HCJ2rUQ-P85-pTwPXlUAAISKErInMO0jw8U5TCwH98NQ)

--- Listing tasks ---
Tasks: {
  "count": 1,
  "items": [
    {
      "action": {
        "type": "String",
        "value": "health_check"
      },
      "config": {
        "type": "Object",
        "value": {
          "endpoint": "/health"
        }
      },
      "cron": {
        "type": "String",
        "value": "0 * * * *"
      },
      "id": "uGdeUSME6Z4eCULXNMxwE_Dx50Idk7ui5ip0Hw7mV8HCJ2rUQ-P85-pTwPXlUAAISKErInMO0jw8U5TCwH98NQ",
      "name": {
        "type": "String",
        "value": "Hourly Health Check"
      },
      "owner": {
        "type": "Object",
        "value": {
          "key_id": "3a0cdba0da7c060610042783cc758f1f",
          "key_label": "default_admin"
        }
      }
    }
  ],
  "total": 1
}

--- Getting task ---
Fetched: Hourly Health Check

--- Starting task ---
Task status: running

--- Succeeding task ---
Task status after succeed: active

--- Pausing task ---
Task status after pause: paused

--- Resuming task ---
Task status after resume: active

--- Failing task ---
Task status after fail: active

--- Getting due tasks ---
Due tasks: {
  "count": 0,
  "items": []
}

--- Deleting task ---
Task deleted successfully


--- Creating agent ---
Created agent: SupportBot (id: IjeTnrhr1CFWURjqYw1gyNuvjdt-NGl-7qxWt3hQ8vlQly2UI2AnAxy0nLyNMU6kBVf59p-vNqJD56pMtMU52A)

--- Listing agents ---
Agents: {
  "count": 1,
  "items": [
    {
      "deployment_id": {
        "type": "String",
        "value": "deploy_prod_1"
      },
      "id": "IjeTnrhr1CFWURjqYw1gyNuvjdt-NGl-7qxWt3hQ8vlQly2UI2AnAxy0nLyNMU6kBVf59p-vNqJD56pMtMU52A",
      "llm_model": {
        "type": "String",
        "value": "gpt-6-luna"
      },
      "name": {
        "type": "String",
        "value": "SupportBot"
      },
      "owner": {
        "type": "Object",
        "value": {
          "key_id": "3a0cdba0da7c060610042783cc758f1f",
          "key_label": "default_admin"
        }
      },
      "run_policy": {
        "type": "String",
        "value": "{\"trigger\":{\"allow_write_operations\":false,\"write_tools\":[]},\"eval\":{\"allow_write_operations\":false,\"write_tools\":[]},\"customer\":{\"allow_write_operations\":false,\"write_tools\":[]}}"
      },
      "system_prompt": {
        "type": "String",
        "value": "You are a helpful customer support agent."
      }
    }
  ],
  "total": 1
}

--- Getting agent by ID ---
Fetched: SupportBot

--- Getting agent by name ---
By name: SupportBot (id: IjeTnrhr1CFWURjqYw1gyNuvjdt-NGl-7qxWt3hQ8vlQly2UI2AnAxy0nLyNMU6kBVf59p-vNqJD56pMtMU52A)

--- Updating agent ---
Updated agent: SupportBot

--- Getting agents by deployment ---
Agents in deployment: {
  "count": 0,
  "items": []
}
WARNING: agents-by-deployment omitted created agent IjeTnrhr1CFWURjqYw1gyNuvjdt-NGl-7qxWt3hQ8vlQly2UI2AnAxy0nLyNMU6kBVf59p-vNqJD56pMtMU52A; TODO: check/fix the server-side deployment lookup

--- Deleting agent ---
Agent deleted successfully

--- Cleanup: deleting goals ---
Goals deleted successfully

=== All goals, tasks & agents operations completed ===
=== Join Operations Examples ===

Setting up sample data...
✅ Sample data created

1. Single collection join (users with departments):
Found 2 users with department data:
  - Bob Smith: Sales
  - Alice Johnson: Engineering

2. Join with filtering:
Found 1 users in Engineering:
  - Alice Johnson: Building A

3. Join with user profiles:
Found 2 users with profile data:
  - Bob Smith: Sales Manager
  - Alice Johnson: Senior Software Engineer

4. Join orders with user data:
Found 2 completed orders:
  - Laptop ($1200) by Alice Johnson
  - Mouse ($25) by Alice Johnson

5. Complex join with multiple conditions:
Found 2 users with example.com emails:
  - Alice Johnson (alice@example.com): Building A
  - Bob Smith (bob@example.com): Building B


✅ Join operations examples completed!
=== Cleanup ===
✅ Deleted test collections
✓ Client created
✓ ts_users_register saved
✓ ts_users_login saved
✓ ts_users_verify_token saved

=== Auth flow defined as pure stored functions ===
Call them like:
  POST /api/functions/jwt_register_ts_87949_1795969368462 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_login_ts_87949_1795969368462 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_verify_ts_87949_1795969368462 { "token": "<jwt>" }

Set JWT_SECRET in ekoDB's environment_vars whitelist before invoking.

✓ Cleaned up demo functions
=== ekoDB KV Document Linking Example (TypeScript) ===

--- Setup: creating KV key and documents ---
Set KV key: session:admin
Inserted document 1: ckzSIBC33dA9VO2BSTq_nfUchc0K9SZ__wpg2JYkPIi8V7FMOZpTakMtKCH8WOG4Qh5y4M6gCW6Y30gDUlU0ug
Inserted document 2: gX0QgFOJiFSl2BkXDHxFKRub6IQZ07vezfoOthasZ34jdZAtnmHQx9PH8Ux2B3memSlI_LIJrlijIFGCDNyU-g

--- Linking documents to KV key ---
Linked doc ckzSIBC33dA9VO2BSTq_nfUchc0K9SZ__wpg2JYkPIi8V7FMOZpTakMtKCH8WOG4Qh5y4M6gCW6Y30gDUlU0ug: null
Linked doc gX0QgFOJiFSl2BkXDHxFKRub6IQZ07vezfoOthasZ34jdZAtnmHQx9PH8Ux2B3memSlI_LIJrlijIFGCDNyU-g: null

--- Getting links for KV key ---
Links: [
  {
    "collection": "kv_links_example_ts_87978_1795969368550",
    "document_id": "gX0QgFOJiFSl2BkXDHxFKRub6IQZ07vezfoOthasZ34jdZAtnmHQx9PH8Ux2B3memSlI_LIJrlijIFGCDNyU-g",
    "field_path": null,
    "created_at": "2026-11-29T16:22:48.635514Z",
    "last_accessed": "2026-11-29T16:22:48.636166Z",
    "metadata": {}
  },
  {
    "collection": "kv_links_example_ts_87978_1795969368550",
    "document_id": "ckzSIBC33dA9VO2BSTq_nfUchc0K9SZ__wpg2JYkPIi8V7FMOZpTakMtKCH8WOG4Qh5y4M6gCW6Y30gDUlU0ug",
    "field_path": null,
    "created_at": "2026-11-29T16:22:48.634684Z",
    "last_accessed": "2026-11-29T16:22:48.636166Z",
    "metadata": {}
  }
]

--- Unlinking document ---
Unlinked doc gX0QgFOJiFSl2BkXDHxFKRub6IQZ07vezfoOthasZ34jdZAtnmHQx9PH8Ux2B3memSlI_LIJrlijIFGCDNyU-g: null

--- Verifying remaining links ---
Remaining links: [
  {
    "collection": "kv_links_example_ts_87978_1795969368550",
    "document_id": "ckzSIBC33dA9VO2BSTq_nfUchc0K9SZ__wpg2JYkPIi8V7FMOZpTakMtKCH8WOG4Qh5y4M6gCW6Y30gDUlU0ug",
    "field_path": null,
    "created_at": "2026-11-29T16:22:48.634684Z",
    "last_accessed": "2026-11-29T16:22:48.637177Z",
    "metadata": {}
  }
]

=== All KV linking operations completed ===

--- Cleanup ---
Cleanup complete
✓ Client created

=== KV Set ===
✓ Set key: session:user123

=== KV Get ===
Retrieved value: { type: 'Object', value: { userId: 123, username: 'john_doe' } }

=== KV Batch Set ===
✓ Batch set 3 keys
  kv_ops_ts_88011_1795969368731:cache:product:1: success
  kv_ops_ts_88011_1795969368731:cache:product:2: success
  kv_ops_ts_88011_1795969368731:cache:product:3: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  kv_ops_ts_88011_1795969368731:cache:product:1: { price: 29.99, name: 'Product 1' }
  kv_ops_ts_88011_1795969368731:cache:product:2: { name: 'Product 2', price: 39.99 }
  kv_ops_ts_88011_1795969368731:cache:product:3: { name: 'Product 3', price: 49.99 }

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
  kv_ops_ts_88011_1795969368731:cache:product:1: deleted
  kv_ops_ts_88011_1795969368731:cache:product:2: deleted
  kv_ops_ts_88011_1795969368731:cache:product:3: deleted

✓ All KV operations completed successfully
=== KV Precision: Float vs Decimal ===

=== Test 1: Using JavaScript Floats (LOSES PRECISION) ===
✓ Stored products with float prices

Retrieved float prices:
  Widget A: $29.99 (expected $29.99) ✓
  Widget B: $39.99 (expected $39.99) ✓
  Widget C: $49.99 (expected $49.99) ✓

=== Test 2: Using Field.decimal() (PRESERVES PRECISION) ===
✓ Stored products with decimal prices

Retrieved decimal prices:
  Widget A: $29.99 (expected $29.99) ✓
  Widget B: $39.99 (expected $39.99) ✓
  Widget C: $49.99 (expected $49.99) ✓

=== Test 3: Sum Calculation Comparison ===
  Float sum: $119.97 (expected $119.97)
  Decimal sum: $119.97 (expected $119.97)

=== Test 4: Extreme Precision Example ===
  Float 0.1 + 0.2 = 0.30000000000000004 (should be 0.3)
  Decimal "0.30" = 0.30 (exact!)

=== Cleanup ===

=== Summary ===
✅ Use Field.decimal() for monetary values, percentages, and
   any case where floating-point errors are unacceptable.
✅ Field.decimal() stores values as strings internally,
   preserving exact precision across all operations.

=== Cleanup ===
✓ Cleaned up test keys
✓ Client created
✓ ts_route_admin → GET /api/route/users/admin
✓ ts_route_user_by_id → GET /api/route/users/:id
✓ ts_route_user_posts → GET /api/route/users/:id/posts/:post_id
✓ ts_route_org_create_member → POST /api/route/orgs/:org/members

Try them with curl:
  curl http://localhost:8080/api/route/users/admin
  curl http://localhost:8080/api/route/users/42
  curl http://localhost:8080/api/route/users/42/posts/7
  curl -X POST http://localhost:8080/api/route/orgs/acme/members \
       -H 'Content-Type: application/json' -d '{"name":"alice"}'

✓ Cleaned up demo functions
=== Query Builder Examples ===

Setting up test data...
✅ Test data created

1. Simple equality query:
Found 2 active users

2. Range query with sorting:
Found 3 users aged 18-65

3. String operations:
Found 2 users with @example.com emails

4. IN operator:
Found 2 privileged users

5. Complex query with multiple conditions:
Found 1 active US users over 21

6. Pagination:
Page 1: 2 users

7. NOT IN operator:
Found 3 valid users

8. Using bypass flags:
Found 2 users (bypassed cache)

=== Cleanup ===
✅ Deleted test collection

✅ Query Builder examples completed!
=== ekoDB Raw Completion Stream (SSE) Example ===

--- Basic SSE Raw Completion ---
Response: For traditional painting, the three primary colors are **red, yellow, and blue**. For light, they’re **red, green, and blue**.

--- Structured Output via SSE ---
JSON response: [
  {
    "name": "Mercury",
    "diameter_km": 4879
  },
  {
    "name": "Venus",
    "diameter_km": 12104
  },
  {
    "name": "Earth",
    "diameter_km": 12742
  }
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello!

=== Done ===
=== ekoDB Schedule Management Example (TypeScript) ===

--- Creating schedule ---
Created schedule: Nightly Database Backup (id: 4fa9c781-cb66-42f5-9c6e-e35ff094e7e1, cron: 0 0 2 * * *)

--- Listing schedules ---
Schedules: {
  "count": 1,
  "schedules": [
    {
      "created_at": "2026-11-29T16:22:53.048804Z",
      "created_by": {
        "key_id": "3a0cdba0da7c060610042783cc758f1f",
        "key_label": "default_admin"
      },
      "cron_expression": "0 0 2 * * *",
      "description": null,
      "enabled": true,
      "function_label": "schedule_noop_typescript_89151_1795969373014",
      "id": "4fa9c781-cb66-42f5-9c6e-e35ff094e7e1",
      "last_execution": null,
      "name": "Nightly Database Backup",
      "next_execution": "2026-11-30T02:00:00Z",
      "parameters": {},
      "stats": {
        "avg_execution_time_ms": 0,
        "failed_executions": 0,
        "last_error": null,
        "successful_executions": 0,
        "total_executions": 0
      },
      "timezone": "UTC",
      "updated_at": "2026-11-29T16:22:53.048804Z"
    }
  ]
}

--- Schedule stats ---
Active schedules: 0

--- Getting schedule ---
Fetched: Nightly Database Backup (cron: 0 0 2 * * *)

--- Updating schedule ---
Updated: Nightly Full Backup (new cron: 0 0 3 * * *)

--- Triggering schedule ---
Trigger response: {
  "schedule_id": "4fa9c781-cb66-42f5-9c6e-e35ff094e7e1",
  "status": "triggered"
}

--- Pausing schedule ---
Schedule enabled after pause: false

--- Resuming schedule ---
Schedule enabled after resume: true

--- Deleting schedule ---
Schedule deleted successfully

=== All schedule operations completed ===
=== Schema Management Examples ===

1. Creating user schema with basic fields:
✅ User schema created

2. Creating product schema with text index:
✅ Product schema with indexes created

3. Creating document schema with vector index:
✅ Document schema with vector index created

4. Retrieving collection schema:
Schema fields: [ 'age', 'email', 'name', 'status' ]
Schema version: 1

5. Retrieving collection metadata:
Collection has 4 fields

6. Creating employee schema with all constraint types:
✅ Employee schema with all constraints created

7. Updating constraints on an existing field:
status: required = true , enums = [ 'active', 'pending' ]
status after clearing: enums = []
✅ Constraints updated and read back

✅ Schema management examples completed!
=== Search Examples ===

Setting up test data...
✅ Test data created

1. Basic full-text search:
Found 2 results
  1. Score: 12.870, Matched: email, name
  2. Score: 6.270, Matched: name

2. Fuzzy search (typo tolerance):
Found 4 results with fuzzy matching
  1. Score: 13.200, Matched: bio, title
  2. Score: 13.200, Matched: title, bio
  3. Score: 13.200, Matched: bio, title
  4. Score: 13.200, Matched: bio, title

3. Search with field weights:
Found 4 results with weighted fields
  1. Score: 26.400, Matched: bio, title
  2. Score: 26.400, Matched: title, bio
  3. Score: 26.400, Matched: title, bio
  4. Score: 26.400, Matched: title, bio

4. Search with minimum score threshold:
Found 2 results with score >= 0.3
  1. Score: 6.600, Matched: bio
  2. Score: 6.600, Matched: bio

5. Search with stemming and exact match boosting:
Found 1 results (matches: work, working, worked)
  1. Score: 6.600, Matched: bio

6. Vector search (semantic search):
Found 3 semantically similar documents
  1. Score: 0.767, Matched:
  2. Score: 0.761, Matched:
  3. Score: 0.753, Matched:

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.501, Matched: content, title
  2. Score: 0.907, Matched: title, content
  3. Score: 0.304, Matched:

8. Case-sensitive search:
Found 1 results (case-sensitive)
  1. Score: 13.200, Matched: skills, bio

9. Vector search with a metadata pre-filter (category = ml):
Found 2 documents in category "ml" (NLP excluded)
  1. Deep Learning Fundamentals (category: ml)
  2. Introduction to Machine Learning (category: ml)

Paired vector search: document=Rust Programming Answer, query=Rust Programming Question

✅ Search examples completed!
=== Cleanup ===
✅ Deleted test collections
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: {
  id: '2fqk7TlV3uWo81XykXYs1rX-5h3PGWitxzYggh-AdAGI3rH3YzhQ7irWVZseUW_RffXREtJ25G7dbeN4rsDzEA'
}

=== Find by ID ===
Found: {
  tags: { value: [ 'tag1', 'tag2', 'tag3' ], type: 'Array' },
  metadata: { type: 'Object', value: { key: 'value', nested: [Object] } },
  name: { value: 'Test Record', type: 'String' },
  value: { value: 42, type: 'Integer' },
  user_id: { type: 'String', value: '550e8400-e29b-41d4-a716-446655440000' },
  embedding: { value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ], type: 'Array' },
  created_at: { type: 'String', value: '2026-11-29T16:22:53.656Z' },
  active: { value: true, type: 'Boolean' },
  categories: { type: 'Array', value: [ 'electronics', 'computers' ] },
  data: { type: 'String', value: 'aGVsbG8gd29ybGQ=' },
  id: '2fqk7TlV3uWo81XykXYs1rX-5h3PGWitxzYggh-AdAGI3rH3YzhQ7irWVZseUW_RffXREtJ25G7dbeN4rsDzEA',
  price: { value: 99.99, type: 'Float' }
}

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Test Record
  value (Integer): 42
  active (Boolean): true
  price (Decimal): 99.99
  created_at (DateTime): 2026-11-29T16:22:53.656Z
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): [ 'tag1', 'tag2', 'tag3' ]
  metadata (Object): { key: 'value', nested: { deep: true } }
  embedding (Vector): [ 0.1, 0.2, 0.3, 0.4, 0.5 ]
  categories (Set): [ 'electronics', 'computers' ]
  data (Bytes): 11 bytes
Plain record: {
  tags: [ 'tag1', 'tag2', 'tag3' ],
  metadata: { key: 'value', nested: { deep: true } },
  name: 'Test Record',
  value: 42,
  user_id: '550e8400-e29b-41d4-a716-446655440000',
  embedding: [ 0.1, 0.2, 0.3, 0.4, 0.5 ],
  created_at: '2026-11-29T16:22:53.656Z',
  active: true,
  categories: [ 'electronics', 'computers' ],
  data: 'aGVsbG8gd29ybGQ=',
  id: '2fqk7TlV3uWo81XykXYs1rX-5h3PGWitxzYggh-AdAGI3rH3YzhQ7irWVZseUW_RffXREtJ25G7dbeN4rsDzEA',
  price: 99.99
}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {
  tags: { type: 'Array', value: [ 'tag1', 'tag2', 'tag3' ] },
  created_at: { type: 'String', value: '2026-11-29T16:22:53.656Z' },
  embedding: { value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ], type: 'Array' },
  categories: { type: 'Array', value: [ 'electronics', 'computers' ] },
  name: { type: 'String', value: 'Updated Record' },
  data: { type: 'String', value: 'aGVsbG8gd29ybGQ=' },
  value: { type: 'Integer', value: 100 },
  price: { type: 'Float', value: 99.99 },
  metadata: { value: { key: 'value', nested: [Object] }, type: 'Object' },
  user_id: { value: '550e8400-e29b-41d4-a716-446655440000', type: 'String' },
  active: { type: 'Boolean', value: true },
  id: '2fqk7TlV3uWo81XykXYs1rX-5h3PGWitxzYggh-AdAGI3rH3YzhQ7irWVZseUW_RffXREtJ25G7dbeN4rsDzEA'
}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: Hyrg3PvnPKix9TXjANZsq9QREajilcX-oWdE8U8lXhQHoeFJhLcHtnAiwpvHlD_AOi5mXNZN8rkqiCkNqv2bJw

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 4 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket example completed successfully
🚀 ekoDB TypeScript Client - Native SWR Function Examples

📋 Demonstrates:
   • Single-function SWR pattern (replaces 4-step pipeline)
   • Automatic cache checking, HTTP fetching, and cache setting
   • Built-in audit trail support
   • Duration string TTLs ('15m', '1h', '30s')
   • Multi-function pipeline integration
   • Dynamic TTL configuration


🧹 Cleaning up...
✓ Deleted 0 test scripts and owned SWR resources

Example 1: Basic Native SWR
────────────────────────────────────────────────────────────────────────────────
Single function replaces KvGet → If → HttpRequest → KvSet pipeline
✓ Created native SWR script: github_user_native_ts (bXgWkEwmYsC0fbwdG2GoHc0OLd7Qb8qLXDz1ePd0EORjuWQ5BQYSYvuk-vz7YOJLvDLuh7CdE3nhY6rS4qL5Gw)

First call (cache miss - will fetch from GitHub API):
  Response time: 50ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 1ms
  Speedup: 50.0x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_ts (aZUU9CtINobf829Lzgxrx3hEhNlQuGoy1XPBAxs_6b0MULUmLBTQ9f-G_agiU0aFZ0gNmy_7016uovL72th4sA)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_ts' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_ts (UJsxAwY-6w2V1O4rMO0sed3rMKAhBbjB6ubQ0Z4ULpU2NZORHx_5eQXaewAbX4Cr9ojmV-5Z0IflA_oOyTfnQQ)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_ts' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_ts (S97XMBxZdqcyE5u-Rf4JDGwme9P0mtrwVO30cfOctCzCPU1vFrZUSgC3f1JTNhvzDZTWpYvFGIPmy4MCM1tKqg)
  ✓ Cached with TTL: 5m (5 minutes)
  ✓ Cached with TTL: 1h (1 hour)
  ✓ Cached with TTL: 30s (30 seconds)

================================================================================
✅ Key Benefits of Native SWR:
✅ Single function: Replaces 4-function cache-aside pattern
✅ Duration strings: Use '15m', '1h', '2h' instead of calculating seconds
✅ Built-in audit: Optional collection parameter for automatic logging
✅ Auto-enrichment: output_field populates params for downstream functions
✅ Transactional: Works correctly in both transactional and non-transactional contexts
✅ KV-optimized: Uses native KV store with proper TTL handling

=== Performance Comparison ===
Legacy Pattern: KvGet → If → HttpRequest → KvSet → Insert (5 functions)
Native SWR:     SWR → Insert (2 functions)
Result:         60% fewer functions, cleaner code, same behavior 🎯

🧹 Cleaning up...
✓ Deleted 4 test scripts and owned SWR resources

✅ All examples completed!
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_api_user_ts_89580_1795969374673 (BcPBiISPQc_N5RLgUzueFvpffunPepZ-iM38QvCjYEiy_QdE8UdGPJspzXtY1WF6tF41ogvG6YxzKyzMeFMh3Q)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "website": "hildegard.org",
          "phone": "1-770-736-8031 x56442",
          "id": 1,
          "name": "Leanne Graham",
          "email": "Sincere@april.biz",
          "username": "Bret",
          "company": {
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net"
          },
          "address": {
            "suite": "Apt. 556",
            "zipcode": "92998-3874",
            "city": "Gwenborough",
            "street": "Kulas Light",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            }
          }
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 1ms (served from cache)
Result (cached): {
  "records": [
    {
      "value": {
        "value": {
          "website": "hildegard.org",
          "phone": "1-770-736-8031 x56442",
          "id": 1,
          "name": "Leanne Graham",
          "email": "Sincere@april.biz",
          "username": "Bret",
          "company": {
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net"
          },
          "address": {
            "suite": "Apt. 556",
            "zipcode": "92998-3874",
            "city": "Gwenborough",
            "street": "Kulas Light",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            }
          }
        },
        "type": "Object"
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment script: fetch_product_reviews_ts_89580_1795969374673 (TGX-oTfXrABjdpjkk-N4FEM86CMdtLejGJl-gBm_dPS9LCFiQwORps0DMUOSE-RpHQOrFsuRQGx-B_1V8yEG2g)

Step 4: Call enrichment function - Fetches from 2 APIs + stores merged result
Enriched data: {
  "records": [
    {
      "value": {
        "value": {
          "brand": "Essence",
          "category": "beauty",
          "images": [
            "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
          ],
          "minimumOrderQuantity": 48,
          "tags": [
            "beauty",
            "mascara"
          ],
          "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
          "stock": 99,
          "returnPolicy": "No return policy",
          "sku": "BEA-ESS-ESS-001",
          "id": 1,
          "availabilityStatus": "In Stock",
          "discountPercentage": 10.48,
          "price": 9.99,
          "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
          "title": "Essence Mascara Lash Princess",
          "dimensions": {
            "height": 13.08,
            "width": 15.14,
            "depth": 22.99
          },
          "warrantyInformation": "1 week warranty",
          "weight": 4,
          "reviews": [
            {
              "reviewerEmail": "eleanor.collins@x.dummyjson.com",
              "comment": "Would not recommend!",
              "date": "2025-04-30T09:41:02.053Z",
              "reviewerName": "Eleanor Collins",
              "rating": 3
            },
            {
              "comment": "Very satisfied!",
              "reviewerEmail": "lucas.gordon@x.dummyjson.com",
              "rating": 4,
              "date": "2025-04-30T09:41:02.053Z",
              "reviewerName": "Lucas Gordon"
            },
            {
              "date": "2025-04-30T09:41:02.053Z",
              "rating": 5,
              "comment": "Highly impressed!",
              "reviewerEmail": "eleanor.collins@x.dummyjson.com",
              "reviewerName": "Eleanor Collins"
            }
          ],
          "meta": {
            "qrCode": "https://cdn.dummyjson.com/public/qr-code.png",
            "createdAt": "2025-10-09T14:47:01.588Z",
            "updatedAt": "2026-05-23T11:27:41.868Z",
            "barcode": "5784719087687"
          },
          "rating": 2.56,
          "shippingInformation": "Ships in 3-5 business days"
        },
        "type": "Object"
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Multi-API data fetched, merged, and cached atomically

=== Why This Is Powerful ===

✓ No separate cache layer (Redis, Memcached) needed
✓ No manual cache invalidation (TTL handles it)
✓ No separate edge infrastructure (ekoDB IS the edge)
✓ Atomic operations (function executes as transaction)
✓ With multi-node + ripples: Auto-sync across all nodes
✓ Sub-millisecond cache hits from internal storage
✓ One service instead of many (cache + API gateway + database)

=== Real-World Use Cases ===

1. API Gateway Pattern:
   - Client → ekoDB Function → Check cache → Call microservices → Merge → Cache

2. Database Federation:
   - Query multiple DBs (Postgres, MongoDB) + external APIs
   - Merge results in one function call

3. IoT Data Enrichment:
   - Sensor data + weather API + location API
   - Enrich and cache in one atomic operation

4. E-commerce Product Pages:
   - Product info + reviews + inventory + pricing
   - All from different sources, cached together

✓ Example complete - Your database IS your edge!

✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: CULYPKr1p4OPMPx4PuY3L9KYPo9p_c1fwnSZAbJfkxFRjSPSRryXFlJv55RAlMbdabDx71dJTRYmF455t-CtZQ
Created Bob: $500 - ID: nXF2kJkPTXBE6EPfdfgtbFNTBy-5pIPwFKVgPS0e-f8qaua8dg21QaXhcrDDLtacZKsFoEysllS2FG8A8Oy-4w

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): a23a677b-fdf0-467b-a1c9-5332ed4597cd

=== Example 2: Operations within Transaction ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

✓ Verified committed balances: Alice=$800, Bob=$700

=== Example 5: Rollback Demo ===
New transaction: b850b762-f83a-4d00-9b84-eb534cd886aa
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Create User Function ===
Created user function with ID: 5rbTOH8_LkZyY2Wg4_7kogiKoOTOpSCZ1sr8-umFfiwhKreLwSogwzFI-zw1VhCR2sdmLtSfS0kvqOfaL_ISrw

=== Get User Function ===
Retrieved: get_active_users_ts - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 9 user functions:
  - conc_demo_rl_fail_ts_86599_1795969362882: Rate-limit (fail mode)
  - get_active_users_ts: Get Active Users
  - fetch_product_reviews_ts_89580_1795969374673: Fetch Product with Reviews (Multi-API)
  - fetch_product_reviews_ts_62433_1795969270788: Fetch Product with Reviews (Multi-API)
  - conc_demo_rl_skip_ts_86599_1795969362882: Rate-limit (skip mode)
  - conc_demo_rl_skip_ts_56246_1795969248887: Rate-limit (skip mode)
  - get_active_users_client_ts: Get Active Users (Updated)
  - conc_demo_rl_fail_ts_56246_1795969248887: Rate-limit (fail mode)
  - get_active_users_client_js: Get Active Users (Updated)

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
=== WebSocket Chat Streaming Example (TypeScript) ===

Created chat session: HwYigI97bZzPMQzsRtpYEKuS9_E0fm_cnrlwG-4II_cHkeXF6HMO7y9BwTDHEfmCbOdywJk3SvEgoiWcUBWvMQ

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: lxMcgQU3tuTHGrmugE5sQkC-RxGDIbvyfZB7QjvEgo99_bfNmGqIwlLBaQP9UymjOZ3eWYpG3-SCNECA41diog
Execution time: 789ms
Token usage: {"cached_input_tokens":0,"completion_tokens":13,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":36}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....
=== WebSocket Subscription Example ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_ts' ===
✓ Subscribed (subscription_id: sub_4b6f8369145244cda8c0ae52fae87d90)

=== Performing mutations to trigger notifications ===
Inserting a record...
✓ Inserted record: fq9V0nf0jsRGbFTglIggG4vRQyLCjGNy0Uxt1U_xBmd82FqAiK0S_Y8G8wk6z4uKph0A8QFHHwNrLJhIK7IA6Q
  📡 Notification received for fq9V0nf0jsRGbFTglIggG4vRQyLCjGNy0Uxt1U_xBmd82FqAiK0S_Y8G8wk6z4uKph0A8QFHHwNrLJhIK7IA6Q

Inserting another record...
✓ Inserted record: J3SBC4YFzc3ePbH_bUghOJMTGo-YkgAHEpFy2DtTQnIhvnqE2P7aaTZ-nKEuBdKc2L1aKHsL0KfSfbCNE8UzIw
  📡 Notification received for J3SBC4YFzc3ePbH_bUghOJMTGo-YkgAHEpFy2DtTQnIhvnqE2P7aaTZ-nKEuBdKc2L1aKHsL0KfSfbCNE8UzIw

=== Unsubscribing ===
✓ Unsubscribed: {"collection":"ws_subscribe_example_ts","found":true,"unsubscribed":true}

✓ WebSocket subscription example completed successfully
✓ Deleted collection 'ws_subscribe_example_ts'
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: D7DodG57VrDm8gkhHOZoKEOkoIK28Q_299noRMNf8Lk_gE8mOfVoIdveHI6-Fqasml5A2Z9QD3rjswDEWH5OVQ

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved 1 record(s) via WebSocket
  Record 1: 5 fields

=== Cleanup ===
✓ Deleted collection

✓ WebSocket TTL example completed successfully

💡 Note: Documents with TTL will automatically expire after the specified duration
=== Bypass Ripple Example ===

1. Basic insert (ripple enabled):
   Inserted with ripple: {"id":"qwxFZuSmYOgCF1iPbGxzH-FfLJgyXDl_8oSO5Q6YbaeH-SNobqGcLTHLdXwzxceUOFFNMd4b_iyah03Ih6s4yw"}

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: {"id":"jf1HneV5etSKr6hJkMp12gbMwt_fHqDlhe8dpgz6ML8C2vALLIFMT7ngv5sYaQZh5OPNvQTehC1RGPMqQn02Mw"}

3. Update with bypass_ripple:
   Updated with bypass_ripple: {"name":{"value":"Product 1","type":"String"},"price":{"type":"Integer","value":150},"id":"qwxFZuSmYOgCF1iPbGxzH-FfLJgyXDl_8oSO5Q6YbaeH-SNobqGcLTHLdXwzxceUOFFNMd4b_iyah03Ih6s4yw"}

4. Delete with bypass_ripple:
   Deleted with bypass_ripple

5. Batch insert with bypass_ripple:
   Batch inserted with bypass_ripple: 2 records

6. Upsert with bypass_ripple:
   Upserted with bypass_ripple: {"id":"custom-id"}

✅ All bypass_ripple operations completed successfully!
Client created

Setting up test data...
Inserted 4 test users

Example 1: Select specific fields (id, name, email only)
  Found 3 active users
  Fields returned: ["name","email","id"]
  First user: Alice Johnson <alice@example.com>

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: ["status","name","created_at","id","email","age","bio","avatar_url","user_role"]

Example 3: Complex query with projection (active users, ages 18-65)
  Found 3 active users (ages 18-65)
    - Dave Brown (age 45)
    - Alice Johnson (age 30)
    - Bob Smith (age 25)

Example 4: Query inactive users with profile fields
  Found 1 inactive users
    - Carol White: Manager

Example 5: Compare full vs projected data
  Full query:
    - 12 fields per record
    - Fields: ["name","age","email","api_key","status","user_role","created_at","secret_token","bio","avatar_url","id","password"]
  Projected query:
    - 3 fields per record
    - Fields: ["id","email","name"]
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
✅ All JavaScript integration tests complete!
🟣 Building Kotlin client library...
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :compileKotlin UP-TO-DATE
> Task :compileJava NO-SOURCE
> Task :processResources NO-SOURCE
> Task :classes UP-TO-DATE
> Task :jar UP-TO-DATE
> Task :assemble UP-TO-DATE
> Task :loadKtlintReporters UP-TO-DATE
> Task :runKtlintCheckOverKotlinScripts UP-TO-DATE
> Task :ktlintKotlinScriptCheck UP-TO-DATE
> Task :runKtlintCheckOverMainSourceSet UP-TO-DATE
> Task :ktlintMainSourceSetCheck UP-TO-DATE
> Task :runKtlintCheckOverTestSourceSet UP-TO-DATE
> Task :ktlintTestSourceSetCheck UP-TO-DATE
> Task :compileTestKotlin UP-TO-DATE
> Task :compileTestJava NO-SOURCE
> Task :processTestResources NO-SOURCE
> Task :testClasses UP-TO-DATE
> Task :test UP-TO-DATE
> Task :check UP-TO-DATE
> Task :build UP-TO-DATE

BUILD SUCCESSFUL in 5s
11 actionable tasks: 11 up-to-date
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
✅ Kotlin client built!
=== Running Kotlin example: ClientAdmin.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
Admin permissions read successfully

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientAdvancedCrud.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Advanced CRUD Example ===

--- Inserting base record ---
Inserted: hrzyhARSweUx7RTVVKdkPCeTiNMftish0PJr8sexaPFTdQxrvMH4jlFGpEC1y9DWq72I3yWkGk4Whe1kF51_cw

--- updateWithAction: increment views ---
After increment: EkoRecord(fields={views=ObjectValue(value={type=StringValue(value=Integer), value=IntegerValue(value=15)}), tags=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[StringValue(value=kotlin), StringValue(value=example)])}), score=ObjectValue(value={value=FloatValue(value=100.0), type=StringValue(value=Float)}), name=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Counter Record)}), id=StringValue(value=hrzyhARSweUx7RTVVKdkPCeTiNMftish0PJr8sexaPFTdQxrvMH4jlFGpEC1y9DWq72I3yWkGk4Whe1kF51_cw)})

--- updateWithAction: push to tags ---
After push: EkoRecord(fields={id=StringValue(value=hrzyhARSweUx7RTVVKdkPCeTiNMftish0PJr8sexaPFTdQxrvMH4jlFGpEC1y9DWq72I3yWkGk4Whe1kF51_cw), score=ObjectValue(value={value=FloatValue(value=100.0), type=StringValue(value=Float)}), name=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Counter Record)}), views=ObjectValue(value={value=IntegerValue(value=15), type=StringValue(value=Integer)}), tags=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[StringValue(value=kotlin), StringValue(value=example), StringValue(value=advanced)])})})

--- updateWithActionSequence: multiple operations ---
After sequence: EkoRecord(fields={id=StringValue(value=hrzyhARSweUx7RTVVKdkPCeTiNMftish0PJr8sexaPFTdQxrvMH4jlFGpEC1y9DWq72I3yWkGk4Whe1kF51_cw), name=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Counter Record)}), tags=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[StringValue(value=kotlin), StringValue(value=example), StringValue(value=advanced), StringValue(value=sequenced)])}), views=ObjectValue(value={value=IntegerValue(value=115), type=StringValue(value=Integer)}), score=ObjectValue(value={type=StringValue(value=Float), value=FloatValue(value=75.0)})})

--- Cleanup ---
Deleted collection: kotlin_advanced_crud_example

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientBatchOperations.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Batch Operations Example ===

=== Batch Insert ===
✓ Inserted 5 records
  IDs: JFMd_GLumLE_7kGxQuTrPrtc3KxqrdaH1iePZFyXWoUAQL1QjNdVlvp-pX1oo5dCUlNoKQGMNJHTqGUTgeo3Wg, UAykP3BjDT2z9Xtu6wrhIGcOlb8D1NI0-4uhUtIvvS2BCcFdOepwHXlev6utGMTXJXCl9BskuFmTk6tx2JLWDg, 0O0DP7HDVmesNp0MNeEwvXlLmAzdcN8x-ebE2cdOke5H0qLY8gaJfWLSCEGSh4rdfpgXsi7Jw5aUniEm7vNm8w...

=== Batch Update ===
✓ Updated 3 records; 0 failed

=== Batch Delete ===
✓ Deleted 2 records

=== Cleanup ===
✓ Deleted collection: kotlin_batch_example

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientChatAdvanced.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Advanced Chat Features Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: xGqLjIGVvRoePkWDLNLRZvDDt29IAgDGELycJ3ZB51mNgndIKAvxBgVCnsApXaXPSJw6espO7CT_yMpMO-GcFA

=== Sending Initial Message ===
✓ Message sent
  Responses: ["The available product is **ekoDB**, described as a high-performance database product, priced at **$99**."]

✓ Second message sent

=== Regenerating AI Response ===
✓ AI response regenerated
  New responses: ["ekoDB costs **99**. The currency isn’t specified."]

=== Updating Message ===
✓ Updated message content

=== Toggling Forgotten Status ===
✓ Marked message as forgotten (excluded from context)

=== Creating Second Session for Merge ===
✓ Created second session: Ih3q9rUpSY5g6RXBcpCJVk5yLuZYN_RDHkIBx_xOEhLxylf6BChKPIj7UTDI2S_AcVh1UCaQawLIhH9D5xnqXg

=== Merging Sessions ===
✓ Merged sessions
  Total messages in merged session: 5

=== Deleting Message ===
✓ Deleted message

=== Cleanup ===
✓ Deleted chat session: Ih3q9rUpSY5g6RXBcpCJVk5yLuZYN_RDHkIBx_xOEhLxylf6BChKPIj7UTDI2S_AcVh1UCaQawLIhH9D5xnqXg
✓ Deleted chat session: xGqLjIGVvRoePkWDLNLRZvDDt29IAgDGELycJ3ZB51mNgndIKAvxBgVCnsApXaXPSJw6espO7CT_yMpMO-GcFA
✓ Deleted collection: kotlin_chat_advanced_example

✓ Advanced chat features example completed successfully

BUILD SUCCESSFUL in 14s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientChatBasic.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Basic Chat Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: PB8XxZ4j14LPeqyFrQ3WVfKEYUMbccf_KNwMDzHv5pC---X4kjKMhuH0EVDPXkHUHk0zRymD1-T7WmK6qeWWEQ

=== Sending Chat Message ===
✓ Chat response:
  Message ID: "0Lt9btnVEIW7lXS4LPhAG5SX42MjF0dz2Y2W0575uuPaG_ADPT76-H1_3v4eGuAjgu_8H-0DcgzMOg3yY3xttA"
  Responses: ["ekoDB is a high-performance database with intelligent caching, real-time capabilities, and AI integration. Its features include natural-language chat for querying your database, plus full-text, vector, and hybrid search with automatic context retrieval."]

=== Cleanup ===
✓ Deleted chat session
✓ Deleted collection: kotlin_chat_basic_example

✓ Basic chat example completed successfully

BUILD SUCCESSFUL in 10s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientChatMessageStream.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
=== ekoDB Chat Message Stream (SSE) Example (Kotlin) ===

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
Created session: e4fdH3M57sPUv6XCbpbjgVXuqQEj-GCYpEMicElqHm_YkyCmqyxnlsU83oBo9Wze-i8LgWw94YkiGuBsyIMl6g

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}**ekoDB** is a database platform intended to give applications—particularly AI agents—persistent storage for data and memory. The name can refer to different projects, though, so if you share where you encountered it (a website, repo, or product), I can describe that specific ekoDB.

--- Stream complete ---
Message ID: t4w0Ym5hHQGyL9UZHjfZudK2XVYrOMxA8YJ8IDFF6YGpYpXlngjo_Hzl2ZJT4rXbO-vEVJXFBALmiCYAfHo8mg
Execution time: 4457ms
Context window: 128000 tokens

✓ Chat message stream example completed

BUILD SUCCESSFUL in 13s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientChatModels.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Chat Models Example ===

=== List Chat Models ===
Available chat models by provider:
  openai:
    - tts-1-hd-1106
    - gpt-realtime-mini
    - gpt-5.4
    - gpt-4o-transcribe-diarize
    - gpt-image-1-mini
    - gpt-image-1.5
    - gpt-5.1-2025-11-13
    - gpt-5.6-terra
    - text-embedding-3-small
    - gpt-audio-1.5
    - gpt-6-astra
    - gpt-6.1-terra
    - gpt-6.1-sol-healthcare
    - gpt-6.2-sol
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
    - o3-2025-04-16
    - gpt-5.2-2025-12-11
    - chatgpt-image-latest
    - gpt-4.1-mini
    - gpt-4o-mini
    - gpt-image-2.5-sunburst
    - gpt-image-2.5-flare-2026-09-08
    - gpt-6-luna
    - gpt-6-astra-healthcare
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
  anthropic:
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
    - claude-sonnet-4-5-20250929
  gemini:
    - gemini-2.5-flash
    - gemini-2.5-pro
    - gemini-2.5-flash-preview-tts
    - gemini-2.5-pro-preview-tts
    - gemma-4-26b-a4b-it
    - gemma-4-31b-it
    - gemini-flash-latest
    - gemini-flash-lite-latest
    - gemini-pro-latest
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
    - genie-4
    - gemini-robotics-er-2-streaming-preview
    - gemini-3.5-live-translate-preview
    - lyria-realtime-exp
    - gemini-decision-1
Provider status:
  anthropic: ok 15 models
  gemini: ok 65 models
  openai: ok 103 models
  perplexity: not_configured (unverified) No Perplexity API Key

=== Get OpenAI Models ===
OpenAI models: tts-1-hd-1106, gpt-realtime-mini, gpt-5.4, gpt-4o-transcribe-diarize, gpt-image-1-mini, gpt-image-1.5, gpt-5.1-2025-11-13, gpt-5.6-terra, text-embedding-3-small, gpt-audio-1.5, gpt-6-astra, gpt-6.1-terra, gpt-6.1-sol-healthcare, gpt-6.2-sol, gpt-4o-mini-transcribe-2025-12-15, gpt-5-2025-08-07, tts-1-1106, gpt-5.5-pro, gpt-5-pro-2025-10-06, chat-latest, gpt-5.2-pro-2025-12-11, gpt-4o-mini-transcribe-2025-03-20, gpt-audio-2025-08-28, gpt-5.4-pro-2026-03-05, gpt-realtime-translate, gpt-5.6-sol, gpt-5.5-pro-2026-04-23, gpt-6.2-astra, gpt-6.2-astra-healthcare, gpt-realtime-2.1-mini, tts-1, gpt-5-mini, omni-moderation-2024-09-26, gpt-5-mini-2025-08-07, gpt-realtime-2025-08-28, gpt-5.4-2026-03-05, gpt-live-transcribe, gpt-5-nano, gpt-5.6-luna, gpt-image-2.5-sunburst-2026-09-08, gpt-image-2.6-flare, gpt-5.4-mini-2026-03-17, gpt-image-2, gpt-5.4-pro, gpt-realtime-mini-2025-12-15, text-embedding-ada-002, gpt-4o-mini-tts, gpt-4o-2024-08-06, o3, gpt-realtime-2.1, gpt-4.1, gpt-5.5, text-embedding-3-large, gpt-6-sol, gpt-live-1.1, o3-2025-04-16, gpt-5.2-2025-12-11, chatgpt-image-latest, gpt-4.1-mini, gpt-4o-mini, gpt-image-2.5-sunburst, gpt-image-2.5-flare-2026-09-08, gpt-6-luna, gpt-6-astra-healthcare, gpt-5-nano-2025-08-07, gpt-audio-mini, gpt-4o-mini-tts-2025-03-20, gpt-5.2, gpt-4.1-mini-2025-04-14, gpt-4.1-2025-04-14, gpt-4o-mini-2024-07-18, gpt-5.4-nano-2026-03-17, gpt-4o-transcribe, gpt-image-2.5-flare, gpt-6.1-sol, gpt-6.2-sol-healthcare, gpt-4o-2024-11-20, omni-moderation-latest, gpt-realtime, tts-1-hd, gpt-realtime-1.5, gpt-realtime-2, gpt-5-search-api, gpt-5.5-2026-04-23, gpt-5.1, whisper-1, gpt-5.4-mini, gpt-5-pro, gpt-realtime-whisper, gpt-5.2-pro, gpt-live-1, gpt-image-2.6-sunburst, gpt-4o, gpt-4o-mini-tts-2025-12-15, gpt-image-2-2026-04-21, gpt-4o-mini-transcribe, gpt-audio, gpt-5.4-nano, gpt-5.3-codex, gpt-5, gpt-audio-mini-2025-12-15, gpt-transcribe, gpt-5-search-api-2025-10-14

=== Get Anthropic Models ===
Anthropic models: claude-fable-5-2, claude-haiku-5-5, claude-sonnet-5-5, claude-opus-5-5, claude-fable-5-1, claude-opus-5, claude-sonnet-5, claude-fable-5, claude-opus-4-8, claude-opus-4-7, claude-sonnet-4-6, claude-opus-4-6, claude-opus-4-5-20251101, claude-haiku-4-5-20251001, claude-sonnet-4-5-20250929

=== Get Non-Existent Provider ===
Expected error for non-existent provider: Request failed with status 404: {"error":"Unknown provider 'nonexistent_provider_xyz'","error_kind":"unknown_provider"}

=== Chat Models Example Complete ===

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientChatSessions.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: 5Ld1NDf96gqmxHV7Wtf0Rt46VGXUqSw_re9i1d-ce7kPA7y176Wr8501uU4igHGRHC2Zt84jJ7zpa8NgteSohg

=== Sending Messages ===
✓ Message 1 sent
  Responses: ["The available product is **ekoDB**, a high-performance database with AI capabilities."]

✓ Message 2 sent
  Responses: ["ekoDB is priced at **$99**."]

=== Getting Message History ===
✓ Retrieved message history
  Total messages: [{"author":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"chat_id":{"type":"String","value":"5Ld1NDf96gqmxHV7Wtf0Rt46VGXUqSw_re9i1d-ce7kPA7y176Wr8501uU4igHGRHC2Zt84jJ7zpa8NgteSohg"},"content":{"type":"String","value":"What products are available?"},"context_snippets":{"type":"Array","value":[{"collection":"kotlin_chat_sessions_example","matched_fields":["description"],"record":{"description":"A high-performance database product with AI capabilities","id":"7ue7MOmJXTcVkOEw3831SPquuI-9EOI969s0G8-4sK_H873YywlqSflPj20eo6fPK6WeYVhOTsPZ7B6ZGG1Irw","price":99,"product":"ekoDB"},"score":0.25}]},"created_at":{"type":"DateTime","value":"2026-11-29T16:24:29.599596+00:00"},"id":"lj2djluXcHsNlY4jrr8gPyKyRl1TkNJN3Yi8F4cZ8BRjC1PutS1Bmdp6HckdVusG8DIAyVb1H5yH7xjWXr-h6Q","role":{"type":"String","value":"user"},"token_usage":{"type":"Object","value":{"completion_tokens":52,"prompt_tokens":13573,"total_tokens":13625}},"updated_at":{"type":"DateTime","value":"2026-11-29T16:24:29.599596+00:00"}},{"author":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"chat_id":{"type":"String","value":"5Ld1NDf96gqmxHV7Wtf0Rt46VGXUqSw_re9i1d-ce7kPA7y176Wr8501uU4igHGRHC2Zt84jJ7zpa8NgteSohg"},"content":{"type":"String","value":"The available product is **ekoDB**, a high-performance database with AI capabilities."},"context_snippets":{"type":"Array","value":[{"collection":"kotlin_chat_sessions_example","matched_fields":["description"],"record":{"description":"A high-performance database product with AI capabilities","id":"7ue7MOmJXTcVkOEw3831SPquuI-9EOI969s0G8-4sK_H873YywlqSflPj20eo6fPK6WeYVhOTsPZ7B6ZGG1Irw","price":99,"product":"ekoDB"},"score":0.25}]},"created_at":{"type":"DateTime","value":"2026-11-29T16:24:29.600181+00:00"},"id":"upJsNixPQjLMmRhcVSeZ-CYacGD7lKumxhCy8mKEDPWV8zsAiShdrYTsnGYlpaNjHkHsxlruhLDiTR1WomBAtQ","llm_model":{"type":"String","value":"gpt-6-luna"},"llm_provider":{"type":"String","value":"openai"},"role":{"type":"String","value":"assistant"},"token_usage":{"type":"Object","value":{"completion_tokens":52,"prompt_tokens":13573,"total_tokens":13625}},"updated_at":{"type":"DateTime","value":"2026-11-29T16:24:29.600181+00:00"}},{"author":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"chat_id":{"type":"String","value":"5Ld1NDf96gqmxHV7Wtf0Rt46VGXUqSw_re9i1d-ce7kPA7y176Wr8501uU4igHGRHC2Zt84jJ7zpa8NgteSohg"},"content":{"type":"String","value":"What is the price?"},"context_snippets":{"type":"Array","value":[{"collection":"kotlin_chat_sessions_example","matched_fields":["description","product","price"],"record":{"description":"A high-performance database product with AI capabilities","id":"7ue7MOmJXTcVkOEw3831SPquuI-9EOI969s0G8-4sK_H873YywlqSflPj20eo6fPK6WeYVhOTsPZ7B6ZGG1Irw","price":99,"product":"ekoDB"},"score":1.0210526315789474}]},"created_at":{"type":"DateTime","value":"2026-11-29T16:24:30.362375+00:00"},"id":"ajK3Q1CRkPHkrEj-d6Jv9LL3ndBSfogPNi6NdLsX0FWk8p0onSfNucRlMl-y8cNxeTjwoSOvKs7SJnWwUDbl8A","role":{"type":"String","value":"user"},"token_usage":{"type":"Object","value":{"completion_tokens":14,"prompt_tokens":13608,"total_tokens":13622}},"updated_at":{"type":"DateTime","value":"2026-11-29T16:24:30.362375+00:00"}},{"author":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"chat_id":{"type":"String","value":"5Ld1NDf96gqmxHV7Wtf0Rt46VGXUqSw_re9i1d-ce7kPA7y176Wr8501uU4igHGRHC2Zt84jJ7zpa8NgteSohg"},"content":{"type":"String","value":"ekoDB is priced at **$99**."},"context_snippets":{"type":"Array","value":[{"collection":"kotlin_chat_sessions_example","matched_fields":["description","product","price"],"record":{"description":"A high-performance database product with AI capabilities","id":"7ue7MOmJXTcVkOEw3831SPquuI-9EOI969s0G8-4sK_H873YywlqSflPj20eo6fPK6WeYVhOTsPZ7B6ZGG1Irw","price":99,"product":"ekoDB"},"score":1.0210526315789474}]},"created_at":{"type":"DateTime","value":"2026-11-29T16:24:30.362672+00:00"},"id":"VC3cdQ1JMemMHibQR7thaVVvVLaeZidYAl0CWM0nVN06b402e9gx7d0oeUBqsXsHskoVbB5N5zUakvBLC0xEXA","llm_model":{"type":"String","value":"gpt-6-luna"},"llm_provider":{"type":"String","value":"openai"},"role":{"type":"String","value":"assistant"},"token_usage":{"type":"Object","value":{"completion_tokens":14,"prompt_tokens":13608,"total_tokens":13622}},"updated_at":{"type":"DateTime","value":"2026-11-29T16:24:30.362672+00:00"}}]

=== Updating Session ===
✓ Updated session system prompt

=== Listing Sessions ===
✓ Total sessions: 1

=== Branching Session ===
✓ Created branched session: 1ceYFYUnfdF0gZnm-CfojmWaMaOFiSfagrkELm1J3U4hQOtdKgWzhLEmX2-iQaJ5Ifu3OJU2Z-dnCoZx_kL4zw

=== Cleanup ===
✓ Deleted chat sessions
✓ Deleted collection: kotlin_chat_sessions_example

✓ Chat session management example completed successfully

BUILD SUCCESSFUL in 10s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientCollectionManagement.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Collection Management Example ===

=== List Collections ===
✓ Found 26 collections
  - chat_turns__ek0_testing
  - chat_tasks__ek0_testing
  - schema_products_client_js
  - schema_employees_client_go
  - schedules__ek0_testing

=== Check Collection Existence ===
Collection 'kotlin_collection_example' exists: false

=== Create Collection with Schema ===
✓ Created collection with schema: kotlin_collection_example

=== Get Collection Schema ===
✓ Schema: {"fields":{"age":{"field_type":"Integer","default":null,"unique":false,"required":false,"enums":[],"max":null,"min":null,"regex":null},"name":{"field_type":"String","default":null,"unique":false,"required":true,"enums":[],"max":null,"min":null,"regex":null}},"version":1,"created_at":"2026-11-29T16:24:39.389114Z","last_modified":"2026-11-29T16:24:39.389115Z","bypass_ripple":false,"primary_key_alias":"id"}

=== Cleanup ===
✓ Deleted collection: kotlin_collection_example

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientCollectionUtils.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Collection Utilities Example ===

=== Check Collection Exists (Before Creation) ===
Collection 'collection_utils_test_kt' exists: false

=== Creating Test Documents ===
Created 5 test documents

=== Check Collection Exists (After Creation) ===
Collection 'collection_utils_test_kt' exists: true

=== Count Documents ===
Document count in 'collection_utils_test_kt': 5

=== Get Collection Metadata ===
Collection metadata: {"analytics":["collection_utils_test_kt",{"manifest_backed":false,"record_count":5,"resident_record_ids":5,"total_size":675}],"collection":{"bypass_ripple":false,"created_at":"2026-11-29T16:24:48.553019Z","fields":{"index":{"default":null,"enums":[],"field_type":"Integer","max":null,"min":null,"regex":null,"required":false,"unique":false},"name":{"default":null,"enums":[],"field_type":"String","max":null,"min":null,"regex":null,"required":false,"unique":false}},"last_modified":"2026-11-29T16:24:48.553298Z","primary_key_alias":"id","version":1}}

=== List Collections ===
All collections (27):
  - chat_turns__ek0_testing
  - chat_tasks__ek0_testing
  - schema_products_client_js
  - schema_employees_client_go
  - schedules__ek0_testing
  - schema_users_client_js
  - chat_agent_configs__ek0_testing
  - schema_products_client_ts
  - agent_function_versions__ek0_testing
  - test_accounts
  - schema_documents_client_js
  - schema_documents_client_go
  - schema_employees_client_ts
  - collection_utils_test_kt
  - schema_users_client_go
  - schema_employees_client_js
  - chat_goals__ek0_testing
  - functions__ek0_testing
  - schema_products_client_go
  - chat_configurations__ek0_testing
  - schema_users_client_ts
  - test_collection
  - chat_messages__ek0_testing
  - audit__ek0_testing
  - chat_goal_templates__ek0_testing
  - schema_documents_client_ts
  - chat_raw_completions__ek0_testing

=== Check Non-Existent Collection ===
Collection 'nonexistent_collection_xyz_516766471101375' exists: false

=== Cleanup ===
Deleted collection 'collection_utils_test_kt'

=== Collection Utilities Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientConcurrencyStages.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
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

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientConvenienceMethods.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
=== ekoDB Convenience Methods Example ===

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== Native Object Creation ===
✓ Created record: EkoRecord(fields={id=StringValue(value=GMSBg6-3J5GKrcugYdWOW__9TAQg73uJffwspO5olae_r2083vAWQOn1dk4COrIhwsnrbVVuA4tvsiFb5xuqTQ)})

=== Upsert Operation ===
✓ First upsert (update): EkoRecord(fields={active=ObjectValue(value={type=StringValue(value=Boolean), value=BooleanValue(value=true)}), email=ObjectValue(value={value=StringValue(value=alice.j@newdomain.com), type=StringValue(value=String)}), age=ObjectValue(value={type=StringValue(value=Integer), value=IntegerValue(value=29)}), id=StringValue(value=GMSBg6-3J5GKrcugYdWOW__9TAQg73uJffwspO5olae_r2083vAWQOn1dk4COrIhwsnrbVVuA4tvsiFb5xuqTQ), name=ObjectValue(value={value=StringValue(value=Alice Johnson), type=StringValue(value=String)})})
✓ Second upsert (insert): EkoRecord(fields={id=StringValue(value=new-user-id)})

=== Find One Operation ===
✓ Found user by email: EkoRecord(fields={id=StringValue(value=GMSBg6-3J5GKrcugYdWOW__9TAQg73uJffwspO5olae_r2083vAWQOn1dk4COrIhwsnrbVVuA4tvsiFb5xuqTQ), active=ObjectValue(value={type=StringValue(value=Boolean), value=BooleanValue(value=true)}), age=ObjectValue(value={value=IntegerValue(value=29), type=StringValue(value=Integer)}), name=ObjectValue(value={value=StringValue(value=Alice Johnson), type=StringValue(value=String)}), email=ObjectValue(value={value=StringValue(value=alice.j@newdomain.com), type=StringValue(value=String)})})
✓ User not found (as expected)

=== Exists Check ===
✓ Record exists: true
✓ Fake record exists: false (should be false)

=== Pagination ===
✓ Inserted 25 records for pagination
✓ Page 1: 10 records (expected 10)
✓ Page 2: 10 records (expected 10)
✓ Page 3: 7 records (expected ~7)

=== Cleanup ===
✓ Deleted collection

✅ All convenience methods demonstrated successfully!

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientCryptoStages.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
✓ Client created
✓ crypto_demo_hmac_kt saved
✓ crypto_demo_aes_kt saved
✓ crypto_demo_uuid_kt saved
✓ crypto_demo_totp_kt saved
✓ crypto_demo_encoding_kt saved

Invoke them with:
  POST /api/functions/crypto_demo_hmac_kt { "payload": "hi" }
  POST /api/functions/crypto_demo_aes_kt { "plaintext": "secret" }
  POST /api/functions/crypto_demo_uuid_kt
  POST /api/functions/crypto_demo_totp_kt
  POST /api/functions/crypto_demo_encoding_kt { "title": "Héllo World" }

✓ Cleaned up demo functions

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientDistinctValues.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
Kotlin distinct-values example passed

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientDocumentTtl.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Document TTL Example ===

=== Insert with TTL ===
✓ Inserted document with 10s TTL
  Document ID: JjD5pHt02bZWnBiNgf8sCpIW1ElZVLZhKy7gnP2hYrQ5lEUbWmM-h3BHYp-I7uAbIC1wtEujl8T5yUl799eboA

=== Verify Document Exists ===
✓ Document found: session_id, user_id, created_at, id, ttl

=== Insert with Longer TTL ===
✓ Inserted document with 1h TTL
  Document ID: zg0tPvvDknKl4RawDnUKYAGItxgJewMF4g9LOm7P9lRSjgUQZqqsXqH_fctkLKiSEKGwHJ58XKlyC1kzkvT8iA

=== TTL Expiration ===
✓ Document will automatically expire after 10 seconds

=== Verify Long TTL Document ===
✓ Long TTL document still exists: id, cache_key, value, ttl

=== Delete Document ===
✓ Deleted document

=== Cleanup ===
✓ Deleted collection: kotlin_ttl_example

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientEdgeCache.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB as Edge Cache - Simple Example ===

Setting up edge cache collection...
✓ Cache entry created

Creating edge cache lookup function...
✓ Edge cache function created: dnpyBs9Ds2gO9PfX6WRlojKespH0SVxMPivzWRQqp-Dxeiv1ows5_L23nfhUe4sdN6c1iXSdTP8VDp1d7foNTw

Call 1: Cache lookup
Found 1 cached entries
Response time: 18ms

Call 2: Cache lookup (connection warm)
Found 1 cached entries
Response time: 3ms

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

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientFunctionComposition.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user
✅ Saved composed function: get_user_wrapper (calls fetch_user + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"value":"User 1","type":"String"}
   Department: {"type":"String","value":"engineering"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user (uses KV)
✅ Saved SWR function using composition: swr_user

First call (cache miss - will fetch from API):
   ⏱️  Duration: 116ms
   📊 Records: 1

Second call (cache hit - from cache):
   ⏱️  Duration: 3ms
   📊 Records: 1
   🚀 Cache speedup: 38.7x faster!

📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user
✅ Level 2 function: fetch_slim_user (calls validate_user)
✅ Level 3 function: get_verified_user (calls fetch_slim_user)

📊 Result from 3-level nested composition:
   Records: 1
   Name: {"value":"User 1","type":"String"}
   Department: {"type":"String","value":"engineering"}

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow

🧹 Cleaning up...
✅ Cleanup complete

✅ All composition examples completed!

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientFunctionContract.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
client_function_contract: ok

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientFunctions.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
🚀 ekoDB Functions Example (Kotlin Client)

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
✅ Client initialized

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

✅ Function saved: QZnqfnB2M7t3e8FL7Gc--Iob9rm3xhxp54889tvtlC2jvjyPb2pZUOOQyEXYFT7q0EVoHSflDV684uHwMQPcpA
📊 Found 5 records
⏱️  Execution time: 0ms

📝 Example 2: Parameterized Function

✅ Function saved
📊 Found 3 users (limited)
⏱️  Execution time: 0ms

📝 Example 3: Aggregation Function

✅ Function saved
📊 Statistics: 2 groups
   {"count":{"type":"Integer","value":5},"avg_score":{"type":"Float","value":50.0},"status":{"value":"inactive","type":"String"}}
   {"avg_score":{"type":"Float","value":60.0},"count":{"value":5,"type":"Integer"},"status":{"type":"String","value":"active"}}
⏱️  Execution time: 0ms

📝 Example 4: function Management

📋 Total functions: 11
🔍 Retrieved function: Get Active Users
✏️  function updated
🗑️  function deleted

ℹ️  Note: GET/UPDATE/DELETE operations require the encrypted ID
ℹ️  Only CALL can use either ID or label

📝 Example 5: Multi-Stage Pipeline

✅ Multi-stage function saved
📊 Pipeline executed 2 stages
⏱️  Total execution time: 0ms
📈 Stage breakdown:

📝 Example 6: Count Users

✅ Count function saved
📊 Total user count: {"type":"Integer","value":10}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Deleted test functions
✅ Deleted collection

✅ All examples completed successfully!

💡 Key Advantages of Using the Client:
   • Automatic token management
   • Type-safe Stage builders
   • Built-in error handling

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientFunctionsAdvanced.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
🚀 ekoDB Kotlin Advanced Functions Example

📋 Setting up test data...
✅ Created 8 products

📝 Example 1: List All Products

✅ Function saved
📊 Found 8 products
⏱️  Execution time: 0ms

📝 Example 2: Group Products by Category

✅ Function saved
📊 Category breakdown:
   {"count":{"type":"Integer","value":3},"category":{"type":"String","value":"Furniture"},"avg_price":{"value":365.6666666666667,"type":"Float"}}
   {"count":{"type":"Integer","value":5},"category":{"value":"Electronics","type":"String"},"avg_price":{"type":"Float","value":367.0}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All advanced function examples finished!

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientFunctionsAi.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
🚀 ekoDB Kotlin AI Functions Example

📋 Setting up test data...
✅ Created 2 articles

📝 Example 1: Simple Chat Completion

✅ Chat function saved
🤖 AI Response:
   Vector databases store and search **embeddings**—numeric representations of text, images, audio, or other data. Their main benefits include:

- **Semantic search:** Find items with similar meaning, even when they don’t share the same keywords.
- **Fast similarity matching:** Search large collections for the nearest vectors efficiently.
- **Better handling of unstructured data:** Support use cases involving documents, images, audio, and more.
- **Personalization and recommendations:** Match users or items based on similarity.
- **Support for AI applications:** Retrieve relevant information for retrieval-augmented generation (RAG) and other AI workflows.
- **Metadata filtering:** Combine similarity search with filters such as date, category, or access permissions.

They’re most useful when similarity matters more than exact matching; traditional databases are often better for structured queries and transactions.
⏱️  Execution time: 0ms

📝 Example 2: Generate Embeddings

✅ Embed function saved
📊 Generated 2 embeddings
   Dimensions: 1536
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All AI function examples finished!

💡 This example demonstrates:
   ✅ Chat completions with system/user messages
   ✅ Embedding generation for text

BUILD SUCCESSFUL in 11s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientFunctionsComplete.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
🚀 ekoDB Kotlin Complete Functions Example

📋 Demonstrates: FindAll, Group, Count, Multi-stage Pipelines

📋 Setting up complete test data...
✅ Created 5 products

📝 Example 1: FindAll + Group (Simple Aggregation)

✅ Function saved: lsnWdlLRMGPgKrG8y_WHkDf18RrSy90pkYDVSivGsFx_wyUdcbijKGK6yAHCxoqLkw3RE-nxLIGfEZkAZOvRgg
📊 Found 2 category groups

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories

📝 Example 4: Multi-Stage Pipeline (FindAll → Group → Count)

✅ Function saved
📊 Pipeline executed with 1 results

🧹 Cleaning up...
✅ Cleanup complete

✅ All complete function examples finished!

💡 This example demonstrates ekoDB's function system:
   ✅ FindAll operations
   ✅ Group aggregations (Count, Average)
   ✅ Multi-stage pipelines (FindAll → Group → Count)
   ✅ Function management (save, call, delete)

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientFunctionsCrud.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
🚀 ekoDB Kotlin CRUD Functions Example

📋 Setting up test data...
✅ Created 10 test users

📝 Example 1: List All Users

✅ Function saved
📊 Found 10 users
⏱️  Execution time: 0ms

📝 Example 2: Count Users by Status

✅ Function saved
📊 User counts by status:
   {"status":{"type":"String","value":"active"},"count":{"type":"Integer","value":7}}
   {"status":{"value":"inactive","type":"String"},"count":{"type":"Integer","value":3}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All CRUD function examples finished!

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientFunctionsKvWrapped.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
🚀 ekoDB Kotlin KV Store & Wrapped Types Example

📋 Demonstrates:
   • Wrapped type field builders (UUID, Decimal, DateTime, etc.)
   • KV store operations (get, set, delete, exists, query)
   • KV operations within functions
   • Combined wrapped types + KV workflows

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
✅ Client initialized

📝 Example 1: Inserting Records with Wrapped Types

✅ Inserted order: StringValue(value=mMbS9s4SeqL5EFjZqYTKBR4UVb9J61CQ_e9CWItmj4H7uVOc_ok4V-lB6V5y0Eg4Z_ZnHcHQDKxn47Zvs3P9Qg)
✅ Inserted 2 products

📝 Example 2: function with Wrapped Type Parameters

✅ Function saved: j9-UuUo6FU0wB8CQnNoZ2dG6bpcEpwcvcTTy-2eotzFKO3Q5e0_WgxEMl842jBPelrpiaCBnkYJpMQvlatrh5A
📊 Created order via function
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"type":"Object","value":{"role":"admin","userId":"user_abc"}}
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: bti7Z6SJancwTb87PJoJTQcKAAyGaZ7NlrMpUH7tBh69i-OHbcasha21u4PF9JgXAvKNZHgCQjHBCgVmxzbnGg
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: Combined Wrapped Types + KV Function

✅ Function saved: AS8xO-bI4XbL8cwMkr1JA7K-jS7g3xHkTDCscH3Cj1iakDb7PrSzIdWTXegNshPGUapy7q9XkfXFYCbZt0R-vA
📊 Processed order with caching
⏱️  Stages executed: 3
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All KV & Wrapped Types examples completed!

💡 Key takeaways:
   ✅ Use field* helpers for type-safe wrapped values
   ✅ fieldDecimal() preserves precision (no floating point errors)
   ✅ KV store is great for caching and quick lookups
   ✅ FunctionStageConfig.Kv* classes work within functions

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientFunctionsSearch.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
🚀 ekoDB Kotlin Search Functions Example

📋 Setting up test data...
✅ Inserted 5 documents

📝 Example 1: List All Documents

✅ Function saved
📊 Found 5 documents
   1. {"type":"String","value":"Natural Language Processing"} ({"value":"AI","type":"String"})
   2. {"type":"String","value":"Vector Databases Explained"} ({"type":"String","value":"Database"})
   3. {"value":"Database Design Principles","type":"String"} ({"value":"Database","type":"String"})
   4. {"type":"String","value":"Introduction to Machine Learning"} ({"value":"AI","type":"String"})
   5. {"value":"Getting Started with ekoDB","type":"String"} ({"value":"Database","type":"String"})
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   {"category":{"type":"String","value":"AI"},"count":{"type":"Integer","value":2}}
   {"category":{"value":"Database","type":"String"},"count":{"value":3,"type":"Integer"}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search function examples finished!

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientGoalsTasksAgents.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Goals, Tasks & Agents Example ===

--- Creating goal ---
Created goal: OpAsxSvX3x4SDqyMBXaRUdwIK7YtoZdgw9-HJNmfpkW1MfmZGR7YTi1nmTrVIs2lqnV1z5rWIOnQ9TEi9BNpBg

--- Listing goals ---
Goals: {"count":1,"goals":[{"created_at":{"type":"DateTime","value":"2026-11-29T16:27:24.662604+00:00"},"description":{"type":"String","value":"Ship the next major release"},"id":"OpAsxSvX3x4SDqyMBXaRUdwIK7YtoZdgw9-HJNmfpkW1MfmZGR7YTi1nmTrVIs2lqnV1z5rWIOnQ9TEi9BNpBg","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"pending"},"steps":{"type":"String","value":"[{\"description\":\"Run test suite\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:27:24.662604+00:00"}}],"total":1}

--- Getting goal ---
Fetched: {"type":"String","value":"Deploy v2.0"}

--- Updating goal ---
Updated description: {"type":"String","value":"Ship v2.0 with full test coverage"}

--- Searching goals ---
Search results: {"count":1,"items":[{"_score":12.870000000000001,"created_at":{"type":"DateTime","value":"2026-11-29T16:27:24.662604+00:00"},"description":{"type":"String","value":"Ship v2.0 with full test coverage"},"id":"OpAsxSvX3x4SDqyMBXaRUdwIK7YtoZdgw9-HJNmfpkW1MfmZGR7YTi1nmTrVIs2lqnV1z5rWIOnQ9TEi9BNpBg","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"status":{"type":"String","value":"pending"},"steps":{"type":"String","value":"[{\"description\":\"Run test suite\"},{\"description\":\"Build release artifacts\"},{\"description\":\"Deploy to production\"}]"},"title":{"type":"String","value":"Deploy v2.0"},"updated_at":{"type":"DateTime","value":"2026-11-29T16:27:24.682113+00:00"}}]}

--- Goal step lifecycle ---
Step 0 started: "OpAsxSvX3x4SDqyMBXaRUdwIK7YtoZdgw9-HJNmfpkW1MfmZGR7YTi1nmTrVIs2lqnV1z5rWIOnQ9TEi9BNpBg"
Step 0 completed: "OpAsxSvX3x4SDqyMBXaRUdwIK7YtoZdgw9-HJNmfpkW1MfmZGR7YTi1nmTrVIs2lqnV1z5rWIOnQ9TEi9BNpBg"
Step 1 started: "OpAsxSvX3x4SDqyMBXaRUdwIK7YtoZdgw9-HJNmfpkW1MfmZGR7YTi1nmTrVIs2lqnV1z5rWIOnQ9TEi9BNpBg"
Step 1 failed: "OpAsxSvX3x4SDqyMBXaRUdwIK7YtoZdgw9-HJNmfpkW1MfmZGR7YTi1nmTrVIs2lqnV1z5rWIOnQ9TEi9BNpBg"

--- Completing goal ---
Goal status after complete: {"type":"String","value":"pending_review"}

--- Approving goal ---
Goal status after approve: {"type":"String","value":"in_progress"}

--- Creating goal for rejection ---
Goal status after reject: {"type":"String","value":"failed"}

--- Creating task ---
Created task: -hdOSI5c_bRV_TB-1AbiBxlfbjnUF1da_qqAIorinIX-ou6Sr4kfb4Rc4xQ6rW5OGIC-K5dQjX7Wzxwb3Tux8A

--- Listing tasks ---
Tasks: {"count":1,"items":[{"cron":{"type":"String","value":"0 2 * * *"},"description":{"type":"String","value":"Full database backup every night at 2 AM"},"id":"-hdOSI5c_bRV_TB-1AbiBxlfbjnUF1da_qqAIorinIX-ou6Sr4kfb4Rc4xQ6rW5OGIC-K5dQjX7Wzxwb3Tux8A","name":{"type":"String","value":"Nightly Backup"},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}}}],"total":1}

--- Getting task ---
Task name: {"type":"String","value":"Nightly Backup"}

--- Starting task ---
Task status: {"type":"String","value":"running"}

--- Succeeding task ---
Task status after succeed: {"type":"String","value":"active"}

--- Pausing task ---
Task status: {"type":"String","value":"paused"}

--- Resuming task ---
Task status: {"type":"String","value":"active"}

--- Failing task ---
Task marked as failed

--- Checking due tasks ---
Due tasks: {"count":0,"items":[]}

--- Deleting tasks ---
Tasks deleted

--- Creating agent ---
Created agent: gaXtqRsiio8m9Pw87Z65XReHAIdlAIROc3PcQRhpO0eQV95LCLu2EGmXK2-jCVHT_v3DEkGCEtQD_osNfOIUVA — null

--- Listing agents ---
Agents: {"count":1,"items":[{"deployment_id":{"type":"String","value":"deploy_kt_example"},"id":"gaXtqRsiio8m9Pw87Z65XReHAIdlAIROc3PcQRhpO0eQV95LCLu2EGmXK2-jCVHT_v3DEkGCEtQD_osNfOIUVA","llm_model":{"type":"String","value":"gpt-6-luna"},"name":{"type":"String","value":"DataBot"},"owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"run_policy":{"type":"String","value":"{\"trigger\":{\"allow_write_operations\":false,\"write_tools\":[]},\"eval\":{\"allow_write_operations\":false,\"write_tools\":[]},\"customer\":{\"allow_write_operations\":false,\"write_tools\":[]}}"},"system_prompt":{"type":"String","value":"You are a data analysis assistant."}}],"total":1}

--- Getting agent by ID ---
Agent: {"type":"String","value":"DataBot"}

--- Getting agent by name ---
By name: {"type":"String","value":"DataBot"}

--- Updating agent ---
Updated agent system_prompt

--- Agents by deployment ---
Agents for deployment: {"count":0,"items":[]}
WARNING: agents-by-deployment omitted created agent gaXtqRsiio8m9Pw87Z65XReHAIdlAIROc3PcQRhpO0eQV95LCLu2EGmXK2-jCVHT_v3DEkGCEtQD_osNfOIUVA; TODO: check/fix the server-side deployment lookup

--- Deleting agent ---
Agent deleted

--- Cleanup: deleting goals ---
Goals deleted

=== Example Complete ===

BUILD SUCCESSFUL in 10s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientGoalTemplates.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
=== ekoDB Goal Template CRUD Example (Kotlin) ===

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
--- Creating goal template ---
Created template: Data Migration (id: 87YSRBeC6XZ5cuSBfkXSNgBmusfu_U2-IbuKt7qJZV4pXqolGZTknLaNzJqxX2NpsYTvX3p92AEMwe8aV84GQg)

--- Listing templates ---
Templates: {"count":1,"items":[{"description":{"type":"String","value":"Template for migrating data between schemas"},"id":"87YSRBeC6XZ5cuSBfkXSNgBmusfu_U2-IbuKt7qJZV4pXqolGZTknLaNzJqxX2NpsYTvX3p92AEMwe8aV84GQg","owner":{"type":"Object","value":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"}},"steps":{"type":"Array","value":[{"description":"Analyze source schema"},{"description":"Create target schema"},{"description":"Migrate records"},{"description":"Validate results"}]},"title":{"type":"String","value":"Data Migration"}}],"total":1}

--- Getting template ---
Fetched: {"type":"String","value":"Data Migration"}

--- Updating template ---
Updated description: {"type":"String","value":"Updated: comprehensive data migration workflow"}

--- Deleting template ---
Template deleted successfully

✓ Goal template CRUD example completed

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientJoins.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Join Operations Example ===

=== Setting up sample data ===
✓ Sample data created

=== Example 1: Single collection join (users with departments) ===
✓ Found 2 users with department data
  - Alice Johnson: Engineering
  - Bob Smith: Sales

=== Example 2: Join with filtering ===
✓ Found 1 users in Engineering
  - Alice Johnson: Building A

=== Example 3: Join with user profiles ===
✓ Found 2 users with profile data
  - Alice Johnson: Senior Software Engineer
  - Bob Smith: Sales Manager

=== Example 4: Join orders with user data ===
✓ Found 2 completed orders
  - Mouse ($25) by Alice Johnson
  - Laptop ($1200) by Alice Johnson

=== Example 5: Complex join with multiple conditions ===
✓ Found 2 users with example.com emails
  - Alice Johnson (alice@example.com): Building A
  - Bob Smith (bob@example.com): Building B

=== Cleanup ===
✓ Deleted test collections

✓ Join operations example completed successfully

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientJwtAuthFlow.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
✓ Client created
✓ kt_users_register saved
✓ kt_users_login saved
✓ kt_users_verify_token saved

=== Auth flow defined as pure stored functions ===
Call them like:
  POST /api/functions/kt_users_register { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/kt_users_login    { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/kt_users_verify_token { "token": "<jwt>" }

✓ Cleaned up demo functions

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientKvLinks.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - KV Links Example ===

--- Setting KV entry ---
Set key: user:alice

--- Linking documents ---
Linked order_001: null
Linked order_002: null
Linked inv_100: null

--- Getting links ---
Links for user:alice: [{"collection":"orders","document_id":"order_002","field_path":null,"created_at":"2026-11-29T16:28:01.658258Z","last_accessed":"2026-11-29T16:28:01.667520Z","metadata":{}},{"collection":"orders","document_id":"order_001","field_path":null,"created_at":"2026-11-29T16:28:01.655271Z","last_accessed":"2026-11-29T16:28:01.667520Z","metadata":{}},{"collection":"invoices","document_id":"inv_100","field_path":null,"created_at":"2026-11-29T16:28:01.663727Z","last_accessed":"2026-11-29T16:28:01.667520Z","metadata":{}}]

--- Unlinking document ---
Unlinked order_002: null

--- Verifying remaining links ---
Remaining links: [{"collection":"invoices","document_id":"inv_100","field_path":null,"created_at":"2026-11-29T16:28:01.663727Z","last_accessed":"2026-11-29T16:28:01.674022Z","metadata":{}},{"collection":"orders","document_id":"order_001","field_path":null,"created_at":"2026-11-29T16:28:01.655271Z","last_accessed":"2026-11-29T16:28:01.674022Z","metadata":{}}]

--- Cleanup ---
Unlinked remaining documents
Deleted key: user:alice

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientKvOperations.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - KV Operations Example ===

=== KV Set ===
✓ Set key: user:123

=== KV Get ===
✓ Retrieved value: {"value":{"name":"Alice","email":"alice@example.com","role":"admin"},"type":"Object"}

=== KV Set with TTL ===
✓ Set key with 10s TTL: session:abc123

=== Verify TTL Key ===
✓ Session value: {"value":{"created_at":1795969690800,"user_id":"123"},"type":"Object"}
  (Will expire in 10 seconds)

=== KV Batch Set ===
✓ Batch set 3 keys
  kv_ops_kt_1795969690690:config:db: success
  kv_ops_kt_1795969690690:config:cache: success
  kv_ops_kt_1795969690690:config:api: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  kv_ops_kt_1795969690690:config:db: {"host":"localhost","port":5432}
  kv_ops_kt_1795969690690:config:cache: {"enabled":true,"ttl":"2026-11-29T17:28:10.814460Z"}
  kv_ops_kt_1795969690690:config:api: {"retries":3,"timeout":30}

=== KV Exists ===
✓ Key exists: true

=== KV Find (Pattern Query) ===
✓ Found 3 keys matching 'config:.*'

=== KV Query (Alias for Find) ===
✓ Total keys in store: 5

=== KV Delete ===
✓ Deleted key: user:123

=== Verify Deletion ===
✓ Key exists after delete: false

=== KV Batch Delete ===
✓ Batch deleted 3 keys
  kv_ops_kt_1795969690690:config:db: deleted
  kv_ops_kt_1795969690690:config:cache: deleted
  kv_ops_kt_1795969690690:config:api: deleted

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientKvPrecision.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - KV Precision: Float vs Decimal ===

=== Test 1: Using Kotlin Doubles (LOSES PRECISION) ===
Stored products with float prices

Retrieved float prices:
  Widget A: $29.99 (expected $29.99) MATCH
  Widget B: $39.99 (expected $39.99) MATCH
  Widget C: $49.99 (expected $49.99) MATCH

=== Test 2: Using fieldDecimal() (PRESERVES PRECISION) ===
Stored products with decimal prices

Retrieved decimal prices:
  Widget A: $29.99 (expected $29.99)
  Widget B: $39.99 (expected $39.99)
  Widget C: $49.99 (expected $49.99)

=== Test 3: Sum Calculation Comparison ===
  Float sum: $119.97 (expected $119.97)
  Decimal sum: $119.97 (expected $119.97)

=== Test 4: Extreme Precision Example ===
  Float 0.1 + 0.2 = 0.30000000000000004 (should be 0.3)
  Decimal "0.30" = 0.30 (exact!)

=== Cleanup ===
Cleaned up 8 test keys

=== Summary ===
Use fieldDecimal() for monetary values, percentages, and
any case where floating-point errors are unacceptable.
fieldDecimal() stores values as strings internally,
preserving exact precision across all operations.

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientPathRoutedFunction.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
✓ Client created
✓ kt_route_admin saved
✓ kt_route_user_by_id saved
✓ kt_route_user_posts saved
✓ kt_route_org_create_member saved

Try them with curl:
  curl http://localhost:8080/api/route/users/admin
  curl http://localhost:8080/api/route/users/42
  curl http://localhost:8080/api/route/users/42/posts/7
  curl -X POST http://localhost:8080/api/route/orgs/acme/members \
       -H 'Content-Type: application/json' -d '{"name":"alice"}'

✓ Cleaned up demo functions

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientProjection.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
Client created

Setting up test data...
Inserted 4 test users

Example 1: Select specific fields
Fetched 3 users with only 3 fields each

Example 2: Exclude sensitive fields
Fetched 2 admins without sensitive data
  Password field excluded: true

Example 3: Complex query with projection
Fetched 3 active users with profile fields

Example 4: Find by ID with projection
Fetched user profile: Alice Johnson

Example 5: Compare full vs projected data
Full query returned 12 fields per user
Projected query returned 3 fields per user

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientQueryBuilder.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Query Builder Example ===

=== Inserting Sample Data ===
✓ Inserted 5 records

=== Query 1: Equality (city = 'NYC') ===
✓ Found 2 records in NYC

=== Query 2: Range (age >= 25 AND age < 32) ===
✓ Found 3 records with age 25-31

=== Query 3: Sort by score (descending) ===
✓ Top 3 scores:
  - Score: ObjectValue(value={type=StringValue(value=Integer), value=IntegerValue(value=95)})
  - Score: ObjectValue(value={type=StringValue(value=Integer), value=IntegerValue(value=92)})
  - Score: ObjectValue(value={value=IntegerValue(value=88), type=StringValue(value=Integer)})

=== Query 4: Complex (score > 80 AND age >= 25) ===
✓ Found 4 high-scoring adults

=== Query 5: IN (city IN ['NYC', 'LA']) ===
✓ Found 4 records in NYC or LA

=== Query 6: Pagination (skip 2, limit 2) ===
✓ Page 2 (2 records):
  - ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Charlie)})
  - ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Diana)})

=== Query 7: Contains (name contains 'a') ===
✓ Found 2 names containing 'a'

=== Cleanup ===
✓ Deleted collection: kotlin_query_example

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientRawCompletionStream.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Raw Completion Stream (SSE) Example ===

--- Basic SSE Raw Completion ---
Response: It depends on the context: **red, yellow, and blue** are the traditional paint primaries; **red, green, and blue** are the primary colors of light.

--- Structured Output via SSE ---
JSON response: [
  {"name": "Earth", "diameter_km": 12742},
  {"name": "Mars", "diameter_km": 6779},
  {"name": "Venus", "diameter_km": 12104}
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello! I hope you’re having a great day.

=== Done ===

BUILD SUCCESSFUL in 11s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientSchedules.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Schedules Example ===

--- Creating schedule ---
Created schedule: 59fac551-54ef-43c5-b056-a9a256eaabcd — "Hourly Health Check"

--- Listing schedules ---
Schedules: {"count":1,"schedules":[{"created_at":"2026-11-29T16:29:08.171972Z","created_by":{"key_id":"3a0cdba0da7c060610042783cc758f1f","key_label":"default_admin"},"cron_expression":"0 0 * * * *","description":"Ping all services every hour","enabled":true,"function_label":"schedule_noop_kotlin_31765_1795969748047","id":"59fac551-54ef-43c5-b056-a9a256eaabcd","last_execution":null,"name":"Hourly Health Check","next_execution":"2026-11-29T17:00:00Z","parameters":{},"stats":{"avg_execution_time_ms":0.0,"failed_executions":0,"last_error":null,"successful_executions":0,"total_executions":0},"timezone":"UTC","updated_at":"2026-11-29T16:29:08.171972Z"}]}

--- Schedule stats ---
Active schedules: 0

--- Getting schedule ---
Fetched: "Hourly Health Check" (cron: "0 0 * * * *")

--- Updating schedule ---
Updated cron: "0 */30 * * * *"

--- Triggering schedule ---
Trigger response: {"schedule_id":"59fac551-54ef-43c5-b056-a9a256eaabcd","status":"triggered"}

--- Pausing schedule ---
Enabled after pause: false

--- Resuming schedule ---
Enabled after resume: true

--- Deleting schedule ---
Schedule deleted successfully

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientSchemaManagement.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Schema Management Example ===

=== Creating Collection with Schema ===
✓ Created collection 'kotlin_schema_example' with schema

=== Inserting Valid Documents ===
✓ Inserted user 1: StringValue(value=hN-NosjkYyovvFR9zXPHu5d6eEDxFSY1FlWM4loFF5HPRggLZVFwDwndjxTR9ow0I53vvx24U75AUXgAAseCkw)
✓ Inserted user 2: StringValue(value=aiu3HYdSSHLh5h9-IHp9PJPXV7n9Ttbz2YcFuth08OFoKQ0eFV_GnMRdbOxVNlrgUIrxle5PZYBjLJ45rRv4Lw)

=== Getting Schema ===
✓ Schema for kotlin_schema_example:
  Fields: {"status":{"field_type":"String","default":null,"unique":false,"required":false,"enums":[],"max":null,"min":null,"regex":null},"age":{"field_type":"Integer","default":null,"unique":false,"required":false,"enums":[],"max":null,"min":null,"regex":null},"title":{"field_type":"String","default":null,"unique":false,"required":true,"enums":[],"max":null,"min":null,"regex":null},"email":{"field_type":"String","default":null,"unique":false,"required":true,"enums":[],"max":null,"min":null,"regex":null}}

=== Listing Collections ===
✓ Total collections: 27
  Sample: [chat_turns__ek0_testing, chat_tasks__ek0_testing, schema_products_client_js, schema_employees_client_go, schedules__ek0_testing]

=== Updating Constraints on an Existing Field ===
✓ status: required = true, enums = ["active","pending"]
✓ status after clearing: enums = []

=== Cleanup ===
✓ Deleted collection: kotlin_schema_example

✓ All schema management operations completed successfully

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientSearch.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
Text results: 2; execution time: 0 ms
{"value":"Rust Programming Answer","type":"String"}: score=0.9162907318741551, matched=[title]
{"value":"Rust Programming Question","type":"String"}: score=0.9162907318741551, matched=[title]
Paired vector search: document=Rust Programming Answer, query=Rust Programming Question
Filtered vector results: 2
Custom-weight hybrid results: 3
Raw search: {"results":[{"record":{"category":{"value":"programming","type":"String"},"query_embedding":{"type":"Vector","value":[0.0,1.0,0.0]},"id":"Zfq3Cqgi3ArH6b9IjBNbCvK3_Fqf7U4tyw-WcGfp2E-JldDMoCoJEo5p5tdoCr6oRE9cjXP7nzWu_gJEf6o_2A","document_embedding":{"value":[1.0,0.0,0.0],"type":"Vector"},"title":{"type":"String","value":"Rust Programming Answer"}},"score":1.0,"matched_fields":[]},{"record":{"document_embedding":{"type":"Vector","value":[0.0,1.0,0.0]},"id":"J25GkRBtP_SHz21oW5M-Fu7BzNoVHZkL0RW8vWTjZm-2M3CDXtY-_RbQf9Qvd9WuP40vujnqkd_8pI_1wL8KdQ","category":{"type":"String","value":"programming"},"title":{"value":"Rust Programming Question","type":"String"},"query_embedding":{"type":"Vector","value":[1.0,0.0,0.0]}},"score":1.0,"matched_fields":[]}],"total":2,"execution_time_ms":0}

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientSimpleCrud.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Simple CRUD Example ===

=== Create ===
✓ Inserted user: EkoRecord(fields={id=StringValue(value=OcAfdUMbe1Bpq9NJ3EDL0Qm5y9X4XYSa3OxGNcqSodiTCJyU637-F1NN8Ffu5fkxFL-2MDFoPPYmMKYnyB4Qzg)})
  User ID: OcAfdUMbe1Bpq9NJ3EDL0Qm5y9X4XYSa3OxGNcqSodiTCJyU637-F1NN8Ffu5fkxFL-2MDFoPPYmMKYnyB4Qzg

=== Read ===
✓ Found user by ID: EkoRecord(fields={name=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Alice Johnson)}), metadata=ObjectValue(value={type=StringValue(value=Object), value=ObjectValue(value={nested=ObjectValue(value={deep=BooleanValue(value=true)}), key=StringValue(value=value)})}), email=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=alice@example.com)}), embedding=VectorValue(value=[0.1, 0.2, 0.3, 0.4, 0.5]), categories=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[StringValue(value=electronics), StringValue(value=computers)])}), created_at=ObjectValue(value={value=StringValue(value=Sun Nov 29 11:29:35 EST 2026), type=StringValue(value=String)}), user_id=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=550e8400-e29b-41d4-a716-446655440000)}), data=ObjectValue(value={value=ArrayValue(value=[IntegerValue(value=104), IntegerValue(value=101), IntegerValue(value=108), IntegerValue(value=108), IntegerValue(value=111), IntegerValue(value=32), IntegerValue(value=119), IntegerValue(value=111), IntegerValue(value=114), IntegerValue(value=108), IntegerValue(value=100)]), type=StringValue(value=Array)}), id=StringValue(value=OcAfdUMbe1Bpq9NJ3EDL0Qm5y9X4XYSa3OxGNcqSodiTCJyU637-F1NN8Ffu5fkxFL-2MDFoPPYmMKYnyB4Qzg), tags=ObjectValue(value={value=ArrayValue(value=[StringValue(value=tag1), StringValue(value=tag2), StringValue(value=tag3)]), type=StringValue(value=Array)}), active=ObjectValue(value={value=BooleanValue(value=true), type=StringValue(value=Boolean)}), price=ObjectValue(value={value=FloatValue(value=99.99), type=StringValue(value=Float)}), age=ObjectValue(value={type=StringValue(value=Integer), value=IntegerValue(value=28)})})

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Alice Johnson
  email (String): alice@example.com
  age (Integer): 28
  active (Boolean): true
  price (Decimal): 99.99
  created_at (DateTime): Sun Nov 29 11:29:35 EST 2026
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): [tag1, tag2, tag3]
  metadata (Object): {nested={deep=true}, key=value}
  embedding (Vector): [0.1, 0.2, 0.3, 0.4, 0.5]
  categories (Set): [electronics, computers]
  data (Bytes): 11 bytes
Record fields: name, metadata, email, embedding, categories, created_at, user_id, data, id, tags, active, price, age

=== Update ===
✓ Updated user: EkoRecord(fields={user_id=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=550e8400-e29b-41d4-a716-446655440000)}), data=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[IntegerValue(value=104), IntegerValue(value=101), IntegerValue(value=108), IntegerValue(value=108), IntegerValue(value=111), IntegerValue(value=32), IntegerValue(value=119), IntegerValue(value=111), IntegerValue(value=114), IntegerValue(value=108), IntegerValue(value=100)])}), name=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Alice Johnson)}), active=ObjectValue(value={value=BooleanValue(value=true), type=StringValue(value=Boolean)}), metadata=ObjectValue(value={type=StringValue(value=Object), value=ObjectValue(value={nested=ObjectValue(value={deep=BooleanValue(value=true)}), key=StringValue(value=value)})}), id=StringValue(value=OcAfdUMbe1Bpq9NJ3EDL0Qm5y9X4XYSa3OxGNcqSodiTCJyU637-F1NN8Ffu5fkxFL-2MDFoPPYmMKYnyB4Qzg), city=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=San Francisco)}), embedding=VectorValue(value=[0.1, 0.2, 0.3, 0.4, 0.5]), price=ObjectValue(value={value=FloatValue(value=99.99), type=StringValue(value=Float)}), categories=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[StringValue(value=electronics), StringValue(value=computers)])}), age=ObjectValue(value={type=StringValue(value=Integer), value=IntegerValue(value=29)}), tags=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[StringValue(value=tag1), StringValue(value=tag2), StringValue(value=tag3)])}), email=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=alice@example.com)}), created_at=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Sun Nov 29 11:29:35 EST 2026)})})

=== Query ===
✓ Found 1 users matching query
  - EkoRecord(fields={user_id=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=550e8400-e29b-41d4-a716-446655440000)}), email=ObjectValue(value={value=StringValue(value=alice@example.com), type=StringValue(value=String)}), id=StringValue(value=OcAfdUMbe1Bpq9NJ3EDL0Qm5y9X4XYSa3OxGNcqSodiTCJyU637-F1NN8Ffu5fkxFL-2MDFoPPYmMKYnyB4Qzg), metadata=ObjectValue(value={value=ObjectValue(value={nested=ObjectValue(value={deep=BooleanValue(value=true)}), key=StringValue(value=value)}), type=StringValue(value=Object)}), tags=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[StringValue(value=tag1), StringValue(value=tag2), StringValue(value=tag3)])}), active=ObjectValue(value={type=StringValue(value=Boolean), value=BooleanValue(value=true)}), price=ObjectValue(value={value=FloatValue(value=99.99), type=StringValue(value=Float)}), age=ObjectValue(value={value=IntegerValue(value=29), type=StringValue(value=Integer)}), created_at=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Sun Nov 29 11:29:35 EST 2026)}), embedding=VectorValue(value=[0.1, 0.2, 0.3, 0.4, 0.5]), categories=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[StringValue(value=electronics), StringValue(value=computers)])}), name=ObjectValue(value={value=StringValue(value=Alice Johnson), type=StringValue(value=String)}), data=ObjectValue(value={type=StringValue(value=Array), value=ArrayValue(value=[IntegerValue(value=104), IntegerValue(value=101), IntegerValue(value=108), IntegerValue(value=108), IntegerValue(value=111), IntegerValue(value=32), IntegerValue(value=119), IntegerValue(value=111), IntegerValue(value=114), IntegerValue(value=108), IntegerValue(value=100)])}), city=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=San Francisco)})})

=== Delete ===
✓ Deleted user with ID: OcAfdUMbe1Bpq9NJ3EDL0Qm5y9X4XYSa3OxGNcqSodiTCJyU637-F1NN8Ffu5fkxFL-2MDFoPPYmMKYnyB4Qzg

✓ Confirmed user was deleted

=== Cleanup ===
✓ Deleted collection: kotlin_users_example

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientSimpleWebsocket.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - Simple WebSocket Example ===

=== Create WebSocket Client ===
✓ WebSocket client created

=== Connect to WebSocket ===
✓ Connected to WebSocket

=== Insert Test Record ===
✓ Inserted test record

=== Find All via WebSocket ===
✓ WebSocket findAll result:
  {"data":[{"id":"WD0XhOD8kopoNQwYs-kfcFoWFrgnADc2dbrnVqvMAQyh4-Ggfu_uJgeeQAKh61njsn_DloAXjXCElJMS5fFCrw","name":{"type":"String","value":"Test User"},"status":{"type":"String","value":"active"}}]}

=== Close WebSocket ===
✓ WebSocket closed

=== Cleanup ===
✓ Deleted collection: kotlin_websocket_example

=== Example Complete ===

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientSwrNative.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
🚀 ekoDB Kotlin Client - Native SWR Function Examples

📋 Demonstrates:
   • Single-function SWR pattern (replaces 4-step pipeline)
   • Automatic cache checking, HTTP fetching, and cache setting
   • Built-in audit trail support
   • Duration string TTLs ('15m', '1h', '30s')
   • Multi-function pipeline integration
   • Dynamic TTL configuration

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.

🧹 Cleaning up...
✓ Deleted 0 test functions and owned SWR collections

Example 1: Basic Native SWR
────────────────────────────────────────────────────────────────────────────────
Single function replaces KvGet → If → HttpRequest → KvSet pipeline
✓ Created native SWR function: github_user_native_kt (aOF5ACar0XfgH6rlPecX840_l6ie4M0AreXhvZx5SgJx2bfQfFnRAdGz__Ybe5DmSUssCLAHSgUnw-V9Ylcqcg)

First call (cache miss - will fetch from GitHub API):
  Response time: 147ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 5ms
  Speedup: 29.4x faster 🚀


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR function with audit trail: product_swr_audit_kt (FPxfLyXY1r8BBqccBTkOwRlwH-WJBwsuuOhsdwKXj-wGKHXY24VSsGo6t6JMQlf8FY_oC9sxfGyTEOnZVgjQKQ)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_kt' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_kt (LZaZRZ_xT7GB-ThULmdCBaZfXk9yOr2ZTaNMhV_p0xj8cRIXLOFIT06CuD6kjNUzqOgh2t5Hw-NE867bqhdsww)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_kt' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL function: flexible_cache_kt (-2q2YHFXh0mR_p3-vD5DRW0P_HQEgaA6pNUp3w1yCxWTf7bAY4Mq45IjiB5GVKQf_n4NOQ8RmpiYmKY-hcJQHw)
  ✓ Cached with TTL: 5m (5 minutes)
  ✓ Cached with TTL: 1h (1 hour)
  ✓ Cached with TTL: 30s (30 seconds)

================================================================================
✅ Key Benefits of Native SWR:
✅ Single function: Replaces 4-function cache-aside pattern
✅ Duration strings: Use '15m', '1h', '2h' instead of calculating seconds
✅ Built-in audit: Optional collection parameter for automatic logging
✅ Auto-enrichment: output_field populates params for downstream functions
✅ Transactional: Works correctly in both transactional and non-transactional contexts
✅ KV-optimized: Uses native KV store with proper TTL handling

=== Performance Comparison ===
Legacy Pattern: KvGet → If → HttpRequest → KvSet → Insert (5 functions)
Native SWR:     SWR → Insert (2 functions)
Result:         60% fewer functions, cleaner code, same behavior 🎯

🧹 Cleaning up...
✓ Deleted 4 test functions and owned SWR collections

✅ All examples completed!

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientSwrPattern.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Setting up cache collection...
✓ Cache entry created

Step 2: Create SWR cache lookup function
✓ Created SWR function: swr_cache_lookup_kt_1795969803688 (QqtxuToSRn4kDG4iFrStdLuyc44ThR-2YgSQjlNbnxLhtC6nwWGSRDhT_XFx4Td_Llwb1_Rrzw-NuS_QdJA8hw)

Step 3: First call - Cache lookup
Found 1 cached entries
✓ Cache lookup complete

Step 4: Second call - Fast cache hit
Response time: 3ms (served from cache)
✓ Lightning fast cache hit

=== SWR Pattern Summary ===
✅ Cache miss → Fetch from API → Store in ekoDB
✅ Cache hit → Instant response from ekoDB
✅ TTL handles automatic cache invalidation
🧹 Cleaning up...
✓ Cleanup complete


BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientTransactions.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: 1wE0p2Ht5IWr73bBxWmeLite9IjTI9PWNVDqVsF77GlHnPCKSIVk7T64FlseocfRgYpifgHhOopTje0PVOPKnw
Created Bob: $500 - ID: _rds9lfua_ZVyFKAOYJzvKeqG-eRNJVGVNY5p5ey0NkZt9Ml2t3atopiyb_6IJUG2Jf3lLkvGdENe73fObU_sA

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): 060efb59-0a84-4b43-9cb7-148b64a0d541

=== Example 2: Operations within Transaction ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

✓ Verified committed balances: Alice=$800, Bob=$700

=== Example 5: Rollback Demo ===
New transaction: 9bc8024e-0c07-4b2c-871a-37ceeab64f18
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientUserFunctions.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - User Functions Example ===

=== Create User Function ===
Created user function with ID: vjkIl0yUmvIoE-ZKt1Ob6LEOWZ-2YFofTSdbmxX8lL-LyMtUCHYrW8G33dR6VOlbhhaWLzYQakd_jT40Pr5Huw

=== Get User Function ===
Retrieved: "get_active_users_kt" - "Get Active Users (Kotlin)"
Description: "Fetches all users and filters by active status"

=== List All User Functions ===
Found 10 user functions:
  - "conc_demo_rl_fail_ts_86599_1795969362882": "Rate-limit (fail mode)"
  - "fetch_product_reviews_ts_89580_1795969374673": "Fetch Product with Reviews (Multi-API)"
  - "fetch_product_reviews_ts_62433_1795969270788": "Fetch Product with Reviews (Multi-API)"
  - "conc_demo_rl_skip_ts_86599_1795969362882": "Rate-limit (skip mode)"
  - "conc_demo_rl_skip_ts_56246_1795969248887": "Rate-limit (skip mode)"

=== List User Functions by Tag ===
Found 1 user functions with 'kotlin' tag:
  - "get_active_users_kt"

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

=== User Functions Example Complete ===

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientWebsocketChatStream.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== WebSocket Chat Streaming Example (Kotlin) ===

Created chat session: s6JRGM505N7Ad5DFd2gxYTCYIXorHb3hF0YvAoK7gg-KEwmH8qvA-f26RquW9D3ZznRdgIG7YWKSKFBbLnhy6Q

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: elFSPSBWVRAsGkDp6uaLOs7fi-jqVhVzEtxBxlh0MOOKdI9bDKzA6IsHTgqkEemn_CgzS6ermEXvIVFodEei2w
Execution time: 840ms
Token usage: {"cached_input_tokens":0,"completion_tokens":13,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":36}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....

BUILD SUCCESSFUL in 9s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientWebsocketSubscribe.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
=== WebSocket Subscription Example (Kotlin) ===

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
✓ Authentication successful

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_kt' ===
✓ Subscribed (subscription_id: sub_1314c85fd88c4df39090a96c8c57d096)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: "xL0MLPkx6BAVYQgU3P19xNEQh-ugQIS0JCNE-qA48N1piymDJ2jDQZcMf1Ati_tZLRL8MIrd9MZdlvqU_Eg0oQ"

  📡 Notification received:
     Event:      "insert"
     Collection: "ws_subscribe_example_kt"
     Record IDs: ["xL0MLPkx6BAVYQgU3P19xNEQh-ugQIS0JCNE-qA48N1piymDJ2jDQZcMf1Ati_tZLRL8MIrd9MZdlvqU_Eg0oQ"]
     Timestamp:  "2026-11-29T16:30:41.644512+00:00"

Inserting record 2...
✓ Inserted: "FWWttgKXOydcvLVE3-AzJe4Adv3xFRilktfDfYQBE56fD348Jc53R4N-H7GBLA8Kv1DwlbYxmb2jMtUy0v70jg"

  📡 Notification received:
     Event:      "insert"
     Record IDs: ["FWWttgKXOydcvLVE3-AzJe4Adv3xFRilktfDfYQBE56fD348Jc53R4N-H7GBLA8Kv1DwlbYxmb2jMtUy0v70jg"]

=== Unsubscribing ===
✓ Unsubscribed: {"payload":{"data":{"collection":"ws_subscribe_example_kt","found":true,"unsubscribed":true}},"type":"Success"}

✓ WebSocket subscription example completed successfully
✓ Deleted collection 'ws_subscribe_example_kt'

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: ClientWebsocketTtl.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB Kotlin Client - WebSocket TTL Example ===

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: StringValue(value=2d0v9EJX5Pb7Nfb1Wt93K-Y5h8Gwz-bfoumC5tCfKNefWfK53e5gSSlf1ZtQuwKghGz_p9D0Q3-6n42kVvpYIw)

=== Query via WebSocket ===
✓ WebSocket connected
✓ Retrieved data via WebSocket:
  {"data":[{"id":"2d0v9EJX5Pb7Nfb1Wt93K-Y5h8Gwz-bfoumC5tCfKNefWfK53e5gSSlf1ZtQuwKghGz_p9D0Q3-6n42kVvpYIw","value":{"value":42,"type":"Integer"},"name":{"type":"String","value":"WebSocket TTL Test"},"created_at":{"type":"Integer","value":1795969850222},"ttl":"2026-11-29T17:30:50.325155Z"}]}

✓ WebSocket closed

=== Cleanup ===
✓ Deleted collection: kotlin_websocket_ttl_example

✓ WebSocket TTL example completed successfully

💡 Note: Documents with TTL will automatically expire after the specified duration

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
=== Running Kotlin example: BypassRippleExample.kt ===
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
=== Bypass Ripple Example ===

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
1. Basic insert (ripple enabled):
   Inserted with ripple: EkoRecord(fields={id=StringValue(value=vaBAqPGqZTk5n8k-_ahDLAG3-ECc5Fvfdj9iNeQCb4OfgxD2Veqr69xXsngpv8jE2P3Y-UIbSrrdR596bx9dDw)})

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: EkoRecord(fields={id=StringValue(value=scBLDUIe3ZvCSna9TmNkCQopdBZtzlvwVmIkRAOqBY0mp9RIos1qyOlDi9MGlKXapc3LwZac_t7ou5DTSizz1w)})

3. Update with bypass_ripple:
   Updated with bypass_ripple: EkoRecord(fields={id=StringValue(value=vaBAqPGqZTk5n8k-_ahDLAG3-ECc5Fvfdj9iNeQCb4OfgxD2Veqr69xXsngpv8jE2P3Y-UIbSrrdR596bx9dDw), price=ObjectValue(value={type=StringValue(value=Integer), value=IntegerValue(value=150)}), name=ObjectValue(value={type=StringValue(value=String), value=StringValue(value=Product 1)})})

4. Delete with bypass_ripple:
   Deleted with bypass_ripple

5. Batch insert with bypass_ripple:
   Batch inserted with bypass_ripple: 2 records

6. Upsert with bypass_ripple:
   Upserted with bypass_ripple: EkoRecord(fields={id=StringValue(value=vaBAqPGqZTk5n8k-_ahDLAG3-ECc5Fvfdj9iNeQCb4OfgxD2Veqr69xXsngpv8jE2P3Y-UIbSrrdR596bx9dDw), price=ObjectValue(value={type=StringValue(value=Integer), value=IntegerValue(value=500)}), name=ObjectValue(value={value=StringValue(value=Upsert Product), type=StringValue(value=String)})})

✅ All bypass_ripple operations completed successfully!

BUILD SUCCESSFUL in 8s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
✅ All Kotlin integration tests complete!
🐍 Building Python client package...
🔧 Ensuring maturin is available in .venv...
🔨 Building wheel...
🍹 Building a mixed python/rust project
🐍 Found CPython 3.15 at /Users/tek/.local/bin/python3
🔗 Found pyo3 bindings with abi3-py3.8 support
💻 Using `MACOSX_DEPLOYMENT_TARGET=11.0` for aarch64-apple-darwin by default
    Finished `release` profile [optimized] target(s) in 0.17s
📦 Built wheel for abi3 Python ≥ 3.8 to ekoDB/ekodb-client/ekodb-client-py/target/wheels/ekodb_client-0.35.0-cp38-abi3-macosx_11_0_arm64.whl
📦 Installing Python wheel into .venv...
Processing ./ekodb-client-py/target/wheels/ekodb_client-0.35.0-cp38-abi3-macosx_11_0_arm64.whl
Installing collected packages: ekodb-client
  Attempting uninstall: ekodb-client
    Found existing installation: ekodb_client 0.35.0
    Uninstalling ekodb_client-0.35.0:
      Successfully uninstalled ekodb_client-0.35.0
Successfully installed ekodb-client-0.35.0
🧪 Ensuring test dependencies (pytest) in .venv...
✅ Python client package built and installed!
📦 Ensuring Python example dependencies in .venv...

🤖 RAG Conversation System Examples
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Prerequisites:
  1. ekoDB server running (make run in ekodb/)
  2. OPENAI_API_KEY set in server environment
  3. API_BASE_URL and API_BASE_KEY exported in your shell

Building Rust client library...
✓ Rust client built

✓ Python client built and installed into .venv (via build-python-client prerequisite)

Building TypeScript client library...
✓ TypeScript client built

Installing TypeScript client in examples...
✓ TypeScript client installed

Building TypeScript example...
✓ TypeScript example built

Building Go client library...
✓ Go client built

Building Go RAG example...
✓ Go example built

Building Kotlin client library...
✓ Kotlin client built

Building Kotlin RAG example...
✓ Kotlin example built

Running Rust RAG Example...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB RAG Conversation System ===

This example shows how ekoDB can power a self-improving AI system
that learns from its own conversation history.

=== Step 1: Building Conversation History ===
Storing previous conversations with embeddings...

  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 34 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 273.650875ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 169 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 380.414084ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 308.364291ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 230 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 225.145583ms
    • Function auto-cleaned up by client
✓ Stored Rust programming conversation (4 messages)
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 31 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 392.669791ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 217 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 233.396667ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 254.364125ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 232 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 351.766084ms
    • Function auto-cleaned up by client
✓ Stored database design conversation (4 messages)
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 36 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 285.173ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 178 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 229.784083ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 37 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 259.582209ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 213 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 252.602708ms
    • Function auto-cleaned up by client
✓ Stored performance optimization conversation (4 messages)

=== Step 2: New User Question with Context Retrieval ===
User asks: "How do I write memory-safe high-performance database code?"

=== Step 3: Searching Related Context ===
Using hybrid search to find relevant messages from all conversations...


→ Generating embedding for user question...
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 205.586625ms
    • Function auto-cleaned up by client

→ Executing hybrid_search()...
  • Collection: rag_messages_rust
  • Query text: "How do I write memory-safe high-performance database code?"
  • Vector dimensions: 1536
  • Limit: 5 results
  • Search type: Semantic (vector) + Keyword (text)
  • Server combines both scores for relevance ranking
  ✓ Search completed in 43.510125ms

✓ Found 5 related messages across all conversations:
  1. From conv_database_design
     Use NoSQL when you need: flexible schemas, horizontal scaling, high write throughput, or when working with unstructured data. SQL is better for complex queries, ACID transactions, and structured data with well-defined relationships.

  2. From conv_database_design
     What is database normalization?

  3. From conv_database_design
     Database normalization is the process of organizing data to reduce redundancy and improve data integrity. It involves dividing large tables into smaller ones and defining relationships between them using foreign keys.

  4. From conv_database_design
     When should I use NoSQL over SQL?

  5. From conv_performance
     How can I optimize database queries?

=== Step 4: Generating Context-Aware Response ===
✓ AI Response (with context from 3 conversations):

Memory-safe, high-performance database code comes from **bounding work and memory**, using safe ownership patterns, and measuring the actual bottlenecks. A practical checklist:

### Keep memory bounded
- Don’t load an entire table or an unbounded query result into memory. Fetch a limited page or stream rows, process them, then release them.
- Select only the fields you need; avoid repeatedly copying large records or blobs.
- Put explicit limits on batch size, caches, queues, and concurrent requests.
- Apply backpressure when work arrives faster than it can be processed.

```text
cursor = query(limit = page_size, fields = needed_fields)
while cursor has rows:
    process(rows)
    discard(rows)
    cursor = fetch_next_page()
```

For large exports, prefer keyset pagination (continue after the last seen ID or timestamp) over increasingly large offsets.

### Use memory-safe ownership and resource management
- Prefer languages and libraries with ownership, borrowing, or garbage collection; avoid unsafe pointers unless profiling justifies them.
- Use RAII, `defer`, `using`, or equivalent so connections, cursors, and transactions are released on every success and error path.
- Keep references to large results short-lived. Don’t retain them in global caches or closures accidentally.
- Make cancellation and error paths release resources just as reliably as normal completion.

### Reduce database work
- Avoid N+1 queries: fetch related data in batches or use an appropriate join/API.
- Batch writes where supported, but keep batches small enough to bound memory and transaction duration.
- Reuse prepared statements and use a bounded connection pool.
- Keep transactions short; don’t hold locks while doing unrelated work.
- Add indexes that match common filters and sort orders—but avoid unnecessary indexes, which slow writes and consume storage.
- Use timeouts, pagination, and sensible limits for every potentially large operation.

### Check the plan, then benchmark
Measure query latency, rows read, allocations, peak memory, pool wait time, and lock contention under realistic load. Optimize the largest measured cost rather than guessing. For ekoDB, `query_explain` can show whether a query scans a collection or uses an index; `collection_info` shows the available indexes.

A useful design rule is: **make every potentially unbounded resource explicit**—result size, batch size, concurrency, cache size, and transaction duration. That tends to improve both safety and performance.

=== Step 5: Storing New Conversation ===
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 303.293208ms
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 2515 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 216.623875ms
    • Function auto-cleaned up by client
✓ New conversation stored and indexed for future retrieval

=== Step 6: Cross-Conversation Search ===
Searching for messages about 'ownership' across ALL conversations...


→ Executing text_search()...
  • Collection: rag_messages_rust
  • Query: "ownership system"
  • Limit: 3 results
  • Search method: Full-text with fuzzy matching & stemming
  • No vector embeddings needed - pure keyword search
  ✓ Text search completed in 32.753375ms

✓ Found 3 messages mentioning ownership:
  1. From conv_performance: Rust's ownership system provides zero-cost memory management. Use Box for heap allocation, Rc/Arc for shared ownership, and avoid cloning large data structures. The compiler optimizes away unnecessary allocations.

  2. From conv_rust_programming: Rust's key features include: memory safety without garbage collection, zero-cost abstractions, ownership system, powerful type system, and excellent concurrency support.

  3. From conv_new_question: Memory-safe, high-performance database code comes from **bounding work and memory**, using safe ownership patterns, and measuring the actual bottlenecks. A practical checklist:

### Keep memory bounded
- Don’t load an entire table or an unbounded query result into memory. Fetch a limited page or stream rows, process them, then release them.
- Select only the fields you need; avoid repeatedly copying large records or blobs.
- Put explicit limits on batch size, caches, queues, and concurrent requests.
- Apply backpressure when work arrives faster than it can be processed.

```text
cursor = query(limit = page_size, fields = needed_fields)
while cursor has rows:
    process(rows)
    discard(rows)
    cursor = fetch_next_page()
```

For large exports, prefer keyset pagination (continue after the last seen ID or timestamp) over increasingly large offsets.

### Use memory-safe ownership and resource management
- Prefer languages and libraries with ownership, borrowing, or garbage collection; avoid unsafe pointers unless profiling justifies them.
- Use RAII, `defer`, `using`, or equivalent so connections, cursors, and transactions are released on every success and error path.
- Keep references to large results short-lived. Don’t retain them in global caches or closures accidentally.
- Make cancellation and error paths release resources just as reliably as normal completion.

### Reduce database work
- Avoid N+1 queries: fetch related data in batches or use an appropriate join/API.
- Batch writes where supported, but keep batches small enough to bound memory and transaction duration.
- Reuse prepared statements and use a bounded connection pool.
- Keep transactions short; don’t hold locks while doing unrelated work.
- Add indexes that match common filters and sort orders—but avoid unnecessary indexes, which slow writes and consume storage.
- Use timeouts, pagination, and sensible limits for every potentially large operation.

### Check the plan, then benchmark
Measure query latency, rows read, allocations, peak memory, pool wait time, and lock contention under realistic load. Optimize the largest measured cost rather than guessing. For ekoDB, `query_explain` can show whether a query scans a collection or uses an index; `collection_info` shows the available indexes.

A useful design rule is: **make every potentially unbounded resource explicit**—result size, batch size, concurrency, cache size, and transaction duration. That tends to improve both safety and performance.

=== System Statistics ===

→ Querying database statistics...
  • Using find_all() helper - simplified query API

📊 Database Statistics:
  • Total conversations: 4
  • Total messages stored: 14
  • All messages indexed for vector search ✓
  • All messages indexed for text search ✓
  • All messages queryable by metadata ✓

=== Step 8: Dynamic Search Configuration ===
Each conversation can have its own search config...

💡 Conversations can store custom search configurations:
  • Search type: hybrid, text, or vector
  • Relevance thresholds
  • Filter by tags or metadata
  • Collection-specific settings
  • Per-conversation AI behavior

This enables context-aware search tuned to each conversation's needs!


=== Cleanup ===
Deleting example collections...

✅ All done! RAG system demonstrated successfully.

✓ Using search results to enhance AI responses (RAG)
✓ Building a self-improving knowledge base
✓ Dynamic search configurations per conversation

ekoDB provides everything needed for AI-powered applications:
  • Vector search (semantic similarity)
  • Text search (keyword matching)
  • Hybrid search (best of both)
  • AI functions (Chat, Embed)
  • Flexible querying and filtering
  • All in one database - no external dependencies!


━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Python RAG Example...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
ekoDB/ekodb-client/examples/python/rag_conversation_system.py:56: DeprecationWarning: datetime.datetime.utcnow() is deprecated and scheduled for removal in a future version. Use timezone-aware objects to represent datetimes in UTC: datetime.datetime.now(datetime.UTC).
  "created_at": datetime.utcnow().isoformat(),
ekoDB/ekodb-client/examples/python/rag_conversation_system.py:102: DeprecationWarning: datetime.datetime.utcnow() is deprecated and scheduled for removal in a future version. Use timezone-aware objects to represent datetimes in UTC: datetime.datetime.now(datetime.UTC).
  "timestamp": datetime.utcnow().isoformat(),
=== ekoDB RAG Conversation System ===

This example shows how ekoDB can power a self-improving AI system
that learns from its own conversation history.

=== Step 1: Building Conversation History ===
Storing previous conversations with embeddings...

  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 34 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.227s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 169 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.247s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.224s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 230 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.222s
    • Function auto-cleaned up by client
✓ Stored Rust programming conversation (4 messages)
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 31 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.239s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 217 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.246s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.234s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 232 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.447s
    • Function auto-cleaned up by client
✓ Stored database design conversation (4 messages)
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 36 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.248s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 178 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.259s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 37 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.276s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 213 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.241s
    • Function auto-cleaned up by client
✓ Stored performance optimization conversation (4 messages)

=== Step 2: New User Question with Context Retrieval ===
User asks: "How do I write memory-safe high-performance database code?"

=== Step 3: Searching Related Context ===
Using hybrid search to find relevant messages from all conversations...


→ Generating embedding for user question...
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.246s
    • Function auto-cleaned up by client

→ Executing hybrid_search()...
  • Collection: rag_messages_py
  • Query text: "How do I write memory-safe high-performance database code?"
  • Vector dimensions: 1536
  • Limit: 5 results
  • Search type: Semantic (vector) + Keyword (text)
  • Server combines both scores for relevance ranking
  ✓ Search completed in 0.027s

✓ Found 5 related messages across all conversations:
  1. [Score: 0.504] From conv_database_design
     Use NoSQL when you need: flexible schemas, horizontal scaling, high write throughput, or when working with unstructured data. SQL is better for complex queries, ACID transactions, and structured data with well-defined relationships.

  2. [Score: 0.481] From conv_database_design
     What is database normalization?

  3. [Score: 0.479] From conv_database_design
     Database normalization is the process of organizing data to reduce redundancy and improve data integrity. It involves dividing large tables into smaller ones and defining relationships between them using foreign keys.

  4. [Score: 0.467] From conv_database_design
     When should I use NoSQL over SQL?

  5. [Score: 0.446] From conv_performance
     How can I optimize database queries?

=== Step 4: Generating Context-Aware Response ===
✓ AI Response (with context from 3 conversations):

Memory-safe, high-performance database code comes from controlling **what you load, how long you keep it, and how much work each request does**.

### Practical principles

- **Bound every operation.** Put limits on result sizes, batch sizes, request concurrency, and cache growth. Avoid loading an entire table or collection into memory.
- **Fetch only what you need.** Project the required fields rather than returning full records. Use streaming or keyset pagination for large result sets; offset pagination can become expensive at high offsets.
- **Make queries selective and index-supported.** Filter by the fields that narrow results, and add indexes for common filters and sorts. Check the query plan rather than guessing.
- **Avoid N+1 queries.** Fetch related data in batches or with an appropriate join/aggregation instead of issuing one query per row.
- **Use bounded batching.** Batching reduces round trips, but enormous batches increase memory use and latency. Tune batch size against real workloads.
- **Keep transactions short.** Don’t hold a transaction open while waiting on network calls or doing slow CPU work. Use atomic transactions where consistency requires them.
- **Apply backpressure.** Limit concurrent database work and queue depth. If the database slows down, uncontrolled retries and queued requests can exhaust memory.
- **Reuse connections safely.** Use a bounded connection pool, set timeouts, and ensure connections and transactions are released on errors.
- **Avoid unnecessary allocations and copies.** In systems languages, prefer borrowing or streaming where appropriate; don’t build multiple full-size intermediate result collections.
- **Use safe ownership patterns.** In Rust, let ownership and lifetimes express who owns buffers and records; avoid unsafe code unless profiling proves it necessary and the invariants are carefully documented. In C++, use RAII and smart pointers rather than manual resource management.
- **Measure before optimizing.** Profile allocations, peak memory, query latency, and throughput under realistic load. Watch tail latency, not only averages.

### Example: process results in bounded chunks

Instead of collecting every matching record into one large vector:

```text
for each page of at most N records:
    fetch only needed fields
    process the page
    discard it before fetching the next
```

For pagination, prefer a stable cursor such as `(created_at, id)` over an ever-growing offset when the dataset is large.

### A useful workflow

1. Identify the slow or memory-heavy operation with profiling and production-like data.
2. Inspect its query plan and indexes.
3. Reduce rows and fields returned; remove repeated queries.
4. Add limits, batching, and concurrency bounds.
5. Re-measure memory, throughput, and latency after each change.

If you’re using ekoDB, `query_explain` can show whether a query scans the collection or uses an index, and `collection_info` shows the collection’s indexes and structure. Don’t optimize based on assumptions—verify the plan and benchmark the actual workload.

=== Step 5: Storing New Conversation ===
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.223s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 3079 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.225s
    • Function auto-cleaned up by client
✓ New conversation stored and indexed for future retrieval

=== Step 6: Cross-Conversation Search ===
Searching for messages about 'ownership' across ALL conversations...

✓ Found 3 messages mentioning ownership:
  1. From conv_rust_programming: Rust's key features include: memory safety without garbage collection, zero-cost abstractions, ownership system, powerful type system, and excellent concurrency support.

  2. From conv_performance: Rust's ownership system provides zero-cost memory management. Use Box for heap allocation, Rc/Arc for shared ownership, and avoid cloning large data structures. The compiler optimizes away unnecessary allocations.

  3. From conv_new_question: Memory-safe, high-performance database code comes from controlling **what you load, how long you keep it, and how much work each request does**.

### Practical principles

- **Bound every operation.** Put limits on result sizes, batch sizes, request concurrency, and cache growth. Avoid loading an entire table or collection into memory.
- **Fetch only what you need.** Project the required fields rather than returning full records. Use streaming or keyset pagination for large result sets; offset pagination can become expensive at high offsets.
- **Make queries selective and index-supported.** Filter by the fields that narrow results, and add indexes for common filters and sorts. Check the query plan rather than guessing.
- **Avoid N+1 queries.** Fetch related data in batches or with an appropriate join/aggregation instead of issuing one query per row.
- **Use bounded batching.** Batching reduces round trips, but enormous batches increase memory use and latency. Tune batch size against real workloads.
- **Keep transactions short.** Don’t hold a transaction open while waiting on network calls or doing slow CPU work. Use atomic transactions where consistency requires them.
- **Apply backpressure.** Limit concurrent database work and queue depth. If the database slows down, uncontrolled retries and queued requests can exhaust memory.
- **Reuse connections safely.** Use a bounded connection pool, set timeouts, and ensure connections and transactions are released on errors.
- **Avoid unnecessary allocations and copies.** In systems languages, prefer borrowing or streaming where appropriate; don’t build multiple full-size intermediate result collections.
- **Use safe ownership patterns.** In Rust, let ownership and lifetimes express who owns buffers and records; avoid unsafe code unless profiling proves it necessary and the invariants are carefully documented. In C++, use RAII and smart pointers rather than manual resource management.
- **Measure before optimizing.** Profile allocations, peak memory, query latency, and throughput under realistic load. Watch tail latency, not only averages.

### Example: process results in bounded chunks

Instead of collecting every matching record into one large vector:

```text
for each page of at most N records:
    fetch only needed fields
    process the page
    discard it before fetching the next
```

For pagination, prefer a stable cursor such as `(created_at, id)` over an ever-growing offset when the dataset is large.

### A useful workflow

1. Identify the slow or memory-heavy operation with profiling and production-like data.
2. Inspect its query plan and indexes.
3. Reduce rows and fields returned; remove repeated queries.
4. Add limits, batching, and concurrency bounds.
5. Re-measure memory, throughput, and latency after each change.

If you’re using ekoDB, `query_explain` can show whether a query scans the collection or uses an index, and `collection_info` shows the collection’s indexes and structure. Don’t optimize based on assumptions—verify the plan and benchmark the actual workload.

=== System Statistics ===
Total conversations: 4
Total messages stored: 14
All messages are indexed for vector search ✓
All messages are indexed for text search ✓
All messages are queryable by metadata ✓

=== Step 8: Dynamic Search Configuration ===
Each conversation can have its own search config...

💡 Conversations can store custom search configurations:
  • Search type: hybrid, text, or vector
  • Relevance thresholds
  • Filter by tags or metadata
  • Collection-specific settings
  • Per-conversation AI behavior

This enables context-aware search tuned to each conversation's needs!


=== 📚 Summary: What This Example Showed ===

🔧 ekoDB Native Capabilities Used:
  ✓ Functions with Embed operation (AI integration)
  ✓ Hybrid Search (text + vector combined)
  ✓ Text Search (full-text with stemming)
  ✓ Automatic embedding generation
  ✓ Cross-collection queries

🚀 New Client Helper Methods:
  • client.embed(text, model) - Generate embeddings
  • client.hybrid_search() - Semantic + keyword search
  • client.text_search() - Full-text search
  • client.find_all() - Query all documents

💡 Key Takeaways:
  1. ekoDB handles AI Functions natively - no external services needed
  2. One-line embedding generation with auto-cleanup
  3. Hybrid search combines semantic understanding + keyword matching
  4. Perfect for RAG: store, search, and retrieve context
  5. All AI capabilities accessible through simple client methods

🎯 Build production RAG systems with ekoDB!
   → Set OPENAI_API_KEY in your ekoDB server environment
   → Use these client helpers to make AI integration simple
   → Scale to millions of documents with native indexing

✓ Cleanup complete


━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running TypeScript RAG Example...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB RAG Conversation System ===

This example shows how ekoDB can power a self-improving AI system
that learns from its own conversation history.

=== Step 1: Building Conversation History ===
Storing previous conversations with embeddings...

  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 34 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.222s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 169 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.266s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.347s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 230 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.287s
    • Function auto-cleaned up by client
✓ Stored Rust programming conversation (4 messages)
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 31 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.244s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 217 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.220s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.288s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 232 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.299s
    • Function auto-cleaned up by client
✓ Stored database design conversation (4 messages)
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 36 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.237s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 178 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.211s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 37 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.248s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 213 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.197s
    • Function auto-cleaned up by client
✓ Stored performance optimization conversation (4 messages)

=== Step 2: New User Question with Context Retrieval ===
User asks: "How do I write memory-safe high-performance database code?"

=== Step 3: Searching Related Context ===
Using hybrid search to find relevant messages from all conversations...


→ Generating embedding for user question...
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.258s
    • Function auto-cleaned up by client

→ Executing hybridSearch()...
  • Collection: rag_messages_ts
  • Query text: "How do I write memory-safe high-performance database code?"
  • Vector dimensions: 1536
  • Limit: 5 results
  • Search type: Semantic (vector) + Keyword (text)
  • Server combines both scores for relevance ranking
  ✓ Search completed in 0.032s
✓ Found 5 related messages across all conversations:
  1. [Score: 0.474] From conv_performance
     How can I optimize database queries?

  2. [Score: 0.466] From conv_database_design
     Use NoSQL when you need: flexible schemas, horizontal scaling, high write throughput, or when working with unstructured data. SQL is better for complex queries, ACID transactions, and structured data with well-defined relationships.

  3. [Score: 0.449] From conv_database_design
     When should I use NoSQL over SQL?

  4. [Score: 0.434] From conv_database_design
     What is database normalization?

  5. [Score: 0.405] From conv_database_design
     Database normalization is the process of organizing data to reduce redundancy and improve data integrity. It involves dividing large tables into smaller ones and defining relationships between them using foreign keys.

=== Step 4: Generating Context-Aware Response ===
✓ AI Response (with context from 3 conversations):

“Memory-safe” has two meanings in database code:

1. **Memory safety:** avoid use-after-free, data races, invalid pointers, and similar bugs.
2. **Bounded memory use:** avoid loading or retaining more data than the process can handle.

Good database code addresses both, while keeping query work predictable.

### Keep memory use bounded

- **Don’t fetch an entire table just to process it.** Use pagination or a streaming cursor, and process one page at a time.
- **Set a limit on every potentially large query.** Choose a page size appropriate to the workload and memory budget.
- **Request only the fields you need.** Large text, blobs, and unused columns can dominate memory and network traffic.
- **Avoid accumulating results indefinitely.** Write each batch’s output, aggregate incrementally, or discard processed records.
- **Bound concurrency and connection pools.** A large number of simultaneous queries can multiply the memory used by result buffers, connections, and in-flight requests.
- **Put limits on request size and batch size**, especially for user-provided filters, bulk operations, or imports.

A typical processing pattern is:

```text
cursor = open_query(page_size = 500)

while page = cursor.next_page():
    for record in page:
        process(record)       // avoid retaining it unnecessarily
    release(page)
```

Use a stable ordering—ideally with a unique tie-breaker—when paginating. For very large datasets, keyset pagination (continue after the last-seen key) is often more reliable and efficient than skipping an increasing number of rows.

### Make queries do less work

- Filter as close to the database as possible instead of fetching many records and filtering in application code.
- Avoid **N+1 queries**: fetch related data in a batch or use an appropriate join/lookup strategy.
- Use indexes for frequently filtered, sorted, or joined fields, but verify that the query planner actually uses them. Indexes consume storage and add write overhead.
- Avoid selecting large or unnecessary fields, and be cautious with broad searches and unbounded sorts.
- For ekoDB, inspect query plans with `query_explain`, use its index recommendations, and set `limit` and `select_fields` on queries where possible.

### Keep resource and transaction lifetimes short

- Use the database driver’s safe resource-management patterns—such as scoped connections, context managers, or Rust RAII—so connections, cursors, and transactions are released on success **and** error.
- Keep transactions focused and short. Don’t hold locks while doing slow network calls or lengthy application work.
- Use prepared or parameterized queries rather than building query strings from user input.
- For bulk writes, use bounded batches and transactions where appropriate. Very large batches can increase memory use and lock duration.

### Use language safety features

In Rust, prefer safe driver APIs, ownership and borrowing, and bounded async streams. Avoid `unsafe` around database buffers unless profiling shows a compelling need and the invariants are carefully documented and tested. In garbage-collected languages, bounded queues and result sizes still matter: garbage collection does not prevent memory exhaustion.

### Measure the actual workload

Benchmark representative data sizes, monitor peak memory and query latency, and inspect slow-query or database logs. Test edge cases such as huge records, empty results, timeouts, cancellation, and partial failures. Optimize based on measurements—an index or cache that helps one workload can hurt another.

=== Step 5: Storing New Conversation ===
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.314s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 3568 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.221s
    • Function auto-cleaned up by client
✓ New conversation stored and indexed for future retrieval

=== Step 6: Cross-Conversation Search ===
Searching for messages about 'ownership' across ALL conversations...


→ Executing textSearch()...
  • Collection: rag_messages_ts
  • Query: "ownership system"
  • Limit: 3 results
  • Search method: Full-text with fuzzy matching & stemming
  • No vector embeddings needed - pure keyword search
  ✓ Text search completed in 0.023s
✓ Found 3 messages mentioning ownership:
  1. From conv_performance: Rust's ownership system provides zero-cost memory management. Use Box for heap allocation, Rc/Arc for shared ownership, and avoid cloning large data structures. The compiler optimizes away unnecessary allocations.

  2. From conv_rust_programming: Rust's key features include: memory safety without garbage collection, zero-cost abstractions, ownership system, powerful type system, and excellent concurrency support.

  3. From conv_rust_programming: The borrow checker enforces Rust's ownership rules at compile time. It ensures that references don't outlive the data they point to and prevents data races by allowing either multiple immutable references or one mutable reference.

=== System Statistics ===

→ Querying database statistics...
  • Using findAllWithLimit() helper - simplified query API

📊 Database Statistics:
  • Total conversations: 4
  • Total messages stored: 14
  • All messages indexed for vector search ✓
  • All messages indexed for text search ✓
  • All messages queryable by metadata ✓

=== Step 8: Dynamic Search Configuration ===
Each conversation can have its own search config...

💡 Conversations can store custom search configurations:
  • Search type: hybrid, text, or vector
  • Relevance thresholds
  • Filter by tags or metadata
  • Collection-specific settings
  • Per-conversation AI behavior

This enables context-aware search tuned to each conversation's needs!


=== 📚 Summary: What This Example Showed ===

🔧 ekoDB Native Capabilities Used:
  ✓ Functions with Embed operation (AI integration)
  ✓ Hybrid Search (text + vector combined)
  ✓ Text Search (full-text with stemming)
  ✓ Automatic embedding generation
  ✓ Cross-collection queries

🚀 New Client Helper Methods:
  • client.embed(text, model) - Generate embeddings
  • client.hybridSearch() - Semantic + keyword search
  • client.textSearch() - Full-text search
  • client.findAllWithLimit() - Query all documents

💡 Key Takeaways:
  1. ekoDB handles AI Functions natively - no external services needed
  2. One-line embedding generation with auto-cleanup
  3. Hybrid search combines semantic understanding + keyword matching
  4. Perfect for RAG: store, search, and retrieve context
  5. All AI capabilities accessible through simple client methods

🎯 Build production RAG systems with ekoDB!
   → Set OPENAI_API_KEY in your ekoDB server environment
   → Use these client helpers to make AI integration simple
   → Scale to millions of documents with native indexing

=== Cleanup ===
✓ Cleanup complete


━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Go RAG Example...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB RAG Conversation System ===

This example shows how ekoDB can power a self-improving AI system
that learns from its own conversation history.

=== Step 1: Building Conversation History ===
Storing previous conversations with embeddings...

  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 34 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.237s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 169 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.275s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.242s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 230 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.230s
    • Function auto-cleaned up by client
✓ Stored Rust programming conversation (4 messages)
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 31 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.259s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 217 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.276s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.257s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 232 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.262s
    • Function auto-cleaned up by client
✓ Stored database design conversation (4 messages)
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 36 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.231s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 178 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.352s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 37 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.228s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 213 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.270s
    • Function auto-cleaned up by client
✓ Stored performance optimization conversation (4 messages)

=== Step 2: New User Question with Context Retrieval ===
User asks: "How do I write memory-safe high-performance database code?"

=== Step 3: Searching Related Context ===
Using hybrid search to find relevant messages from all conversations...


→ Generating embedding for user question...
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.245s
    • Function auto-cleaned up by client

→ Executing HybridSearch()...
  • Collection: rag_messages_go
  • Query text: "How do I write memory-safe high-performance database code?"
  • Vector dimensions: 1536
  • Limit: 5 results
  • Search type: Semantic (vector) + Keyword (text)
  • Server combines both scores for relevance ranking
  ✓ Search completed in 0.037s

✓ Found 5 related messages across all conversations:
  1. [Score: 0.474] From conv_performance
     How can I optimize database queries?

  2. [Score: 0.466] From conv_database_design
     Use NoSQL when you need: flexible schemas, horizontal scaling, high write throughput, or when working with unstructured data. SQL is better for complex queries, ACID transactions, and structured data with well-defined relationships.

  3. [Score: 0.449] From conv_database_design
     When should I use NoSQL over SQL?

  4. [Score: 0.434] From conv_database_design
     What is database normalization?

  5. [Score: 0.405] From conv_database_design
     Database normalization is the process of organizing data to reduce redundancy and improve data integrity. It involves dividing large tables into smaller ones and defining relationships between them using foreign keys.

=== Step 4: Generating Context-Aware Response ===
✓ AI Response (with context from 3 conversations):

Write database code so its **memory use is bounded**, its **data access is predictable**, and its **performance is measured rather than guessed**.

### 1. Bound memory use
- Process large result sets in pages or streams; avoid loading an entire table into memory.
- Set explicit limits on page size, batch size, queued work, and request payloads.
- Project only the fields you need.
- Reuse buffers where practical, and avoid creating temporary objects for every row.
- Make cleanup and ownership clear: close cursors, release connections, and use transactions/guards that clean up on errors.

A useful target is memory proportional to the batch size—not the total number of records.

```text
for each page of at most 500 rows:
    process page
    discard page
```

In Rust, for example, prefer borrowing data when you only need to read it, and use owned values when they must outlive the query result. In any language, avoid retaining references or result objects longer than necessary.

### 2. Make queries efficient
- Filter and aggregate in the database when that avoids transferring and storing lots of rows in the application.
- Avoid N+1 queries: fetch related data in batches or use an appropriate join/lookup.
- Add indexes for fields used frequently in filters, sorts, and joins—but verify that they help; indexes also cost storage and slow writes.
- Use pagination or keyset pagination for large scans. Deep offset pagination can become increasingly expensive.
- Use prepared or parameterized queries, both for safety and for statement reuse.

### 3. Control concurrency and resources
- Use a bounded connection pool and cap concurrent database work.
- Apply timeouts and cancellation so slow queries do not hold resources indefinitely.
- Avoid unbounded in-memory queues between database reads and writes; use backpressure.
- Keep transactions short. Long transactions can hold locks and retain versions or other resources.
- Retry only operations that are safe to retry, with backoff and a limit.

### 4. Preserve correctness while optimizing
- Validate inputs and use parameterized queries rather than constructing query strings from user data.
- Define transaction boundaries around changes that must succeed or fail together.
- Handle partial failures explicitly; do not silently drop errors or leave resources open.
- Use constraints and schema validation to protect data integrity, not just application-side checks.

### 5. Measure before and after
Track latency, rows read versus returned, allocations, peak memory, pool wait time, and error rates. Benchmark representative data sizes, including worst-case inputs. For ekoDB, `query_explain` can show whether a query scans a collection or uses an index; use field projection and limits when querying records.

A good baseline is: **bounded batches, selective queries, indexed access paths, bounded concurrency, short transactions, and benchmarks that confirm the improvement**.

=== Step 5: Storing New Conversation ===
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.233s
    • Function auto-cleaned up by client
  → Calling ekoDB Embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 2951 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.233s
    • Function auto-cleaned up by client
✓ New conversation stored and indexed for future retrieval

=== Step 6: Cross-Conversation Search ===
Searching for messages about 'ownership' across ALL conversations...


→ Executing TextSearch()...
  • Collection: rag_messages_go
  • Query: "ownership system"
  • Limit: 3 results
  • Search method: Full-text with fuzzy matching & stemming
  • No vector embeddings needed - pure keyword search
  ✓ Text search completed in 0.017s

✓ Found 3 messages mentioning ownership:
  1. From conv_rust_programming: Rust's key features include: memory safety without garbage collection, zero-cost abstractions, ownership system, powerful type system, and excellent concurrency support.

  2. From conv_performance: Rust's ownership system provides zero-cost memory management. Use Box for heap allocation, Rc/Arc for shared ownership, and avoid cloning large data structures. The compiler optimizes away unnecessary allocations.

  3. From conv_rust_programming: The borrow checker enforces Rust's ownership rules at compile time. It ensures that references don't outlive the data they point to and prevents data races by allowing either multiple immutable references or one mutable reference.

=== System Statistics ===

→ Querying database statistics...
  • Using FindAll() helper - simplified query API

📊 Database Statistics:
  • Total conversations: 4
  • Total messages stored: 14
  • All messages indexed for vector search ✓
  • All messages indexed for text search ✓
  • All messages queryable by metadata ✓

=== Step 8: Dynamic Search Configuration ===
Each conversation can have its own search config...

💡 Conversations can store custom search configurations:
  • Search type: hybrid, text, or vector
  • Relevance thresholds
  • Filter by tags or metadata
  • Collection-specific settings
  • Per-conversation AI behavior

This enables context-aware search tuned to each conversation's needs!


=== 📚 Summary: What This Example Showed ===

🔧 ekoDB Native Capabilities Used:
  ✓ Functions with Embed operation (AI integration)
  ✓ Hybrid Search (text + vector combined)
  ✓ Text Search (full-text with stemming)
  ✓ Automatic embedding generation
  ✓ Cross-collection queries

🚀 New Client Helper Methods:
  • client.Embed(text, model) - Generate embeddings
  • client.HybridSearch() - Semantic + keyword search
  • client.TextSearch() - Full-text search
  • client.FindAll() - Query all documents

💡 Key Takeaways:
  1. ekoDB handles AI Functions natively - no external services needed
  2. One-line embedding generation with auto-cleanup
  3. Hybrid search combines semantic understanding + keyword matching
  4. Perfect for RAG: store, search, and retrieve context
  5. All AI capabilities accessible through simple client methods

🎯 Build production RAG systems with ekoDB!
   → Set OPENAI_API_KEY in your ekoDB server environment
   → Use these client helpers to make AI integration simple
   → Scale to millions of documents with native indexing

=== Cleanup ===
✓ Cleanup complete


━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Kotlin RAG Example...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB RAG Conversation System ===

This example shows how ekoDB can power a self-improving AI system
that learns from its own conversation history.

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== Step 1: Building Conversation History ===
Storing previous conversations with embeddings...

  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 34 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.278s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 169 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.223s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.462s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 230 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.258s
    • Function auto-cleaned up by client
✓ Stored Rust programming conversation (4 messages)
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 31 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.264s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 217 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.25s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 33 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.269s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 232 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.308s
    • Function auto-cleaned up by client
✓ Stored database design conversation (4 messages)
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 36 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.243s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 178 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.219s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 37 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.273s
    • Function auto-cleaned up by client
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 213 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.238s
    • Function auto-cleaned up by client
✓ Stored performance optimization conversation (4 messages)

=== Step 2: New User Question with Context Retrieval ===
User asks: "How do I write memory-safe high-performance database code?"

=== Step 3: Searching Related Context ===
Using hybrid search to find relevant messages from all conversations...


→ Generating embedding for user question...
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.255s
    • Function auto-cleaned up by client

→ Executing hybridSearch()...
  • Collection: rag_messages_kt
  • Query text: "How do I write memory-safe high-performance database code?"
  • Vector dimensions: 1536
  • Limit: 5 results
  • Search type: Semantic (vector) + Keyword (text)
  • Server combines both scores for relevance ranking
  ✓ Search completed in 0.037s

✓ Found 5 related messages across all conversations:
  1. [Score: 0.474] From conv_performance
     How can I optimize database queries?

  2. [Score: 0.466] From conv_database_design
     Use NoSQL when you need: flexible schemas, horizontal scaling, high write throughput, or when working with unstructured data. SQL is better for complex queries, ACID transactions, and structured data with well-defined relationships.

  3. [Score: 0.449] From conv_database_design
     When should I use NoSQL over SQL?

  4. [Score: 0.434] From conv_database_design
     What is database normalization?

  5. [Score: 0.405] From conv_database_design
     Database normalization is the process of organizing data to reduce redundancy and improve data integrity. It involves dividing large tables into smaller ones and defining relationships between them using foreign keys.

=== Step 4: Generating Context-Aware Response ===
✓ Context prepared from search results
✓ AI would use this context to generate comprehensive response

=== Step 5: Storing New Conversation ===
  → Calling ekoDB embed() helper...
    • Using model: text-embedding-3-small
    • Text length: 58 characters
    • Behind the scenes: Creating temp Function with Embed operation
    ✓ Generated embedding: 1536 dimensions in 0.192s
    • Function auto-cleaned up by client
✓ New conversation stored and indexed for future retrieval

=== Step 6: Cross-Conversation Search ===
Searching for messages about 'ownership' across ALL conversations...


→ Executing textSearch()...
  • Collection: rag_messages_kt
  • Query: "ownership system"
  • Limit: 3 results
  • Search method: Full-text with fuzzy matching & stemming
  • No vector embeddings needed - pure keyword search
  ✓ Text search completed in 0.008s

✓ Found 3 messages mentioning ownership:
  1. From conv_rust_programming: Rust's key features include: memory safety without garbage collection, zero-cost abstractions, ownership system, powerful type system, and excellent concurrency support.

  2. From conv_performance: Rust's ownership system provides zero-cost memory management. Use Box for heap allocation, Rc/Arc for shared ownership, and avoid cloning large data structures. The compiler optimizes away unnecessary allocations.

  3. From conv_rust_programming: The borrow checker enforces Rust's ownership rules at compile time. It ensures that references don't outlive the data they point to and prevents data races by allowing either multiple immutable references or one mutable reference.

=== System Statistics ===

→ Querying database statistics...
  • Using findAllWithLimit() helper - simplified query API

📊 Database Statistics:
  • Total conversations: 4
  • Total messages stored: 13
  • All messages indexed for vector search ✓
  • All messages indexed for text search ✓
  • All messages queryable by metadata ✓

=== Step 8: Dynamic Search Configuration ===
Each conversation can have its own search config...

💡 Conversations can store custom search configurations:
  • Search type: hybrid, text, or vector
  • Relevance thresholds
  • Filter by tags or metadata
  • Collection-specific settings
  • Per-conversation AI behavior

This enables context-aware search tuned to each conversation's needs!


=== 📚 Summary: What This Example Showed ===

🔧 ekoDB Native Capabilities Used:
  ✓ Functions with Embed operation (AI integration)
  ✓ Hybrid Search (text + vector combined)
  ✓ Text Search (full-text with stemming)
  ✓ Automatic embedding generation
  ✓ Cross-collection queries

🚀 New Client Helper Methods:
  • client.embed(text, model) - Generate embeddings
  • client.hybridSearch() - Semantic + keyword search
  • client.textSearch() - Full-text search
  • client.findAllWithLimit() - Query all documents

💡 Key Takeaways:
  1. ekoDB handles AI Functions natively - no external services needed
  2. One-line embedding generation with auto-cleanup
  3. Hybrid search combines semantic understanding + keyword matching
  4. Perfect for RAG: store, search, and retrieve context
  5. All AI capabilities accessible through simple client methods

🎯 Build production RAG systems with ekoDB!
   → Set OPENAI_API_KEY in your ekoDB server environment
   → Use these client helpers to make AI integration simple
   → Scale to millions of documents with native indexing

=== Cleanup ===
✓ Cleanup complete


━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
✅ RAG Examples Complete!
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

What you just saw across 5 languages:
  ✓ Embeddings generated via ekoDB Functions
  ✓ Hybrid search (semantic + keyword)
  ✓ Text search with stemming
  ✓ Cross-conversation context retrieval
  ✓ Simple client helpers wrapping powerful AI

Mission: AI for All 🚀 - Making RAG accessible to everyone!

✅ All RAG examples complete! Output saved to test-examples-rag.md

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
🌐 Testing SWR (Stale-While-Revalidate) Pattern Examples
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

📦 Building TypeScript client library...

> @ekodb/ekodb-client@0.35.0 prepare
> npm run build


> @ekodb/ekodb-client@0.35.0 build
> tsc


up to date, audited 44 packages in 617ms

12 packages are looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

> @ekodb/ekodb-client@0.35.0 build
> tsc

✅ TypeScript client built!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running TypeScript SWR Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_api_user_ts_35513_1795969942249 (XOA4tkQPI9Xl3wX3U43lTaevDxfSKEC2L_byiTwT5HKWUGdZD1A9Ghn7F_VpG-_CHhTGKQLDXNgjYeG_JUBR5A)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "address": {
            "zipcode": "92998-3874",
            "city": "Gwenborough",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "street": "Kulas Light",
            "suite": "Apt. 556"
          },
          "username": "Bret",
          "website": "hildegard.org",
          "email": "Sincere@april.biz",
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "id": 1
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 2ms (served from cache)
Result (cached): {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "address": {
            "zipcode": "92998-3874",
            "city": "Gwenborough",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "street": "Kulas Light",
            "suite": "Apt. 556"
          },
          "username": "Bret",
          "website": "hildegard.org",
          "email": "Sincere@april.biz",
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "id": 1
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment script: fetch_product_reviews_ts_35513_1795969942249 (YcjSSFLaO5mTLj-mina_amNEk_cKq88yPf339nhG7BpQnOnXveH3fq3qmGx25SVxHc9hNmvdaJcMyNTYQGtk7A)

Step 4: Call enrichment function - Fetches from 2 APIs + stores merged result
Enriched data: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
          "price": 9.99,
          "brand": "Essence",
          "discountPercentage": 10.48,
          "images": [
            "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
          ],
          "reviews": [
            {
              "reviewerEmail": "eleanor.collins@x.dummyjson.com",
              "rating": 3,
              "reviewerName": "Eleanor Collins",
              "date": "2025-04-30T09:41:02.053Z",
              "comment": "Would not recommend!"
            },
            {
              "rating": 4,
              "date": "2025-04-30T09:41:02.053Z",
              "reviewerEmail": "lucas.gordon@x.dummyjson.com",
              "reviewerName": "Lucas Gordon",
              "comment": "Very satisfied!"
            },
            {
              "reviewerEmail": "eleanor.collins@x.dummyjson.com",
              "comment": "Highly impressed!",
              "rating": 5,
              "reviewerName": "Eleanor Collins",
              "date": "2025-04-30T09:41:02.053Z"
            }
          ],
          "shippingInformation": "Ships in 3-5 business days",
          "id": 1,
          "stock": 99,
          "sku": "BEA-ESS-ESS-001",
          "weight": 4,
          "meta": {
            "createdAt": "2025-10-09T14:47:01.588Z",
            "qrCode": "https://cdn.dummyjson.com/public/qr-code.png",
            "barcode": "5784719087687",
            "updatedAt": "2026-05-23T11:27:41.868Z"
          },
          "returnPolicy": "No return policy",
          "title": "Essence Mascara Lash Princess",
          "category": "beauty",
          "dimensions": {
            "depth": 22.99,
            "height": 13.08,
            "width": 15.14
          },
          "tags": [
            "beauty",
            "mascara"
          ],
          "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
          "warrantyInformation": "1 week warranty",
          "rating": 2.56,
          "minimumOrderQuantity": 48,
          "availabilityStatus": "In Stock"
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}
✓ Multi-API data fetched, merged, and cached atomically

=== Why This Is Powerful ===

✓ No separate cache layer (Redis, Memcached) needed
✓ No manual cache invalidation (TTL handles it)
✓ No separate edge infrastructure (ekoDB IS the edge)
✓ Atomic operations (function executes as transaction)
✓ With multi-node + ripples: Auto-sync across all nodes
✓ Sub-millisecond cache hits from internal storage
✓ One service instead of many (cache + API gateway + database)

=== Real-World Use Cases ===

1. API Gateway Pattern:
   - Client → ekoDB Function → Check cache → Call microservices → Merge → Cache

2. Database Federation:
   - Query multiple DBs (Postgres, MongoDB) + external APIs
   - Merge results in one function call

3. IoT Data Enrichment:
   - Sensor data + weather API + location API
   - Enrich and cache in one atomic operation

4. E-commerce Product Pages:
   - Product info + reviews + inventory + pricing
   - All from different sources, cached together

✓ Example complete - Your database IS your edge!

=== ekoDB as Edge Cache - Simple Example ===

Creating edge cache function...
✓ Edge cache script created: 5RnDGxsJfdj5FvGvhcRnbVkxnIc506GYXAxe5lLlLiBtbOIh9v-UcBHxqukQHHnPxnAMlKSNOrbbJ-v-omK2-Q

Call 1: Cache miss (fetches from API)
Response time: 64ms
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "address": {
            "city": "Gwenborough",
            "zipcode": "92998-3874",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "street": "Kulas Light",
            "suite": "Apt. 556"
          },
          "id": 1,
          "phone": "1-770-736-8031 x56442",
          "name": "Leanne Graham",
          "email": "Sincere@april.biz",
          "username": "Bret",
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "website": "hildegard.org"
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}

Call 2: Cache hit (served from ekoDB)
Response time: 1ms (64x faster!)
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "address": {
            "city": "Gwenborough",
            "zipcode": "92998-3874",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "street": "Kulas Light",
            "suite": "Apt. 556"
          },
          "id": 1,
          "phone": "1-770-736-8031 x56442",
          "name": "Leanne Graham",
          "email": "Sincere@april.biz",
          "username": "Bret",
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "website": "hildegard.org"
        }
      }
    }
  ],
  "stats": {
    "input_count": 0,
    "output_count": 1,
    "execution_time_ms": 0,
    "stages_executed": 2,
    "stage_stats": []
  }
}

=== The Magic ===
- Your DATABASE is your EDGE
- No Redis needed
- No CDN needed
- No cache invalidation logic needed (TTL handles it)
- With ripples: All nodes auto-sync cache
- One service: Database + Cache + Edge Functions

✓ Example complete!

✅ TypeScript SWR examples complete!
🐍 Building Python client package...
🔧 Ensuring maturin is available in .venv...
🔨 Building wheel...
🍹 Building a mixed python/rust project
🐍 Found CPython 3.15 at /Users/tek/.local/bin/python3
🔗 Found pyo3 bindings with abi3-py3.8 support
💻 Using `MACOSX_DEPLOYMENT_TARGET=11.0` for aarch64-apple-darwin by default
    Finished `release` profile [optimized] target(s) in 0.09s
📦 Built wheel for abi3 Python ≥ 3.8 to ekoDB/ekodb-client/ekodb-client-py/target/wheels/ekodb_client-0.35.0-cp38-abi3-macosx_11_0_arm64.whl
📦 Installing Python wheel into .venv...
Processing ./ekodb-client-py/target/wheels/ekodb_client-0.35.0-cp38-abi3-macosx_11_0_arm64.whl
Installing collected packages: ekodb-client
  Attempting uninstall: ekodb-client
    Found existing installation: ekodb_client 0.35.0
    Uninstalling ekodb_client-0.35.0:
      Successfully uninstalled ekodb_client-0.35.0
Successfully installed ekodb-client-0.35.0
🧪 Ensuring test dependencies (pytest) in .venv...
✅ Python client package built and installed!
📦 Ensuring Python example dependencies in .venv...

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Python SWR Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_github_user_swr_py (yCWaVUt2T6V168O5tftYTlKehGN5UerD3oAmSr36FqpLuB4htwFSjamtlTZ6MnlpAZVGWRtsRFhzAASRnOnh9g)

Step 2: First call - Cache miss, fetches from GitHub API
Response time: 208ms
Result: [
  {
    "cached_at": {
      "type": "String",
      "value": "1795969945"
    },
    "data": {
      "type": "Object",
      "value": {
        "avatar_url": "https://avatars.githubusercontent.com/u/1024025?v=4",
        "bio": null,
        "blog": "",
        "company": "Linux Foundation",
        "created_at": "2011-09-03T15:26:22Z",
        "email": null,
        "events_url": "https://api.github.com/users/torvalds/events{/privacy}",
        "followers": 333680,
        "followers_url": "https://api.github.com/users/torvalds/followers",
        "following": 0,
        "following_url": "https://api.github.com/users/torvalds/following{/other_user}",
        "gists_url": "https://api.github.com/users/torvalds/gists{/gist_id}",
        "gravatar_id": "",
        "hireable": null,
        "html_url": "https://github.com/torvalds",
        "id": 1024025,
        "location": "Portland, OR",
        "login": "torvalds",
        "name": "Linus Torvalds",
        "node_id": "MDQ6VXNlcjEwMjQwMjU=",
        "organizations_url": "https://api.github.com/users/torvalds/orgs",
        "public_gists": 1,
        "public_repos": 13,
        "received_events_url": "https://api.github.com/users/torvalds/received_events",
        "repos_url": "https://api.github.com/users/torvalds/repos",
        "site_admin": false,
        "starred_url": "https://api.github.com/users/torvalds/starred{/owner}{/repo}",
        "subscriptions_url": "https://api.github.com/users/torvalds/subscriptions",
        "twitter_username": null,
        "type": "User",
        "updated_at": "2026-11-01T20:12:14Z",
        "url": "https://api.github.com/users/torvalds",
        "user_view_type": "public"
      }
    },
    "id": "torvalds"
  }
]
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 2ms (114.8x faster!)
Result: [
  {
    "cached_at": {
      "type": "String",
      "value": "1795969945"
    },
    "data": {
      "type": "Object",
      "value": {
        "avatar_url": "https://avatars.githubusercontent.com/u/1024025?v=4",
        "bio": null,
        "blog": "",
        "company": "Linux Foundation",
        "created_at": "2011-09-03T15:26:22Z",
        "email": null,
        "events_url": "https://api.github.com/users/torvalds/events{/privacy}",
        "followers": 333680,
        "followers_url": "https://api.github.com/users/torvalds/followers",
        "following": 0,
        "following_url": "https://api.github.com/users/torvalds/following{/other_user}",
        "gists_url": "https://api.github.com/users/torvalds/gists{/gist_id}",
        "gravatar_id": "",
        "hireable": null,
        "html_url": "https://github.com/torvalds",
        "id": 1024025,
        "location": "Portland, OR",
        "login": "torvalds",
        "name": "Linus Torvalds",
        "node_id": "MDQ6VXNlcjEwMjQwMjU=",
        "organizations_url": "https://api.github.com/users/torvalds/orgs",
        "public_gists": 1,
        "public_repos": 13,
        "received_events_url": "https://api.github.com/users/torvalds/received_events",
        "repos_url": "https://api.github.com/users/torvalds/repos",
        "site_admin": false,
        "starred_url": "https://api.github.com/users/torvalds/starred{/owner}{/repo}",
        "subscriptions_url": "https://api.github.com/users/torvalds/subscriptions",
        "twitter_username": null,
        "type": "User",
        "updated_at": "2026-11-01T20:12:14Z",
        "url": "https://api.github.com/users/torvalds",
        "user_view_type": "public"
      }
    }
  }
]
✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment script: fetch_product_enriched_swr_py (feQrVg-aIJq-QZ-oS4VuhtGZvjYto0ZCJUnNvPjvW5aIVTnbWLvSTWr0fAbpH9vDbTJv-eLuz4xymBskgfi05w)

Step 4: Call enrichment function - Fetches from API + stores enriched result
Enriched data: [
  {
    "enriched_at": {
      "type": "String",
      "value": "1795969945"
    },
    "enriched_data": {
      "type": "Object",
      "value": {
        "availabilityStatus": "In Stock",
        "brand": "Essence",
        "category": "beauty",
        "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
        "dimensions": {
          "depth": 22.99,
          "height": 13.08,
          "width": 15.14
        },
        "discountPercentage": 10.48,
        "id": 1,
        "images": [
          "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
        ],
        "meta": {
          "barcode": "5784719087687",
          "createdAt": "2025-10-09T14:47:01.588Z",
          "qrCode": "https://cdn.dummyjson.com/public/qr-code.png",
          "updatedAt": "2026-05-23T11:27:41.868Z"
        },
        "minimumOrderQuantity": 48,
        "price": 9.99,
        "rating": 2.56,
        "returnPolicy": "No return policy",
        "reviews": [
          {
            "comment": "Would not recommend!",
            "date": "2025-04-30T09:41:02.053Z",
            "rating": 3,
            "reviewerEmail": "eleanor.collins@x.dummyjson.com",
            "reviewerName": "Eleanor Collins"
          },
          {
            "comment": "Very satisfied!",
            "date": "2025-04-30T09:41:02.053Z",
            "rating": 4,
            "reviewerEmail": "lucas.gordon@x.dummyjson.com",
            "reviewerName": "Lucas Gordon"
          },
          {
            "comment": "Highly impressed!",
            "date": "2025-04-30T09:41:02.053Z",
            "rating": 5,
            "reviewerEmail": "eleanor.collins@x.dummyjson.com",
            "reviewerName": "Eleanor Collins"
          }
        ],
        "shippingInformation": "Ships in 3-5 business days",
        "sku": "BEA-ESS-ESS-001",
        "stock": 99,
        "tags": [
          "beauty",
          "mascara"
        ],
        "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
        "title": "Essence Mascara Lash Princess",
        "warrantyInformation": "1 week warranty",
        "weight": 4
      }
    },
    "id": "1"
  }
]
✓ Data fetched, enriched, and cached atomically

=== Why This Is Powerful ===
✓ No separate cache layer (Redis, Memcached) needed
✓ No manual cache invalidation (TTL handles it)
✓ No separate edge infrastructure (ekoDB IS the edge)
✓ Atomic operations (function executes as transaction)
✓ With multi-node + ripples: Auto-sync across all nodes
✓ Sub-millisecond cache hits from internal storage
✓ One service instead of many (cache + API gateway + database)

=== Real-World Use Cases ===
1. API Gateway Pattern:
   - Client → ekoDB Function → Check cache → Call microservices → Merge → Cache

2. Database Federation:
   - Query multiple DBs (Postgres, MongoDB) + external APIs
   - Merge results in one function call

3. IoT Data Enrichment:
   - Sensor data + weather API + location API
   - Enrich and cache in one atomic operation

4. E-commerce Product Pages:
   - Product info + reviews + inventory + pricing
   - All from different sources, cached together

✓ Example complete - Your database IS your edge!

✅ Python SWR examples complete!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Go SWR Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_github_user (CFUskV5QFi4KP5ZolXr9gKn3uUFVvyKQ5hGI59zH6DK-nqrYgDbwHrNGIRJVVTeTnKxXUJ1w3KFfF7Bfzbga0A)

Step 2: First call - Cache miss, fetches from GitHub API
Response time: 76.224291ms
Result: [
  {
    "cached_at": {
      "type": "DateTime",
      "value": "2026-11-29T16:32:26+00:00"
    },
    "data": {
      "type": "Object",
      "value": {
        "avatar_url": "https://avatars.githubusercontent.com/u/1024025?v=4",
        "bio": null,
        "blog": "",
        "company": "Linux Foundation",
        "created_at": "2011-09-03T15:26:22Z",
        "email": null,
        "events_url": "https://api.github.com/users/torvalds/events{/privacy}",
        "followers": 333680,
        "followers_url": "https://api.github.com/users/torvalds/followers",
        "following": 0,
        "following_url": "https://api.github.com/users/torvalds/following{/other_user}",
        "gists_url": "https://api.github.com/users/torvalds/gists{/gist_id}",
        "gravatar_id": "",
        "hireable": null,
        "html_url": "https://github.com/torvalds",
        "id": 1024025,
        "location": "Portland, OR",
        "login": "torvalds",
        "name": "Linus Torvalds",
        "node_id": "MDQ6VXNlcjEwMjQwMjU=",
        "organizations_url": "https://api.github.com/users/torvalds/orgs",
        "public_gists": 1,
        "public_repos": 13,
        "received_events_url": "https://api.github.com/users/torvalds/received_events",
        "repos_url": "https://api.github.com/users/torvalds/repos",
        "site_admin": false,
        "starred_url": "https://api.github.com/users/torvalds/starred{/owner}{/repo}",
        "subscriptions_url": "https://api.github.com/users/torvalds/subscriptions",
        "twitter_username": null,
        "type": "User",
        "updated_at": "2026-11-01T20:12:14Z",
        "url": "https://api.github.com/users/torvalds",
        "user_view_type": "public"
      }
    },
    "id": "torvalds"
  }
]
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 879.834µs (+Infx faster!)
✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment script: fetch_product_enriched (1GDnS49tue6s0nzepspHRULWEmx7BRydVMKBApWRtVdPNJJsHOZr9cnaE9GIBSx5XR6m4dnRjaS-3Hn69m7LIw)

Step 4: Call enrichment function - Fetches from API + stores enriched result
Enriched data: [
  {
    "enriched_at": {
      "type": "DateTime",
      "value": "2026-11-29T16:32:26+00:00"
    },
    "enriched_data": {
      "type": "Object",
      "value": {
        "availabilityStatus": "In Stock",
        "brand": "Essence",
        "category": "beauty",
        "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
        "dimensions": {
          "depth": 22.99,
          "height": 13.08,
          "width": 15.14
        },
        "discountPercentage": 10.48,
        "id": 1,
        "images": [
          "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
        ],
        "meta": {
          "barcode": "5784719087687",
          "createdAt": "2025-10-09T14:47:01.588Z",
          "qrCode": "https://cdn.dummyjson.com/public/qr-code.png",
          "updatedAt": "2026-05-23T11:27:41.868Z"
        },
        "minimumOrderQuantity": 48,
        "price": 9.99,
        "rating": 2.56,
        "returnPolicy": "No return policy",
        "reviews": [
          {
            "comment": "Would not recommend!",
            "date": "2025-04-30T09:41:02.053Z",
            "rating": 3,
            "reviewerEmail": "eleanor.collins@x.dummyjson.com",
            "reviewerName": "Eleanor Collins"
          },
          {
            "comment": "Very satisfied!",
            "date": "2025-04-30T09:41:02.053Z",
            "rating": 4,
            "reviewerEmail": "lucas.gordon@x.dummyjson.com",
            "reviewerName": "Lucas Gordon"
          },
          {
            "comment": "Highly impressed!",
            "date": "2025-04-30T09:41:02.053Z",
            "rating": 5,
            "reviewerEmail": "eleanor.collins@x.dummyjson.com",
            "reviewerName": "Eleanor Collins"
          }
        ],
        "shippingInformation": "Ships in 3-5 business days",
        "sku": "BEA-ESS-ESS-001",
        "stock": 99,
        "tags": [
          "beauty",
          "mascara"
        ],
        "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
        "title": "Essence Mascara Lash Princess",
        "warrantyInformation": "1 week warranty",
        "weight": 4
      }
    },
    "id": "1"
  }
]
✓ Data fetched, enriched, and cached atomically

=== Why This Is Powerful ===
✓ No separate cache layer (Redis, Memcached) needed
✓ No manual cache invalidation (TTL handles it)
✓ No separate edge infrastructure (ekoDB IS the edge)
✓ Atomic operations (function executes as transaction)
✓ With multi-node + ripples: Auto-sync across all nodes
✓ Sub-millisecond cache hits from internal storage
✓ One service instead of many (cache + API gateway + database)

=== Real-World Use Cases ===
1. API Gateway Pattern:
   - Client → ekoDB Function → Check cache → Call microservices → Merge → Cache

2. Database Federation:
   - Query multiple DBs (Postgres, MongoDB) + external APIs
   - Merge results in one function call

3. IoT Data Enrichment:
   - Sensor data + weather API + location API
   - Enrich and cache in one atomic operation

4. E-commerce Product Pages:
   - Product info + reviews + inventory + pricing
   - All from different sources, cached together

✓ Example complete - Your database IS your edge!

✅ Go SWR examples complete!
🛠️  Building client library...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
✅ Client build complete!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Rust SWR Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
   Compiling ekodb-examples v0.1.0 (ekoDB/ekodb-client/examples/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.39s
     Running `target/debug/examples/swr_pattern`
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR script: fetch_github_user (mpn3PrarMX0zbOteZUh_0_zA2tvOC9J9InHVgtgiYg_9AzakoXMO6-zfG6BVVjKUDRGH-2qeZYSQmRZJNoVpQA)

Step 2: First call - Cache miss, fetches from GitHub API
Response time: 88ms
Result: {
  "data": {
    "value": {
      "public_repos": 13,
      "events_url": "https://api.github.com/users/torvalds/events{/privacy}",
      "company": "Linux Foundation",
      "email": null,
      "following_url": "https://api.github.com/users/torvalds/following{/other_user}",
      "html_url": "https://github.com/torvalds",
      "type": "User",
      "twitter_username": null,
      "repos_url": "https://api.github.com/users/torvalds/repos",
      "bio": null,
      "user_view_type": "public",
      "name": "Linus Torvalds",
      "login": "torvalds",
      "location": "Portland, OR",
      "url": "https://api.github.com/users/torvalds",
      "updated_at": "2026-11-01T20:12:14Z",
      "avatar_url": "https://avatars.githubusercontent.com/u/1024025?v=4",
      "gists_url": "https://api.github.com/users/torvalds/gists{/gist_id}",
      "followers": 333680,
      "node_id": "MDQ6VXNlcjEwMjQwMjU=",
      "blog": "",
      "id": 1024025,
      "following": 0,
      "organizations_url": "https://api.github.com/users/torvalds/orgs",
      "site_admin": false,
      "followers_url": "https://api.github.com/users/torvalds/followers",
      "gravatar_id": "",
      "public_gists": 1,
      "received_events_url": "https://api.github.com/users/torvalds/received_events",
      "starred_url": "https://api.github.com/users/torvalds/starred{/owner}{/repo}",
      "hireable": null,
      "subscriptions_url": "https://api.github.com/users/torvalds/subscriptions",
      "created_at": "2011-09-03T15:26:22Z"
    },
    "type": "Object"
  }
}
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 10ms (8.8x faster!)
✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment script: fetch_product_enriched (dXx-FXfVDg8m8cu_vhKlLUzVDgLHiisuVoBASbytm-lMAN9asgBAiXmkRonkfaCUyWe_MGmJA5T4N3tikKw-1w)

Step 4: Call enrichment function - Fetches from API + stores enriched result
Enriched data: {
  "enriched_data": {
    "type": "Object",
    "value": {
      "price": 9.99,
      "rating": 2.56,
      "shippingInformation": "Ships in 3-5 business days",
      "id": 1,
      "returnPolicy": "No return policy",
      "warrantyInformation": "1 week warranty",
      "weight": 4,
      "sku": "BEA-ESS-ESS-001",
      "reviews": [
        {
          "comment": "Would not recommend!",
          "rating": 3,
          "date": "2025-04-30T09:41:02.053Z",
          "reviewerEmail": "eleanor.collins@x.dummyjson.com",
          "reviewerName": "Eleanor Collins"
        },
        {
          "date": "2025-04-30T09:41:02.053Z",
          "reviewerEmail": "lucas.gordon@x.dummyjson.com",
          "comment": "Very satisfied!",
          "reviewerName": "Lucas Gordon",
          "rating": 4
        },
        {
          "reviewerEmail": "eleanor.collins@x.dummyjson.com",
          "reviewerName": "Eleanor Collins",
          "date": "2025-04-30T09:41:02.053Z",
          "comment": "Highly impressed!",
          "rating": 5
        }
      ],
      "brand": "Essence",
      "meta": {
        "createdAt": "2025-10-09T14:47:01.588Z",
        "updatedAt": "2026-05-23T11:27:41.868Z",
        "barcode": "5784719087687",
        "qrCode": "https://cdn.dummyjson.com/public/qr-code.png"
      },
      "stock": 99,
      "dimensions": {
        "width": 15.14,
        "height": 13.08,
        "depth": 22.99
      },
      "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
      "minimumOrderQuantity": 48,
      "category": "beauty",
      "tags": [
        "beauty",
        "mascara"
      ],
      "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
      "availabilityStatus": "In Stock",
      "title": "Essence Mascara Lash Princess",
      "images": [
        "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
      ],
      "discountPercentage": 10.48
    }
  }
}
✓ Data fetched, enriched, and cached atomically

=== Why This Is Powerful ===
✓ No separate cache layer (Redis, Memcached) needed
✓ No manual cache invalidation (TTL handles it)
✓ No separate edge infrastructure (ekoDB IS the edge)
✓ Atomic operations (function executes as transaction)
✓ With multi-node + ripples: Auto-sync across all nodes
✓ Sub-millisecond cache hits from internal storage
✓ One service instead of many (cache + API gateway + database)

=== Real-World Use Cases ===
1. API Gateway Pattern:
   - Client → ekoDB Function → Check cache → Call microservices → Merge → Cache

2. Database Federation:
   - Query multiple DBs (Postgres, MongoDB) + external APIs
   - Merge results in one function call

3. IoT Data Enrichment:
   - Sensor data + weather API + location API
   - Enrich and cache in one atomic operation

4. E-commerce Product Pages:
   - Product info + reviews + inventory + pricing
   - All from different sources, cached together

✓ Example complete - Your database IS your edge!

✅ Rust SWR examples complete!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Kotlin SWR Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
=== ekoDB SWR (Stale-While-Revalidate) Pattern ===

Step 1: Create SWR function that acts as edge cache
✓ Created SWR function: swr_fetch_github_user_kt_1795969954319 (hsfgzdYxmiyGnKJ5eQ5pg_Pue40M4rvcVctoz5tKDnpRWvCQZX10nB6FIKnZpgKYPXn8FntnQfjdVQwW1bCYSA)

Step 2: First call - Cache miss, fetches from GitHub API
Response time: 79ms
Result: [{"id":"torvalds","cached_at":{"type":"String","value":"1795969954329"},"data":{"value":{"received_events_url":"https://api.github.com/users/torvalds/received_events","twitter_username":null,"subscriptions_url":"https://api.github.com/users/torvalds/subscriptions","type":"User","updated_at":"2026-11-01T20:12:14Z","name":"Linus Torvalds","organizations_url":"https://api.github.com/users/torvalds/orgs","email":null,"followers":333680,"events_url":"https://api.github.com/users/torvalds/events{/privacy}","hireable":null,"id":1024025,"site_admin":false,"starred_url":"https://api.github.com/users/torvalds/starred{/owner}{/repo}","bio":null,"gravatar_id":"","repos_url":"https://api.github.com/users/torvalds/repos","company":"Linux Foundation","gists_url":"https://api.github.com/users/torvalds/gists{/gist_id}","html_url":"https://github.com/torvalds","location":"Portland, OR","user_view_type":"public","public_gists":1,"created_at":"2011-09-03T15:26:22Z","followers_url":"https://api.github.com/users/torvalds/followers","public_repos":13,"node_id":"MDQ6VXNlcjEwMjQwMjU=","following_url":"https://api.github.com/users/torvalds/following{/other_user}","avatar_url":"https://avatars.githubusercontent.com/u/1024025?v=4","url":"https://api.github.com/users/torvalds","following":0,"login":"torvalds","blog":""},"type":"Object"}}]
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 4ms
Cache hit was 19.8x faster!

✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment function: swr_fetch_product_kt_1795969954319 (UMOxK9c17WeLXsM68BLHvsFKtEDAsq7V6gZgJbIhGHUYjr9Zmp8hvZ1Zc5Gk2cA9snsXmo-oHMuB6gxGKZvE8w)

Step 4: Call enrichment function - Fetches from API + stores enriched result
Enriched data: [{"enriched_data":{"value":{"discountPercentage":10.48,"availabilityStatus":"In Stock","description":"The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.","returnPolicy":"No return policy","id":1,"minimumOrderQuantity":48,"title":"Essence Mascara Lash Princess","rating":2.56,"price":9.99,"reviews":[{"rating":3,"comment":"Would not recommend!","date":"2025-04-30T09:41:02.053Z","reviewerEmail":"eleanor.collins@x.dummyjson.com","reviewerName":"Eleanor Collins"},{"reviewerName":"Lucas Gordon","reviewerEmail":"lucas.gordon@x.dummyjson.com","rating":4,"date":"2025-04-30T09:41:02.053Z","comment":"Very satisfied!"},{"comment":"Highly impressed!","date":"2025-04-30T09:41:02.053Z","rating":5,"reviewerEmail":"eleanor.collins@x.dummyjson.com","reviewerName":"Eleanor Collins"}],"sku":"BEA-ESS-ESS-001","shippingInformation":"Ships in 3-5 business days","meta":{"qrCode":"https://cdn.dummyjson.com/public/qr-code.png","barcode":"5784719087687","createdAt":"2025-10-09T14:47:01.588Z","updatedAt":"2026-05-23T11:27:41.868Z"},"brand":"Essence","thumbnail":"https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp","warrantyInformation":"1 week warranty","category":"beauty","images":["https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"],"tags":["beauty","mascara"],"dimensions":{"depth":22.99,"height":13.08,"width":15.14},"weight":4,"stock":99},"type":"Object"},"id":"1","enriched_at":{"type":"String","value":"1795969954529"}}]
✓ Data fetched, enriched, and cached atomically

=== Why This Is Powerful ===
✓ No separate cache layer (Redis, Memcached) needed
✓ No manual cache invalidation (TTL handles it)
✓ No separate edge infrastructure (ekoDB IS the edge)
✓ Atomic operations (function executes as transaction)
✓ With multi-node + ripples: Auto-sync across all nodes
✓ Sub-millisecond cache hits from internal storage
✓ One service instead of many (cache + API gateway + database)

=== Real-World Use Cases ===
1. API Gateway Pattern:
   - Client → ekoDB Function → Check cache → Call microservices → Merge → Cache

2. Database Federation:
   - Query multiple DBs (Postgres, MongoDB) + external APIs
   - Merge results in one function call

3. IoT Data Enrichment:
   - Sensor data + weather API + location API
   - Enrich and cache in one atomic operation

4. E-commerce Product Pages:
   - Product info + reviews + inventory + pricing
   - All from different sources, cached together

✓ Example complete - Your database IS your edge!


BUILD SUCCESSFUL in 6s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
✅ Kotlin SWR examples complete!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
✅ All SWR Examples Complete!
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

What you just saw - ekoDB as Edge Cache:
  ✓ FindById → Check cache
  ✓ If/Else → Conditional execution
  ✓ HttpRequest → External API calls
  ✓ Insert with TTL → Auto-expiring cache
  ✓ Sub-millisecond cache hits
  ✓ No Redis, no CDN, no cache invalidation logic needed

Your DATABASE is your EDGE! 🚀


━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
🔗 Testing Function Composition Examples
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

🛠️  Building client library...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
✅ Client build complete!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Rust Function Composition Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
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
   ⏱️  Duration: 72.421833ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "website": "hildegard.org",
      "email": "Sincere@april.biz",
      "id": 1,
      "name": "Leanne Graham",
      "company": {
        "catc...

Second call (cache hit - from cache):
   ⏱️  Duration: 4.776667ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "company": {
        "name": "Romaguera-Crona",
        "catchPhrase": "Multi-layered client-server neural-net",
        "bs": "harness real-t...
   🚀 Cache speedup: 15.2x faster!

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
✅ Rust function composition examples complete!
📦 Building TypeScript client library...

> @ekodb/ekodb-client@0.35.0 prepare
> npm run build


> @ekodb/ekodb-client@0.35.0 build
> tsc


up to date, audited 44 packages in 718ms

12 packages are looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

> @ekodb/ekodb-client@0.35.0 build
> tsc

✅ TypeScript client built!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running TypeScript Function Composition Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user
✅ Saved composed function: get_user_wrapper (calls fetch_user + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"value":"User 1","type":"String"}
   Department: {"value":"engineering","type":"String"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user (uses KV)
✅ Saved SWR function using composition: swr_user

First call (cache miss - will fetch from API):
   ⏱️  Duration: 58ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "name": "Leanne Graham",
      "username": "Bret",
      "email": "Sincere@april.biz",
      "company": {
        "name": "Romaguera-Crona",
 ...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "name": "Leanne Graham",
      "username": "Bret",
      "email": "Sincere@april.biz",
      "company": {
        "name": "Romaguera-Crona",
        "catchPhrase": ...
   🚀 Cache speedup: 58.0x faster!

📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user
✅ Level 2 function: fetch_slim_user (calls validate_user)
✅ Level 3 function: get_verified_user (calls fetch_slim_user)

📊 Result from 3-level nested composition:
   Records: 1
   Name: User 1
   Department: engineering

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow


✅ All composition examples completed!
✅ TypeScript function composition examples complete!
🐍 Building Python client package...
🔧 Ensuring maturin is available in .venv...
🔨 Building wheel...
🍹 Building a mixed python/rust project
🐍 Found CPython 3.15 at /Users/tek/.local/bin/python3
🔗 Found pyo3 bindings with abi3-py3.8 support
💻 Using `MACOSX_DEPLOYMENT_TARGET=11.0` for aarch64-apple-darwin by default
    Finished `release` profile [optimized] target(s) in 0.09s
📦 Built wheel for abi3 Python ≥ 3.8 to ekoDB/ekodb-client/ekodb-client-py/target/wheels/ekodb_client-0.35.0-cp38-abi3-macosx_11_0_arm64.whl
📦 Installing Python wheel into .venv...
Processing ./ekodb-client-py/target/wheels/ekodb_client-0.35.0-cp38-abi3-macosx_11_0_arm64.whl
Installing collected packages: ekodb-client
  Attempting uninstall: ekodb-client
    Found existing installation: ekodb_client 0.35.0
    Uninstalling ekodb_client-0.35.0:
      Successfully uninstalled ekodb_client-0.35.0
Successfully installed ekodb-client-0.35.0
🧪 Ensuring test dependencies (pytest) in .venv...
✅ Python client package built and installed!
📦 Ensuring Python example dependencies in .venv...

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Python Function Composition Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user_py
✅ Saved composed function: get_user_wrapper_py (calls fetch_user_py + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"type": "String", "value": "User 1"}
   Department: {"type": "String", "value": "engineering"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user_py (uses KV)
✅ Saved SWR function using composition: swr_user_py

First call (cache miss - will fetch from API):
   ⏱️  Duration: 58.4ms
   📊 Records: 1
   📦 Data: {
      "value": {
            "type": "Object",
            "value": {
                  "address": {
                        "city": "Gwenborough",
                        "geo": {
                 ...

Second call (cache hit - from cache):
   ⏱️  Duration: 1.4ms
   📊 Records: 1
   📦 Data: {
      "value": {
            "type": "Object",
            "value": {
                  "address": {
                        "city": "Gwenborough",
                        "geo": {
                 ...
   🚀 Cache speedup: 42.8x faster!

📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user_py
✅ Level 2 function: fetch_slim_user_py (calls validate_user_py)
✅ Level 3 function: get_verified_user_py (calls fetch_slim_user_py)

📊 Result from 3-level nested composition:
   Records: 1
   Name: User 1
   Department: engineering

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow


✅ Cleanup complete
✅ All composition examples completed!
✅ Python function composition examples complete!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running Go Function Composition Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user
✅ Saved composed function: get_user_wrapper (calls fetch_user + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"type":"String","value":"User 1"}
   Department: {"type":"String","value":"engineering"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user (uses KV)
✅ Saved SWR function using composition: swr_user

First call (cache miss - will fetch from API):
   ⏱️  Duration: 71.966166ms
   📊 Records: 1
   📦 Data: {
        "value": {
          "type": "Object",
          "value": {
            "address": {
              "city": "Gwenborough",
              "geo": {
                "lat": "-37.3159",
          ...

Second call (cache hit - from cache):
   ⏱️  Duration: 750µs
   📊 Records: 1
   📦 Data: {
        "value": {
          "type": "Object",
          "value": {
            "address": {
              "city": "Gwenborough",
              "geo": {
                "lat": "-37.3159",
          ...
📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user
✅ Level 2 function: fetch_slim_user (calls validate_user)
✅ Level 3 function: get_verified_user (calls fetch_slim_user)

📊 Result from 3-level nested composition:
   Records: 1
   Name: {"type":"String","value":"User 1"}
   Department: {"type":"String","value":"engineering"}

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow


✅ All composition examples completed!
✅ Go function composition examples complete!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Running JavaScript Function Composition Examples...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
=== ekoDB Function Composition Examples ===

📋 Setting up test data...

✅ Test data ready

📝 Example 1: Basic Function Composition

Building reusable functions that call each other...

✅ Saved reusable function: fetch_user
✅ Saved composed function: get_user_wrapper (calls fetch_user + projects fields)

📊 Result from composed function:
   Records: 1
   Name: {"value":"User 1","type":"String"}
   Department: {"value":"engineering","type":"String"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user (uses KV)
✅ Saved SWR function using composition: swr_user

First call (cache miss - will fetch from API):
   ⏱️  Duration: 65ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "username": "Bret",
      "phone": "1-770-736-8031 x56442",
      "address": {
        "street": "Kulas Light",
        "geo": {
          "lng": "81.1496",
       ...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "username": "Bret",
      "phone": "1-770-736-8031 x56442",
      "address": {
        "street": "Kulas Light",
        "geo": {
          "ln...
   🚀 Cache speedup: 65.0x faster!

📝 Example 3: Multi-Level Function Composition

Building complex workflows from small, reusable pieces...

✅ Level 1 function: validate_user
✅ Level 2 function: fetch_slim_user (calls validate_user)
✅ Level 3 function: get_verified_user (calls fetch_slim_user)

📊 Result from 3-level nested composition:
   Records: 1
   Name: User 1
   Department: engineering

🎯 Key Benefit: Each function is independently testable and reusable!
   - validate_user: Used in 100 different workflows
   - fetch_slim_user: Used in 50 workflows
   - get_verified_user: Specific workflow


✅ All composition examples completed!
✅ JavaScript function composition examples complete!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
✅ All Function Composition Examples Complete!
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

What you just saw - CallFunction composability:
  ✓ Reusable Function building blocks
  ✓ Functions calling other Functions
  ✓ Clean SWR patterns via composition
  ✓ Multi-level nesting (arbitrary depth)
  ✓ No code duplication
  ✓ Single source of truth

Build complex workflows from simple pieces! 🚀


━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
📡 WebSocket Subscription Tests
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

These tests verify real-time WebSocket subscriptions by:
  1. Authenticating and connecting via WebSocket
  2. Subscribing to a collection
  3. Inserting records via REST to trigger notifications
  4. Verifying MutationNotification push messages arrive
  5. Unsubscribing and cleaning up

🛠️  Building client library...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.11s
✅ Client build complete!

🦀 Rust WebSocket Subscription Test...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
     Running `target/debug/examples/client_websocket_subscribe`
✓ Authentication successful

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_rs' ===
✓ Subscribed (subscription_id: sub_0555d15e0673468490a731c946bf3b2b)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: UBj6qdlgdfI5s614Pa-oEqRvnuyRCrWBg54Vo77Z1QF9WyQbxXj4R0NwHDORU1EeIKqb72dt4hR4MB7Hp9SzTw

  📡 Notification received:
     Event:      "insert"
     Collection: "ws_subscribe_example_rs"
     Record IDs: ["UBj6qdlgdfI5s614Pa-oEqRvnuyRCrWBg54Vo77Z1QF9WyQbxXj4R0NwHDORU1EeIKqb72dt4hR4MB7Hp9SzTw"]
     Timestamp:  "2026-11-29T16:32:42.865424+00:00"

Inserting record 2...
✓ Inserted: 7RBHg1tfx_s0tUjR-DqCvQAtTx5q-b2pypEiqZu7wnfLbTWwwuNUvQZTOyFjr1sZICbJbDs9qN8YQv_Kmx0Kdw

  📡 Notification received:
     Event:      "insert"
     Record IDs: ["7RBHg1tfx_s0tUjR-DqCvQAtTx5q-b2pypEiqZu7wnfLbTWwwuNUvQZTOyFjr1sZICbJbDs9qN8YQv_Kmx0Kdw"]

=== Unsubscribing ===
✓ Unsubscribed

=== Cleanup ===
✓ Deleted collection 'ws_subscribe_example_rs'

✓ WebSocket subscription example completed successfully
✅ Rust subscription test complete!

🔷 Go WebSocket Subscription Test...
=== WebSocket Subscription Example (Go) ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_go' ===
✓ Subscribed (subscription_id: sub_4b80897ecefd40e89d050249add7db12)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: kF_vhcfqqSeGwy5dhO5b2J_x_w60rPZB6u73znxoTK21UManrwoQmkDxjHM69BaVbW1LMXq2-AP15VDHKHszMg

  📡 Notification received:
     Event:      insert
     Collection: ws_subscribe_example_go
     Record IDs: [kF_vhcfqqSeGwy5dhO5b2J_x_w60rPZB6u73znxoTK21UManrwoQmkDxjHM69BaVbW1LMXq2-AP15VDHKHszMg]
     Timestamp:  2026-11-29T16:32:43.027820+00:00

Inserting record 2...
✓ Inserted: fYmGQALtxxsfZ4F2lutnuL7AzSVJaWywyHtWbs7uL1L4Tkl5_b0778D31gpMm4MHLmtTK0pr2BOob2l6Hq0AhQ

  📡 Notification received:
     Event:      insert
     Record IDs: [fYmGQALtxxsfZ4F2lutnuL7AzSVJaWywyHtWbs7uL1L4Tkl5_b0778D31gpMm4MHLmtTK0pr2BOob2l6Hq0AhQ]

=== Unsubscribing ===
✓ Unsubscribed

✓ WebSocket subscription example completed successfully
✅ Go subscription test complete!
📦 Ensuring Python example dependencies in .venv...

🐍 Python WebSocket Subscription Test...
=== WebSocket Subscription Example (Python) ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_py' ===
✓ Subscribed (subscription_id: sub_9afe4665c814481aa90b1315f3b1daab)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: Uw9Jn_9rHc8aPxaYTAxiwmk0VbrQa1U-Rf65Gte_LRD0W3T6WdhiG4xQLPvPozgnS72I843OyqBT7DJOGsXe_w

  📡 Notification received:
     Event:      insert
     Collection: ws_subscribe_example_py
     Record IDs: Uw9Jn_9rHc8aPxaYTAxiwmk0VbrQa1U-Rf65Gte_LRD0W3T6WdhiG4xQLPvPozgnS72I843OyqBT7DJOGsXe_w
     Timestamp:  2026-11-29T16:32:43.575937+00:00

Inserting record 2...
✓ Inserted: hYA1o1PxdPyQ2sHtXCOJtPWfJ5e6oH41GQr2ypDYJS2fk5iikH2ZtGQBq3oo0sUPv3BN-wALr5uwRx4E-fOJag

  📡 Notification received:
     Event:      insert
     Record IDs: hYA1o1PxdPyQ2sHtXCOJtPWfJ5e6oH41GQr2ypDYJS2fk5iikH2ZtGQBq3oo0sUPv3BN-wALr5uwRx4E-fOJag

=== Unsubscribing ===
✓ Unsubscribed: {'collection': 'ws_subscribe_example_py', 'found': True, 'unsubscribed': True}

=== Cleanup ===
✓ Deleted collection 'ws_subscribe_example_py'

✓ WebSocket subscription example completed successfully
✅ Python subscription test complete!
📦 Building TypeScript client library...

> @ekodb/ekodb-client@0.35.0 prepare
> npm run build


> @ekodb/ekodb-client@0.35.0 build
> tsc


up to date, audited 44 packages in 709ms

12 packages are looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

> @ekodb/ekodb-client@0.35.0 build
> tsc

✅ TypeScript client built!

📘 TypeScript WebSocket Subscription Test...
=== WebSocket Subscription Example ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_ts' ===
✓ Subscribed (subscription_id: sub_ba1dc3ad51274dd6b9d2c79056eea8b2)

=== Performing mutations to trigger notifications ===
Inserting a record...
✓ Inserted record: VvUCoONz77a0WoGRyM_TULBvCPOmLa1sfhVjVQsiGodgSGg63IQszripMAAJohJADcA9FP6OvM6bEkxkOdXBDw
  📡 Notification received for VvUCoONz77a0WoGRyM_TULBvCPOmLa1sfhVjVQsiGodgSGg63IQszripMAAJohJADcA9FP6OvM6bEkxkOdXBDw

Inserting another record...
✓ Inserted record: xSqa6R1eD00K7udhNOqP4gyW0v3QFvk4OTp0EugZ1qG0JtZ7d2XF8vyZBEWgloZTjWKUgT-tYK8oNx42oBmmkQ
  📡 Notification received for xSqa6R1eD00K7udhNOqP4gyW0v3QFvk4OTp0EugZ1qG0JtZ7d2XF8vyZBEWgloZTjWKUgT-tYK8oNx42oBmmkQ

=== Unsubscribing ===
✓ Unsubscribed: {"collection":"ws_subscribe_example_ts","found":true,"unsubscribed":true}

✓ WebSocket subscription example completed successfully
✓ Deleted collection 'ws_subscribe_example_ts'
✅ TypeScript subscription test complete!

🟣 Kotlin WebSocket Subscription Test...
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build
> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED
> Task :processResources NO-SOURCE
> Task :compileKotlin
> Task :compileJava NO-SOURCE
> Task :classes UP-TO-DATE

> Task :run
=== WebSocket Subscription Example (Kotlin) ===

SLF4J(W): No SLF4J providers were found.
SLF4J(W): Defaulting to no-operation (NOP) logger implementation
SLF4J(W): See https://www.slf4j.org/codes.html#noProviders for further details.
✓ Authentication successful

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_kt' ===
✓ Subscribed (subscription_id: sub_cd41ed6a652d4c508a24e557d841ed51)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: "2Yx9EF02JfrEJ_dked-rW7j4rPMihDYmJyRdOF_hpW1fjhrW0rm1gjKLEv0Uatpbe8AuHQqBHhdcKH_jGQWa4Q"

  📡 Notification received:
     Event:      "insert"
     Collection: "ws_subscribe_example_kt"
     Record IDs: ["2Yx9EF02JfrEJ_dked-rW7j4rPMihDYmJyRdOF_hpW1fjhrW0rm1gjKLEv0Uatpbe8AuHQqBHhdcKH_jGQWa4Q"]
     Timestamp:  "2026-11-29T16:32:50.676422+00:00"

Inserting record 2...
✓ Inserted: "qwI-pLHSx3DRmfU-hNhVDLW0Tef01JqjKw8oEi_h4VFC3Q6x6aW_jhL-ucTZqVD_ZgWvFNXp015__l9RHH5M5g"

  📡 Notification received:
     Event:      "insert"
     Record IDs: ["qwI-pLHSx3DRmfU-hNhVDLW0Tef01JqjKw8oEi_h4VFC3Q6x6aW_jhL-ucTZqVD_ZgWvFNXp015__l9RHH5M5g"]

=== Unsubscribing ===
✓ Unsubscribed: {"payload":{"data":{"collection":"ws_subscribe_example_kt","found":true,"unsubscribed":true}},"type":"Success"}

✓ WebSocket subscription example completed successfully
✓ Deleted collection 'ws_subscribe_example_kt'

BUILD SUCCESSFUL in 6s
2 actionable tasks: 2 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.9.2/userguide/configuration_cache_enabling.html
✅ Kotlin subscription test complete!

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
✅ All WebSocket Subscription Tests Passed!
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
