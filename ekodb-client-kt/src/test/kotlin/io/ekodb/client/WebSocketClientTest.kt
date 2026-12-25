package io.ekodb.client

import io.ktor.client.*
import io.ktor.client.engine.mock.*
import kotlinx.serialization.json.*
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class WebSocketClientTest {
    // ========================================================================
    // MutationNotification Tests
    // ========================================================================

    @Test
    fun `MutationNotification construction`() {
        val notification = MutationNotification(
            collection = "users",
            event = "insert",
            recordIds = listOf("1", "2", "3"),
            timestamp = "2026-03-13T00:00:00Z"
        )
        assertEquals("users", notification.collection)
        assertEquals("insert", notification.event)
        assertEquals(3, notification.recordIds.size)
        assertEquals("1", notification.recordIds[0])
        assertEquals("2026-03-13T00:00:00Z", notification.timestamp)
    }

    @Test
    fun `MutationNotification with records`() {
        val records = buildJsonArray {
            add(buildJsonObject { put("id", "1"); put("name", "Alice") })
        }
        val notification = MutationNotification(
            collection = "users",
            event = "update",
            recordIds = listOf("1"),
            records = records,
            timestamp = "2026-03-13T00:00:00Z"
        )
        val notifRecords = notification.records
        assertNotNull(notifRecords)
        assertEquals(1, notifRecords.jsonArray.size)
    }

    @Test
    fun `MutationNotification equality`() {
        val n1 = MutationNotification("col", "insert", listOf("1"), null, "ts")
        val n2 = MutationNotification("col", "insert", listOf("1"), null, "ts")
        assertEquals(n1, n2)
    }

    // ========================================================================
    // ChatStreamEvent Tests
    // ========================================================================

    @Test
    fun `ChatStreamEvent Chunk`() {
        val event = ChatStreamEvent.Chunk("Hello world")
        assertEquals("Hello world", event.content)
    }

    @Test
    fun `ChatStreamEvent End`() {
        val tokenUsage = buildJsonObject {
            put("prompt_tokens", 10)
            put("completion_tokens", 20)
        }
        val event = ChatStreamEvent.End(
            messageId = "msg-1",
            tokenUsage = tokenUsage,
            executionTimeMs = 500
        )
        assertEquals("msg-1", event.messageId)
        assertEquals(500, event.executionTimeMs)
        assertNotNull(event.tokenUsage)
    }

    @Test
    fun `ChatStreamEvent End with contextWindow`() {
        val event = ChatStreamEvent.End(
            messageId = "msg-cw",
            executionTimeMs = 250,
            contextWindow = 128000
        )
        assertEquals("msg-cw", event.messageId)
        assertEquals(128000, event.contextWindow)
    }

    @Test
    fun `ChatStreamEvent End without contextWindow defaults to null`() {
        val event = ChatStreamEvent.End(
            messageId = "msg-2",
            executionTimeMs = 100
        )
        assertNull(event.contextWindow)
    }

    @Test
    fun `ChatStreamEvent ToolCall`() {
        val args = buildJsonObject { put("location", "NYC") }
        val event = ChatStreamEvent.ToolCall(
            chatId = "chat-1",
            callId = "call-123",
            toolName = "get_weather",
            arguments = args
        )
        assertEquals("get_weather", event.toolName)
        assertEquals("call-123", event.callId)
        assertEquals("chat-1", event.chatId)
    }

    @Test
    fun `ChatStreamEvent Error`() {
        val event = ChatStreamEvent.Error("Model unavailable")
        assertEquals("Model unavailable", event.error)
    }

    @Test
    fun `ChatStreamEvent sealed class pattern matching`() {
        val events: List<ChatStreamEvent> = listOf(
            ChatStreamEvent.Chunk("hi"),
            ChatStreamEvent.End("msg-1", executionTimeMs = 100),
            ChatStreamEvent.Error("fail"),
            ChatStreamEvent.ToolCall("c1", "call-1", "tool1", buildJsonObject {})
        )

        var chunks = 0
        var ends = 0
        var errors = 0
        var toolCalls = 0

        for (event in events) {
            when (event) {
                is ChatStreamEvent.Chunk -> chunks++
                is ChatStreamEvent.End -> ends++
                is ChatStreamEvent.Error -> errors++
                is ChatStreamEvent.ToolCall -> toolCalls++
            }
        }

        assertEquals(1, chunks)
        assertEquals(1, ends)
        assertEquals(1, errors)
        assertEquals(1, toolCalls)
    }

    // ========================================================================
    // ClientToolDefinition Tests
    // ========================================================================

    @Test
    fun `ClientToolDefinition construction`() {
        val params = buildJsonObject {
            put("type", "object")
            put("properties", buildJsonObject {
                put("location", buildJsonObject { put("type", "string") })
            })
        }
        val tool = ClientToolDefinition(
            name = "get_weather",
            description = "Get current weather",
            parameters = params
        )
        assertEquals("get_weather", tool.name)
        assertEquals("Get current weather", tool.description)
        assertNotNull(tool.parameters)
    }

    @Test
    fun `ClientToolDefinition equality`() {
        val params = buildJsonObject { put("type", "object") }
        val t1 = ClientToolDefinition("tool", "desc", params)
        val t2 = ClientToolDefinition("tool", "desc", params)
        assertEquals(t1, t2)
    }

    // ========================================================================
    // ChatSendOptions Tests
    // ========================================================================

    @Test
    fun `ChatSendOptions defaults`() {
        val opts = ChatSendOptions()
        assertEquals(null, opts.bypassRipple)
        assertEquals(null, opts.clientTools)
        assertEquals(null, opts.maxIterations)
        assertEquals(null, opts.confirmTools)
        assertEquals(null, opts.excludeTools)
    }

    @Test
    fun `ChatSendOptions with values`() {
        val opts = ChatSendOptions(
            bypassRipple = true,
            maxIterations = 5,
            excludeTools = listOf("shell_exec")
        )
        assertEquals(true, opts.bypassRipple)
        assertEquals(5, opts.maxIterations)
        assertEquals(listOf("shell_exec"), opts.excludeTools)
    }

    // ========================================================================
    // SubscribeOptions Tests
    // ========================================================================

    @Test
    fun `SubscribeOptions defaults`() {
        val opts = SubscribeOptions()
        assertEquals(null, opts.filterField)
        assertEquals(null, opts.filterValue)
    }

    @Test
    fun `SubscribeOptions with filter`() {
        val opts = SubscribeOptions(filterField = "status", filterValue = "active")
        assertEquals("status", opts.filterField)
        assertEquals("active", opts.filterValue)
    }

    // ========================================================================
    // WebSocketMessage Tests
    // ========================================================================

    // ========================================================================
    // Unsubscribe frame Tests
    // ========================================================================

    private fun newWsClient(): WebSocketClient {
        // The mock engine is never driven here: buildUnsubscribeFrame is a pure
        // frame builder that needs no live connection.
        val mockHttpClient = HttpClient(MockEngine { respond("") })
        return WebSocketClient("ws://localhost/api/ws", "test-token", mockHttpClient)
    }

    @Test
    fun `unsubscribe frame has expected wire shape`() {
        // Wire-format guard mirroring the TypeScript/Go Unsubscribe frame:
        // type tag "Unsubscribe", a top-level messageId, and payload.collection.
        val frame = newWsClient().buildUnsubscribeFrame("orders", "msg-unsub-1")
        assertEquals("Unsubscribe", frame["type"]?.jsonPrimitive?.content)
        assertEquals("msg-unsub-1", frame["messageId"]?.jsonPrimitive?.content)
        val payload = frame["payload"]?.jsonObject
        assertNotNull(payload)
        assertEquals("orders", payload["collection"]?.jsonPrimitive?.content)
        // payload carries exactly the collection and nothing else.
        assertEquals(1, payload.size)
    }

    @Test
    fun `cancelChat frame carries a messageId for ack correlation`() {
        // Regression guard: the CancelChat frame must include a top-level
        // messageId so a server ack can be correlated (and safely ignored)
        // rather than misrouted by the dispatcher's single-pending fallback.
        val frame = newWsClient().buildCancelChatFrame("chat-42", "msg-cancel-1")
        assertEquals("CancelChat", frame["type"]?.jsonPrimitive?.content)
        assertEquals("msg-cancel-1", frame["messageId"]?.jsonPrimitive?.content)
        val payload = frame["payload"]?.jsonObject
        assertNotNull(payload)
        assertEquals("chat-42", payload["chat_id"]?.jsonPrimitive?.content)
        assertEquals(1, payload.size)
    }

    @Test
    fun `WebSocketMessage data class`() {
        val payload = buildJsonObject { put("collection", "test") }
        val msg = WebSocketMessage("FindAll", "123", payload)
        assertEquals("FindAll", msg.type)
        assertEquals("123", msg.messageId)
        assertEquals("test", msg.payload["collection"]?.jsonPrimitive?.content)
    }

    // ========================================================================
    // ClientToolDef Tests (HTTP path)
    // ========================================================================

    @Test
    fun `ClientToolDef construction`() {
        val params = buildJsonObject { put("type", "object") }
        val tool = io.ekodb.client.types.ClientToolDef(
            name = "weather",
            description = "Get weather",
            parameters = params,
        )
        assertEquals("weather", tool.name)
        assertEquals("Get weather", tool.description)
        assertEquals("object", tool.parameters["type"]?.jsonPrimitive?.content)
    }

    @Test
    fun `ClientToolDef equality`() {
        val params = buildJsonObject { put("type", "object") }
        val t1 = io.ekodb.client.types.ClientToolDef("calc", "Calculator", params)
        val t2 = io.ekodb.client.types.ClientToolDef("calc", "Calculator", params)
        assertEquals(t1, t2)
    }

    @Test
    fun `ClientToolDef serialization`() {
        val params = buildJsonObject { put("type", "object") }
        val tool = io.ekodb.client.types.ClientToolDef("test", "Test tool", params)
        val json = kotlinx.serialization.json.Json.encodeToString(
            io.ekodb.client.types.ClientToolDef.serializer(), tool
        )
        assertTrue(json.contains("\"name\":\"test\""))
        assertTrue(json.contains("\"description\":\"Test tool\""))
    }

    // ========================================================================
    // MessagePack transcoding (WebSocket binary transport)
    // ========================================================================

    @Test
    fun `msgpack round-trips a request object identically to JSON`() {
        val request = buildJsonObject {
            put("type", "FindAll")
            put("messageId", "m1")
            putJsonObject("payload") {
                put("collection", "users")
                put("limit", 42)
                put("active", true)
                put("ratio", 1.5)
                put("note", JsonNull)
                putJsonArray("tags") { add("x"); add("y") }
            }
        }

        val bytes = jsonElementToMsgpack(request)
        val decoded = msgpackToJsonElement(bytes).jsonObject

        assertEquals("FindAll", decoded["type"]?.jsonPrimitive?.content)
        assertEquals("m1", decoded["messageId"]?.jsonPrimitive?.content)
        val payload = decoded["payload"]!!.jsonObject
        assertEquals("users", payload["collection"]?.jsonPrimitive?.content)
        assertEquals(42L, payload["limit"]?.jsonPrimitive?.long)
        assertEquals(true, payload["active"]?.jsonPrimitive?.boolean)
        assertEquals(1.5, payload["ratio"]?.jsonPrimitive?.double)
        assertTrue(payload["note"] is JsonNull)
        assertEquals(2, payload["tags"]!!.jsonArray.size)
        assertEquals("x", payload["tags"]!!.jsonArray[0].jsonPrimitive.content)
    }

    @Test
    fun `msgpack binary field decodes to a number array matching the JSON wire shape`() {
        // The server sends a Binary field as a msgpack bin; the client must
        // surface it as a number array (not base64), identical to the JSON
        // transport, so decoded data is the same regardless of transport.
        val packer = org.msgpack.core.MessagePack.newDefaultBufferPacker()
        packer.packMapHeader(1)
        packer.packString("photo")
        val raw = byteArrayOf(255.toByte(), 216.toByte(), 255.toByte())
        packer.packBinaryHeader(raw.size)
        packer.writePayload(raw)
        val bytes = packer.toByteArray()
        packer.close()

        val decoded = msgpackToJsonElement(bytes).jsonObject
        val photo = decoded["photo"]!!.jsonArray
        assertEquals(3, photo.size)
        assertEquals(255, photo[0].jsonPrimitive.int)
        assertEquals(216, photo[1].jsonPrimitive.int)
        assertEquals(255, photo[2].jsonPrimitive.int)
    }
}

