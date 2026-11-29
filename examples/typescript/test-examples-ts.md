make test-examples-typescript
📦 Building TypeScript client library...

> @ekodb/ekodb-client@0.34.0 prepare
> npm run build


> @ekodb/ekodb-client@0.34.0 build
> tsc


up to date, audited 44 packages in 876ms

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

added 1 package, removed 1 package, and audited 13 packages in 541ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 3 packages have install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.34.0 (prepare: npm run build)
npm warn install-scripts   esbuild@0.28.1 (postinstall: node install.js)
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.
Admin permissions read successfully
=== ekoDB Advanced CRUD Example (TypeScript) ===

--- Inserting base record ---
Inserted: x_tLX_egH2d_VTSsPo5M-EwY0ChdP1FUYXfAUV8Viqn7Ej6GfIrb6wQ4nFj-ef913qLQEEeRxUzZ4AJdtVWtdQ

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
✓ Created session: dNHLWe9UaLwQhoLwfJ2REzPT9CoI0yxmPyiE0crejHugHS0vVj5gXpCD3TR-3vtgx03gloocA5hu2yrVVAkDCQ

=== Sending Initial Message ===
✓ Message sent
  Response: The available product is **ekoDB**, a high-performance database product priced at **$99**.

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
✓ Created second session: gcyz-ttSBwMaukjNNZsBadRhbJr_IH6JG7qBPmC1wmAUQd26SV5iUOYjO_C7f75DPnRO9GFNyndAvzA5TrSndg
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: gcyz-ttSBwMaukjNNZsBadRhbJr_IH6JG7qBPmC1wmAUQd26SV5iUOYjO_C7f75DPnRO9GFNyndAvzA5TrSndg
✓ Deleted chat session: dNHLWe9UaLwQhoLwfJ2REzPT9CoI0yxmPyiE0crejHugHS0vVj5gXpCD3TR-3vtgx03gloocA5hu2yrVVAkDCQ
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: -zhqwmVvxOV_V3yRWG_-HJ332KZ_L9tHFe-cSyp_Gb2AoQGigb2G_JbY8kix6AACY15htlyuSfJkmSpHPx1cQA

=== Sending Chat Message ===
Message ID: ursgrL8bmen7PJ3uCt9zyAuh-jk3CH_4M9AAWmVNwH30KUTxQpUrh0RsR4Z7vsLtfxSFdihO4qvBc4YsvxIjrg

=== AI Response ===
Available products and prices:

- **ekoDB** — $99
- **ekoDB Pro** — $299
- **ekoDB Cloud** — $499

