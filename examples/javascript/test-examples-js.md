make test-examples-javascript
🧪 Running JavaScript examples (direct HTTP/WebSocket)...

added 1 package, removed 1 package, changed 1 package, and audited 9 packages in 484ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.36.0 (prepare: npm run build)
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
  id: 'BnOFgmD-9UI_QYVyCC9RJ9GBfsSlVx_7FNdILwIlRSM8JCo5Wc6LzrFfLqXsoNtQWDSOWvukTf_4kTSajYcZ6A'
}

=== Find by ID ===
Found: {
  name: { type: 'String', value: 'Test Record' },
  value: { type: 'Integer', value: 42 },
  id: 'BnOFgmD-9UI_QYVyCC9RJ9GBfsSlVx_7FNdILwIlRSM8JCo5Wc6LzrFfLqXsoNtQWDSOWvukTf_4kTSajYcZ6A',
  active: { type: 'Boolean', value: true }
}

=== Find with Query ===
Found documents: [
  {
    value: { type: 'Integer', value: 42 },
    id: 'BnOFgmD-9UI_QYVyCC9RJ9GBfsSlVx_7FNdILwIlRSM8JCo5Wc6LzrFfLqXsoNtQWDSOWvukTf_4kTSajYcZ6A',
    name: { value: 'Test Record', type: 'String' },
    active: { type: 'Boolean', value: true }
  }
]

=== Update Document ===
Updated: {
  active: { value: true, type: 'Boolean' },
  value: { value: 100, type: 'Integer' },
  name: { value: 'Updated Record', type: 'String' },
  id: 'BnOFgmD-9UI_QYVyCC9RJ9GBfsSlVx_7FNdILwIlRSM8JCo5Wc6LzrFfLqXsoNtQWDSOWvukTf_4kTSajYcZ6A'
}

=== Delete Document ===
Deleted document

✓ All CRUD operations completed successfully
✓ simple_crud.js completed successfully

=== Running ekoDB/ekodb-client/examples/javascript/simple_websocket.js ===
=== Simple WebSocket Operations (Direct API) ===

✓ Authentication successful

