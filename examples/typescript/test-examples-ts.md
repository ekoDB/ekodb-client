make test-examples-typescript
📦 Building TypeScript client library...

> @ekodb/ekodb-client@0.36.0 prepare
> npm run build


> @ekodb/ekodb-client@0.36.0 build
> tsc


up to date, audited 44 packages in 643ms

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

added 1 package, removed 1 package, and audited 13 packages in 540ms

1 package is looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts 3 packages have install scripts not yet covered by allowScripts:
npm warn install-scripts   ekodb-client-ts@0.36.0 (prepare: npm run build)
npm warn install-scripts   esbuild@0.28.1 (postinstall: node install.js)
npm warn install-scripts   fsevents@2.3.3 (install: (install scripts present))
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.
Admin permissions read successfully
=== ekoDB Advanced CRUD Example (TypeScript) ===

--- Inserting base record ---
Inserted: MMGzGTrJY_zcEAEJurdKdULrzr9gNSrYpl-zkchYhVdAUb888GKZ2a9er-EYh0X-J-N8NStAhI4Cij_uTtvcaQ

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
✓ Created session: CHPEXGZlmxZ7Ye5IHoCbCv0VX1EnrdaXHBlfkOVpOFqpJ_oB6o36NWHy-R2x3HLBKoNUB9tX4h2FnTicxYn4UA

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
✓ Created second session: juKfkjcuDHKkwdYgOtEmfDmlPZwP9ChHJpwA-txtJCe-GHt2v25a9EA8PKYTY-_H62d7sbNB1DMRwE3UqphtXA
✓ Sent message in second session
✓ Sessions merged successfully
  Total messages in merged session: 7

=== Feature 5: Delete Message ===
✓ Message deleted

✓ Messages remaining: 6

=== Cleanup ===
✓ Deleted chat session: CHPEXGZlmxZ7Ye5IHoCbCv0VX1EnrdaXHBlfkOVpOFqpJ_oB6o36NWHy-R2x3HLBKoNUB9tX4h2FnTicxYn4UA
✓ Deleted chat session: juKfkjcuDHKkwdYgOtEmfDmlPZwP9ChHJpwA-txtJCe-GHt2v25a9EA8PKYTY-_H62d7sbNB1DMRwE3UqphtXA
✓ Deleted collection

✓ All advanced chat features demonstrated successfully!
=== ekoDB Chat Basic Example ===

=== Inserting Sample Data ===
✓ Inserted 3 sample documents

=== Creating Chat Session ===
✓ Created session: n0yL6rNLvRmxbclrN7xVicTqltu-_d7y85anvJapTMVSTKn34ABggYFjZSIcgjLPr8lpBqA_b4q5_CsAVkdxyw

=== Sending Chat Message ===
Message ID: a2R_cltCrijXM5kktL10kF3xonZPPc5ZQJfreiNI1S-ARGZcc8ItqSzKL_5iDVtF81PxIC5lXwUtj8i2pOR8aw

=== AI Response ===
Available products and prices:

- ekoDB — $99
- ekoDB Pro — $299
- ekoDB Cloud — $499

