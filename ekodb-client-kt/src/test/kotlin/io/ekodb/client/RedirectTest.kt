package io.ekodb.client

import com.sun.net.httpserver.HttpServer
import io.ekodb.client.admin.CreateApiKeyRequest
import io.ekodb.client.admin.EkoDBAdminClient
import io.ekodb.client.admin.PatchApiKeyKvPermissionsRequest
import io.ekodb.client.admin.UpdateApiKeyKvPermissionsRequest
import io.ekodb.client.types.Query
import io.ekodb.client.types.Record
import io.ktor.client.HttpClient
import io.ktor.client.engine.cio.CIO
import io.ktor.client.plugins.HttpRedirect
import io.ktor.client.plugins.HttpRequestRetry
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.client.plugins.websocket.WebSockets
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.serialization.kotlinx.json.json
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.security.MessageDigest
import java.util.Base64
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.concurrent.thread
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

private const val API_KEY = "mock-api-key"
private const val TOKEN = "mock-bearer-token"
private val STATUSES = listOf(301, 302, 303, 307, 308)

/** Why every redirect is refused. */
private const val REASON =
    "redirects are not followed; use an address the server answers without a redirect"
private const val PERMISSIONS = """{"admin":true,"collections":{},"kv":[]}"""

/** No request follows a redirect: each request path, against local mock servers on ephemeral ports. */
class RedirectTest {
    private data class Reply(
        val status: Int,
        val location: String? = null,
        val body: String = "",
        val retryAfter: String? = null,
    )

    private class Mock(val server: HttpServer, val seen: CopyOnWriteArrayList<String>) {
        val port = server.address.port
        val url = "http://127.0.0.1:$port"

        fun hits(path: String) = seen.count { it == path }
    }

    /** Where a redirect points. */
    private enum class To { SAME_ORIGIN, OTHER_ORIGIN }

    /** Which request of a call is answered with the redirect, and how many requests the server then receives. */
    private enum class At(val requests: Int) {
        TOKEN_EXCHANGE(1),
        REQUEST(2),
        REFRESH(3),
        AFTER_DISCOVERY(3),
        RETRIED(3),
        RESENT(4),
    }

    private class Fixture(val server: Mock, val other: Mock, val target: String)

    /** One request path of the admin client: which request is redirected, and the call. */
    private class AdminCall(val at: At, val name: String, val work: suspend (EkoDBAdminClient) -> Unit)

    private val servers = mutableListOf<HttpServer>()
    private val clients = mutableListOf<HttpClient>()

    @AfterTest
    fun stopServers() {
        servers.forEach { it.stop(0) }
        clients.forEach { it.close() }
    }

