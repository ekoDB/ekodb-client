package io.ekodb.client

import io.ekodb.client.types.QueryIndex
import io.ekodb.client.types.QueryIndexRequest
import io.ekodb.client.types.QueryIndexType
import io.ekodb.client.types.Record
import io.ktor.client.*
import io.ktor.client.engine.mock.*
import io.ktor.client.plugins.HttpRequestTimeoutException
import io.ktor.client.plugins.contentnegotiation.*
import io.ktor.client.request.HttpRequestData
import io.ktor.http.*
import io.ktor.http.content.TextContent
import io.ktor.serialization.kotlinx.json.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.*
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue
import kotlin.test.fail

/**
 * Unit tests for ekoDB Kotlin client - EkoDBClient methods
 * Tests client methods with mock HTTP responses
 */
class EkoDBClientTest {
    private val testBaseUrl = "https://test.ekodb.net"
    private val testApiKey = "test_api_key_123"
    private val jsonOmitNulls = Json { explicitNulls = false }
    private val jsonIgnoreUnknownKeys = Json { ignoreUnknownKeys = true }

    // Helper to create mock engine that returns token first, then the actual response
    private fun createMockEngine(responseBody: String, statusCode: HttpStatusCode = HttpStatusCode.OK): MockEngine {
        var requestCount = 0
        return MockEngine { request ->
            requestCount++
            // First request is always token request
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = responseBody,
                    status = statusCode,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
    }

    /**
     * Like [createMockEngine], but records every non-token request so a test can
     * assert what was actually SENT.
     *
     * This exists because response-only assertions let three KV-linking methods
     * ship pointing at routes that do not exist — every test passed while every
     * call 404'd, since a mocked response says nothing about the URL requested.
     */
    private fun capturingMockEngine(
        recorded: MutableList<HttpRequestData>,
        responseBody: String,
        statusCode: HttpStatusCode = HttpStatusCode.OK,
    ): MockEngine =
        MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()),
                )
            } else {
                recorded.add(request)
                respond(
                    content = responseBody,
                    status = statusCode,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()),
                )
            }
        }

    // Helper to create test client with mock engine
    private fun createTestClient(mockEngine: MockEngine): EkoDBClient {
        val mockHttpClient = HttpClient(mockEngine) {
            install(ContentNegotiation) {
                json(Json {
                    ignoreUnknownKeys = true
                    isLenient = true
                })
            }
        }
        return EkoDBClient.builder()
            .baseUrl(testBaseUrl)
            .apiKey(testApiKey)
            .httpClient(mockHttpClient)
            .build()
    }

    @Test
    fun `builder timeout bounds a stalled request with injected client`() = runBlocking {
        val engine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond("""{"token":"mock_jwt_token_123"}""",
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()))
            } else {
                delay(2_000)
                respond("""{"id":"id_1"}""",
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()))
            }
        }
        val supplied = HttpClient(engine) {
            install(ContentNegotiation) { json(Json { ignoreUnknownKeys = true }) }
        }
        val client = EkoDBClient.builder().baseUrl(testBaseUrl).apiKey(testApiKey)
            .httpClient(supplied).timeout(1).maxRetries(1).build()
        try {
            withTimeout(3_000) {
                assertFailsWith<HttpRequestTimeoutException> {
                    client.insert("users", io.ekodb.client.types.Record().insert("name", "Alice"))
                }
            }
        } finally {
            client.close()
        }
    }

    @Test
    fun `a MessagePack error body is decoded into the server's message`() = runBlocking {
        val packer = org.msgpack.core.MessagePack.newDefaultBufferPacker()
        packer.packMapHeader(1)
        packer.packString("error")
        packer.packString("Field 'age' must be an Integer")
        packer.close()
        val errorBytes = packer.toByteArray()
        val engine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond("""{"token":"mock_jwt_token_123"}""",
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()))
            } else {
                respond(errorBytes, status = HttpStatusCode.BadRequest,
                    headers = headersOf(HttpHeaders.ContentType, "application/msgpack"))
            }
        }
        val client = createTestClient(engine)
        try {
            val error = assertFailsWith<Exception> {
                client.insert("users", io.ekodb.client.types.Record().insert("name", "Alice"))
            }
            assertTrue(
                error.message.orEmpty().contains("""{"error":"Field 'age' must be an Integer"}"""),
                "the error carries the decoded body: ${error.message}",
            )
        } finally {
            client.close()
        }
    }

    @Test
    fun `a JSON error body is kept as its text`() = runBlocking {
        val engine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond("""{"token":"mock_jwt_token_123"}""",
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()))
            } else {
                respond("""{"error":"bad filter"}""", status = HttpStatusCode.BadRequest,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()))
            }
        }
        val client = createTestClient(engine)
        try {
            val error = assertFailsWith<Exception> {
                client.insert("users", io.ekodb.client.types.Record().insert("name", "Alice"))
            }
            assertTrue(error.message.orEmpty().contains("""{"error":"bad filter"}"""), "${error.message}")
        } finally {
            client.close()
        }
    }

    /** An insert answered 400 with [body] under [contentType]: the exception it fails with. */
    private suspend fun insertFailedWith(contentType: String, body: ByteArray): Exception {
        val engine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond("""{"token":"mock_jwt_token_123"}""",
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()))
            } else {
                respond(body, status = HttpStatusCode.BadRequest,
                    headers = headersOf(HttpHeaders.ContentType, contentType))
            }
        }
        val client = createTestClient(engine)
        try {
            return assertFailsWith<Exception> {
                client.insert("users", io.ekodb.client.types.Record().insert("name", "Alice"))
            }
        } finally {
            client.close()
        }
    }

    @Test
    fun `a MessagePack error body is decoded whatever the letter case or parameters of its content type`() = runBlocking {
        val packer = org.msgpack.core.MessagePack.newDefaultBufferPacker()
        packer.packMapHeader(1)
        packer.packString("error")
        packer.packString("bad filter")
        packer.close()
        val error = insertFailedWith("Application/X-MsgPack; charset=binary", packer.toByteArray())
        assertTrue(error.message.orEmpty().contains("""{"error":"bad filter"}"""), "${error.message}")
    }

    @Test
    fun `a MessagePack content type with an invalid or non-map body keeps the bytes as text`() = runBlocking {
        val invalid = byteArrayOf(0xc1.toByte(), 0xff.toByte())
        val invalidError = insertFailedWith("application/msgpack", invalid)
        assertTrue(
            invalidError.message.orEmpty().endsWith(String(invalid, Charsets.UTF_8)),
            "${invalidError.message}",
        )
        val packer = org.msgpack.core.MessagePack.newDefaultBufferPacker()
        packer.packString("just a string")
        packer.close()
        val notAMap = packer.toByteArray()
        val notAMapError = insertFailedWith("application/msgpack", notAMap)
        assertTrue(
            notAMapError.message.orEmpty().endsWith(String(notAMap, Charsets.UTF_8)),
            "${notAMapError.message}",
        )
    }

    // ========================================================================
    // Health Check Tests
    // ========================================================================

    @Test
    fun `health returns true when server is healthy`() = runBlocking {
        val mockEngine = MockEngine { request ->
            respond(
                content = """{"status": "ok"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val client = createTestClient(mockEngine)
        val result = client.health()
        assertTrue(result)
    }

    @Test
    fun `health returns false when server is unhealthy`() = runBlocking {
        val mockEngine = MockEngine { request ->
            respond(
                content = """{"error": "unhealthy"}""",
                status = HttpStatusCode.ServiceUnavailable,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val client = createTestClient(mockEngine)
        val result = client.health()
        assertFalse(result)
    }

    @Test
    fun `health returns true for a reachable degraded server (bug fix)`() = runBlocking {
        val mockEngine = MockEngine { request ->
            respond(
                content = """{"status": "degraded", "integrity_ok": false}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val client = createTestClient(mockEngine)
        assertTrue(client.health())
    }

    @Test
    fun `healthStatus surfaces degraded without failing`() = runBlocking {
        val mockEngine = MockEngine { request ->
            respond(
                content = """{"status": "degraded", "integrity_ok": false}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val client = createTestClient(mockEngine)
        val hs = client.healthStatus()
        assertTrue(hs.reachable)
        assertEquals(HealthState.DEGRADED, hs.status)
        assertFalse(hs.integrityOk)
    }

    @Test
    fun `healthStatus unreachable yields unknown snapshot`() = runBlocking {
        val mockEngine = MockEngine { request ->
            respond(
                content = """{"error": "down"}""",
                status = HttpStatusCode.ServiceUnavailable,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val client = createTestClient(mockEngine)
        val hs = client.healthStatus()
        assertFalse(hs.reachable)
        assertEquals(HealthState.UNKNOWN, hs.status)
    }

    @Test
    fun `parseHealthStatus reads integrity from the admin nested shape`() {
        val body = Json.parseToJsonElement(
            """{"status":"ok","integrity":{"healthy":true,"manifest_load_failed":[]}}"""
        ).jsonObject
        val hs = parseHealthStatus(body)
        assertEquals(HealthState.OK, hs.status)
        assertTrue(hs.integrityOk)
    }

    @Test
    fun `parseHealthStatus fails safe to degraded on a missing status`() {
        val body = Json.parseToJsonElement("""{"integrity_ok":true}""").jsonObject
        val hs = parseHealthStatus(body)
        assertTrue(hs.reachable)
        assertEquals(HealthState.DEGRADED, hs.status)
    }

    @Test
    fun `toJsonObject is a safe summary that excludes detail`() {
        val body = Json.parseToJsonElement(
            """{"status":"degraded","integrity":{"healthy":false,"manifest_load_failed":["secret_collection"]}}"""
        ).jsonObject
        val summary = parseHealthStatus(body).toJsonObject().toString()
        assertFalse(summary.contains("detail"))
        assertFalse(summary.contains("secret_collection"))
        assertTrue(summary.contains("degraded"))
    }

    @Test
    fun `parseHealthStatus does not throw on non-primitive fields`() {
        val body = Json.parseToJsonElement(
            """{"status":{"nested":1},"integrity_ok":{"x":1}}""",
        ).jsonObject
        // Must degrade gracefully rather than throw on a malformed body.
        val hs = parseHealthStatus(body)
        assertTrue(hs.reachable)
        assertEquals(HealthState.DEGRADED, hs.status)
        assertFalse(hs.integrityOk)
    }

    @Test
    fun `parseHealthStatus preserves a raw off-contract status`() {
        // Matches the Go client: a non-empty string status is kept verbatim.
        val body = Json.parseToJsonElement("""{"status":"healthy"}""").jsonObject
        assertEquals("healthy", parseHealthStatus(body).status)
    }

    @Test
    fun `parseHealthStatus ignores a non-boolean integrity_ok`() {
        // A string "true" is not a real boolean; integrityOk stays false (matches Go).
        val body = Json.parseToJsonElement("""{"status":"ok","integrity_ok":"true"}""").jsonObject
        assertFalse(parseHealthStatus(body).integrityOk)
    }

    // ========================================================================
    // Collection Tests
    // ========================================================================

    @Test
    fun `listCollections returns collection names`() = runBlocking {
        val mockEngine = createMockEngine("""{"collections": ["users", "orders", "products"]}""")
        val client = createTestClient(mockEngine)
        val result = client.listCollections()
        assertNotNull(result)
        assertEquals(3, result.size)
        assertTrue(result.contains("users"))
    }

    @Test
    fun `listUserCollections returns collection names`() = runBlocking {
        val mockEngine = createMockEngine("""{"collections": ["users", "orders"]}""")
        val client = createTestClient(mockEngine)
        val result = client.listUserCollections()
        assertNotNull(result)
        assertEquals(2, result.size)
        assertTrue(result.contains("users"))
    }

    @Test
    fun `collectionExists returns true for existing collection`() = runBlocking {
        val mockEngine = createMockEngine("""{"collections": ["users", "orders"]}""")
        val client = createTestClient(mockEngine)
        val result = client.collectionExists("users")
        assertTrue(result)
    }

    @Test
    fun `collectionExists returns false for non-existing collection`() = runBlocking {
        val mockEngine = createMockEngine("""{"collections": ["users", "orders"]}""")
        val client = createTestClient(mockEngine)
        val result = client.collectionExists("nonexistent")
        assertFalse(result)
    }

    @Test
    fun `collectionExists throws when the server answers an error`() = runBlocking {
        // A 500 is not an absent collection: it must surface as the typed HTTP error.
        val mockEngine = createMockEngine(
            """{"error": "Server error"}""",
            HttpStatusCode.InternalServerError,
        )
        val client = createTestClient(mockEngine)
        val error = assertFailsWith<EkoDBHttpException> { client.collectionExists("users") }
        assertEquals(500, error.statusCode)
    }

    // ========================================================================
    // Restore Tests
    // ========================================================================

    @Test
    fun `restoreRecord returns true on success`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "success", "restored": true}""")
        val client = createTestClient(mockEngine)
        val result = client.restoreRecord("users", "deleted_user_123")
        assertTrue(result)
    }

    @Test
    fun `restoreRecord returns false when server did not restore record`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "success", "restored": false}""")
        val client = createTestClient(mockEngine)
        assertFalse(client.restoreRecord("users", "missing_user"))
    }

    @Test
    fun `update action sequence uses JSON in messagepack mode`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val mockHttpClient = HttpClient(capturingMockEngine(recorded, """{"id":"player_1"}""")) {
            install(ContentNegotiation) { json() }
        }
        val client = EkoDBClient.builder()
            .baseUrl(testBaseUrl)
            .apiKey(testApiKey)
            .format(SerializationFormat.MESSAGEPACK)
            .httpClient(mockHttpClient)
            .build()

        client.updateWithActionSequence("game", "player_1", listOf(Triple("increment", "score", JsonPrimitive(10))))

        assertEquals(ContentType.Application.Json, recorded.single().body.contentType)
        assertTrue((recorded.single().body as TextContent).text.contains("increment"))
    }

    /** A MESSAGEPACK-format client on [engine], with the caller's own JSON content negotiation. */
    private fun messagePackClient(engine: MockEngine): EkoDBClient =
        EkoDBClient.builder()
            .baseUrl(testBaseUrl)
            .apiKey(testApiKey)
            .format(SerializationFormat.MESSAGEPACK)
            .httpClient(HttpClient(engine) { install(ContentNegotiation) { json(Json { ignoreUnknownKeys = true }) } })
            .build()

    /** Answers the token request as JSON and every other request with [reply] as MessagePack. */
    private fun messagePackEngine(recorded: MutableList<HttpRequestData>, reply: JsonElement): MockEngine =
        MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()),
                )
            } else {
                recorded.add(request)
                respond(
                    content = jsonElementToMsgpack(reply),
                    headers = headersOf(HttpHeaders.ContentType, "application/msgpack"),
                )
            }
        }

    @Test
    fun `messagepack insert sends the record as msgpack and reads a msgpack reply`() = runBlocking {
        // #418: the body was sent with no converter for application/msgpack, and the reply was
        // read as CBOR. The body must decode with msgpack-core to the record the JSON path sends.
        val recorded = mutableListOf<HttpRequestData>()
        val reply = buildJsonObject {
            put("id", "user_1")
            put("name", "Alice")
            put("age", 30)
        }
        val client = messagePackClient(messagePackEngine(recorded, reply))
        val record = Record().insert("name", "Alice").insert("age", 30).insert("score", 1.5)

        val stored = client.insert("users", record)

        val sent = recorded.single().body
        assertEquals(ContentType("application", "msgpack"), sent.contentType)
        assertEquals(
            Json.encodeToJsonElement(Record.serializer(), record),
            msgpackToJsonElement((sent as io.ktor.http.content.OutgoingContent.ByteArrayContent).bytes()),
        )
        assertEquals("application/msgpack", recorded.single().headers[HttpHeaders.Accept])
        val id = stored["id"]
        assertTrue(id is io.ekodb.client.types.FieldType.StringValue, "id: $id")
        assertEquals("user_1", id.value)
        val name = stored["name"]
        assertTrue(name is io.ekodb.client.types.FieldType.StringValue, "name: $name")
        assertEquals("Alice", name.value)
    }

    @Test
    fun `messagepack find reads a msgpack list reply`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val reply = buildJsonArray {
            add(buildJsonObject { put("id", "rec_1"); put("name", "Alice") })
            add(buildJsonObject { put("id", "rec_2"); put("name", "Bob") })
        }
        val client = messagePackClient(messagePackEngine(recorded, reply))

        val found = client.find("users", io.ekodb.client.types.Query.new())

        assertEquals(ContentType("application", "msgpack"), recorded.single().body.contentType)
        assertEquals(listOf("rec_1", "rec_2"), found.map { (it["id"] as io.ekodb.client.types.FieldType.StringValue).value })
    }

    @Test
    fun `messagepack built-in client sends and reads msgpack over HTTP`() = runBlocking {
        // The built-in client (no httpClient supplied) is what callers use; a real local HTTP
        // server stands in for ekoDB so the request crosses an actual socket.
        val reply = jsonElementToMsgpack(buildJsonObject { put("id", "user_9"); put("name", "Ada") })
        val sentType = java.util.concurrent.atomic.AtomicReference<String?>()
        val sentBody = java.util.concurrent.atomic.AtomicReference(ByteArray(0))
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/api/auth/token") { exchange ->
            val body = """{"token": "mock_jwt_token_123"}""".toByteArray()
            exchange.responseHeaders.add("Content-Type", "application/json")
            exchange.sendResponseHeaders(200, body.size.toLong())
            exchange.responseBody.use { it.write(body) }
        }
        server.createContext("/api/insert/users") { exchange ->
            sentType.set(exchange.requestHeaders.getFirst("Content-Type"))
            sentBody.set(exchange.requestBody.readBytes())
            exchange.responseHeaders.add("Content-Type", "application/msgpack")
            exchange.sendResponseHeaders(200, reply.size.toLong())
            exchange.responseBody.use { it.write(reply) }
        }
        server.start()
        val client = EkoDBClient.builder()
            .baseUrl("http://127.0.0.1:${server.address.port}")
            .apiKey(testApiKey)
            .format(SerializationFormat.MESSAGEPACK)
            .maxRetries(1)
            .build()
        try {
            val record = Record().insert("name", "Ada")
            val stored = client.insert("users", record)
            assertEquals("application/msgpack", sentType.get())
            assertEquals(Json.encodeToJsonElement(Record.serializer(), record), msgpackToJsonElement(sentBody.get()))
            assertEquals("user_9", (stored["id"] as io.ekodb.client.types.FieldType.StringValue).value)
        } finally {
            client.close()
            server.stop(0)
        }
    }

    @kotlinx.serialization.Serializable
    private data class OneField(val a: Long)

    @Test
    fun `messagepack converter reads a reply with a field the type does not know`() = runBlocking {
        // The JSON path's content negotiation ignores unknown keys; the MessagePack one must too.
        val bytes = jsonElementToMsgpack(buildJsonObject { put("a", 1); put("added_by_a_newer_server", true) })
        val decoded = MessagePackConverter().deserialize(
            Charsets.UTF_8,
            io.ktor.util.reflect.typeInfo<OneField>(),
            io.ktor.utils.io.ByteReadChannel(bytes),
        )
        assertEquals(OneField(1), decoded)
    }

    @Test
    fun `messagepack format keeps routes outside the CRUD set on JSON`() = runBlocking {
        // The MessagePack type is registered on the whole client and content negotiation adds every
        // registered type to Accept, so a route that is not a CRUD route must exclude it: it sends,
        // and asks for, JSON, or the server may answer MessagePack to a reader that parses JSON.
        val seen = java.util.concurrent.ConcurrentHashMap<String, Pair<String?, String?>>()
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        fun answer(path: String, reply: ByteArray, type: String) {
            server.createContext(path) { exchange ->
                seen[path] = exchange.requestHeaders.getFirst("Accept") to exchange.requestHeaders.getFirst("Content-Type")
                exchange.requestBody.readBytes()
                exchange.responseHeaders.add("Content-Type", type)
                exchange.sendResponseHeaders(200, reply.size.toLong())
                exchange.responseBody.use { it.write(reply) }
            }
        }
        answer("/api/auth/token", """{"token": "mock_jwt_token_123"}""".toByteArray(), "application/json")
        answer("/api/collections", """{"collections": ["a"]}""".toByteArray(), "application/json")
        answer("/api/transactions/tx-1/savepoints", "{}".toByteArray(), "application/json")
        answer("/api/batch/insert/users", "{}".toByteArray(), "application/json")
        answer(
            "/api/insert/users",
            jsonElementToMsgpack(buildJsonObject { put("id", "user_9") }),
            "application/msgpack",
        )
        server.start()
        val client = EkoDBClient.builder()
            .baseUrl("http://127.0.0.1:${server.address.port}")
            .apiKey(testApiKey)
            .format(SerializationFormat.MESSAGEPACK)
            .maxRetries(1)
            .build()
        try {
            assertEquals(listOf("a"), client.listCollections())
            client.createSavepoint("tx-1", "sp1")
            client.batchInsert("users", listOf(Record().insert("name", "Ada")))
            client.insert("users", Record().insert("name", "Ada"))

            val (collectionsAccept, _) = seen.getValue("/api/collections")
            assertTrue(collectionsAccept!!.contains("json"), "Accept was $collectionsAccept")
            assertFalse(collectionsAccept.contains("msgpack"), "Accept was $collectionsAccept")

            val (savepointAccept, savepointType) = seen.getValue("/api/transactions/tx-1/savepoints")
            assertFalse(savepointAccept!!.contains("msgpack"), "Accept was $savepointAccept")
            assertTrue(savepointType!!.startsWith("application/json"), "Content-Type was $savepointType")

            val (batchAccept, batchType) = seen.getValue("/api/batch/insert/users")
            assertFalse(batchAccept!!.contains("msgpack"), "Accept was $batchAccept")
            assertTrue(batchType!!.startsWith("application/json"), "Content-Type was $batchType")

            // Control: a CRUD route still sends and asks for MessagePack.
            val (insertAccept, insertType) = seen.getValue("/api/insert/users")
            assertTrue(insertAccept!!.contains("application/msgpack"), "Accept was $insertAccept")
            assertEquals("application/msgpack", insertType)
        } finally {
            client.close()
            server.stop(0)
        }
    }

    @Test
    fun `messagepack format keeps routes outside the CRUD set on JSON for a caller-supplied client`() = runBlocking {
        // The caller's client carries its own JSON converter; the MessagePack type is added beside it,
        // and a route outside the CRUD set must still ask for JSON only.
        val accepts = java.util.concurrent.ConcurrentHashMap<String, String>()
        val engine = MockEngine { request ->
            val path = request.url.encodedPath
            accepts[path] = request.headers.getAll(HttpHeaders.Accept).orEmpty().joinToString(", ")
            when (path) {
                "/api/auth/token" -> respond(
                    """{"token": "mock_jwt_token_123"}""",
                    HttpStatusCode.OK,
                    headersOf(HttpHeaders.ContentType, "application/json"),
                )
                "/api/collections" -> respond(
                    """{"collections": ["a"]}""",
                    HttpStatusCode.OK,
                    headersOf(HttpHeaders.ContentType, "application/json"),
                )
                else -> respond(
                    jsonElementToMsgpack(buildJsonObject { put("id", "user_9") }),
                    HttpStatusCode.OK,
                    headersOf(HttpHeaders.ContentType, "application/msgpack"),
                )
            }
        }
        val client = EkoDBClient.builder()
            .baseUrl("http://localhost")
            .apiKey(testApiKey)
            .format(SerializationFormat.MESSAGEPACK)
            .maxRetries(1)
            .httpClient(HttpClient(engine) { install(ContentNegotiation) { json() } })
            .build()
        try {
            assertEquals(listOf("a"), client.listCollections())
            client.insert("users", Record().insert("name", "Ada"))

            val collectionsAccept = accepts.getValue("/api/collections")
            assertTrue(collectionsAccept.contains("json"), "Accept was $collectionsAccept")
            assertFalse(collectionsAccept.contains("msgpack"), "Accept was $collectionsAccept")
            // Control: a CRUD route still asks for MessagePack.
            assertTrue(accepts.getValue("/api/insert/users").contains("application/msgpack"))
        } finally {
            client.close()
        }
    }

    @Test
    fun `messagepack format reads a MessagePack error body of an insert as the server's message`() = runBlocking {
        // A MESSAGEPACK-format client asks for MessagePack on an insert, so the server answers an error in
        // MessagePack; the message the caller sees is the decoded one, not undecodable bytes.
        val failure = jsonElementToMsgpack(buildJsonObject { put("error", "duplicate key users/1") })
        val sentAccept = java.util.concurrent.atomic.AtomicReference<String?>()
        val sentType = java.util.concurrent.atomic.AtomicReference<String?>()
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/api/auth/token") { exchange ->
            val body = """{"token": "mock_jwt_token_123"}""".toByteArray()
            exchange.responseHeaders.add("Content-Type", "application/json")
            exchange.sendResponseHeaders(200, body.size.toLong())
            exchange.responseBody.use { it.write(body) }
        }
        server.createContext("/api/insert/users") { exchange ->
            sentAccept.set(exchange.requestHeaders.getFirst("Accept"))
            sentType.set(exchange.requestHeaders.getFirst("Content-Type"))
            exchange.requestBody.readBytes()
            exchange.responseHeaders.add("Content-Type", "application/msgpack")
            exchange.sendResponseHeaders(400, failure.size.toLong())
            exchange.responseBody.use { it.write(failure) }
        }
        server.start()
        val client = EkoDBClient.builder()
            .baseUrl("http://127.0.0.1:${server.address.port}")
            .apiKey(testApiKey)
            .format(SerializationFormat.MESSAGEPACK)
            .maxRetries(1)
            .build()
        try {
            val error = assertFailsWith<Exception> { client.insert("users", Record().insert("name", "Ada")) }
            assertTrue(error.message.orEmpty().contains("duplicate key users/1"), "got ${error.message}")
            assertTrue(sentAccept.get().orEmpty().contains("application/msgpack"), "Accept was ${sentAccept.get()}")
            // The body went out as MessagePack: Accept alone cannot show it, since content negotiation
            // adds the registered MessagePack type to every request.
            assertEquals("application/msgpack", sentType.get())
        } finally {
            client.close()
            server.stop(0)
        }
    }

    @Test
    fun `messagepack format keeps the CRUD routes when the baseUrl carries a path`() = runBlocking {
        // encodedPath includes the base URL's own path; the route is matched after it, or a deployment
        // behind a path prefix would silently send every route, CRUD included, as JSON.
        val sentType = java.util.concurrent.atomic.AtomicReference<String?>()
        val reply = jsonElementToMsgpack(buildJsonObject { put("id", "user_9") })
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/ekodb/api/auth/token") { exchange ->
            val body = """{"token": "mock_jwt_token_123"}""".toByteArray()
            exchange.responseHeaders.add("Content-Type", "application/json")
            exchange.sendResponseHeaders(200, body.size.toLong())
            exchange.responseBody.use { it.write(body) }
        }
        server.createContext("/ekodb/api/insert/users") { exchange ->
            sentType.set(exchange.requestHeaders.getFirst("Content-Type"))
            exchange.requestBody.readBytes()
            exchange.responseHeaders.add("Content-Type", "application/msgpack")
            exchange.sendResponseHeaders(200, reply.size.toLong())
            exchange.responseBody.use { it.write(reply) }
        }
        server.start()
        val client = EkoDBClient.builder()
            .baseUrl("http://127.0.0.1:${server.address.port}/ekodb")
            .apiKey(testApiKey)
            .format(SerializationFormat.MESSAGEPACK)
            .maxRetries(1)
            .build()
        try {
            client.insert("users", Record().insert("name", "Ada"))
            assertEquals("application/msgpack", sentType.get())
        } finally {
            client.close()
            server.stop(0)
        }
    }

    @Test
    fun `messagepack format keeps the CRUD routes when the baseUrl ends in a slash`() = runBlocking {
        // "$baseUrl/api/..." with a trailing slash would be "//api/...", which matches no route.
        val sentTypes = java.util.concurrent.ConcurrentHashMap<String, String?>()
        val reply = jsonElementToMsgpack(buildJsonObject { put("id", "user_9") })
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        for (prefix in listOf("", "/ekodb")) {
            server.createContext("$prefix/api/auth/token") { exchange ->
                val body = """{"token": "mock_jwt_token_123"}""".toByteArray()
                exchange.responseHeaders.add("Content-Type", "application/json")
                exchange.sendResponseHeaders(200, body.size.toLong())
                exchange.responseBody.use { it.write(body) }
            }
            server.createContext("$prefix/api/insert/users") { exchange ->
                sentTypes[prefix] = exchange.requestHeaders.getFirst("Content-Type")
                exchange.requestBody.readBytes()
                exchange.responseHeaders.add("Content-Type", "application/msgpack")
                exchange.sendResponseHeaders(200, reply.size.toLong())
                exchange.responseBody.use { it.write(reply) }
            }
        }
        server.start()
        try {
            for ((prefix, base) in listOf("" to "/", "/ekodb" to "/ekodb/")) {
                val client = EkoDBClient.builder()
                    .baseUrl("http://127.0.0.1:${server.address.port}$base")
                    .apiKey(testApiKey)
                    .format(SerializationFormat.MESSAGEPACK)
                    .maxRetries(1)
                    .build()
                try {
                    client.insert("users", Record().insert("name", "Ada"))
                } finally {
                    client.close()
                }
                assertEquals("application/msgpack", sentTypes[prefix], "base URL ending in '$base'")
            }
        } finally {
            server.stop(0)
        }
    }

    @Test
    fun `msgpack converter refuses a JsonObject holding an integer beyond 64 bits`() = runBlocking {
        // The REST body of updateWithAction is a JsonObject; the converter packs it with the shared helper.
        val body = buildJsonObject { put("value", JsonPrimitive(java.math.BigInteger("18446744073709551616"))) }
        assertFailsWith<kotlinx.serialization.SerializationException> {
            MessagePackConverter().serialize(
                ContentType("application", "msgpack"),
                Charsets.UTF_8,
                io.ktor.util.reflect.typeInfo<JsonObject>(),
                body,
            )
        }
        Unit
    }

    @Test
    fun `messagepack format does not retry a body that cannot be packed`() = runBlocking {
        // An integer beyond 64 bits cannot be packed: it fails the same way every attempt and no request
        // is sent, so the failure is raised at once instead of after the retry delays.
        val requests = java.util.concurrent.atomic.AtomicInteger()
        val seen = java.util.concurrent.atomic.AtomicReference("")
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/api/auth/token") { exchange ->
            val body = """{"token": "mock_jwt_token_123"}""".toByteArray()
            exchange.responseHeaders.add("Content-Type", "application/json")
            exchange.sendResponseHeaders(200, body.size.toLong())
            exchange.responseBody.use { it.write(body) }
        }
        server.createContext("/api/update") { exchange ->
            requests.incrementAndGet()
            val sent = exchange.requestBody.readBytes()
            seen.set("Content-Type ${exchange.requestHeaders.getFirst("Content-Type")}, ${sent.size} bytes: ${sent.take(40).joinToString("") { "%02x".format(it) }}")
            exchange.sendResponseHeaders(500, -1)
            exchange.close()
        }
        server.start()
        val client = EkoDBClient.builder()
            .baseUrl("http://127.0.0.1:${server.address.port}")
            .apiKey(testApiKey)
            .format(SerializationFormat.MESSAGEPACK)
            .maxRetries(3)
            .build()
        try {
            val started = System.nanoTime()
            val error = assertFailsWith<Exception> {
                client.updateWithAction(
                    "users", "u1", "increment", "n",
                    JsonPrimitive(java.math.BigInteger("18446744073709551616")),
                )
            }
            val elapsedMs = (System.nanoTime() - started) / 1_000_000
            assertTrue(
                generateSequence<Throwable>(error) { it.cause }.any { it is kotlinx.serialization.SerializationException },
                "got $error; the server saw ${seen.get()}",
            )
            assertEquals(0, requests.get(), "no request is sent for a body that cannot be packed")
            // The retry delays are one and two seconds; a failure raised at once is well inside the three seconds they add.
            assertTrue(elapsedMs < 2500, "took $elapsedMs ms, so the failure was retried")
        } finally {
            client.close()
            server.stop(0)
        }
    }

    @Test
    fun `a token reply that does not decode is retried`() = runBlocking {
        // Only a body that cannot be packed is raised at once; a token reply that fails to decode (a
        // proxy page, a truncated body) keeps its retries, in every format.
        val tokenCalls = java.util.concurrent.atomic.AtomicInteger()
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/api/auth/token") { exchange ->
            val body = (
                if (tokenCalls.incrementAndGet() == 1) "<html>captive portal</html>" else """{"token": "mock_jwt_token_123"}"""
            ).toByteArray()
            exchange.responseHeaders.add("Content-Type", "application/json")
            exchange.sendResponseHeaders(200, body.size.toLong())
            exchange.responseBody.use { it.write(body) }
        }
        server.createContext("/api/insert/users") { exchange ->
            exchange.requestBody.readBytes()
            val body = """{"id": "user_9"}""".toByteArray()
            exchange.responseHeaders.add("Content-Type", "application/json")
            exchange.sendResponseHeaders(200, body.size.toLong())
            exchange.responseBody.use { it.write(body) }
        }
        server.start()
        val client = EkoDBClient.builder()
            .baseUrl("http://127.0.0.1:${server.address.port}")
            .apiKey(testApiKey)
            .maxRetries(3)
            .build()
        try {
            client.insert("users", Record().insert("name", "Ada"))
            assertEquals(2, tokenCalls.get(), "the first token reply did not decode, so it was asked for again")
        } finally {
            client.close()
            server.stop(0)
        }
    }

    @Test
    fun `msgpack helpers keep unsigned 64-bit integers exact and refuse what they cannot represent`() {
        val max = java.math.BigInteger("18446744073709551615")
        assertEquals(JsonPrimitive(max), msgpackToJsonElement(jsonElementToMsgpack(JsonPrimitive(max))))
        for (value in listOf(Long.MIN_VALUE, -1L, 0L, Long.MAX_VALUE)) {
            assertEquals(JsonPrimitive(value), msgpackToJsonElement(jsonElementToMsgpack(JsonPrimitive(value))))
        }
        // Beyond the unsigned 64-bit maximum and below the signed minimum: refused, not packed as a double.
        assertFailsWith<kotlinx.serialization.SerializationException> {
            jsonElementToMsgpack(JsonPrimitive(max.add(java.math.BigInteger.ONE)))
        }
        assertFailsWith<kotlinx.serialization.SerializationException> {
            jsonElementToMsgpack(JsonPrimitive(java.math.BigInteger.valueOf(Long.MIN_VALUE).subtract(java.math.BigInteger.ONE)))
        }
        // An extension value is an error, not a silent null.
        val extension = org.msgpack.core.MessagePack.newDefaultBufferPacker().use { packer ->
            packer.packExtensionTypeHeader(1.toByte(), 2)
            packer.writePayload(byteArrayOf(1, 2))
            packer.toByteArray()
        }
        assertFailsWith<kotlinx.serialization.SerializationException> { msgpackToJsonElement(extension) }
    }

    @OptIn(kotlinx.serialization.ExperimentalSerializationApi::class)
    @Test
    fun `FieldType refuses a decoder that is not JSON instead of reading a string`() {
        // Before #418 a non-JSON decoder read every field as a string, mistyping it.
        val decoder = object : kotlinx.serialization.encoding.AbstractDecoder() {
            override val serializersModule = kotlinx.serialization.modules.EmptySerializersModule()
            override fun decodeElementIndex(descriptor: kotlinx.serialization.descriptors.SerialDescriptor) =
                kotlinx.serialization.encoding.CompositeDecoder.DECODE_DONE
            override fun decodeString() = "42"
        }
        assertFailsWith<kotlinx.serialization.SerializationException> {
            io.ekodb.client.types.FieldTypeSerializer.deserialize(decoder)
        }
        // Control: the JSON decoder reads the same value with its type.
        assertEquals(
            io.ekodb.client.types.FieldType.IntegerValue(42),
            Json.decodeFromString(io.ekodb.client.types.FieldTypeSerializer, "42"),
        )
    }

    @Test
    fun `jsonElementToMsgpack round-trips through msgpackToJsonElement`() {
        val value = buildJsonObject {
            put("s", "text")
            put("i", 42)
            put("neg", -7)
            put("f", 2.25)
            put("t", true)
            put("n", JsonNull)
            put("list", buildJsonArray { add(1); add("two"); add(buildJsonObject { put("x", false) }) })
        }
        assertEquals(value, msgpackToJsonElement(jsonElementToMsgpack(value)))
    }

    @Test
    fun `restoreCollection returns count`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "success", "cleared_count": 5}""")
        val client = createTestClient(mockEngine)
        val result = client.restoreCollection("users")
        assertEquals(5, result)
    }

    @Test
    fun `restoreCollectionCounts reports both counts`() = runBlocking {
        // A tombstone can be cleared while its record's data is gone, so each
        // count must come from its own server field.
        val mockEngine = createMockEngine(
            """{"status": "success", "cleared_count": 5, "records_restored": 3}"""
        )
        val client = createTestClient(mockEngine)
        assertEquals(RestoreCollectionResult(clearedCount = 5, recordsRestored = 3), client.restoreCollectionCounts("users"))
        // The plain method still returns the cleared count, not the recovered one.
        assertEquals(5, client.restoreCollection("users"))
    }

    @Test
    fun `restoreCollectionCounts leaves an absent records_restored null`() = runBlocking {
        // Servers before 0.72.7 send only cleared_count; absent stays absent.
        val mockEngine = createMockEngine("""{"status": "success", "cleared_count": 5}""")
        val client = createTestClient(mockEngine)
        assertEquals(RestoreCollectionResult(clearedCount = 5, recordsRestored = null), client.restoreCollectionCounts("users"))
    }

    // ========================================================================
    // Transaction Tests
    // ========================================================================

    @Test
    fun `beginTransaction returns transaction id`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, """{"transaction_id": "tx_123456"}"""))
        val result = client.beginTransaction()
        assertNotNull(result)
        assertEquals("tx_123456", result)
        assertEquals("{}", (recorded.last().body as TextContent).text)
    }

    @Test
    fun `beginTransaction sends an explicit isolation level`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, """{"transaction_id": "tx_serializable"}"""))

        val result = client.beginTransaction("Serializable")

        assertEquals("tx_serializable", result)
        assertTrue((recorded.last().body as TextContent).text.contains("\"isolation_level\":\"Serializable\""))
    }

    @Test
    fun `getTransactionStatus returns result`() = runBlocking {
        val mockEngine = createMockEngine("""{"state": "Active", "operations_count": 2}""")
        val client = createTestClient(mockEngine)
        val result = client.getTransactionStatus("tx_123")
        assertEquals("Active", result["state"])
        assertEquals(2, result["operations_count"])
    }

    @Test
    fun `createSavepoint percent-encodes reserved chars in path`() = runBlocking {
        // The transaction id and savepoint name are caller-supplied. A space or
        // `/` in either must be percent-encoded into the path (space -> %20,
        // `/` -> %2F), never raw and never `+`.
        var capturedPath: String? = null
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                capturedPath = request.url.encodedPath
                respond(
                    content = """{"ok": true}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        client.createSavepoint("tx a/b", "sp 1/x")

        assertEquals("/api/transactions/tx%20a%2Fb/savepoints", capturedPath)
    }

    @Test
    fun `rollbackToSavepoint percent-encodes reserved chars in path`() = runBlocking {
        var capturedPath: String? = null
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                capturedPath = request.url.encodedPath
                respond(
                    content = """{"ok": true}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        client.rollbackToSavepoint("tx a/b", "sp 1/x")

        // Space -> %20 (NOT +), `/` -> %2F, for both segments.
        assertEquals(
            "/api/transactions/tx%20a%2Fb/savepoints/sp%201%2Fx/rollback",
            capturedPath
        )
    }

    @Test
    fun `releaseSavepoint percent-encodes reserved chars in path`() = runBlocking {
        var capturedPath: String? = null
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                capturedPath = request.url.encodedPath
                respond(
                    content = """{"ok": true}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        client.releaseSavepoint("tx a/b", "sp 1/x")

        assertEquals(
            "/api/transactions/tx%20a%2Fb/savepoints/sp%201%2Fx",
            capturedPath
        )
    }

    @Test
    fun `exception retry path recovers and is bounded by clamped backoff`() = runBlocking {
        // The generic exception-retry catch path uses clampBackoffMs(attempt) (the
        // same clamped backoff as the 5xx and Retry-After paths). attempt 0 backs
        // off 1000ms, so a single recover-after-throw completes well under the
        // unclamped-overflow ceiling. This proves the catch path retries (rather
        // than failing fast) and shares the bounded backoff.
        var nonAuthCalls = 0
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                nonAuthCalls++
                if (nonAuthCalls == 1) {
                    // First attempt throws -> hits the generic exception catch path.
                    throw java.io.IOException("simulated transient network failure")
                }
                respond(
                    content = """{"transaction_id": "tx_after_retry", "status": "active"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val mockHttpClient = HttpClient(mockEngine) {
            install(ContentNegotiation) {
                json(Json {
                    ignoreUnknownKeys = true
                    isLenient = true
                })
            }
        }
        val client = EkoDBClient.builder()
            .baseUrl(testBaseUrl)
            .apiKey(testApiKey)
            .maxRetries(3)
            .httpClient(mockHttpClient)
            .build()

        val start = System.currentTimeMillis()
        val result = client.getTransactionStatus("tx_after_retry")
        val elapsed = System.currentTimeMillis() - start

        // Recovered after the throw (proves the catch path retried).
        assertTrue(result.isNotEmpty())
        assertEquals(2, nonAuthCalls, "expected one failed non-auth call and one successful retry")
        // attempt-0 backoff is the clamped 1000ms; assert it never blew past the
        // clamp ceiling (an unclamped overflow path could sleep far longer).
        assertTrue(
            elapsed < EkoDBClient.MAX_BACKOFF_MS,
            "retry backoff should be bounded by the clamp, took ${elapsed}ms"
        )
    }

    @Test
    fun `401 on the final attempt throws the real status, not a generic error`() = runBlocking {
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(content = "unauthorized", status = HttpStatusCode.Unauthorized)
            }
        }
        val mockHttpClient = HttpClient(mockEngine) {
            install(ContentNegotiation) { json(Json { ignoreUnknownKeys = true; isLenient = true }) }
        }
        val client = EkoDBClient.builder()
            .baseUrl(testBaseUrl).apiKey(testApiKey).maxRetries(1).httpClient(mockHttpClient).build()

        // On the final attempt the 401 branch is skipped (no retry to follow), so
        // it falls through to the 400..499 branch and reports the real status
        // rather than the generic "Request failed after N attempts".
        val ex = assertFailsWith<Exception> { client.listCollections() }
        assertTrue(ex.message?.contains("401") == true, "expected 401 in message, got: ${ex.message}")
        assertFalse(
            ex.message?.contains("Request failed after") == true,
            "should not be the generic retry-exhausted error: ${ex.message}"
        )
    }

    @Test
    fun `429 on the final attempt throws the real status, not a generic error`() = runBlocking {
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(content = "rate limited", status = HttpStatusCode.TooManyRequests)
            }
        }
        val mockHttpClient = HttpClient(mockEngine) {
            install(ContentNegotiation) { json(Json { ignoreUnknownKeys = true; isLenient = true }) }
        }
        val client = EkoDBClient.builder()
            .baseUrl(testBaseUrl).apiKey(testApiKey).maxRetries(1).httpClient(mockHttpClient).build()

        val ex = assertFailsWith<Exception> { client.listCollections() }
        assertTrue(ex.message?.contains("429") == true, "expected 429 in message, got: ${ex.message}")
        assertFalse(
            ex.message?.contains("Request failed after") == true,
            "should not be the generic retry-exhausted error: ${ex.message}"
        )
    }

    @Test
    fun `401 on a non-final attempt refreshes the token and retries`() = runBlocking {
        var dataCalls = 0
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                dataCalls++
                if (dataCalls == 1) {
                    respond(content = "unauthorized", status = HttpStatusCode.Unauthorized)
                } else {
                    respond(
                        content = """{"collections": ["users"]}""",
                        status = HttpStatusCode.OK,
                        headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                    )
                }
            }
        }
        val mockHttpClient = HttpClient(mockEngine) {
            install(ContentNegotiation) { json(Json { ignoreUnknownKeys = true; isLenient = true }) }
        }
        val client = EkoDBClient.builder()
            .baseUrl(testBaseUrl).apiKey(testApiKey).maxRetries(2).httpClient(mockHttpClient).build()

        // The 401 on attempt 0 (not the final attempt) still refreshes + retries.
        val result = client.listCollections()
        assertEquals(2, dataCalls, "expected one 401 then one successful retry after refresh")
        assertTrue(result.isNotEmpty())
    }

    @Test
    fun `createQueryIndex is sent once when the server throttles it`() = runBlocking {
        var createCalls = 0
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                createCalls++
                respond(content = "rate limited", status = HttpStatusCode.TooManyRequests)
            }
        }
        val mockHttpClient = HttpClient(mockEngine) {
            install(ContentNegotiation) { json(Json { ignoreUnknownKeys = true; isLenient = true }) }
        }
        val client = EkoDBClient.builder()
            .baseUrl(testBaseUrl).apiKey(testApiKey).maxRetries(3).httpClient(mockHttpClient).build()

        // A create is not idempotent when a response is lost, so the throttle reaches the
        // caller after one send instead of being retried into a false 409.
        val ex = assertFailsWith<Exception> {
            client.createQueryIndex(
                "memberships",
                QueryIndexRequest(label = "memberships_person_club", fields = listOf("person_id", "club_id"), unique = true)
            )
        }
        assertEquals(1, createCalls, "a create is sent once, whatever the server answers")
        assertTrue(ex.message?.contains("429") == true, "expected 429 in message, got: ${ex.message}")
    }

    @Test
    fun `createQueryIndex refuses a whitespace-only field name before sending any request`() = runBlocking {
        var requests = 0
        val mockEngine = MockEngine { _ ->
            requests++
            respond(content = "{}", status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()))
        }
        val mockHttpClient = HttpClient(mockEngine) {
            install(ContentNegotiation) { json(Json { ignoreUnknownKeys = true; isLenient = true }) }
        }
        val client = EkoDBClient.builder()
            .baseUrl(testBaseUrl).apiKey(testApiKey).httpClient(mockHttpClient).build()

        // Rust and Python refuse a whitespace-only field name; so does every client.
        val ex = assertFailsWith<IllegalArgumentException> {
            client.createQueryIndex(
                "memberships",
                QueryIndexRequest(label = "x", fields = listOf("person_id", "   "))
            )
        }
        assertEquals("A query index field cannot be empty", ex.message)
        assertEquals(0, requests, "a refused field name sends nothing, not even the token exchange")
    }

    // ========================================================================
    // executeTool Tests
    // ========================================================================

    @Test
    fun `executeTool returns result on success`() = runBlocking {
        val mockEngine = createMockEngine("""{"success": true, "result": {"count": 42}}""")
        val client = createTestClient(mockEngine)
        val params = buildJsonObject { put("collection", "users") }
        val result = client.executeTool("count_records", params)
        assertNotNull(result)
        val obj = result.jsonObject
        assertEquals(42, obj["count"]?.jsonPrimitive?.int)
    }

    @Test
    fun `executeTool passes chatId when provided`() = runBlocking {
        val mockEngine = createMockEngine("""{"success": true, "result": {"value": "hello"}}""")
        val client = createTestClient(mockEngine)
        val params = buildJsonObject { put("key", "greeting") }
        val result = client.executeTool("kv_get", params, "chat_456")
        assertNotNull(result)
        val obj = result.jsonObject
        assertEquals("hello", obj["value"]?.jsonPrimitive?.content)
    }

    @Test
    fun `executeTool throws on failure`() = runBlocking {
        val mockEngine = createMockEngine("""{"success": false, "error": "permission denied"}""")
        val client = createTestClient(mockEngine)
        val params = buildJsonObject { put("collection", "system") }
        try {
            client.executeTool("delete_collection", params)
            fail("Expected exception")
        } catch (e: RuntimeException) {
            assertTrue(e.message?.contains("permission denied") == true)
        }
    }

    @Test
    fun `executeTool returns null on 404`() = runBlocking {
        val mockEngine = createMockEngine("""Not Found""", HttpStatusCode.NotFound)
        val client = createTestClient(mockEngine)
        val params = buildJsonObject { put("collection", "users") }
        val result = client.executeTool("count_records", params)
        assertEquals(null, result)
    }

    // ========================================================================
    // Chat Tests
    // ========================================================================

    @Test
    fun `createChatSession returns session`() = runBlocking {
        val mockEngine = createMockEngine("""{"chat_id": "chat_123", "created": true}""")
        val client = createTestClient(mockEngine)
        val request = buildJsonObject {
            put("llm_provider", "openai")
            putJsonArray("collections") {
                add(buildJsonObject { put("collection_name", "documents") })
            }
        }
        val result = client.createChatSession(request)
        assertNotNull(result)
        assertEquals("chat_123", result["chat_id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `getChatSession returns session details`() = runBlocking {
        val mockEngine = createMockEngine("""{"chat_id": "chat_123", "llm_provider": "openai"}""")
        val client = createTestClient(mockEngine)
        val result = client.getChatSession("chat_123")
        assertNotNull(result)
        assertEquals("chat_123", result["chat_id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `listChatSessions returns sessions`() = runBlocking {
        val mockEngine = createMockEngine("""{"sessions": [{"chat_id": "chat_1"}, {"chat_id": "chat_2"}]}""")
        val client = createTestClient(mockEngine)
        val result = client.listChatSessions()
        assertNotNull(result)
    }

    @Test
    fun `compactChat returns compaction result`() = runBlocking {
        val mockEngine = createMockEngine(
            """{"folded": 12, "kept_recent": 8, "summary_chars": 1024, "summary_message_id": "msg_summary_1", "already_compact": false}"""
        )
        val client = createTestClient(mockEngine)
        val result = client.compactChat("chat_123", keepRecent = 8)
        assertNotNull(result)
        assertEquals(12, result.folded)
        assertEquals(8, result.keptRecent)
        assertEquals(1024, result.summaryChars)
        assertEquals("msg_summary_1", result.summaryMessageId)
        assertFalse(result.alreadyCompact)
    }

    @Test
    fun `compactChat handles already-compact response with null summary id`() = runBlocking {
        val mockEngine = createMockEngine(
            """{"folded": 0, "kept_recent": 3, "summary_chars": 0, "summary_message_id": null, "already_compact": true}"""
        )
        val client = createTestClient(mockEngine)
        val result = client.compactChat("chat_123")
        assertNotNull(result)
        assertEquals(0, result.folded)
        assertEquals(3, result.keptRecent)
        assertTrue(result.alreadyCompact)
        assertEquals(null, result.summaryMessageId)
    }

    // ========================================================================
    // Search Tests
    // ========================================================================

    @Test
    fun `search returns results`() = runBlocking {
        val mockEngine = createMockEngine("""{"results": [{"id": "doc_1", "score": 0.95}], "total": 1}""")
        val client = createTestClient(mockEngine)
        val searchQuery = buildJsonObject {
            put("query", "search term")
        }
        val result = client.search("documents", searchQuery)
        assertNotNull(result)
    }

    @Test
    fun `search forwards metadata filters in request body`() = runBlocking {
        // #475: the search transport forwards an arbitrary JsonObject, so a
        // `filters` metadata pre-filter reaches the server unchanged.
        var capturedBody: String? = null
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                capturedBody = (request.body as TextContent).text
                respond(
                    content = """{"results": [], "total": 0}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        val searchQuery = buildJsonObject {
            put("query", "test")
            put("filters", buildJsonObject {
                put("type", "Condition")
                put("content", buildJsonObject {
                    put("field", "category")
                    put("operator", "Eq")
                    put("value", "ml")
                })
            })
        }
        client.search("documents", searchQuery)
        assertNotNull(capturedBody)
        assertTrue(capturedBody.contains("filters"))
        assertTrue(capturedBody.contains("category"))
        assertTrue(capturedBody.contains("Condition"))
    }

    // ========================================================================
    // Schema Tests
    // ========================================================================

    @Test
    fun `getCollection returns collection metadata`() = runBlocking {
        val mockEngine = createMockEngine("""{"collection": "users", "count": 100}""")
        val client = createTestClient(mockEngine)
        val result = client.getCollection("users")
        assertNotNull(result)
    }

    @Test
    fun `getSchema returns schema`() = runBlocking {
        val mockEngine = createMockEngine("""{"fields": {"name": {"field_type": "String"}}}""")
        val client = createTestClient(mockEngine)
        val result = client.getSchema("users")
        assertNotNull(result)
    }

    // ========================================================================
    // Convenience Methods Tests
    // ========================================================================

    @Test
    fun `upsert updates existing record`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "user_123", "name": "Alice Updated", "email": "alice@example.com"}""")
        val client = createTestClient(mockEngine)
        val record = io.ekodb.client.types.Record()
            .insert("name", "Alice Updated")
            .insert("email", "alice@example.com")

        val result = client.upsert("users", "user_123", record)
        assertNotNull(result)
        val idField = result["id"]
        assertTrue(idField is io.ekodb.client.types.FieldType.StringValue)
        assertEquals("user_123", idField.value)
    }

    @Test
    fun `findOne returns first matching record`() = runBlocking {
        val mockEngine = createMockEngine("""[{"id": "user_123", "name": "Alice", "email": "alice@example.com"}]""")
        val client = createTestClient(mockEngine)

        val result = client.findOne("users", "email", "alice@example.com")
        assertNotNull(result)
        val idField = result.get("id")
        assertTrue(idField is io.ekodb.client.types.FieldType.StringValue)
        assertEquals("user_123", idField.value)
    }

    @Test
    fun `findOne returns null when no match`() = runBlocking {
        val mockEngine = createMockEngine("""[]""")
        val client = createTestClient(mockEngine)

        val result = client.findOne("users", "email", "nonexistent@example.com")
        assertEquals(null, result)
    }

    @Test
    fun `exists returns true when record exists`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "user_123", "name": "Alice"}""")
        val client = createTestClient(mockEngine)

        val result = client.exists("users", "user_123")
        assertTrue(result)
    }

    @Test
    fun `exists returns false when record not found`() = runBlocking {
        val mockEngine = createMockEngine("""{"error": "Not found"}""", HttpStatusCode.NotFound)
        val client = createTestClient(mockEngine)

        val result = client.exists("users", "nonexistent_id")
        assertFalse(result)
    }

    @Test
    fun `paginate calculates skip correctly for page 1`() = runBlocking {
        val mockEngine = createMockEngine("""[{"id": "1"}, {"id": "2"}, {"id": "3"}]""")
        val client = createTestClient(mockEngine)

        val result = client.paginate("users", 1, 10)
        assertNotNull(result)
        assertEquals(3, result.size)
    }

    @Test
    fun `paginate calculates skip correctly for page 2`() = runBlocking {
        val mockEngine = createMockEngine("""[{"id": "11"}, {"id": "12"}]""")
        val client = createTestClient(mockEngine)

        val result = client.paginate("users", 2, 10)
        assertNotNull(result)
        // Skip should be (2-1)*10 = 10
        assertEquals(2, result.size)
    }

    @Test
    fun `paginate handles page 0 as page 1`() = runBlocking {
        val mockEngine = createMockEngine("""[{"id": "1"}, {"id": "2"}]""")
        val client = createTestClient(mockEngine)

        val result = client.paginate("users", 0, 10)
        assertNotNull(result)
        // Skip should be 0 for page 0
        assertEquals(2, result.size)
    }

    // ========================================================================
    // User Functions Tests
    // ========================================================================

    @Test
    fun `saveUserFunction returns ID`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "uf_123"}""")
        val client = createTestClient(mockEngine)
        val userFunction = buildJsonObject {
            put("label", "my_function")
            put("name", "My Function")
            put("parameters", buildJsonObject {})
            put("functions", buildJsonArray {})
        }
        val result = client.saveUserFunction(userFunction)
        assertEquals("uf_123", result)
    }

    @Test
    fun `getUserFunction returns user function`() = runBlocking {
        val mockEngine = createMockEngine("""{"label": "my_function", "name": "My Function", "id": "uf_123"}""")
        val client = createTestClient(mockEngine)
        val result = client.getUserFunction("my_function")
        assertNotNull(result)
        assertEquals("my_function", result["label"]?.jsonPrimitive?.content)
    }

    @Test
    fun `listUserFunctions returns list`() = runBlocking {
        val mockEngine = createMockEngine("""[{"label": "func_1", "name": "Function 1"}, {"label": "func_2", "name": "Function 2"}]""")
        val client = createTestClient(mockEngine)
        val result = client.listUserFunctions()
        assertNotNull(result)
        assertEquals(2, result.size)
        assertEquals("func_1", result[0]["label"]?.jsonPrimitive?.content)
    }

    @Test
    fun `listUserFunctions with tags returns filtered list`() = runBlocking {
        val mockEngine = createMockEngine("""[{"label": "func_1", "name": "Function 1", "tags": ["data"]}]""")
        val client = createTestClient(mockEngine)
        val result = client.listUserFunctions(listOf("data"))
        assertNotNull(result)
        assertEquals(1, result.size)
    }

    @Test
    fun `listUserFunctions repeats and percent-encodes the tag query param`() = runBlocking {
        var capturedUrl: io.ktor.http.Url? = null
        val mockEngine = captureBatchUrl("""[]""") { capturedUrl = it }
        val client = createTestClient(mockEngine)

        client.listUserFunctions(listOf("a&injected=1", "b"))

        assertEquals("/api/functions", capturedUrl?.encodedPath)
        assertEquals(listOf("a&injected=1", "b"), capturedUrl?.parameters?.getAll("tag"))
        assertEquals(
            null,
            capturedUrl?.parameters?.get("injected"),
            "reserved chars in a tag must be encoded, not split into extra query params"
        )
    }

    @Test
    fun `updateUserFunction succeeds`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "updated"}""")
        val client = createTestClient(mockEngine)
        val userFunction = buildJsonObject {
            put("label", "my_function")
            put("name", "Updated Function")
            put("parameters", buildJsonObject {})
            put("functions", buildJsonArray {})
        }
        // Should not throw
        client.updateUserFunction("my_function", userFunction)
    }

    @Test
    fun `deleteUserFunction succeeds`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "deleted"}""")
        val client = createTestClient(mockEngine)
        // Should not throw
        client.deleteUserFunction("my_function")
    }

    // =========================================================================
    // Distinct Values Tests
    // =========================================================================

    @Test
    fun `distinctValues returns values and count`() = runBlocking {
        val mockEngine = createMockEngine(
            """{"collection":"products","field":"category","values":["books","electronics","food"],"count":3}"""
        )
        val client = createTestClient(mockEngine)
        val result = client.distinctValues("products", "category")
        assertNotNull(result)
        assertEquals("products", result["collection"]?.jsonPrimitive?.content)
        assertEquals("category", result["field"]?.jsonPrimitive?.content)
        assertEquals(3, result["count"]?.jsonPrimitive?.int)
        val values = result["values"]?.jsonArray
        assertNotNull(values)
        assertEquals(3, values.size)
    }

    @Test
    fun `distinctValues returns empty list for no matches`() = runBlocking {
        val mockEngine = createMockEngine(
            """{"collection":"empty","field":"tag","values":[],"count":0}"""
        )
        val client = createTestClient(mockEngine)
        val result = client.distinctValues("empty", "tag")
        assertNotNull(result)
        assertEquals(0, result["count"]?.jsonPrimitive?.int)
        val values = result["values"]?.jsonArray
        assertNotNull(values)
        assertTrue(values.isEmpty())
    }

    @Test
    fun `distinctValues with filter sends filter in body`() = runBlocking {
        val mockEngine = createMockEngine(
            """{"collection":"orders","field":"status","values":["active","pending"],"count":2}"""
        )
        val client = createTestClient(mockEngine)
        val filter = buildJsonObject {
            put("type", "Condition")
            put("content", buildJsonObject {
                put("field", "region")
                put("operator", "Eq")
                put("value", "us")
            })
        }
        val result = client.distinctValues("orders", "status", filter = filter)
        assertNotNull(result)
        assertEquals(2, result["count"]?.jsonPrimitive?.int)
    }

    // =========================================================================
    // rawCompletion Tests
    // =========================================================================

    @Test
    fun `rawCompletion returns content field`() = runBlocking {
        val mockEngine = createMockEngine("""{"content":"The answer is 42."}""")
        val client = createTestClient(mockEngine)
        val result = client.rawCompletion(
            systemPrompt = "You are a helpful assistant.",
            message = "What is the answer?"
        )
        assertNotNull(result)
        assertEquals("The answer is 42.", result["content"]?.jsonPrimitive?.content)
    }

    @Test
    fun `rawCompletion with all optional fields`() = runBlocking {
        val mockEngine = createMockEngine("""{"content":"Response."}""")
        val client = createTestClient(mockEngine)
        val result = client.rawCompletion(
            systemPrompt = "System.",
            message = "User.",
            provider = "openai",
            model = "gpt-4o",
            maxTokens = 512
        )
        assertNotNull(result)
        assertEquals("Response.", result["content"]?.jsonPrimitive?.content)
    }

    @Test
    fun `rawCompletion with empty content`() = runBlocking {
        val mockEngine = createMockEngine("""{"content":""}""")
        val client = createTestClient(mockEngine)
        val result = client.rawCompletion(
            systemPrompt = "S.",
            message = "M."
        )
        assertNotNull(result)
        assertEquals("", result["content"]?.jsonPrimitive?.content)
    }

    // ========================================================================
    // Goal CRUD Tests
    // ========================================================================

    @Test
    fun `goalCreate creates a new goal`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "goal_1", "title": "Test Goal", "status": "active"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalCreate(buildJsonObject {
            put("title", "Test Goal")
        })
        assertEquals("goal_1", result["id"]?.jsonPrimitive?.content)
        assertEquals("active", result["status"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalList returns goals`() = runBlocking {
        val mockEngine = createMockEngine("""{"goals": [{"id": "goal_1"}, {"id": "goal_2"}]}""")
        val client = createTestClient(mockEngine)
        val result = client.goalList()
        assertNotNull(result["goals"])
    }

    @Test
    fun `goalGet returns a goal by ID`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "goal_1", "title": "Test Goal"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalGet("goal_1")
        assertEquals("goal_1", result["id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalUpdate updates a goal`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "goal_1", "title": "Updated"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalUpdate("goal_1", buildJsonObject { put("title", "Updated") })
        assertEquals("Updated", result["title"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalDelete deletes a goal`() = runBlocking {
        val mockEngine = createMockEngine("""{"ok": true}""")
        val client = createTestClient(mockEngine)
        client.goalDelete("goal_1") // should not throw
    }

    @Test
    fun `goalSearch searches goals`() = runBlocking {
        val mockEngine = createMockEngine("""{"goals": []}""")
        val client = createTestClient(mockEngine)
        val result = client.goalSearch("test query")
        assertNotNull(result["goals"])
    }

    @Test
    fun `goalComplete marks goal as complete`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "goal_1", "status": "pending_review"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalComplete("goal_1", buildJsonObject { put("summary", "Done") })
        assertEquals("pending_review", result["status"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalApprove approves a goal`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "goal_1", "status": "in_progress"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalApprove("goal_1")
        assertEquals("in_progress", result["status"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalReject rejects a goal`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "goal_1", "status": "failed"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalReject("goal_1", buildJsonObject { put("reason", "Bad plan") })
        assertEquals("failed", result["status"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalStepStart starts a goal step`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "goal_1"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalStepStart("goal_1", 0)
        assertEquals("goal_1", result["id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalStepComplete completes a goal step`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "goal_1"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalStepComplete("goal_1", 0, buildJsonObject { put("result", "Done") })
        assertEquals("goal_1", result["id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalStepFail fails a goal step`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "goal_1"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalStepFail("goal_1", 0, buildJsonObject { put("error", "Failed") })
        assertEquals("goal_1", result["id"]?.jsonPrimitive?.content)
    }

    // ========================================================================
    // Task CRUD Tests
    // ========================================================================

    @Test
    fun `taskCreate creates a new task`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "task_1", "name": "Test Task", "status": "active"}""")
        val client = createTestClient(mockEngine)
        val result = client.taskCreate(buildJsonObject {
            put("name", "Test Task")
            put("cron", "0 * * * *")
        })
        assertEquals("task_1", result["id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `taskList returns tasks`() = runBlocking {
        val mockEngine = createMockEngine("""{"tasks": []}""")
        val client = createTestClient(mockEngine)
        val result = client.taskList()
        assertNotNull(result["tasks"])
    }

    @Test
    fun `taskGet returns a task by ID`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "task_1", "name": "Test Task"}""")
        val client = createTestClient(mockEngine)
        val result = client.taskGet("task_1")
        assertEquals("task_1", result["id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `taskUpdate updates a task`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "task_1", "name": "Updated"}""")
        val client = createTestClient(mockEngine)
        val result = client.taskUpdate("task_1", buildJsonObject { put("name", "Updated") })
        assertEquals("Updated", result["name"]?.jsonPrimitive?.content)
    }

    @Test
    fun `taskDelete deletes a task`() = runBlocking {
        val mockEngine = createMockEngine("""{"ok": true}""")
        val client = createTestClient(mockEngine)
        client.taskDelete("task_1") // should not throw
    }

    @Test
    fun `taskDue returns due tasks`() = runBlocking {
        val mockEngine = createMockEngine("""{"tasks": []}""")
        val client = createTestClient(mockEngine)
        val result = client.taskDue("2026-03-20T00:00:00Z")
        assertNotNull(result["tasks"])
    }

    @Test
    fun `taskStart starts a task`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "task_1", "status": "running"}""")
        val client = createTestClient(mockEngine)
        val result = client.taskStart("task_1")
        assertEquals("running", result["status"]?.jsonPrimitive?.content)
    }

    @Test
    fun `taskSucceed marks task as succeeded`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "task_1", "status": "active"}""")
        val client = createTestClient(mockEngine)
        val result = client.taskSucceed("task_1", buildJsonObject { put("output", "OK") })
        assertEquals("active", result["status"]?.jsonPrimitive?.content)
    }

    @Test
    fun `taskFail marks task as failed`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "task_1"}""")
        val client = createTestClient(mockEngine)
        client.taskFail("task_1", buildJsonObject { put("error", "Timeout") })
    }

    @Test
    fun `taskPause pauses a task`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "task_1", "status": "paused"}""")
        val client = createTestClient(mockEngine)
        val result = client.taskPause("task_1")
        assertEquals("paused", result["status"]?.jsonPrimitive?.content)
    }

    @Test
    fun `taskResume resumes a task`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "task_1", "status": "active"}""")
        val client = createTestClient(mockEngine)
        val result = client.taskResume("task_1", buildJsonObject {})
        assertEquals("active", result["status"]?.jsonPrimitive?.content)
    }

    // ========================================================================
    // Agent CRUD Tests
    // ========================================================================

    @Test
    fun `agentCreate creates a new agent`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "agent_1", "name": "TestAgent"}""")
        val client = createTestClient(mockEngine)
        val result = client.agentCreate(buildJsonObject {
            put("name", "TestAgent")
            put("system_prompt", "You help.")
        })
        assertEquals("TestAgent", result["name"]?.jsonPrimitive?.content)
    }

    @Test
    fun `agentList returns agents`() = runBlocking {
        val mockEngine = createMockEngine("""{"agents": []}""")
        val client = createTestClient(mockEngine)
        val result = client.agentList()
        assertNotNull(result["agents"])
    }

    @Test
    fun `agentGet returns an agent by ID`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "agent_1", "name": "TestAgent"}""")
        val client = createTestClient(mockEngine)
        val result = client.agentGet("agent_1")
        assertEquals("agent_1", result["id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `agentGetByName returns an agent by name`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "agent_1", "name": "TestAgent"}""")
        val client = createTestClient(mockEngine)
        val result = client.agentGetByName("TestAgent")
        assertEquals("TestAgent", result["name"]?.jsonPrimitive?.content)
    }

    @Test
    fun `agentUpdate updates an agent`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "agent_1", "name": "Updated"}""")
        val client = createTestClient(mockEngine)
        val result = client.agentUpdate("agent_1", buildJsonObject { put("name", "Updated") })
        assertEquals("Updated", result["name"]?.jsonPrimitive?.content)
    }

    @Test
    fun `agentDelete deletes an agent`() = runBlocking {
        val mockEngine = createMockEngine("""{"ok": true}""")
        val client = createTestClient(mockEngine)
        client.agentDelete("agent_1") // should not throw
    }

    @Test
    fun `agentsByDeployment returns agents for deployment`() = runBlocking {
        val mockEngine = createMockEngine("""{"agents": [{"id": "agent_1"}]}""")
        val client = createTestClient(mockEngine)
        val result = client.agentsByDeployment("deploy_1")
        assertNotNull(result["agents"])
    }

    // ========================================================================
    // Goal Template CRUD Tests
    // ========================================================================

    @Test
    fun `goalTemplateCreate creates a new goal template`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "gt_1", "title": "Deploy Checklist"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalTemplateCreate(buildJsonObject {
            put("title", "Deploy Checklist")
            putJsonArray("steps") {
                add(buildJsonObject { put("title", "Run tests") })
            }
        })
        assertEquals("gt_1", result["id"]?.jsonPrimitive?.content)
        assertEquals("Deploy Checklist", result["title"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalTemplateList returns templates`() = runBlocking {
        val mockEngine = createMockEngine("""{"templates": [{"id": "gt_1"}, {"id": "gt_2"}]}""")
        val client = createTestClient(mockEngine)
        val result = client.goalTemplateList()
        assertNotNull(result["templates"])
        val templates = result["templates"]?.jsonArray
        assertNotNull(templates)
        assertEquals(2, templates.size)
    }

    @Test
    fun `goalTemplateGet returns a template by ID`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "gt_1", "title": "Deploy Checklist"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalTemplateGet("gt_1")
        assertEquals("gt_1", result["id"]?.jsonPrimitive?.content)
        assertEquals("Deploy Checklist", result["title"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalTemplateUpdate updates a template`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "gt_1", "title": "Updated Checklist"}""")
        val client = createTestClient(mockEngine)
        val result = client.goalTemplateUpdate("gt_1", buildJsonObject {
            put("title", "Updated Checklist")
        })
        assertEquals("Updated Checklist", result["title"]?.jsonPrimitive?.content)
    }

    @Test
    fun `goalTemplateDelete deletes a template`() = runBlocking {
        val mockEngine = createMockEngine("""{"ok": true}""")
        val client = createTestClient(mockEngine)
        client.goalTemplateDelete("gt_1") // should not throw
    }

    // ========================================================================
    // chatMessageStream Tests
    // ========================================================================

    @Test
    fun `chatMessageStream emits chunk and end events`() = runBlocking {
        val sseBody = listOf(
            """data: {"token":"Hello"}""",
            """data: {"token":" world"}""",
            """data: {"content":"Hello world","message_id":"msg_1","execution_time_ms":42}""",
            ""
        ).joinToString("\n")

        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = sseBody,
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Text.EventStream.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        val request = buildJsonObject { put("message", "Hello") }
        val events = mutableListOf<ChatStreamEvent>()
        client.chatMessageStream("chat_123", request).collect { events.add(it) }

        assertEquals(3, events.size)
        assertTrue(events[0] is ChatStreamEvent.Chunk)
        assertEquals("Hello", (events[0] as ChatStreamEvent.Chunk).content)
        assertTrue(events[1] is ChatStreamEvent.Chunk)
        assertEquals(" world", (events[1] as ChatStreamEvent.Chunk).content)
        assertTrue(events[2] is ChatStreamEvent.End)
        assertEquals("msg_1", (events[2] as ChatStreamEvent.End).messageId)
        assertEquals(42L, (events[2] as ChatStreamEvent.End).executionTimeMs)
    }

    @Test
    fun `chatMessageStream emits error on SSE error event`() = runBlocking {
        val sseBody = """data: {"error":"LLM timeout"}"""

        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = sseBody,
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Text.EventStream.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        val request = buildJsonObject { put("message", "Hello") }
        val events = mutableListOf<ChatStreamEvent>()
        client.chatMessageStream("chat_123", request).collect { events.add(it) }

        assertEquals(1, events.size)
        assertTrue(events[0] is ChatStreamEvent.Error)
        assertEquals("LLM timeout", (events[0] as ChatStreamEvent.Error).error)
    }

    @Test
    fun `chatMessageStream emits error on non-200 response`() = runBlocking {
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = "Unauthorized",
                    status = HttpStatusCode.Unauthorized,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Text.Plain.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        val request = buildJsonObject { put("message", "Hello") }
        val events = mutableListOf<ChatStreamEvent>()
        client.chatMessageStream("chat_123", request).collect { events.add(it) }

        assertEquals(1, events.size)
        assertTrue(events[0] is ChatStreamEvent.Error)
        assertTrue((events[0] as ChatStreamEvent.Error).error.contains("401"))
    }

    // ========================================================================
    // countDocuments Tests
    // ========================================================================

    @Test
    fun `countDocuments returns a count above one page exactly`() = runBlocking {
        val requests = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(requests, """{"count":2029}"""))

        assertEquals(2029L, client.countDocuments("users"))

        val sent = requests.single()
        assertEquals(HttpMethod.Post, sent.method)
        assertEquals("/api/count/users", sent.url.encodedPath)
        assertEquals("Bearer mock_jwt_token_123", sent.headers[HttpHeaders.Authorization])
        assertEquals(ContentType.Application.Json.toString(), sent.headers[HttpHeaders.Accept])
        assertEquals(buildJsonObject {}, Json.parseToJsonElement((sent.body as TextContent).text))
    }

    @Test
    fun `countDocuments with a filter sends the filter`() = runBlocking {
        val requests = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(requests, """{"count":1500}"""))
        val filter = QueryBuilder().eq("status", "active").build().filter!!

        assertEquals(1500L, client.countDocuments("users", filter))

        val sent = requests.single()
        assertEquals("/api/count/users", sent.url.encodedPath)
        assertEquals(
            buildJsonObject { put("filter", filter) },
            Json.parseToJsonElement((sent.body as TextContent).text),
        )
    }

    @Test
    fun `countDocuments on a server without the route throws the version error`() = runBlocking {
        val requests = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(requests, "Not Found", HttpStatusCode.NotFound))

        val error = assertFailsWith<EkoDBHttpException> { client.countDocuments("users") }

        assertEquals(404, error.statusCode)
        assertEquals(EkoDBClient.COUNT_UNSUPPORTED_MESSAGE, error.message)
        assertEquals(
            "count requires ekoDB server 0.84.0 or later (POST /api/count is not available on this server)",
            error.message,
        )
        // One count request, and no find after it.
        assertEquals(listOf("/api/count/users"), requests.map { it.url.encodedPath })
    }

    @Test
    fun `countDocuments throws a 403 as EkoDBHttpException with the server's error`() = runBlocking {
        val requests = mutableListOf<HttpRequestData>()
        val body = """{"error":"No read permission for field salary"}"""
        val client = createTestClient(capturingMockEngine(requests, body, HttpStatusCode.Forbidden))
        val filter = QueryBuilder().gt("salary", 100).build().filter!!

        val error = assertFailsWith<EkoDBHttpException> { client.countDocuments("users", filter) }

        assertEquals(403, error.statusCode)
        assertEquals(body, error.responseBody)
        assertTrue(error.message.contains("No read permission for field salary"))
        assertEquals(1, requests.size)
    }

    @Test
    fun `countDocuments passes a 400 through as itself, not the version error`() = runBlocking {
        val requests = mutableListOf<HttpRequestData>()
        val body = """{"error":"Invalid filter structure in body"}"""
        val client = createTestClient(capturingMockEngine(requests, body, HttpStatusCode.BadRequest))
        val filter = QueryBuilder().gt("salary", 100).build().filter!!

        val error = assertFailsWith<EkoDBHttpException> { client.countDocuments("users", filter) }

        assertEquals(400, error.statusCode)
        assertTrue(error.message.contains("Invalid filter structure in body"), error.message)
        assertFalse(error.message.contains("0.84.0"), error.message)
    }

    @Test
    fun `countDocuments refuses a response without a non-negative integer count`() = runBlocking {
        for (body in listOf("""{}""", """{"count":null}""", """{"count":"5"}""", """{"count":2.5}""", """{"count":-1}""")) {
            val requests = mutableListOf<HttpRequestData>()
            val client = createTestClient(capturingMockEngine(requests, body))
            assertFailsWith<IllegalStateException>(body) { client.countDocuments("users") }
        }
        val requests = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(requests, """{"count":7}"""))
        assertEquals(7L, client.countDocuments("users"), "control")
        val emptyRequests = mutableListOf<HttpRequestData>()
        val emptyClient = createTestClient(capturingMockEngine(emptyRequests, """{"count":0}"""))
        assertEquals(0L, emptyClient.countDocuments("users"), "control: zero is a count")
    }

    @Test
    fun `countDocuments path-escapes the collection name`() = runBlocking {
        val requests = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(requests, """{"count":3}"""))

        assertEquals(3L, client.countDocuments("team/a b"))

        assertEquals("/api/count/team%2Fa%20b", requests.single().url.encodedPath)
    }

    @Test
    fun `count delegates to countDocuments`() = runBlocking {
        val requests = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(requests, """{"count":1}"""))

        assertEquals(1L, client.count("users"))
        assertEquals("/api/count/users", requests.single().url.encodedPath)
    }

    // ========================================================================
    // rawCompletionStreamWithProgress Tests
    // ========================================================================

    @Test
    fun `rawCompletionStreamWithProgress invokes onToken callback`() = runBlocking {
        val sseBody = listOf(
            """data: {"token":"Hello"}""",
            """data: {"token":" world"}""",
            """data: {"content":"Hello world"}""",
            ""
        ).joinToString("\n")

        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = sseBody,
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Text.EventStream.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        val tokens = mutableListOf<String>()
        val result = client.rawCompletionStreamWithProgress(
            systemPrompt = "You are helpful.",
            message = "Say hello",
            onToken = { tokens.add(it) }
        )
        assertEquals("Hello world", result["content"]?.jsonPrimitive?.content)
        assertEquals(listOf("Hello", " world"), tokens)
    }

    @Test
    fun `rawCompletionStreamWithProgress throws on error`() = runBlocking {
        val sseBody = listOf(
            """data: {"error":"model overloaded"}""",
            ""
        ).joinToString("\n")

        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = sseBody,
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Text.EventStream.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        try {
            client.rawCompletionStreamWithProgress(
                systemPrompt = "You are helpful.",
                message = "Say hello",
                onToken = { }
            )
            fail("Expected RuntimeException")
        } catch (e: RuntimeException) {
            assertTrue(e.message!!.contains("model overloaded"))
        }
    }

    // ========================================================================
    // Core CRUD Tests
    // ========================================================================

    @Test
    fun `insert sends POST to correct endpoint`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "rec_1", "name": "Alice", "email": "alice@example.com"}""")
        val client = createTestClient(mockEngine)
        val record = io.ekodb.client.types.Record()
            .insert("name", "Alice")
            .insert("email", "alice@example.com")
        val result = client.insert("users", record)
        assertNotNull(result)
        val idField = result["id"]
        assertTrue(idField is io.ekodb.client.types.FieldType.StringValue)
        assertEquals("rec_1", idField.value)
    }

    @Test
    fun `insert and update forward cache and projection options`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, """{"id":"id_1","name":"Alice"}"""))
        val record = io.ekodb.client.types.Record().insert("name", "Alice")

        client.insert("users", record, bypassCache = false)
        client.update("users", "id_1", record, bypassCache = true,
            selectFields = listOf("name", "display name"), excludeFields = listOf("secret"))
        client.update("users", "id_1", record)

        assertEquals("false", recorded[0].url.parameters["bypass_cache"])
        assertEquals("true", recorded[1].url.parameters["bypass_cache"])
        assertEquals("name,display name", recorded[1].url.parameters["select_fields"])
        assertEquals("secret", recorded[1].url.parameters["exclude_fields"])
        assertNull(recorded[2].url.parameters["bypass_cache"])
        assertNull(recorded[2].url.parameters["select_fields"])
    }

    @Test
    fun `findById sends GET to correct endpoint`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "rec_1", "name": "Alice"}""")
        val client = createTestClient(mockEngine)
        val result = client.findById("users", "rec_1")
        assertNotNull(result)
        val idField = result["id"]
        assertTrue(idField is io.ekodb.client.types.FieldType.StringValue)
        assertEquals("rec_1", idField.value)
    }

    @Test
    fun `find sends POST query to correct endpoint`() = runBlocking {
        val mockEngine = createMockEngine("""[{"id": "rec_1", "name": "Alice"}, {"id": "rec_2", "name": "Bob"}]""")
        val client = createTestClient(mockEngine)
        val query = io.ekodb.client.types.Query.new()
        val result = client.find("users", query)
        assertNotNull(result)
        assertEquals(2, result.size)
    }

    @Test
    fun `findById sends bypass_ripple and transaction_id together as query params`() = runBlocking {
        var capturedQuery: io.ktor.http.Parameters? = null
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                capturedQuery = request.url.parameters
                respond(
                    content = """{"id": "rec_1", "name": "Alice"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        client.findById("users", "rec_1", bypassRipple = true, transactionId = "tx_123")

        assertEquals("true", capturedQuery?.get("bypass_ripple"))
        assertEquals("tx_123", capturedQuery?.get("transaction_id"))
    }

    @Test
    fun `find sends bypass_ripple and transaction_id together as query params`() = runBlocking {
        var capturedQuery: io.ktor.http.Parameters? = null
        var capturedBody: String? = null
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                capturedQuery = request.url.parameters
                capturedBody = (request.body as io.ktor.http.content.TextContent).text
                respond(
                    content = """[{"id": "rec_1", "name": "Alice"}]""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)
        val query = io.ekodb.client.types.Query.new()
        client.find("users", query, bypassRipple = true, transactionId = "tx_123")

        assertEquals("tx_123", capturedQuery?.get("transaction_id"))
        // bypass_ripple is a query param (like every other method), not in the body.
        assertEquals("true", capturedQuery?.get("bypass_ripple"))
        assertTrue(capturedBody?.contains("bypass_ripple") != true)
    }

    @Test
    fun `update sends PUT to correct endpoint`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "rec_1", "name": "Alice Updated", "age": 30}""")
        val client = createTestClient(mockEngine)
        val updates = io.ekodb.client.types.Record()
            .insert("name", "Alice Updated")
            .insert("age", 30)
        val result = client.update("users", "rec_1", updates)
        assertNotNull(result)
        val nameField = result["name"]
        assertTrue(nameField is io.ekodb.client.types.FieldType.StringValue)
        assertEquals("Alice Updated", nameField.value)
    }

    @Test
    fun `delete sends DELETE to correct endpoint`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "deleted"}""")
        val client = createTestClient(mockEngine)
        // Should not throw
        client.delete("users", "rec_1")
    }

    // ========================================================================
    // Batch Operations Tests
    // ========================================================================

    @Test
    fun `batchInsert returns successful and failed counts`() = runBlocking {
        val mockEngine = createMockEngine("""{"successful": ["id_1", "id_2", "id_3"], "failed": []}""")
        val client = createTestClient(mockEngine)
        val records = listOf(
            io.ekodb.client.types.Record().insert("name", "Alice"),
            io.ekodb.client.types.Record().insert("name", "Bob"),
            io.ekodb.client.types.Record().insert("name", "Charlie")
        )
        val result = client.batchInsert("users", records)
        assertEquals(3, result.successful.size)
        assertEquals(0, result.failed.size)
    }

    @Test
    fun `batchUpdate returns updated records`() = runBlocking {
        val mockEngine = createMockEngine("""{"successful": ["id_1", "id_2"], "failed": []}""")
        val client = createTestClient(mockEngine)
        val updates = listOf(
            "id_1" to io.ekodb.client.types.Record().insert("score", 100),
            "id_2" to io.ekodb.client.types.Record().insert("score", 200)
        )
        val result = client.batchUpdate("users", updates)
        assertEquals(2, result.successful.size)
        assertTrue(result.failed.isEmpty())
    }

    @Test
    fun `batchInsert retains server failures and identifies only unambiguous positions`() = runBlocking {
        val mockEngine = createMockEngine("""{"successful":["id_1"],"failed":[{"id":"id_2","error":"duplicate"},{"id":null,"error":"chunk failed"}]}""")
        val client = createTestClient(mockEngine)
        val records = listOf(
            Record().insert("id", "id_1"),
            Record().insert("id", "id_2"),
            Record().insert("name", "no id")
        )
        val result = client.batchInsert("users", records)
        assertEquals(1, result.successful.size)
        assertEquals(BatchError(1, "duplicate", "id_2"), result.failed[0])
        assertEquals(BatchError(null, "chunk failed"), result.failed[1])
    }

    @Test
    fun `batchUpdate retains failed IDs errors and unique input positions`() = runBlocking {
        val mockEngine = createMockEngine("""{"successful":["id_1"],"failed":[{"id":"id_2","error":"not found"},{"id":null,"error":"chunk failed"}]}""")
        val client = createTestClient(mockEngine)
        val updates = listOf("id_1", "id_2", "id_2").map { it to Record().insert("score", 1) }
        val result = client.batchUpdate("users", updates)
        assertEquals(1, result.successful.size)
        assertEquals(BatchError(null, "not found", "id_2"), result.failed[0])
        assertEquals(BatchError(null, "chunk failed"), result.failed[1])
    }

    @Test
    fun `batchDelete returns deleted count`() = runBlocking {
        val mockEngine = createMockEngine("""{"successful": ["id_1", "id_2"], "failed": []}""")
        val client = createTestClient(mockEngine)
        val result = client.batchDelete("users", listOf("id_1", "id_2"))
        assertEquals(2L, result)
    }

    // ========================================================================
    // KV Operations Tests
    // ========================================================================

    @Test
    fun `kvSet does not throw on success`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "ok"}""")
        val client = createTestClient(mockEngine)
        // Should not throw
        client.kvSet("test:key", JsonPrimitive("test_value"))
    }

    @Test
    fun `kvGet returns stored value`() = runBlocking {
        val mockEngine = createMockEngine("""{"value": "stored_value"}""")
        val client = createTestClient(mockEngine)
        val result = client.kvGet("test:key")
        assertNotNull(result)
        assertEquals("stored_value", (result as JsonElement).jsonPrimitive.content)
    }

    @Test
    fun `kvDelete does not throw on success`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "deleted"}""")
        val client = createTestClient(mockEngine)
        // Should not throw
        client.kvDelete("test:key")
    }

    @Test
    fun `kvClear does not throw on success`() = runBlocking {
        val mockEngine = createMockEngine("""{"message": "success"}""")
        val client = createTestClient(mockEngine)
        // Should not throw
        client.kvClear()
    }

    @Test
    fun `kvExists returns true when key exists`() = runBlocking {
        val mockEngine = createMockEngine("""{"value": "exists"}""")
        val client = createTestClient(mockEngine)
        val result = client.kvExists("test:key")
        assertTrue(result)
    }

    @Test
    fun `kvExists returns false when key is not found`() = runBlocking {
        val mockEngine = createMockEngine("""{"error":"Not found"}""", HttpStatusCode.NotFound)
        val client = createTestClient(mockEngine)

        assertFalse(client.kvExists("missing:key"))
    }

    @Test
    fun `kvExists propagates non-404 failures`() = runBlocking {
        val mockEngine = createMockEngine("""{"error":"unavailable"}""", HttpStatusCode.ServiceUnavailable)
        val client = createTestClient(mockEngine)

        val error = assertFailsWith<EkoDBHttpException> { client.kvExists("test:key") }
        assertEquals(503, error.statusCode)
    }

    // ========================================================================
    // KV Links Tests
    // ========================================================================

    @Test
    fun `kvGetLinks returns linked documents`() = runBlocking {
        val mockEngine = createMockEngine("""[{"collection": "orders", "document_id": "ord_1"}]""")
        val client = createTestClient(mockEngine)
        val result = client.kvGetLinks("user:123")
        assertEquals(1, result.size)
        assertEquals("orders", result[0].jsonObject["collection"]?.jsonPrimitive?.content)
        assertEquals("ord_1", result[0].jsonObject["document_id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `kvLink links a document to a key`() = runBlocking {
        val mockEngine = createMockEngine("null")
        val client = createTestClient(mockEngine)
        val result = client.kvLink("user:123", "orders", "ord_1")
        assertEquals(JsonNull, result)
    }

    @Test
    fun `kvUnlink removes a document link from a key`() = runBlocking {
        val mockEngine = createMockEngine("null")
        val client = createTestClient(mockEngine)
        val result = client.kvUnlink("user:123", "orders", "ord_1")
        assertEquals(JsonNull, result)
    }

    @Test
    fun `kv link methods target the documented routes and verbs`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()

        var client = createTestClient(capturingMockEngine(recorded, """[]"""))
        client.kvGetLinks("user:123")
        assertEquals("/api/kv/user:123/links", recorded.last().url.encodedPath)
        assertEquals(HttpMethod.Get, recorded.last().method)

        client = createTestClient(capturingMockEngine(recorded, "null"))
        client.kvLink("user:123", "orders", "ord_1")
        // The identifying triple belongs in the PATH, not the body.
        assertEquals("/api/kv/user:123/links/orders/ord_1", recorded.last().url.encodedPath)
        assertEquals(HttpMethod.Post, recorded.last().method)

        client = createTestClient(capturingMockEngine(recorded, "null"))
        client.kvUnlink("user:123", "orders", "ord_1")
        assertEquals("/api/kv/user:123/links/orders/ord_1", recorded.last().url.encodedPath)
        // DELETE, not POST — the previous implementation used POST and 404'd.
        assertEquals(HttpMethod.Delete, recorded.last().method)
    }

    @Test
    fun `kvSetWithTtl sends ttl in the body, not the query string`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, """{"status": "ok"}"""))

        client.kvSetWithTtl("session:abc", JsonPrimitive("v"), "30s")

        val sent = recorded.last()
        // As a query parameter this was silently ignored: the route has no
        // query filter, so the key took the configured default TTL instead.
        assertNull(sent.url.parameters["ttl"])
        val body = (sent.body as TextContent).text
        assertTrue(body.contains("\"ttl\""), "ttl must travel in the body: $body")
        assertTrue(body.contains("30s"), "ttl value must survive: $body")
    }

    @Test
    fun `getScheduleStats reads active_schedules from the stats route`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, """{"active_schedules": 3}"""))
        assertEquals(ScheduleStats(activeSchedules = 3), client.getScheduleStats())
        val sent = recorded.last()
        assertEquals("/api/schedules/stats", sent.url.encodedPath)
        assertEquals(HttpMethod.Get, sent.method)
    }

    @Test
    fun `getScheduleStats surfaces a 403 as EkoDBHttpException`() = runBlocking {
        val client = createTestClient(createMockEngine("""{"error": "admin required"}""", HttpStatusCode.Forbidden))
        val error = assertFailsWith<EkoDBHttpException> { client.getScheduleStats() }
        assertEquals(403, error.statusCode)
    }

    @Test
    fun `pause and resume update the enabled flag instead of calling absent routes`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()

        var client = createTestClient(capturingMockEngine(recorded, """{"id": "sched_1"}"""))
        client.pauseSchedule("sched_1")
        var sent = recorded.last()
        // There is no /pause route; pausing is a partial update.
        assertEquals("/api/schedules/sched_1", sent.url.encodedPath)
        assertEquals(HttpMethod.Put, sent.method)
        assertTrue((sent.body as TextContent).text.contains("\"enabled\":false"))

        client = createTestClient(capturingMockEngine(recorded, """{"id": "sched_1"}"""))
        client.resumeSchedule("sched_1")
        sent = recorded.last()
        assertEquals("/api/schedules/sched_1", sent.url.encodedPath)
        assertEquals(HttpMethod.Put, sent.method)
        assertTrue((sent.body as TextContent).text.contains("\"enabled\":true"))
    }

    @Test
    fun `trigger schedule posts to the trigger endpoint`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(
            capturingMockEngine(recorded, """{"status":"triggered","schedule_id":"nightly/backup"}"""),
        )

        val result = client.triggerSchedule("nightly/backup")

        val sent = recorded.last()
        assertEquals("/api/schedules/nightly%2Fbackup/trigger", sent.url.encodedPath)
        assertEquals(HttpMethod.Post, sent.method)
        assertEquals("triggered", result["status"]?.jsonPrimitive?.content)
    }

    @Test
    fun `updateSchemaConstraints PUTs a top-level constraints key and omits unset attributes`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, """{"status": "ok"}"""))

        client.updateSchemaConstraints(
            "users",
            mapOf(
                "email" to SchemaConstraintUpdate(required = true, unique = true),
                "age" to SchemaConstraintUpdate(min = 0.0, max = 150.0),
            )
        )

        val sent = recorded.last()
        assertEquals("/api/schemas/users", sent.url.encodedPath)
        assertEquals(HttpMethod.Put, sent.method)

        val body = Json.parseToJsonElement((sent.body as TextContent).text).jsonObject
        // Exactly one top-level key, "constraints" — never "fields" (that shape
        // belongs to createCollection's full schema, not a constraints update).
        assertEquals(setOf("constraints"), body.keys)
        val constraints = body.getValue("constraints").jsonObject
        assertEquals(setOf("email", "age"), constraints.keys)

        val email = constraints.getValue("email").jsonObject
        assertEquals(JsonPrimitive(true), email["required"])
        assertEquals(JsonPrimitive(true), email["unique"])
        // Attributes never set on this update (field_type, default, enums,
        // max, min, regex) must be absent, not null, from the per-field object.
        assertEquals(setOf("required", "unique"), email.keys)

        val age = constraints.getValue("age").jsonObject
        assertEquals(setOf("min", "max"), age.keys)
        assertEquals(JsonPrimitive(0.0), age["min"])
        assertEquals(JsonPrimitive(150.0), age["max"])
    }

    // The server compares a constraint update's field_type in exact case, so the
    // client sends the exact name for any casing and refuses an unknown name.
    @Test
    fun `updateSchemaConstraints sends every valid field type in exact case for exact lower and upper input`() = runBlocking {
        for (canonical in FieldTypeSchemaBuilder.canonicalFieldTypes) {
            for (input in listOf(canonical, canonical.lowercase(), canonical.uppercase())) {
                val recorded = mutableListOf<HttpRequestData>()
                val client = createTestClient(capturingMockEngine(recorded, """{"status": "ok"}"""))

                client.updateSchemaConstraints("users", mapOf("f" to SchemaConstraintUpdate(fieldType = input)))

                val body = Json.parseToJsonElement((recorded.last().body as TextContent).text).jsonObject
                val sent = body.getValue("constraints").jsonObject.getValue("f").jsonObject
                assertEquals(JsonPrimitive(canonical), sent["field_type"], input)
            }
        }
    }

    @Test
    fun `updateSchemaConstraints refuses an unknown field type before any request`() = runBlocking {
        for (name in listOf("", "str", "Strings", "Text", " String", "FutureType")) {
            val recorded = mutableListOf<HttpRequestData>()
            val client = createTestClient(capturingMockEngine(recorded, """{"status": "ok"}"""))

            val error = assertFailsWith<IllegalArgumentException>(name) {
                client.updateSchemaConstraints("users", mapOf("bad" to SchemaConstraintUpdate(fieldType = name)))
            }

            assertTrue(error.message!!.contains("Field 'bad'") && error.message!!.contains("Unknown field type"), name)
            assertTrue(recorded.none { it.method == HttpMethod.Put }, "a PUT was sent for $name")
        }
    }

    // A schema written by hand, without the builder, still reaches the server in
    // exact case, and an unknown name is refused before any request.
    @Test
    fun `createCollection sends a raw schema's field types in exact case for exact lower and upper input`() = runBlocking {
        for (canonical in FieldTypeSchemaBuilder.canonicalFieldTypes) {
            for (input in listOf(canonical, canonical.lowercase(), canonical.uppercase())) {
                val recorded = mutableListOf<HttpRequestData>()
                val client = createTestClient(capturingMockEngine(recorded, """{"status": "created"}"""))
                val schema = buildJsonObject {
                    put("fields", buildJsonObject {
                        put("f", buildJsonObject {
                            put("field_type", input)
                            put("required", true)
                        })
                    })
                }

                client.createCollection("users", schema)

                val body = Json.parseToJsonElement((recorded.last().body as TextContent).text).jsonObject
                val sent = body.getValue("fields").jsonObject.getValue("f").jsonObject
                assertEquals(JsonPrimitive(canonical), sent["field_type"], input)
                assertEquals(JsonPrimitive(true), sent["required"], input)
            }
        }
    }

    @Test
    fun `createCollection refuses a raw schema field of unknown type before any request`() = runBlocking {
        for (name in listOf("", "str", "Strings", "Text", " String", "FutureType")) {
            val recorded = mutableListOf<HttpRequestData>()
            val client = createTestClient(capturingMockEngine(recorded, """{"status": "created"}"""))
            val schema = buildJsonObject {
                put("fields", buildJsonObject { put("bad", buildJsonObject { put("field_type", name) }) })
            }

            val error = assertFailsWith<IllegalArgumentException>(name) {
                client.createCollection("users", schema)
            }

            assertTrue(error.message!!.contains("Field 'bad'") && error.message!!.contains("Unknown field type"), name)
            assertTrue(
                recorded.none { it.url.encodedPath.startsWith("/api/collections") },
                "a create request was sent for $name"
            )
        }
    }

    @Test
    fun `createCollection refuses a non-string field_type such as null or number before any request`() = runBlocking {
        val nonStringTypes = listOf<JsonElement>(
            JsonNull,
            JsonPrimitive(7),
            JsonPrimitive(true),
            buildJsonObject {},
            buildJsonArray {}
        )
        for (badType in nonStringTypes) {
            val recorded = mutableListOf<HttpRequestData>()
            val client = createTestClient(capturingMockEngine(recorded, """{"status": "created"}"""))
            val schema = buildJsonObject {
                put("fields", buildJsonObject { put("bad", buildJsonObject { put("field_type", badType) }) })
            }

            val error = assertFailsWith<IllegalArgumentException>(badType.toString()) {
                client.createCollection("users", schema)
            }

            assertTrue(
                error.message!!.contains("Field 'bad'") && error.message!!.contains("Unknown field type"),
                badType.toString()
            )
            assertTrue(
                recorded.none { it.url.encodedPath.startsWith("/api/collections") },
                "a create request was sent for $badType"
            )
        }
    }

    // ========================================================================
    // Schedule Management Tests
    // ========================================================================

    @Test
    fun `createSchedule returns schedule object`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, """{"id":"sched_1","name":"Daily Backup","cron_expression":"0 0 0 * * *"}"""))
        val result = client.createSchedule(buildJsonObject {
            put("name", "Daily Backup")
            put("function_label", "daily_backup")
            put("cron_expression", "0 0 0 * * *")
        })
        assertEquals("sched_1", result["id"]?.jsonPrimitive?.content)
        assertEquals("Daily Backup", result["name"]?.jsonPrimitive?.content)
        val body = Json.parseToJsonElement((recorded.last().body as TextContent).text).jsonObject
        assertEquals("daily_backup", body["function_label"]?.jsonPrimitive?.content)
        assertEquals("0 0 0 * * *", body["cron_expression"]?.jsonPrimitive?.content)
    }

    @Test
    fun `listSchedules returns all schedules`() = runBlocking {
        val mockEngine = createMockEngine("""{"schedules": [{"id": "sched_1"}, {"id": "sched_2"}]}""")
        val client = createTestClient(mockEngine)
        val result = client.listSchedules()
        assertNotNull(result["schedules"])
        val schedules = result["schedules"]?.jsonArray
        assertNotNull(schedules)
        assertEquals(2, schedules.size)
    }

    @Test
    fun `getSchedule returns schedule by ID`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "sched_1", "name": "Daily Backup", "cron_expression": "0 0 0 * * *"}""")
        val client = createTestClient(mockEngine)
        val result = client.getSchedule("sched_1")
        assertEquals("sched_1", result["id"]?.jsonPrimitive?.content)
    }

    @Test
    fun `updateSchedule updates and returns schedule`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, """{"id":"sched_1","name":"Weekly Backup","cron_expression":"0 0 0 * * 0"}"""))
        val result = client.updateSchedule("sched_1", buildJsonObject {
            put("name", "Weekly Backup")
            put("cron_expression", "0 0 0 * * 0")
        })
        assertEquals("Weekly Backup", result["name"]?.jsonPrimitive?.content)
        val body = Json.parseToJsonElement((recorded.last().body as TextContent).text).jsonObject
        assertEquals("0 0 0 * * 0", body["cron_expression"]?.jsonPrimitive?.content)
    }

    @Test
    fun `deleteSchedule does not throw on success`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "deleted"}""")
        val client = createTestClient(mockEngine)
        // Should not throw
        client.deleteSchedule("sched_1")
    }

    @Test
    fun `pauseSchedule returns paused schedule`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "sched_1", "enabled": false}""")
        val client = createTestClient(mockEngine)
        val result = client.pauseSchedule("sched_1")
        assertEquals(false, result["enabled"]?.jsonPrimitive?.boolean)
    }

    @Test
    fun `resumeSchedule returns active schedule`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "sched_1", "enabled": true}""")
        val client = createTestClient(mockEngine)
        val result = client.resumeSchedule("sched_1")
        assertEquals(true, result["enabled"]?.jsonPrimitive?.boolean)
    }

    // ========================================================================
    // Functions Tests
    // ========================================================================

    @Test
    fun `saveFunction returns script ID`() = runBlocking {
        val mockEngine = createMockEngine("""{"id": "script_1"}""")
        val client = createTestClient(mockEngine)
        val script = io.ekodb.client.functions.UserFunction(
            label = "test_script",
            name = "Test Function",
            description = "A test script",
            functions = listOf(
                io.ekodb.client.functions.FunctionStageConfig.FindAll(collection = "test_col")
            )
        )
        val result = client.saveFunction(script)
        assertEquals("script_1", result)
    }

    @Test
    fun `getFunction returns script by ID`() = runBlocking {
        val mockEngine = createMockEngine("""{
            "label": "test_script",
            "name": "Test Function",
            "version": "1.0",
            "parameters": {},
            "functions": [{"type": "FindAll", "collection": "test_col"}],
            "tags": [],
            "id": "script_1"
        }""")
        val client = createTestClient(mockEngine)
        val result = client.getFunction("script_1")
        assertEquals("test_script", result.label)
        assertEquals("Test Function", result.name)
    }

    @Test
    fun `listFunctions returns scripts list`() = runBlocking {
        val mockEngine = createMockEngine("""[
            {"label": "s1", "name": "Function 1", "version": "1.0", "parameters": {}, "functions": [{"type": "FindAll", "collection": "c1"}], "tags": []},
            {"label": "s2", "name": "Function 2", "version": "1.0", "parameters": {}, "functions": [{"type": "FindAll", "collection": "c2"}], "tags": ["etl"]}
        ]""")
        val client = createTestClient(mockEngine)
        val result = client.listFunctions()
        assertEquals(2, result.size)
        assertEquals("s1", result[0].label)
        assertEquals("s2", result[1].label)
    }

    @Test
    fun `updateFunction does not throw on success`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "updated"}""")
        val client = createTestClient(mockEngine)
        val script = io.ekodb.client.functions.UserFunction(
            label = "test_script",
            name = "Updated Function",
            functions = listOf(
                io.ekodb.client.functions.FunctionStageConfig.FindAll(collection = "updated_col")
            )
        )
        // Should not throw
        client.updateFunction("script_1", script)
    }

    @Test
    fun `deleteFunction does not throw on success`() = runBlocking {
        val mockEngine = createMockEngine("""{"status": "deleted"}""")
        val client = createTestClient(mockEngine)
        // Should not throw
        client.deleteFunction("script_1")
    }

    @Test
    fun `callFunction returns function result`() = runBlocking {
        val mockEngine = createMockEngine("""{
            "records": [{"id": "rec_1", "name": "Alice"}],
            "stats": {
                "input_count": 10,
                "output_count": 1,
                "execution_time_ms": 42,
                "stages_executed": 1,
                "stage_stats": [{"stage": "FindAll", "input_count": 0, "output_count": 10, "execution_time_ms": 42}]
            }
        }""")
        val client = createTestClient(mockEngine)
        val result = client.callFunction("test_script", mapOf("limit" to JsonPrimitive(10)))
        assertEquals(1, result.records.size)
        assertEquals(1, result.stats.stages_executed)
        assertEquals(42L, result.stats.execution_time_ms)
    }

    // ========================================================================
    // Search Tests (textSearch / hybridSearch)
    // ========================================================================

    @Test
    fun `textSearch returns matching records`() = runBlocking {
        val mockEngine = createMockEngine("""{
            "results": [
                {"record": {"id": "doc_1", "title": "Rust Programming"}, "score": 0.95},
                {"record": {"id": "doc_2", "title": "Rust Async"}, "score": 0.80}
            ],
            "total": 2
        }""")
        val client = createTestClient(mockEngine)
        val result = client.textSearch("documents", "rust", 10)
        assertEquals(2, result.size)
        assertEquals("doc_1", result[0]["id"]?.jsonPrimitive?.content)
        assertEquals(0.95, result[0]["_score"]?.jsonPrimitive?.double)
    }

    @Test
    fun `hybridSearch returns combined results`() = runBlocking {
        val mockEngine = createMockEngine("""{
            "results": [
                {"record": {"id": "doc_1", "title": "Machine Learning"}, "score": 0.92}
            ],
            "total": 1
        }""")
        val client = createTestClient(mockEngine)
        val result = client.hybridSearch("documents", "machine learning", listOf(0.1, 0.2, 0.3), 5)
        assertEquals(1, result.size)
        assertEquals("Machine Learning", result[0]["title"]?.jsonPrimitive?.content)
        assertEquals(0.92, result[0]["_score"]?.jsonPrimitive?.double)
    }

    // ========================================================================
    // Auth Token Management Tests
    // ========================================================================

    /**
     * Helper to build a fake JWT with a given `exp` claim.
     * The header and signature are dummy values; only the payload matters.
     */
    private fun buildFakeJWT(exp: Long): String {
        val header = java.util.Base64.getUrlEncoder().withoutPadding()
            .encodeToString("""{"alg":"HS256","typ":"JWT"}""".toByteArray())
        val payload = java.util.Base64.getUrlEncoder().withoutPadding()
            .encodeToString("""{"sub":"user_1","exp":$exp}""".toByteArray())
        val signature = "fake_signature"
        return "$header.$payload.$signature"
    }

    @Test
    fun `extractJWTExpiry returns expiry from valid JWT`() {
        val client = createTestClient(createMockEngine("""{}"""))
        val futureExp = System.currentTimeMillis() / 1000 + 7200 // 2 hours from now
        val jwt = buildFakeJWT(futureExp)
        val result = client.extractJWTExpiry(jwt)
        assertNotNull(result)
        assertEquals(futureExp, result)
    }

    @Test
    fun `extractJWTExpiry returns null for non-JWT string`() {
        val client = createTestClient(createMockEngine("""{}"""))
        assertEquals(null, client.extractJWTExpiry("not-a-jwt"))
    }

    @Test
    fun `extractJWTExpiry returns null for two-segment string`() {
        val client = createTestClient(createMockEngine("""{}"""))
        assertEquals(null, client.extractJWTExpiry("header.payload"))
    }

    @Test
    fun `extractJWTExpiry returns null for invalid base64 payload`() {
        val client = createTestClient(createMockEngine("""{}"""))
        assertEquals(null, client.extractJWTExpiry("a.!!!invalid.c"))
    }

    @Test
    fun `extractJWTExpiry returns null when exp claim is missing`() {
        val client = createTestClient(createMockEngine("""{}"""))
        val header = java.util.Base64.getUrlEncoder().withoutPadding()
            .encodeToString("""{"alg":"HS256"}""".toByteArray())
        val payload = java.util.Base64.getUrlEncoder().withoutPadding()
            .encodeToString("""{"sub":"user_1"}""".toByteArray())
        val jwt = "$header.$payload.sig"
        assertEquals(null, client.extractJWTExpiry(jwt))
    }

    @Test
    fun `getToken returns cached token when not expired`() = runBlocking {
        // Build a JWT that expires far in the future so the cache should be used
        val futureExp = System.currentTimeMillis() / 1000 + 7200
        val fakeJwt = buildFakeJWT(futureExp)
        var authRequestCount = 0

        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                authRequestCount++
                respond(
                    content = """{"token": "$fakeJwt"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = """{"collections": ["test"]}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)

        // First call triggers auth + listCollections
        client.listCollections()
        assertEquals(1, authRequestCount, "First call should fetch a token")

        // Second call should reuse cached token (not expired)
        client.listCollections()
        assertEquals(1, authRequestCount, "Second call should reuse cached token, not fetch again")
    }

    @Test
    fun `getToken refreshes when token about to expire`() = runBlocking {
        // Build a JWT that expires in 30 seconds (within the 60s refresh window)
        val soonExp = System.currentTimeMillis() / 1000 + 30
        val soonJwt = buildFakeJWT(soonExp)

        // Build a JWT that expires far in the future for the refresh
        val futureExp = System.currentTimeMillis() / 1000 + 7200
        val futureJwt = buildFakeJWT(futureExp)

        var authRequestCount = 0

        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                authRequestCount++
                // First auth returns soon-to-expire token, subsequent returns long-lived token
                val jwt = if (authRequestCount == 1) soonJwt else futureJwt
                respond(
                    content = """{"token": "$jwt"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = """{"collections": ["test"]}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)

        // First call gets the soon-to-expire token
        client.listCollections()
        assertEquals(1, authRequestCount, "First call should fetch a token")

        // Second call should detect the token is about to expire and fetch a new one
        client.listCollections()
        assertEquals(2, authRequestCount, "Second call should refresh because token expires within 60s")

        // Third call should reuse the new long-lived token
        client.listCollections()
        assertEquals(2, authRequestCount, "Third call should reuse the refreshed token")
    }

    @Test
    fun `clearTokenCache resets token and expiry`() = runBlocking {
        val futureExp = System.currentTimeMillis() / 1000 + 7200
        val fakeJwt = buildFakeJWT(futureExp)
        var authRequestCount = 0

        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                authRequestCount++
                respond(
                    content = """{"token": "$fakeJwt"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                respond(
                    content = """{"collections": ["test"]}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)

        // First call fetches token
        client.listCollections()
        assertEquals(1, authRequestCount, "First call should fetch a token")

        // Clear the cache
        client.clearTokenCache()

        // Next call should need to fetch a new token since cache was cleared
        client.listCollections()
        assertEquals(2, authRequestCount, "After clearTokenCache, next call should fetch a new token")
    }

    // ========================================================================
    // agent_id Tests
    // ========================================================================

    @Test
    fun `CreateChatSessionRequest includes agent_id`() {
        val req = io.ekodb.client.types.CreateChatSessionRequest(
            llmProvider = "openai",
            agentId = "my-agent",
        )
        assertEquals("my-agent", req.agentId)
        val json = Json.encodeToString(
            io.ekodb.client.types.CreateChatSessionRequest.serializer(), req
        )
        assertTrue(json.contains("\"agent_id\":\"my-agent\""))
    }

    @Test
    fun `CreateChatSessionRequest omits agent_id when null`() {
        val req = io.ekodb.client.types.CreateChatSessionRequest(
            llmProvider = "openai",
        )
        assertEquals(null, req.agentId)
        val json = jsonOmitNulls.encodeToString(
            io.ekodb.client.types.CreateChatSessionRequest.serializer(), req
        )
        assertFalse(json.contains("agent_id"))
    }

    @Test
    fun `ChatSession deserializes agent_id`() {
        val raw = """{"chat_id":"c1","created_at":"t","updated_at":"t","llm_provider":"openai","llm_model":"gpt-4","collections":[],"agent_id":"bot-1","message_count":0}"""
        val session = jsonIgnoreUnknownKeys.decodeFromString(
            io.ekodb.client.types.ChatSession.serializer(), raw
        )
        assertEquals("bot-1", session.agentId)
    }

    @Test
    fun `ChatSession handles missing agent_id`() {
        val raw = """{"chat_id":"c1","created_at":"t","updated_at":"t","llm_provider":"openai","llm_model":"gpt-4","collections":[],"message_count":0}"""
        val session = jsonIgnoreUnknownKeys.decodeFromString(
            io.ekodb.client.types.ChatSession.serializer(), raw
        )
        assertEquals(null, session.agentId)
    }

    // ========================================================================
    // ChatMessageRequest tool fields Tests
    // ========================================================================

    @Test
    fun `ChatMessageRequest includes client_tools`() {
        val params = buildJsonObject { put("type", "object") }
        val req = io.ekodb.client.types.ChatMessageRequest(
            message = "hello",
            clientTools = listOf(
                io.ekodb.client.types.ClientToolDef("weather", "Get weather", params)
            ),
            confirmTools = listOf("shell_exec"),
            excludeTools = listOf("file_delete"),
        )
        assertEquals(1, req.clientTools?.size)
        assertEquals("weather", req.clientTools!![0].name)
        assertEquals(listOf("shell_exec"), req.confirmTools)
        assertEquals(listOf("file_delete"), req.excludeTools)
    }

    @Test
    fun `ChatMessageRequest serializes tool fields`() {
        val params = buildJsonObject { put("type", "object") }
        val req = io.ekodb.client.types.ChatMessageRequest(
            message = "test",
            clientTools = listOf(
                io.ekodb.client.types.ClientToolDef("calc", "Calculator", params)
            ),
            confirmTools = listOf("shell"),
            excludeTools = listOf("rm"),
        )
        val json = Json.encodeToString(
            io.ekodb.client.types.ChatMessageRequest.serializer(), req
        )
        assertTrue(json.contains("\"client_tools\""))
        assertTrue(json.contains("\"confirm_tools\""))
        assertTrue(json.contains("\"exclude_tools\""))
        assertTrue(json.contains("\"calc\""))
    }

    @Test
    fun `ChatMessageRequest omits tool fields when null`() {
        val req = io.ekodb.client.types.ChatMessageRequest(message = "hi")
        val json = jsonOmitNulls.encodeToString(
            io.ekodb.client.types.ChatMessageRequest.serializer(), req
        )
        assertFalse(json.contains("client_tools"))
        assertFalse(json.contains("confirm_tools"))
        assertFalse(json.contains("exclude_tools"))
    }

    @Test
    fun `ChatMessageRequest does not expose retired forceSummarize`() {
        val fieldNames = io.ekodb.client.types.ChatMessageRequest::class.java.declaredFields.map { it.name }
        assertFalse("forceSummarize" in fieldNames)
    }

    // ========================================================================
    // submitChatToolResult Tests
    // ========================================================================

    @Test
    fun `submitChatToolResult sends correct request`() = runBlocking {
        var capturedPath = ""
        var capturedBody = ""
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                capturedPath = request.url.encodedPath
                capturedBody = String(request.body.toByteArray())
                respond(
                    content = "{}",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)

        val result = buildJsonObject { put("temp", "72F") }
        client.submitChatToolResult("chat-123", "call-456", true, result)

        assertTrue(capturedPath.contains("/api/chat/chat-123/tool-result"))
        assertTrue(capturedBody.contains("\"call_id\":\"call-456\""))
        assertTrue(capturedBody.contains("\"success\":true"))
        assertTrue(capturedBody.contains("\"temp\":\"72F\""))
    }

    @Test
    fun `submitChatToolResult sends error`() = runBlocking {
        var capturedBody = ""
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                capturedBody = String(request.body.toByteArray())
                respond(
                    content = "{}",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)

        client.submitChatToolResult("chat-1", "call-1", false, error = "tool crashed")

        assertTrue(capturedBody.contains("\"success\":false"))
        assertTrue(capturedBody.contains("\"error\":\"tool crashed\""))
    }

    // ========================================================================
    // submitChatToolKeepalive Tests
    // ========================================================================

    @Test
    fun `submitChatToolKeepalive sends correct request`() = runBlocking {
        var capturedPath = ""
        var capturedBody = ""
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                capturedPath = request.url.encodedPath
                capturedBody = String(request.body.toByteArray())
                respond(
                    content = "{}",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            }
        }
        val client = createTestClient(mockEngine)

        client.submitChatToolKeepalive("chat-123", "call-456")

        assertTrue(capturedPath.contains("/api/chat/chat-123/tool-result"))
        assertTrue(capturedBody.contains("\"call_id\":\"call-456\""))
        assertTrue(capturedBody.contains("\"keepalive\":true"))
    }

    // ========================================================================
    // Auth hardening: 401 -> refresh -> retry uses the refreshed token
    // ========================================================================

    @Test
    fun `401 retry uses refreshed token on retried request`() = runBlocking {
        var tokenIssueCount = 0
        val retriedAuthHeaders = mutableListOf<String?>()
        var dataRequestCount = 0

        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                tokenIssueCount++
                // First token issuance returns token_1, refresh returns token_2.
                val token = if (tokenIssueCount == 1) "token_1" else "token_2"
                respond(
                    content = """{"token": "$token"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                dataRequestCount++
                retriedAuthHeaders.add(request.headers[HttpHeaders.Authorization])
                if (dataRequestCount == 1) {
                    // First data request: simulate stale/expired token.
                    respond(
                        content = "Unauthorized",
                        status = HttpStatusCode.Unauthorized,
                        headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                    )
                } else {
                    respond(
                        content = """{"collections": ["users"]}""",
                        status = HttpStatusCode.OK,
                        headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                    )
                }
            }
        }
        val client = createTestClient(mockEngine)

        val result = client.listCollections()

        assertEquals(listOf("users"), result)
        // Two data attempts were made.
        assertEquals(2, dataRequestCount)
        // First attempt used the original token, retried attempt used the refreshed one.
        assertEquals("Bearer token_1", retriedAuthHeaders[0])
        assertEquals("Bearer token_2", retriedAuthHeaders[1])
    }

    @Test
    fun `executeWithRetry rethrows CancellationException without retrying`() = runBlocking {
        var dataRequestCount = 0
        val mockEngine = MockEngine { request ->
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                )
            } else {
                dataRequestCount++
                throw CancellationException("coroutine cancelled")
            }
        }
        val client = createTestClient(mockEngine)

        assertFailsWith<CancellationException> {
            client.listCollections()
        }
        // CancellationException must propagate on the first attempt, not be retried.
        assertEquals(1, dataRequestCount)
    }

    // ========================================================================
    // Schema cache builder options (parity)
    // ========================================================================

    @Test
    fun `builder accepts schema cache options and builds`() {
        val client = EkoDBClient.builder()
            .baseUrl(testBaseUrl)
            .apiKey(testApiKey)
            .schemaCache(true)
            .schemaCacheTtlMs(60_000)
            .schemaCacheMax(50)
            .build()
        assertNotNull(client)
    }

    @Test
    fun `builder schema cache defaults keep working`() {
        // Omitting the schema-cache options must still build (back-compat).
        val client = EkoDBClient.builder()
            .baseUrl(testBaseUrl)
            .apiKey(testApiKey)
            .build()
        assertNotNull(client)
    }

    // ========================================================================
    // Batch transaction_id query param (parity with single-record ops)
    // ========================================================================

    // Captures the non-token request's URL and returns a canned batch response.
    private fun captureBatchUrl(
        responseBody: String,
        onCapture: (io.ktor.http.Url) -> Unit
    ): MockEngine = MockEngine { request ->
        if (request.url.encodedPath.contains("/api/auth/token")) {
            respond(
                content = """{"token": "mock_jwt_token_123"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        } else {
            onCapture(request.url)
            respond(
                content = responseBody,
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
    }

    @Test
    fun `batchInsert sends transaction_id as a query param`() = runBlocking {
        var capturedUrl: io.ktor.http.Url? = null
        val mockEngine = captureBatchUrl("""{"successful": ["id_1"], "failed": []}""") {
            capturedUrl = it
        }
        val client = createTestClient(mockEngine)

        val record = io.ekodb.client.types.Record().insert("name", "A")
        client.batchInsert("users", listOf(record), transactionId = "tx_123")

        assertEquals("/api/batch/insert/users", capturedUrl?.encodedPath)
        assertEquals("tx_123", capturedUrl?.parameters?.get("transaction_id"))
    }

    @Test
    fun `batchUpdate sends transaction_id as a query param`() = runBlocking {
        var capturedUrl: io.ktor.http.Url? = null
        val mockEngine = captureBatchUrl("""{"successful": ["id_1"], "failed": []}""") {
            capturedUrl = it
        }
        val client = createTestClient(mockEngine)

        val record = io.ekodb.client.types.Record().insert("name", "B")
        client.batchUpdate("users", listOf("id_1" to record), transactionId = "tx_123")

        assertEquals("/api/batch/update/users", capturedUrl?.encodedPath)
        assertEquals("tx_123", capturedUrl?.parameters?.get("transaction_id"))
    }

    @Test
    fun `batchDelete sends transaction_id as a query param`() = runBlocking {
        var capturedUrl: io.ktor.http.Url? = null
        val mockEngine = captureBatchUrl("""{"successful": ["id_1", "id_2"], "failed": []}""") {
            capturedUrl = it
        }
        val client = createTestClient(mockEngine)

        client.batchDelete("users", listOf("id_1", "id_2"), transactionId = "tx_123")

        assertEquals("/api/batch/delete/users", capturedUrl?.encodedPath)
        assertEquals("tx_123", capturedUrl?.parameters?.get("transaction_id"))
    }

    @Test
    fun `batch ops without transaction_id send no such query param (additive)`() = runBlocking {
        var capturedUrl: io.ktor.http.Url? = null
        val mockEngine = captureBatchUrl("""{"successful": ["id_1"], "failed": []}""") {
            capturedUrl = it
        }
        val client = createTestClient(mockEngine)

        val record = io.ekodb.client.types.Record().insert("name", "A")
        // Legacy call site: no transactionId argument at all.
        client.batchInsert("users", listOf(record))

        assertEquals("/api/batch/insert/users", capturedUrl?.encodedPath)
        assertEquals(null, capturedUrl?.parameters?.get("transaction_id"))
    }

    @Test
    fun `batch ops percent-encode reserved chars in the transaction_id query param`() = runBlocking {
        // A caller-supplied transaction id containing query-reserved characters
        // (`&`, `=`) must be percent-encoded, never interpolated raw. Without
        // encoding, `tx&injected=1` splits into transaction_id="tx" plus a
        // smuggled `injected=1` query param. Round-tripping the decoded value AND
        // asserting no extra param leaked is what fails without
        // `encodeURLQueryComponent()` on the batch write paths.
        val reservedTxId = "tx&injected=1"
        val record = io.ekodb.client.types.Record().insert("name", "A")

        var insertUrl: io.ktor.http.Url? = null
        createTestClient(captureBatchUrl("""{"successful": ["id_1"], "failed": []}""") { insertUrl = it })
            .batchInsert("users", listOf(record), transactionId = reservedTxId)
        assertEquals(reservedTxId, insertUrl?.parameters?.get("transaction_id"))
        assertEquals(
            null,
            insertUrl?.parameters?.get("injected"),
            "reserved chars must be encoded, not split into extra query params"
        )

        var updateUrl: io.ktor.http.Url? = null
        createTestClient(captureBatchUrl("""{"successful": ["id_1"], "failed": []}""") { updateUrl = it })
            .batchUpdate("users", listOf("id_1" to record), transactionId = reservedTxId)
        assertEquals(reservedTxId, updateUrl?.parameters?.get("transaction_id"))
        assertEquals(null, updateUrl?.parameters?.get("injected"))

        var deleteUrl: io.ktor.http.Url? = null
        createTestClient(captureBatchUrl("""{"successful": ["id_1"], "failed": []}""") { deleteUrl = it })
            .batchDelete("users", listOf("id_1"), transactionId = reservedTxId)
        assertEquals(reservedTxId, deleteUrl?.parameters?.get("transaction_id"))
        assertEquals(null, deleteUrl?.parameters?.get("injected"))
    }

    // ============================================================================
    // Query index management (/api/indexes/query)
    // ============================================================================

    private val compositeIndexJson =
        """
        {"label": "one_membership_per_person", "collection": "memberships",
         "fields": ["person_id", "club_id"], "index_type": "Hash", "unique": true, "sparse": false}
        """.trimIndent()

    @Test
    fun `createQueryIndex posts the composite unique definition and returns the index`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(
            capturingMockEngine(
                recorded,
                """{"status": "success", "message": "created", "index": $compositeIndexJson}""",
                HttpStatusCode.Created,
            ),
        )

        val index = client.createQueryIndex(
            "memberships",
            QueryIndexRequest(
                label = "one_membership_per_person",
                fields = listOf("person_id", "club_id"),
                indexType = QueryIndexType.Hash,
                unique = true,
                sparse = false,
            ),
        )

        val sent = recorded.single()
        assertEquals(HttpMethod.Post, sent.method)
        assertEquals("/api/indexes/query/memberships", sent.url.encodedPath)
        val body = Json.parseToJsonElement((sent.body as TextContent).text).jsonObject
        assertEquals("one_membership_per_person", body["label"]?.jsonPrimitive?.content)
        assertEquals(listOf("person_id", "club_id"), body["fields"]?.jsonArray?.map { it.jsonPrimitive.content })
        assertEquals("Hash", body["index_type"]?.jsonPrimitive?.content)
        assertEquals("true", body["unique"]?.jsonPrimitive?.content)
        assertEquals("false", body["sparse"]?.jsonPrimitive?.content)
        assertEquals(
            QueryIndex(
                label = "one_membership_per_person",
                collection = "memberships",
                fields = listOf("person_id", "club_id"),
                indexType = QueryIndexType.Hash,
                unique = true,
                sparse = false,
            ),
            index,
        )
    }

    @Test
    fun `createQueryIndex sends a BTree index type as the server's BTree string`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(
            capturingMockEngine(
                recorded,
                """{"status": "success", "message": "created", "index": {"label": "by_person", "collection": "memberships", "field": "person_id", "fields": ["person_id"], "index_type": "BTree", "unique": false, "sparse": false}}""",
                HttpStatusCode.Created,
            ),
        )

        client.createQueryIndex("memberships", QueryIndexRequest("by_person", listOf("person_id"), QueryIndexType.BTree))

        val body = Json.parseToJsonElement((recorded.single().body as TextContent).text).jsonObject
        assertEquals("BTree", body["index_type"]?.jsonPrimitive?.content)
    }

    @Test
    fun `createQueryIndex surfaces a 409 as EkoDBHttpException carrying the server's message`() = runBlocking {
        val client = createTestClient(
            createMockEngine(
                """{"error": "cannot create a unique index on [person_id, club_id] in collection 'memberships': stored records already share values"}""",
                HttpStatusCode.Conflict,
            ),
        )

        val error = assertFailsWith<EkoDBHttpException> {
            client.createQueryIndex(
                "memberships",
                QueryIndexRequest("one_membership_per_person", listOf("person_id", "club_id"), unique = true),
            )
        }

        assertEquals(409, error.statusCode)
        assertTrue(error.message.contains("stored records already share values"))
    }

    @Test
    fun `createQueryIndex refuses invalid requests before sending any request`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, "{}"))

        assertFailsWith<IllegalArgumentException> {
            client.createQueryIndex("memberships", QueryIndexRequest("   ", listOf("person_id")))
        }
        assertFailsWith<IllegalArgumentException> {
            client.createQueryIndex("memberships", QueryIndexRequest("x", emptyList()))
        }
        assertFailsWith<IllegalArgumentException> {
            client.createQueryIndex("memberships", QueryIndexRequest("x", listOf("person_id", "")))
        }
        assertFailsWith<IllegalArgumentException> {
            client.createQueryIndex("memberships", QueryIndexRequest("x", listOf("person+id")))
        }

        assertTrue(recorded.isEmpty(), "an invalid request must not reach the server")
    }

    @Test
    fun `listQueryIndexes reads single-field and composite indexes`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(
            capturingMockEngine(
                recorded,
                """{"collection": "memberships", "count": 2, "indexes": [
                     {"label": "by_person", "collection": "memberships", "field": "person_id",
                      "fields": ["person_id"], "index_type": "BTree", "unique": false, "sparse": true},
                     $compositeIndexJson
                   ]}""",
            ),
        )

        val indexes = client.listQueryIndexes("memberships")

        assertEquals(HttpMethod.Get, recorded.single().method)
        assertEquals("/api/indexes/query/memberships", recorded.single().url.encodedPath)
        assertEquals(2, indexes.size)
        assertEquals("person_id", indexes[0].field)
        assertEquals(QueryIndexType.BTree, indexes[0].indexType)
        assertNull(indexes[1].field)
        assertEquals(listOf("person_id", "club_id"), indexes[1].fields)
    }

    @Test
    fun `deleteQueryIndex names a composite index by its fields joined with plus`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, """{"status": "success", "message": "deleted", "index": null}"""))

        client.deleteQueryIndex("memberships", listOf("person_id", "club_id"))

        val sent = recorded.single()
        assertEquals(HttpMethod.Delete, sent.method)
        // Assert the raw path segment, not a decoded one: a percent-encoded `+` is a different request.
        assertEquals("person_id+club_id", sent.url.encodedPath.substringAfterLast('/'))
    }

    @Test
    fun `deleteQueryIndex refuses invalid field lists before sending any request`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = createTestClient(capturingMockEngine(recorded, "{}"))

        assertFailsWith<IllegalArgumentException> { client.deleteQueryIndex("memberships", emptyList()) }
        assertFailsWith<IllegalArgumentException> { client.deleteQueryIndex("memberships", listOf("a+b")) }

        assertTrue(recorded.isEmpty(), "an invalid delete must not reach the server")
    }
}
