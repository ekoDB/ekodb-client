package io.ekodb.client

import io.ekodb.client.functions.UserFunction
import io.ktor.client.HttpClient
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.client.request.HttpRequestData
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.content.TextContent
import io.ktor.http.headersOf
import io.ktor.serialization.kotlinx.json.json
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put
import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

/**
 * Read-only discovery views omit `functions`; full definitions include it.
 * Drives the public [EkoDBClient] typed entry points over a mock engine,
 * reading the shared contract fixture (test-fixtures/user-function-view-contract.json).
 */
class UserFunctionViewTest {
    private val fixture: JsonObject = Json.parseToJsonElement(
        File("../test-fixtures/user-function-view-contract.json").readText(),
    ).jsonObject

    private fun view(name: String): String = fixture[name].toString()

    private fun clientFor(
        body: (HttpRequestData) -> String,
        recorded: MutableList<HttpRequestData> = mutableListOf(),
    ): EkoDBClient {
        val engine = MockEngine { request ->
            recorded.add(request)
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()),
                )
            } else {
                respond(
                    content = body(request),
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()),
                )
            }
        }
        val http = HttpClient(engine) {
            install(ContentNegotiation) {
                json(Json { ignoreUnknownKeys = true; isLenient = true })
            }
        }
        return EkoDBClient.builder()
            .baseUrl("https://test.ekodb.net")
            .apiKey("test_api_key_123")
            .httpClient(http)
            .build()
    }

    @Test
    fun `getFunction keeps an omitted stage list null, not empty`() = runBlocking {
        val client = clientFor({ view("discovery_view") })

        val read = client.getFunction("orders_lookup")

        assertEquals("orders_lookup", read.label)
        assertEquals("/orders/:id", read.http_path)
        assertNull(read.functions)
    }

    @Test
    fun `listFunctions accepts a discovery view without functions`() = runBlocking {
        val client = clientFor({ "[${view("discovery_view")}]" })

        val listed = client.listFunctions()

        assertEquals(1, listed.size)
        assertNull(listed[0].functions)
    }

    @Test
    fun `getFunction keeps a full definition's stages`() = runBlocking {
        val client = clientFor({ view("full_definition") })

        val read = client.getFunction("orders_lookup")

        assertEquals(1, read.functions?.size)
    }

    @Test
    fun `getFunction keeps an explicitly empty stage list as empty`() = runBlocking {
        val client = clientFor({ view("empty_stage_list") })

        val read = client.getFunction("orders_noop")

        val stages = assertNotNull(read.functions)
        assertTrue(stages.isEmpty())
    }

    @Test
    fun `saving or updating a definition with no stage list is refused before any request`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = clientFor({ """{"status":"success","id":"view-id"}""" }, recorded)
        val definition = UserFunction(label = "orders_lookup", name = "Orders lookup")
        val raw = buildJsonObject {
            put("label", "orders_lookup")
            put("name", "Orders lookup")
        }

        assertFailsWith<IllegalArgumentException> { client.saveFunction(definition) }
        assertFailsWith<IllegalArgumentException> { client.updateFunction("view-id", definition) }
        assertFailsWith<IllegalArgumentException> { client.saveUserFunction(raw) }
        assertFailsWith<IllegalArgumentException> { client.updateUserFunction("orders_lookup", raw) }
        assertTrue(recorded.isEmpty(), "a refused write must not reach the wire: ${recorded.map { it.url }}")
    }

    @Test
    fun `saveFunction sends an explicitly empty stage list as an empty array`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = clientFor({ """{"status":"success","id":"noop-id"}""" }, recorded)

        client.saveFunction(UserFunction(label = "orders_noop", name = "No-op", functions = emptyList()))

        val wire = Json.parseToJsonElement(
            (recorded.single { !it.url.encodedPath.contains("/api/auth/token") }.body as TextContent).text,
        ).jsonObject
        assertEquals(JsonArray(emptyList()), wire.getValue("functions"))
    }
}