=== Context Used (3 snippets) ===
  Snippet 1: {
  collection: 'client_chat_basic_ts',
  record: {
    id: 'DYu35LLTV4VzK-KnUQZuG9nYSf0JmDi5seN7xqoBGsDvdFE5RZknoLPS4kZQv_RSNwCBUbOkTUdRv_UfW1H-1A',
    price: 499,
    name: 'ekoDB Cloud',
    description: 'Fully managed cloud database service product'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 2: {
  collection: 'client_chat_basic_ts',
  record: {
    description: 'A high-performance database product with AI capabilities',
    name: 'ekoDB',
    price: 99,
    id: 'bIg6zYTK59ONeF21YUzNxZxsaj1u0T6UP66HRhYjJ2ZAO5eHquKB58ozScOZofboVj2gh3VhZ4Pl6VZfFvksHw'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}
  Snippet 3: {
  collection: 'client_chat_basic_ts',
  record: {
    description: 'Enterprise edition product with advanced features',
    id: 'eOQmhsQmWCUVbnBZ8DE0oFt2eiHDvMxjstK9-2zNA--3qo1ICFKVJTbN8QoyS2jhv0TLUkgSb5l5JN8Z2_1peQ',
    price: 299,
    name: 'ekoDB Pro'
  },
  score: 0.1111111111111111,
  matched_fields: [ 'description' ]
}

Execution Time: 766ms

=== Token Usage ===
Prompt tokens: 13733
Completion tokens: 34
Total tokens: 13767

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ Chat completed successfully
=== ekoDB Chat Message Stream (SSE) Example (TypeScript) ===

Created session: MrgPQ3RtOY2MdPNOElWqe4jh-fUZWqRQ5bFsdL5LbhLTUrnQoGDrrsDultBD-mA4Pa8twpFUH0dHVUx3rrZDmg

Streaming response for: 'What is ekoDB?'

{"__progress":"received"}{"__progress":"generating","model":"gpt-6-luna","provider":"openai"}**ekoDB** is an open-source database project aimed at applications involving AI agents. It provides a place for apps or agents to store and retrieve persistent data—such as records or context—rather than keeping everything only in a conversation or session.

The name isn’t a general database term, so the exact features depend on which ekoDB project or version you mean.

--- Stream complete ---
Message ID: Wpslg9gPQJN4358hQ3i5FwoLZUl1dNfNYkDAQ1CCzhQG0vD7ehAMQDYlI6yvnlWbXP3i3nD_58q-_5B71MhS3w
Execution time: 5403ms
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
✓ Created session: 4GxknHn2KQplxqo-SFaWSFmMNFWwrfRxOtZWTgkMClMqqF6f1-86fxOMe2MDrvRmEM5mOnrxyOpG7iIkwVJ2uA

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
✓ Created branch: HbpdQ1HzLdq4rCYBvzRCjXSUnKdKol44mOjCzQu-gw7-QrDnsBZhrctPm1y0fARGN1JbfIrOQFc_Mjej7SbWSA
  Parent: 4GxknHn2KQplxqo-SFaWSFmMNFWwrfRxOtZWTgkMClMqqF6f1-86fxOMe2MDrvRmEM5mOnrxyOpG7iIkwVJ2uA

=== Listing Sessions ===
✓ Found 2 sessions
  Session 1: HbpdQ1HzLdq4rCYBvzRCjXSUnKdKol44mOjCzQu-gw7-QrDnsBZhrctPm1y0fARGN1JbfIrOQFc_Mjej7SbWSA (Untitled)
  Session 2: 4GxknHn2KQplxqo-SFaWSFmMNFWwrfRxOtZWTgkMClMqqF6f1-86fxOMe2MDrvRmEM5mOnrxyOpG7iIkwVJ2uA (Untitled)

=== Getting Session Details ===
✓ Session details retrieved
  Messages: 4

=== Deleting Branch Session ===
✓ Deleted branch session: HbpdQ1HzLdq4rCYBvzRCjXSUnKdKol44mOjCzQu-gw7-QrDnsBZhrctPm1y0fARGN1JbfIrOQFc_Mjej7SbWSA

=== Cleanup ===
✓ Deleted session
✓ Deleted collection

✓ All session management operations completed successfully
✓ Client created

=== Create Collection (via insert) ===
Collection created with first record: _9PGrfioF1ZNeK0VJSDB6j3Yz09SZVY9Utf-I--Bk8LpRXgWPLKKPU4ielhzZpivieoqCnaR96xiqjp3FuTXzQ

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
  POST /api/functions/conc_demo_pay_ts_4123_1796350586069 { "idempotency_key": "...", "amount": 100 }
  POST /api/functions/conc_demo_rl_fail_ts_4123_1796350586069 { "user_id": 42 }
  POST /api/functions/conc_demo_rl_skip_ts_4123_1796350586069 { "user_id": 42 }
  POST /api/functions/conc_demo_lock_ts_4123_1796350586069 { "resource": "queue:drain" }

✓ Cleaned up demo functions
=== ekoDB Convenience Methods Example ===

=== Native Object Creation ===
✓ Created record with plain object: {
  id: 'YOg06BskpfNm9VswPtWMMlyjUzrgp94CrA3DSUOhF79kJLGAQHTylpbL1eKmDBnDnLUF7TL7VTuPtjr6afT0cw'
}

=== Upsert Operation ===
✓ First upsert (update): {
  id: 'YOg06BskpfNm9VswPtWMMlyjUzrgp94CrA3DSUOhF79kJLGAQHTylpbL1eKmDBnDnLUF7TL7VTuPtjr6afT0cw',
  name: { value: 'Alice Johnson', type: 'String' },
  active: { value: true, type: 'Boolean' },
  age: { type: 'Integer', value: 29 },
  email: { type: 'String', value: 'alice.j@newdomain.com' }
}
✓ Second upsert (insert): { id: 'new-user-id' }

=== Find One Operation ===
✓ Found user by email: {
  id: 'YOg06BskpfNm9VswPtWMMlyjUzrgp94CrA3DSUOhF79kJLGAQHTylpbL1eKmDBnDnLUF7TL7VTuPtjr6afT0cw',
  age: { value: 29, type: 'Integer' },
  name: { type: 'String', value: 'Alice Johnson' },
  email: { value: 'alice.j@newdomain.com', type: 'String' },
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
✓ Inserted document: uznRiqmhKI18u1Yo0dOpXdberjSy3scOxibWx0vDnCe1EtXmHjCy6Zd0k1Fz7C5jgyqC-aMSWgUdd209U-pPcg

=== Insert Document with TTL (5 minutes) ===
✓ Inserted document: 4E5jMKRsP_sA_Anbh_5ma5j0QOqqR6BLAYks9qbjfwcn8g_TxSWXyrVdT50visx0KaTRQscdD01SdBLLxNFkaQ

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
✓ Edge cache script created: fvMpZtVUH8UyVWwLJhcpdFZZHlTPtjQWGR0T9mgnCVdwK7nI2A0tFHxpm07u4L96rbm4iFxkOnl2yFy_2fso2A

Call 1: Cache miss (fetches from API)
Response time: 118ms
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "company": {
            "name": "Romaguera-Crona",
            "catchPhrase": "Multi-layered client-server neural-net",
            "bs": "harness real-time e-markets"
          },
          "phone": "1-770-736-8031 x56442",
          "address": {
            "suite": "Apt. 556",
            "zipcode": "92998-3874",
            "street": "Kulas Light",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            },
            "city": "Gwenborough"
          },
          "email": "Sincere@april.biz",
          "name": "Leanne Graham",
          "id": 1,
          "username": "Bret",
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
Response time: 1ms (118x faster!)
Result: {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "company": {
            "name": "Romaguera-Crona",
            "catchPhrase": "Multi-layered client-server neural-net",
            "bs": "harness real-time e-markets"
          },
          "phone": "1-770-736-8031 x56442",
          "address": {
            "suite": "Apt. 556",
            "zipcode": "92998-3874",
            "street": "Kulas Light",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            },
            "city": "Gwenborough"
          },
          "email": "Sincere@april.biz",
          "name": "Leanne Graham",
          "id": 1,
          "username": "Bret",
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
   ⏱️  Duration: 72ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "type": "Object",
    "value": {
      "address": {
        "street": "Kulas Light",
        "city": "Gwenborough",
        "suite": "Apt. 556",
        "zipcode": "92998-3874",
   ...

Second call (cache hit - from cache):
   ⏱️  Duration: 1ms
   📊 Records: 1
   📦 Data: {
  "value": {
    "value": {
      "address": {
        "street": "Kulas Light",
        "city": "Gwenborough",
        "suite": "Apt. 556",
        "zipcode": "92998-3874",
        "geo": {
        ...
   🚀 Cache speedup: 72.0x faster!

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
   {"category":{"value":"Furniture","type":"String"},"avg_price":{"value":365.6666666666667,"type":"Float"},"count":{"type":"Integer","value":3}}
   {"category":{"type":"String","value":"Electronics"},"avg_price":{"type":"Float","value":367},"count":{"value":5,"type":"Integer"}}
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
   Vector databases are designed to store and search **embeddings**—numerical representations of text, images, audio, or other data. Their main benefits are:

- **Semantic search:** Find items by meaning or similarity, not just exact keywords.
- **Fast nearest-neighbor search:** Quickly retrieve similar items from large collections.
- **Metadata filtering:** Combine similarity search with filters such as date, category, or access permissions.
- **Useful for AI applications:** Support retrieval-augmented generation (RAG), recommendations, image search, and deduplication.
- **Scalable vector operations:** Provide indexing and infrastructure specialized for storing and searching high-dimensional vectors.

They’re most useful when similarity-based retrieval is central to an application; for small datasets or simple keyword search, a traditional database may be enough.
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

✅ Function saved: OE7LfdEfZT446NNIVUrKvu88hdAqo-F63rr_BopIBUPzcHogRNifjLpuhDomgE3q32s4Q5w4rVh0YnWm6uxDdw
📊 Found 2 product groups
   {"count":{"value":2,"type":"Integer"},"avg_price":{"type":"Float","value":474},"category":{"type":"String","value":"Furniture"}}
   {"count":{"value":3,"type":"Integer"},"avg_price":{"value":575.6666666666666,"type":"Float"},"category":{"type":"String","value":"Electronics"}}
⏱️  Execution time: 0ms

📝 Example 2: Simple Product Listing

✅ Function saved
📊 Found 5 products
⏱️  Execution time: 0ms

📝 Example 3: Count by Category

✅ Function saved
📊 Found 2 categories
   {"category":{"value":"Furniture","type":"String"},"count":{"value":2,"type":"Integer"}}
   {"count":{"value":3,"type":"Integer"},"category":{"type":"String","value":"Electronics"}}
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
   {"count":{"type":"Integer","value":7},"avg_score":{"value":70,"type":"Float"},"role":{"value":"user","type":"String"}}
   {"role":{"value":"admin","type":"String"},"count":{"value":3,"type":"Integer"},"avg_score":{"value":20,"type":"Float"}}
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

✅ Inserted order: neqjWgf6RjYVbC9Lgws8Q4azohpLitQL8rCIJ3pRnXLn4eRMNoNpaghffqNclwHALfZbyw9gxWvUFuhkAETWMg
✅ Inserted 2 products with wrapped types

📝 Example 2: UserFunction with Wrapped Type Parameters

✅ Function saved: WyEuhEdV4z_6mYPyaPa2c9HUlwb5uMG4X4RkU_1kWQCFtD6dxaRWl8_YG3iCnDmA6UtryV86v4bt9Hyecw9SMQ
📊 Created order via script
⏱️  Execution time: 0ms

📝 Example 3: Basic KV Store Operations

✅ Set session data
📊 Retrieved session: {"type":"Object","value":{"role":"admin","userId":"user_abc"}}
🔍 Key exists: true
✅ Set cached data with 1 hour TTL
🗑️  Deleted session

📝 Example 4: KV Operations in Functions

✅ Function saved: Zwy_nt-eQXhewycAllNPXoZ2oyp_h3RDd4DOG5DLRL4L-R3U65wn9dGOH1JPw-mFN37dcpuP4xFo8Q_1i6eYLA
📊 Cached and retrieved product data
⏱️  Execution time: 0ms

📝 Example 5: KV Pattern Query

✅ Set 4 config entries
📊 Found 3 app config entries
📊 Found 4 total config entries

📝 Example 6: Combined Wrapped Types + KV Function

✅ Function saved: Qmr5qOSGeZdytkESKmso5UW11vooGhvq6eXTxyNcirUJ5z0fyhTTpdKn0gZtXOMrrgQH_CCunVvclI3gtZgayQ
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
   2. Database Design Principles (Database)
   3. Introduction to Machine Learning (AI)
   4. Getting Started with ekoDB (Database)
   5. Natural Language Processing (AI)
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
✅ Function saved: _90LXfhkLZYJmEKZ71N5kp0Rcmj7oHgbnloyyeDk8zcscJvX7fh7bAwuVWDFeMkR0ugHK23M6BoBjtuxhPURuQ
📊 Found 5 active users

📝 Example 2: Parameterized Function

✅ Function saved: Y1ReCJ6zvsAmmAw_MWo7XiuG7CfNpS3SkZjekxtiJqvPUeNj8gVoM6XkGYibZXOFIPCgRGLBkutfmJMWNdlBzA
📊 Found 3 users (limited)

📝 Example 3: Aggregation Function

✅ Function saved: G7W7KRP4HlsjlOh2Z0etSjb9683VY6dRiEcCHHI3lE_cciFWyNjY3UAvBDI_vVVuSqVi5fi5dYXcewgVtMrZaA
📊 Statistics: 2 groups
   {"avg_score":{"value":60,"type":"Float"},"status":{"type":"String","value":"active"},"count":{"type":"Integer","value":5}}
   {"count":{"value":5,"type":"Integer"},"status":{"type":"String","value":"inactive"},"avg_score":{"type":"Float","value":50}}

📝 Example 4: UserFunction Management

📋 Total scripts: 14
🔍 Retrieved script: Get Active Users
✏️  function updated
🗑️  function deleted

ℹ️  Note: GET/UPDATE/DELETE use IDs. Only CALL supports labels.

✅ All examples completed!
=== ekoDB Goal Template CRUD Example (TypeScript) ===

--- Creating goal template ---
Created template: Data Migration (id: HPoihCizb4qfeNe5Dmn14tAjm8_owYzmuL28khvlhpdSrE_PN_CzEB_IyXzK2wuahOlQFs_CHSkb1W6sJIuwGg)

--- Listing templates ---
Templates: {
  count: 1,
  items: [
    {
      description: [Object],
      id: 'HPoihCizb4qfeNe5Dmn14tAjm8_owYzmuL28khvlhpdSrE_PN_CzEB_IyXzK2wuahOlQFs_CHSkb1W6sJIuwGg',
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
Created goal: Deploy v2.0 (id: LN2jg9-CHZCT9Yis8vpeLG9cc9746Y2ASyYR77OYCgJyAIaERVBw1RLdqyb0RenByQxNSDwQqycGlBCe5tOpiQ)

--- Listing goals ---
Goals: {
  "count": 1,
  "goals": [
    {
      "created_at": {
        "type": "DateTime",
        "value": "2026-12-04T02:16:36.738581+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 to production"
      },
      "id": "LN2jg9-CHZCT9Yis8vpeLG9cc9746Y2ASyYR77OYCgJyAIaERVBw1RLdqyb0RenByQxNSDwQqycGlBCe5tOpiQ",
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
        "value": "2026-12-04T02:16:36.738581+00:00"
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
        "value": "2026-12-04T02:16:36.738581+00:00"
      },
      "description": {
        "type": "String",
        "value": "Ship version 2.0 with hot-fix patches"
      },
      "id": "LN2jg9-CHZCT9Yis8vpeLG9cc9746Y2ASyYR77OYCgJyAIaERVBw1RLdqyb0RenByQxNSDwQqycGlBCe5tOpiQ",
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
        "value": "2026-12-04T02:16:36.746663+00:00"
      }
    }
  ]
}

--- Goal step: start step 0 ---
Step 0 started on goal LN2jg9-CHZCT9Yis8vpeLG9cc9746Y2ASyYR77OYCgJyAIaERVBw1RLdqyb0RenByQxNSDwQqycGlBCe5tOpiQ
--- Goal step: complete step 0 ---
Step 0 completed on goal LN2jg9-CHZCT9Yis8vpeLG9cc9746Y2ASyYR77OYCgJyAIaERVBw1RLdqyb0RenByQxNSDwQqycGlBCe5tOpiQ
--- Goal step: fail step 1 ---
Step 1 failed on goal LN2jg9-CHZCT9Yis8vpeLG9cc9746Y2ASyYR77OYCgJyAIaERVBw1RLdqyb0RenByQxNSDwQqycGlBCe5tOpiQ

--- Completing goal ---
Goal status: pending_review
--- Approving goal ---
Goal status after approve: in_progress

--- Creating goal to reject ---
--- Rejecting goal ---
Goal status after reject: failed


--- Creating task ---
Created task: Hourly Health Check (id: hEl_6A8bregTDVpws8ejxyffYuepUiaKsHCUK_8OeH7yX5lyEuzP5X3kdlpCSGp9vIZslazSnBV58EHAnwVZ-w)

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
      "id": "hEl_6A8bregTDVpws8ejxyffYuepUiaKsHCUK_8OeH7yX5lyEuzP5X3kdlpCSGp9vIZslazSnBV58EHAnwVZ-w",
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
Created agent: SupportBot (id: vAszTDhu66bfKjz6HWPDRPfU8BKVAfiGt7WiD3C49oXeLyOzQx204ETINGjUY2VQ8g5t-rMfs0gcKCPSuR7baw)

--- Listing agents ---
Agents: {
  "count": 1,
  "items": [
    {
      "deployment_id": {
        "type": "String",
        "value": "deploy_prod_1"
      },
      "id": "vAszTDhu66bfKjz6HWPDRPfU8BKVAfiGt7WiD3C49oXeLyOzQx204ETINGjUY2VQ8g5t-rMfs0gcKCPSuR7baw",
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
By name: SupportBot (id: vAszTDhu66bfKjz6HWPDRPfU8BKVAfiGt7WiD3C49oXeLyOzQx204ETINGjUY2VQ8g5t-rMfs0gcKCPSuR7baw)

--- Updating agent ---
Updated agent: SupportBot

--- Getting agents by deployment ---
Agents in deployment: {
  "count": 0,
  "items": []
}
WARNING: agents-by-deployment omitted created agent vAszTDhu66bfKjz6HWPDRPfU8BKVAfiGt7WiD3C49oXeLyOzQx204ETINGjUY2VQ8g5t-rMfs0gcKCPSuR7baw; TODO: check/fix the server-side deployment lookup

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
  POST /api/functions/jwt_register_ts_11423_1796350597887 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_login_ts_11423_1796350597887 { "email": "a@b.com", "password": "s3cret" }
  POST /api/functions/jwt_verify_ts_11423_1796350597887 { "token": "<jwt>" }

Set JWT_SECRET in ekoDB's environment_vars whitelist before invoking.

✓ Cleaned up demo functions
=== ekoDB KV Document Linking Example (TypeScript) ===

--- Setup: creating KV key and documents ---
Set KV key: session:admin
Inserted document 1: 7BmJcAGjFAm126MUnAWcIMc25tGP522dpkbBMsssPckHGwDOAJZPlS9EZRmOrGgLLE5DVx-0gHz73HR5unhUlw
Inserted document 2: K9EFScm10_frJQKUPNel--JFxIRDx4hPvCjCaaYN-5n72cpG0BQJYVsBOr7YXdO2bYk7wD-kJeFx1ogOWhjI1g

--- Linking documents to KV key ---
Linked doc 7BmJcAGjFAm126MUnAWcIMc25tGP522dpkbBMsssPckHGwDOAJZPlS9EZRmOrGgLLE5DVx-0gHz73HR5unhUlw: null
Linked doc K9EFScm10_frJQKUPNel--JFxIRDx4hPvCjCaaYN-5n72cpG0BQJYVsBOr7YXdO2bYk7wD-kJeFx1ogOWhjI1g: null

--- Getting links for KV key ---
Links: [
  {
    "collection": "kv_links_example_ts_11648_1796350598331",
    "document_id": "K9EFScm10_frJQKUPNel--JFxIRDx4hPvCjCaaYN-5n72cpG0BQJYVsBOr7YXdO2bYk7wD-kJeFx1ogOWhjI1g",
    "field_path": null,
    "created_at": "2026-12-04T02:16:38.404646Z",
    "last_accessed": "2026-12-04T02:16:38.405499Z",
    "metadata": {}
  },
  {
    "collection": "kv_links_example_ts_11648_1796350598331",
    "document_id": "7BmJcAGjFAm126MUnAWcIMc25tGP522dpkbBMsssPckHGwDOAJZPlS9EZRmOrGgLLE5DVx-0gHz73HR5unhUlw",
    "field_path": null,
    "created_at": "2026-12-04T02:16:38.403575Z",
    "last_accessed": "2026-12-04T02:16:38.405499Z",
    "metadata": {}
  }
]

--- Unlinking document ---
Unlinked doc K9EFScm10_frJQKUPNel--JFxIRDx4hPvCjCaaYN-5n72cpG0BQJYVsBOr7YXdO2bYk7wD-kJeFx1ogOWhjI1g: null

--- Verifying remaining links ---
Remaining links: [
  {
    "collection": "kv_links_example_ts_11648_1796350598331",
    "document_id": "7BmJcAGjFAm126MUnAWcIMc25tGP522dpkbBMsssPckHGwDOAJZPlS9EZRmOrGgLLE5DVx-0gHz73HR5unhUlw",
    "field_path": null,
    "created_at": "2026-12-04T02:16:38.403575Z",
    "last_accessed": "2026-12-04T02:16:38.406797Z",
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
Retrieved value: { value: { username: 'john_doe', userId: 123 }, type: 'Object' }

=== KV Batch Set ===
✓ Batch set 3 keys
  kv_ops_ts_12090_1796350598867:cache:product:1: success
  kv_ops_ts_12090_1796350598867:cache:product:2: success
  kv_ops_ts_12090_1796350598867:cache:product:3: success

=== KV Batch Get ===
✓ Batch retrieved 3 values
  kv_ops_ts_12090_1796350598867:cache:product:1: { name: 'Product 1', price: 29.99 }
  kv_ops_ts_12090_1796350598867:cache:product:2: { name: 'Product 2', price: 39.99 }
  kv_ops_ts_12090_1796350598867:cache:product:3: { price: 49.99, name: 'Product 3' }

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
  kv_ops_ts_12090_1796350598867:cache:product:1: deleted
  kv_ops_ts_12090_1796350598867:cache:product:2: deleted
  kv_ops_ts_12090_1796350598867:cache:product:3: deleted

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
  {"name": "Jupiter", "diameter_km": 139820}
]

--- Blocking HTTP (for comparison) ---
Blocking response: Hello!

=== Done ===
=== ekoDB Schedule Management Example (TypeScript) ===

--- Creating schedule ---
Created schedule: Nightly Database Backup (id: 0519c65f-8523-45b5-a0ff-f9000b43fab3, cron: 0 0 2 * * *)

--- Listing schedules ---
Schedules: {
  "count": 1,
  "schedules": [
    {
      "created_at": "2026-12-04T02:16:43.577236Z",
      "created_by": {
        "key_id": "3a0cdba0da7c060610042783cc758f1f",
        "key_label": "default_admin"
      },
      "cron_expression": "0 0 2 * * *",
      "description": null,
      "enabled": true,
      "function_label": "schedule_noop_typescript_15139_1796350603546",
      "id": "0519c65f-8523-45b5-a0ff-f9000b43fab3",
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
      "updated_at": "2026-12-04T02:16:43.577236Z"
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
  "schedule_id": "0519c65f-8523-45b5-a0ff-f9000b43fab3",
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
  4. Score: 13.200, Matched: title, bio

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
  1. Score: 0.769, Matched:
  2. Score: 0.761, Matched:
  3. Score: 0.759, Matched:

7. Hybrid search (text + vector):
Found 3 results using hybrid search (text + vector)
  1. Score: 1.504, Matched: content, title
  2. Score: 0.904, Matched: title, content
  3. Score: 0.308, Matched:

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
  id: 'insdzL0q36p5P2AB10R1PhiEBB-wJWGTzNLo3KB_6S3g-jzTAWeyjTrr9yo7cYqEtbpXey35iX4KVMAvjqXMZQ'
}

=== Find by ID ===
Found: {
  metadata: { type: 'Object', value: { nested: [Object], key: 'value' } },
  embedding: { type: 'Array', value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ] },
  data: { type: 'String', value: 'aGVsbG8gd29ybGQ=' },
  user_id: { value: '550e8400-e29b-41d4-a716-446655440000', type: 'String' },
  id: 'insdzL0q36p5P2AB10R1PhiEBB-wJWGTzNLo3KB_6S3g-jzTAWeyjTrr9yo7cYqEtbpXey35iX4KVMAvjqXMZQ',
  tags: { value: [ 'tag1', 'tag2', 'tag3' ], type: 'Array' },
  value: { type: 'Integer', value: 42 },
  categories: { value: [ 'electronics', 'computers' ], type: 'Array' },
  name: { type: 'String', value: 'Test Record' },
  active: { value: true, type: 'Boolean' },
  price: { type: 'Float', value: 99.99 },
  created_at: { type: 'String', value: '2026-12-04T02:16:45.237Z' }
}

=== Extract Field Values (All Types) ===
Extracted values:
  name (String): Test Record
  value (Integer): 42
  active (Boolean): true
  price (Decimal): 99.99
  created_at (DateTime): 2026-12-04T02:16:45.237Z
  user_id (UUID): 550e8400-e29b-41d4-a716-446655440000
  tags (Array): [ 'tag1', 'tag2', 'tag3' ]
  metadata (Object): { nested: { deep: true }, key: 'value' }
  embedding (Vector): [ 0.1, 0.2, 0.3, 0.4, 0.5 ]
  categories (Set): [ 'electronics', 'computers' ]
  data (Bytes): 11 bytes
Plain record: {
  metadata: { nested: { deep: true }, key: 'value' },
  embedding: [ 0.1, 0.2, 0.3, 0.4, 0.5 ],
  data: 'aGVsbG8gd29ybGQ=',
  user_id: '550e8400-e29b-41d4-a716-446655440000',
  id: 'insdzL0q36p5P2AB10R1PhiEBB-wJWGTzNLo3KB_6S3g-jzTAWeyjTrr9yo7cYqEtbpXey35iX4KVMAvjqXMZQ',
  tags: [ 'tag1', 'tag2', 'tag3' ],
  value: 42,
  categories: [ 'electronics', 'computers' ],
  name: 'Test Record',
  active: true,
  price: 99.99,
  created_at: '2026-12-04T02:16:45.237Z'
}

=== Find with Query ===
Found documents: 1

=== Update Document ===
Updated: {
  created_at: { type: 'String', value: '2026-12-04T02:16:45.237Z' },
  user_id: { value: '550e8400-e29b-41d4-a716-446655440000', type: 'String' },
  name: { value: 'Updated Record', type: 'String' },
  active: { value: true, type: 'Boolean' },
  metadata: { type: 'Object', value: { nested: [Object], key: 'value' } },
  value: { value: 100, type: 'Integer' },
  categories: { type: 'Array', value: [ 'electronics', 'computers' ] },
  embedding: { type: 'Array', value: [ 0.1, 0.2, 0.3, 0.4, 0.5 ] },
  price: { type: 'Float', value: 99.99 },
  tags: { value: [ 'tag1', 'tag2', 'tag3' ], type: 'Array' },
  data: { type: 'String', value: 'aGVsbG8gd29ybGQ=' },
  id: 'insdzL0q36p5P2AB10R1PhiEBB-wJWGTzNLo3KB_6S3g-jzTAWeyjTrr9yo7cYqEtbpXey35iX4KVMAvjqXMZQ'
}

=== Delete Document ===
Deleted document

=== Cleanup ===
✓ Deleted collection

✓ All CRUD operations completed successfully
✓ Client created

=== Inserting Test Data ===
✓ Inserted test record: NxABQgcaIxNMIUuT7KnN1YE_0uyATXEfSg0PKs-Gkq8Vkq9p3Vf0XIl5X3-5yrlKH3Pdq4riNuXGoyJEc8AGoA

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
✓ Created native SWR script: github_user_native_ts (T-X_cdqK_iWWehJruWqA9_vEIjBBcac_fnlRxz9TYYaW40mKfA7ByXjT6QRh5koQyrovIL2MY8TJv80XN_OCJw)

First call (cache miss - will fetch from GitHub API):
  Response time: 144ms
  Records returned: 1

Second call (cache hit - instant from KV store):
  Response time: 1ms
  Speedup: 144.0x faster 🚀
  Records returned: 1


Example 2: SWR with Built-in Audit Trail
────────────────────────────────────────────────────────────────────────────────
Optional collection parameter for automatic request logging
✓ Created SWR script with audit trail: product_swr_audit_ts (Mg03yhrMgO2hV30HvYqCq3TfMwjp8IeECjlsc-usy4IDm_wZzLwGsUkFGQfq98K30NPwEiplsEm44P5KfS_AsQ)

Fetching product (will create audit trail entry):
  ✓ Product fetched and cached
  ✓ Audit record created in 'swr_audit_trail_ts' collection
  Records: 1


Example 3: SWR in Multi-Function Pipeline
────────────────────────────────────────────────────────────────────────────────
Fetch external data → Process → Store in collection
✓ Created enrichment pipeline: user_enrichment_pipeline_ts (VgqPcc9xgkZa9Bs25tP8jqmqHniw592Cn0G-9jtkszH44YV4P3apJ1ykQkm92yXgA8ZIvMaXNzDb3gxuAXJyOg)

Running pipeline:
  ✓ Data fetched from API (cached 30m)
  ✓ Enriched data stored in 'enriched_users_swr_ts' (TTL 24h)
  Pipeline returned 1 records


Example 4: Dynamic TTL Configuration
────────────────────────────────────────────────────────────────────────────────
TTL as parameter - supports duration strings, integers, ISO timestamps
✓ Created dynamic TTL script: flexible_cache_ts (fu8FKIsgWa0YyxdwR8dbf4chJK1llAVEOpvnwkh6zsR9NtG_CKiy_OvvpwnwRzcRn-uZrbv6oAzZmg00vz4JVw)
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
✓ Created SWR script: fetch_api_user_ts_17842_1796350607519 (b2WX7zm97Y96yZtBArPxA_aJaK4aiT10tA8ba1o2W4XIB3zkXAeYfVbe8l12db4_YkOahD_DsEbSsq19zuRNtw)

Step 2: First call - Cache miss, fetches from API
Result: {
  "records": [
    {
      "value": {
        "value": {
          "name": "Leanne Graham",
          "address": {
            "zipcode": "92998-3874",
            "suite": "Apt. 556",
            "street": "Kulas Light",
            "city": "Gwenborough",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            }
          },
          "phone": "1-770-736-8031 x56442",
          "username": "Bret",
          "company": {
            "catchPhrase": "Multi-layered client-server neural-net",
            "bs": "harness real-time e-markets",
            "name": "Romaguera-Crona"
          },
          "email": "Sincere@april.biz",
          "id": 1,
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
Response time: 2ms (served from cache)
Result (cached): {
  "records": [
    {
      "value": {
        "type": "Object",
        "value": {
          "name": "Leanne Graham",
          "address": {
            "zipcode": "92998-3874",
            "suite": "Apt. 556",
            "street": "Kulas Light",
            "city": "Gwenborough",
            "geo": {
              "lng": "81.1496",
              "lat": "-37.3159"
            }
          },
          "phone": "1-770-736-8031 x56442",
          "username": "Bret",
          "company": {
            "catchPhrase": "Multi-layered client-server neural-net",
            "bs": "harness real-time e-markets",
            "name": "Romaguera-Crona"
          },
          "email": "Sincere@april.biz",
          "id": 1,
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
✓ Created enrichment script: fetch_product_reviews_ts_17842_1796350607519 (ln-C4qBnRRuPefBBKyZcGmWosQXlH3shs1BKYsHYd9D6FuwBbzqm9MmzO15tXwM7eF9ODewWjpVcaUo7AYMePQ)

Step 4: Call enrichment function - Fetches from 2 APIs + stores merged result
Enriched data: {
  "records": [
    {
      "value": {
        "value": {
          "sku": "BEA-ESS-ESS-001",
          "stock": 99,
          "shippingInformation": "Ships in 3-5 business days",
          "availabilityStatus": "In Stock",
          "thumbnail": "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/thumbnail.webp",
          "returnPolicy": "No return policy",
          "dimensions": {
            "depth": 22.99,
            "width": 15.14,
            "height": 13.08
          },
          "discountPercentage": 10.48,
          "meta": {
            "createdAt": "2025-10-09T14:47:01.588Z",
            "updatedAt": "2026-05-23T11:27:41.868Z",
            "barcode": "5784719087687",
            "qrCode": "https://cdn.dummyjson.com/public/qr-code.png"
          },
          "description": "The Essence Mascara Lash Princess is a popular mascara known for its volumizing and lengthening effects. Achieve dramatic lashes with this long-lasting and cruelty-free formula.",
          "minimumOrderQuantity": 48,
          "reviews": [
            {
              "reviewerEmail": "eleanor.collins@x.dummyjson.com",
              "reviewerName": "Eleanor Collins",
              "date": "2025-04-30T09:41:02.053Z",
              "comment": "Would not recommend!",
              "rating": 3
            },
            {
              "reviewerName": "Lucas Gordon",
              "comment": "Very satisfied!",
              "date": "2025-04-30T09:41:02.053Z",
              "reviewerEmail": "lucas.gordon@x.dummyjson.com",
              "rating": 4
            },
            {
              "date": "2025-04-30T09:41:02.053Z",
              "reviewerName": "Eleanor Collins",
              "comment": "Highly impressed!",
              "rating": 5,
              "reviewerEmail": "eleanor.collins@x.dummyjson.com"
            }
          ],
          "weight": 4,
          "brand": "Essence",
          "images": [
            "https://cdn.dummyjson.com/product-images/beauty/essence-mascara-lash-princess/1.webp"
          ],
          "rating": 2.56,
          "title": "Essence Mascara Lash Princess",
          "price": 9.99,
          "category": "beauty",
          "id": 1,
          "warrantyInformation": "1 week warranty",
          "tags": [
            "beauty",
            "mascara"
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

=== Token Source Example ===

✓ Listed 28 collections with a token from the source
✓ Asked the source for a new token after clearing the cache

✓ Token source example complete
✓ Client created

=== Setup: Creating Test Accounts ===
Created Alice: $1000 - ID: -T6_opK48uu3bj5PlixnS8a7U7vwJQ71USUR-FEk64v8AzOvTF7Cy-k8PLixhDIttSQxj3GlHcCMNhixo8V8EA
Created Bob: $500 - ID: KdyRaVns9umqdUgmR3ySfF5wLZ632uDlVlhLKhxFhNp3tXGH1vDHcTXvODa5bP703AvQ5BFqi8Bu5FzxPPnMHg

=== Example 1: Begin Transaction ===
Transaction ID (server-default isolation): ea814e60-f58d-4929-973c-a953e830378e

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
New transaction: 76022697-2327-4ca6-96b1-2e928454f67e
Updated Bob: $700 → $600 (in transaction)
Status before rollback: Active
✓ Transaction rolled back

✓ Verified Bob remains $700 after rollback

=== Cleanup ===
✓ Deleted test account collection

✓ All client transaction examples completed
✓ Client created

=== Create User Function ===
Created user function with ID: BVHj_-ms84Tr76pnuA5rxz5BNXhe8XMbymvbIblWgbhQlNH0idFIDTCq3sOloNZYoLysUspfIYBW_p_P_YDNRQ

=== Get User Function ===
Retrieved: get_active_users_ts - Get Active Users
Description: Fetches all users and filters by active status

=== List All User Functions ===
Found 14 user functions:
  - fetch_product_enriched: Fetch Product with Enrichment
  - conc_demo_rl_fail_ts_86599_1795969362882: Rate-limit (fail mode)
  - get_active_users_ts: Get Active Users
  - fetch_github_user: Fetch GitHub User with Cache
  - fetch_product_reviews_ts_89580_1795969374673: Fetch Product with Reviews (Multi-API)
  - fetch_product_reviews_ts_62433_1795969270788: Fetch Product with Reviews (Multi-API)
  - fetch_product_reviews_ts_35513_1795969942249: Fetch Product with Reviews (Multi-API)
  - conc_demo_rl_skip_ts_86599_1795969362882: Rate-limit (skip mode)
  - conc_demo_rl_skip_ts_56246_1795969248887: Rate-limit (skip mode)
  - conc_demo_rl_fail_ts_56246_1795969248887: Rate-limit (fail mode)
  - get_active_users_client_ts: Get Active Users (Updated)
  - fetch_product_reviews_ts_17842_1796350607519: Fetch Product with Reviews (Multi-API)
  - get_active_users_client_js: Get Active Users (Updated)
  - client_functions_get_active_users_kt: Get Active Users (Updated)

=== Update User Function ===
User function updated successfully

=== Delete User Function ===
User function deleted successfully

✓ User Functions API example complete
=== WebSocket Chat Streaming Example (TypeScript) ===

Created chat session: PO5VBgdwTJO-ycab-1UKkmdD8NHTor7hwQtYQnQIBekRZ_3jywetU36eI0j1R0qN-LIRKsqD-e8h69YZ9InKTg

Sending message: 'What is the capital of France?'
{"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**.

--- Stream ended ---
Message ID: xlqlwIZgHCI9vM6gH13yIwnzTkQoKEpsbLWV6a3teGjioXUzHf7dTlVNw-j2mgPliANPTRYw42CTJvQL_PF_Dg
Execution time: 803ms
Token usage: {"cached_input_tokens":0,"completion_tokens":13,"prompt_tokens":23,"thinking_tokens":0,"total_tokens":36}

Full response: {"__progress":"received"}{"__progress":"generating","model":"gpt-5.6-luna","provider":"openai"}The capital of France is **Paris**....
=== WebSocket Subscription Example ===

✓ Authentication successful
✓ WebSocket connected

=== Subscribing to 'ws_subscribe_example_ts' ===
✓ Subscribed (subscription_id: sub_8e3e8daf50ef4fc1a0fee8560066498e)

=== Performing mutations to trigger notifications ===
Inserting a record...
✓ Inserted record: 4na_YrQvPwcY_7qULKw5wWe1pdbIAn-FPMZR0I2sTLYTEBAGDKkgTh2eytHbSHZuhTFZCgxZ6AjHQc0GTm11cQ
  📡 Notification received for 4na_YrQvPwcY_7qULKw5wWe1pdbIAn-FPMZR0I2sTLYTEBAGDKkgTh2eytHbSHZuhTFZCgxZ6AjHQc0GTm11cQ

Inserting another record...
✓ Inserted record: 867VO8hYFIjjw3jLHmjpSgIIOEUIFgwgO9pDDkrBtWBLNWxHSduHwjstF9YWGNyjbBo_j_qjUEPC9ea-qbi4uw
  📡 Notification received for 867VO8hYFIjjw3jLHmjpSgIIOEUIFgwgO9pDDkrBtWBLNWxHSduHwjstF9YWGNyjbBo_j_qjUEPC9ea-qbi4uw

=== Unsubscribing ===
✓ Unsubscribed: {"collection":"ws_subscribe_example_ts","found":true,"unsubscribed":true}

✓ WebSocket subscription example completed successfully
✓ Deleted collection 'ws_subscribe_example_ts'
✓ Client created

=== Insert Test Data with TTL ===
✓ Inserted document with TTL: 1lyPmP6uCw2SC9VJyrhrXObRno3NgPv8kWRVsm0DnKfb_oftA_6H0myCSFiS2r9OGQmO7FpmHgZhWTf9G8ECiQ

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
   Inserted with ripple: {"id":"M5NkleN-NBjoIo70xuGGulCCTgnRVi6YRCb3TsQpYoHDNtmigCpQSmplvUY9rCsI1qwPlFAB_5VklG2lqjjZpA"}

2. Insert with bypass_ripple:
   Inserted with bypass_ripple: {"id":"gS__Dy9Fne8335OQtcQh-deDiUjHCXuGNYruI266FYiyq5RETo4a6Z9GlghrQX67Y5TRqVwKzNGX1W2BSWaBXQ"}

3. Update with bypass_ripple:
   Updated with bypass_ripple: {"name":{"type":"String","value":"Product 1"},"id":"M5NkleN-NBjoIo70xuGGulCCTgnRVi6YRCb3TsQpYoHDNtmigCpQSmplvUY9rCsI1qwPlFAB_5VklG2lqjjZpA","price":{"type":"Integer","value":150}}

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
  First user: Alice Johnson <alice@example.com>

Example 2: Exclude sensitive fields (password, api_key, secret_token)
  Found 2 admins
  Sensitive fields excluded:
    - password: excluded
    - api_key: excluded
    - secret_token: excluded
  Fields returned: ["bio","id","user_role","email","status","age","avatar_url","created_at","name"]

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
    - Fields: ["api_key","created_at","password","name","age","bio","user_role","email","id","secret_token","status","avatar_url"]
  Projected query:
    - 3 fields per record
    - Fields: ["id","name","email"]
  Bandwidth savings: ~75% fewer fields

Cleaning up test data...
Cleanup complete

All projection examples completed successfully!
