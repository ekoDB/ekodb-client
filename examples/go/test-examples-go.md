make test-examples-go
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
