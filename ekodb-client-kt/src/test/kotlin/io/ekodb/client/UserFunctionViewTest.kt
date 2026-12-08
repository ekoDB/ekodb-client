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
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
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
            if (request.url.encodedPath.contains("/api/auth/token")) {
                respond(
                    content = """{"token": "mock_jwt_token_123"}""",
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString()),
                )
            } else {
                recorded.add(request)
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
    fun `saveFunction omits functions when it is left unset`() = runBlocking {
        val recorded = mutableListOf<HttpRequestData>()
        val client = clientFor({ """{"status":"success","id":"view-id"}""" }, recorded)

        client.saveFunction(UserFunction(label = "orders_lookup", name = "Orders lookup"))

        val sent = recorded.single()
        val body = (sent.body as TextContent).text
        val wire = Json.parseToJsonElement(body).jsonObject
        assertEquals("orders_lookup", wire.getValue("label").jsonPrimitive.content)
        assertFalse(wire.containsKey("functions"), "unset stage list must not be sent")
    }
}
