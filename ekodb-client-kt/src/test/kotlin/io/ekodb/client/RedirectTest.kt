package io.ekodb.client

import com.sun.net.httpserver.HttpServer
import io.ekodb.client.admin.CreateApiKeyRequest
import io.ekodb.client.admin.EkoDBAdminClient
import io.ekodb.client.types.Query
import io.ekodb.client.types.Record
import io.ktor.client.HttpClient
import io.ktor.client.engine.cio.CIO
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.client.plugins.HttpRedirect
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.client.plugins.websocket.WebSockets
import io.ktor.client.request.head
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.headersOf
import io.ktor.serialization.kotlinx.json.json
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import java.net.InetSocketAddress
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

private const val API_KEY = "mock-api-key"
private const val TOKEN = "mock-bearer-token"

/** The reason of a refused redirect that would change the request. */
private const val WOULD_CHANGE =
    "the redirect would change the request to a GET without its body; " +
        "the server or a proxy in front of it must answer this address without that redirect"

/** Redirect handling at the HTTP and WebSocket boundary, against local mock servers on ephemeral ports. */
class RedirectTest {
    private data class Seen(val method: String, val path: String, val authorization: String?, val body: String)

    private data class Reply(val status: Int, val location: String? = null, val body: String = "")

    private class Mock(val server: HttpServer, val seen: CopyOnWriteArrayList<Seen>) {
        val port = server.address.port
        val url = "http://127.0.0.1:$port"

        fun hits(path: String) = seen.count { it.path == path }
    }

    private val servers = mutableListOf<HttpServer>()

    @AfterTest
    fun stopServers() {
        servers.forEach { it.stop(0) }
    }

    private fun mock(handler: (path: String, earlier: Int) -> Reply): Mock {
        val seen = CopyOnWriteArrayList<Seen>()
        val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
        val mock = Mock(server, seen)
        server.createContext("/") { exchange ->
            val path = exchange.requestURI.path
            val earlier = mock.hits(path)
            val body = exchange.requestBody.readBytes().decodeToString()
            seen.add(Seen(exchange.requestMethod, path, exchange.requestHeaders.getFirst("Authorization"), body))
            val reply = handler(path, earlier)
            reply.location?.let { exchange.responseHeaders.add("Location", it) }
            exchange.responseHeaders.add("Content-Type", "application/json")
            val bytes = reply.body.toByteArray()
            exchange.sendResponseHeaders(reply.status, if (bytes.isEmpty()) -1 else bytes.size.toLong())
            if (bytes.isNotEmpty()) exchange.responseBody.write(bytes)
            exchange.close()
        }
        server.start()
        servers.add(server)
        return mock
    }

    private val token = Reply(200, body = """{"token":"$TOKEN"}""")

    /** A second server that would accept whatever is sent to it. */
    private fun other() = mock { _, _ -> Reply(200, body = """{"token":"stolen","collections":[]}""") }

    private fun redirectingData(status: Int, location: String) =
        mock { path, _ -> if (path == "/api/auth/token") token else Reply(status, location) }

    private fun targetWithSecrets(target: Mock) =
        "http://someone:hunter2@127.0.0.1:${target.port}/moved?q=query-secret#fragment-secret"

    private fun client(baseUrl: String) = EkoDBClient.builder().baseUrl(baseUrl).apiKey(API_KEY).build()

    /** A caller-supplied client configured to follow every redirect, POST included. */
    private fun eagerClient() = HttpClient(CIO) {
        followRedirects = true
        install(HttpRedirect) {
            checkHttpMethod = false
            allowHttpsDowngrade = true
        }
        install(ContentNegotiation) { json() }
        install(WebSockets)
    }

    private fun failure(work: suspend () -> Unit): String = runBlocking {
        try {
            withTimeout(15_000) { work() }
            "succeeded"
        } catch (error: Exception) {
            error.message ?: error.toString()
        }
    }

    private fun assertNames(message: String, status: Int, target: String) {
        assertTrue(status.toString() in message, "the refusal does not name status $status")
        assertTrue(target in message, "the refusal does not name the target")
    }

    /** Fails naming the kind of a leak; every failure text is a literal. */
    private fun assertNoLeak(message: String, pathToo: Boolean = false) {
        assertFalse("someone" in message, "the refusal leaked the user name")
        assertFalse("hunter2" in message, "the refusal leaked the user information")
        assertFalse("query-secret" in message, "the refusal leaked the query")
        assertFalse("fragment-secret" in message, "the refusal leaked the fragment")
        assertFalse(API_KEY in message, "the refusal leaked the API key")
        assertFalse(pathToo && "/moved" in message, "the refusal leaked the path")
    }

