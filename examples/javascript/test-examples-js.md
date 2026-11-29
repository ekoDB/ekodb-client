make test-examples-javascript
🧪 Running JavaScript examples (direct HTTP/WebSocket)...

added 1 package, removed 1 package, and audited 9 packages in 441ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.34.0 (prepare: npm run build)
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
  id: 'FP8JxMmfkhpMoIY2dGucKvJdXagnL2hKz9Mxyn4WOLx_G_Mkdn9MNQfNYnL_dwkS2FOP0U3TCHTqai1nVpCaQQ'
}

=== Find by ID ===
Found: {
  id: 'FP8JxMmfkhpMoIY2dGucKvJdXagnL2hKz9Mxyn4WOLx_G_Mkdn9MNQfNYnL_dwkS2FOP0U3TCHTqai1nVpCaQQ',
  name: { value: 'Test Record', type: 'String' },
  active: { value: true, type: 'Boolean' },
  value: { type: 'Integer', value: 42 }
}

=== Find with Query ===
Found documents: [
  {
    id: 'FP8JxMmfkhpMoIY2dGucKvJdXagnL2hKz9Mxyn4WOLx_G_Mkdn9MNQfNYnL_dwkS2FOP0U3TCHTqai1nVpCaQQ',
    value: { type: 'Integer', value: 42 },
    name: { type: 'String', value: 'Test Record' },
    active: { value: true, type: 'Boolean' }
  }
]

=== Update Document ===
Updated: {
  id: 'FP8JxMmfkhpMoIY2dGucKvJdXagnL2hKz9Mxyn4WOLx_G_Mkdn9MNQfNYnL_dwkS2FOP0U3TCHTqai1nVpCaQQ',
  name: { type: 'String', value: 'Updated Record' },
  active: { type: 'Boolean', value: true },
  value: { type: 'Integer', value: 100 }
}

=== Delete Document ===
Deleted document

✓ All CRUD operations completed successfully
✓ simple_crud.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/simple_websocket.js ===
=== Simple WebSocket Operations (Direct API) ===

✓ Authentication successful

