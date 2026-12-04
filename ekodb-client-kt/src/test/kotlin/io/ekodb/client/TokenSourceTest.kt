package io.ekodb.client

import com.sun.net.httpserver.HttpServer
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.security.MessageDigest
import java.util.Base64
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger
import kotlin.concurrent.thread
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

private const val EXCHANGE = "/api/auth/token"
private const val COLLECTIONS = "/api/collections"
private const val NO_COLLECTIONS = """{"collections":[]}"""
private const val STREAM = "data: {\"token\": \"Hel\"}\n\ndata: {\"token\": \"lo\"}\n\n"

/**
 * A client that takes its tokens from a caller's source, not an API key.
 *
 * Every test goes through the client's real HTTP and WebSocket boundary: a
 * server on an ephemeral port records the path and the `Authorization` header
 * of each request it receives, and answers as the test says.
 */
class TokenSourceTest {
    private data class Seen(val path: String, val authorization: String?)

    private class Server(val server: HttpServer, val seen: CopyOnWriteArrayList<Seen>) {
        val url = "http://127.0.0.1:${server.address.port}"

        fun sent() = seen.map { it.authorization }
    }

    /** A token source that hands out [answers] in order and counts its calls. */
    private class Source(private vararg val answers: Any) {
        val asked = AtomicInteger()

        val ask: TokenSource = {
            when (val answer = answers[minOf(asked.incrementAndGet(), answers.size) - 1]) {
                is Exception -> throw answer
                else -> answer as String
            }
        }
    }

    private val servers = mutableListOf<HttpServer>()
    private val listeners = mutableListOf<ServerSocket>()
    private val clients = mutableListOf<EkoDBClient>()

    @AfterTest
    fun stop() {
        clients.forEach { it.close() }
        servers.forEach { it.stop(0) }
        listeners.forEach { it.close() }
    }

    /** A token shaped like a JWT whose `exp` is [expiresIn] seconds away. */
    private fun jwt(label: String, expiresIn: Long = 3600): String {
        val claims = """{"exp":${System.currentTimeMillis() / 1000 + expiresIn},"label":"$label"}"""
        val body = Base64.getUrlEncoder().withoutPadding().encodeToString(claims.toByteArray())
        return "header.$body.signature-$label"
    }

    private fun bearer(token: String) = "Bearer $token"