    private fun assertRefused(message: String, status: Int, target: Mock) {
        assertNames(message, status, "${target.url}/moved")
        assertNoLeak(message)
    }

    /** An admin refusal names the target's origin and no path: an admin path can name a key. */
    private fun assertRefusedAdmin(message: String, status: Int, target: Mock) {
        assertNames(message, status, "${target.url}:")
        assertNoLeak(message, pathToo = true)
    }

    private fun assertNothingReceived(target: Mock, label: String) {
        assertEquals(0, target.seen.size, "$label: the target was asked")
    }

    @Test
    fun `the token exchange never follows a redirect`() {
        for (status in listOf(301, 302, 303, 307, 308)) {
            for (supplied in listOf(false, true)) {
                val target = other()
                val server = mock { _, _ -> Reply(status, targetWithSecrets(target)) }
                val builder = EkoDBClient.builder().baseUrl(server.url).apiKey(API_KEY)
                if (supplied) builder.httpClient(eagerClient())

                val message = failure { builder.build().listCollections() }

                assertNothingReceived(target, "$status supplied=$supplied")
                assertRefused(message, status, target)
                assertEquals(1, server.hits("/api/auth/token"), "$status supplied=$supplied retried")
            }
        }
    }

    @Test
    fun `a refresh after a 401 never follows a redirect`() {
        for (status in listOf(307, 308)) {
            val target = other()
            val server = mock { path, earlier ->
                when {
                    path != "/api/auth/token" -> Reply(401)
                    earlier == 0 -> token
                    else -> Reply(status, targetWithSecrets(target))
                }
            }

            val message = failure { client(server.url).listCollections() }

            assertNothingReceived(target, "$status")
            assertRefused(message, status, target)
            assertEquals(2, server.hits("/api/auth/token"), "$status retried")
        }
    }

    @Test
    fun `a data request never carries the token to another origin`() {
        for (host in listOf("127.0.0.1", "localhost")) {
            for (supplied in listOf(false, true)) {
                val target = mock { path, _ ->
                    if (path == "/moved") Reply(307, "/again") else Reply(200, body = """{"collections":[]}""")
                }
                val server = redirectingData(307, "http://$host:${target.port}/moved")
                val builder = EkoDBClient.builder().baseUrl(server.url).apiKey(API_KEY)
                if (supplied) builder.httpClient(eagerClient())

                val message = failure { builder.build().listCollections() }

                assertNames(message, 307, "http://$host:${target.port}/moved")
                assertNothingReceived(target, "$host supplied=$supplied")
            }
        }
    }

    @Test
    fun `a refused data redirect names the status and the target once`() {
        for (status in listOf(307, 308)) {
            val target = other()
            val server = redirectingData(status, targetWithSecrets(target))

            val message = failure { client(server.url).createCollection("things", buildJsonObject {}) }

            assertNothingReceived(target, "$status")
            assertRefused(message, status, target)
            assertEquals(1, server.seen.count { it.path != "/api/auth/token" }, "$status retried")
        }
    }

    @Test
    fun `a stream never carries the token across origins`() {
        val target = other()
        val server = redirectingData(307, "${target.url}/moved")
        val client = client(server.url)

        val messages = listOf(
            failure { client.subscribeSSE("things").toList() },
            failure { client.chatMessageStream("chat", buildJsonObject { put("message", "hi") }).toList() },
            failure { client.rawCompletionStream("system", "hi") },
            failure { client.rawCompletionStreamWithProgress("system", "hi") {} },
        )

        messages.forEach { assertNames(it, 307, "${target.url}/moved") }
        assertNothingReceived(target, "streams")
    }

    @Test
    fun `the websocket upgrade never follows a redirect`() {
        for (status in listOf(301, 307, 308)) {
            val target = other()
            val server = redirectingData(status, targetWithSecrets(target))

            val message = failure {
                client(server.url).websocket(server.url.replace("http://", "ws://")).connect()
            }

            assertNothingReceived(target, "$status")
            assertRefused(message, status, target)
            assertEquals(1, server.hits("/api/ws"), "$status retried")
        }
    }