=== Inserting Test Data ===
✓ Inserted test record: gpnYxqjospdGUxydSLH7uuSTSPSWn-gmqC1sSkuWDzFPE_-gSRE9LKlr8DD6bgHjjl3bJJrvlyFEc1FMw6TtNw

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
Response: {
  "type": "Success",
  "payload": {
    "data": [
      {
        "active": {
          "value": true,
          "type": "Boolean"
        },
        "value": {
          "value": 42,
          "type": "Integer"
        },
        "name": {
          "value": "WebSocket Test Record",
          "type": "String"
        },
        "id": "gpnYxqjospdGUxydSLH7uuSTSPSWn-gmqC1sSkuWDzFPE_-gSRE9LKlr8DD6bgHjjl3bJJrvlyFEc1FMw6TtNw"
      }
    ]
  },
  "messageId": "1795925588010"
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

✅ Function saved: usOq4i3gYn1t_1lIhNegAhb8DG33Cha807Suz-A1vTHDZikKFJxHFw_fG3M9DSn1eSQwVo43_KWh7NvGF0cTrA
📊 Found 5 active users

📝 Example 2: Parameterized Pagination with Limit/Skip

✅ Function saved: I0ohRd8w5B0ocsdNQBhIxFJ8S4f6-_CMi3Uzc0AYXIaDIsJEvgxVAbOAzWFhoQrGdDuKqLhmHyoafbW_c9SvkA
📊 Page 1: Found 3 users (limit=3, skip=0)
📊 Page 2: Found 2 users (limit=3, skip=3)

📝 Example 3: Multi-Stage Pipeline (Query → Group → Calculate)

✅ Function saved: Ppm2G20j51PCXSWln_Ka9L3vBtdtot5kVkpSHPuvb6KB9qoOb1U3aB1bBmpI35Fz24b8y1RqWnAckWrce6iBrQ
📊 Pipeline Results: Filtered (age>20) → Grouped by status → 2 groups
   {"count":{"type":"Integer","value":5},"status":{"type":"String","value":"inactive"},"avg_score":{"value":50,"type":"Float"},"max_score":{"value":90,"type":"Integer"}}
   {"count":{"type":"Integer","value":5},"status":{"type":"String","value":"active"},"max_score":{"value":100,"type":"Integer"},"avg_score":{"value":60,"type":"Float"}}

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
Retrieved value: { type: 'Object', value: { userId: 123, username: 'john_doe' } }

=== Set Multiple Keys ===
✓ Set 3 keys

=== Get Multiple Keys ===
cache:product:1: { type: 'Object', value: { name: 'Product 1', price: 29.99 } }
cache:product:2: {
  value: { price: 39.989999999999995, name: 'Product 2' },
  type: 'Object'
}
cache:product:3: {
  value: { name: 'Product 3', price: 49.989999999999995 },
  type: 'Object'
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
Collection created with first record: K5wLZaIjrmJ1EGPn38O3fNx7YtvOj6yMMB26Rda3PJ-dPhXmyeFRgSkQyr6HwDYI5wg-Y5etVFdMRICfeoPLOA

=== List Collections ===
Total collections: 22
Sample collections: [
  'schema_products_client_go',
  'schema_employees_client_ts',
  'schedules__ek0_testing',
  'schema_products_client_ts',
  'functions__ek0_testing'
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
Created Alice: $1000 - ID: wPI7IHpDTJMkYlh6a7vV6h0wGprpigMZ93xTsKHcp2C-VX-GkHHpzkFQmrBm2sz1goU5cLj6RLmXy-xO9OQJSA
Created Bob: $500 - ID: 3-1KbJCWpH35ngc7SLlKv9rYV2M-bg_99rrEatory4YctLWPavIb8RjPQwPH_LOWYJyAofyr86RefhMFpvWejg

=== Example 1: Begin Transaction ===
Transaction ID: e47337ac-fe4d-44d9-b37a-9301799068f2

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
New transaction: fe449354-1139-4672-80c6-50d02285c091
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
   ✅ Function saved: jLtcuZzSutdtlJxzHaEPgG3ByVlk09gyCoV8zq-mps6PlQIEMeTXvLh7PnXDtIsLrK9uHAPqfbmrgFRRYt-muQ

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
   ✅ Function saved: 1vZ3k_uPJu3UGlpQx_eTSggS3FCYrC_mw_aKBlphqbk47oZrQ_sztk3NDLwYL8RhhIMvokHFEvZPSQtshftYBA

2️⃣ Calling Function (Query + Update + Verify)...
   ✅ Function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Status updated to: {"type":"String","value":"active"}
   📋 Name: {"value":"Alice Smith","type":"String"}

============================================================
📝 Function 3: Query + Update Credits + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: LR1uGbcwFUbUcw9XrhVZoN-kb2w0MEYKK1WWEjWqs9C4yQ7LGjYKb2QRmf9CaOw3iFoXZetMB3M5TcuEQz7Xzw

2️⃣ Calling Function (Query + Update Credits + Verify)...
   ✅ Function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Credits updated to: {"value":100,"type":"Integer"}
   📋 Status: {"value":"active","type":"String"}
   📋 Name: {"type":"String","value":"Alice Smith"}

============================================================
📝 Function 4: Query Before Delete + Delete + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: mQmrBn4DjUMEoesqxg1T1jXZPMzMinFhHvRZ4XeqWUqf4jhz41-bA2YuJT9wmiTL9XDUAJ-A6-lkxEUI9X9LeQ

2️⃣ Calling Function (Query + Delete + Verify)...
   ✅ Function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   📊 Before delete: Record existed (verified by first Query)
   ✅ After delete: Record successfully deleted (Query returned 0 records)

============================================================
🧹 Cleanup
============================================================
   ✅ Deleted function: jLtcuZzSutdtlJxzHaEP...
   ✅ Deleted function: 1vZ3k_uPJu3UGlpQx_eT...
   ✅ Deleted function: LR1uGbcwFUbUcw9XrhVZ...
   ✅ Deleted function: mQmrBn4DjUMEoesqxg1T...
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
  Output: Document ID = Fd2H3Pd9ikMbmDxYLGHvgqSicrqURbw5Rjh_Q2rnEgOlx7LgOFR7FxFfinndsz6o6__neDXlCeVrgJrjkZC0zQ
  ✓ PASS: Document inserted

[Step 2] Verify document exists immediately
  Input: findById(Fd2H3Pd9ikMbmDxYLGHvgqSicrqURbw5Rjh_Q2rnEgOlx7LgOFR7FxFfinndsz6o6__neDXlCeVrgJrjkZC0zQ)
  Output: Found document with name = TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Verify document has expired
  Input: findById(Fd2H3Pd9ikMbmDxYLGHvgqSicrqURbw5Rjh_Q2rnEgOlx7LgOFR7FxFfinndsz6o6__neDXlCeVrgJrjkZC0zQ)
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
  Output: Document ID = Betdb2QAEWvLFvbbR4gv5679x0d-8Qeg40y-M9oSTiyIj22FmBNYOMGcsnQq7P2lkSQ86qVlTq2yBUtgOXjFvQ
  ✓ PASS: Document inserted

[Step 2] Query to verify document exists
  Input: findById(Betdb2QAEWvLFvbbR4gv5679x0d-8Qeg40y-M9oSTiyIj22FmBNYOMGcsnQq7P2lkSQ86qVlTq2yBUtgOXjFvQ)
  Output: Found document with name = WS TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Query to verify document has expired
  Input: findById(Betdb2QAEWvLFvbbR4gv5679x0d-8Qeg40y-M9oSTiyIj22FmBNYOMGcsnQq7P2lkSQ86qVlTq2yBUtgOXjFvQ)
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

> @ekodb/ekodb-client@0.34.0 prepare
> npm run build


> @ekodb/ekodb-client@0.34.0 build
> tsc


up to date, audited 44 packages in 608ms

12 packages are looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

> @ekodb/ekodb-client@0.34.0 build
> tsc

✅ TypeScript client built!

added 1 package, removed 1 package, and audited 9 packages in 431ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.34.0 (prepare: npm run build)
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

added 1 package, removed 1 package, and audited 13 packages in 437ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 3 packages have install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.34.0 (prepare: npm run build)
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
✓ Created session: HGEx69p4RcCTeQ5AyJ1If30HBTWwZQgHxkjs6SD5dYyS57cU1fPYe5iO03qYElbSihCGm-7FrpUpVp6YOde5Ag

=== Sending Initial Message ===
✓ Message sent
  Response: There’s one product available: **ekoDB**, described as a high-performance database product, priced at **$99**.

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
✓ Created second session: 6s-haZ6Z3kFhmT36XkYbwPVlodVRagSmKuuqxgCbb2geu9-M_rfenXNjiCuqHGlEo5pUaXRgh4QHOX1vHhqMyg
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
✓ Created session: yLTC90uL_I2ZnfHIB6ojDMiwVX_YwtZj7WBFVpSl9LQUMBQmmnGjgoGglfMy7W9MvqrXHOXjDpvT1w7D8UCoYQ

=== Sending Chat Message ===
Message ID: W1kiKNnp1yqWZzocuT2SeQI_Z8UWQt6ZXF3_J0uVGG7BbOC9Ta46DOj5beXw6l_QR6AWg9RBfr6lzivTnEdrzQ

=== AI Response ===
Available products and prices:

- **ekoDB** — $99
- **ekoDB Pro** — $299
- **ekoDB Cloud** — $499

=== Context Used (3 snippets) ===
  Snippet 1: {
  collection: 'client_chat_basic_js',
  record: {
    price: 299,
    description: 'Enterprise edition product with advanced features',
    id: '63kfx392bTTme3zIUeoIHQIMX4UlxglT3NvYYajW7MyFBlNO3B6-mJxx3L9nHCQKHeSlut0xbh4BeBbHmQgzUQ',
    name: 'ekoDB Pro'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 2: {
  collection: 'client_chat_basic_js',
  record: {
    name: 'ekoDB',
    id: 'fZUqBhU8kF6JqgU2eSoXZdbi5ykvVBRxX_REVdLXOQErrKomGrdBIrLBjf7jku7kSYRfHlCtlP8dwDryKTw9Ww',
    price: 99,
    description: 'A high-performance database product with AI capabilities'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 3: {
  collection: 'client_chat_basic_js',
  record: {
    price: 499,
    id: 'tStFqCbGzfiO1Dnim24kX7P7wBgLJBuWX-V2rXOars982E26s5d1_iRCLdsrELr2CaGXKwCBrNcA1iZsYAIc6Q',
    description: 'Fully managed cloud database service product',
    name: 'ekoDB Cloud'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}

Execution Time: 2994ms

=== Token Usage ===
Prompt tokens: 41810
Completion tokens: 172
Total tokens: 41982

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
✓ Client created

=== List Chat Models ===
Available chat models by provider:
  openai:
    - omni-moderation-latest
    - gpt-5.4-mini
    - gpt-4o-2024-11-20
    - tts-1-hd
    - gpt-realtime-1.5
    - gpt-realtime-2
    - gpt-realtime
    - gpt-5.1
    - gpt-5-search-api
    - gpt-5.5-2026-04-23
    - whisper-1
    - gpt-5-pro
    - gpt-realtime-whisper
    - gpt-5.2-pro
    - gpt-live-1
    - gpt-image-2.6-sunburst
    - gpt-5-nano-2025-08-07
    - gpt-4o-mini-tts-2025-03-20
    - gpt-audio-mini
    - gpt-4o-transcribe
    - gpt-5.2
    - gpt-4o-mini-2024-07-18
    - gpt-4.1-2025-04-14
    - gpt-4.1-mini-2025-04-14
    - gpt-5.4-nano-2026-03-17
    - gpt-image-2.5-flare
    - gpt-6.1-sol
    - gpt-6.2-sol-healthcare
    - gpt-5
    - gpt-4o
    - gpt-4o-mini-transcribe
    - gpt-image-2-2026-04-21
    - gpt-4o-mini-tts-2025-12-15
    - gpt-audio
    - gpt-5.4-nano
    - gpt-5.3-codex
    - gpt-5-search-api-2025-10-14
    - gpt-audio-mini-2025-12-15
    - gpt-transcribe
    - gpt-5-2025-08-07
    - gpt-4o-mini-transcribe-2025-12-15
    - chat-latest
    - gpt-5.5-pro
    - gpt-realtime-translate
    - gpt-audio-2025-08-28
    - gpt-4o-mini-transcribe-2025-03-20
    - gpt-5.4-pro-2026-03-05
    - gpt-5-pro-2025-10-06
    - tts-1-1106
    - gpt-5.5-pro-2026-04-23
    - gpt-5.2-pro-2025-12-11
    - gpt-5.6-sol
    - gpt-6.2-astra
    - gpt-6.2-astra-healthcare
    - tts-1
    - omni-moderation-2024-09-26
    - gpt-realtime-2.1-mini
    - gpt-realtime-2025-08-28
    - gpt-live-transcribe
    - gpt-5-mini
    - gpt-5.4-2026-03-05
    - gpt-5-mini-2025-08-07
    - gpt-5-nano
    - gpt-5.6-luna
    - gpt-image-2.5-sunburst-2026-09-08
    - gpt-image-2.6-flare
    - tts-1-hd-1106
    - gpt-realtime-mini
    - gpt-4o-transcribe-diarize
    - gpt-5.4
    - gpt-audio-1.5
    - gpt-image-1-mini
    - gpt-image-1.5
    - gpt-5.1-2025-11-13
    - text-embedding-3-small
    - gpt-5.6-terra
    - gpt-6-astra
    - gpt-6.1-terra
    - gpt-6.1-sol-healthcare
    - gpt-6.2-sol
    - gpt-5.4-mini-2026-03-17
    - gpt-image-2
    - gpt-5.4-pro
    - gpt-4o-mini-tts
    - gpt-realtime-mini-2025-12-15
    - text-embedding-ada-002
    - gpt-4o-2024-08-06
    - gpt-realtime-2.1
    - o3
    - gpt-4.1
    - text-embedding-3-large
    - gpt-5.5
    - gpt-6-sol
    - gpt-live-1.1
    - o3-2025-04-16
    - gpt-4.1-mini
    - gpt-5.2-2025-12-11
    - chatgpt-image-latest
    - gpt-4o-mini
    - gpt-image-2.5-sunburst
    - gpt-image-2.5-flare-2026-09-08
    - gpt-6-luna
    - gpt-6-astra-healthcare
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
OpenAI models: omni-moderation-latest, gpt-5.4-mini, gpt-4o-2024-11-20, tts-1-hd, gpt-realtime-1.5, gpt-realtime-2, gpt-realtime, gpt-5.1, gpt-5-search-api, gpt-5.5-2026-04-23, whisper-1, gpt-5-pro, gpt-realtime-whisper, gpt-5.2-pro, gpt-live-1, gpt-image-2.6-sunburst, gpt-5-nano-2025-08-07, gpt-4o-mini-tts-2025-03-20, gpt-audio-mini, gpt-4o-transcribe, gpt-5.2, gpt-4o-mini-2024-07-18, gpt-4.1-2025-04-14, gpt-4.1-mini-2025-04-14, gpt-5.4-nano-2026-03-17, gpt-image-2.5-flare, gpt-6.1-sol, gpt-6.2-sol-healthcare, gpt-5, gpt-4o, gpt-4o-mini-transcribe, gpt-image-2-2026-04-21, gpt-4o-mini-tts-2025-12-15, gpt-audio, gpt-5.4-nano, gpt-5.3-codex, gpt-5-search-api-2025-10-14, gpt-audio-mini-2025-12-15, gpt-transcribe, gpt-5-2025-08-07, gpt-4o-mini-transcribe-2025-12-15, chat-latest, gpt-5.5-pro, gpt-realtime-translate, gpt-audio-2025-08-28, gpt-4o-mini-transcribe-2025-03-20, gpt-5.4-pro-2026-03-05, gpt-5-pro-2025-10-06, tts-1-1106, gpt-5.5-pro-2026-04-23, gpt-5.2-pro-2025-12-11, gpt-5.6-sol, gpt-6.2-astra, gpt-6.2-astra-healthcare, tts-1, omni-moderation-2024-09-26, gpt-realtime-2.1-mini, gpt-realtime-2025-08-28, gpt-live-transcribe, gpt-5-mini, gpt-5.4-2026-03-05, gpt-5-mini-2025-08-07, gpt-5-nano, gpt-5.6-luna, gpt-image-2.5-sunburst-2026-09-08, gpt-image-2.6-flare, tts-1-hd-1106, gpt-realtime-mini, gpt-4o-transcribe-diarize, gpt-5.4, gpt-audio-1.5, gpt-image-1-mini, gpt-image-1.5, gpt-5.1-2025-11-13, text-embedding-3-small, gpt-5.6-terra, gpt-6-astra, gpt-6.1-terra, gpt-6.1-sol-healthcare, gpt-6.2-sol, gpt-5.4-mini-2026-03-17, gpt-image-2, gpt-5.4-pro, gpt-4o-mini-tts, gpt-realtime-mini-2025-12-15, text-embedding-ada-002, gpt-4o-2024-08-06, gpt-realtime-2.1, o3, gpt-4.1, text-embedding-3-large, gpt-5.5, gpt-6-sol, gpt-live-1.1, o3-2025-04-16, gpt-4.1-mini, gpt-5.2-2025-12-11, chatgpt-image-latest, gpt-4o-mini, gpt-image-2.5-sunburst, gpt-image-2.5-flare-2026-09-08, gpt-6-luna, gpt-6-astra-healthcare

=== Get Anthropic Models ===
Anthropic models: claude-fable-5-2, claude-haiku-5-5, claude-sonnet-5-5, claude-opus-5-5, claude-fable-5-1, claude-opus-5, claude-sonnet-5, claude-fable-5, claude-opus-4-8, claude-opus-4-7, claude-sonnet-4-6, claude-opus-4-6, claude-opus-4-5-20251101, claude-haiku-4-5-20251001, claude-sonnet-4-5-20250929

=== Get Non-Existent Provider ===
Expected error for non-existent provider: EkoDBApiError: Request failed with status 404: {"error":"Unknown provider 'nonexistent_provider_xyz'","error_kind":"unknown_provider"}

✓ Chat Models example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: z_nBlFgl1MR57Km2zTN-x4r5fdpqdllh1Gz4faB2mYV15fg_z7Ep_gknda2tOxUA6n9wL75BE1QXWKpFTfawtQ

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, a high-performance database product, priced at **$99**.

✓ Message 2 sent
  Response: ekoDB is priced at **99**. The currency isn’t specified.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: F9CCzk0GrmLgoQnQRnyrvU8f74FXR_luyIhXubvE55DEHCUW3j3Gamndwlw3BpxqCyoVIGJNeMfp3F7OEgV3bw
  Parent: z_nBlFgl1MR57Km2zTN-x4r5fdpqdllh1Gz4faB2mYV15fg_z7Ep_gknda2tOxUA6n9wL75BE1QXWKpFTfawtQ

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: F9CCzk0GrmLgoQnQRnyrvU8f74FXR_luyIhXubvE55DEHCUW3j3Gamndwlw3BpxqCyoVIGJNeMfp3F7OEgV3bw (Untitled)
  Session 2: z_nBlFgl1MR57Km2zTN-x4r5fdpqdllh1Gz4faB2mYV15fg_z7Ep_gknda2tOxUA6n9wL75BE1QXWKpFTfawtQ (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: F9CCzk0GrmLgoQnQRnyrvU8f74FXR_luyIhXubvE55DEHCUW3j3Gamndwlw3BpxqCyoVIGJNeMfp3F7OEgV3bw

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: QSjAJdc6Tv5UNMyPgtGXpNucOtkXyCZ3ONkc0G2IGAQH2hQkqJE3nuV_aScZNEeqxEi_ugUgI9ThDKGKEdokVA

=== List Collections ===
Total collections: 23
Sample collections: schema_products_client_go,schema_employees_client_ts,schedules__ek0_testing,schema_products_client_ts,functions__ek0_testing

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
✓ Client created

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: 29ah1XcbbieDrw52yR9pnAMEH_zql5GIXG8O165pIA3hwEP5RPQ5bkmVs3FMNw5T0oXwiLM2s5rH5qEtUazs5w

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: 4HuGBjdfqBe1GalyDoCwgaMQA1dWohMp6m_lhZPjckmZcUsHYcOKmLHwAVoIfBWJmf0OTdBbNBUnmGNgctMd6w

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
✓ Edge cache script created: 0QqhH-pgvv0zJOmDpsvj2U8sX62EfbwCWrDbL9cIb0tHpRi3yYYh7imvQjM73XbOCcX0nAaDZ40tvD8Q7892rQ

Call 1: Cache miss (fetches from API)
Response time: 116ms
Result: {
  "records": [
    {
      "value": {
        "value": {
          "utc_offset_seconds": 0,
          "timezone": "GMT",
          "generationtime_ms": 0.03325939178466797,
          "current": {
            "temperature_2m": 5.8,
            "interval": 900,
            "time": "2026-11-29T04:00"
          },
          "current_units": {
            "time": "iso8601",
            "interval": "seconds",
            "temperature_2m": "°C"
          },
          "latitude": 40.710335,
          "timezone_abbreviation": "GMT",
          "longitude": -73.99308,
          "elevation": 32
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

Call 2: Cache hit (served from ekoDB)
Response time: 2ms (58x faster!)
Result: {
  "records": [
    {
      "value": {
        "value": {
          "utc_offset_seconds": 0,
          "timezone": "GMT",
          "generationtime_ms": 0.03325939178466797,
          "current": {
            "temperature_2m": 5.8,
            "interval": 900,
            "time": "2026-11-29T04:00"
          },
          "current_units": {
            "time": "iso8601",
            "interval": "seconds",
            "temperature_2m": "°C"
          },
          "latitude": 40.710335,
          "timezone_abbreviation": "GMT",
          "longitude": -73.99308,
          "elevation": 32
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
   ⏱️  Duration: 59ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "company": {
        "name": "Romaguera-Crona",
        "catchPhrase": "Multi-layered client-server neural-net",
        "bs": "harness real-t...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "company": {
        "name": "Romaguera-Crona",
        "catchPhrase": "Multi-layered client-server neural-net",
        "bs": "harness real-t...
   🚀 Cache speedup: 59.0x faster!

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
   Furniture: 4 items (avg $294.00)
   Electronics: 6 items (avg $325.67)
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
   1. Standing Desk - $599 (⭐4.7)
   2. Bookshelf - $149 (⭐4.1)
   3. USB-C Cable - $19 (⭐4.3)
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
   Vector databases store and index embeddings—numeric representations of text, images, audio, or other data—so you can search by meaning or similarity rather than exact matches.

Key benefits include:

- **Semantic search:** Finds relevant items even when they use different wording from the query.
- **Similarity and recommendations:** Supports finding related documents, products, images, or users.
- **Efficient search at scale:** Approximate-nearest-neighbor indexes can make similarity search fast across large collections.
- **Useful for AI applications:** Provides a common way to retrieve relevant context for retrieval-augmented generation (RAG), question answering, and agents.
- **Metadata filtering and hybrid search:** Many systems combine vector similarity with filters or keyword search.
- **Specialized data handling:** Offers APIs and indexing methods tailored to embeddings, often simplifying development compared with building this functionality from scratch.

Vector databases are not a replacement for relational databases: they are best when similarity is central, while relational databases remain better for exact queries, transactions, and structured relationships.
⏱️  Execution time: 0ms

📝 Example 2: Generate Embeddings

✅ Embedding function saved
📊 Generated embeddings for 3 articles
   1. "Draft Article" - 1536D vector
   2. "Getting Started with ekoDB" - 1536D vector
   3. "Advanced Query Patterns" - 1536D vector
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

✅ Function saved: 3bahghA92YA3xCNYDjDrxdFFqLJd_0DdFt0imuyzQ2tkF5rZi9kqGyh9wPhqC9OG4VMfNO7e3ZbOGpIngKtKsQ
📊 Found 2 product groups
   {"avg_price":{"type":"Float","value":575.6666666666666},"count":{"type":"Integer","value":3},"category":{"type":"String","value":"Electronics"}}
   {"avg_price":{"value":474,"type":"Float"},"category":{"value":"Furniture","type":"String"},"count":{"type":"Integer","value":2}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {"category":{"type":"String","value":"Electronics"},"count":{"type":"Integer","value":3}}
   {"category":{"value":"Furniture","type":"String"},"count":{"type":"Integer","value":2}}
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
   active: 7 users
   inactive: 3 users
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
   1. User 2 - Score: 20
   2. User 5 - Score: 50
   3. User 1 - Score: 10
   4. User 10 - Score: 100
   5. User 7 - Score: 70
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

✅ Inserted order: uZyu0KxJfU7QqgfJhpKa8J67pg8bo8RCJp11K6r0mrKWCiTWKxkMVzXNvtAiI4kKC_L4mheFcWthpH5sn55fJA
✅ Inserted 2 products with wrapped types

📝 Example 2: Function with Wrapped Type Parameters

✅ Function saved: ywTA56XBCbt5E_IcmG_fiMGVQ7-aH-JpI6ie4QgsTN0y7XAPNJyAzXxz8EbjfIHYfj_S9ykWsBNJk9ZE-hSnZA
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"type":"Object","value":{"userId":"user_abc","role":"admin"}}
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: VXAzhJZ9im2OXn_yZJC1m02RFNUw8qS8-v3O8ZT54A5nCTDvNLDPv8Qr4GbCt0H0o4732rddwUMM2DH0xUcPng
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 6: Combined Wrapped Types + KV Function

✅ Function saved: ZV8XICdLQqL6XSkRpBvF17DM-EHAqTwLpLJ5jQfeGGaZMdpKomBHWhP9bkxvZ8OjIWulYtjyglUQIBfs9df93Q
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
   1. Introduction to Machine Learning (AI)
   2. Vector Databases Explained (Database)
   3. Database Design Principles (Database)
   4. Natural Language Processing (AI)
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
   1. Introduction to Machine Learning
   2. Vector Databases Explained
   3. Database Design Principles
   4. Natural Language Processing
   5. Getting Started with ekoDB
⏱️  Execution time: 0ms

📝 Example 4: Project Document Fields

✅ Function saved
📊 Projected documents (showing first 3):
   1. Introduction to Machine Learning
   2. Vector Databases Explained
   3. Database Design Principles
⏱️  Execution time: 0ms

📝 Example 5: All Document Fields

✅ Function saved
📊 All documents (5 total, showing first 2):
   1. Introduction to Machine Learning (AI)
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

✅ Function saved: QBYV8Vj7Z1UUEc8D_XuA8TnombnbulHW6VM0j9LCnnhcNU2z9BngEzFxWPu8ybbLCf49LqRTj2KHopAwYoMDxA
📊 Found 5 records
⏱️  Execution time: 0ms

📝 Example 2: Parameterized Function

✅ Function saved
📊 Found 3 users (limited)
⏱️  Execution time: 0ms

📝 Example 3: Aggregation Function

✅ Function saved
📊 Statistics: 2 groups
   {"status":{"value":"inactive","type":"String"},"avg_score":{"value":50,"type":"Float"},"count":{"value":5,"type":"Integer"}}
   {"status":{"value":"active","type":"String"},"count":{"value":5,"type":"Integer"},"avg_score":{"type":"Float","value":60}}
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
cache:product:1: { type: 'Object', value: { price: 29.99, name: 'Product 1' } }
cache:product:2: {
  type: 'Object',
  value: { name: 'Product 2', price: 39.989999999999995 }
}
cache:product:3: {
  type: 'Object',
  value: { name: 'Product 3', price: 49.989999999999995 }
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
  1. Score: 12.870, Matched: email, name
  2. Score: 6.270, Matched: name

2. Fuzzy search (typo tolerance):
Found 4 results with fuzzy matching
  1. Score: 13.200, Matched: bio, title
  2. Score: 13.200, Matched: bio, title
  3. Score: 13.200, Matched: bio, title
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
Found 1 results (matches: work, working, worked)
  1. Score: 6.600, Matched: bio

6. Vector search (semantic search):
Found 3 semantically similar documents
  1. Score: 0.769, Matched:
  2. Score: 0.758, Matched:
  3. Score: 0.738, Matched:

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.503, Matched: content, title
  2. Score: 0.895, Matched: title, content
  3. Score: 0.307, Matched:

8. Case-sensitive search:
Found 1 results (case-sensitive)
  1. Score: 13.200, Matched: bio, skills

=== Cleanup ===
✅ Deleted test collections

✅ Search examples completed!
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: {
  id: 'tzvWNud3_mHxX5d7B2OCVbqkR42IaN-6ww_msE15D6nfovwCPp9wSI4uxm0tdrFsQROPjpPp_EPUl9RCmhBAgA'
}

=== Find by ID ===
Found: {
  id: 'tzvWNud3_mHxX5d7B2OCVbqkR42IaN-6ww_msE15D6nfovwCPp9wSI4uxm0tdrFsQROPjpPp_EPUl9RCmhBAgA',
  name: { type: 'String', value: 'Test Record' },
  value: { type: 'Integer', value: 42 },
  active: { type: 'Boolean', value: true }
}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {
  value: { value: 100, type: 'Integer' },
  id: 'tzvWNud3_mHxX5d7B2OCVbqkR42IaN-6ww_msE15D6nfovwCPp9wSI4uxm0tdrFsQROPjpPp_EPUl9RCmhBAgA',
  name: { value: 'Updated Record', type: 'String' },
  active: { value: true, type: 'Boolean' }
}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: DTMNLIzUV6ulK_vKrdl4Vi4RHiYww0UmGj6x-SxZj85LhnTN9fwpQUf72lINYfRm3TiP1AZWRFMH-n884W-pEw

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
✓ Created native SWR script: github_user_native_js (gcXd2tcn6isNYWlbYTYpo0OOUp_EJxLf5PBhauC0XoUhShp2Uo0O1hE3Y-WeQxeyhljJQi8_cK8jiGmly9p85w)

First call (cache miss - will fetch from GitHub API):
  Response time: 215ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 2ms
  Speedup: 107.5x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_js (AaNi9lUQJKiTIEni1Qu1O5nkmfdHPaBYmWY4k0oS-pt9vDYXIGQpysjM2ruvjJ3fg04FLaiJRCldSqmkLKY44A)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_js' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_js (7liQKZigfjAEu97dkreL9xpxluURpNsg-OnrmT3DwdpgaeSGcVtdzcXYs5hn1lpGpJk4krW7gvnPqpaJAjm8yA)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_js' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_js (ENwRVBfwv3LpyTu132SWIykVERL5dsi8_Ezs_h5YQDROsHR_WiN-Y0Vn1Wb1cqRDGpZhFuSoJzUSS9-MnmVrOA)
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
✓ Created SWR script: fetch_api_user_js_48657_1795925654312 (j142Fu355ndm3xt5YP0XmlO6N6gmzIUJKPx486GsfzjaWMZG01fwhR2icqS7gqbM0ubFXTe2T0RJqRsQafbMQA)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "value": {
          "email": "Sincere@april.biz",
          "company": {
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net"
          },
          "id": 1,
          "address": {
            "city": "Gwenborough",
            "street": "Kulas Light",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "suite": "Apt. 556",
            "zipcode": "92998-3874"
          },
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "website": "hildegard.org",
          "username": "Bret"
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
Created Alice: $1000 - ID: 5Crl8mJJ1LKkxZ4EbdgnaKfS9MU0kFZ1NnIj_Lt8_HwE_HMwv7uSRm7Nhg96HX2RRDA3LK8jBwJqTzmIKri5eQ
Created Bob: $500 - ID: 7FV2ERIGk6FYLtNyUpa1mrr2gPmbv5BGjHwjiIIQtdRlbH3wNomPltF273JAeekHkqaEvfcOedMm9FJElsYyuA

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): 8a958602-a873-4aea-818d-09e518616f37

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
New transaction: 6df7a993-8b0d-48a6-ae4b-6ed4ec806a46
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: bAD18qZPiS_FsgrouTnTxH_Sqa-YiOpjIHSVVFtjIk_rwBHdjXZeGvTEaSkojttFTIKPajT6HiRAKevd9is9MA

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
Inserted: 0Ur6DNyzaBzvEHzY-rfk1WIpf2V-YKtj3Tg1-iUNcCwVUmP43H5RS9nqefFJvF1Y_lQ1DBAFA48ZCPJ6Maa5mA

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
✓ Created session: a0VpdcCtkcD8GuEIDl88hhgXUNFQLQvWTWhDVGCIUT82AB_hUIfDS2M4Zj_38kkVcyMHiWX51LNApRe29cvBOg

=== Sending Initial Message ===
✓ Message sent
  Response: The available product is **ekoDB**, described as a high-performance database product, priced at **$99**.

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
✓ Created second session: jDEH2Q7AR7efYA-V8HikVxXKDCKQPJMmEcLypnJcThCUm0fvilM6py5RlJV0Hlx88JLZh0PdwOJXGrPWHIUhGA
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: jDEH2Q7AR7efYA-V8HikVxXKDCKQPJMmEcLypnJcThCUm0fvilM6py5RlJV0Hlx88JLZh0PdwOJXGrPWHIUhGA
✓ Deleted chat session: a0VpdcCtkcD8GuEIDl88hhgXUNFQLQvWTWhDVGCIUT82AB_hUIfDS2M4Zj_38kkVcyMHiWX51LNApRe29cvBOg
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: 5UbnRD8E8OhB0dtmHTE0Y4cRyO65ij_hE3u1yTiSU8G2954RA-FxqfV5SoeQwrlbSG4g47XXzXjGmadjds1XxQ

=== Sending Chat Message ===
Message ID: 04M961G2rRAMU6vXJ0T5rA8ChnbZZT3iQ1I9U4_-DglxmGDPkYyn-kMXNlLrYJxXQsGVww-jrEC6G-PqEIhL4A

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
    description: 'Fully managed cloud database service product',
    name: 'ekoDB Cloud',
    price: 499,
    id: '4BjrTzaiJyskQudOdMIT7STiJsY8-dMrOrqxZwZJs7-dOrZcXhXNTdzdphf2k-QEkOerMlnIwtmYhNWgo6xetw'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 2: {
  collection: 'client_chat_basic_ts',
  record: {
    price: 99,
    id: 'UTqCJKFao7hEylg8rkn3sOohm2hxRdi2U3m9t6tNJmXbJJKlcc0967qADJtcq2_J_W_MW8ZYHwf6tgSNJXC7cw',
    description: 'A high-performance database product with AI capabilities',
    name: 'ekoDB'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 3: {
  collection: 'client_chat_basic_ts',
  record: {
    description: 'Enterprise edition product with advanced features',
    id: 'a1cGaLXBQPfBLRYCoY2K0CfAZqEwFLACgmsj0J0DPV_H7_auzZCCXX2KfjbhFXqjul7SE8_9sCmpMkdDS4nNFA',
    name: 'ekoDB Pro',
    price: 299
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}

Execution Time: 1301ms

=== Token Usage ===
Prompt tokens: 13724
Completion tokens: 66
Total tokens: 13790

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
=== ekoDB Chat Message Stream (SSE) Example (TypeScript) ===

Created session: 6XVB2P2iDAbNGoCIP7vBb0el9ND1tMVml_x1bjcEPsASWEepEAs1thP37ecJN21ugD1yCgjGwkb56aF0JbDCww

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}ekoDB is a database project aimed at AI applications and agents, providing a way to store and retrieve data persistently. It isn’t a standard database category, so its exact features depend on which ekoDB project you mean. If you share a link, I can describe that specific one.

--- Stream complete ---
Message ID: _FwgWer-WHFsgsNjRba1oCEY_stx878mIxYCh6iiwxh0zKocgiU5Z_YiVZSpd5xTq3XisaSG4RNFX0hxOfDcUQ
Execution time: 4471ms
Context window: 128000 tokens

✓ Chat message stream example completed
✓ Client created

=== List Chat Models ===
Available chat models by provider:
  openai:
    - omni-moderation-latest
    - gpt-5.4-mini
    - gpt-4o-2024-11-20
    - tts-1-hd
    - gpt-realtime-1.5
    - gpt-realtime-2
    - gpt-realtime
    - gpt-5.1
    - gpt-5-search-api
    - gpt-5.5-2026-04-23
    - whisper-1
    - gpt-5-pro
    - gpt-realtime-whisper
    - gpt-5.2-pro
    - gpt-live-1
    - gpt-image-2.6-sunburst
    - gpt-5-nano-2025-08-07
    - gpt-4o-mini-tts-2025-03-20
    - gpt-audio-mini
    - gpt-4o-transcribe
    - gpt-5.2
    - gpt-4o-mini-2024-07-18
    - gpt-4.1-2025-04-14
    - gpt-4.1-mini-2025-04-14
    - gpt-5.4-nano-2026-03-17
    - gpt-image-2.5-flare
    - gpt-6.1-sol
    - gpt-6.2-sol-healthcare
    - gpt-5
    - gpt-4o
    - gpt-4o-mini-transcribe
    - gpt-image-2-2026-04-21
    - gpt-4o-mini-tts-2025-12-15
    - gpt-audio
    - gpt-5.4-nano
    - gpt-5.3-codex
    - gpt-5-search-api-2025-10-14
    - gpt-audio-mini-2025-12-15
    - gpt-transcribe
    - gpt-5-2025-08-07
    - gpt-4o-mini-transcribe-2025-12-15
    - chat-latest
    - gpt-5.5-pro
    - gpt-realtime-translate
    - gpt-audio-2025-08-28
    - gpt-4o-mini-transcribe-2025-03-20
    - gpt-5.4-pro-2026-03-05
    - gpt-5-pro-2025-10-06
    - tts-1-1106
    - gpt-5.5-pro-2026-04-23
    - gpt-5.2-pro-2025-12-11
    - gpt-5.6-sol
    - gpt-6.2-astra
    - gpt-6.2-astra-healthcare
    - tts-1
    - omni-moderation-2024-09-26
    - gpt-realtime-2.1-mini
    - gpt-realtime-2025-08-28
    - gpt-live-transcribe
    - gpt-5-mini
    - gpt-5.4-2026-03-05
    - gpt-5-mini-2025-08-07
    - gpt-5-nano
    - gpt-5.6-luna
    - gpt-image-2.5-sunburst-2026-09-08
    - gpt-image-2.6-flare
    - tts-1-hd-1106
    - gpt-realtime-mini
    - gpt-4o-transcribe-diarize
    - gpt-5.4
    - gpt-audio-1.5
    - gpt-image-1-mini
    - gpt-image-1.5
    - gpt-5.1-2025-11-13
    - text-embedding-3-small
    - gpt-5.6-terra
    - gpt-6-astra
    - gpt-6.1-terra
    - gpt-6.1-sol-healthcare
    - gpt-6.2-sol
    - gpt-5.4-mini-2026-03-17
    - gpt-image-2
    - gpt-5.4-pro
    - gpt-4o-mini-tts
    - gpt-realtime-mini-2025-12-15
    - text-embedding-ada-002
    - gpt-4o-2024-08-06
    - gpt-realtime-2.1
    - o3
    - gpt-4.1
    - text-embedding-3-large
    - gpt-5.5
    - gpt-6-sol
    - gpt-live-1.1
    - o3-2025-04-16
    - gpt-4.1-mini
    - gpt-5.2-2025-12-11
    - chatgpt-image-latest
    - gpt-4o-mini
    - gpt-image-2.5-sunburst
    - gpt-image-2.5-flare-2026-09-08
    - gpt-6-luna
    - gpt-6-astra-healthcare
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
OpenAI models: omni-moderation-latest, gpt-5.4-mini, gpt-4o-2024-11-20, tts-1-hd, gpt-realtime-1.5, gpt-realtime-2, gpt-realtime, gpt-5.1, gpt-5-search-api, gpt-5.5-2026-04-23, whisper-1, gpt-5-pro, gpt-realtime-whisper, gpt-5.2-pro, gpt-live-1, gpt-image-2.6-sunburst, gpt-5-nano-2025-08-07, gpt-4o-mini-tts-2025-03-20, gpt-audio-mini, gpt-4o-transcribe, gpt-5.2, gpt-4o-mini-2024-07-18, gpt-4.1-2025-04-14, gpt-4.1-mini-2025-04-14, gpt-5.4-nano-2026-03-17, gpt-image-2.5-flare, gpt-6.1-sol, gpt-6.2-sol-healthcare, gpt-5, gpt-4o, gpt-4o-mini-transcribe, gpt-image-2-2026-04-21, gpt-4o-mini-tts-2025-12-15, gpt-audio, gpt-5.4-nano, gpt-5.3-codex, gpt-5-search-api-2025-10-14, gpt-audio-mini-2025-12-15, gpt-transcribe, gpt-5-2025-08-07, gpt-4o-mini-transcribe-2025-12-15, chat-latest, gpt-5.5-pro, gpt-realtime-translate, gpt-audio-2025-08-28, gpt-4o-mini-transcribe-2025-03-20, gpt-5.4-pro-2026-03-05, gpt-5-pro-2025-10-06, tts-1-1106, gpt-5.5-pro-2026-04-23, gpt-5.2-pro-2025-12-11, gpt-5.6-sol, gpt-6.2-astra, gpt-6.2-astra-healthcare, tts-1, omni-moderation-2024-09-26, gpt-realtime-2.1-mini, gpt-realtime-2025-08-28, gpt-live-transcribe, gpt-5-mini, gpt-5.4-2026-03-05, gpt-5-mini-2025-08-07, gpt-5-nano, gpt-5.6-luna, gpt-image-2.5-sunburst-2026-09-08, gpt-image-2.6-flare, tts-1-hd-1106, gpt-realtime-mini, gpt-4o-transcribe-diarize, gpt-5.4, gpt-audio-1.5, gpt-image-1-mini, gpt-image-1.5, gpt-5.1-2025-11-13, text-embedding-3-small, gpt-5.6-terra, gpt-6-astra, gpt-6.1-terra, gpt-6.1-sol-healthcare, gpt-6.2-sol, gpt-5.4-mini-2026-03-17, gpt-image-2, gpt-5.4-pro, gpt-4o-mini-tts, gpt-realtime-mini-2025-12-15, text-embedding-ada-002, gpt-4o-2024-08-06, gpt-realtime-2.1, o3, gpt-4.1, text-embedding-3-large, gpt-5.5, gpt-6-sol, gpt-live-1.1, o3-2025-04-16, gpt-4.1-mini, gpt-5.2-2025-12-11, chatgpt-image-latest, gpt-4o-mini, gpt-image-2.5-sunburst, gpt-image-2.5-flare-2026-09-08, gpt-6-luna, gpt-6-astra-healthcare

=== Get Anthropic Models ===
Anthropic models: claude-fable-5-2, claude-haiku-5-5, claude-sonnet-5-5, claude-opus-5-5, claude-fable-5-1, claude-opus-5, claude-sonnet-5, claude-fable-5, claude-opus-4-8, claude-opus-4-7, claude-sonnet-4-6, claude-opus-4-6, claude-opus-4-5-20251101, claude-haiku-4-5-20251001, claude-sonnet-4-5-20250929

=== Get Non-Existent Provider ===
Expected error for non-existent provider: EkoDBApiError: Request failed with status 404: {"error":"Unknown provider 'nonexistent_provider_xyz'","error_kind":"unknown_provider"}

✓ Chat Models example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: KpWdLyEZqFZ5cmdbG_g-j31rhTcvlO7rUUcB_N7oenMjQhqpdMg7gOtjsov6dnlfiAoyMPdhImp6RlQPzVQ_mw

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, described as a high-performance database product. Its listed price is **$99**.

✓ Message 2 sent
  Response: ekoDB is priced at **$99**. The currency or billing period isn’t specified.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: l3OOirz4vRXC6HT4KllLXytni2NB1aL9inekWjIMRM1vYlw14JSfokxY2fcIcESUDS3bDZIYcin_WaupgObT8Q
  Parent: KpWdLyEZqFZ5cmdbG_g-j31rhTcvlO7rUUcB_N7oenMjQhqpdMg7gOtjsov6dnlfiAoyMPdhImp6RlQPzVQ_mw

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: l3OOirz4vRXC6HT4KllLXytni2NB1aL9inekWjIMRM1vYlw14JSfokxY2fcIcESUDS3bDZIYcin_WaupgObT8Q (Untitled)
  Session 2: KpWdLyEZqFZ5cmdbG_g-j31rhTcvlO7rUUcB_N7oenMjQhqpdMg7gOtjsov6dnlfiAoyMPdhImp6RlQPzVQ_mw (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: l3OOirz4vRXC6HT4KllLXytni2NB1aL9inekWjIMRM1vYlw14JSfokxY2fcIcESUDS3bDZIYcin_WaupgObT8Q

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: JDa4o0HeC3xMofE0H_ZkCRryID82mYrd_kLsnTBK7mWs0bMlkbQcoIrSwOS_nKyK6nymvkrvEiByr-ByWkvlIQ

=== List Collections ===
Total collections: 27
Sample collections: schema_products_client_go,schema_employees_client_ts,schedules__ek0_testing,schema_products_client_ts,functions__ek0_testing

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
  POST /api/functions/conc_demo_pay_ts_50714_1795925672430 { "idempotency_key": "...", "amount": 100 }
  POST /api/functions/conc_demo_rl_fail_ts_50714_1795925672430 { "user_id": 42 }
  POST /api/functions/conc_demo_rl_skip_ts_50714_1795925672430 { "user_id": 42 }
  POST /api/functions/conc_demo_lock_ts_50714_1795925672430 { "resource": "queue:drain" }

✓ Cleaned up demo functions
=== ekoDB Convenience Methods Example ===

=== Native Object Creation ===
✓ Created record with plain object: {
  id: 'a9-mA_PwW_9cEqyHr-le_O7Tp1h-Vci-Y1pWLYonT6wg7CGhulJbMKVZ-W3sr2Qko1kBryF1UH_FuajzqbztIA'
}

=== Upsert Operation ===
✓ First upsert (update): {
  name: { type: 'String', value: 'Alice Johnson' },
  email: { type: 'String', value: 'alice.j@newdomain.com' },
  id: 'a9-mA_PwW_9cEqyHr-le_O7Tp1h-Vci-Y1pWLYonT6wg7CGhulJbMKVZ-W3sr2Qko1kBryF1UH_FuajzqbztIA',
  active: { value: true, type: 'Boolean' },
  age: { type: 'Integer', value: 29 }
}
✓ Second upsert (insert): { id: 'new-user-id' }

=== Find One Operation ===
✓ Found user by email: {
  age: { type: 'Integer', value: 29 },
  active: { type: 'Boolean', value: true },
  email: { value: 'alice.j@newdomain.com', type: 'String' },
  name: { type: 'String', value: 'Alice Johnson' },
  id: 'a9-mA_PwW_9cEqyHr-le_O7Tp1h-Vci-Y1pWLYonT6wg7CGhulJbMKVZ-W3sr2Qko1kBryF1UH_FuajzqbztIA'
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
✓ Inserted document: lcvBXcIlMNueWn5Sq21PVAS-b45wD0_1CYuN-pRMShMWqoS6xhDWfRBPqgmLE-j8UDsZ-CbBoZyhFNRoKc4NuA

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: Og1bCGQgMpcR5r0TSqRyYTos50XRQt-nT5pmY-O7DV1Vo8A1VFwWruNc4Pqb3-l6DSMsG-gdGNUFSbhPBmEEMw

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
✓ Edge cache script created: adiNMDcTc8npsQSwoQy-fyCcUlTq616BWL-vzOiRFEdPdBXCLBh4yt5KPzgdOUBdS-67KA0x3oCm7eFvQqyYGg

Call 1: Cache miss (fetches from API)
Response time: 53ms
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "username": "Bret",
          "email": "Sincere@april.biz",
          "address": {
            "suite": "Apt. 556",
            "city": "Gwenborough",
            "street": "Kulas Light",
            "zipcode": "92998-3874",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            }
          },
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "phone": "1-770-736-8031 x56442",
          "website": "hildegard.org",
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
Response time: 1ms (53x faster!)
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "username": "Bret",
          "email": "Sincere@april.biz",
          "address": {
            "suite": "Apt. 556",
            "city": "Gwenborough",
            "street": "Kulas Light",
            "zipcode": "92998-3874",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            }
          },
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "phone": "1-770-736-8031 x56442",
          "website": "hildegard.org",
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
   Department: {"value":"engineering","type":"String"}

🎯 Key Benefit: fetch_user can be reused by ANY function!
   No code duplication, single source of truth

📝 Example 2: SWR Pattern with Function Composition

Using KV cache + CallFunction for fast cache-aside pattern...

✅ Saved reusable function: fetch_and_store_user (uses KV)
✅ Saved SWR function using composition: swr_user

First call (cache miss - will fetch from API):
   ⏱️  Duration: 50ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "name": "Leanne Graham",
      "id": 1,
      "website": "hildegard.org",
      "username": "Bret",
      "company": {
        "catchPhrase": ...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "name": "Leanne Graham",
      "id": 1,
      "website": "hildegard.org",
      "username": "Bret",
      "company": {
        "catchPhrase": ...
   🚀 Cache speedup: 50.0x faster!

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
   {"count":{"type":"Integer","value":3},"category":{"type":"String","value":"Furniture"},"avg_price":{"type":"Float","value":365.6666666666667}}
   {"count":{"type":"Integer","value":5},"avg_price":{"value":367,"type":"Float"},"category":{"type":"String","value":"Electronics"}}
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
   Vector databases store numerical representations (“embeddings”) of items and quickly find the ones most similar to a query. They’re useful for:

- **Semantic search:** Find relevant text, images, audio, or other content even when it doesn’t share the query’s exact words.
- **Fast similarity lookup at scale:** Use specialized indexes to search large embedding collections efficiently.
- **AI applications:** Retrieve relevant context for retrieval-augmented generation (RAG), recommendations, deduplication, and classification.
- **Metadata filtering:** Combine similarity search with filters such as date, category, or access permissions.
- **Multimodal search:** Search across different content types when they’re represented in a compatible embedding space.

They’re usually best as a complement to—not a replacement for—traditional databases, which are better suited to exact-match queries and structured transactions.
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

✅ Function saved: 5kuElfS0lrPQbtB-V1fkpsUTRRYvMrS2spsHz6QRn-O1BO7xDwJYEPR7ilSvmDYWH1xxbhagwUld-8hiC0xdRQ
📊 Found 2 product groups
   {"category":{"value":"Electronics","type":"String"},"avg_price":{"type":"Float","value":575.6666666666666},"count":{"value":3,"type":"Integer"}}
   {"category":{"value":"Furniture","type":"String"},"count":{"type":"Integer","value":2},"avg_price":{"type":"Float","value":474}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {"category":{"type":"String","value":"Electronics"},"count":{"type":"Integer","value":3}}
   {"count":{"type":"Integer","value":2},"category":{"type":"String","value":"Furniture"}}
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
   {"avg_score":{"type":"Float","value":70},"count":{"value":7,"type":"Integer"},"role":{"value":"user","type":"String"}}
   {"count":{"type":"Integer","value":3},"avg_score":{"value":20,"type":"Float"},"role":{"value":"admin","type":"String"}}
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

✅ Inserted order: _riTyVERLQlwpvLoVdQO_-TSBoqql0sDaN9aH1qaZmGgUzMqcms_ln7G0RMwxRSop1hnDtJjulj5Rf-xF4Yo0w
✅ Inserted 2 products with wrapped types

📝 Example 2: UserFunction with Wrapped Type Parameters

✅ Function saved: cQSGn6bAvk-Gpv7CzceTApZWc44B9XdnmvvR_Ew4i0zmCBldcp4kumENd9RLXJ7pV7T6If87p1Q9GS0biuvYLg
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"value":{"role":"admin","userId":"user_abc"},"type":"Object"}
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: lh1ZMs2eoXTPYqIlxlhSsQLJolWEsw7CpdO4fAOz2iczLaxu4VxWk_m_6bF825ldXSDLZcTCfOCRp9WtVQ8hVg
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 6: Combined Wrapped Types + KV Function

✅ Function saved: 3R0XvjFTCfVCR25IpDUkRO-Iwun2JZJxRkmQIxoAWDLNM6mewre0Y4TgFsZKZdPfmiqOhgC9meG8LPu_phkX7Q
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
   1. Getting Started with ekoDB (Database)
   2. Vector Databases Explained (Database)
   3. Natural Language Processing (AI)
   4. Introduction to Machine Learning (AI)
   5. Database Design Principles (Database)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   {"category":{"type":"String","value":"Database"},"count":{"value":3,"type":"Integer"}}
   {"count":{"type":"Integer","value":2},"category":{"value":"AI","type":"String"}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search script examples finished!
🚀 ekoDB Functions Example (TypeScript)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

ℹ️  Function 'get_active_users_client_ts' already existed — updated instead
✅ Function saved: k1fyjKrs3LMkPLuvJqs5aQjrckEHVT_JH9kiSC0k4NHKjsV46MomFwkKiwKeAGxFs4WxgHjYl0innSbwOTXLVg
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: 43YuFsxJX6ng3UV5sEl3c7RjUZO5DldnrGRrtKai9Ve66YTvCZKlY5ieyuQ7aSjFdw4T8gFLjRgM_-7YwYCYsQ
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: myixtL4pZksQRq4gyzdYTz_l5cfM0XrX0CyhiaV3RajOqQ4MY59bC86TuBJeVB_rwcI2kdps0iXqCLBjP6gTMg
📊 Statistics: 2 groups
   {"status":{"type":"String","value":"inactive"},"count":{"type":"Integer","value":5},"avg_score":{"type":"Float","value":50}}
   {"status":{"value":"active","type":"String"},"count":{"value":5,"type":"Integer"},"avg_score":{"type":"Float","value":60}}

📝 Example 4: UserFunction Management

📋 Total scripts: 9
🔍 Retrieved script: Get Active Users
✏️  function updated
🗑️  function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.

✅ All examples completed!
=== ekoDB Goal Template CRUD Example (TypeScript) ===

--- Creating goal template ---
Created template: Data Migration (id: fwSx_lDcw_D48neYytyPKlQPPqD-VM6vxWgfTXvGeHbupIAANLtDv21q5hXx6h9kXYhtcGe6gn6xRp4B_qc6cQ)

--- Listing templates ---
Templates: {
  count: 1,
  items: [
    {
      description: [Object],
      id: 'fwSx_lDcw_D48neYytyPKlQPPqD-VM6vxWgfTXvGeHbupIAANLtDv21q5hXx6h9kXYhtcGe6gn6xRp4B_qc6cQ',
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
Created goal: Deploy v2.0 (id: 1d30mmiBYyiN7RHBFtO31YJsOvB-Cidrjx3D9wSQE3PXD1o8S2QVek4KeVEv7ZhoFr3v1Trbr-7eO2d6eqjXiQ)

--- Listing goals ---
Goals: {
  "count": 1,
  "goals": [
    {
      "created_at": {
        "type": "DateTime",
        "value": "2026-11-29T04:14:38.101389+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 to production"
      },
      "id": "1d30mmiBYyiN7RHBFtO31YJsOvB-Cidrjx3D9wSQE3PXD1o8S2QVek4KeVEv7ZhoFr3v1Trbr-7eO2d6eqjXiQ",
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
        "value": "2026-11-29T04:14:38.101389+00:00"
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
        "value": "2026-11-29T04:14:38.101389+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 with hot-fix patches"
      },
      "id": "1d30mmiBYyiN7RHBFtO31YJsOvB-Cidrjx3D9wSQE3PXD1o8S2QVek4KeVEv7ZhoFr3v1Trbr-7eO2d6eqjXiQ",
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
        "value": "2026-11-29T04:14:38.108583+00:00"
      }
    }
  ]
}

--- Goal step: start step 0 ---
Step 0 started on goal 1d30mmiBYyiN7RHBFtO31YJsOvB-Cidrjx3D9wSQE3PXD1o8S2QVek4KeVEv7ZhoFr3v1Trbr-7eO2d6eqjXiQ
--- Goal step: complete step 0 ---
Step 0 completed on goal 1d30mmiBYyiN7RHBFtO31YJsOvB-Cidrjx3D9wSQE3PXD1o8S2QVek4KeVEv7ZhoFr3v1Trbr-7eO2d6eqjXiQ
--- Goal step: fail step 1 ---
Step 1 failed on goal 1d30mmiBYyiN7RHBFtO31YJsOvB-Cidrjx3D9wSQE3PXD1o8S2QVek4KeVEv7ZhoFr3v1Trbr-7eO2d6eqjXiQ

--- Completing goal ---
Goal status: pending_review
--- Approving goal ---
Goal status after approve: in_progress

--- Creating goal to reject ---
--- Rejecting goal ---
Goal status after reject: failed


--- Creating task ---
Created task: Hourly Health Check (id: bba2PlhjwQOEyQWepxr4oC0b-Gy82zk_FaeoGDAqqx4hO5CjdyQsrPH46fjfBLRId6JqTj_0h2mIqaXt7yJyug)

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
      "id": "bba2PlhjwQOEyQWepxr4oC0b-Gy82zk_FaeoGDAqqx4hO5CjdyQsrPH46fjfBLRId6JqTj_0h2mIqaXt7yJyug",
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
Created agent: SupportBot (id: f2PMo6lXQbtHSaqJUfioePu9yEkHSJKCY4jmcUEhfFA9Sys9fxtQRtB3-dezJxLGn7n_aaE2gutpheBFKM1XZw)

--- Listing agents ---
Agents: {
  "count": 1,
  "items": [
    {
      "deployment_id": {
        "type": "String",
        "value": "deploy_prod_1"
      },
      "id": "f2PMo6lXQbtHSaqJUfioePu9yEkHSJKCY4jmcUEhfFA9Sys9fxtQRtB3-dezJxLGn7n_aaE2gutpheBFKM1XZw",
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
By name: SupportBot (id: f2PMo6lXQbtHSaqJUfioePu9yEkHSJKCY4jmcUEhfFA9Sys9fxtQRtB3-dezJxLGn7n_aaE2gutpheBFKM1XZw)

--- Updating agent ---
Updated agent: SupportBot

--- Getting agents by deployment ---
Agents in deployment: {
  "count": 0,
  "items": []
}
WARNING: agents-by-deployment omitted created agent f2PMo6lXQbtHSaqJUfioePu9yEkHSJKCY4jmcUEhfFA9Sys9fxtQRtB3-dezJxLGn7n_aaE2gutpheBFKM1XZw; TODO: check/fix the server-side deployment lookup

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
  POST /api/functions/jwt_register_ts_51661_1795925678532 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_login_ts_51661_1795925678532 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_verify_ts_51661_1795925678532 { "token": "<jwt>" }

Set JWT_SECRET in ekoDB's environment_vars whitelist before invoking.

✓ Cleaned up demo functions
=== ekoDB KV Document Linking Example (TypeScript) ===

--- Setup: creating KV key and documents ---
Set KV key: session:admin
Inserted document 1: 6OtwBaV0VZ7qgy-JT_s6GGZjcceD0CTf6w0pl2X9Go51f8WqEAu4_GRUtv6ZCBMpV2xlWkK0_JDPNNyJF3zGfA
Inserted document 2: IY35PqyQJfYaW1ReC5gNsfG8d54ArbLKcnrmqLcCsA0KxCIKNu7ihIa72N6OmCxEGPMG-uq4OZwhrlBiAND4QQ

--- Linking documents to KV key ---
Linked doc 6OtwBaV0VZ7qgy-JT_s6GGZjcceD0CTf6w0pl2X9Go51f8WqEAu4_GRUtv6ZCBMpV2xlWkK0_JDPNNyJF3zGfA: null
Linked doc IY35PqyQJfYaW1ReC5gNsfG8d54ArbLKcnrmqLcCsA0KxCIKNu7ihIa72N6OmCxEGPMG-uq4OZwhrlBiAND4QQ: null

--- Getting links for KV key ---
Links: [
  {
    "collection": "kv_links_example_ts_51665_1795925678633",
    "document_id": "IY35PqyQJfYaW1ReC5gNsfG8d54ArbLKcnrmqLcCsA0KxCIKNu7ihIa72N6OmCxEGPMG-uq4OZwhrlBiAND4QQ",
    "field_path": null,
    "created_at": "2026-11-29T04:14:38.725068Z",
    "last_accessed": "2026-11-29T04:14:38.725811Z",
    "metadata": {}
  },
  {
    "collection": "kv_links_example_ts_51665_1795925678633",
    "document_id": "6OtwBaV0VZ7qgy-JT_s6GGZjcceD0CTf6w0pl2X9Go51f8WqEAu4_GRUtv6ZCBMpV2xlWkK0_JDPNNyJF3zGfA",
    "field_path": null,
    "created_at": "2026-11-29T04:14:38.724160Z",
    "last_accessed": "2026-11-29T04:14:38.725811Z",
    "metadata": {}
  }
]

--- Unlinking document ---
Unlinked doc IY35PqyQJfYaW1ReC5gNsfG8d54ArbLKcnrmqLcCsA0KxCIKNu7ihIa72N6OmCxEGPMG-uq4OZwhrlBiAND4QQ: null

--- Verifying remaining links ---
Remaining links: [
  {
    "collection": "kv_links_example_ts_51665_1795925678633",
    "document_id": "6OtwBaV0VZ7qgy-JT_s6GGZjcceD0CTf6w0pl2X9Go51f8WqEAu4_GRUtv6ZCBMpV2xlWkK0_JDPNNyJF3zGfA",
    "field_path": null,
    "created_at": "2026-11-29T04:14:38.724160Z",
    "last_accessed": "2026-11-29T04:14:38.727105Z",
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
Retrieved value: { value: { userId: 123, username: 'john_doe' }, type: 'Object' }

=== KV Batch Set ===
✓ Batch set 3 keys
  kv_ops_ts_51675_1795925678820:cache:product:1: success
  kv_ops_ts_51675_1795925678820:cache:product:2: success
  kv_ops_ts_51675_1795925678820:cache:product:3: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  kv_ops_ts_51675_1795925678820:cache:product:1: { price: 29.99, name: 'Product 1' }
  kv_ops_ts_51675_1795925678820:cache:product:2: { name: 'Product 2', price: 39.99 }
  kv_ops_ts_51675_1795925678820:cache:product:3: { name: 'Product 3', price: 49.99 }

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
  kv_ops_ts_51675_1795925678820:cache:product:1: deleted
  kv_ops_ts_51675_1795925678820:cache:product:2: deleted
  kv_ops_ts_51675_1795925678820:cache:product:3: deleted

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
Response: It depends on the color system: **red, yellow, and blue** are the traditional art primaries; **red, green, and blue** are the light (screen) primaries.

--- Structured Output via SSE ---
JSON response: [
  {"name":"Earth","diameter_km":12742},
  {"name":"Mars","diameter_km":6779},
  {"name":"Venus","diameter_km":12104}
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello!

=== Done ===
=== ekoDB Schedule Management Example (TypeScript) ===

--- Creating schedule ---
Created schedule: Nightly Database Backup (id: b559af42-9918-4671-8946-2faa62441507, cron: 0 0 2 * * *)

--- Listing schedules ---
Schedules: {
  "count": 1,
  "schedules": [
    {
      "created_at": "2026-11-29T04:14:42.634097Z",
      "created_by": {
        "key_id": "3a0cdba0da7c060610042783cc758f1f",
        "key_label": "default_admin"
      },
      "cron_expression": "0 0 2 * * *",
      "description": null,
      "enabled": true,
      "function_label": "schedule_noop_typescript_53274_1795925682602",
      "id": "b559af42-9918-4671-8946-2faa62441507",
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
      "updated_at": "2026-11-29T04:14:42.634097Z"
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
  "schedule_id": "b559af42-9918-4671-8946-2faa62441507",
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
  2. Score: 13.200, Matched: bio, title
  3. Score: 13.200, Matched: bio, title
  4. Score: 13.200, Matched: title, bio

3. Search with field weights:
Found 4 results with weighted fields
  1. Score: 26.400, Matched: bio, title
  2. Score: 26.400, Matched: title, bio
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
  1. Score: 0.766, Matched:
  2. Score: 0.761, Matched:
  3. Score: 0.758, Matched:

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.503, Matched: title, content
  2. Score: 0.904, Matched: title, content
  3. Score: 0.306, Matched:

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
  id: 'QquoiPgxlkrcbHV4w768wYFDUZDgBUKjZu_US8GV5cbNfkweMC7hXwCwuUVEkmLj7qYoGzZLZygT-PHvgDd5eQ'
}

=== Find by ID ===
Found: {
  name: { type: 'String', value: 'Test Record' },
  price: { value: 99.99, type: 'Float' },
  value: { value: 42, type: 'Integer' },
  user_id: { type: 'String', value: '550e8400-e29b-41d4-a716-446655440000' },
  tags: { type: 'Array', value: [ 'tag1', 'tag2', 'tag3' ] },
  categories: { value: [ 'electronics', 'computers' ], type: 'Array' },
  embedding: { type: 'Array', value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ] },
  active: { value: true, type: 'Boolean' },
  created_at: { value: '2026-11-29T04:14:43.212Z', type: 'String' },
  data: { type: 'String', value: 'aGVsbG8gd29ybGQ=' },
  id: 'QquoiPgxlkrcbHV4w768wYFDUZDgBUKjZu_US8GV5cbNfkweMC7hXwCwuUVEkmLj7qYoGzZLZygT-PHvgDd5eQ',
  metadata: { type: 'Object', value: { nested: [Object], key: 'value' } }
}

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Test Record
  value (Integer): 42
  active (Boolean): true
  price (Decimal): 99.99
  created_at (DateTime): 2026-11-29T04:14:43.212Z
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): [ 'tag1', 'tag2', 'tag3' ]
  metadata (Object): { nested: { deep: true }, key: 'value' }
  embedding (Vector): [ 0.1, 0.2, 0.3, 0.4, 0.5 ]
  categories (Set): [ 'electronics', 'computers' ]
  data (Bytes): 11 bytes
Plain record: {
  name: 'Test Record',
  price: 99.99,
  value: 42,
  user_id: '550e8400-e29b-41d4-a716-446655440000',
  tags: [ 'tag1', 'tag2', 'tag3' ],
  categories: [ 'electronics', 'computers' ],
  embedding: [ 0.1, 0.2, 0.3, 0.4, 0.5 ],
  active: true,
  created_at: '2026-11-29T04:14:43.212Z',
  data: 'aGVsbG8gd29ybGQ=',
  id: 'QquoiPgxlkrcbHV4w768wYFDUZDgBUKjZu_US8GV5cbNfkweMC7hXwCwuUVEkmLj7qYoGzZLZygT-PHvgDd5eQ',
  metadata: { nested: { deep: true }, key: 'value' }
}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {
  categories: { value: [ 'electronics', 'computers' ], type: 'Array' },
  name: { type: 'String', value: 'Updated Record' },
  embedding: { type: 'Array', value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ] },
  active: { value: true, type: 'Boolean' },
  data: { type: 'String', value: 'aGVsbG8gd29ybGQ=' },
  id: 'QquoiPgxlkrcbHV4w768wYFDUZDgBUKjZu_US8GV5cbNfkweMC7hXwCwuUVEkmLj7qYoGzZLZygT-PHvgDd5eQ',
  created_at: { value: '2026-11-29T04:14:43.212Z', type: 'String' },
  value: { type: 'Integer', value: 100 },
  user_id: { value: '550e8400-e29b-41d4-a716-446655440000', type: 'String' },
  price: { type: 'Float', value: 99.99 },
  metadata: { value: { nested: [Object], key: 'value' }, type: 'Object' },
  tags: { value: [ 'tag1', 'tag2', 'tag3' ], type: 'Array' }
}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: cKnOvqGL8r73BCfBn__TH5JMS0yTLs871k_ldl45HqH_KRqDJtXvwma69fO-AOnr4DUCYqkm-eLw89TaozkUBQ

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
✓ Created native SWR script: github_user_native_ts (fNIp-ud480VgnlOlrV6KWXzyXwKIhLoghRhSF0Zn2uTdFr8DAKGLnLJjGTQl1lOfSey0zT6xezkBp_6qrvbcKA)

First call (cache miss - will fetch from GitHub API):
  Response time: 46ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 2ms
  Speedup: 23.0x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_ts (9t8noJe6Rh3IHeCNbMYXYNF8NOUnBV3Kr_M8UFUSDzvg_G-17FPbehAyZP3wsE-wk90KnHOiJ5v2peSX6CtNnA)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_ts' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_ts (w_SdxMW7O2E9HLhL40SGHf1XtmoyLhoAuC2lfJyu-I-zfNCaVzF_JEjfYJ8RK3sU3stgTcJWkgPYfK_n1wHaXw)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_ts' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_ts (A9dqx9GDv9K15HS6IUgE4FlencLEIYHPO3IOQLr62cYNIXwBrXtbTKEurMU4Ng7CaAqsZQltygR6WKL3euJd2A)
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
✓ Created SWR script: fetch_api_user_ts_53339_1795925683983 (1AMrnv9npcyZm0EIIsuPLueTy6UGtwW1bakaYs-ydEEvynooNwQkgtfzSQ_dw7KGlwm4HxGXlKom-c1WqPkc0Q)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "value": {
          "company": {
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net"
          },
          "id": 1,
          "username": "Bret",
          "address": {
            "street": "Kulas Light",
            "city": "Gwenborough",
            "suite": "Apt. 556",
            "zipcode": "92998-3874",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            }
          },
          "phone": "1-770-736-8031 x56442",
          "name": "Leanne Graham",
          "email": "Sincere@april.biz",
          "website": "hildegard.org"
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
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 1ms (served from cache)
Result (cached): {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "company": {
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net"
          },
          "id": 1,
          "username": "Bret",
          "address": {
            "street": "Kulas Light",
            "city": "Gwenborough",
            "suite": "Apt. 556",
            "zipcode": "92998-3874",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            }
          },
          "phone": "1-770-736-8031 x56442",
          "name": "Leanne Graham",
          "email": "Sincere@april.biz",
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
✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment script: fetch_product_reviews_ts_53339_1795925683983 (XDSyzFnOl4Ghkstos8kP8UWW7gucgVFnHN4mfFtvY9m6wNBsx5o4kIJU5RpBtNXJ04I7D-42rVE7gfXifm8v4Q)

Step 4: Call enrichment function - Fetches from 2 APIs + stores merged result
Enriched data: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "title": "Essence Mascara Lash Princess",
          "warrantyInformation": "1 week warranty",
          "weight": 4,
          "images": [
            "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
          ],
          "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
          "tags": [
            "beauty",
            "mascara"
          ],
          "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
          "shippingInformation": "Ships in 3-5 business days",
          "dimensions": {
            "height": 13.08,
            "depth": 22.99,
            "width": 15.14
          },
          "reviews": [
            {
              "rating": 3,
              "comment": "Would not recommend!",
              "date": "2025-04-30T09:41:02.053Z",
              "reviewerEmail": "eleanor.collins@x.dummyjson.com",
              "reviewerName": "Eleanor Collins"
            },
            {
              "reviewerName": "Lucas Gordon",
              "reviewerEmail": "lucas.gordon@x.dummyjson.com",
              "date": "2025-04-30T09:41:02.053Z",
              "rating": 4,
              "comment": "Very satisfied!"
            },
            {
              "reviewerName": "Eleanor Collins",
              "comment": "Highly impressed!",
              "rating": 5,
              "date": "2025-04-30T09:41:02.053Z",
              "reviewerEmail": "eleanor.collins@x.dummyjson.com"
            }
          ],
          "sku": "BEA-ESS-ESS-001",
          "discountPercentage": 10.48,
          "id": 1,
          "meta": {
            "createdAt": "2025-10-09T14:47:01.588Z",
            "barcode": "5784719087687",
            "updatedAt": "2026-05-23T11:27:41.868Z",
            "qrCode": "https://cdn.dummyjson.com/public/qr-code.png"
          },
          "rating": 2.56,
          "returnPolicy": "No return policy",
          "availabilityStatus": "In Stock",
          "brand": "Essence",
          "category": "beauty",
          "minimumOrderQuantity": 48,
          "stock": 99,
          "price": 9.99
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

✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: xWQnDnL7esdJCTHPW8GftzbbXKx-eJ5pIeJdI0GW6m6DldRn4sXco0a1VDA4t-9ZxQ_uWS1jAKDBJLrL1wMHqA
Created Bob: $500 - ID: XH__PS-Ahkbuifvxgs1-XG2qOYyHysK0w1CJcoOUZWFWZ5TuWQn4x0GR6TAV0T9ZzRG-AYbZ7FsjF-Bfrd488Q

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): e97dad54-cf74-425c-bcd2-268ad80f07c6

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
New transaction: 41d27f73-262c-4e73-b866-cd29cdc75004
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Create User Function ===
Created user function with ID: oIFujbS0kMsJVQ_0F8GZ6-7biSBwCOW1VRxY8jhu6fPH5EVBxm186kB6etW73yRiZ-tKw0TtFk92stQI5KviaQ

=== Get User Function ===
Retrieved: get_active_users_ts - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 9 user functions:
  - get_active_users_client_js: Get Active Users (Updated)
  - conc_demo_rl_fail_ts_39497_1795925554567: Rate-limit (fail mode)
  - conc_demo_rl_fail_ts_50714_1795925672430: Rate-limit (fail mode)
  - conc_demo_rl_skip_ts_50714_1795925672430: Rate-limit (skip mode)
  - conc_demo_rl_skip_ts_39497_1795925554567: Rate-limit (skip mode)
  - fetch_product_reviews_ts_53339_1795925683983: Fetch Product with Reviews (Multi-API)
  - get_active_users_client_ts: Get Active Users (Updated)
  - get_active_users_ts: Get Active Users
  - fetch_product_reviews_ts_43147_1795925581093: Fetch Product with Reviews (Multi-API)

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
=== WebSocket Chat Streaming Example (TypeScript) ===

Created chat session: iFGgnZfbTb8vTvBPiw7uqY6el2-fGFq0NcJ0Yi6bo-k3kjdyoACYaYXgj6tGBZGCdj8TmAN9sjAp4pBDY53JkA

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: 4HPwVrfepCQGGWsLwtcSg9sVZe2VFkFp6HH4G50LJk8-88ERFltS_TQC62dPNSDF5s_YIP_VOS_J05NGaz3tRg
Execution time: 654ms
Token usage: {"cached_input_tokens":0,"completion_tokens":13,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":36}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....
=== WebSocket Subscription Example ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_ts' ===
✓ Subscribed (subscription_id: sub_5cce7bb2616641ed8a8433bf4370c567)

=== Performing mutations to trigger notifications ===
Inserting a record...
✓ Inserted record: 9a4FCx-OEAJz3nA8SjAI_SH42Q0I5aZDQJaXyP94a6a9fjbIU-821SE0XPbIHUQMEUaqgM_pX7LsFOX1jnD_IQ
  📡 Notification received for 9a4FCx-OEAJz3nA8SjAI_SH42Q0I5aZDQJaXyP94a6a9fjbIU-821SE0XPbIHUQMEUaqgM_pX7LsFOX1jnD_IQ

Inserting another record...
✓ Inserted record: 5k2atDhh2dZ_dzwa_fkFUZGoyaxli-rqYT_GCwpGUfU9hbI_b3P1RNQ1RKBbYdFa7mHsE7mW694R0tpVE_ftqw
  📡 Notification received for 5k2atDhh2dZ_dzwa_fkFUZGoyaxli-rqYT_GCwpGUfU9hbI_b3P1RNQ1RKBbYdFa7mHsE7mW694R0tpVE_ftqw

=== Unsubscribing ===
✓ Unsubscribed: {"collection":"ws_subscribe_example_ts","found":true,"unsubscribed":true}

✓ WebSocket subscription example completed successfully
✓ Deleted collection 'ws_subscribe_example_ts'
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: PRNrvB8GSB4EfZSlB9cLvwF42_O5gTVDX6vNzUBtYo9ZVtq6rsFgESL3EVDY8oBBKPnGbNmHTOJTYEjdGVMGpw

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
   Inserted with ripple: {"id":"6Vbqfd7iUjvuPpnSuTY_sa68Qs-1YlY2EfbrxGjKKpBgjn3TScV9d7Q2IaUNdppzUtfpkA8uPX9QEg_l8FWwSw"}

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: {"id":"SnZdylooQ2MQNm2vo33eBFgsbiOaawabRH_2s39IAUo56RRfzN_3HYUWJ2FMIvvcfPTNYax03xl394lZ7jLzuw"}

3. Update with bypass_ripple:
   Updated with bypass_ripple: {"id":"6Vbqfd7iUjvuPpnSuTY_sa68Qs-1YlY2EfbrxGjKKpBgjn3TScV9d7Q2IaUNdppzUtfpkA8uPX9QEg_l8FWwSw","name":{"value":"Product 1","type":"String"},"price":{"value":150,"type":"Integer"}}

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
  Fields returned: ["user_role","avatar_url","bio","status","email","id","age","name","created_at"]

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
    - Fields: ["user_role","name","bio","api_key","created_at","secret_token","age","status","avatar_url","email","id","password"]
  Projected query:
    - 3 fields per record
    - Fields: ["name","id","email"]
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
