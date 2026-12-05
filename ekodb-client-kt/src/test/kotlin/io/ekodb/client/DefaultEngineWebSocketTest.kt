package io.ekodb.client

import io.ktor.client.HttpClient
import io.ktor.client.engine.cio.CIO
import io.ktor.client.plugins.websocket.WebSocketException
import io.ktor.client.plugins.websocket.WebSockets
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.io.DataInputStream
import java.io.OutputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.security.MessageDigest
import java.util.Base64
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.concurrent.thread
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFails
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue

private const val TOKEN = "synthetic-token"
private const val TEXT = 1
private const val CONTINUATION = 0
private const val FIN = 0x80

/** WebSocket behaviour through the default engine and a supplied one, against a loopback peer (#467). */
class DefaultEngineWebSocketTest {
    private fun peer(handle: (Socket) -> Unit): ServerSocket {
        val listener = ServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))
        thread(isDaemon = true) {
            runCatching {
                listener.accept().use { socket ->
                    socket.soTimeout = 10_000
                    handle(socket)
                }
            }
        }
        return listener
    }

    /** The request head, read a byte at a time so that no frame behind it is consumed. */
    private fun head(socket: Socket): List<String> {
        val text = StringBuilder()
        val input = socket.getInputStream()
        while (!text.endsWith("\r\n\r\n")) {
            val next = input.read()
            check(next >= 0) { "closed during the request head" }
            text.append(next.toChar())
        }
        return text.trim().lines()
    }

    private fun accept(socket: Socket) {
        val key =
            head(socket).first { it.startsWith("Sec-WebSocket-Key:", ignoreCase = true) }
                .substringAfter(':').trim()
        val accept =
            Base64.getEncoder().encodeToString(
                MessageDigest.getInstance("SHA-1")
                    .digest("${key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11".toByteArray()),
            )
        socket.getOutputStream().apply {
            write(
                (
                    "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n" +
                        "Connection: Upgrade\r\nSec-WebSocket-Accept: $accept\r\n\r\n"
                ).toByteArray(),
            )
            flush()
        }
    }

    /** The next masked text frame a client sent; these requests each fit in one. */
    private fun read(socket: Socket): String {
        val input = DataInputStream(socket.getInputStream())
        check(input.readUnsignedByte() == (FIN or TEXT)) { "expected one whole text frame" }
        var length = input.readUnsignedByte() and 127
        if (length == 126) length = input.readUnsignedShort()
        val mask = ByteArray(4).also { input.readFully(it) }
        val body = ByteArray(length).also { input.readFully(it) }
        return String(ByteArray(length) { (body[it].toInt() xor mask[it % 4].toInt()).toByte() })
    }

    private fun OutputStream.frame(
        first: Int,
        body: ByteArray,
    ) {
        write(first)
        // The length in its shortest form: the JDK refuses a longer one.
        val (marker, bytes) =
            when {
                body.size < 126 -> body.size to 0
                body.size < 65_536 -> 126 to 2
                else -> 127 to 8
            }
        write(marker)
        for (shift in (bytes - 1) * 8 downTo 0 step 8) write((body.size.toLong() shr shift).toInt() and 255)
        write(body)
        flush()
    }

    private fun supplied() = HttpClient(CIO) { install(WebSockets) }

    @Test
    fun `an upgrade refused with another status fails the same way on either engine`() {
        for (own in listOf(null, supplied())) {
            peer { socket ->
                head(socket)
                socket.getOutputStream()
                    .write("HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".toByteArray())
            }.use { listener ->
                val builder =
                    EkoDBClient.builder().baseUrl("http://127.0.0.1:${listener.localPort}").tokenSource { TOKEN }
                own?.let { builder.httpClient(it) }
                val sdk = builder.build()
                try {
                    val error =
                        assertFailsWith<WebSocketException> {
                            runBlocking {
                                withTimeout(15_000) {
                                    sdk.websocket("ws://127.0.0.1:${listener.localPort}").connect()
                                }
                            }
                        }
                    assertTrue("403" in error.message.orEmpty(), "supplied=${own != null}: $error")
                } finally {
                    sdk.close()
                    own?.close()
                }
            }
        }
    }

    @Test
    fun `a dropped connection fails the pending call and escapes no exception`() {
        for (own in listOf(null, supplied())) {
            val escaped = CopyOnWriteArrayList<Throwable>()
            val previous = Thread.getDefaultUncaughtExceptionHandler()
            Thread.setDefaultUncaughtExceptionHandler { _, error -> escaped.add(error) }
            try {
                peer { socket ->
                    accept(socket)
                    read(socket) // Hello
                    socket.getOutputStream()
                        .frame(FIN or TEXT, """{"type":"Welcome","payload":{"format":"json"}}""".toByteArray())
                    read(socket) // the request, then the peer is gone
                    socket.setSoLinger(true, 0)
                }.use { listener ->
                    val builder =
                        EkoDBClient.builder().baseUrl("http://127.0.0.1:${listener.localPort}").tokenSource { TOKEN }
                    own?.let { builder.httpClient(it) }
                    val sdk = builder.build()
                    try {
                        runBlocking {
                            withTimeout(15_000) {
                                val socket = sdk.websocket("ws://127.0.0.1:${listener.localPort}")
                                socket.connect()
                                val error = assertFails { socket.findAll("fixture") }
                                assertEquals("WebSocket connection closed", error.message, "supplied=${own != null}")
                                socket.close()
                            }
                        }
                    } finally {
                        sdk.close()
                        own?.close()
                    }
                }
                // The dispatcher ends on its own thread, after the call it failed.
                Thread.sleep(500)
                assertEquals(emptyList<Throwable>(), escaped.toList(), "supplied=${own != null}")
            } finally {
                Thread.setDefaultUncaughtExceptionHandler(previous)
            }
        }
    }

    @Test
    fun `a large multibyte message sent in fragments arrives whole`() {
        // Two, three and four byte characters, far larger than any one read.
        val value = "é€😀".repeat(60_000)
        peer { socket ->
            accept(socket)
            val output = socket.getOutputStream()
            read(socket) // Hello
            output.frame(FIN or TEXT, """{"type":"Welcome","payload":{"format":"json"}}""".toByteArray())
            val id = Json.parseToJsonElement(read(socket)).jsonObject.getValue("messageId").jsonPrimitive.content
            val answer = """{"type":"Success","payload":{"message_id":"$id","value":"$value"}}""".toByteArray()
            // Split inside a character, as a peer may.
            val split = answer.size / 2 + 1
            output.frame(TEXT, answer.copyOfRange(0, split))
            output.frame(FIN or CONTINUATION, answer.copyOfRange(split, answer.size))
            while (socket.getInputStream().read() >= 0) continue
        }.use { listener ->
            val sdk =
                EkoDBClient.builder().baseUrl("http://127.0.0.1:${listener.localPort}").tokenSource { TOKEN }.build()
            try {
                runBlocking {
                    withTimeout(15_000) {
                        val socket = sdk.websocket("ws://127.0.0.1:${listener.localPort}")
                        socket.connect()
                        try {
                            assertEquals(value, socket.findAll("fixture").getValue("value").jsonPrimitive.content)
                        } finally {
                            socket.close()
                        }
                    }
                }
            } finally {
                sdk.close()
            }
        }
    }
}