    /** An upgrade is an upgrade whatever scheme the address was given with. */
    @Test
    fun `a websocket opened with an http address is never redirected`() {
        for (status in listOf(301, 302, 303, 307, 308)) {
            for (supplied in listOf(false, true)) {
                val server = movedWithin(status)
                val builder = EkoDBClient.builder().baseUrl(server.url).apiKey(API_KEY)
                if (supplied) builder.httpClient(eagerClient())

                val message = failure { builder.build().websocket(server.url).connect() }

                val label = "$status supplied=$supplied"
                assertEquals(0, server.hits("/moved"), "$label: the target was asked")
                assertTrue(status.toString() in message, "$label: the refusal does not name the status")
                assertTrue("${server.url}/moved" in message, "$label: the refusal does not name the target")
                assertTrue("a WebSocket upgrade is never redirected" in message, "$label: the refusal does not say why")
                assertEquals(1, server.hits("/api/ws"), "$label retried")
            }
        }
    }

    @Test
    fun `the admin token exchange never follows a redirect`() {
        for (status in listOf(307, 308)) {
            val target = other()
            val server = mock { _, _ -> Reply(status, targetWithSecrets(target)) }

            val message = failure { EkoDBAdminClient(server.url, API_KEY).listApiKeys() }

            assertNothingReceived(target, "$status")
            assertRefusedAdmin(message, status, target)
            assertEquals(1, server.hits("/api/auth/token"), "$status retried")
        }
    }

    @Test
    fun `an admin refresh after a 401 names the origin only`() {
        for (status in listOf(307, 308)) {
            val target = other()
            val server = mock { path, earlier ->
                when {
                    path != "/api/auth/token" -> Reply(401)
                    earlier == 0 -> token
                    else -> Reply(status, targetWithSecrets(target))
                }
            }

            val message = failure { EkoDBAdminClient(server.url, API_KEY).listApiKeys() }

            assertNothingReceived(target, "$status")
            assertRefusedAdmin(message, status, target)
            assertEquals(2, server.hits("/api/auth/token"), "$status retried")
        }
    }

    @Test
    fun `registration never re-sends the key`() {
        for (status in listOf(307, 308)) {
            val target = other()
            val server = redirectingData(status, targetWithSecrets(target))

            val message = failure {
                EkoDBAdminClient(server.url, API_KEY, httpClient = eagerClient()).createApiKey(CreateApiKeyRequest())
            }

            assertNothingReceived(target, "$status")
            assertRefusedAdmin(message, status, target)
            assertEquals(1, server.hits("/api/auth/register"), "$status retried")
        }
    }

    @Test
    fun `a redirect on the same origin is followed with the token`() = runBlocking<Unit> {
        for (status in listOf(301, 302, 303, 307, 308)) {
            for (supplied in listOf(false, true)) {
                val server = mock { path, _ ->
                    when (path) {
                        "/api/auth/token" -> token
                        "/moved" -> Reply(200, body = """{"collections":["things"]}""")
                        else -> Reply(status, "/moved")
                    }
                }
                val builder = EkoDBClient.builder().baseUrl(server.url).apiKey(API_KEY)
                if (supplied) builder.httpClient(eagerClient())

                assertEquals(listOf("things"), builder.build().listCollections(), "$status supplied=$supplied")

                assertEquals(
                    listOf<String?>("Bearer $TOKEN"),
                    server.seen.filter { it.path == "/moved" }.map { it.authorization },
                    "$status supplied=$supplied",
                )
            }
        }
    }

    /** A request of each method other than GET, a POST that reads and one that streams its answer included. */
    private fun changingRequests(sdk: EkoDBClient): List<Pair<String, suspend () -> Unit>> {
        val body = buildJsonObject { put("kept", "yes") }
        return listOf(
            "POST find" to suspend { sdk.find("things", Query.new()).let { } },
            "POST insert" to suspend { sdk.insert("things", Record.new().insert("kept", "yes")).let { } },
            "PUT" to suspend { sdk.updateChatMessage("chat", "message", body) },
            "PATCH" to suspend { sdk.toggleForgottenMessage("chat", "message", body).let { } },
            "DELETE" to suspend { sdk.delete("things", "one") },
            "POST stream" to suspend { sdk.chatMessageStream("chat", body).toList().let { } },
        )
    }

    /** Redirects every route but the token exchange to `/moved` on its origin. */
    private fun movedWithin(status: Int) = mock { path, _ ->
        when (path) {
            "/api/auth/token" -> token
            "/moved" -> Reply(200, body = "{}")
            else -> Reply(status, "/moved")
        }
    }

