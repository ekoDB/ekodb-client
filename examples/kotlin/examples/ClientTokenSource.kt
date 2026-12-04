package io.ekodb.client.examples

import io.ekodb.client.EkoDBClient
import io.github.cdimascio.dotenv.dotenv
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import java.net.URI
import java.net.http.HttpClient
import java.net.http.HttpRequest
import java.net.http.HttpResponse

/**
 * Authenticate with tokens from a function of your own instead of an API key.
 *
 * The client never holds the key and never requests /api/auth/token itself: it
 * calls the function when it has no token, when the cached one is about to
 * expire, and once after a 401.
 *
 * In production the token comes from a service that keeps the API key. Here the
 * example plays that service, by exchanging the key itself.
 */
fun main() = runBlocking {
    val dotenv = dotenv { ignoreIfMissing = true }
    val baseUrl = dotenv["API_BASE_URL"] ?: "http://localhost:8080"
    val apiKey = dotenv["API_BASE_KEY"] ?: "a-test-api-key-from-ekodb-0123456789"
    val http = HttpClient.newHttpClient()

    // Stand in for the service that issues tokens: exchange the API key.
    val issueToken: suspend () -> String = {
        withContext(Dispatchers.IO) {
            val request = HttpRequest.newBuilder(URI.create("$baseUrl/api/auth/token"))
                .header("Content-Type", "application/json")
                .POST(HttpRequest.BodyPublishers.ofString(buildJsonObject { put("api_key", apiKey) }.toString()))
                .build()
            val response = http.send(request, HttpResponse.BodyHandlers.ofString())
            check(response.statusCode() == 200) { "token issue failed (${response.statusCode()})" }
            Json.parseToJsonElement(response.body()).jsonObject.getValue("token").jsonPrimitive.content
        }
    }

    println("=== Token Source Example ===\n")

    // No apiKey: the client asks issueToken for every token it needs.
    val client = EkoDBClient.builder()
        .baseUrl(baseUrl)
        .tokenSource(issueToken)
        .build()

    try {
        val collections = client.listCollections()
        println("✓ Listed ${collections.size} collections with a token from the source")

        // The source is asked again once the cache is cleared.
        client.clearTokenCache()
        client.listCollections()
        println("✓ Asked the source for a new token after clearing the cache")

        println("\n✓ Token source example complete")
    } finally {
        client.close()
    }
}
