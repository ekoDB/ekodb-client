make test-examples-python
🐍 Building Python client package...
🔧 Ensuring maturin is available in .venv...
🔨 Building wheel...
🍹 Building a mixed python/rust project
🐍 Found CPython 3.15 at /Users/tek/.local/bin/python3
🔗 Found pyo3 bindings with abi3-py3.8 support
💻 Using `MACOSX_DEPLOYMENT_TARGET=11.0` for aarch64-apple-darwin by default
    Finished `release` profile [optimized] target(s) in 0.10s
📦 Built wheel for abi3 Python ≥ 3.8 to ekoDB/ekodb-client/ekodb-client-py/target/wheels/ekodb_client-0.36.0-cp38-abi3-macosx_11_0_arm64.whl
📦 Installing Python wheel into .venv...
Processing ./ekodb-client-py/target/wheels/ekodb_client-0.36.0-cp38-abi3-macosx_11_0_arm64.whl
Installing collected packages: ekodb-client
  Attempting uninstall: ekodb-client
    Found existing installation: ekodb_client 0.36.0
    Uninstalling ekodb_client-0.36.0:
      Successfully uninstalled ekodb_client-0.36.0
Successfully installed ekodb-client-0.36.0
🧪 Ensuring test dependencies (pytest) in .venv...
✅ Python client package built and installed!
📦 Ensuring Python example dependencies in .venv...
🧪 Running Python examples (direct HTTP/WebSocket)...
=== Simple CRUD Operations (Direct HTTP) ===

✓ Authentication successful

=== Insert Document ===
Inserted: {'id': 'pts6zAV673orr_NXJns3RsPznHJnpKzW4zx87HnLWLU5u-nZV0aV3mFjuszkwgh08jh3JkcOUwoq7T_uPGB3ng'}

=== Find by ID ===
Found: {'active': {'type': 'Boolean', 'value': True}, 'name': {'value': 'Test Record', 'type': 'String'}, 'value': {'value': 42, 'type': 'Integer'}, 'id': 'pts6zAV673orr_NXJns3RsPznHJnpKzW4zx87HnLWLU5u-nZV0aV3mFjuszkwgh08jh3JkcOUwoq7T_uPGB3ng'}

=== Find with Query ===
Found documents: [{'active': {'type': 'Boolean', 'value': True}, 'name': {'type': 'String', 'value': 'Test Record'}, 'value': {'type': 'Integer', 'value': 42}, 'id': 'pts6zAV673orr_NXJns3RsPznHJnpKzW4zx87HnLWLU5u-nZV0aV3mFjuszkwgh08jh3JkcOUwoq7T_uPGB3ng'}]

=== Update Document ===
Updated: {'value': {'value': 100, 'type': 'Integer'}, 'active': {'value': True, 'type': 'Boolean'}, 'id': 'pts6zAV673orr_NXJns3RsPznHJnpKzW4zx87HnLWLU5u-nZV0aV3mFjuszkwgh08jh3JkcOUwoq7T_uPGB3ng', 'name': {'type': 'String', 'value': 'Updated Record'}}

=== Delete Document ===
Deleted document

✓ All CRUD operations completed successfully
=== Simple WebSocket Operations (Direct API) ===

✓ Authentication successful

=== Inserting Test Data ===
✓ Inserted test record: kxumRYIvAFHoSVb_eKv40FA_zkW3PLU94_ZhmtN89QYNmGElo86aFkh3E4zFM_qCzLBgOH08vpJ4sdD30shbDA

=== Connecting to WebSocket ===
✓ WebSocket connected

=== Querying Data via WebSocket ===
Response: {
  "type": "Success",
  "payload": {
    "data": [
      {
        "value": {
          "value": 42,
          "type": "Integer"
        },
        "active": {
          "type": "Boolean",
          "value": true
        },
        "name": {
          "value": "WebSocket Test Record",
          "type": "String"
        },
        "id": "kxumRYIvAFHoSVb_eKv40FA_zkW3PLU94_ZhmtN89QYNmGElo86aFkh3E4zFM_qCzLBgOH08vpJ4sdD30shbDA"
      }
    ]
  },
  "messageId": "897705301"
}
✓ Retrieved 1 record via WebSocket

✓ WebSocket example completed successfully
🚀 ekoDB Functions Example (Python/HTTP)

✓ Authentication successful

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function with Filter

✅ Function saved: 90ILhRBqKFyV5cVxHgxskKt4c3WstCC4D4wo4t0KExYkpX8PT_2J_H0md8xdhotD2jjkY8v_hLpHG1z0KM4aFg
📊 Found 5 active users

📝 Example 2: Parameterized Pagination with Limit/Skip

✅ Function saved: qMgYph-A5bT0gfxIOqF_9oK9kcrsFx6E--Ghtt1lGEo3iKEkGpuLOf1voVud9427Yz1rs7c5o2i6M8tF3U05Bw
📊 Page 1: Found 3 users (limit=3, skip=0)

📊 Page 2: Found 2 users (limit=3, skip=3)

📝 Example 3: Multi-Stage Pipeline (Query → Group → Calculate)

✅ Function saved: x7C4iN87vvONHlDkhwe-FJDXtttOWL74iT4pavYKubluPo5zK8i_hWQgVuZTEyoJU6Abi49wkZLQ_WRspX5hMA
📊 Pipeline Results: Filtered (age>20) → Grouped by status → 2 groups
   {'count': {'type': 'Integer', 'value': 5}, 'status': {'type': 'String', 'value': 'inactive'}, 'avg_score': {'type': 'Float', 'value': 50.0}, 'max_score': {'type': 'Integer', 'value': 90}}
   {'status': {'value': 'active', 'type': 'String'}, 'avg_score': {'value': 60.0, 'type': 'Float'}, 'count': {'type': 'Integer', 'value': 5}, 'max_score': {'value': 100, 'type': 'Integer'}}

📝 Example 4: Function Management

📋 Total scripts: 15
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
kv_operations:direct:py:cache:product:1: {'type': 'Object', 'value': {'price': 29.99, 'name': 'Product 1'}}
kv_operations:direct:py:cache:product:2: {'value': {'price': 39.989999999999995, 'name': 'Product 2'}, 'type': 'Object'}
kv_operations:direct:py:cache:product:3: {'value': {'price': 49.989999999999995, 'name': 'Product 3'}, 'type': 'Object'}

=== KV Delete ===
✓ Deleted key: session:user123
✓ Verified: Key successfully deleted (not found)

=== Delete Multiple Keys ===
✓ Deleted 3 keys

✓ All KV operations completed successfully
=== Collection Management (Direct HTTP) ===

✓ Authentication successful

=== Create Collection (via insert) ===
Collection created with first record: PxkT7U-0qwOMSH9M_TlY0PdJ9xPyi4ga035T2m4CycXQi-nihMl0edmLzsTC7PFZ8g3oQAybT4rVdwsMLMhhsA

=== List Collections ===
Total collections: 29
Sample collections: ['test_accounts', 'chat_agent_configs__ek0_testing', 'schema_users_client_ts', 'chat_tasks__ek0_testing', 'schema_documents_client_go']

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
Created Alice: $1000 - ID: 1dvJ_Wp2dcEzAxVlZmU4fZaiKhNaN8qakQW3HGpeNOJKnY6H-YxM6gvaDSxyuogOCIaWAWjPC_TPhaRuBn6JUQ
Created Bob: $500 - ID: 8I31AvbpYqGYgGgJC8L8DkgLbtZ2nAddqqjFjwT3-18jyIPl5OkjM4URjUz-wEtW87ytuaIpmSaBbbLgRD6Fyw

=== Example 1: Begin Transaction ===
Transaction ID: ae099c48-1840-46ea-b808-afb37aeb7e71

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
New transaction: 2ca8f18f-6251-4815-8615-03b3ca5c584f
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: ${'type': 'Integer', 'value': 700}

=== Cleanup ===
✓ All transaction examples completed
=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: gEZ5xn7bvDvyICXmFnXgBY2FUZNr1vKkTNYWOq_aVhtiNGMyI1E940VbDAg2ygwybouDCGnSRK-4Pw8cLwdHAQ
Created Bob: $500 - ID: 8SmPz7-COzD9GJ77ZYb6w3l9Q06mxsIi_mbaIEauZMggyMqRDKQfzMJ2J2tqst72QAA2oB5rTlfbw4Nu2wZtdw