/** The WebSocket frames the server must be able to parse (#414, #415). */
class WebSocketFramePayloadTest {
    @Test
    fun `text search sends its field list as search_fields`() {
        val payload = textSearchPayload("docs", "alpha", listOf("title"), 5)
        val options = payload["options"]!!.jsonObject
        assertEquals(listOf("title"), options["search_fields"]!!.jsonArray.map { it.jsonPrimitive.content })
        assertEquals(5, options["limit"]!!.jsonPrimitive.int)
        assertEquals("english", options["language"]!!.jsonPrimitive.content, "the server requires `language`")
        assertNull(options["fields"], "the server does not read `fields`")
        assertNull(textSearchPayload("docs", "alpha", null, null)["options"], "no options when none are given")
    }

    @Test
    fun `create collection without a schema sends empty fields`() {
        assertEquals(
            buildJsonObject {
                put("name", "things")
                put("schema", buildJsonObject { put("fields", buildJsonObject {}) })
            },
            createCollectionPayload("things", null),
        )
        val schema = buildJsonObject { put("fields", buildJsonObject { put("a", buildJsonObject { put("field_type", "String") }) }) }
        assertEquals(schema, createCollectionPayload("things", schema)["schema"], "control: a given schema is sent as given")
    }

    // The server compares a schema's field_type in exact case, so a WebSocket create sends the
    // exact name for any casing and refuses an unknown name, so nothing is sent.
    @Test
    fun `create collection sends every valid field type in exact case for exact lower and upper input`() {
        for (canonical in FieldTypeSchemaBuilder.canonicalFieldTypes) {
            for (input in listOf(canonical, canonical.lowercase(), canonical.uppercase())) {
                val schema = buildJsonObject {
                    put("fields", buildJsonObject {
                        put("f", buildJsonObject {
                            put("field_type", input)
                            put("required", true)
                        })
                    })
                }
                val sent = createCollectionPayload("things", schema)["schema"]!!.jsonObject
                    .getValue("fields").jsonObject.getValue("f").jsonObject
                assertEquals(JsonPrimitive(canonical), sent["field_type"], input)
                assertEquals(JsonPrimitive(true), sent["required"], input)
            }
        }
    }