    /** One attempt per request, so that the requests a server received can be counted. */
    private fun once(server: Mock, supplied: Boolean): EkoDBClient {
        val builder = EkoDBClient.builder().baseUrl(server.url).apiKey(API_KEY).maxRetries(1)
        if (supplied) builder.httpClient(eagerClient())
        return builder.build()
    }

    @Test
    fun `a same-origin redirect that would change the request is refused`() {
        for (status in listOf(301, 302, 303)) {
            for (supplied in listOf(false, true)) {
                val server = movedWithin(status)
                // The default number of attempts: a refusal is never retried.
                val builder = EkoDBClient.builder().baseUrl(server.url).apiKey(API_KEY)
                if (supplied) builder.httpClient(eagerClient())
                val requests = changingRequests(builder.build())

                for ((name, request) in requests) {
                    val message = failure { request() }

                    val label = "$status $name supplied=$supplied"
                    assertTrue(status.toString() in message, "$label: the refusal does not name the status")
                    assertTrue("${server.url}/moved" in message, "$label: the refusal does not name the target")
                    assertTrue(WOULD_CHANGE in message, "$label: the refusal does not say why")
                }

                assertEquals(0, server.hits("/moved"), "$status supplied=$supplied: the target was asked")
                assertEquals(
                    requests.size,
                    server.seen.count { it.path != "/api/auth/token" },
                    "$status supplied=$supplied retried",
                )
            }
        }
    }

    @Test
    fun `a same-origin 307 or 308 keeps the method and body`() {
        for (status in listOf(307, 308)) {
            for (supplied in listOf(false, true)) {
                val server = movedWithin(status)
                val requests = changingRequests(once(server, supplied))

                // The answers are not read: what the target received is asserted.
                requests.forEach { (_, request) -> failure { request() } }

                val asked = server.seen.filter { it.path != "/moved" && it.path != "/api/auth/token" }
                val moved = server.seen.filter { it.path == "/moved" }
                assertEquals(requests.size, asked.size, "$status supplied=$supplied")
                assertEquals(requests.size, moved.size, "$status supplied=$supplied")
                asked.zip(moved).forEach { (first, again) ->
                    // A DELETE has no body; every other request here has one.
                    assertEquals(first.method == "DELETE", first.body.isEmpty(), "$status ${first.method}")
                    assertEquals(
                        Seen(first.method, "/moved", "Bearer $TOKEN", first.body),
                        again,
                        "$status ${first.method} supplied=$supplied",
                    )
                }
            }
        }
    }

    @Test
    fun `a same-origin redirect of a HEAD stays a HEAD`() = runBlocking<Unit> {
        for (status in listOf(301, 302, 303)) {
            val server = movedWithin(status)
            val http = HttpClient(CIO) {
                followRedirects = false
                install(RedirectGuard)
            }

            http.use { it.head("${server.url}/start") }

            assertEquals(listOf("HEAD"), server.seen.filter { it.path == "/moved" }.map { it.method }, "$status")
        }
    }

    @Test
    fun `the cached token is read without a request`() = runBlocking<Unit> {
        // A JWT whose `exp` claim is one second after the epoch, so it has expired.
        val expired = "mock.eyJleHAiOjF9.signature"
        val server = mock { _, earlier ->
            if (earlier == 0) Reply(200, body = """{"token":"$expired"}""") else Reply(500)
        }
        val sdk = client(server.url)

        assertNull(sdk.getCachedToken())
        assertEquals(0, server.seen.size, "asked before any exchange")

        sdk.refreshToken()
        // Returned as cached, although it has expired.
        assertEquals(expired, sdk.getCachedToken())
        assertEquals(1, server.seen.size, "asked to read the token")

        // A request refreshes the expired token; the failure leaves it cached.
        failure { sdk.listCollections() }
        val sent = server.seen.size
        assertTrue(sent > 1, "the expired token was not refreshed")
        assertEquals(expired, sdk.getCachedToken())
        assertEquals(sent, server.seen.size, "asked to read the token")

        // refreshToken() clears the cache before it asks.
        failure { sdk.refreshToken() }
        assertNull(sdk.getCachedToken())
        assertEquals(sent + 1, server.seen.size, "asked after a failed refresh")
    }

    @Test
    fun `a redirect to another origin is refused by status, once`() {
        for (status in listOf(301, 302, 303, 307, 308)) {
            val target = other()
            val server = redirectingData(status, targetWithSecrets(target))

            val error = assertFailsWith<EkoDBHttpException> {
                runBlocking { client(server.url).listCollections() }
            }

            assertEquals(status, error.statusCode)
            assertRefused(error.message, status, target)
            assertNothingReceived(target, "$status")
            assertEquals(1, server.hits("/api/collections"), "$status retried")
        }
    }