=== Inserting Test Data ===
✓ Inserted test record: qMNh7yc2QLzTicgzmmxdjkdQwKt5q-5363QVdfDiIp-l-khvePNdrHXMuj8jQ_HfvTDziQ5qVHcJNyiXhjcxIA

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
Response: {
  "type": "Success",
  "payload": {
    "data": [
      {
        "id": "qMNh7yc2QLzTicgzmmxdjkdQwKt5q-5363QVdfDiIp-l-khvePNdrHXMuj8jQ_HfvTDziQ5qVHcJNyiXhjcxIA",
        "active": {
          "value": true,
          "type": "Boolean"
        },
        "name": {
          "type": "String",
          "value": "WebSocket Test Record"
        },
        "value": {
          "value": 42,
          "type": "Integer"
        }
      }
    ]
  },
  "messageId": "1796350615319"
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

✅ Function saved: QP5-WbYkzlH_2jwLJhm1pzeBI1nmAgKajjTIdVIYABgIsWoLXK6p_hSgwfNee44de0OjYHwVsaNTfpQ1cxfRlw
📊 Found 5 active users

📝 Example 2: Parameterized Pagination with Limit/Skip

✅ Function saved: mG12MPjbfhLs2LJX2PdjjvZKud70Wp0fSnVjQUqUOECdLv3rmc8a99fH_QYcO2MIGJqcEeKHqcoBG4f1XvD9qQ
📊 Page 1: Found 3 users (limit=3, skip=0)
📊 Page 2: Found 2 users (limit=3, skip=3)

📝 Example 3: Multi-Stage Pipeline (Query → Group → Calculate)

✅ Function saved: iZ5wDVm0KnABzbem-Zgc4pSkgCBeIyWbfQ5ec3q6zhQ4snTbY3Az_CeAtXPsrMNWVOJpVTb9BJyeKqyaBx4W0g
📊 Pipeline Results: Filtered (age>20) → Grouped by status → 2 groups
   {"avg_score":{"value":60,"type":"Float"},"count":{"type":"Integer","value":5},"status":{"type":"String","value":"active"},"max_score":{"type":"Integer","value":100}}
   {"max_score":{"type":"Integer","value":90},"count":{"type":"Integer","value":5},"status":{"type":"String","value":"inactive"},"avg_score":{"type":"Float","value":50}}

📝 Example 4: Function Management

📋 Total functions: 16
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
cache:product:1: { value: { name: 'Product 1', price: 29.99 }, type: 'Object' }
cache:product:2: {
  type: 'Object',
  value: { name: 'Product 2', price: 39.989999999999995 }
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
Collection created with first record: pLHnUFWqEVaSzTNrwvHf4waDuvbOnS8ZD0ytG5CFyysB-mISwY_IsF8PuST7U_110D43ud0DMeXELk_zedAifw

=== List Collections ===
Total collections: 29
Sample collections: [
  'test_accounts',
  'chat_agent_configs__ek0_testing',
  'schema_users_client_ts',
  'chat_tasks__ek0_testing',
  'schema_documents_client_go'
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
Created Alice: $1000 - ID: 9WeSPib1IAzn3R4Ha9iPVHs1Xh_NwnaYofiKdME-7DpKATzg-84m2D1n_sdnHMOoXZDoLHA7qwDTdVMviG8N2w
Created Bob: $500 - ID: X-vYvee77K4qL22_ywAKzT7bTaf3LQOmtNsss6Un6Wk0is_6N3LxPrlv3dQYVM7QXX6jDT4EvNwbIhtbRtwtmw

=== Example 1: Begin Transaction ===
Transaction ID: 97e98d93-7954-4079-8f10-1dfac8d40aac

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
New transaction: 950b2dc2-735c-4e15-981a-05f314166f31
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: {"value":700,"type":"Integer"}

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
   ✅ Function saved: Ci2tOBrMnJkOsnofD9sjmpYelkHeKoKXetfa___7vdODAiHTb-hIj3CPBUeedcH1m12JY4erKyQ5OLeMsAGaEQ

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
   ✅ Function saved: 2Yr9v2O9KqytU3YCvtfO5QDry1z8DYnStqLYVklbTB0Bo8UiQe6NB197Bfon58rr2439Qo_a36NNKVHd1WPzKg

2️⃣ Calling Function (Query + Update + Verify)...
   ✅ Function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Status updated to: {"value":"active","type":"String"}
   📋 Name: {"value":"Alice Smith","type":"String"}

============================================================
📝 Function 3: Query + Update Credits + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: ZS1htLz4SenxLH3aBF6STaBupvLFjHHNwCugfUQCWoh-LLsdOrPHyOiwslbKBTBQFctyv_7sWBSddwC7oy5-ZQ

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
   ✅ Function saved: DjAI67H3-E6oHbeugkPqyCHGJD6JAcnfHIyEKtqcjnZDwrnXgKhHnnAEuO6ThWN5_OsOFNpnLYDWLGzsqm25DQ

2️⃣ Calling Function (Query + Delete + Verify)...
   ✅ Function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   📊 Before delete: Record existed (verified by first Query)
   ✅ After delete: Record successfully deleted (Query returned 0 records)

============================================================
🧹 Cleanup
============================================================
   ✅ Deleted function: Ci2tOBrMnJkOsnofD9sj...
   ✅ Deleted function: 2Yr9v2O9KqytU3YCvtfO...
   ✅ Deleted function: ZS1htLz4SenxLH3aBF6S...
   ✅ Deleted function: DjAI67H3-E6oHbeugkPq...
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
  Output: Document ID = tA3IKA8kkcLubXSXkJt6SnxY7x_EfMQdQXyNbERuZvxlFl0BGqcIzhF7MMEXkFsJqChX2_GYWv-8-HlLI2Qk8Q
  ✓ PASS: Document inserted

[Step 2] Verify document exists immediately
  Input: findById(tA3IKA8kkcLubXSXkJt6SnxY7x_EfMQdQXyNbERuZvxlFl0BGqcIzhF7MMEXkFsJqChX2_GYWv-8-HlLI2Qk8Q)
  Output: Found document with name = TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Verify document has expired
  Input: findById(tA3IKA8kkcLubXSXkJt6SnxY7x_EfMQdQXyNbERuZvxlFl0BGqcIzhF7MMEXkFsJqChX2_GYWv-8-HlLI2Qk8Q)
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
  Output: Document ID = xPbW6tVzjDLmpAg9On8F6yC4kso0JPPmLdqm7yFiEK4KUVj7fPsR633CPXSASoOGYu_DOPEpaVDb8z2K7lx7Hg
  ✓ PASS: Document inserted

[Step 2] Query to verify document exists
  Input: findById(xPbW6tVzjDLmpAg9On8F6yC4kso0JPPmLdqm7yFiEK4KUVj7fPsR633CPXSASoOGYu_DOPEpaVDb8z2K7lx7Hg)
  Output: Found document with name = WS TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Query to verify document has expired
  Input: findById(xPbW6tVzjDLmpAg9On8F6yC4kso0JPPmLdqm7yFiEK4KUVj7fPsR633CPXSASoOGYu_DOPEpaVDb8z2K7lx7Hg)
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

> @ekodb/ekodb-client@0.36.0 prepare
> npm run build


> @ekodb/ekodb-client@0.36.0 build
> tsc


up to date, audited 44 packages in 630ms

12 packages are looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

> @ekodb/ekodb-client@0.36.0 build
> tsc

✅ TypeScript client built!

added 1 package, removed 1 package, and audited 9 packages in 488ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.36.0 (prepare: npm run build)
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.

added 1 package, removed 1 package, and audited 13 packages in 510ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 3 packages have install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.36.0 (prepare: npm run build)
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
✓ Created session: 0YOilKt7Gvv-lRWpMYZAFWhnDJLNsxOwjI9KgSQjeB3B1KbA4DUH5cJmG6li0L39D7Gsf4d35XqZgDDZqYBYPA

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
✓ Created second session: PH8vPmGy-eBOPyp78rYM-BoQecKHuJOBytB-hVh0jkk7si8t2xwUbG3uLTqQZiOZo3Sd8igI04tfwndnZUnrnw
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
✓ Created session: no5tgiSOhfjENwo9Yf5vti54O-ehz8wnGTCczqvpCNAaB6wHntaLQDXsYbbRWi0fq_xGstou2TTZfuV_n7DtWQ

=== Sending Chat Message ===
Message ID: ecDjk-LtcfEzo4FWLBqpBgDRLz9-9JcoUiRlJA7dAPMhgvQmGxpfN8pri1w3-3B_tOASp3sNQ8Y1OBzB5DgclQ

=== AI Response ===
Available products and prices:

- **ekoDB** — **$99**
- **ekoDB Pro** — **$299**
- **ekoDB Cloud** — **$499**

=== Context Used (3 snippets) ===
  Snippet 1: {
  collection: 'client_chat_basic_js',
  record: {
    name: 'ekoDB Pro',
    description: 'Enterprise edition product with advanced features',
    id: 'FtZ1UhG40Q_7hgHMfivt_zdsbsBymuvub3K8Gml5w2GKK5LFEwBDJ9MlDyd0oKGXso1ZspnuKj2NPEQVcMx3vQ',
    price: 299
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 2: {
  collection: 'client_chat_basic_js',
  record: {
    name: 'ekoDB',
    price: 99,
    description: 'A high-performance database product with AI capabilities',
    id: 'nKxY4HSidUTlxi8zKDZ8Oa9dX4b_SC2nazNBZQ457KqM87LaVUHQ-tg0qwDKYNyjXkdWTsb4lZYi3CW-dhxW0g'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 3: {
  collection: 'client_chat_basic_js',
  record: {
    price: 499,
    name: 'ekoDB Cloud',
    description: 'Fully managed cloud database service product',
    id: 'slFToCrCWxQfo06ZBrNzv3Pd9Qd0zj8yCvWKTYIFYWlLv5A4em_Z4NSBOCQKthBkBjVhphKLgWlLdkcpmB93FQ'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}

Execution Time: 700ms

=== Token Usage ===
Prompt tokens: 13722
Completion tokens: 41
Total tokens: 13763

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
✓ Client created

=== List Chat Models ===
Available chat models by provider:
  openai:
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
  gemini:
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

=== Get Specific Provider Models ===
OpenAI models: gpt-5.4-mini-2026-03-17, gpt-image-2, gpt-5.4-pro, gpt-realtime-mini-2025-12-15, text-embedding-ada-002, gpt-4o-mini-tts, gpt-4o-2024-08-06, o3, gpt-realtime-2.1, gpt-4.1, gpt-5.5, text-embedding-3-large, gpt-6-sol, gpt-live-1.1, gpt-5-nano-2025-08-07, gpt-audio-mini, gpt-4o-mini-tts-2025-03-20, gpt-5.2, gpt-4.1-mini-2025-04-14, gpt-4.1-2025-04-14, gpt-4o-mini-2024-07-18, gpt-5.4-nano-2026-03-17, gpt-4o-transcribe, gpt-image-2.5-flare, gpt-6.1-sol, gpt-6.2-sol-healthcare, o3-2025-04-16, gpt-5.2-2025-12-11, gpt-4.1-mini, gpt-4o-mini, gpt-image-2.5-sunburst, gpt-image-2.5-flare-2026-09-08, gpt-6-luna, gpt-6-astra-healthcare, gpt-realtime-2.1-mini, tts-1, gpt-5-mini, omni-moderation-2024-09-26, gpt-5-mini-2025-08-07, gpt-realtime-2025-08-28, gpt-5.4-2026-03-05, gpt-live-transcribe, gpt-5-nano, gpt-5.6-luna, gpt-image-2.5-sunburst-2026-09-08, gpt-image-2.6-flare, gpt-4o-2024-11-20, omni-moderation-latest, gpt-realtime, tts-1-hd, gpt-realtime-1.5, gpt-realtime-2, gpt-5-search-api, gpt-5.5-2026-04-23, gpt-5.1, whisper-1, gpt-5.4-mini, gpt-5-pro, gpt-realtime-whisper, gpt-5.2-pro, gpt-live-1, gpt-image-2.6-sunburst, tts-1-hd-1106, gpt-realtime-mini, gpt-5.4, gpt-4o-transcribe-diarize, gpt-5.1-2025-11-13, gpt-5.6-terra, text-embedding-3-small, gpt-audio-1.5, gpt-6-astra, gpt-6.1-terra, gpt-6.1-sol-healthcare, gpt-6.2-sol, gpt-4o, gpt-4o-mini-tts-2025-12-15, gpt-image-2-2026-04-21, gpt-4o-mini-transcribe, gpt-audio, gpt-5.4-nano, gpt-5.3-codex, gpt-5, gpt-audio-mini-2025-12-15, gpt-transcribe, gpt-5-search-api-2025-10-14, gpt-4o-mini-transcribe-2025-12-15, gpt-5-2025-08-07, tts-1-1106, gpt-5.5-pro, gpt-5-pro-2025-10-06, chat-latest, gpt-5.2-pro-2025-12-11, gpt-4o-mini-transcribe-2025-03-20, gpt-audio-2025-08-28, gpt-5.4-pro-2026-03-05, gpt-realtime-translate, gpt-5.6-sol, gpt-5.5-pro-2026-04-23, gpt-6.2-astra, gpt-6.2-astra-healthcare

=== Get Anthropic Models ===
Anthropic models: claude-fable-5-2, claude-haiku-5-5, claude-sonnet-5-5, claude-opus-5-5, claude-fable-5-1, claude-opus-5, claude-sonnet-5, claude-fable-5, claude-opus-4-8, claude-opus-4-7, claude-sonnet-4-6, claude-opus-4-6, claude-opus-4-5-20251101, claude-haiku-4-5-20251001

=== Get Non-Existent Provider ===
Expected error for non-existent provider: EkoDBApiError: Request failed with status 404: {"error":"Unknown provider 'nonexistent_provider_xyz'","error_kind":"unknown_provider"}

✓ Chat Models example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: yO7IMNzmxBp-5jUqxEMvV5Bv6X6kIPtD_XcG-nJ1fSmOT3ccsa3wanQu4H53HWzt3bT4tzpUFOfAlIB4jhADhg

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, described as a high-performance database product, priced at **$99**.

✓ Message 2 sent
  Response: ekoDB costs **$99**.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: iUi30gaB3v1nAbt1MrP6NIbbutIJ8W4EiWb4bjZ3akaXBVokvz0NbD-3ZLk3ZMnU52_eB_F2jpa74O-ZonZPng
  Parent: yO7IMNzmxBp-5jUqxEMvV5Bv6X6kIPtD_XcG-nJ1fSmOT3ccsa3wanQu4H53HWzt3bT4tzpUFOfAlIB4jhADhg

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: iUi30gaB3v1nAbt1MrP6NIbbutIJ8W4EiWb4bjZ3akaXBVokvz0NbD-3ZLk3ZMnU52_eB_F2jpa74O-ZonZPng (Untitled)
  Session 2: yO7IMNzmxBp-5jUqxEMvV5Bv6X6kIPtD_XcG-nJ1fSmOT3ccsa3wanQu4H53HWzt3bT4tzpUFOfAlIB4jhADhg (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: iUi30gaB3v1nAbt1MrP6NIbbutIJ8W4EiWb4bjZ3akaXBVokvz0NbD-3ZLk3ZMnU52_eB_F2jpa74O-ZonZPng

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: vBtB65OMbfewVOceIgVrOJ2GgEFYde103F_mhe5uGv9LL9vWyDPrwRMReiDmjsXDbvijhfJT4HXniobzOIlohQ

=== List Collections ===
Total collections: 29
Sample collections: test_accounts,chat_agent_configs__ek0_testing,schema_users_client_ts,chat_tasks__ek0_testing,schema_documents_client_go

=== Count Documents ===
Document count: 1

=== Delete Collection ===
Collection deleted successfully

=== Verify Deletion ===
Collection still exists: false

✓ All collection management operations completed successfully
✓ Client created

=== Insert Document with TTL (1 hour) ===
✓ Inserted document: GZ9WTDDlCJ6_YxZBcWkSCZjpb3lhAPjdJPDI5Bc77-f1hXzAPBFGUsVymGSIvKEhXYfjdPI23qSDUIfz4qzRmg

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: tczeTJInf1YzZtx6B952bl7JyczitTRkItuFbrXSG1zR1twCbxHeKdYw3fqhcKJbS64X-6NWr554I4byad9Hng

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
✓ Edge cache script created: tm3n43I9KHDYg9dg6yQkZXvcbvxiavlk1RPnp2j6B9Mb1tkqoiCzrNeZXWD1lrl7EosIQOSmuMBNNvCioNgO3w

Call 1: Cache miss (fetches from API)
Response time: 119ms
Result: {
  "records": [
    {
      "value": {
        "value": {
          "timezone_abbreviation": "GMT",
          "elevation": 32,
          "utc_offset_seconds": 0,
          "timezone": "GMT",
          "latitude": 40.710335,
          "generationtime_ms": 0.02372264862060547,
          "current": {
            "time": "2026-12-04T02:15",
            "interval": 900,
            "temperature_2m": 8.5
          },
          "longitude": -73.99308,
          "current_units": {
            "interval": "seconds",
            "temperature_2m": "°C",
            "time": "iso8601"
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

Call 2: Cache hit (served from ekoDB)
Response time: 1ms (119x faster!)
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "timezone_abbreviation": "GMT",
          "elevation": 32,
          "utc_offset_seconds": 0,
          "timezone": "GMT",
          "latitude": 40.710335,
          "generationtime_ms": 0.02372264862060547,
          "current": {
            "time": "2026-12-04T02:15",
            "interval": 900,
            "temperature_2m": 8.5
          },
          "longitude": -73.99308,
          "current_units": {
            "interval": "seconds",
            "temperature_2m": "°C",
            "time": "iso8601"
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
   ⏱️  Duration: 73ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "company": {
        "bs": "harness real-time e-markets",
        "catchPhrase": "Multi-layered client-server neural-net",
        "name": "Ro...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "company": {
        "bs": "harness real-time e-markets",
        "catchPhrase": "Multi-layered client-server neural-net",
        "name": "Romaguera-Crona"
      }...
   🚀 Cache speedup: 73.0x faster!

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
   1. Bookshelf - $149 (⭐4.1)
   2. USB-C Cable - $19 (⭐4.3)
   3. Wireless Mouse - $29 (⭐4.5)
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
   Vector databases store and index embeddings—numerical representations of text, images, audio, or other data—so you can find items that are *similar in meaning or content*, not just exact matches.

Key benefits:

- **Semantic search:** Finds relevant results even when the query uses different words from the source.
- **Fast similarity search at scale:** Specialized indexes, often using approximate nearest-neighbor algorithms, make searches over large embedding collections practical.
- **Useful for AI applications:** They can retrieve relevant context for retrieval-augmented generation (RAG), recommendations, deduplication, and multimodal search.
- **Metadata filtering:** Many support combining similarity search with filters such as date, category, or access permissions.
- **Integrated data management:** They can handle embedding storage, indexing, updates, and search in one system.

They’re most useful when similarity is more important than exact matching. For applications that also need precise keyword search, combining vector search with traditional text search can work better.
⏱️  Execution time: 0ms

📝 Example 2: Generate Embeddings

✅ Embedding function saved
📊 Generated embeddings for 3 articles
   1. "Getting Started with ekoDB" - 1536D vector
   2. "Draft Article" - 1536D vector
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

✅ Function saved: _EHjF084C2WQoRHpTB-RAIO7Sc7yLLmrDTIr7mdVJ7qUShEzufQCOnKs55YiIuJiJH5RH0RVTBdeqgSCNxNFLQ
📊 Found 2 product groups
   {"category":{"type":"String","value":"Electronics"},"count":{"type":"Integer","value":3},"avg_price":{"type":"Float","value":575.6666666666666}}
   {"avg_price":{"value":474,"type":"Float"},"category":{"type":"String","value":"Furniture"},"count":{"type":"Integer","value":2}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {"count":{"value":2,"type":"Integer"},"category":{"type":"String","value":"Furniture"}}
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
   user: 70.0 (7 users)
   admin: 20.0 (3 users)
⏱️  Execution time: 0ms

📝 Example 4: Top Users by Score

✅ Function saved
📊 Users (showing first 5 of 10):
   1. User 8 - Score: 80
   2. User 9 - Score: 90
   3. User 3 - Score: 30
   4. User 2 - Score: 20
   5. User 10 - Score: 100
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

✅ Inserted order: BGQEDfwJ_YCdeq7Elr1wqev3sYdwgZ537YXWUqsZTzHG393nSqgK110ppPdcjWVu3EIQGzHAz64A7aVcMPhOqA
✅ Inserted 2 products with wrapped types

📝 Example 2: Function with Wrapped Type Parameters

✅ Function saved: rp30WF2ZKTk0ykUPQCUs55WSbxzK9WbdTBYb2rSADidO51ky21Gh6hcOa76vK0pkqKHr1371OtSOKTpbIUoklg
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"type":"Object","value":{"userId":"user_abc","role":"admin"}}
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: E3Et-5vw8ECXkDE7zkGTes2s3fjNA1fvYu3VxUpQVPR6izstSB8rfuunTfjNHuzDa9_zKsyrDqYaxE7wSw179w
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 6: Combined Wrapped Types + KV Function

✅ Function saved: btra0XOXG9oLAHvieyfseURohpx3BPHO9QBzshjRtuztRxfhv4WI2HMEokXO8QLVFQyDshhLFE3AYUzM-QiQ5Q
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
   2. Database Design Principles (Database)
   3. Natural Language Processing (AI)
   4. Getting Started with ekoDB (Database)
   5. Vector Databases Explained (Database)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   Database: 3 documents
   AI: 2 documents
⏱️  Execution time: 0ms

📝 Example 3: Select Specific Fields

✅ Function saved
📊 Document titles (5 docs):
   1. Introduction to Machine Learning
   2. Database Design Principles
   3. Natural Language Processing
   4. Getting Started with ekoDB
   5. Vector Databases Explained
⏱️  Execution time: 0ms

📝 Example 4: Project Document Fields

✅ Function saved
📊 Projected documents (showing first 3):
   1. Introduction to Machine Learning
   2. Database Design Principles
   3. Natural Language Processing
⏱️  Execution time: 0ms

📝 Example 5: All Document Fields

✅ Function saved
📊 All documents (5 total, showing first 2):
   1. Introduction to Machine Learning (AI)
   2. Database Design Principles (Database)
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search function examples completed!
🚀 ekoDB Functions Example (JavaScript Client)

✅ Client initialized (token exchange automatic)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

ℹ️  Function 'get_active_users_client_js' already existed — updated instead
✅ Function saved: q3GiTvoRsIWOVIJE2klI7QRnr5kFUeTwYm3YGHYhZnxrh-LRP1tQjpHSVRn1d5OeTO6SHOuhOWYIqsww4Ib3EQ
📊 Found 5 records
⏱️  Execution time: 0ms

📝 Example 2: Parameterized Function

✅ Function saved
📊 Found 3 users (limited)
⏱️  Execution time: 0ms

📝 Example 3: Aggregation Function

✅ Function saved
📊 Statistics: 2 groups
   {"count":{"type":"Integer","value":5},"avg_score":{"type":"Float","value":50},"status":{"value":"inactive","type":"String"}}
   {"avg_score":{"value":60,"type":"Float"},"status":{"type":"String","value":"active"},"count":{"value":5,"type":"Integer"}}
⏱️  Execution time: 0ms

📝 Example 4: Function Management

📋 Total functions: 15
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
Retrieved value: { type: 'Object', value: { username: 'john_doe', userId: 123 } }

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
  value: { price: 49.989999999999995, name: 'Product 3' }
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
  2. Score: 13.200, Matched: title, bio
  3. Score: 13.200, Matched: title, bio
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
  1. Score: 0.762, Matched:
  2. Score: 0.761, Matched:
  3. Score: 0.740, Matched:

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.505, Matched: content, title
  2. Score: 0.905, Matched: title, content
  3. Score: 0.296, Matched:

8. Case-sensitive search:
Found 1 results (case-sensitive)
  1. Score: 13.200, Matched: bio, skills

=== Cleanup ===
✅ Deleted test collections

✅ Search examples completed!
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: {
  id: '4e48EJko8U1pJkDpKLa1BTckRoOuZKvg65JmLTL6ZyWYtmuReYbbtXXbkIy4CO3d6uzgZ3YubrnMPU6NwB0DEA'
}

=== Find by ID ===
Found: {
  value: { value: 42, type: 'Integer' },
  active: { type: 'Boolean', value: true },
  id: '4e48EJko8U1pJkDpKLa1BTckRoOuZKvg65JmLTL6ZyWYtmuReYbbtXXbkIy4CO3d6uzgZ3YubrnMPU6NwB0DEA',
  name: { type: 'String', value: 'Test Record' }
}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {
  value: { type: 'Integer', value: 100 },
  id: '4e48EJko8U1pJkDpKLa1BTckRoOuZKvg65JmLTL6ZyWYtmuReYbbtXXbkIy4CO3d6uzgZ3YubrnMPU6NwB0DEA',
  name: { value: 'Updated Record', type: 'String' },
  active: { type: 'Boolean', value: true }
}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: 8-qS-h4lTXy7yVCss13xSW0Qi1bY0VIu2nU8Jnq5ojh8abLlV0wSTcH1L9YD6GeKY4qxucDDM11Vji2_4Qh2vQ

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
✓ Created native SWR script: github_user_native_js (rFirwbp2YH_-JatNNLwyPR2N8zW1xCALU8F5k0TAQUJi1uKWL1UwpgduoQARDnggeGlaGOJSbyDMfN38Br9dvQ)

First call (cache miss - will fetch from GitHub API):
  Response time: 148ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 2ms
  Speedup: 74.0x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_js (Xv8XQI2XYnmODbzpmLI0qYvmT67nPgTG-FSL0t7lueK-MiaVq9WzybrauWTKIaue8-_L6LO0c6JEIRghS1fbUg)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_js' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_js (SlnD74OwF3lN-6JCc1Q1ehOnUph3OBJqPfVUHeGsMc1pJChMxzv5irJlBFTW7LVaWLbED7Hzu_Qx-1CTR2jQVg)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_js' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_js (aoiZ5vwIUXndvgUCksR7i1SXJ6OEsUBCRoWjXHWFWJooHmPfXSNkGmGlvD7Hf6n9_IFRUSOv-xW4aIZFjE3tSw)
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
✓ Created SWR script: fetch_api_user_js_37779_1796350675556 (o1uzl_JWY9Xp75FcU27niUNJxWc8WPoc-sFHkl52xw9JsJp7kVaTjV775Xf1cdbuVB94cltJMBV0f5kneF_p7w)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "website": "hildegard.org",
          "name": "Leanne Graham",
          "email": "Sincere@april.biz",
          "id": 1,
          "phone": "1-770-736-8031 x56442",
          "address": {
            "city": "Gwenborough",
            "street": "Kulas Light",
            "zipcode": "92998-3874",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            },
            "suite": "Apt. 556"
          },
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "username": "Bret"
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
✓ Lightning fast cache hit

=== SWR Pattern Summary ===
✅ Cache miss → Fetch from API → Store in ekoDB
✅ Cache hit → Instant response from ekoDB
✅ TTL handles automatic cache invalidation
🧹 Cleaning up...
✓ Cleanup complete

✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: K1sXl-xoaoqzno6ZtMJ30Li-jyCvuXYpC4UPnEzPtmdtLRG2L8YWiMAkrbgPZBQkOuhqtSGjrFJuu5y79SYNcg
Created Bob: $500 - ID: xSU0IoEGTGPgmQvwHiX9BlAJPyFDDwG20IrraUBEst_jTN5_K9L45ua1lVIMDNXCRs7EEDBTgOfV3HsU8l8y9g

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): c4eae652-154b-4f79-88dd-30b60313e7ea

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
New transaction: 0490b8f8-9718-4af3-8824-8d79b8c289fa
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: rOkxHG88C8XQf-586LUhuyAtYkqiGpLClRUS6xVkS3P_UWVa3m6bepDl1Cik3d8b-a1C3Qkv83zrAVHYYTL-wg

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
Inserted: fhDUidaPn_NY89zcnrGx6S-yOqY83-qEaLcj8i5tOVndHocqIT2bFXouCP_3F2UnZSb2R33KtqIbQAt7gUfb2A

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
✓ Created session: X_8WStSTit5flwL0_JlKw3Z_4n_u8WCMibGgGhJHig7HxQPcV3qr4I82EfYkp6AFXF-87KZ-QhFMoxCRw2JTog

=== Sending Initial Message ===
✓ Message sent
  Response: The available product shown is **ekoDB** — a high-performance database product priced at **$99**.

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
✓ Created second session: N2zRSKUT-zpPR5DH-U1ZYz1LmYbjW_o78SMiHKyxit9-44K-dyJ3U8iKIGW4TR6euO5O6JRJg_FP_fg4nK97xw
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: X_8WStSTit5flwL0_JlKw3Z_4n_u8WCMibGgGhJHig7HxQPcV3qr4I82EfYkp6AFXF-87KZ-QhFMoxCRw2JTog
✓ Deleted chat session: N2zRSKUT-zpPR5DH-U1ZYz1LmYbjW_o78SMiHKyxit9-44K-dyJ3U8iKIGW4TR6euO5O6JRJg_FP_fg4nK97xw
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: gRD4FdB8ZWqckLiR-K_uFdbvRbXwiPxLIgc8_I0KSdISKyiywDj3K41L9hyzHiA5yt6TnOp42bwpy326xdmZJA

=== Sending Chat Message ===
Message ID: yenUPwwGQ4y96-HWSjzrh42B6TRedbV01X0KHycJk7t_1qajuXgnnQLQPsuC4eudoIZIHE9qvGzyy9Od_qFvcg

=== AI Response ===
- **ekoDB** — $99
- **ekoDB Pro** — $299
- **ekoDB Cloud** — $499

=== Context Used (3 snippets) ===
  Snippet 1: {
  collection: 'client_chat_basic_ts',
  record: {
    id: 'Ak-9j_H7ZKZVq-6oEbU7X8VagdGUlzLwm7dIh7zmWk35mR_fQ94nTslE_GGlFWePMuX7Xoftd86ViBlNwd_rUg',
    name: 'ekoDB Pro',
    price: 299,
    description: 'Enterprise edition product with advanced features'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 2: {
  collection: 'client_chat_basic_ts',
  record: {
    description: 'Fully managed cloud database service product',
    price: 499,
    name: 'ekoDB Cloud',
    id: 'Ir9apPx0tTAOQtjjsY4iSF0w4CsYl2_9o2Tfclpd1pnCuR1Thft0Km03jDCFIAtPmZ8qVybLf6rjdfnI4-L09A'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 3: {
  collection: 'client_chat_basic_ts',
  record: {
    id: 'O-yllLzK_SKhgEiM3TfDV7lER1mR4mEyZpoMnkalvfO4XGzKXUfDpfdjvq8hzjU6xvLMr8CEzGZkD6ctn6HWqQ',
    price: 99,
    name: 'ekoDB',
    description: 'A high-performance database product with AI capabilities'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}

Execution Time: 2653ms

=== Token Usage ===
Prompt tokens: 41607
Completion tokens: 169
Total tokens: 41776

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
=== ekoDB Chat Message Stream (SSE) Example (TypeScript) ===

Created session: lLuKDHIBFo8JHD6hEBONgMXPzJM8zHEe9aGNDVBpgtA9DV2Ez5ntVdLuPpFyij7EL021YjXNELxFDYtpfTSfKg

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}“ekoDB” can refer to more than one project. If you mean the software database, it’s a lightweight database project; the exact features depend on which ekoDB you’ve seen. Share a link or where you encountered the name, and I can identify it more precisely.

--- Stream complete ---
Message ID: 4E8noQq_vKkFsfEsAhVwsFIlIvdeAl8DAMi0PsdPRm8FgC47UEh47fnzEZpJdEJRxlfO0coe_yn8Su248AveTw
Execution time: 5567ms
Context window: 128000 tokens

✓ Chat message stream example completed
✓ Client created

=== List Chat Models ===
Available chat models by provider:
  openai:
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
  gemini:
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

=== Get Specific Provider Models ===
OpenAI models: gpt-5.4-mini-2026-03-17, gpt-image-2, gpt-5.4-pro, gpt-realtime-mini-2025-12-15, text-embedding-ada-002, gpt-4o-mini-tts, gpt-4o-2024-08-06, o3, gpt-realtime-2.1, gpt-4.1, gpt-5.5, text-embedding-3-large, gpt-6-sol, gpt-live-1.1, gpt-5-nano-2025-08-07, gpt-audio-mini, gpt-4o-mini-tts-2025-03-20, gpt-5.2, gpt-4.1-mini-2025-04-14, gpt-4.1-2025-04-14, gpt-4o-mini-2024-07-18, gpt-5.4-nano-2026-03-17, gpt-4o-transcribe, gpt-image-2.5-flare, gpt-6.1-sol, gpt-6.2-sol-healthcare, o3-2025-04-16, gpt-5.2-2025-12-11, gpt-4.1-mini, gpt-4o-mini, gpt-image-2.5-sunburst, gpt-image-2.5-flare-2026-09-08, gpt-6-luna, gpt-6-astra-healthcare, gpt-realtime-2.1-mini, tts-1, gpt-5-mini, omni-moderation-2024-09-26, gpt-5-mini-2025-08-07, gpt-realtime-2025-08-28, gpt-5.4-2026-03-05, gpt-live-transcribe, gpt-5-nano, gpt-5.6-luna, gpt-image-2.5-sunburst-2026-09-08, gpt-image-2.6-flare, gpt-4o-2024-11-20, omni-moderation-latest, gpt-realtime, tts-1-hd, gpt-realtime-1.5, gpt-realtime-2, gpt-5-search-api, gpt-5.5-2026-04-23, gpt-5.1, whisper-1, gpt-5.4-mini, gpt-5-pro, gpt-realtime-whisper, gpt-5.2-pro, gpt-live-1, gpt-image-2.6-sunburst, tts-1-hd-1106, gpt-realtime-mini, gpt-5.4, gpt-4o-transcribe-diarize, gpt-5.1-2025-11-13, gpt-5.6-terra, text-embedding-3-small, gpt-audio-1.5, gpt-6-astra, gpt-6.1-terra, gpt-6.1-sol-healthcare, gpt-6.2-sol, gpt-4o, gpt-4o-mini-tts-2025-12-15, gpt-image-2-2026-04-21, gpt-4o-mini-transcribe, gpt-audio, gpt-5.4-nano, gpt-5.3-codex, gpt-5, gpt-audio-mini-2025-12-15, gpt-transcribe, gpt-5-search-api-2025-10-14, gpt-4o-mini-transcribe-2025-12-15, gpt-5-2025-08-07, tts-1-1106, gpt-5.5-pro, gpt-5-pro-2025-10-06, chat-latest, gpt-5.2-pro-2025-12-11, gpt-4o-mini-transcribe-2025-03-20, gpt-audio-2025-08-28, gpt-5.4-pro-2026-03-05, gpt-realtime-translate, gpt-5.6-sol, gpt-5.5-pro-2026-04-23, gpt-6.2-astra, gpt-6.2-astra-healthcare

=== Get Anthropic Models ===
Anthropic models: claude-fable-5-2, claude-haiku-5-5, claude-sonnet-5-5, claude-opus-5-5, claude-fable-5-1, claude-opus-5, claude-sonnet-5, claude-fable-5, claude-opus-4-8, claude-opus-4-7, claude-sonnet-4-6, claude-opus-4-6, claude-opus-4-5-20251101, claude-haiku-4-5-20251001

=== Get Non-Existent Provider ===
Expected error for non-existent provider: EkoDBApiError: Request failed with status 404: {"error":"Unknown provider 'nonexistent_provider_xyz'","error_kind":"unknown_provider"}

✓ Chat Models example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: gxhCB5hmkthU_n58SsZV95leLLGR4Cz0WD5WxeKwcjcWfCePX3FAfpnpMaTm8Y_-i_LbUOXcJ6CM5LN06LvShQ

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
✓ Created branch: QUiUJaFQpRsLACvYiF88oixj6qJ_inzMXmsJ-M2CmjeI1GvCpVlbNFD-_afH_3C4k8-vVeQcuJiYGBV5Taq_Lw
  Parent: gxhCB5hmkthU_n58SsZV95leLLGR4Cz0WD5WxeKwcjcWfCePX3FAfpnpMaTm8Y_-i_LbUOXcJ6CM5LN06LvShQ

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: QUiUJaFQpRsLACvYiF88oixj6qJ_inzMXmsJ-M2CmjeI1GvCpVlbNFD-_afH_3C4k8-vVeQcuJiYGBV5Taq_Lw (Untitled)
  Session 2: gxhCB5hmkthU_n58SsZV95leLLGR4Cz0WD5WxeKwcjcWfCePX3FAfpnpMaTm8Y_-i_LbUOXcJ6CM5LN06LvShQ (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: QUiUJaFQpRsLACvYiF88oixj6qJ_inzMXmsJ-M2CmjeI1GvCpVlbNFD-_afH_3C4k8-vVeQcuJiYGBV5Taq_Lw

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: xDICo3BJGCZmk9vargBleXQEpR3LxEKkB_lHW41xmyDXM4r5iC6-Dmg1GGy8EfRUukkSgTvUXdVr3ODVKj-5tw

=== List Collections ===
Total collections: 29
Sample collections: test_accounts,chat_agent_configs__ek0_testing,schema_users_client_ts,client_collection_management_ts,chat_tasks__ek0_testing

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
  POST /api/functions/conc_demo_pay_ts_43392_1796350695161 { "idempotency_key": "...", "amount": 100 }
  POST /api/functions/conc_demo_rl_fail_ts_43392_1796350695161 { "user_id": 42 }
  POST /api/functions/conc_demo_rl_skip_ts_43392_1796350695161 { "user_id": 42 }
  POST /api/functions/conc_demo_lock_ts_43392_1796350695161 { "resource": "queue:drain" }

✓ Cleaned up demo functions
=== ekoDB Convenience Methods Example ===

=== Native Object Creation ===
✓ Created record with plain object: {
  id: '634ZDNUJJjsME70n0394FBYGPVB_48e4BTKPZCiFBgtTxdCp8-Ssc6fIuDkBVIYj8Bh9ivbbnapGq1jYInwqKw'
}

=== Upsert Operation ===
✓ First upsert (update): {
  active: { value: true, type: 'Boolean' },
  name: { value: 'Alice Johnson', type: 'String' },
  id: '634ZDNUJJjsME70n0394FBYGPVB_48e4BTKPZCiFBgtTxdCp8-Ssc6fIuDkBVIYj8Bh9ivbbnapGq1jYInwqKw',
  age: { type: 'Integer', value: 29 },
  email: { type: 'String', value: 'alice.j@newdomain.com' }
}
✓ Second upsert (insert): { id: 'new-user-id' }

=== Find One Operation ===
✓ Found user by email: {
  email: { value: 'alice.j@newdomain.com', type: 'String' },
  id: '634ZDNUJJjsME70n0394FBYGPVB_48e4BTKPZCiFBgtTxdCp8-Ssc6fIuDkBVIYj8Bh9ivbbnapGq1jYInwqKw',
  name: { type: 'String', value: 'Alice Johnson' },
  age: { type: 'Integer', value: 29 },
  active: { type: 'Boolean', value: true }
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
✓ Inserted document: o1U_-TpR1LBPR7NSuB8S3EO1qd_t1OSIdIS3d7up8aya72RV_GDfqyrD-01M9acFDvaDoIzVseWocemi6XU-Fg

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: lT-TuGyw-10GYYYooBaACgaBzEU_vf_mbHDMumE5jJVUTZwZsLeSVLeoNw5n5F4-keNeX4F1fgzL2J35x5FpIg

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
✓ Edge cache script created: vLnJ9dt1GnbLVLjgvoaTY8HaVVJT7-C5YhKQPrnhcCc0avje-n3U7uwwIqQZd2_6KpCiCWmc5XLAHIep8btfOg

Call 1: Cache miss (fetches from API)
Response time: 64ms
Result: {
  "records": [
    {
      "value": {
        "value": {
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "address": {
            "street": "Kulas Light",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "suite": "Apt. 556",
            "city": "Gwenborough",
            "zipcode": "92998-3874"
          },
          "website": "hildegard.org",
          "username": "Bret",
          "email": "Sincere@april.biz",
          "company": {
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net"
          },
          "id": 1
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
Response time: 1ms (64x faster!)
Result: {
  "records": [
    {
      "value": {
        "value": {
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "address": {
            "street": "Kulas Light",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "suite": "Apt. 556",
            "city": "Gwenborough",
            "zipcode": "92998-3874"
          },
          "website": "hildegard.org",
          "username": "Bret",
          "email": "Sincere@april.biz",
          "company": {
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net"
          },
          "id": 1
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
   ⏱️  Duration: 57ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "address": {
        "zipcode": "92998-3874",
        "street": "Kulas Light",
        "city": "Gwenborough",
        "suite": "Apt. 556",
        "geo": {
        ...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "address": {
        "zipcode": "92998-3874",
        "street": "Kulas Light",
        "city": "Gwenborough",
        "suite": "Apt. 556",
   ...
   🚀 Cache speedup: 57.0x faster!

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
   {"avg_price":{"value":367,"type":"Float"},"category":{"type":"String","value":"Electronics"},"count":{"type":"Integer","value":5}}
   {"category":{"value":"Furniture","type":"String"},"avg_price":{"value":365.6666666666667,"type":"Float"},"count":{"type":"Integer","value":3}}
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
   Vector databases store and search **embeddings**—numerical representations of text, images, audio, or other data. Their main benefits are:

- **Semantic search:** Find items by meaning or similarity, even when they don’t share exact keywords.
- **Better retrieval for AI:** Supply relevant documents or records to large language models, commonly in retrieval-augmented generation (RAG).
- **Support for varied data:** Search across content such as documents, images, and audio once it’s converted to embeddings.
- **Efficient similarity search at scale:** Specialized indexes make nearest-neighbor searches faster across large collections.
- **Combined filtering:** Many systems let you pair similarity search with metadata filters, such as date, category, or access permissions.

They’re most useful when similarity of meaning matters; traditional databases are often a better fit for exact-match queries and structured data.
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

✅ Function saved: SPiw0oECUfcN10brB2vVUE9eLbb_IrIBs-iJVicpHRtTnwMbi0mL3J1bjKXoc4R_sv0346IKXG_i2fPOUQsIRA
📊 Found 2 product groups
   {"count":{"value":2,"type":"Integer"},"category":{"type":"String","value":"Furniture"},"avg_price":{"type":"Float","value":474}}
   {"avg_price":{"type":"Float","value":575.6666666666666},"count":{"type":"Integer","value":3},"category":{"type":"String","value":"Electronics"}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {"count":{"value":2,"type":"Integer"},"category":{"type":"String","value":"Furniture"}}
   {"category":{"type":"String","value":"Electronics"},"count":{"type":"Integer","value":3}}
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
   {"avg_score":{"type":"Float","value":20},"role":{"value":"admin","type":"String"},"count":{"type":"Integer","value":3}}
   {"role":{"type":"String","value":"user"},"avg_score":{"type":"Float","value":70},"count":{"value":7,"type":"Integer"}}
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

✅ Inserted order: UIJNBkGfZ4n1rAHyA08QGVT3YpG5biKRD9G3EwzWfqJGqlxgABg7gDPCvzqqEy9mgbNBoiuw9v4wLYISc9sYJQ
✅ Inserted 2 products with wrapped types

📝 Example 2: UserFunction with Wrapped Type Parameters

✅ Function saved: PcHLI4YbQpi9xncaRHil3cZVhQ-N-NBkgAyELuGD_J5JBDDPHiY-JB38KtnkSzqpusOTpIXXNSbmISv1oW4xsA
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"value":{"userId":"user_abc","role":"admin"},"type":"Object"}
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: 7Snon6kXz3dq9vifLg2pInJuZ4KRuJsU1mYJJvtiJa0CcTrlHzwRZiAZsxI7zvF5HkYvDszE8UzyRAQTv2QcVQ
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 6: Combined Wrapped Types + KV Function

✅ Function saved: lT_9Qlav-8_-H85A6aTqnglcHLIqmNdk5EL98MN781QayudOyEE9dZWpQnwAOm-B8iSV7WXCreMh_tb4ovM2Dg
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
   1. Vector Databases Explained (Database)
   2. Natural Language Processing (AI)
   3. Getting Started with ekoDB (Database)
   4. Database Design Principles (Database)
   5. Introduction to Machine Learning (AI)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   {"category":{"value":"AI","type":"String"},"count":{"value":2,"type":"Integer"}}
   {"category":{"type":"String","value":"Database"},"count":{"value":3,"type":"Integer"}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search script examples finished!
🚀 ekoDB Functions Example (TypeScript)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

ℹ️  Function 'get_active_users_client_ts' already existed — updated instead
✅ Function saved: smCFz2xXkaXbIKrCeCxVZ1dodBk4FvD0z3ieo786X85uzyxRFHLI_X2jjSU22KWMr2Q5I8cAwB-wy2aeNRd7fg
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: JSGycNnVXlpXf6Jm6WCdWJhWIZr3LeTSkQmJqJLENLhSVz_ZXoAV5-t-H8qmWNtC8OJV1MynBUmC2mHvn-p3IA
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: X8Gbtv1CRb3tshc1pUibb7rPVXTM3GCPcMEkEmiWz7V7S5AOZcnOv7f8oaGXN7_bbRCXSki42EHRWtmx17O1xQ
📊 Statistics: 2 groups
   {"status":{"type":"String","value":"active"},"avg_score":{"type":"Float","value":60},"count":{"type":"Integer","value":5}}
   {"status":{"value":"inactive","type":"String"},"count":{"type":"Integer","value":5},"avg_score":{"type":"Float","value":50}}

📝 Example 4: UserFunction Management

📋 Total scripts: 17
🔍 Retrieved script: Get Active Users
✏️  function updated
🗑️  function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.

✅ All examples completed!
=== ekoDB Goal Template CRUD Example (TypeScript) ===

--- Creating goal template ---
Created template: Data Migration (id: mJJNFcXzTnibFLC8_JH2HF2ufc0ECiSgvsdMGT5wlaTFXnyiWgEx-UwajykPVuYV3dnsr4j37Kebk-nPB_-wew)

--- Listing templates ---
Templates: {
  count: 1,
  items: [
    {
      description: [Object],
      id: 'mJJNFcXzTnibFLC8_JH2HF2ufc0ECiSgvsdMGT5wlaTFXnyiWgEx-UwajykPVuYV3dnsr4j37Kebk-nPB_-wew',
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
Created goal: Deploy v2.0 (id: czKH66jJSf5DiccVgDGEfmhUvI14PJeHMZHnxtmgZYL3CmdNZ16jP1e3g9HoVU_mRwrQsILEP-1Zb0qN-FbgvA)

--- Listing goals ---
Goals: {
  "count": 1,
  "goals": [
    {
      "created_at": {
        "type": "DateTime",
        "value": "2026-12-04T02:18:20.209416+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 to production"
      },
      "id": "czKH66jJSf5DiccVgDGEfmhUvI14PJeHMZHnxtmgZYL3CmdNZ16jP1e3g9HoVU_mRwrQsILEP-1Zb0qN-FbgvA",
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
        "value": "2026-12-04T02:18:20.209416+00:00"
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
        "value": "2026-12-04T02:18:20.209416+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 with hot-fix patches"
      },
      "id": "czKH66jJSf5DiccVgDGEfmhUvI14PJeHMZHnxtmgZYL3CmdNZ16jP1e3g9HoVU_mRwrQsILEP-1Zb0qN-FbgvA",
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
        "value": "2026-12-04T02:18:20.217132+00:00"
      }
    }
  ]
}

--- Goal step: start step 0 ---
Step 0 started on goal czKH66jJSf5DiccVgDGEfmhUvI14PJeHMZHnxtmgZYL3CmdNZ16jP1e3g9HoVU_mRwrQsILEP-1Zb0qN-FbgvA
--- Goal step: complete step 0 ---
Step 0 completed on goal czKH66jJSf5DiccVgDGEfmhUvI14PJeHMZHnxtmgZYL3CmdNZ16jP1e3g9HoVU_mRwrQsILEP-1Zb0qN-FbgvA
--- Goal step: fail step 1 ---
Step 1 failed on goal czKH66jJSf5DiccVgDGEfmhUvI14PJeHMZHnxtmgZYL3CmdNZ16jP1e3g9HoVU_mRwrQsILEP-1Zb0qN-FbgvA

--- Completing goal ---
Goal status: pending_review
--- Approving goal ---
Goal status after approve: in_progress

--- Creating goal to reject ---
--- Rejecting goal ---
Goal status after reject: failed


--- Creating task ---
Created task: Hourly Health Check (id: kRWyN11ykgse_uTUNFhmOyrCn1kMaVjFE-LnQnwJvjykZA6S_C3-ZjWCg02LBZ6m57VXrapq1E_X_a4niXtIng)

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
      "id": "kRWyN11ykgse_uTUNFhmOyrCn1kMaVjFE-LnQnwJvjykZA6S_C3-ZjWCg02LBZ6m57VXrapq1E_X_a4niXtIng",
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
Created agent: SupportBot (id: y4lcMKaqiMXfxqdqatxUB_65iMG_m8iR7ATJMqFggMCcGZL4o6dOvLeVoysaFOEPtcm7dyjXsGQ3GTOMhIJZKw)

--- Listing agents ---
Agents: {
  "count": 1,
  "items": [
    {
      "deployment_id": {
        "type": "String",
        "value": "deploy_prod_1"
      },
      "id": "y4lcMKaqiMXfxqdqatxUB_65iMG_m8iR7ATJMqFggMCcGZL4o6dOvLeVoysaFOEPtcm7dyjXsGQ3GTOMhIJZKw",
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
By name: SupportBot (id: y4lcMKaqiMXfxqdqatxUB_65iMG_m8iR7ATJMqFggMCcGZL4o6dOvLeVoysaFOEPtcm7dyjXsGQ3GTOMhIJZKw)

--- Updating agent ---
Updated agent: SupportBot

--- Getting agents by deployment ---
Agents in deployment: {
  "count": 0,
  "items": []
}
WARNING: agents-by-deployment omitted created agent y4lcMKaqiMXfxqdqatxUB_65iMG_m8iR7ATJMqFggMCcGZL4o6dOvLeVoysaFOEPtcm7dyjXsGQ3GTOMhIJZKw; TODO: check/fix the server-side deployment lookup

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
  POST /api/functions/jwt_register_ts_45107_1796350700652 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_login_ts_45107_1796350700652 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_verify_ts_45107_1796350700652 { "token": "<jwt>" }

Set JWT_SECRET in ekoDB's environment_vars whitelist before invoking.

✓ Cleaned up demo functions
=== ekoDB KV Document Linking Example (TypeScript) ===

--- Setup: creating KV key and documents ---
Set KV key: session:admin
Inserted document 1: hCYWm-0CN6ROzxD0muUFe6KW8XaahvDVt4EXRUVANa5qL6vEPt0AYNIfIdZ9CWQyPhljTX9PpFAXGP4zsZHJ7w
Inserted document 2: WlxawohuE-laZOhf_xChq9LJlHAhf-wTlUVJ5VdDGqxeoDb2Xeo_RmT-ri-RqniGNii9vZHvS1KCPD0Z_nw2bA

--- Linking documents to KV key ---
Linked doc hCYWm-0CN6ROzxD0muUFe6KW8XaahvDVt4EXRUVANa5qL6vEPt0AYNIfIdZ9CWQyPhljTX9PpFAXGP4zsZHJ7w: null
Linked doc WlxawohuE-laZOhf_xChq9LJlHAhf-wTlUVJ5VdDGqxeoDb2Xeo_RmT-ri-RqniGNii9vZHvS1KCPD0Z_nw2bA: null

--- Getting links for KV key ---
Links: [
  {
    "collection": "kv_links_example_ts_45121_1796350700739",
    "document_id": "WlxawohuE-laZOhf_xChq9LJlHAhf-wTlUVJ5VdDGqxeoDb2Xeo_RmT-ri-RqniGNii9vZHvS1KCPD0Z_nw2bA",
    "field_path": null,
    "created_at": "2026-12-04T02:18:20.817513Z",
    "last_accessed": "2026-12-04T02:18:20.818305Z",
    "metadata": {}
  },
  {
    "collection": "kv_links_example_ts_45121_1796350700739",
    "document_id": "hCYWm-0CN6ROzxD0muUFe6KW8XaahvDVt4EXRUVANa5qL6vEPt0AYNIfIdZ9CWQyPhljTX9PpFAXGP4zsZHJ7w",
    "field_path": null,
    "created_at": "2026-12-04T02:18:20.816508Z",
    "last_accessed": "2026-12-04T02:18:20.818305Z",
    "metadata": {}
  }
]

--- Unlinking document ---
Unlinked doc WlxawohuE-laZOhf_xChq9LJlHAhf-wTlUVJ5VdDGqxeoDb2Xeo_RmT-ri-RqniGNii9vZHvS1KCPD0Z_nw2bA: null

--- Verifying remaining links ---
Remaining links: [
  {
    "collection": "kv_links_example_ts_45121_1796350700739",
    "document_id": "hCYWm-0CN6ROzxD0muUFe6KW8XaahvDVt4EXRUVANa5qL6vEPt0AYNIfIdZ9CWQyPhljTX9PpFAXGP4zsZHJ7w",
    "field_path": null,
    "created_at": "2026-12-04T02:18:20.816508Z",
    "last_accessed": "2026-12-04T02:18:20.819563Z",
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
Retrieved value: { type: 'Object', value: { username: 'john_doe', userId: 123 } }

=== KV Batch Set ===
✓ Batch set 3 keys
  kv_ops_ts_45151_1796350700932:cache:product:1: success
  kv_ops_ts_45151_1796350700932:cache:product:2: success
  kv_ops_ts_45151_1796350700932:cache:product:3: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  kv_ops_ts_45151_1796350700932:cache:product:1: { name: 'Product 1', price: 29.99 }
  kv_ops_ts_45151_1796350700932:cache:product:2: { name: 'Product 2', price: 39.99 }
  kv_ops_ts_45151_1796350700932:cache:product:3: { name: 'Product 3', price: 49.99 }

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
  kv_ops_ts_45151_1796350700932:cache:product:1: deleted
  kv_ops_ts_45151_1796350700932:cache:product:2: deleted
  kv_ops_ts_45151_1796350700932:cache:product:3: deleted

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
Response: Traditionally, the three primary colors are **red, yellow, and blue**. For light, they’re **red, green, and blue**.

--- Structured Output via SSE ---
JSON response: [
  {"name": "Earth", "diameter_km": 12742},
  {"name": "Mars", "diameter_km": 6779},
  {"name": "Jupiter", "diameter_km": 139820}
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello!

=== Done ===
=== ekoDB Schedule Management Example (TypeScript) ===

--- Creating schedule ---
Created schedule: Nightly Database Backup (id: f2090045-488a-4cf4-b20f-092b1bd13e4f, cron: 0 0 2 * * *)

--- Listing schedules ---
Schedules: {
  "count": 1,
  "schedules": [
    {
      "created_at": "2026-12-04T02:18:26.142058Z",
      "created_by": {
        "key_id": "3a0cdba0da7c060610042783cc758f1f",
        "key_label": "default_admin"
      },
      "cron_expression": "0 0 2 * * *",
      "description": null,
      "enabled": true,
      "function_label": "schedule_noop_typescript_46881_1796350706107",
      "id": "f2090045-488a-4cf4-b20f-092b1bd13e4f",
      "last_execution": null,
      "name": "Nightly Database Backup",
      "next_execution": "2026-12-05T02:00:00Z",
      "parameters": {},
      "stats": {
        "avg_execution_time_ms": 0,
        "failed_executions": 0,
        "last_error": null,
        "successful_executions": 0,
        "total_executions": 0
      },
      "timezone": "UTC",
      "updated_at": "2026-12-04T02:18:26.142058Z"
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
  "schedule_id": "f2090045-488a-4cf4-b20f-092b1bd13e4f",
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
  1. Score: 12.870, Matched: name, email
  2. Score: 6.270, Matched: name

2. Fuzzy search (typo tolerance):
Found 4 results with fuzzy matching
  1. Score: 13.200, Matched: title, bio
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
  1. Score: 0.760, Matched:
  2. Score: 0.735, Matched:
  3. Score: 0.727, Matched:

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.504, Matched: content, title
  2. Score: 0.891, Matched: title, content
  3. Score: 0.294, Matched:

8. Case-sensitive search:
Found 1 results (case-sensitive)
  1. Score: 13.200, Matched: bio, skills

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
  id: 'wkdgpFrnfeBF3T1OGdRDtvlGJxsNRiu6VNffHrEAxS6kwWERlV7BReK_q9SxExeboadyDct1nVGXfP2l7M4YwQ'
}

=== Find by ID ===
Found: {
  id: 'wkdgpFrnfeBF3T1OGdRDtvlGJxsNRiu6VNffHrEAxS6kwWERlV7BReK_q9SxExeboadyDct1nVGXfP2l7M4YwQ',
  created_at: { value: '2026-12-04T02:18:26.775Z', type: 'String' },
  embedding: { type: 'Array', value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ] },
  data: { type: 'String', value: 'aGVsbG8gd29ybGQ=' },
  price: { type: 'Float', value: 99.99 },
  value: { value: 42, type: 'Integer' },
  metadata: { type: 'Object', value: { nested: [Object], key: 'value' } },
  categories: { type: 'Array', value: [ 'electronics', 'computers' ] },
  tags: { type: 'Array', value: [ 'tag1', 'tag2', 'tag3' ] },
  user_id: { value: '550e8400-e29b-41d4-a716-446655440000', type: 'String' },
  name: { type: 'String', value: 'Test Record' },
  active: { type: 'Boolean', value: true }
}

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Test Record
  value (Integer): 42
  active (Boolean): true
  price (Decimal): 99.99
  created_at (DateTime): 2026-12-04T02:18:26.775Z
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): [ 'tag1', 'tag2', 'tag3' ]
  metadata (Object): { nested: { deep: true }, key: 'value' }
  embedding (Vector): [ 0.1, 0.2, 0.3, 0.4, 0.5 ]
  categories (Set): [ 'electronics', 'computers' ]
  data (Bytes): 11 bytes
Plain record: {
  id: 'wkdgpFrnfeBF3T1OGdRDtvlGJxsNRiu6VNffHrEAxS6kwWERlV7BReK_q9SxExeboadyDct1nVGXfP2l7M4YwQ',
  created_at: '2026-12-04T02:18:26.775Z',
  embedding: [ 0.1, 0.2, 0.3, 0.4, 0.5 ],
  data: 'aGVsbG8gd29ybGQ=',
  price: 99.99,
  value: 42,
  metadata: { nested: { deep: true }, key: 'value' },
  categories: [ 'electronics', 'computers' ],
  tags: [ 'tag1', 'tag2', 'tag3' ],
  user_id: '550e8400-e29b-41d4-a716-446655440000',
  name: 'Test Record',
  active: true
}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {
  metadata: { value: { nested: [Object], key: 'value' }, type: 'Object' },
  created_at: { type: 'String', value: '2026-12-04T02:18:26.775Z' },
  active: { value: true, type: 'Boolean' },
  tags: { type: 'Array', value: [ 'tag1', 'tag2', 'tag3' ] },
  price: { value: 99.99, type: 'Float' },
  categories: { type: 'Array', value: [ 'electronics', 'computers' ] },
  id: 'wkdgpFrnfeBF3T1OGdRDtvlGJxsNRiu6VNffHrEAxS6kwWERlV7BReK_q9SxExeboadyDct1nVGXfP2l7M4YwQ',
  value: { type: 'Integer', value: 100 },
  embedding: { type: 'Array', value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ] },
  user_id: { type: 'String', value: '550e8400-e29b-41d4-a716-446655440000' },
  name: { type: 'String', value: 'Updated Record' },
  data: { value: 'aGVsbG8gd29ybGQ=', type: 'String' }
}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: veyv1e_toKkx7Xtt6FoBBQ4dPBGGOj87lQzkVN8WeNxHSsBDzTKUirjsLZ78lLPENVZMHNno8VSR70uvaNHSeQ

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
✓ Created native SWR script: github_user_native_ts (C50Gz80XSvNpfEXEM2ixlxQWCnR9Nh7nHLnLxC-ikuu3GStpvJ2bUrlY-GU21H_6fbGxJteBuzzDOIQcFzpqGQ)

First call (cache miss - will fetch from GitHub API):
  Response time: 51ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 1ms
  Speedup: 51.0x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_ts (PWGXjM8gmEmZzJ3E-lCXEGY6RgCYc2VKT1YFzwW1LKVBS63OTq_08_2OcxS4GNFSqPhy3EIvUXFnJiOBa68AoA)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_ts' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_ts (Y82mRwIxrkMIXEnMxpssj_TjnntJbEzBRS-JOgX6guRwTXJarnmENys7Ju4puy_nwvQPKF1elzEDzIRWbJ-GGQ)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_ts' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_ts (y3tDS3roQtnKDwI25spR3a7NYSpfr1aGsPxQbk5xw33EgpKaYNN7anHXI6FCh1BaUqPJR8o1njqe9iPvu0bmBQ)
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
✓ Created SWR script: fetch_api_user_ts_47058_1796350707791 (v9NExNEDCTS4yxQFzZHWfRqGB0cUStomv_r8RxziFBw-ZdlSH6e5Z0Jg-w-2f8yfr55T1m2STqPyketI9o7GaQ)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "id": 1,
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "username": "Bret",
          "email": "Sincere@april.biz",
          "address": {
            "zipcode": "92998-3874",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            },
            "city": "Gwenborough",
            "street": "Kulas Light",
            "suite": "Apt. 556"
          },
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
✓ Data fetched from external API and cached

Step 3: Second call - Cache hit, instant response from ekoDB
Response time: 1ms (served from cache)
Result (cached): {
  "records": [
    {
      "value": {
        "value": {
          "id": 1,
          "name": "Leanne Graham",
          "phone": "1-770-736-8031 x56442",
          "username": "Bret",
          "email": "Sincere@april.biz",
          "address": {
            "zipcode": "92998-3874",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            },
            "city": "Gwenborough",
            "street": "Kulas Light",
            "suite": "Apt. 556"
          },
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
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
✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment script: fetch_product_reviews_ts_47058_1796350707791 (qRUcl6_a23bhgk2z5sR40eq-DlpubzMjk4w2JwcMVHDdgIk6wW83lx9KS0qxVwdSuxlRkVAoXe9EcznPnv6YOg)

Step 4: Call enrichment function - Fetches from 2 APIs + stores merged result
Enriched data: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "category": "beauty",
          "meta": {
            "createdAt": "2025-10-09T14:47:01.588Z",
            "barcode": "5784719087687",
            "updatedAt": "2026-05-23T11:27:41.868Z",
            "qrCode": "https://cdn.dummyjson.com/public/qr-code.png"
          },
          "title": "Essence Mascara Lash Princess",
          "rating": 2.56,
          "weight": 4,
          "stock": 99,
          "returnPolicy": "No return policy",
          "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
          "price": 9.99,
          "reviews": [
            {
              "reviewerName": "Eleanor Collins",
              "comment": "Would not recommend!",
              "date": "2025-04-30T09:41:02.053Z",
              "rating": 3,
              "reviewerEmail": "eleanor.collins@x.dummyjson.com"
            },
            {
              "reviewerName": "Lucas Gordon",
              "rating": 4,
              "date": "2025-04-30T09:41:02.053Z",
              "comment": "Very satisfied!",
              "reviewerEmail": "lucas.gordon@x.dummyjson.com"
            },
            {
              "date": "2025-04-30T09:41:02.053Z",
              "rating": 5,
              "reviewerName": "Eleanor Collins",
              "comment": "Highly impressed!",
              "reviewerEmail": "eleanor.collins@x.dummyjson.com"
            }
          ],
          "shippingInformation": "Ships in 3-5 business days",
          "brand": "Essence",
          "images": [
            "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
          ],
          "minimumOrderQuantity": 48,
          "tags": [
            "beauty",
            "mascara"
          ],
          "sku": "BEA-ESS-ESS-001",
          "dimensions": {
            "width": 15.14,
            "depth": 22.99,
            "height": 13.08
          },
          "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
          "warrantyInformation": "1 week warranty",
          "discountPercentage": 10.48,
          "availabilityStatus": "In Stock",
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

=== Token Source Example ===

✓ Listed 28 collections with a token from the source
✓ Asked the source for a new token after clearing the cache

✓ Token source example complete
✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: rl_4OCgJv6mnuPQH5B3Kwln9HL_CcQZe3Wg8LFXu9zggtbRdT-y92MbyY4WHJ9xhnvJunnnTW8oNYmQTMPwicQ
Created Bob: $500 - ID: uR9p9R0wyJwJc3_P_UmovzbYT0QP45SV_1zXKIJxsa2gt4TpTv8_dlTYN7SCAM3CiNjimunH_2087v9U3sBoAA

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): 5ea9e9e6-a407-41e7-82d8-f2f47abfd290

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
New transaction: 66a7af94-0d40-4c9b-8f4a-b1ad67ee9f51
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Create User Function ===
Created user function with ID: yn9NzLkFTv9LhnW8nzIZgfscTCGZjNuPp1q6fBH2JwgGUKbYVTu98S2qA4z_fCeQPvhHsW-lregT_gEsRcZs7Q

=== Get User Function ===
Retrieved: get_active_users_ts - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 17 user functions:
  - fetch_product_enriched: Fetch Product with Enrichment
  - conc_demo_rl_fail_ts_86599_1795969362882: Rate-limit (fail mode)
  - get_active_users_client_js: Get Active Users (Updated)
  - fetch_github_user: Fetch GitHub User with Cache
  - conc_demo_rl_skip_ts_43392_1796350695161: Rate-limit (skip mode)
  - fetch_product_reviews_ts_89580_1795969374673: Fetch Product with Reviews (Multi-API)
  - conc_demo_rl_fail_ts_43392_1796350695161: Rate-limit (fail mode)
  - fetch_product_reviews_ts_62433_1795969270788: Fetch Product with Reviews (Multi-API)
  - fetch_product_reviews_ts_35513_1795969942249: Fetch Product with Reviews (Multi-API)
  - conc_demo_rl_skip_ts_86599_1795969362882: Rate-limit (skip mode)
  - get_active_users_client_ts: Get Active Users (Updated)
  - conc_demo_rl_skip_ts_56246_1795969248887: Rate-limit (skip mode)
  - conc_demo_rl_fail_ts_56246_1795969248887: Rate-limit (fail mode)
  - fetch_product_reviews_ts_17842_1796350607519: Fetch Product with Reviews (Multi-API)
  - fetch_product_reviews_ts_47058_1796350707791: Fetch Product with Reviews (Multi-API)
  - client_functions_get_active_users_kt: Get Active Users (Updated)
  - get_active_users_ts: Get Active Users

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
=== WebSocket Chat Streaming Example (TypeScript) ===

Created chat session: xvFghcwC2qqtyqm0ZGU2v3C5VBpd1PSVuhuGByQfk8Vy_gELLPcNnyGyY30EOg18QjrAsRHyPO3DBreUwicdJg

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: f-2N1OxIyn-Ea2OowrrsH6XWP8q4rJk7P_rQ38TJzVIdHoYye2CPgNbpkRIc4arodc9kBASXcq9SA4aPd9jMAg
Execution time: 685ms
Token usage: {"cached_input_tokens":0,"completion_tokens":13,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":36}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....
=== WebSocket Subscription Example ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_ts' ===
✓ Subscribed (subscription_id: sub_2dfc93eb53e84cb78ce8fe50a09aa3ed)

=== Performing mutations to trigger notifications ===
Inserting a record...
✓ Inserted record: oTzPdJrBbXI43pGBrF-nNXDOExNrW4wtTocs0MJch_3LOIb868A2shDQ7wG1Ys_eVsHDVtcgKnrK1yZJRwvQEA
  📡 Notification received for oTzPdJrBbXI43pGBrF-nNXDOExNrW4wtTocs0MJch_3LOIb868A2shDQ7wG1Ys_eVsHDVtcgKnrK1yZJRwvQEA

Inserting another record...
✓ Inserted record: WCxYpPm-7tAPhqh47KsFRBj7qv_Jwv2LqhpMfWei0uZPObXUl8n96PrrKu4zKINGt9a0l1BhqgJXJIEIMldM4A
  📡 Notification received for WCxYpPm-7tAPhqh47KsFRBj7qv_Jwv2LqhpMfWei0uZPObXUl8n96PrrKu4zKINGt9a0l1BhqgJXJIEIMldM4A

=== Unsubscribing ===
✓ Unsubscribed: {"collection":"ws_subscribe_example_ts","found":true,"unsubscribed":true}

✓ WebSocket subscription example completed successfully
✓ Deleted collection 'ws_subscribe_example_ts'
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: ACHzdMb0W88dOMO0iY9NAyk7tQwja51PblKsWLih-JYXF08PF0WblNb80eMHsbJ9SnCFSH_SzKgDDm9GWu47TA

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
   Inserted with ripple: {"id":"VkcW9fF6WJmvz_tE9a5kUwKGAhbnE2krYlS7QqNmz7mAAhbyeYe7AniUkY3EfEYdXmTfKnywOWRW0hpF6jCWIQ"}

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: {"id":"KxPqYtpejNw0k-gj_MsoeM57pWUGoUm7UY5WCgOXHHG_qITVWZH-jVbxGyhNfE7fUuX5EhHqmYvhdQoFXTjH9w"}

3. Update with bypass_ripple:
   Updated with bypass_ripple: {"price":{"value":150,"type":"Integer"},"name":{"type":"String","value":"Product 1"},"id":"VkcW9fF6WJmvz_tE9a5kUwKGAhbnE2krYlS7QqNmz7mAAhbyeYe7AniUkY3EfEYdXmTfKnywOWRW0hpF6jCWIQ"}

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
  Fields returned: ["id","name","email"]
  First user: Bob Smith <bob@example.com>

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: ["user_role","name","age","status","created_at","id","bio","avatar_url","email"]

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
    - Fields: ["email","name","password","api_key","status","user_role","created_at","id","age","avatar_url","bio","secret_token"]
  Projected query:
    - 3 fields per record
    - Fields: ["name","email","id"]
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
