make test-examples-python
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