=== Context Used (3 snippets) ===
  Snippet 1: {
  collection: 'client_chat_basic_ts',
  record: {
    name: 'ekoDB Cloud',
    price: 499,
    description: 'Fully managed cloud database service product',
    id: '6bGv6_T1ObNCXU-Ai8yJWDV4bV4ZwebTasdS2PoZ-sl3TyQbQ6UI8-zVWphqj7KXXH8GMPlF0m_u0C1Gwx7tBw'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 2: {
  collection: 'client_chat_basic_ts',
  record: {
    description: 'Enterprise edition product with advanced features',
    name: 'ekoDB Pro',
    price: 299,
    id: '7vHOfYInZqf7Dxl3aST0kIyBf-XlihrBs0vUVwnCDUfFYQY3rljCsDjKX2tZ44eHG54QeGY7cYDNVSmOS_kDIw'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 3: {
  collection: 'client_chat_basic_ts',
  record: {
    id: 'vKv1yFgSyUa5Zwji-uG7Cd0F0kumr3TTr34xnzZLy8QjT0iNkIO7MNRmHC1XajWfPVmo9uXUQMmYub3XMWB0hw',
    name: 'ekoDB',
    description: 'A high-performance database product with AI capabilities',
    price: 99
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}

Execution Time: 2254ms

=== Token Usage ===
Prompt tokens: 27844
Completion tokens: 129
Total tokens: 27973

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
=== ekoDB Chat Message Stream (SSE) Example (TypeScript) ===

Created session: xdtCKrc15FZsuc-CqpAIKQdpnbYL7L60wbw1210aJrMNpxPeTLgPEy3pxzIXA38XdjPc7M67c7zr42fM6q9LpQ

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}**EkoDB** is the name of a database product or project, but the name can refer to different things. If you share where you encountered it—such as a website, app, or GitHub link—I can tell you which one and explain what it does.

--- Stream complete ---
Message ID: OtR7kb0cLnfVmtV9GRH3-pcmssjF1AZ6dHi5Zs3wSd2xkXKUdgtERVajD7fgkprIH7C71JJ0Z4dtKObOorQm5Q
Execution time: 4793ms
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
✓ Created session: Crxksp3MZB27SskRta9qZDjcnVsOWJkiiS3qmrkK65fwFIVZlT6VCJ1g8ps_V5xJwGNAxTcDRwp22mE90SKUEQ

=== Sending Messages ===
✓ Message 1 sent
  Response: The available product is **ekoDB**, described as a high-performance database product. It costs **$99**.

✓ Message 2 sent
  Response: ekoDB costs **$99**.

=== Retrieving Session Messages ===
✓ Retrieved 4 messages

=== Updating Session ===
✓ Session updated

=== Branching Session ===
✓ Created branch: hRA9y2c5WcSDMctX-TXk9nMyCWRL7eSME5WyoP6yf29o6HV9szQP-wXm9XXjkF8fw8R2fVNnsNrTqK9KKkAgkw
  Parent: Crxksp3MZB27SskRta9qZDjcnVsOWJkiiS3qmrkK65fwFIVZlT6VCJ1g8ps_V5xJwGNAxTcDRwp22mE90SKUEQ

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: hRA9y2c5WcSDMctX-TXk9nMyCWRL7eSME5WyoP6yf29o6HV9szQP-wXm9XXjkF8fw8R2fVNnsNrTqK9KKkAgkw (Untitled)
  Session 2: Crxksp3MZB27SskRta9qZDjcnVsOWJkiiS3qmrkK65fwFIVZlT6VCJ1g8ps_V5xJwGNAxTcDRwp22mE90SKUEQ (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: hRA9y2c5WcSDMctX-TXk9nMyCWRL7eSME5WyoP6yf29o6HV9szQP-wXm9XXjkF8fw8R2fVNnsNrTqK9KKkAgkw

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: PIhHJR-sRmJAO0QnXgjXwyZI2FML0Cz5GHlMPs8bEI_EFlxqLT9jDNtUX4XQtt7PzF4bJKT__qZ5sq9aID3-0A

=== List Collections ===
Total collections: 17
Sample collections: schema_products_client_go,schedules__ek0_testing,functions__ek0_testing,agent_function_versions__ek0_testing,chat_agent_configs__ek0_testing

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
  POST /api/functions/conc_demo_pay_ts_39497_1795925554567 { "idempotency_key": "...", "amount": 100 }
  POST /api/functions/conc_demo_rl_fail_ts_39497_1795925554567 { "user_id": 42 }
  POST /api/functions/conc_demo_rl_skip_ts_39497_1795925554567 { "user_id": 42 }
  POST /api/functions/conc_demo_lock_ts_39497_1795925554567 { "resource": "queue:drain" }

✓ Cleaned up demo functions
=== ekoDB Convenience Methods Example ===

=== Native Object Creation ===
✓ Created record with plain object: {
  id: 'rEhu6enODioUmvUINYk7J0-NVfhLBLc0m8lduTN9RasPrEHSsySWyToJFkiMrYnb0bW8WgW07hFSphM1LbwJwA'
}

=== Upsert Operation ===
✓ First upsert (update): {
  name: { value: 'Alice Johnson', type: 'String' },
  active: { type: 'Boolean', value: true },
  id: 'rEhu6enODioUmvUINYk7J0-NVfhLBLc0m8lduTN9RasPrEHSsySWyToJFkiMrYnb0bW8WgW07hFSphM1LbwJwA',
  email: { value: 'alice.j@newdomain.com', type: 'String' },
  age: { type: 'Integer', value: 29 }
}
✓ Second upsert (insert): { id: 'new-user-id' }

=== Find One Operation ===
✓ Found user by email: {
  active: { type: 'Boolean', value: true },
  id: 'rEhu6enODioUmvUINYk7J0-NVfhLBLc0m8lduTN9RasPrEHSsySWyToJFkiMrYnb0bW8WgW07hFSphM1LbwJwA',
  age: { type: 'Integer', value: 29 },
  name: { value: 'Alice Johnson', type: 'String' },
  email: { type: 'String', value: 'alice.j@newdomain.com' }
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
✓ Inserted document: 9sKwzZQi5eGcoo3WCvWNQaLVO7NodvAWK3PliX1pvnndppZD2ZnJy8COgsdZfVEiqdlsiMGiwcPWFeikCJlZ5A

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: IoeKQOjMUjjbRjBLuUa19Kgv5WqxykO7V9KgcMmzYfCTup2RhI7zVl2pfLsAmzLFZ3sM7WCM_-lCyy_JATgwWQ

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
✓ Edge cache script created: Jtz7i9w_g-sd1lJa34NZ6EMOLiYb6LqHALTlg2OZx38YUSVRvaxQeOD1qTFWBsmRU1f0UpO6tKCnhk79HXQ2vg

Call 1: Cache miss (fetches from API)
Response time: 70ms
Result: {
  "records": [
    {
      "value": {
        "value": {
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "username": "Bret",
          "email": "Sincere@april.biz",
          "name": "Leanne Graham",
          "website": "hildegard.org",
          "id": 1,
          "phone": "1-770-736-8031 x56442",
          "address": {
            "zipcode": "92998-3874",
            "street": "Kulas Light",
            "suite": "Apt. 556",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            },
            "city": "Gwenborough"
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
Response time: 2ms (35x faster!)
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "company": {
            "bs": "harness real-time e-markets",
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona"
          },
          "username": "Bret",
          "email": "Sincere@april.biz",
          "name": "Leanne Graham",
          "website": "hildegard.org",
          "id": 1,
          "phone": "1-770-736-8031 x56442",
          "address": {
            "zipcode": "92998-3874",
            "street": "Kulas Light",
            "suite": "Apt. 556",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            },
            "city": "Gwenborough"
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
   Name: {"type":"String","value":"User 1"}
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
      "address": {
        "suite": "Apt. 556",
        "street": "Kulas Light",
        "city": "Gwenborough",
        "zipcode": "92998-3874",
        "geo": {
        ...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "address": {
        "suite": "Apt. 556",
        "street": "Kulas Light",
        "city": "Gwenborough",
        "zipcode": "92998-3874",
        "geo": {
        ...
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
   {"avg_price":{"value":365.6666666666667,"type":"Float"},"count":{"value":3,"type":"Integer"},"category":{"type":"String","value":"Furniture"}}
   {"category":{"value":"Electronics","type":"String"},"count":{"type":"Integer","value":5},"avg_price":{"type":"Float","value":367}}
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
   Vector databases are useful when you need to find items by **similarity of meaning or content**, rather than exact matches.

Key benefits include:

- **Semantic search:** Finds relevant text, images, audio, or other content even when the query uses different wording.
- **Fast similarity search at scale:** Specialized indexes make nearest-neighbor searches practical across large collections of embeddings.
- **AI application support:** They’re commonly used for retrieval-augmented generation (RAG), recommendations, duplicate detection, and image or audio search.
- **Metadata filtering:** You can often combine similarity search with filters such as date, category, or access permissions.
- **Flexible data handling:** They work well with unstructured or multimodal content once it’s represented as vectors.

They’re not a replacement for traditional databases: use a relational or document database when exact lookups, transactions, and structured queries are the main need.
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

✅ Function saved: i26afbYYMGAKqoNwWa2E9i5Wo09ZikSA_1ruDLmGKDrm0fMKyJOq2NyoHwD3jiWMe0SmWu6cwABuyI-U09Mjvg
📊 Found 2 product groups
   {"avg_price":{"value":474,"type":"Float"},"category":{"value":"Furniture","type":"String"},"count":{"value":2,"type":"Integer"}}
   {"count":{"value":3,"type":"Integer"},"category":{"type":"String","value":"Electronics"},"avg_price":{"type":"Float","value":575.6666666666666}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {"count":{"value":2,"type":"Integer"},"category":{"value":"Furniture","type":"String"}}
   {"category":{"value":"Electronics","type":"String"},"count":{"value":3,"type":"Integer"}}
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
   {"count":{"type":"Integer","value":3},"avg_score":{"type":"Float","value":20},"role":{"type":"String","value":"admin"}}
   {"role":{"type":"String","value":"user"},"avg_score":{"type":"Float","value":70},"count":{"type":"Integer","value":7}}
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

✅ Inserted order: vtCCjGmh5PO6Hwwy7epKYfdYQMMDS_0Kwo8aqID6iZRFw9OplnAl5XLbxmH8uTADGmE1nlaNpNve3BV9cy1NHA
✅ Inserted 2 products with wrapped types

📝 Example 2: UserFunction with Wrapped Type Parameters

✅ Function saved: yAST2Rwiffju9UPnamHdMlOJGbKJuHHk4V74FhE9P6kEjHR8jnw58uQKE9cUGCqCU3XT6gcX7kwRHduEMRU36g
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"type":"Object","value":{"role":"admin","userId":"user_abc"}}
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: wk16m34NIhgR_-XjlsyjRBtGnANc-zIWlsaL8s6MLlFTwEwYZzHM25xJ0U8nXxLiojmVUXmekIuM_-utNFXY7g
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 6: Combined Wrapped Types + KV Function

✅ Function saved: XmbBvCLXHZMhPxoXD2rY-8Zteb3x6PlLmptVz-JQB3Thd1aUrcLplRU_EbOaguyMfJHpAVtlkJDKx5OinS9Whg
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
   1. Natural Language Processing (AI)
   2. Vector Databases Explained (Database)
   3. Introduction to Machine Learning (AI)
   4. Getting Started with ekoDB (Database)
   5. Database Design Principles (Database)
⏱️  Execution time: 0ms

📝 Example 2: Count Documents by Category

✅ Function saved
📊 Documents by category:
   {"count":{"value":3,"type":"Integer"},"category":{"type":"String","value":"Database"}}
   {"category":{"value":"AI","type":"String"},"count":{"type":"Integer","value":2}}
⏱️  Execution time: 0ms

🧹 Cleaning up...
✅ Cleanup complete

✅ All search script examples finished!
🚀 ekoDB Functions Example (TypeScript)

📋 Setting up test data...
✅ Test data ready

📝 Example 1: Simple Query Function

✅ Function saved: uHCRTuIANe2wTEiCSmJZR4k_I14_TyU_owALcjSeHnsMCnIlELzk5h6Zhc2WILDp5cuawKnrToX8QheEG7rk7A
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: hmCAEDhJExJUIfTPLzFunV__T1Bcsd6CabZGP2LtgNkKbKeV28264f9Y2PCEg9gp1NSYrFwmYCRI7heqGCHoLA
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: MYbzHuwK3R8OCi6Ijql5Np-Lze3_sFGBstdoFN_T4pKnLAf4YaaLjrab29U2ezotAzny_Q3KWcrMyM8XkIm5PA
📊 Statistics: 2 groups
   {"count":{"type":"Integer","value":5},"status":{"type":"String","value":"active"},"avg_score":{"value":60,"type":"Float"}}
   {"avg_score":{"type":"Float","value":50},"count":{"value":5,"type":"Integer"},"status":{"type":"String","value":"inactive"}}

📝 Example 4: UserFunction Management

📋 Total scripts: 5
🔍 Retrieved script: Get Active Users
✏️  function updated
🗑️  function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.

✅ All examples completed!
=== ekoDB Goal Template CRUD Example (TypeScript) ===

--- Creating goal template ---
Created template: Data Migration (id: gYls1GdSbChfj-77xBr3uQnlWP-8jD2IicbQKDlK8p_-q24NafkOGX52Liq6N8FYRpYJmgvHok7-MqeghrB2xg)

--- Listing templates ---
Templates: {
  count: 1,
  items: [
    {
      description: [Object],
      id: 'gYls1GdSbChfj-77xBr3uQnlWP-8jD2IicbQKDlK8p_-q24NafkOGX52Liq6N8FYRpYJmgvHok7-MqeghrB2xg',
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
Created goal: Deploy v2.0 (id: zy0pRSmdBo7X1JJu5xVdFF0lVBVNcUq5iiWL3sPCWZbG4Tp5ppHgIFlST-hLY0JytG9g9Qu5t57yjdWoP-4OvQ)

--- Listing goals ---
Goals: {
  "count": 1,
  "goals": [
    {
      "created_at": {
        "type": "DateTime",
        "value": "2026-11-29T04:12:50.070766+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 to production"
      },
      "id": "zy0pRSmdBo7X1JJu5xVdFF0lVBVNcUq5iiWL3sPCWZbG4Tp5ppHgIFlST-hLY0JytG9g9Qu5t57yjdWoP-4OvQ",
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
        "value": "2026-11-29T04:12:50.070766+00:00"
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
        "value": "2026-11-29T04:12:50.070766+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 with hot-fix patches"
      },
      "id": "zy0pRSmdBo7X1JJu5xVdFF0lVBVNcUq5iiWL3sPCWZbG4Tp5ppHgIFlST-hLY0JytG9g9Qu5t57yjdWoP-4OvQ",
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
        "value": "2026-11-29T04:12:50.076757+00:00"
      }
    }
  ]
}

--- Goal step: start step 0 ---
Step 0 started on goal zy0pRSmdBo7X1JJu5xVdFF0lVBVNcUq5iiWL3sPCWZbG4Tp5ppHgIFlST-hLY0JytG9g9Qu5t57yjdWoP-4OvQ
--- Goal step: complete step 0 ---
Step 0 completed on goal zy0pRSmdBo7X1JJu5xVdFF0lVBVNcUq5iiWL3sPCWZbG4Tp5ppHgIFlST-hLY0JytG9g9Qu5t57yjdWoP-4OvQ
--- Goal step: fail step 1 ---
Step 1 failed on goal zy0pRSmdBo7X1JJu5xVdFF0lVBVNcUq5iiWL3sPCWZbG4Tp5ppHgIFlST-hLY0JytG9g9Qu5t57yjdWoP-4OvQ

--- Completing goal ---
Goal status: pending_review
--- Approving goal ---
Goal status after approve: in_progress

--- Creating goal to reject ---
--- Rejecting goal ---
Goal status after reject: failed


--- Creating task ---
Created task: Hourly Health Check (id: OF3NxnZH9ZvMbKTBqJOYq9gE16S8IPaRu4IN52PoZtoq2YUA63R3D9FVBJ-nhx2uKaT0L6XRfM7W-2viHAa0Bg)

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
      "id": "OF3NxnZH9ZvMbKTBqJOYq9gE16S8IPaRu4IN52PoZtoq2YUA63R3D9FVBJ-nhx2uKaT0L6XRfM7W-2viHAa0Bg",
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
Created agent: SupportBot (id: SqJWD1UY51pdC4CiBEXgkJ94wcbOrt9nHSwgAWp_BGof5WI1k3iROwqI8dv7RixpojSZf_3Ad8Br-VjIbbr1TQ)

--- Listing agents ---
Agents: {
  "count": 1,
  "items": [
    {
      "deployment_id": {
        "type": "String",
        "value": "deploy_prod_1"
      },
      "id": "SqJWD1UY51pdC4CiBEXgkJ94wcbOrt9nHSwgAWp_BGof5WI1k3iROwqI8dv7RixpojSZf_3Ad8Br-VjIbbr1TQ",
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
By name: SupportBot (id: SqJWD1UY51pdC4CiBEXgkJ94wcbOrt9nHSwgAWp_BGof5WI1k3iROwqI8dv7RixpojSZf_3Ad8Br-VjIbbr1TQ)

--- Updating agent ---
Updated agent: SupportBot

--- Getting agents by deployment ---
Agents in deployment: {
  "count": 0,
  "items": []
}
WARNING: agents-by-deployment omitted created agent SqJWD1UY51pdC4CiBEXgkJ94wcbOrt9nHSwgAWp_BGof5WI1k3iROwqI8dv7RixpojSZf_3Ad8Br-VjIbbr1TQ; TODO: check/fix the server-side deployment lookup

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
  POST /api/functions/jwt_register_ts_41912_1795925571105 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_login_ts_41912_1795925571105 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_verify_ts_41912_1795925571105 { "token": "<jwt>" }

Set JWT_SECRET in ekoDB's environment_vars whitelist before invoking.

✓ Cleaned up demo functions
=== ekoDB KV Document Linking Example (TypeScript) ===

--- Setup: creating KV key and documents ---
Set KV key: session:admin
Inserted document 1: nShIdqj1jtPDJqLAIKJ-4MVlufqeAupNIcEx1bM_6FqinTDWTiHEk8aBWAZUOo2ZwU6c6m1aChk_xOu0Ujcuxw
Inserted document 2: R9ZzPccQPYSWxpMwzWBfsW4LmweFCxNzQQm0rjWpUWbI9ZlEqhHcycprx60d9SOdG14Wtt7oEjUQIz2CiBUhyA

--- Linking documents to KV key ---
Linked doc nShIdqj1jtPDJqLAIKJ-4MVlufqeAupNIcEx1bM_6FqinTDWTiHEk8aBWAZUOo2ZwU6c6m1aChk_xOu0Ujcuxw: null
Linked doc R9ZzPccQPYSWxpMwzWBfsW4LmweFCxNzQQm0rjWpUWbI9ZlEqhHcycprx60d9SOdG14Wtt7oEjUQIz2CiBUhyA: null

--- Getting links for KV key ---
Links: [
  {
    "collection": "kv_links_example_ts_41963_1795925571511",
    "document_id": "nShIdqj1jtPDJqLAIKJ-4MVlufqeAupNIcEx1bM_6FqinTDWTiHEk8aBWAZUOo2ZwU6c6m1aChk_xOu0Ujcuxw",
    "field_path": null,
    "created_at": "2026-11-29T04:12:51.578640Z",
    "last_accessed": "2026-11-29T04:12:51.580060Z",
    "metadata": {}
  },
  {
    "collection": "kv_links_example_ts_41963_1795925571511",
    "document_id": "R9ZzPccQPYSWxpMwzWBfsW4LmweFCxNzQQm0rjWpUWbI9ZlEqhHcycprx60d9SOdG14Wtt7oEjUQIz2CiBUhyA",
    "field_path": null,
    "created_at": "2026-11-29T04:12:51.579398Z",
    "last_accessed": "2026-11-29T04:12:51.580060Z",
    "metadata": {}
  }
]

--- Unlinking document ---
Unlinked doc R9ZzPccQPYSWxpMwzWBfsW4LmweFCxNzQQm0rjWpUWbI9ZlEqhHcycprx60d9SOdG14Wtt7oEjUQIz2CiBUhyA: null

--- Verifying remaining links ---
Remaining links: [
  {
    "collection": "kv_links_example_ts_41963_1795925571511",
    "document_id": "nShIdqj1jtPDJqLAIKJ-4MVlufqeAupNIcEx1bM_6FqinTDWTiHEk8aBWAZUOo2ZwU6c6m1aChk_xOu0Ujcuxw",
    "field_path": null,
    "created_at": "2026-11-29T04:12:51.578640Z",
    "last_accessed": "2026-11-29T04:12:51.581169Z",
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
  kv_ops_ts_42034_1795925571995:cache:product:1: success
  kv_ops_ts_42034_1795925571995:cache:product:2: success
  kv_ops_ts_42034_1795925571995:cache:product:3: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  kv_ops_ts_42034_1795925571995:cache:product:1: { name: 'Product 1', price: 29.99 }
  kv_ops_ts_42034_1795925571995:cache:product:2: { price: 39.99, name: 'Product 2' }
  kv_ops_ts_42034_1795925571995:cache:product:3: { name: 'Product 3', price: 49.99 }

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
  kv_ops_ts_42034_1795925571995:cache:product:1: deleted
  kv_ops_ts_42034_1795925571995:cache:product:2: deleted
  kv_ops_ts_42034_1795925571995:cache:product:3: deleted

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
Response: It depends on the color system: **red, yellow, and blue** are the traditional art primaries; **red, green, and blue** are used for light.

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
=== ekoDB Schedule Management Example (TypeScript) ===

--- Creating schedule ---
Created schedule: Nightly Database Backup (id: 95a5405c-1397-4299-b831-13770b811598, cron: 0 0 2 * * *)

--- Listing schedules ---
Schedules: {
  "count": 1,
  "schedules": [
    {
      "created_at": "2026-11-29T04:12:57.337527Z",
      "created_by": {
        "key_id": "3a0cdba0da7c060610042783cc758f1f",
        "key_label": "default_admin"
      },
      "cron_expression": "0 0 2 * * *",
      "description": null,
      "enabled": true,
      "function_label": "schedule_noop_typescript_42596_1795925577308",
      "id": "95a5405c-1397-4299-b831-13770b811598",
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
      "updated_at": "2026-11-29T04:12:57.337527Z"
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
  "schedule_id": "95a5405c-1397-4299-b831-13770b811598",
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
  1. Score: 13.200, Matched: bio, title
  2. Score: 13.200, Matched: bio, title
  3. Score: 13.200, Matched: title, bio
  4. Score: 13.200, Matched: bio, title

3. Search with field weights:
Found 4 results with weighted fields
  1. Score: 26.400, Matched: title, bio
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
  1. Score: 0.777, Matched:
  2. Score: 0.767, Matched:
  3. Score: 0.754, Matched:

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.511, Matched: title, content
  2. Score: 0.902, Matched: title, content
  3. Score: 0.307, Matched:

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
  id: 'xunorkr5aoI-ik3Lhb2wgUJ9zt7aLOmm4BuGqzWKHvk6rSxincWWNIKjNvaXRW9czvy9_gFVD9O2iCJmI7xULQ'
}

=== Find by ID ===
Found: {
  price: { type: 'Float', value: 99.99 },
  tags: { value: [ 'tag1', 'tag2', 'tag3' ], type: 'Array' },
  metadata: { value: { nested: [Object], key: 'value' }, type: 'Object' },
  embedding: { value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ], type: 'Array' },
  user_id: { value: '550e8400-e29b-41d4-a716-446655440000', type: 'String' },
  categories: { type: 'Array', value: [ 'electronics', 'computers' ] },
  active: { type: 'Boolean', value: true },
  value: { type: 'Integer', value: 42 },
  created_at: { type: 'String', value: '2026-11-29T04:12:58.808Z' },
  data: { value: 'aGVsbG8gd29ybGQ=', type: 'String' },
  id: 'xunorkr5aoI-ik3Lhb2wgUJ9zt7aLOmm4BuGqzWKHvk6rSxincWWNIKjNvaXRW9czvy9_gFVD9O2iCJmI7xULQ',
  name: { value: 'Test Record', type: 'String' }
}

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Test Record
  value (Integer): 42
  active (Boolean): true
  price (Decimal): 99.99
  created_at (DateTime): 2026-11-29T04:12:58.808Z
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): [ 'tag1', 'tag2', 'tag3' ]
  metadata (Object): { nested: { deep: true }, key: 'value' }
  embedding (Vector): [ 0.1, 0.2, 0.3, 0.4, 0.5 ]
  categories (Set): [ 'electronics', 'computers' ]
  data (Bytes): 11 bytes
Plain record: {
  price: 99.99,
  tags: [ 'tag1', 'tag2', 'tag3' ],
  metadata: { nested: { deep: true }, key: 'value' },
  embedding: [ 0.1, 0.2, 0.3, 0.4, 0.5 ],
  user_id: '550e8400-e29b-41d4-a716-446655440000',
  categories: [ 'electronics', 'computers' ],
  active: true,
  value: 42,
  created_at: '2026-11-29T04:12:58.808Z',
  data: 'aGVsbG8gd29ybGQ=',
  id: 'xunorkr5aoI-ik3Lhb2wgUJ9zt7aLOmm4BuGqzWKHvk6rSxincWWNIKjNvaXRW9czvy9_gFVD9O2iCJmI7xULQ',
  name: 'Test Record'
}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {
  metadata: { type: 'Object', value: { nested: [Object], key: 'value' } },
  created_at: { type: 'String', value: '2026-11-29T04:12:58.808Z' },
  data: { value: 'aGVsbG8gd29ybGQ=', type: 'String' },
  id: 'xunorkr5aoI-ik3Lhb2wgUJ9zt7aLOmm4BuGqzWKHvk6rSxincWWNIKjNvaXRW9czvy9_gFVD9O2iCJmI7xULQ',
  name: { value: 'Updated Record', type: 'String' },
  price: { type: 'Float', value: 99.99 },
  user_id: { type: 'String', value: '550e8400-e29b-41d4-a716-446655440000' },
  value: { type: 'Integer', value: 100 },
  active: { type: 'Boolean', value: true },
  tags: { type: 'Array', value: [ 'tag1', 'tag2', 'tag3' ] },
  categories: { type: 'Array', value: [ 'electronics', 'computers' ] },
  embedding: { type: 'Array', value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ] }
}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: Tw94ZNfNKZCGPw6c6y4ZQmsaewlw47EbkgbE8MoRgXPlyBMZQ-3VWVfn9mM3J8TpAFdXFrKESeDtzZCsDXbJeg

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
✓ Created native SWR script: github_user_native_ts (HZf9hbBYvWW1eDLIOXHXovGP3RxbYr2aSjMH2QN7l3BioDkru0kcnmMKnz-o4xiBuaZFhxGHPOBOlB7yNFCmng)

First call (cache miss - will fetch from GitHub API):
  Response time: 174ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 2ms
  Speedup: 87.0x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_ts (1R2kKMZxsBPwGdP7LCd4jAgWgNp_X5nJm9O1042CDqFS_G-nRL300lqzaBlq76A3RkdW9xY2e-QjMwlf97YI3g)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_ts' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_ts (BmpubWSSdba1sjggjZD3BpaPpgPCudZYu9MVkE1BYC6w5RuaYShz2l2pm7HFid9T7GsyMsvQ-TQq5yEkIclB6g)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_ts' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_ts (OF9ggwe36uane_nd6cQOP-aaiuE0jTU3FU6bPABs09z1fzgZyHM1Jm5tUMnfIQZ0rKzC2qUHNbkPB1Qu7rYWGw)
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
✓ Created SWR script: fetch_api_user_ts_43147_1795925581093 (NjVqTdCih41XVlCmRnWRZiKpsB4qjsHc6m6PwmrrcQk_vpBojsBXF91sU3swTnTgid3zRu-sz7AAxOq7B9t0iA)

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
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets"
          },
          "phone": "1-770-736-8031 x56442",
          "name": "Leanne Graham",
          "username": "Bret",
          "website": "hildegard.org",
          "address": {
            "city": "Gwenborough",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "zipcode": "92998-3874",
            "suite": "Apt. 556",
            "street": "Kulas Light"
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
Response time: 2ms (served from cache)
Result (cached): {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "id": 1,
          "email": "Sincere@april.biz",
          "company": {
            "catchPhrase": "Multi-layered client-server neural-net",
            "name": "Romaguera-Crona",
            "bs": "harness real-time e-markets"
          },
          "phone": "1-770-736-8031 x56442",
          "name": "Leanne Graham",
          "username": "Bret",
          "website": "hildegard.org",
          "address": {
            "city": "Gwenborough",
            "geo": {
              "lat": "-37.3159",
              "lng": "81.1496"
            },
            "zipcode": "92998-3874",
            "suite": "Apt. 556",
            "street": "Kulas Light"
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
✓ Lightning fast cache hit

=== Advanced: SWR with Data Enrichment ===

Creating product enrichment function...
✓ Created enrichment script: fetch_product_reviews_ts_43147_1795925581093 (qlSSmaJtL-zlYT02qT1wmpLSGKL7x2YEWjNDo9Io9vBrUurlP5aZr0K-LOOtA0sORW6WtxrDdHtYX01VXnMEmQ)

Step 4: Call enrichment function - Fetches from 2 APIs + stores merged result
Enriched data: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "rating": 2.56,
          "price": 9.99,
          "dimensions": {
            "width": 15.14,
            "height": 13.08,
            "depth": 22.99
          },
          "availabilityStatus": "In Stock",
          "tags": [
            "beauty",
            "mascara"
          ],
          "title": "Essence Mascara Lash Princess",
          "weight": 4,
          "images": [
            "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
          ],
          "returnPolicy": "No return policy",
          "minimumOrderQuantity": 48,
          "warrantyInformation": "1 week warranty",
          "stock": 99,
          "brand": "Essence",
          "category": "beauty",
          "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
          "discountPercentage": 10.48,
          "id": 1,
          "sku": "BEA-ESS-ESS-001",
          "shippingInformation": "Ships in 3-5 business days",
          "reviews": [
            {
              "rating": 3,
              "reviewerEmail": "eleanor.collins@x.dummyjson.com",
              "date": "2025-04-30T09:41:02.053Z",
              "comment": "Would not recommend!",
              "reviewerName": "Eleanor Collins"
            },
            {
              "reviewerEmail": "lucas.gordon@x.dummyjson.com",
              "rating": 4,
              "date": "2025-04-30T09:41:02.053Z",
              "comment": "Very satisfied!",
              "reviewerName": "Lucas Gordon"
            },
            {
              "date": "2025-04-30T09:41:02.053Z",
              "comment": "Highly impressed!",
              "rating": 5,
              "reviewerEmail": "eleanor.collins@x.dummyjson.com",
              "reviewerName": "Eleanor Collins"
            }
          ],
          "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
          "meta": {
            "barcode": "5784719087687",
            "qrCode": "https://cdn.dummyjson.com/public/qr-code.png",
            "updatedAt": "2026-05-23T11:27:41.868Z",
            "createdAt": "2025-10-09T14:47:01.588Z"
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
Created Alice: $1000 - ID: 6Xhgy7fzZ1tHVYDeLQcbUge0RZ2V3QVTTjM6DMBQd_LYvWqNBZMxIAV0TFxxkqVwEzNJiGeXkSGKkjuSzWY3dA
Created Bob: $500 - ID: HIYRWrOcITIoY0r6hpO8cBw-BTSQK3BH5_s2aoP3oCT4-kJstFuXvPdj1iAcfhBA-yVl5dofu-IcgEI4fPUb4w

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): a54caeb2-9e90-4df6-8bea-69ad2624a8a5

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
New transaction: 8f2c1f97-1a88-42b5-9f0d-19be4d5d6f2b
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Create User Function ===
Created user function with ID: hUtdSp8lh015iLc4DKG-9oh8Y-eHBLGPwmEP17enwMk6WA_lKuQYhPcTuHnHBouV-TY8jhDK4QE-QuCePPohhA

=== Get User Function ===
Retrieved: get_active_users_ts - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 5 user functions:
  - conc_demo_rl_fail_ts_39497_1795925554567: Rate-limit (fail mode)
  - conc_demo_rl_skip_ts_39497_1795925554567: Rate-limit (skip mode)
  - get_active_users_ts: Get Active Users
  - fetch_product_reviews_ts_43147_1795925581093: Fetch Product with Reviews (Multi-API)
  - get_active_users_client_ts: Get Active Users (Updated)

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
=== WebSocket Chat Streaming Example (TypeScript) ===

Created chat session: I0S1DGvuSPIIenBgz18PA60SJePOChZrIOHhRDtQKylGkqjug5zHuR0CgVqxt6FYfX5rqruY1cs_jlXMyqSh1w

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is Paris.

--- Stream ended ---
Message ID: xiZ94OrQOYhJZNR8x4jtfC-8y-K3aOMnAWP84UbqD8ApPuNXTQTZ0nXZOpHiqOnEt3jAVJrSOkq0x6kkS9s1xQ
Execution time: 675ms
Token usage: {"cached_input_tokens":0,"completion_tokens":11,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":34}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is Paris....
=== WebSocket Subscription Example ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_ts' ===
✓ Subscribed (subscription_id: sub_d30517fb25d440e089e341baa726f046)

=== Performing mutations to trigger notifications ===
Inserting a record...
✓ Inserted record: lb3RqXiqotpyiGTUDPQz5w_1-XAf4fyYi1x_k8_GHNBn9bHlOUTvGlWJuMKd7Or5iirHXbQ5g5LfrXF3JXiIbA
  📡 Notification received for lb3RqXiqotpyiGTUDPQz5w_1-XAf4fyYi1x_k8_GHNBn9bHlOUTvGlWJuMKd7Or5iirHXbQ5g5LfrXF3JXiIbA

Inserting another record...
✓ Inserted record: vQ1T5uLHDCiwvHRcQcXNFUitTJjwbNvswK9NIbtFKgEqGivjcXmWVcr6XnRlCCOJw-dwt_li8AJuolwLvN_Eew
  📡 Notification received for vQ1T5uLHDCiwvHRcQcXNFUitTJjwbNvswK9NIbtFKgEqGivjcXmWVcr6XnRlCCOJw-dwt_li8AJuolwLvN_Eew

=== Unsubscribing ===
✓ Unsubscribed: {"collection":"ws_subscribe_example_ts","found":true,"unsubscribed":true}

✓ WebSocket subscription example completed successfully
✓ Deleted collection 'ws_subscribe_example_ts'
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: zh2XwCewYCrmxTcKD4Gw0FsTGY0KR3DwlDCet-dDrDyyjedhjSSHKRVH2tg8Q6fDrNBaBy-kE9xpM5eZQjYgfw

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
   Inserted with ripple: {"id":"pk9DkcvZKsBkJmGmdXPvoCPJAdHlE3ZqMNtsn9s6VuQsh6XulzkEA-6biOK4CyHg221vQcf5zZ1Dj6TvEOLd2w"}

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: {"id":"lzeavogQlkyyliEzp6uapcWUkzXuzhkPmlfYxJlP40HT-eFtzUZyX0Ry55S1KxiKF5uFKZMZ5XVd_TjCQgZRGw"}

3. Update with bypass_ripple:
   Updated with bypass_ripple: {"id":"pk9DkcvZKsBkJmGmdXPvoCPJAdHlE3ZqMNtsn9s6VuQsh6XulzkEA-6biOK4CyHg221vQcf5zZ1Dj6TvEOLd2w","name":{"type":"String","value":"Product 1"},"price":{"type":"Integer","value":150}}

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
  Fields returned: ["id","email","name"]
  First user: Dave Brown <dave@example.com>

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: ["email","id","user_role","created_at","age","bio","name","avatar_url","status"]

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
    - Fields: ["bio","avatar_url","age","created_at","email","status","api_key","id","secret_token","name","user_role","password"]
  Projected query:
    - 3 fields per record
    - Fields: ["email","name","id"]
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