=== Example 1: Begin Transaction ===
Transaction ID: 1081cd83-e223-422a-9e02-9b5ed6620829

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: ${'type': 'Integer', 'value': 800}
Bob: ${'type': 'Integer', 'value': 700}

=== Cleanup ===
✓ Deleted test accounts


🔄 Switching to NON-DURABLE mode...
   ✓ Config updated: durable_operations=false


============================================================
🔥 TEST 2: Non-Durable Mode (durable=false)
============================================================

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: zNSejE5kEBr4-ffVk7w9__uGf-Ns-33GswSt2cLeAaUcEjpBWgT8ONI8ct8FD61KGy768P8UuhaZtfZOJ_fPIA
Created Bob: $500 - ID: GRX6BBbj58xtwm1QWwovqmP-maMpmUqludUJKixch_lrhh3jItGL6GlwNt3dYnbn6iU-IkOirAD8LJvsWqW20w

=== Example 1: Begin Transaction ===
Transaction ID: afd8f014-bc98-4640-b68a-14fca3620088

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
New transaction: cb315842-bb29-4b8f-bdef-3187c8cb2ae1
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: ${'value': 700, 'type': 'Integer'}

=== Cleanup ===
✓ All transaction examples completed
=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: SGRTR1oKyFiJd_464c08l0tRNsvlPR3BTF32g7pA5f-12xKAQtsat93KGzg63yKWnjeHVHgT4NwLsWWjboaNZw
Created Bob: $500 - ID: bz5AKU6VAIM8RSaPb5gua3aBiXFDoJn0UKOBrsvdqr0EyG95tAnGMYkJ19L443ac36BVzra5hb9aeTQ8spQu_w

=== Example 1: Begin Transaction ===
Transaction ID: 9a17625a-742e-4996-96ec-ba7fd6edf344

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
Created Alice: $1000 - ID: mZKNfiaaQS200jYeNwaCzDXLp1pLsFnI4V2L1j8As0cKmylQLiGRMty4dhxBfS2pq8VnZcrVE9h0KhhA05WWug
Created Bob: $500 - ID: DigVo33JMXiDDOnxft2LjBMusl8s5VNeXrcV8-3sJfQeXqiftlW3jzLQ3AoTV-Dn0kuqqZ_Ngrdov_fOC4TktA

=== Example 1: Begin Transaction ===
Transaction ID: 2c018ffd-ae8a-498e-8a2e-0aa97e54f423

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
New transaction: 2be7458a-ec68-4ca7-a934-be0bb79d178d
Updated Bob: $700 → $600 (in transaction)
✓ Transaction rolled back
Bob after rollback: ${'type': 'Integer', 'value': 700}

=== Cleanup ===
✓ All transaction examples completed
=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: wMeyvYCAiMERorVlmzou-CDGmvR_Gku17dIXkDf8y_ytfA4iE1RMgGyl79-9xRw8ZFYkS-PWO9eC0YlbpbSo7A
Created Bob: $500 - ID: VtN_ABT6OxXlE-AVBEExz2mV7fgKb3bL4e1fca2VfyF3U-0clHQz3LtlJsIum_cvEVfipJOifQH7vHXP1hrJWw

=== Example 1: Begin Transaction ===
Transaction ID: 6c4f5ff3-eeb5-4566-961c-133fe930bd39

=== Example 2: Operations with transaction_id ===
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 4: Commit Transaction ===
✓ Transaction committed

=== Verification ===
Alice: ${'value': 800, 'type': 'Integer'}
Bob: ${'type': 'Integer', 'value': 700}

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
   ✅ Function saved: fN17WQHCNHnC5fPiZb1p0PmWQ2s-Q9e493ZT_bF2VPA9H8lVIcGMPXzlffSE75Tk_oR06K9ApWbAd4ibbOCq2w

2️⃣ Calling function (Insert + Verify)...
   ✅ function executed: 2 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 User ID: nj0qdA4TzViiQjcy0HX8uQABmkmurCjw9HV2rfUyTtwFtGQEB3T931ePJJCt67MczeRxAi0VSilFuPnRMczh7g
   📋 Name: {'value': 'Alice Smith', 'type': 'String'}
   📋 Email: {'type': 'String', 'value': 'alice@example.com'}
   📋 Status: {'value': 'pending', 'type': 'String'}
   📋 Credits: {'value': 0, 'type': 'Integer'}

============================================================
📝 function 2: Query + Update + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: vU7q7--uZOZ5znXVX5X05sg7DGDgI55-zAIbS2G6Xl6Q4lzsUE0yP2gUFgq-fQduBfToHUD1On0deJJkKrk2nA

2️⃣ Calling function (Query + Update + Verify)...
   ✅ function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Status updated to: {'value': 'active', 'type': 'String'}
   📋 Name: {'type': 'String', 'value': 'Alice Smith'}

============================================================
📝 function 3: Query + Update Credits + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: hX7FLGy03fQnCw8RLQkVC9d3FY2HVHdcruq0XHIvG-b35BzmFX4hMVXRyRVTlMd_MMqKuUqcV6SJbQ1dZb71GQ

2️⃣ Calling function (Query + Update Credits + Verify)...
   ✅ function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   ✅ Found 1 record(s)
   📋 Credits updated to: {'value': 100, 'type': 'Integer'}
   📋 Status: {'value': 'active', 'type': 'String'}
   📋 Name: {'type': 'String', 'value': 'Alice Smith'}

============================================================
📝 function 4: Query Before Delete + Delete + Verify
============================================================

1️⃣ Saving Function...
   ✅ Function saved: DNjGI2-pSr1XcZ2zEEPg8PmmmusjJU-ZXWX74CETNiL4zR99ej4yoO1Xe1NptUz_giRrMD11GP_oydV07za5Aw

2️⃣ Calling function (Query + Delete + Verify)...
   ✅ function executed: 3 Functions
   ⏱️  Execution time: 0ms

3️⃣ Verification Results:
   📊 Before delete: Record existed (verified by first Query)
   ✅ After delete: Record successfully deleted (Query returned 0 records)

============================================================
🧹 Cleanup
============================================================
   ✅ Deleted script: fN17WQHCNHnC5fPiZb1p...
   ✅ Deleted script: vU7q7--uZOZ5znXVX5X0...
   ✅ Deleted script: hX7FLGy03fQnCw8RLQkV...
   ✅ Deleted script: DNjGI2-pSr1XcZ2zEEPg...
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
  Output: Document ID = W4yz_vmNle9xlm3bznqA3GuoLQ9C3JBHXPfhhVBtB7RS-Kdy6t5YOpeLwE-Gqhchc_NtXK3PBNq5G7udOT67sQ
  ✓ PASS: Document inserted

[Step 2] Verify document exists immediately
  Input: find_by_id(W4yz_vmNle9xlm3bznqA3GuoLQ9C3JBHXPfhhVBtB7RS-Kdy6t5YOpeLwE-Gqhchc_NtXK3PBNq5G7udOT67sQ)
  Output: Found document with name = TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Verify document has expired
  Input: find_by_id(W4yz_vmNle9xlm3bznqA3GuoLQ9C3JBHXPfhhVBtB7RS-Kdy6t5YOpeLwE-Gqhchc_NtXK3PBNq5G7udOT67sQ)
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
  Output: Document ID = 5x9WurEuvDndY1FLHiAz7oOzBfRy9clYLVpuOxZROzJ0bpudPFPNBRkZsDJzQCMRdbjHSHi2i4Bf_7t41aOm6Q
  ✓ PASS: Document inserted

[Step 2] Query to verify document exists
  Input: find_by_id(5x9WurEuvDndY1FLHiAz7oOzBfRy9clYLVpuOxZROzJ0bpudPFPNBRkZsDJzQCMRdbjHSHi2i4Bf_7t41aOm6Q)
  Output: Found document with name = WS TTL Test
  ✓ PASS: Document exists

[Step 3] Wait for TTL to expire (5s)
  Waiting..... done
  ✓ PASS: Wait complete

[Step 4] Query to verify document has expired
  Input: find_by_id(5x9WurEuvDndY1FLHiAz7oOzBfRy9clYLVpuOxZROzJ0bpudPFPNBRkZsDJzQCMRdbjHSHi2i4Bf_7t41aOm6Q)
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
Inserted: dbFrcv5YaENycno-3qcJIhyh1LlEXrtMekAgCzYul3rrhLuD32n5EhScHwtm01OtBWW1YUe9-GRi8FqY0Zc0mw

