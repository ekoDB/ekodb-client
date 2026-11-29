make test-examples-javascript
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
