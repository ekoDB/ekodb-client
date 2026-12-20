package io.ekodb.client

import io.ekodb.client.admin.*
import io.ktor.client.HttpClient
import io.ktor.client.engine.mock.*
import io.ktor.client.request.HttpRequestData
import io.ktor.http.*
import io.ktor.http.content.TextContent
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.*
import java.io.IOException
import kotlin.test.*

class AdminBootstrapRegisterTest {
    private val bootstrapKey = "bootstrap-test-key-0001"
    private val headers = headersOf(HttpHeaders.ContentType, "application/json")
    private val issued = """{"key":"synthetic-issued-key-0001","id":"0123456789abcdef0123456789abcdef","is_admin":true,"collection_permissions":{},"label":"bootstrap-admin"}"""
    private val request = CreateApiKeyRequest(
        label = "bootstrap-admin",
        isAdmin = true,
        collectionPermissions = mapOf("users" to listOf(ApiKeyAction.Read)),
        functionPermissions = mapOf("bootstrap-*" to listOf(FunctionAction.Call)),
    )

    @Test fun registersWithoutTokenExchangeOrAuthorizationHeader() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val http = HttpClient(MockEngine { sent -> recorded += sent; respond(issued, headers = headers) })
        try {
            val key = EkoDBAdminClient.registerBootstrapApiKey("https://example.test/", bootstrapKey, request, httpClient = http)
            assertEquals("synthetic-issued-key-0001", key.key)
            assertEquals("0123456789abcdef0123456789abcdef", key.id)
            assertTrue(key.isAdmin)
        } finally {
            http.close()
        }
        assertEquals(1, recorded.size, "Only the registration POST may be sent")
        val sent = recorded.single()
        assertEquals(HttpMethod.Post, sent.method)
        assertEquals("/api/auth/register", sent.url.encodedPath)
        assertNull(sent.headers[HttpHeaders.Authorization])
        val body = Json.parseToJsonElement((sent.body as TextContent).text).jsonObject
        assertEquals(bootstrapKey, body["api_key"]!!.jsonPrimitive.content)
        assertEquals(true, body["is_admin"]!!.jsonPrimitive.boolean)
    }

    @Test fun bodyMatchesCreateApiKeyForTheSameRequest() = runBlocking {
        val registerBodies = mutableListOf<String>()
        val engine = MockEngine { sent ->
            if (sent.url.encodedPath == "/api/auth/token") {
                respond("""{"token":"jwt-synthetic"}""", headers = headers)
            } else {
                registerBodies += (sent.body as TextContent).text
                respond(issued, headers = headers)
            }
        }
        val http = HttpClient(engine)
        try {
            EkoDBAdminClient("https://example.test", bootstrapKey, httpClient = http).use { it.createApiKey(request) }
            EkoDBAdminClient.registerBootstrapApiKey("https://example.test", bootstrapKey, request, httpClient = http)
        } finally {
            http.close()
        }
        assertEquals(2, registerBodies.size)
        assertEquals(Json.parseToJsonElement(registerBodies[0]), Json.parseToJsonElement(registerBodies[1]))
    }

    @Test fun invalidFunctionPatternIsRefusedBeforeAnyRequest() = runBlocking {
        var calls = 0
        val http = HttpClient(MockEngine { calls++; respond(issued, headers = headers) })
        try {
            for (pattern in listOf("", "bad*pattern", "a".repeat(257))) {
                val bad = CreateApiKeyRequest(functionPermissions = mapOf(pattern to listOf(FunctionAction.Call)))
                val error = assertFailsWith<IllegalArgumentException> {
                    EkoDBAdminClient.registerBootstrapApiKey("https://example.test", bootstrapKey, bad, httpClient = http)
                }
                assertEquals("Invalid function pattern", error.message)
                assertFalse(error.toString().contains(bootstrapKey))
                val authenticated = assertFailsWith<IllegalArgumentException> {
                    EkoDBAdminClient("https://example.test", bootstrapKey, httpClient = http).use { it.createApiKey(bad) }
                }
                assertEquals(error.message, authenticated.message)
            }
        } finally {
            http.close()
        }
        assertEquals(0, calls)
    }

    @Test fun blankKeyAndUnusableBaseUrlAreRefusedBeforeAnyRequest() = runBlocking {
        var calls = 0
        val http = HttpClient(MockEngine { calls++; respond(issued, headers = headers) })
        val urlMessage = "A valid http or https base URL is required"
        try {
            val cases = listOf(
                Triple("   ", "https://example.test", "A bootstrap API key is required"),
                Triple(bootstrapKey, "", urlMessage),
                Triple(bootstrapKey, "   ", urlMessage),
                Triple(bootstrapKey, "/relative", urlMessage),
                Triple(bootstrapKey, "ftp://example.test", urlMessage),
                Triple(bootstrapKey, "https://user:secret@example.test", urlMessage),
            )
            for ((key, url, message) in cases) {
                val error = assertFailsWith<IllegalArgumentException> {
                    EkoDBAdminClient.registerBootstrapApiKey(url, key, request, httpClient = http)
                }
                assertEquals(message, error.message)
                assertFalse(error.toString().contains("secret"))
            }
        } finally {
            http.close()
        }
        assertEquals(0, calls)
    }

    @Test fun paddedBaseUrlIsTrimmedBeforeTheKeyIsSent() = runBlocking {
        val hosts = mutableListOf<String>()
        val http = HttpClient(MockEngine { sent -> hosts += sent.url.host; respond(issued, headers = headers) })
        try {
            EkoDBAdminClient.registerBootstrapApiKey(" https://example.test\n", bootstrapKey, request, httpClient = http)
        } finally {
            http.close()
        }
        assertEquals(listOf("example.test"), hosts, "The key must go only to the configured host")
    }

    @Test fun nonSuccessThrowsStatusOnlyAndIsNotRetried() = runBlocking {
        for (status in listOf(HttpStatusCode.Unauthorized, HttpStatusCode.Forbidden, HttpStatusCode.ServiceUnavailable)) {
            val paths = mutableListOf<String>()
            val http = HttpClient(MockEngine { sent ->
                paths += sent.url.encodedPath
                respond("rejected $bootstrapKey", status, headers)
            })
            try {
                val error = assertFailsWith<IllegalStateException> {
                    EkoDBAdminClient.registerBootstrapApiKey("https://example.test", bootstrapKey, request, httpClient = http)
                }
                assertEquals("Admin request failed (HTTP ${status.value})", error.message)
                assertFalse(error.toString().contains(bootstrapKey))
                assertFalse(error.message!!.contains("rejected"))
                assertNull(error.cause)
                assertEquals(listOf("/api/auth/register"), paths)
            } finally {
                http.close()
            }
        }
    }

    @Test fun transportFailureNamesNoKey() = runBlocking {
        val http = HttpClient(MockEngine { throw IOException("connection reset while sending $bootstrapKey") })
        try {
            val error = assertFailsWith<IllegalStateException> {
                EkoDBAdminClient.registerBootstrapApiKey("https://example.test", bootstrapKey, request, httpClient = http)
            }
            assertEquals("Admin request failed", error.message)
            assertFalse(error.toString().contains(bootstrapKey))
            assertNull(error.cause)
        } finally {
            http.close()
        }
    }
}