    @Test
    fun `create collection refuses an unknown field type`() {
        for (name in listOf("", "str", "Strings", "Text", " String", "FutureType")) {
            val schema = buildJsonObject {
                put("fields", buildJsonObject { put("bad", buildJsonObject { put("field_type", name) }) })
            }
            val error = assertFailsWith<IllegalArgumentException>(name) {
                createCollectionPayload("things", schema)
            }
            assertTrue(error.message!!.contains("Field 'bad'") && error.message!!.contains("Unknown field type"), name)
        }
    }

    @Test
    fun `create collection refuses a non-string field_type such as null or number`() {
        val nonStringTypes = listOf<JsonElement>(
            JsonNull,
            JsonPrimitive(7),
            JsonPrimitive(true),
            buildJsonObject {},
            buildJsonArray {}
        )
        for (badType in nonStringTypes) {
            val schema = buildJsonObject {
                put("fields", buildJsonObject { put("bad", buildJsonObject { put("field_type", badType) }) })
            }
            val error = assertFailsWith<IllegalArgumentException>(badType.toString()) {
                createCollectionPayload("things", schema)
            }
            assertTrue(
                error.message!!.contains("Field 'bad'") && error.message!!.contains("Unknown field type"),
                badType.toString()
            )
        }
    }
}