    @Test
    fun `the never policy follows nothing`() {
        val server = redirectingData(307, "/moved")
        val sdk = EkoDBClient.builder()
            .baseUrl(server.url)
            .apiKey(API_KEY)
            .redirectPolicy(RedirectPolicy.NEVER)
            .build()

        val messages = listOf(
            failure { sdk.listCollections() },
            failure { sdk.subscribeSSE("things").toList() },
        )

        messages.forEach {
            assertNames(it, 307, "${server.url}/moved")
            assertTrue("the redirect policy follows no redirect" in it, "the refusal does not say why")
        }
        assertEquals(0, server.hits("/moved"))
    }

    @Test
    fun `a redirect loop stops after ten`() {
        val server = redirectingData(307, "/api/collections")

        val message = failure { client(server.url).listCollections() }

        assertTrue("too many redirects" in message, "the refusal does not say the limit was reached")
        assertEquals(11, server.hits("/api/collections"))
    }

    @Test
    fun `a target that cannot be read is not quoted`() {
        // The user information of this address must not reach the message.
        val server = redirectingData(307, "http://someone:hunter2@[::1")

        val message = failure { client(server.url).listCollections() }

        assertTrue("an unreadable address" in message, "the refusal does not say the address cannot be read")
        assertTrue("the server named an address that cannot be read" in message, "the refusal gives another reason")
        assertNoLeak(message)
    }

    @Test
    fun `an admin refusal does not name the key in the path`() {
        val target = other()
        val server = redirectingData(307, "${target.url}/api/auth/keys/a-key-to-revoke")

        val message = failure { EkoDBAdminClient(server.url, API_KEY).revokeApiKey("a-key-to-revoke") }

        assertTrue("307" in message, "the refusal does not name the status")
        assertFalse("a-key-to-revoke" in message, "the refusal leaked the key")
        assertNothingReceived(target, "revoke")
    }

    /**
     * A client whose data request to [base] is redirected to [location], answered
     * there with a collection list, and the URLs the engine was asked for.
     */
    private fun movedBy(base: String, location: String): Pair<EkoDBClient, List<String>> {
        val asked = CopyOnWriteArrayList<String>()
        val json = headersOf(HttpHeaders.ContentType, "application/json")
        val engine = MockEngine { request ->
            asked.add(request.url.toString())
            when (request.url.encodedPath) {
                "/api/auth/token" -> respond(token.body, headers = json)
                "/moved" -> respond("""{"collections":["things"]}""", headers = json)
                else -> respond("", HttpStatusCode.TemporaryRedirect, headersOf(HttpHeaders.Location, location))
            }
        }
        val http = HttpClient(engine) { install(ContentNegotiation) { json() } }
        return EkoDBClient.builder().baseUrl(base).apiKey(API_KEY).httpClient(http).build() to asked
    }

    @Test
    fun `another spelling of the origin is followed`() = runBlocking<Unit> {
        for ((base, location) in listOf(
            "http://db.example" to "http://db.example:80/moved",
            "https://db.example:443" to "https://db.example/moved",
            "https://db.example" to "https://DB.Example:443/moved",
            "https://db.example" to "HTTPS://db.example/moved",
            "http://[::1]" to "http://[::1]:80/moved",
            "http://[::1]:8080" to "http://[::1]:8080/moved",
            "https://[2001:db8::a]" to "https://[2001:DB8::A]:443/moved",
        )) {
            val (sdk, asked) = movedBy(base, location)

            assertEquals(listOf("things"), sdk.listCollections(), "$base to $location")
            assertEquals(3, asked.size, "$base to $location")
        }
    }

    @Test
    fun `another origin is refused, a change of scheme included`() {
        for ((base, location) in listOf(
            "http://db.example" to "https://db.example/moved",
            "https://db.example" to "http://db.example/moved",
            "https://db.example:8443" to "http://db.example:8443/moved",
            "http://db.example" to "http://db.example:443/moved",
            "https://db.example" to "https://db.example:8443/moved",
            "http://[::1]:8080" to "http://[::2]:8080/moved",
            "https://db.example" to "https://a.db.example/moved",
        )) {
            val (sdk, asked) = movedBy(base, location)

            val message = failure { sdk.listCollections() }

            assertNames(message, 307, location)
            assertEquals(2, asked.size, "$base to $location was followed")
        }
    }
}