--- update_with_action (increment) ---
After increment count by 5: {'name': {'value': 'Counter Record', 'type': 'String'}, 'count': {'type': 'Integer', 'value': 15}, 'id': 'dbFrcv5YaENycno-3qcJIhyh1LlEXrtMekAgCzYul3rrhLuD32n5EhScHwtm01OtBWW1YUe9-GRi8FqY0Zc0mw', 'score': {'type': 'Float', 'value': 50.0}, 'tags': {'value': ['initial'], 'type': 'Array'}}

--- update_with_action (decrement) ---
After decrement score by 10: {'score': {'type': 'Float', 'value': 40.0}, 'tags': {'type': 'Array', 'value': ['initial']}, 'id': 'dbFrcv5YaENycno-3qcJIhyh1LlEXrtMekAgCzYul3rrhLuD32n5EhScHwtm01OtBWW1YUe9-GRi8FqY0Zc0mw', 'count': {'type': 'Integer', 'value': 15}, 'name': {'type': 'String', 'value': 'Counter Record'}}

--- update_with_action_sequence ---
After action sequence: {'tags': {'type': 'Array', 'value': ['initial', 'sequenced']}, 'name': {'type': 'String', 'value': 'Counter Record'}, 'count': {'value': 115, 'type': 'Integer'}, 'score': {'type': 'Float', 'value': 40.0}, 'id': 'dbFrcv5YaENycno-3qcJIhyh1LlEXrtMekAgCzYul3rrhLuD32n5EhScHwtm01OtBWW1YUe9-GRi8FqY0Zc0mw'}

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
✓ Created session: mh3mfqb_o5liAJ9RkGCs0Wnsc-SWXlcfqftXWhXvluynwsu9tdRFLjQjH_7yhlmFJUi31OB4WKEy3zO9cVmPdQ

=== Sending Initial Message ===
✓ Message sent
  Response: The available product is **ekoDB**, a high-performance database product, priced at **$99**.

✓ Second message sent

Debug: Found 4 messages
Debug: First message keys: dict_keys(['chat_id', 'id', 'context_snippets', 'role', 'updated_at', 'created_at', 'author', 'llm_model', 'llm_provider', 'token_usage', 'content'])
Debug: First message role: {'type': 'String', 'value': 'assistant'}
=== Feature 1: Regenerate AI Response ===
✓ Message regenerated
  New response: ekoDB costs **$99**.

=== Feature 2: Edit Message ===
✓ Message content updated

=== Feature 3: Mark Message as Forgotten ===
✓ Message marked as forgotten (excluded from LLM context)

✓ Message unmarked as forgotten

=== Feature 4: Merge Chat Sessions ===
✓ Created second session: yWRnth6ouC98VpVq7AkhdcrPCUljdFW2HtkqNEhVuXMwqHwXPGYKid1pMTn4zhseGkBdyYgGHcUGP9GQEKH0rg
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: yWRnth6ouC98VpVq7AkhdcrPCUljdFW2HtkqNEhVuXMwqHwXPGYKid1pMTn4zhseGkBdyYgGHcUGP9GQEKH0rg
✓ Deleted chat session: mh3mfqb_o5liAJ9RkGCs0Wnsc-SWXlcfqftXWhXvluynwsu9tdRFLjQjH_7yhlmFJUi31OB4WKEy3zO9cVmPdQ
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: uv2cNPhpC6Bc-P72SY15aJ0l_I-afQmMPsDwBwaR09_Q5ZtzhuIf4s6cj2gNss8et5cZYqwYAIfafvmSHK3CsA

=== Sending Chat Message ===
Message ID: uZEDZRpbgf4JC8_qlqQVA-ZYBKTvUJjqpWH4zn5_foGEyGVSFwb8WKkd5f2gYui7z-JhFo-0Iq1PQjVCrwFNgg

=== AI Response ===
Available products and prices:

- **ekoDB** — $99
- **ekoDB Pro** — $299
- **ekoDB Cloud** — $499

Execution Time: 650ms

=== Token Usage ===
Prompt tokens: 13715
Completion tokens: 37
Total tokens: 13752

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
=== ekoDB Chat Message Stream (SSE) Example (Python) ===

Created session: RCF35OE3_YTu65ogpEpUjLD_QisdXGLvwoybCbjSK-7ItBsFAH5fyHzs1Si9HB1YX36wKGf6BGiY0S2NjA_kYg

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}“ekoDB” can refer to more than one project. If you share a link or tell me where you saw the name, I can explain that specific one.

--- Stream complete ---
Message ID: 0-G4rB2aPT1ZaQbh21WdL_l86JqvV022cCXGUVlbvA9koMFD8E_Sgf5HdIF-zpv0pU-SnBM_ENi04iYkJLQZNg
Execution time: 4174ms
Context window: 128000 tokens

✓ Chat message stream example completed
✓ Client created

=== Get All Chat Models ===
OpenAI models: ['gpt-5.4-mini-2026-03-17', 'gpt-image-2', 'gpt-5.4-pro', 'gpt-realtime-mini-2025-12-15', 'text-embedding-ada-002', 'gpt-4o-mini-tts', 'gpt-4o-2024-08-06', 'o3', 'gpt-realtime-2.1', 'gpt-4.1', 'gpt-5.5', 'text-embedding-3-large', 'gpt-6-sol', 'gpt-live-1.1', 'gpt-5-nano-2025-08-07', 'gpt-audio-mini', 'gpt-4o-mini-tts-2025-03-20', 'gpt-5.2', 'gpt-4.1-mini-2025-04-14', 'gpt-4.1-2025-04-14', 'gpt-4o-mini-2024-07-18', 'gpt-5.4-nano-2026-03-17', 'gpt-4o-transcribe', 'gpt-image-2.5-flare', 'gpt-6.1-sol', 'gpt-6.2-sol-healthcare', 'o3-2025-04-16', 'gpt-5.2-2025-12-11', 'gpt-4.1-mini', 'gpt-4o-mini', 'gpt-image-2.5-sunburst', 'gpt-image-2.5-flare-2026-09-08', 'gpt-6-luna', 'gpt-6-astra-healthcare', 'gpt-realtime-2.1-mini', 'tts-1', 'gpt-5-mini', 'omni-moderation-2024-09-26', 'gpt-5-mini-2025-08-07', 'gpt-realtime-2025-08-28', 'gpt-5.4-2026-03-05', 'gpt-live-transcribe', 'gpt-5-nano', 'gpt-5.6-luna', 'gpt-image-2.5-sunburst-2026-09-08', 'gpt-image-2.6-flare', 'gpt-4o-2024-11-20', 'omni-moderation-latest', 'gpt-realtime', 'tts-1-hd', 'gpt-realtime-1.5', 'gpt-realtime-2', 'gpt-5-search-api', 'gpt-5.5-2026-04-23', 'gpt-5.1', 'whisper-1', 'gpt-5.4-mini', 'gpt-5-pro', 'gpt-realtime-whisper', 'gpt-5.2-pro', 'gpt-live-1', 'gpt-image-2.6-sunburst', 'tts-1-hd-1106', 'gpt-realtime-mini', 'gpt-5.4', 'gpt-4o-transcribe-diarize', 'gpt-5.1-2025-11-13', 'gpt-5.6-terra', 'text-embedding-3-small', 'gpt-audio-1.5', 'gpt-6-astra', 'gpt-6.1-terra', 'gpt-6.1-sol-healthcare', 'gpt-6.2-sol', 'gpt-4o', 'gpt-4o-mini-tts-2025-12-15', 'gpt-image-2-2026-04-21', 'gpt-4o-mini-transcribe', 'gpt-audio', 'gpt-5.4-nano', 'gpt-5.3-codex', 'gpt-5', 'gpt-audio-mini-2025-12-15', 'gpt-transcribe', 'gpt-5-search-api-2025-10-14', 'gpt-4o-mini-transcribe-2025-12-15', 'gpt-5-2025-08-07', 'tts-1-1106', 'gpt-5.5-pro', 'gpt-5-pro-2025-10-06', 'chat-latest', 'gpt-5.2-pro-2025-12-11', 'gpt-4o-mini-transcribe-2025-03-20', 'gpt-audio-2025-08-28', 'gpt-5.4-pro-2026-03-05', 'gpt-realtime-translate', 'gpt-5.6-sol', 'gpt-5.5-pro-2026-04-23', 'gpt-6.2-astra', 'gpt-6.2-astra-healthcare']
Anthropic models: ['claude-fable-5-2', 'claude-haiku-5-5', 'claude-sonnet-5-5', 'claude-opus-5-5', 'claude-fable-5-1', 'claude-opus-5', 'claude-sonnet-5', 'claude-fable-5', 'claude-opus-4-8', 'claude-opus-4-7', 'claude-sonnet-4-6', 'claude-opus-4-6', 'claude-opus-4-5-20251101', 'claude-haiku-4-5-20251001']
Perplexity models: []
Gemini models: []