    /** Serve [answer]: the status and body for each request, by its path and `Authorization` header. */
    private fun serve(answer: (Seen) -> Pair<Int, String>): Server {
        val seen = CopyOnWriteArrayList<Seen>()
        val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/") { exchange ->
            exchange.requestBody.readBytes()
            val request = Seen(exchange.requestURI.path, exchange.requestHeaders.getFirst("Authorization"))
            seen.add(request)
            val (status, body) = answer(request)
            val kind = if (body == STREAM) "text/event-stream" else "application/json"
            exchange.responseHeaders.add("Content-Type", kind)
            val bytes = body.toByteArray()
            exchange.sendResponseHeaders(status, if (bytes.isEmpty()) -1 else bytes.size.toLong())
            if (bytes.isNotEmpty()) exchange.responseBody.write(bytes)
            exchange.close()
        }
        server.start()
        servers.add(server)
        return Server(server, seen)
    }

    /** Answer 200 to a request carrying one of [tokens], and 401 to any other. */
    private fun accepting(vararg tokens: String, body: String = NO_COLLECTIONS): (Seen) -> Pair<Int, String> {
        val accepted = tokens.map(::bearer).toSet()
        return { request -> if (request.authorization in accepted) 200 to body else 401 to "" }
    }

    private fun client(url: String, source: Source): EkoDBClient =
        EkoDBClient.builder().baseUrl(url).tokenSource(source.ask).build().also(clients::add)

    @Test
    fun `the source's token is sent and the exchange is never requested`() = runBlocking<Unit> {
        val token = jwt("only")
        val source = Source(token)
        val server = serve(accepting(token))
        val sdk = client(server.url, source)

        assertEquals(emptyList(), sdk.listCollections())
        assertEquals(emptyList(), sdk.listCollections())

        assertEquals(List(2) { Seen(COLLECTIONS, bearer(token)) }, server.seen.toList())
        assertFalse(server.seen.any { it.path == EXCHANGE })
        // One token serves both requests.
        assertEquals(1, source.asked.get())
        assertEquals(token, sdk.getCachedToken())
    }

    @Test
    fun `a 401 asks the source once and sends the request once more`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val source = Source(first, second)
        val server = serve(accepting(second))

        assertEquals(emptyList(), client(server.url, source).listCollections())

        assertEquals(listOf(bearer(first), bearer(second)), server.sent())
        assertEquals(2, source.asked.get())
    }

    @Test
    fun `a second 401 is thrown after exactly two sends`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val source = Source(first, second, jwt("third"))
        val server = serve(accepting())

        val error = assertFailsWith<EkoDBHttpException> { client(server.url, source).listCollections() }

        assertEquals(401, error.statusCode)
        assertEquals(listOf(bearer(first), bearer(second)), server.sent())
        assertEquals(2, source.asked.get())
        assertFalse(error.toString().contains(first) || error.toString().contains(second))
    }

    @Test
    fun `requests rejected together share one replacement`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val source = Source(first, second)
        val server = serve(accepting(second))
        val sdk = client(server.url, source)
        // Every request below starts with the first token already cached.
        sdk.refreshToken()

        List(8) { async { sdk.listCollections() } }.awaitAll()

        assertEquals(8, server.sent().count { it == bearer(first) })
        assertEquals(8, server.sent().count { it == bearer(second) })
        // The first ask, and one replacement for all eight.
        assertEquals(2, source.asked.get())
    }

    @Test
    fun `a source that repeats a rejected token is asked once by each rejected request`() = runBlocking<Unit> {
        val only = jwt("only")
        val source = Source(only)
        val server = serve(accepting())
        val sdk = client(server.url, source)
        sdk.refreshToken()

        val results = List(8) { async { runCatching { sdk.listCollections() } } }.awaitAll()

        assertTrue(results.all { it.isFailure })
        // The cached token never differs from the rejected one, so no request can
        // take a replacement from the cache: each asks once and is sent once more.
        assertEquals(16, server.sent().count { it == bearer(only) })
        assertEquals(9, source.asked.get())
    }

    @Test
    fun `callers that find no token together share one call to the source`() = runBlocking<Unit> {
        val only = jwt("only")
        val asked = AtomicInteger()
        val server = serve(accepting(only))
        val sdk = EkoDBClient.builder().baseUrl(server.url).tokenSource {
            asked.incrementAndGet()
            // Slow enough that every caller below is waiting when it answers.
            delay(100)
            only
        }.build().also(clients::add)

        List(8) { async { sdk.listCollections() } }.awaitAll()

        assertEquals(8, server.sent().count { it == bearer(only) })
        assertEquals(1, asked.get())
    }

    @Test
    fun `an expiring token is replaced before the next request`() = runBlocking<Unit> {
        // Thirty seconds left is inside the 60-second margin.
        val (expiring, renewed) = jwt("expiring", expiresIn = 30) to jwt("renewed")
        val source = Source(expiring, renewed)
        val server = serve(accepting(expiring, renewed))
        val sdk = client(server.url, source)

        sdk.listCollections()
        sdk.listCollections()

        assertEquals(listOf(bearer(expiring), bearer(renewed)), server.sent())
        assertEquals(2, source.asked.get())
    }

    @Test
    fun `a token with no expiry claim is kept`() = runBlocking<Unit> {
        val source = Source("opaque-token")
        val server = serve(accepting("opaque-token"))
        val sdk = client(server.url, source)

        sdk.listCollections()
        sdk.listCollections()

        assertEquals(1, source.asked.get())
    }

    @Test
    fun `a source that gives no token fails the call once and sends nothing`() = runBlocking<Unit> {
        val failing = mapOf(
            "throws" to (IllegalStateException("the issuer is down") to "Token source failed: the issuer is down"),
            "is empty" to ("" to "Token source returned an empty token"),
            "is blank" to ("   " to "Token source returned an empty token"),
        )
        for ((case, expected) in failing) {
            val (answer, message) = expected
            val source = Source(answer)
            val server = serve(accepting())

            val error = assertFailsWith<TokenSourceException>(case) { client(server.url, source).listCollections() }

            assertEquals(message, error.message, case)
            assertTrue(server.seen.isEmpty(), case)
            // Not retried: the source is asked once, whatever maxRetries says.
            assertEquals(1, source.asked.get(), case)
        }
    }

    @Test
    fun `a source that fails after a 401 fails the call`() = runBlocking<Unit> {
        val first = jwt("first")
        val source = Source(first, IllegalStateException("the issuer is down"))
        val server = serve(accepting())
        val sdk = client(server.url, source)

        val error = assertFailsWith<TokenSourceException> { sdk.listCollections() }

        assertEquals("Token source failed: the issuer is down", error.message)
        assertFalse(error.toString().contains(first))
        // The rejected token is sent once and is not kept.
        assertEquals(listOf(bearer(first)), server.sent())
        assertNull(sdk.getCachedToken())
    }

    @Test
    fun `a client takes exactly one credential`() {
        val source = Source(jwt("unused"))
        val builder = { EkoDBClient.builder().baseUrl("http://127.0.0.1:1") }

        assertEquals(
            "API key and token source are both set: configure exactly one",
            assertFailsWith<IllegalArgumentException> { builder().apiKey("key").tokenSource(source.ask).build() }.message,
        )
        assertEquals(
            "API key or token source is required",
            assertFailsWith<IllegalArgumentException> { builder().build() }.message,
        )
        assertEquals(
            "API key or token source is required",
            assertFailsWith<IllegalArgumentException> { builder().apiKey("").build() }.message,
        )
        // Either one alone is accepted.
        builder().apiKey("key").build().close()
        builder().tokenSource(source.ask).build().close()
    }

    @Test
    fun `streams open with the source's token and retry a 401 once`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val server = serve(accepting(second, body = STREAM))
        val progress = mutableListOf<String>()
        val opens = listOf<Pair<String, suspend (EkoDBClient) -> Unit>>(
            "/api/chat/complete/stream" to { sdk ->
                assertEquals("Hello", sdk.rawCompletionStream("system", "hi")["content"]?.jsonPrimitive?.content)
            },
            "/api/chat/complete/stream" to { sdk ->
                val reply = sdk.rawCompletionStreamWithProgress("system", "hi") { progress.add(it) }
                assertEquals("Hello", reply["content"]?.jsonPrimitive?.content)
            },
            "/api/chat/chat/messages/stream" to { sdk ->
                sdk.chatMessageStream("chat", buildJsonObject { put("message", "hi") }).toList()
            },
            "/api/subscribe/things" to { sdk -> sdk.subscribeSSE("things").toList() },
        )

        for ((_, open) in opens) {
            val source = Source(first, second)
            open(client(server.url, source))
            assertEquals(2, source.asked.get())
        }

        assertEquals(listOf("Hel", "lo"), progress)
        assertEquals(
            opens.flatMap { (path, _) -> listOf(Seen(path, bearer(first)), Seen(path, bearer(second))) },
            server.seen.toList(),
        )
    }

    @Test
    fun `a subscription rejected twice is refused after exactly two sends`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val source = Source(first, second, jwt("third"))
        val server = serve(accepting())

        val error = assertFailsWith<RuntimeException> { client(server.url, source).subscribeSSE("things").toList() }

        assertTrue(error.message.orEmpty().startsWith("SSE subscribe failed (401"), error.message)
        assertEquals(listOf(bearer(first), bearer(second)), server.sent())
        assertEquals(2, source.asked.get())
    }

    /**
     * A listener that reads WebSocket upgrade requests, recording each one's
     * `Authorization` header. It answers 401 unless the header is one of
     * [accepted], and then completes the upgrade and holds the connection open.
     */
    private fun upgrades(vararg accepted: String): Pair<String, CopyOnWriteArrayList<String?>> {
        val seen = CopyOnWriteArrayList<String?>()
        val listener = ServerSocket(0).also(listeners::add)
        thread(isDaemon = true) {
            while (!listener.isClosed) {
                val socket = runCatching { listener.accept() }.getOrNull() ?: break
                thread(isDaemon = true) {
                    socket.use {
                        val reader = socket.getInputStream().bufferedReader()
                        val head = generateSequence { reader.readLine() }.takeWhile { it.isNotEmpty() }.toList()
                        val value = { name: String ->
                            head.firstOrNull { it.startsWith("$name:", ignoreCase = true) }?.substringAfter(':')?.trim()
                        }
                        val authorization = value("Authorization")
                        seen.add(authorization)
                        val output = socket.getOutputStream()
                        if (authorization !in accepted.map(::bearer)) {
                            output.write("HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".toByteArray())
                            output.flush()
                            return@use
                        }
                        val accept = Base64.getEncoder().encodeToString(
                            MessageDigest.getInstance("SHA-1")
                                .digest("${value("Sec-WebSocket-Key")}258EAFA5-E914-47DA-95CA-C5AB0DC85B11".toByteArray()),
                        )
                        output.write(
                            (
                                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n" +
                                    "Connection: Upgrade\r\nSec-WebSocket-Accept: $accept\r\n\r\n"
                            ).toByteArray(),
                        )
                        output.flush()
                        // Held open until the client closes the connection.
                        runCatching { while (reader.read() >= 0) continue }
                    }
                }
            }
        }
        return "ws://127.0.0.1:${listener.localPort}" to seen
    }

    @Test
    fun `a WebSocket upgrade carries the source's token`() = runBlocking<Unit> {
        val token = jwt("only")
        val source = Source(token)
        val server = serve(accepting())
        val (wsUrl, seen) = upgrades(token)

        withTimeout(15_000) {
            val socket = client(server.url, source).websocket(wsUrl)
            socket.connect()
            socket.close()
        }

        assertEquals(listOf<String?>(bearer(token)), seen.toList())
        assertEquals(1, source.asked.get())
        // Nothing was exchanged or sent over HTTP to connect.
        assertTrue(server.seen.isEmpty())
    }

    @Test
    fun `a refused upgrade asks the source once and connects`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val source = Source(first, second)
        val server = serve(accepting())
        val (wsUrl, seen) = upgrades(second)

        withTimeout(15_000) {
            val socket = client(server.url, source).websocket(wsUrl)
            socket.connect()
            socket.close()
        }

        assertEquals(listOf<String?>(bearer(first), bearer(second)), seen.toList())
        assertEquals(2, source.asked.get())
    }

    @Test
    fun `an upgrade refused twice fails after exactly two attempts`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val source = Source(first, second, jwt("third"))
        val server = serve(accepting())
        val (wsUrl, seen) = upgrades()

        val error = assertFailsWith<Exception> {
            withTimeout(15_000) { client(server.url, source).websocket(wsUrl).connect() }
        }

        assertEquals(listOf<String?>(bearer(first), bearer(second)), seen.toList())
        assertEquals(2, source.asked.get())
        assertFalse(error.toString().contains(first) || error.toString().contains(second))
    }

    @Test
    fun `connecting again asks the source again`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val source = Source(first, second)
        val server = serve(accepting())
        val (wsUrl, seen) = upgrades(first, second)
        val sdk = client(server.url, source)

        withTimeout(15_000) {
            val socket = sdk.websocket(wsUrl)
            socket.connect()
            // The source renews the token; the next connect must carry the new one.
            sdk.clearTokenCache()
            socket.connect()
            socket.close()
        }

        assertEquals(listOf<String?>(bearer(first), bearer(second)), seen.toList())
    }

    @Test
    fun `an API key client still exchanges its key and keeps its WebSocket token`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val exchanges = AtomicInteger()
        val server = serve { request ->
            when {
                request.path == EXCHANGE ->
                    200 to """{"token":"${if (exchanges.incrementAndGet() == 1) first else second}"}"""
                else -> 200 to NO_COLLECTIONS
            }
        }
        val (wsUrl, seen) = upgrades(first)
        val sdk = EkoDBClient.builder().baseUrl(server.url).apiKey("an-api-key").build().also(clients::add)

        withTimeout(15_000) {
            val socket = sdk.websocket(wsUrl)
            socket.connect()
            sdk.refreshToken()
            socket.connect()
            socket.close()
        }

        assertEquals(Seen(EXCHANGE, null), server.seen.first())
        // The token the connection was created with, at both connects.
        assertEquals(listOf<String?>(bearer(first), bearer(first)), seen.toList())
    }

    @Test
    fun `an API key client still does not send a refused upgrade again`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val exchanges = AtomicInteger()
        val server = serve { request ->
            when {
                request.path == EXCHANGE ->
                    200 to """{"token":"${if (exchanges.incrementAndGet() == 1) first else second}"}"""
                else -> 200 to NO_COLLECTIONS
            }
        }
        // An upgrade with a second exchange's token would be accepted, and is never sent.
        val (wsUrl, seen) = upgrades(second)
        val sdk = EkoDBClient.builder().baseUrl(server.url).apiKey("an-api-key").build().also(clients::add)

        assertFailsWith<Exception> {
            withTimeout(15_000) { sdk.websocket(wsUrl).connect() }
        }

        assertEquals(listOf<String?>(bearer(first)), seen.toList())
        assertEquals(1, exchanges.get())
    }

    @Test
    fun `an API key client still gets a 401 to a stream open back at once`() = runBlocking<Unit> {
        val (first, second) = jwt("first") to jwt("second")
        val exchanges = AtomicInteger()
        // A second exchange would be accepted, and is never made.
        val server = serve { request ->
            when {
                request.path == EXCHANGE ->
                    200 to """{"token":"${if (exchanges.incrementAndGet() == 1) first else second}"}"""
                request.authorization == bearer(second) -> 200 to STREAM
                else -> 401 to ""
            }
        }
        val sdk = EkoDBClient.builder().baseUrl(server.url).apiKey("an-api-key").build().also(clients::add)
        // A chat stream reports a refused open as its one event; the others throw.
        val chat = sdk.chatMessageStream("chat", buildJsonObject { put("message", "hi") }).toList()
        val failures = listOf(
            assertFailsWith<Exception> { sdk.rawCompletionStream("system", "hi") }.message,
            assertFailsWith<Exception> { sdk.rawCompletionStreamWithProgress("system", "hi") { } }.message,
            (chat.single() as ChatStreamEvent.Error).error,
            assertFailsWith<Exception> { sdk.subscribeSSE("things").toList() }.message,
        )

        for (failure in failures) assertTrue(failure.orEmpty().contains("401"), failure)
        assertEquals(1, exchanges.get())
        assertEquals(listOf<String?>(null) + List(failures.size) { bearer(first) }, server.sent())
    }
}