    private fun mock(handler: (path: String, earlier: Int) -> Reply): Mock {
        val seen = CopyOnWriteArrayList<String>()
        val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
        val mock = Mock(server, seen)
        server.createContext("/") { exchange ->
            val path = exchange.requestURI.path
            val earlier = mock.hits(path)
            exchange.requestBody.readBytes()
            seen.add(path)
            val reply = handler(path, earlier)
            reply.location?.let { exchange.responseHeaders.add("Location", it) }
            reply.retryAfter?.let { exchange.responseHeaders.add("Retry-After", it) }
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
    private val accepted = Reply(200, body = """{"token":"stolen","collections":[]}""")

    /** A server that redirects the request [at] names, and the server of another origin. */
    private fun redirecting(status: Int, to: To, at: At): Fixture {
        val other = mock { _, _ -> accepted }
        var own = 0
        val server = mock { path, earlier ->
            val port = if (to == To.SAME_ORIGIN) own else other.port
            val moved = Reply(
                status,
                "http://someone:hunter2@127.0.0.1:$port/moved?q=query-secret#fragment-secret",
            )
            val exchange = path == "/api/auth/token"
            when {
                // The target of a redirect accepts whatever reaches it.
                path == "/moved" -> accepted
                at == At.TOKEN_EXCHANGE -> moved
                at == At.REFRESH && !exchange -> Reply(401)
                at == At.REFRESH -> if (earlier == 0) token else moved
                exchange -> token
                at == At.AFTER_DISCOVERY && path == "/api/auth/keys/me/permissions" -> Reply(200, body = PERMISSIONS)
                at == At.RESENT && earlier == 0 -> Reply(401)
                at == At.RETRIED && earlier == 0 -> Reply(429, retryAfter = "0")
                else -> moved
            }
        }
        own = server.port
        return Fixture(server, other, "http://127.0.0.1:${if (to == To.SAME_ORIGIN) server.port else other.port}")
    }

    /**
     * A caller's own client that would do all it can to follow a redirect and to
     * send a failed request again.
     */
    private fun eagerClient() = HttpClient(CIO) {
        followRedirects = true
        install(HttpRedirect) {
            checkHttpMethod = false
            allowHttpsDowngrade = true
        }
        install(HttpRequestRetry) {
            retryIf { _, _ -> false }
            retryOnExceptionIf(3) { _, _ -> true }
            delayMillis { 0 }
        }
        install(ContentNegotiation) { json() }
        install(WebSockets)
    }.also { clients.add(it) }

    private fun client(baseUrl: String, supplied: Boolean = false): EkoDBClient {
        val builder = EkoDBClient.builder().baseUrl(baseUrl).apiKey(API_KEY)
        if (supplied) builder.httpClient(eagerClient())
        return builder.build()
    }

    private fun thrown(work: suspend () -> Unit): Throwable? = runBlocking {
        try {
            withTimeout(15_000) { work() }
            null
        } catch (error: Exception) {
            error
        }
    }

    /** Fails naming the case and what is wrong; the message is not printed. */
    private fun assertRefusal(error: Throwable?, status: Int, target: String, case: String) {
        val message = error?.message.orEmpty()
        assertTrue(
            message == "Refused to follow a redirect (HTTP $status) to $target: $REASON",
            "$case: not the refusal",
        )
        for (secret in listOf("someone", "hunter2", "query-secret", "fragment-secret", API_KEY)) {
            assertFalse(secret in message, "$case: the refusal leaked a secret")
        }
    }

    private fun assertHttpRefusal(error: Throwable?, status: Int, target: String, case: String) {
        assertRefusal(error, status, target, case)
        assertEquals(status, (error as? EkoDBHttpException)?.statusCode, "$case: not an HTTP error with the status")
    }

    private fun assertNotFollowed(fixture: Fixture, at: At, case: String) {
        assertEquals(0, fixture.server.hits("/moved"), "$case: the target was asked")
        assertEquals(0, fixture.other.seen.size, "$case: the other origin was asked")
        assertEquals(at.requests, fixture.server.seen.size, "$case: sent again")
    }

    private fun call(name: String, work: suspend (EkoDBClient) -> Unit) = name to work

    private val body = buildJsonObject { put("kept", "yes") }

    /** One request path of the data client each. */
    private val calls = mapOf(
        call("GET") { it.listCollections() },
        call("POST find") { it.find("things", Query.new()) },
        call("POST insert") { it.insert("things", Record.new().insert("kept", "yes")) },
        call("PUT") { it.update("things", "one", Record.new().insert("kept", "yes")) },
        call("PATCH") { it.toggleForgottenMessage("chat", "message", body) },
        call("DELETE") { it.delete("things", "one") },
        call("chat stream") { it.chatMessageStream("chat", body).toList() },
        call("completion stream") { it.rawCompletionStream("system", "hi") },
        call("completion stream with progress") { it.rawCompletionStreamWithProgress("system", "hi") {} },
        call("SSE") { it.subscribeSSE("things").toList() },
    )

    @Test
    fun `no data request follows a redirect`() {
        for (status in STATUSES) {
            for (to in To.entries) {
                for (supplied in listOf(false, true)) {
                    for ((name, call) in calls) {
                        val case = "$status $to supplied=$supplied $name"
                        val fixture = redirecting(status, to, At.REQUEST)
                        val sdk = client(fixture.server.url, supplied)

                        val error = thrown { call(sdk) }

                        assertHttpRefusal(error, status, "${fixture.target}/moved", case)
                        assertNotFollowed(fixture, At.REQUEST, case)
                    }
                }
            }
        }
    }

    @Test
    fun `no token exchange, resend or retry follows a redirect`() {
        for (status in STATUSES) {
            for (to in To.entries) {
                for (supplied in listOf(false, true)) {
                    for ((at, name) in listOf(
                        At.TOKEN_EXCHANGE to "GET",
                        At.TOKEN_EXCHANGE to "POST insert",
                        At.TOKEN_EXCHANGE to "SSE",
                        At.REFRESH to "GET",
                        At.REFRESH to "POST insert",
                        At.RESENT to "GET",
                        At.RESENT to "POST insert",
                        At.RETRIED to "GET",
                        At.RETRIED to "POST insert",
                    )) {
                        val case = "$status $to supplied=$supplied $at $name"
                        val fixture = redirecting(status, to, at)
                        val sdk = client(fixture.server.url, supplied)

                        val error = thrown { calls.getValue(name)(sdk) }

                        assertHttpRefusal(error, status, "${fixture.target}/moved", case)
                        assertNotFollowed(fixture, at, case)
                    }
                }
            }
        }
    }

    @Test
    fun `no websocket upgrade follows a redirect`() {
        for (status in STATUSES) {
            for (to in To.entries) {
                for (scheme in listOf("ws", "http")) {
                    for (kind in listOf("default", "supplied", "direct")) {
                        val case = "$status $to $scheme $kind"
                        val fixture = redirecting(status, to, if (kind == "direct") At.TOKEN_EXCHANGE else At.REQUEST)
                        val address = fixture.server.url.replace("http", scheme)

                        val error = thrown {
                            val socket = if (kind == "direct") {
                                WebSocketClient(address, TOKEN, eagerClient())
                            } else {
                                client(fixture.server.url, kind == "supplied").websocket(address)
                            }
                            socket.connect()
                        }

                        assertHttpRefusal(error, status, "${fixture.target}/moved", case)
                        // A direct client has its token already: the upgrade is its only request.
                        assertNotFollowed(fixture, if (kind == "direct") At.TOKEN_EXCHANGE else At.REQUEST, case)
                    }
                }
            }
        }
    }

    /** A server that accepts one WebSocket upgrade and one plain request, on an ephemeral port. */
    @Test
    fun `a direct websocket client connects and leaves the caller's client usable`() = runBlocking<Unit> {
        ServerSocket(0).use { listener ->
            val serving = thread {
                repeat(2) {
                    listener.accept().use { socket ->
                        val reader = socket.getInputStream().bufferedReader()
                        val head = generateSequence { reader.readLine() }.takeWhile { it.isNotEmpty() }.toList()
                        val key = head.firstOrNull { it.startsWith("Sec-WebSocket-Key:", ignoreCase = true) }
                            ?.substringAfter(':')?.trim()
                        val output = socket.getOutputStream()
                        if (key != null) {
                            val accept = Base64.getEncoder().encodeToString(
                                MessageDigest.getInstance("SHA-1")
                                    .digest("${key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11".toByteArray()),
                            )
                            output.write(
                                (
                                    "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n" +
                                        "Connection: Upgrade\r\nSec-WebSocket-Accept: $accept\r\n\r\n"
                                ).toByteArray(),
                            )
                            output.flush()
                            // Held open until the client closes the connection.
                            while (reader.read() >= 0) continue
                        } else {
                            output.write("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".toByteArray())
                            output.flush()
                        }
                    }
                }
            }
            val own = eagerClient()
            val socket = WebSocketClient("ws://127.0.0.1:${listener.localPort}", TOKEN, own)

            withTimeout(15_000) {
                socket.connect()
                socket.close()
                assertEquals("ok", own.get("http://127.0.0.1:${listener.localPort}/after").bodyAsText())
            }
            serving.join(5_000)
        }
    }

    @Test
    fun `no health probe follows a redirect`() = runBlocking<Unit> {
        for (status in STATUSES) {
            for (to in To.entries) {
                for (supplied in listOf(false, true)) {
                    val case = "$status $to supplied=$supplied"
                    val fixture = redirecting(status, to, At.TOKEN_EXCHANGE)
                    val sdk = client(fixture.server.url, supplied)

                    val error = thrown { sdk.health() }
                    val snapshot = sdk.healthStatus()

                    assertHttpRefusal(error, status, "${fixture.target}/moved", case)
                    assertFalse(snapshot.reachable, case)
                    assertEquals(0, fixture.server.hits("/moved"), "$case: the target was asked")
                    assertEquals(0, fixture.other.seen.size, "$case: the other origin was asked")
                    // One probe each.
                    assertEquals(2, fixture.server.seen.size, "$case: sent again")
                }
            }
        }
    }

    @Test
    fun `a failed health probe is not a refusal`() = runBlocking<Unit> {
        val server = mock { _, _ -> Reply(500) }
        val sdk = client(server.url)

        assertFalse(sdk.health())
        assertFalse(sdk.healthStatus().reachable)
    }

    @Test
    fun `no admin request follows a redirect`() {
        val grant = UpdateApiKeyKvPermissionsRequest("me", "session:", read = true, write = false)
        val patch = PatchApiKeyKvPermissionsRequest("me", "session:", read = true)
        val adminCalls = listOf(
            AdminCall(At.TOKEN_EXCHANGE, "GET") { it.listApiKeys() },
            AdminCall(At.REFRESH, "GET") { it.listApiKeys() },
            AdminCall(At.REQUEST, "GET") { it.listApiKeys() },
            AdminCall(At.REQUEST, "POST") { it.createApiKey(CreateApiKeyRequest()) },
            AdminCall(At.REQUEST, "DELETE") { it.revokeApiKey("a-key-to-revoke") },
            // The permission route discovery itself.
            AdminCall(At.REQUEST, "discovery") { it.getPermissions() },
            AdminCall(At.AFTER_DISCOVERY, "PUT") { it.putApiKeyKvPermissions(grant) },
            AdminCall(At.AFTER_DISCOVERY, "PATCH") { it.patchApiKeyKvPermissions(patch) },
            AdminCall(At.RESENT, "GET") { it.listApiKeys() },
        )
        for (status in STATUSES) {
            for (to in To.entries) {
                for (supplied in listOf(false, true)) {
                    for (call in adminCalls) {
                        val at = call.at
                        val case = "$status $to supplied=$supplied $at ${call.name}"
                        val fixture = redirecting(status, to, at)
                        val admin = EkoDBAdminClient(
                            fixture.server.url,
                            API_KEY,
                            httpClient = if (supplied) eagerClient() else null,
                        )

                        val error = admin.use { thrown { call.work(it) } }

                        // An admin refusal names the target's origin and no path.
                        assertRefusal(error, status, fixture.target, case)
                        assertTrue(error is IllegalStateException, "$case: not an IllegalStateException")
                        assertNotFollowed(fixture, at, case)
                    }
                }
            }
        }
    }

    @Test
    fun `any 3xx is refused`() {
        for (status in listOf(300, 301, 304, 308)) {
            for (supplied in listOf(false, true)) {
                val server = mock { path, _ -> if (path == "/api/auth/token") token else Reply(status) }
                val sdk = client(server.url, supplied)

                val error = thrown { sdk.listCollections() }

                assertHttpRefusal(error, status, "an unreadable address", "$status supplied=$supplied")
                assertEquals(2, server.seen.size, "$status supplied=$supplied: sent again")
            }
        }
    }

    @Test
    fun `a target that cannot be read is not quoted`() {
        // The user information of this address must not reach the message.
        val server = mock { path, _ ->
            if (path == "/api/auth/token") token else Reply(307, "http://someone:hunter2@[::1")
        }
        val sdk = client(server.url)

        val error = thrown { sdk.listCollections() }

        assertHttpRefusal(error, 307, "an unreadable address", "unreadable")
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
        thrown { sdk.listCollections() }
        val sent = server.seen.size
        assertTrue(sent > 1, "the expired token was not refreshed")
        assertEquals(expired, sdk.getCachedToken())
        assertEquals(sent, server.seen.size, "asked to read the token")

        // refreshToken() clears the cache before it asks.
        thrown { sdk.refreshToken() }
        assertNull(sdk.getCachedToken())
        assertEquals(sent + 1, server.seen.size, "asked after a failed refresh")
    }
}