=== Get OpenAI Models ===
OpenAI models: ['gpt-5.4-mini-2026-03-17', 'gpt-image-2', 'gpt-5.4-pro', 'gpt-realtime-mini-2025-12-15', 'text-embedding-ada-002', 'gpt-4o-mini-tts', 'gpt-4o-2024-08-06', 'o3', 'gpt-realtime-2.1', 'gpt-4.1', 'gpt-5.5', 'text-embedding-3-large', 'gpt-6-sol', 'gpt-live-1.1', 'gpt-5-nano-2025-08-07', 'gpt-audio-mini', 'gpt-4o-mini-tts-2025-03-20', 'gpt-5.2', 'gpt-4.1-mini-2025-04-14', 'gpt-4.1-2025-04-14', 'gpt-4o-mini-2024-07-18', 'gpt-5.4-nano-2026-03-17', 'gpt-4o-transcribe', 'gpt-image-2.5-flare', 'gpt-6.1-sol', 'gpt-6.2-sol-healthcare', 'o3-2025-04-16', 'gpt-5.2-2025-12-11', 'gpt-4.1-mini', 'gpt-4o-mini', 'gpt-image-2.5-sunburst', 'gpt-image-2.5-flare-2026-09-08', 'gpt-6-luna', 'gpt-6-astra-healthcare', 'gpt-realtime-2.1-mini', 'tts-1', 'gpt-5-mini', 'omni-moderation-2024-09-26', 'gpt-5-mini-2025-08-07', 'gpt-realtime-2025-08-28', 'gpt-5.4-2026-03-05', 'gpt-live-transcribe', 'gpt-5-nano', 'gpt-5.6-luna', 'gpt-image-2.5-sunburst-2026-09-08', 'gpt-image-2.6-flare', 'gpt-4o-2024-11-20', 'omni-moderation-latest', 'gpt-realtime', 'tts-1-hd', 'gpt-realtime-1.5', 'gpt-realtime-2', 'gpt-5-search-api', 'gpt-5.5-2026-04-23', 'gpt-5.1', 'whisper-1', 'gpt-5.4-mini', 'gpt-5-pro', 'gpt-realtime-whisper', 'gpt-5.2-pro', 'gpt-live-1', 'gpt-image-2.6-sunburst', 'tts-1-hd-1106', 'gpt-realtime-mini', 'gpt-5.4', 'gpt-4o-transcribe-diarize', 'gpt-5.1-2025-11-13', 'gpt-5.6-terra', 'text-embedding-3-small', 'gpt-audio-1.5', 'gpt-6-astra', 'gpt-6.1-terra', 'gpt-6.1-sol-healthcare', 'gpt-6.2-sol', 'gpt-4o', 'gpt-4o-mini-tts-2025-12-15', 'gpt-image-2-2026-04-21', 'gpt-4o-mini-transcribe', 'gpt-audio', 'gpt-5.4-nano', 'gpt-5.3-codex', 'gpt-5', 'gpt-audio-mini-2025-12-15', 'gpt-transcribe', 'gpt-5-search-api-2025-10-14', 'gpt-4o-mini-transcribe-2025-12-15', 'gpt-5-2025-08-07', 'tts-1-1106', 'gpt-5.5-pro', 'gpt-5-pro-2025-10-06', 'chat-latest', 'gpt-5.2-pro-2025-12-11', 'gpt-4o-mini-transcribe-2025-03-20', 'gpt-audio-2025-08-28', 'gpt-5.4-pro-2026-03-05', 'gpt-realtime-translate', 'gpt-5.6-sol', 'gpt-5.5-pro-2026-04-23', 'gpt-6.2-astra', 'gpt-6.2-astra-healthcare']

=== Get Anthropic Models ===
Anthropic models: ['claude-fable-5-2', 'claude-haiku-5-5', 'claude-sonnet-5-5', 'claude-opus-5-5', 'claude-fable-5-1', 'claude-opus-5', 'claude-sonnet-5', 'claude-fable-5', 'claude-opus-4-8', 'claude-opus-4-7', 'claude-sonnet-4-6', 'claude-opus-4-6', 'claude-opus-4-5-20251101', 'claude-haiku-4-5-20251001']

✓ Chat Models API example complete
=== ekoDB Chat Session Management Example ===

=== Inserting Sample Data ===
✓ Inserted sample product

=== Creating Chat Session ===
✓ Created session: ZmXSkkwB1CCxiC7VoR4rW2eRdJfNLFqb74gWqW9tIaYBBXJff7z6O2RJYpXrEGwBWIvLOB9L1a3QMLOIF0JHWg

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, described as a high-performance database product. Its listed price is **99**.

✓ Message 2 sent
  Response: The price of ekoDB is **99**.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: AHqqZVmCM9ZJGizXVuIV9pdffRebM62JaXhXi_Bjb7CF_YORCZ23ybTaLvUbQBvTqR-BRQsG01MgrMI1Iv52tQ
  Parent: ZmXSkkwB1CCxiC7VoR4rW2eRdJfNLFqb74gWqW9tIaYBBXJff7z6O2RJYpXrEGwBWIvLOB9L1a3QMLOIF0JHWg

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: AHqqZVmCM9ZJGizXVuIV9pdffRebM62JaXhXi_Bjb7CF_YORCZ23ybTaLvUbQBvTqR-BRQsG01MgrMI1Iv52tQ (Untitled)
  Session 2: ZmXSkkwB1CCxiC7VoR4rW2eRdJfNLFqb74gWqW9tIaYBBXJff7z6O2RJYpXrEGwBWIvLOB9L1a3QMLOIF0JHWg (Untitled)

=== Deleting Branch Session ===
✓ Deleted branch session: AHqqZVmCM9ZJGizXVuIV9pdffRebM62JaXhXi_Bjb7CF_YORCZ23ybTaLvUbQBvTqR-BRQsG01MgrMI1Iv52tQ

=== Cleanup ===
✓ Deleted sessions and collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: "dLvLH7jpH3OLLMuPYBy0nuzJ8liD5nhxtLLFlW8L-7OTrig-fBWpfcn4dYtYrSn5m1TZJoG20QFy7x36Ocd_rw"

=== List Collections ===
Total collections: 29
Sample collections: ['test_accounts', 'chat_agent_configs__ek0_testing', 'schema_users_client_ts', 'chat_tasks__ek0_testing', 'schema_documents_client_go']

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
✓ Created record with plain dict: {'id': 'oZTXUpN0JRnVXndJmqtt3jOcKl0Iefdg7gW8e-0lsGOHcpts4m__4pfPb3f9Y4Nq3qxpcbTJa1ABELKdWLailQ'}

=== Upsert Operation ===
✓ Upsert (update existing record): oZTXUpN0JRnVXndJmqtt3jOcKl0Iefdg7gW8e-0lsGOHcpts4m__4pfPb3f9Y4Nq3qxpcbTJa1ABELKdWLailQ
✓ Inserted second record: _2MHGNvnBgnhn7lGe1KDBS0IJRSdVJgQCWIZ1UPiOp-075WVw7xqXnpEf3bNa5uxd_tYYVNZZ3KxQnClNQ0G8w
✓ Upsert (update second record): _2MHGNvnBgnhn7lGe1KDBS0IJRSdVJgQCWIZ1UPiOp-075WVw7xqXnpEf3bNa5uxd_tYYVNZZ3KxQnClNQ0G8w

