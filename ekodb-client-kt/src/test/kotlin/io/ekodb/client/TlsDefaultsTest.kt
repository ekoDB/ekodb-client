package io.ekodb.client

import io.ekodb.client.admin.EkoDBAdminClient
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import java.io.DataInputStream
import java.io.File
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.nio.file.Files
import java.security.KeyStore
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException
import javax.net.ssl.KeyManagerFactory
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLHandshakeException
import javax.net.ssl.SSLSocket
import kotlin.concurrent.thread
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

private const val API_KEY = "mock-api-key"
private const val TLS_1_3 = 0x0304
private const val TLS_1_2 = 0x0303
private const val SUPPORTED_VERSIONS = 43

/**
 * The default engine's TLS handshake, observed from a loopback peer (#467). Which key exchange groups
 * it offers is the running JDK's choice, so they are not asserted; that it offers TLS 1.3, which the
 * hybrid groups require, and that it verifies certificates, are.
 */
class TlsDefaultsTest {
    /** The calls that open each of the SDK's own connections. */
    private val connections: List<Pair<String, suspend (Int) -> Unit>> =
        listOf(
            "data client" to { port ->
                client("https://localhost:$port").use { it.findById("fixture", "record") }
            },
            "admin client" to { port ->
                EkoDBAdminClient("https://localhost:$port", API_KEY, timeoutSeconds = 5).use { it.listApiKeys() }
            },
            "WebSocket" to { port ->
                val sdk =
                    EkoDBClient.builder().baseUrl("https://localhost:$port").tokenSource { "synthetic-token" }
                        .maxRetries(1).timeout(5).build()
                sdk.use {
                    val socket = it.websocket("wss://localhost:$port")
                    try {
                        socket.connect()
                    } finally {
                        socket.close()
                    }
                }
            },
        )

    private fun client(baseUrl: String) =
        EkoDBClient.builder().baseUrl(baseUrl).apiKey(API_KEY).maxRetries(1).timeout(5).build()

    private inline fun <T> EkoDBClient.use(work: (EkoDBClient) -> T): T =
        try {
            work(this)
        } finally {
            close()
        }

    /** Accept one connection, run [handle] on it, and make [call] against the port. */
    private fun <T> observe(
        listener: ServerSocket,
        call: suspend (Int) -> Unit,
        handle: (Socket) -> T,
    ): Pair<T, Throwable?> {
        listener.use {
            val result = CompletableFuture<T>()
            thread(isDaemon = true) {
                try {
                    listener.accept().use { socket ->
                        socket.soTimeout = 10_000
                        result.complete(handle(socket))
                    }
                } catch (error: Throwable) {
                    result.completeExceptionally(error)
                }
            }
            val failure =
                runBlocking {
                    runCatching { withTimeout(15_000) { call(listener.localPort) } }.exceptionOrNull()
                }
            val observed =
                try {
                    result.get(15, TimeUnit.SECONDS)
                } catch (_: TimeoutException) {
                    throw AssertionError("the peer saw no complete handshake; the call ended with $failure")
                }
            return observed to failure
        }
    }

    /** The versions a ClientHello offers in its supported_versions extension; empty when it has none. */
    private fun offeredVersions(socket: Socket): List<Int> {
        val input = DataInputStream(socket.getInputStream())
        check(input.readUnsignedByte() == 22) { "not a TLS handshake record" }
        input.readUnsignedShort()
        val record = ByteArray(input.readUnsignedShort()).also { input.readFully(it) }

        fun number(
            at: Int,
            size: Int,
        ) = (at until at + size).fold(0) { value, i -> (value shl 8) or (record[i].toInt() and 255) }
        check(number(0, 1) == 1) { "not a ClientHello" }
        var at = 4 + 2 + 32 // handshake header, version, random
        at += 1 + number(at, 1) // session id
        at += 2 + number(at, 2) // cipher suites
        at += 1 + number(at, 1) // compression methods
        val end = at + 2 + number(at, 2)
        at += 2
        while (at < end) {
            val length = number(at + 2, 2)
            if (number(at, 2) == SUPPORTED_VERSIONS) {
                return (at + 5 until at + 4 + length step 2).map { number(it, 2) }
            }
            at += 4 + length
        }
        return emptyList()
    }

    @Test
    fun `every default connection offers TLS 1_3 and keeps TLS 1_2`() {
        for ((name, call) in connections) {
            val listener = ServerSocket(0, 1, InetAddress.getByName("localhost"))
            val (versions, failure) = observe(listener, call, ::offeredVersions)
            assertTrue(TLS_1_3 in versions, "$name offered $versions")
            assertTrue(TLS_1_2 in versions, "$name offered $versions")
            assertNotNull(failure, "$name: the peer closed, so the call must fail")
        }
    }

    /** A server context with a certificate generated for this run, which no trust store holds. */
    private fun untrustedContext(): SSLContext {
        val directory = Files.createTempDirectory("ekodb-tls").toFile()
        try {
            val store = File(directory, "server.p12")
            val password = "synthetic-password"
            val keytool = File(System.getProperty("java.home"), "bin/keytool").path
            val process =
                ProcessBuilder(
                    keytool, "-genkeypair", "-keyalg", "EC", "-groupname", "secp256r1",
                    "-alias", "server", "-dname", "CN=localhost", "-ext", "SAN=dns:localhost",
                    "-validity", "1", "-storetype", "PKCS12", "-keystore", store.path,
                    "-storepass", password, "-keypass", password,
                ).redirectErrorStream(true).start()
            val output = process.inputStream.bufferedReader().readText()
            check(process.waitFor() == 0) { "keytool failed: $output" }
            val keys = KeyStore.getInstance("PKCS12")
            store.inputStream().use { keys.load(it, password.toCharArray()) }
            val managers = KeyManagerFactory.getInstance(KeyManagerFactory.getDefaultAlgorithm())
            managers.init(keys, password.toCharArray())
            return SSLContext.getInstance("TLS").apply { init(managers.keyManagers, null, null) }
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun `every default connection refuses an untrusted certificate`() {
        val context = untrustedContext()
        for ((name, call) in connections) {
            val listener = context.serverSocketFactory.createServerSocket(0, 1, InetAddress.getByName("localhost"))
            val (refused, failure) =
                observe(listener, call) { socket ->
                    runCatching {
                        (socket as SSLSocket).startHandshake()
                        // Under TLS 1.3 the client's alert can follow the server's side of the handshake.
                        check(socket.getInputStream().read() >= 0) { "closed" }
                    }.exceptionOrNull()
                }
            assertNotNull(refused, "$name completed a handshake")
            val causes = generateSequence(failure) { it.cause }.toList()
            if (name == "admin client") {
                // An admin failure carries no cause.
                assertEquals("Admin request failed", failure?.message, name)
            } else {
                // The refusal the caller sees: the JDK found no path to a trusted root.
                assertTrue(causes.any { it is SSLHandshakeException }, "$name: $causes")
                assertTrue(causes.any { "PKIX path building failed" in it.message.orEmpty() }, "$name: $causes")
            }
        }
    }
}