=== Find One Operation ===
✓ Found user by email: {'email': {'type': 'String', 'value': 'alice.j@newdomain.com'}, 'name': {'type': 'String', 'value': 'Alice Johnson'}, 'id': 'oZTXUpN0JRnVXndJmqtt3jOcKl0Iefdg7gW8e-0lsGOHcpts4m__4pfPb3f9Y4Nq3qxpcbTJa1ABELKdWLailQ', 'age': {'value': 29, 'type': 'Integer'}, 'active': {'type': 'Boolean', 'value': True}}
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
✓ Inserted document: gBCuAj3Cs3GhLdF_FWyDCy4EBPaFwDYVrkeY7TjZifBtqqooUIjGqUk4nU9IHZJTHm--VJBnsKi69YTmzNZUfQ

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: 5aMgIXL2zL84fRIWEqTDDgX3eF32kj0ZYK18XjekDxapNVctAbUEhgwNmUG7urmG5yXXQC_hJlluEb1zf56qUA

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
✓ Edge cache script created: 6Psfw5eQpLjTWoiGX88uc9vRjWnVut8ZEGIoNq7ieb6HtOJiJhoTN8JPveMp-knXkY8qMjHGLaBo20cFor3gVw

Call 1: Cache miss (fetches from API)
Response time: 141ms
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "current": {
            "interval": 900,
            "temperature_2m": 8.7,
            "time": "2026-12-04T02:00"
          },
          "current_units": {
            "interval": "seconds",
            "temperature_2m": "\u00b0C",
            "time": "iso8601"
          },
          "elevation": 32.0,
          "generationtime_ms": 0.025153160095214844,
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
Response time: 1ms (230.0x faster!)
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "current": {
            "interval": 900,
            "temperature_2m": 8.7,
            "time": "2026-12-04T02:00"
          },
          "current_units": {
            "interval": "seconds",
            "temperature_2m": "\u00b0C",
            "time": "iso8601"
          },
          "elevation": 32.0,
          "generationtime_ms": 0.025153160095214844,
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
   ⏱️  Duration: 54.7ms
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
   ⏱️  Duration: 0.7ms
   📊 Records: 1
   📦 Data: {
      "value": {
            "type": "Object",
            "value": {
                  "address": {
                        "city": "Gwenborough",
                        "geo": {
                 ...
   🚀 Cache speedup: 80.3x faster!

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
   {'avg_price': {'type': 'Float', 'value': 365.6666666666667}, 'category': {'type': 'String', 'value': 'Furniture'}, 'count': {'type': 'Integer', 'value': 3}}
   {'avg_price': {'type': 'Float', 'value': 367.0}, 'category': {'type': 'String', 'value': 'Electronics'}, 'count': {'type': 'Integer', 'value': 5}}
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
   Vector databases store numerical representations (embeddings) of text, images, audio, and other data, then quickly find items that are *similar in meaning or content*.

Key benefits include:

- **Semantic search:** Finds relevant results even when they don’t share the exact search terms.
- **AI and RAG support:** Retrieves useful context for large language models, improving grounded answers.
- **Multimodal search:** Can search across images, text, audio, and other content using embeddings.
- **Fast similarity matching at scale:** Uses specialized indexes to search large embedding collections efficiently.
- **Flexible filtering:** Often combines similarity search with metadata filters, such as date, category, or access permissions.
- **Recommendations and matching:** Helps find similar products, documents, users, or other items.

They complement rather than replace traditional databases, which are generally better for exact values, transactions, and structured queries.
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

✅ Function saved: XNTNtZ0_6vGA-g621XmxBXBeSTUSrx3Tv4a0OfaONBRKTOiL-gELubP22chVgo3ApCKhbTueNUgJ9KhFX2wK7g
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
   inactive: 3 users
   active: 7 users
⏱️  Execution time: 0ms

📝 Example 3: Average Score by Role

✅ Function saved
📊 Average score by role:
   {'avg_score': {'type': 'Float', 'value': 20.0}, 'count': {'type': 'Integer', 'value': 3}, 'role': {'type': 'String', 'value': 'admin'}}
   {'avg_score': {'type': 'Float', 'value': 70.0}, 'count': {'type': 'Integer', 'value': 7}, 'role': {'type': 'String', 'value': 'user'}}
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

✅ Inserted order: 8-TbrmeM0hI8MK7728D7iYaIBD1_5xSaqk8Kl3D1tgjygV68NZgdHsUQp7e6VP4Yyb9HPQlYRkGcqkpyiANNUQ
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

✅ Inserted order: e1IX9KVZf10_PVpN_-B5dLMHW1DtwASyPXbXURSmsDiloP-5-Hu_p9CqEvNc4wlIiN6t8iAKzLKLFdz82yX0DQ
✅ Cached order status
📊 Quick status lookup: {'value': '{"type":"Object","value":{"status":"processing","updated_at":"2026-12-04T02:14:37.448603+00:00"}}'}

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
   2. Database Design Principles (Database)
   3. Natural Language Processing (AI)
   4. Introduction to Machine Learning (AI)
   5. Getting Started with ekoDB (Database)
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

✅ Function saved: wCMUZLJe2RunZF96KkDco0nJ59cY0IZeBbgjFeEjQJB9PCCROTyMRV_u3og9pRajaMfODOwC57W8v4TWjh6yXQ
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: KvImVC0m0mnNjmkSa--KbvH4ekMrXvciLfZHnbtnywa3S5Ir-8Y8zKieJrnIUz1lpDcfp6rqaR-vvcvWg5Sjjw
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: kFgdZ6CxQWdnTLpYfL0ZBobjKP6sOLiZ0NW5PwthDGQycEwvjhKE8RzE_nFLaSsK4AydOgV5jSvux9z2ntIi9g
📊 Statistics: 2 groups
   {'avg_score': {'type': 'Float', 'value': 50.0}, 'count': {'type': 'Integer', 'value': 5}, 'status': {'type': 'String', 'value': 'inactive'}}

   {'avg_score': {'type': 'Float', 'value': 60.0}, 'count': {'type': 'Integer', 'value': 5}, 'status': {'type': 'String', 'value': 'active'}}

📝 Example 4: Function Management

📋 Total functions: 15
🔍 Retrieved function: Get Active Users
✏️  Function updated
🗑️  Function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.

✅ All examples completed!
=== ekoDB Goal Template CRUD Example (Python) ===

--- Creating goal template ---
Created template: Data Migration (id: lxk36IiBGbbOA0YoqY-17J1kwRDscwMmTkwe6tsOw82CM4Ij7VXA0tFzcSa8AOyG-WmruPtNvYUpT2i0XFTs2g)

--- Listing templates ---
Templates: {'count': 1, 'items': [{'description': {'type': 'String', 'value': 'Template for migrating data between schemas'}, 'id': 'lxk36IiBGbbOA0YoqY-17J1kwRDscwMmTkwe6tsOw82CM4Ij7VXA0tFzcSa8AOyG-WmruPtNvYUpT2i0XFTs2g', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'steps': {'type': 'Array', 'value': [{'description': 'Analyze source schema'}, {'description': 'Create target schema'}, {'description': 'Migrate records'}, {'description': 'Validate results'}]}, 'title': {'type': 'String', 'value': 'Data Migration'}}], 'total': 1}

--- Getting template ---
Fetched: {'type': 'String', 'value': 'Data Migration'}

--- Updating template ---
Updated description: {'type': 'String', 'value': 'Updated: comprehensive data migration workflow'}

--- Deleting template ---
Template deleted successfully

✓ Goal template CRUD example completed
=== ekoDB Goals / Tasks / Agents Integration Example (Python) ===

--- goal_create ---
Created goal: Deploy v3 (id: 2d6-Ku5uABDIHFhNqTaWX_jTin-G20LFF2jFHfju_RT34ZJ3vKOatrkqJUXd-KjbjF6mLGawAoKoOQ-hwjoz5Q)

--- goal_list ---
Goals: {'count': 1, 'goals': [{'created_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.131662+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production'}, 'id': '2d6-Ku5uABDIHFhNqTaWX_jTin-G20LFF2jFHfju_RT34ZJ3vKOatrkqJUXd-KjbjF6mLGawAoKoOQ-hwjoz5Q', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'pending'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","status":"pending"},{"description":"Run migrations","status":"pending"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.131662+00:00'}}], 'total': 1}

--- goal_get ---
Fetched: {'type': 'String', 'value': 'Deploy v3'}

--- goal_update ---
Updated description: {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}

--- goal_search ---
Search results: {'count': 1, 'items': [{'_score': 13.2, 'created_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.131662+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}, 'id': '2d6-Ku5uABDIHFhNqTaWX_jTin-G20LFF2jFHfju_RT34ZJ3vKOatrkqJUXd-KjbjF6mLGawAoKoOQ-hwjoz5Q', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'pending'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","status":"pending"},{"description":"Run migrations","status":"pending"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.137329+00:00'}}]}

--- goal_step_start (step 0) ---
Step 0 started: {'created_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.131662+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}, 'id': '2d6-Ku5uABDIHFhNqTaWX_jTin-G20LFF2jFHfju_RT34ZJ3vKOatrkqJUXd-KjbjF6mLGawAoKoOQ-hwjoz5Q', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'in_progress'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","status":"InProgress"},{"description":"Run migrations","status":"pending"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.142030+00:00'}}

--- goal_step_complete (step 0) ---
Step 0 completed: {'created_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.131662+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}, 'id': '2d6-Ku5uABDIHFhNqTaWX_jTin-G20LFF2jFHfju_RT34ZJ3vKOatrkqJUXd-KjbjF6mLGawAoKoOQ-hwjoz5Q', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'in_progress'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","result":"Docker image built: sha256:abc123","status":"Completed"},{"description":"Run migrations","status":"pending"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.146132+00:00'}}

--- goal_step_fail (step 1) ---
Step 1 failed: {'created_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.131662+00:00'}, 'description': {'type': 'String', 'value': 'Deploy version 3 to production (updated)'}, 'id': '2d6-Ku5uABDIHFhNqTaWX_jTin-G20LFF2jFHfju_RT34ZJ3vKOatrkqJUXd-KjbjF6mLGawAoKoOQ-hwjoz5Q', 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'status': {'type': 'String', 'value': 'in_progress'}, 'steps': {'type': 'String', 'value': '[{"description":"Build Docker image","result":"Docker image built: sha256:abc123","status":"Completed"},{"description":"Run migrations","error":"Migration failed: column already exists","status":"Failed"},{"description":"Smoke test","status":"pending"}]'}, 'title': {'type': 'String', 'value': 'Deploy v3'}, 'updated_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.150392+00:00'}}

--- goal_complete ---
Goal completed: {'type': 'String', 'value': 'pending_review'}

--- goal_approve ---
Goal approved: {'type': 'String', 'value': 'in_progress'}

--- goal_reject ---
Goal rejected: {'type': 'String', 'value': 'failed'}

--- task_create ---
Created task: Nightly Backup (id: VGZT1Sck9SWEavADlwB6frC1ZR2BJVQHMyLp0CTz32GRsnR0JWUkpMSzp6Efg8KXfjGhirSld7aJgQnMJNGiwQ)

--- task_list ---
Tasks: {'count': 1, 'items': [{'cron': {'type': 'String', 'value': '0 2 * * *'}, 'description': {'type': 'String', 'value': 'Backup all databases nightly'}, 'id': 'VGZT1Sck9SWEavADlwB6frC1ZR2BJVQHMyLp0CTz32GRsnR0JWUkpMSzp6Efg8KXfjGhirSld7aJgQnMJNGiwQ', 'max_consecutive_failures': {'type': 'Integer', 'value': 3}, 'name': {'type': 'String', 'value': 'Nightly Backup'}, 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}}], 'total': 1}

--- task_get ---
Fetched: {'type': 'String', 'value': 'Nightly Backup'}

--- task_start ---
Task started: {'type': 'String', 'value': 'running'}

--- task_succeed ---
Task succeeded: {'consecutive_failures': {'type': 'Integer', 'value': 0}, 'cron': {'type': 'String', 'value': '0 2 * * *'}, 'description': {'type': 'String', 'value': 'Backup all databases nightly'}, 'id': 'VGZT1Sck9SWEavADlwB6frC1ZR2BJVQHMyLp0CTz32GRsnR0JWUkpMSzp6Efg8KXfjGhirSld7aJgQnMJNGiwQ', 'last_error': {'type': 'Null', 'value': None}, 'last_run': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.183450+00:00'}, 'max_consecutive_failures': {'type': 'Integer', 'value': 3}, 'name': {'type': 'String', 'value': 'Nightly Backup'}, 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'run_count': {'type': 'Integer', 'value': 1}, 'status': {'type': 'String', 'value': 'active'}, 'updated_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.183450+00:00'}}

--- task_pause ---
Task paused: {'type': 'String', 'value': 'paused'}

--- task_resume ---
Task resumed: {'type': 'String', 'value': 'active'}

--- task_fail ---
Task failed: {'consecutive_failures': {'type': 'Integer', 'value': 1}, 'cron': {'type': 'String', 'value': '0 2 * * *'}, 'description': {'type': 'String', 'value': 'Backup all databases nightly'}, 'id': 'VGZT1Sck9SWEavADlwB6frC1ZR2BJVQHMyLp0CTz32GRsnR0JWUkpMSzp6Efg8KXfjGhirSld7aJgQnMJNGiwQ', 'last_error': {'type': 'String', 'value': 'Disk full'}, 'last_run': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.203608+00:00'}, 'max_consecutive_failures': {'type': 'Integer', 'value': 3}, 'name': {'type': 'String', 'value': 'Nightly Backup'}, 'next_run': {'type': 'String', 'value': '2026-03-22T02:00:00Z'}, 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'run_count': {'type': 'Integer', 'value': 1}, 'status': {'type': 'String', 'value': 'active'}, 'updated_at': {'type': 'DateTime', 'value': '2026-12-04T02:14:38.203608+00:00'}}

--- task_due ---
Due tasks: {'count': 0, 'items': []}

--- task_delete ---
Task deleted

--- agent_create ---
Created agent: CodeReviewer (id: XGV082JF79QSvPIPj2ShE7TJ2SnDbN_i6wW7vWqqT8DWwWc9YXwt-PR5JAWlJSjzxFpABAQ-uBba0rbaNrjUmg)

--- agent_list ---
Agents: {'count': 1, 'items': [{'deployment_id': {'type': 'String', 'value': 'deploy_test'}, 'id': 'XGV082JF79QSvPIPj2ShE7TJ2SnDbN_i6wW7vWqqT8DWwWc9YXwt-PR5JAWlJSjzxFpABAQ-uBba0rbaNrjUmg', 'llm_model': {'type': 'String', 'value': 'gpt-6-luna'}, 'name': {'type': 'String', 'value': 'CodeReviewer'}, 'owner': {'type': 'Object', 'value': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}}, 'run_policy': {'type': 'String', 'value': '{"trigger":{"allow_write_operations":false,"write_tools":[]},"eval":{"allow_write_operations":false,"write_tools":[]},"customer":{"allow_write_operations":false,"write_tools":[]}}'}, 'system_prompt': {'type': 'String', 'value': 'You review code for correctness and style.'}, 'tools': {'type': 'Array', 'value': ['web_search', 'file_read']}}], 'total': 1}

--- agent_get ---
Fetched: {'type': 'String', 'value': 'CodeReviewer'}

--- agent_get_by_name ---
By name: {'type': 'String', 'value': 'CodeReviewer'}

--- agent_update ---
Updated agent prompt: {'type': 'String', 'value': 'You review code. Be concise.'}

--- agents_by_deployment ---
Agents in deploy_test: {'count': 0, 'items': []}
WARNING: agents_by_deployment omitted created agent XGV082JF79QSvPIPj2ShE7TJ2SnDbN_i6wW7vWqqT8DWwWc9YXwt-PR5JAWlJSjzxFpABAQ-uBba0rbaNrjUmg; TODO: check/fix the server-side deployment lookup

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
Inserted document: tcogkfqcHMNZwUUn28mahrMNBalvtYs0gj0UAqeumk8IdWUBJTjaAy1E7fyRYh1idt1G4HWBzWYzfuiU1VO8bw

--- kv_link ---
Linked: None

--- kv_get_links ---
Links for app:config: [{'collection': 'kv_links_example_py', 'created_at': '2026-12-04T02:14:38.754681Z', 'document_id': 'tcogkfqcHMNZwUUn28mahrMNBalvtYs0gj0UAqeumk8IdWUBJTjaAy1E7fyRYh1idt1G4HWBzWYzfuiU1VO8bw', 'field_path': None, 'last_accessed': '2026-12-04T02:14:38.755038Z', 'metadata': {}}]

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
  kv_operations:py:cache:product:1: {'price': 29.99, 'name': 'Product 1'}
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
Response: For traditional painting, the primary colors are **red, yellow, and blue**. For light, they’re **red, green, and blue**.

--- Structured Output via SSE ---
JSON response: [
  {"name": "Earth", "diameter_km": 12742},
  {"name": "Mars", "diameter_km": 6779},
  {"name": "Jupiter", "diameter_km": 139820}
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello!

=== Done ===
=== ekoDB Schedule Management Example (Python) ===

--- create_schedule ---
Created schedule: Nightly Report (id: 3ae4d5a9-14db-4c52-91db-605ddc34bb73)

--- list_schedules ---
Schedules: {'count': 1, 'schedules': [{'created_at': '2026-12-04T02:14:42.086521Z', 'created_by': {'key_id': '3a0cdba0da7c060610042783cc758f1f', 'key_label': 'default_admin'}, 'cron_expression': '0 0 0 * * *', 'description': 'Generate and email nightly analytics report', 'enabled': True, 'function_label': 'schedule_noop_python_49838', 'id': '3ae4d5a9-14db-4c52-91db-605ddc34bb73', 'last_execution': None, 'name': 'Nightly Report', 'next_execution': '2026-12-05T00:00:00Z', 'parameters': {}, 'stats': {'avg_execution_time_ms': 0.0, 'failed_executions': 0, 'last_error': None, 'successful_executions': 0, 'total_executions': 0}, 'timezone': 'UTC', 'updated_at': '2026-12-04T02:14:42.086521Z'}]}

--- get_schedule_stats ---
Active schedules: 0

--- get_schedule ---
Fetched: Nightly Report cron=0 0 0 * * *

--- update_schedule ---
Updated cron: 0 30 1 * * *

--- trigger_schedule ---
Triggered: {'schedule_id': '3ae4d5a9-14db-4c52-91db-605ddc34bb73', 'status': 'triggered'}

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
  1. Score: 13.200, Matched: bio, title
  2. Score: 13.200, Matched: title, bio
  3. Score: 13.200, Matched: title, bio
  4. Score: 13.200, Matched: bio, title

3. Search with field weights:
Found 4 results with weighted fields
  1. Score: 26.400, Matched: bio, title
  2. Score: 26.400, Matched: bio, title
  3. Score: 26.400, Matched: title, bio
  4. Score: 26.400, Matched: title, bio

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
  1. Score: 0.754
  2. Score: 0.745
  3. Score: 0.741

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.371, Matched: content, title
  2. Score: 0.877, Matched: title, content
  3. Score: 0.372, Matched:

8. Case-sensitive search:
Found 1 results (case-sensitive)
  1. Score: 6.600, Matched: title

9. Vector search with a metadata pre-filter (category = ml):
Found 2 documents in category "ml" (NLP excluded)
  1. Deep Learning Fundamentals (category: ml)
  2. Introduction to Machine Learning (category: ml)

Paired vector search: document=Rust Programming Answer, query=Rust Programming Question
=== Cleanup ===
✅ Deleted test collections

✅ Search examples completed!
✓ Client created (token exchange happens automatically)

=== Insert Document ===
Inserted: {'id': 'sng3ia5VYNxqsI9TccxB3JyHWpLKrqW7oEcq31zpEpoQR1nCZDutPBbhPQ93mofC6V8bbD3vemzolqsQlEANwQ'}

=== Find by ID ===
Found: {'price': {'value': 99.99, 'type': 'Float'}, 'value': {'type': 'Integer', 'value': 42}, 'created_at': {'type': 'String', 'value': '2026-12-03T21:14:42.731212'}, 'embedding': {'type': 'Array', 'value': [0.1, 0.2, 0.3, 0.4, 0.5]}, 'id': 'sng3ia5VYNxqsI9TccxB3JyHWpLKrqW7oEcq31zpEpoQR1nCZDutPBbhPQ93mofC6V8bbD3vemzolqsQlEANwQ', 'metadata': {'value': {'key': 'value', 'nested': {'deep': True}}, 'type': 'Object'}, 'categories': {'type': 'Array', 'value': ['electronics', 'computers']}, 'data': {'value': 'aGVsbG8gd29ybGQ=', 'type': 'String'}, 'active': {'type': 'Boolean', 'value': True}, 'name': {'value': 'Test Record', 'type': 'String'}, 'user_id': {'value': '550e8400-e29b-41d4-a716-446655440000', 'type': 'String'}, 'tags': {'value': ['tag1', 'tag2', 'tag3'], 'type': 'Array'}}

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Test Record
  value (Integer): 42
  active (Boolean): True
  price (Decimal): 99.99
  created_at (DateTime): 2026-12-03 21:14:42.731212
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): ['tag1', 'tag2', 'tag3']
  metadata (Object): {'key': 'value', 'nested': {'deep': True}}
  embedding (Vector): [0.1, 0.2, 0.3, 0.4, 0.5]
  categories (Set): ['electronics', 'computers']
  data (Bytes): 11 bytes
Plain record: {'price': 99.99, 'value': 42, 'created_at': '2026-12-03T21:14:42.731212', 'embedding': [0.1, 0.2, 0.3, 0.4, 0.5], 'id': 'sng3ia5VYNxqsI9TccxB3JyHWpLKrqW7oEcq31zpEpoQR1nCZDutPBbhPQ93mofC6V8bbD3vemzolqsQlEANwQ', 'metadata': {'key': 'value', 'nested': {'deep': True}}, 'categories': ['electronics', 'computers'], 'data': 'aGVsbG8gd29ybGQ=', 'active': True, 'name': 'Test Record', 'user_id': '550e8400-e29b-41d4-a716-446655440000', 'tags': ['tag1', 'tag2', 'tag3']}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {'categories': {'type': 'Array', 'value': ['electronics', 'computers']}, 'tags': {'value': ['tag1', 'tag2', 'tag3'], 'type': 'Array'}, 'embedding': {'type': 'Array', 'value': [0.1, 0.2, 0.3, 0.4, 0.5]}, 'user_id': {'value': '550e8400-e29b-41d4-a716-446655440000', 'type': 'String'}, 'id': 'sng3ia5VYNxqsI9TccxB3JyHWpLKrqW7oEcq31zpEpoQR1nCZDutPBbhPQ93mofC6V8bbD3vemzolqsQlEANwQ', 'created_at': {'type': 'String', 'value': '2026-12-03T21:14:42.731212'}, 'data': {'value': 'aGVsbG8gd29ybGQ=', 'type': 'String'}, 'value': {'type': 'Integer', 'value': 100}, 'metadata': {'type': 'Object', 'value': {'key': 'value', 'nested': {'deep': True}}}, 'price': {'type': 'Float', 'value': 99.99}, 'active': {'value': True, 'type': 'Boolean'}, 'name': {'value': 'Updated Record', 'type': 'String'}}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: SY-O6EHlgBGec6543BGjfgUC4F1i-l3OqLHUttYygjcsMUAARztcqFeoEFsHZFIngX25mouRvvgWlnxDGysQEw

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
✓ Created native SWR script: github_user_native_py (Qmi4RTWcxRbhcN55_6A19ZXLlM9EzfuJv2zPFVCcZSNJdWzqlaaqWTzWKLew1M1MslvT6flW_tozKrTxHAFsUA)

First call (cache miss - will fetch from GitHub API):
  Response time: 138ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 1ms
  Speedup: 185.5x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_py (_n2uQYlnRcHZgERGpaFQXMNjrCBMORweqyA1cvF-Rd2gv44oPQHZBff1nD8FZWOUtTAYrIelZ4BalO7b0aWXEw)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_py' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_py (pGb2MGAGZC9dSxMAXy1ub6gyldMwW7VPIxl2hcpqUKUmnrR626TbYNp_cO0lx6scAJsxaT3_mVuvtPN6Lcb5tA)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_py' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_py (DMYMCzj0mLJpm975It_59WNAtL-p7KuAKCcu3wFE0cMJ4rydlsPNWz4u0oqC16QfjdwS6xbTRkcM5QcCxebJAg)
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
✓ Created SWR script: fetch_api_user_py (a-5SghtVnYpZVgOPowMxrMSVfGKKWPwLVlvtr1OMNZ7c6IufoEl7vhkOYzhQZladdxlGg1rhDy5g_LQKPpP7Pw)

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
=== Token Source Example ===

✓ Listed 28 collections with a token from the source
✓ Asked the source for a new token after clearing the cache

✓ Token source example complete
✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: hxd2dhlXNAvrezXHIAW54vgXGgOXa9vvTlF8f1wOzgcj_UQqH0SccXU3lAlZQlCLRSfHSSHj8c7-dMgAIUsMpw
Created Bob: $500 - ID: ICf75b-6DAg1toTWWQcxHRIuWliqjNg4WCPDBiEd3uko3reKGeI00WS4vre7faJtV9FRbzjSSSxDZkboFWh8XA

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): 3f270d2b-5e98-45f1-b654-ccec3153056f

=== Example 2: Operations within Transaction ===
Alice in transaction: {'balance': {'value': 800, 'type': 'Integer'}, 'id': 'hxd2dhlXNAvrezXHIAW54vgXGgOXa9vvTlF8f1wOzgcj_UQqH0SccXU3lAlZQlCLRSfHSSHj8c7-dMgAIUsMpw', 'account_id': {'value': 'ACC001', 'type': 'String'}, 'name': {'value': 'Alice', 'type': 'String'}}
Bob in transaction: {'id': 'ICf75b-6DAg1toTWWQcxHRIuWliqjNg4WCPDBiEd3uko3reKGeI00WS4vre7faJtV9FRbzjSSSxDZkboFWh8XA', 'balance': {'value': 700, 'type': 'Integer'}, 'account_id': {'type': 'String', 'value': 'ACC002'}, 'name': {'value': 'Bob', 'type': 'String'}}
Updated Alice: $1000 → $800
Updated Bob: $500 → $700

=== Example 3: Transaction Status ===
Status: Active
Operations: 2

=== Example 4: Commit Transaction ===
✓ Transaction committed

✓ Verified committed balances: Alice=$800, Bob=$700

=== Example 5: Rollback Demo ===
New transaction: bf9a99cb-08c6-47c7-a36d-4d883093f003
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Create User Function ===
Created user function with ID: m2NbEjgjJUwW0H4pnup3HYYvOvB4VUE0qeUbnGsAE99ocKrWXSMRgoq_y0YWiK7OGvLl61bUtf_OvcNiP2TaaQ

=== Get User Function ===
Retrieved: get_active_users_py - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 13 user functions:
  - fetch_product_enriched: Fetch Product with Enrichment
  - conc_demo_rl_fail_ts_86599_1795969362882: Rate-limit (fail mode)
  - fetch_github_user: Fetch GitHub User with Cache
  - fetch_product_reviews_ts_89580_1795969374673: Fetch Product with Reviews (Multi-API)
  - fetch_product_reviews_ts_62433_1795969270788: Fetch Product with Reviews (Multi-API)
  - fetch_product_reviews_ts_35513_1795969942249: Fetch Product with Reviews (Multi-API)
  - conc_demo_rl_skip_ts_86599_1795969362882: Rate-limit (skip mode)
  - conc_demo_rl_skip_ts_56246_1795969248887: Rate-limit (skip mode)
  - get_active_users_client_ts: Get Active Users (Updated)
  - conc_demo_rl_fail_ts_56246_1795969248887: Rate-limit (fail mode)
  - get_active_users_py: Get Active Users
  - get_active_users_client_js: Get Active Users (Updated)
  - client_functions_get_active_users_kt: Get Active Users (Updated)

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
=== WebSocket Chat Streaming Example (Python) ===

Created chat session: sjOq132fgcqv-EmPDTgNd6DidI90HQoTLnPeRoyArM86t7FbOGsnXPMYNE6rdmgn7G1-f7ygZTHBfc0p-AJaEA

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: Na7AQHCnWaygKoUNkkqrBSORXt_gydDdVXf3k5P6o3HDhdQ59Nzlsy19Fpqv6whcfQNElTW4c_yvPgpu80TehQ
Execution time: 569ms
Token usage: {'cached_input_tokens': 0, 'completion_tokens': 13, 'prompt_tokens': 23, 'thinking_tokens': 0, 'total_tokens': 36}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....
=== WebSocket Subscription Example (Python) ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_py' ===
✓ Subscribed (subscription_id: sub_330504c2bde44739988f15b991535073)

=== Performing mutations to trigger notifications ===
Inserting record 1...
✓ Inserted: oR-Olzn2-P2ZYUYYFh32Qkld1Cd9DPq1dPRMmr2YMIhRAbRWScVzFaXVNNzsGk28XjiQgDP4DPWn5XWanXOQ7A

  📡 Notification received:
     Event:      insert
     Collection: ws_subscribe_example_py
     Record IDs: oR-Olzn2-P2ZYUYYFh32Qkld1Cd9DPq1dPRMmr2YMIhRAbRWScVzFaXVNNzsGk28XjiQgDP4DPWn5XWanXOQ7A
     Timestamp:  2026-12-04T02:14:45.431520+00:00

Inserting record 2...
✓ Inserted: XzeEy81Pe-iLwFYkF3kqGYPxmC-5dqjEb-fVmnak_LMbwMv2g0pBE0PeQ1J6GkcasOWYHIRnemOm1_QNLR0HWw

  📡 Notification received:
     Event:      insert
     Record IDs: XzeEy81Pe-iLwFYkF3kqGYPxmC-5dqjEb-fVmnak_LMbwMv2g0pBE0PeQ1J6GkcasOWYHIRnemOm1_QNLR0HWw

=== Unsubscribing ===
✓ Unsubscribed: {'collection': 'ws_subscribe_example_py', 'found': True, 'unsubscribed': True}

=== Cleanup ===
✓ Deleted collection 'ws_subscribe_example_py'

✓ WebSocket subscription example completed successfully
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: kwckiWuTsc7gN6Whfgw301oD7zYqbPXSatsKixCwnYLiq47dRT6faLFyOhyd7T6WRnIVypis8E6iJxgHX-ZRiA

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
   Inserted with ripple: {'id': 'bIOM6XuCfI-7d2EEfEqZ3bsy00WQ9aJJh3GOPMh1TaUmwnPAcuaG4qZi3DxeiI801HO6w0lPmXpdPACXtxh1vQ'}

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: {'id': 'oIsUVxvAOgGAYZmGgaH1FmLwAKtFLUecpsDgiG3Zg3Ivr76yxChl-qH8-eGEN-56DikyqRl5Y5TgqRAX_9ux9w'}

3. Update with bypass_ripple:
   Updated with bypass_ripple: {'name': {'type': 'String', 'value': 'Product 1'}, 'id': 'bIOM6XuCfI-7d2EEfEqZ3bsy00WQ9aJJh3GOPMh1TaUmwnPAcuaG4qZi3DxeiI801HO6w0lPmXpdPACXtxh1vQ', 'price': {'value': 150, 'type': 'Integer'}}

4. Delete with bypass_ripple:
   Deleted with bypass_ripple

5. Batch insert with bypass_ripple:
   Batch inserted with bypass_ripple: 2 records

6. Upsert with bypass_ripple:
   Upserted with bypass_ripple: {'name': {'value': 'Upsert Product', 'type': 'String'}, 'price': {'value': 500, 'type': 'Integer'}, 'id': 'bIOM6XuCfI-7d2EEfEqZ3bsy00WQ9aJJh3GOPMh1TaUmwnPAcuaG4qZi3DxeiI801HO6w0lPmXpdPACXtxh1vQ'}

✅ All bypass_ripple operations completed successfully!
Client created

Setting up test data...
Inserted 4 test users

Example 1: Select specific fields (id, name, email only)
  Found 3 active users
  Fields returned: ['email', 'name', 'id']
  First user: {'value': 'Dave Brown', 'type': 'String'} <{'type': 'String', 'value': 'dave@example.com'}>

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: ['user_role', 'age', 'name', 'bio', 'email', 'id', 'avatar_url', 'status', 'created_at']

Example 3: Complex query with projection (active users, ages 18-65)
  Found 3 active users (ages 18-65)
    - {'type': 'String', 'value': 'Dave Brown'} (age {'value': 45, 'type': 'Integer'})
    - {'type': 'String', 'value': 'Alice Johnson'} (age {'value': 30, 'type': 'Integer'})
    - {'value': 'Bob Smith', 'type': 'String'} (age {'value': 25, 'type': 'Integer'})

Example 4: Query inactive users with profile fields
  Found 1 inactive users
    - {'type': 'String', 'value': 'Carol White'}: {'type': 'String', 'value': 'Manager'}

Example 5: Compare full vs projected data
  Full query:
    - 12 fields per record
    - Fields: ['created_at', 'email', 'avatar_url', 'password', 'name', 'api_key', 'secret_token', 'age', 'status', 'user_role', 'bio', 'id']
  Projected query:
    - 3 fields per record
    - Fields: ['name', 'id', 'email']
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
