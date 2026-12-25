package io.ekodb.client

import io.ekodb.client.types.ChatModels
import io.ekodb.client.types.CompactChatResponse
import io.ekodb.client.types.FieldType
import io.ekodb.client.types.Query
import io.ekodb.client.types.QueryIndex
import io.ekodb.client.types.QueryIndexCreated
import io.ekodb.client.types.QueryIndexList
import io.ekodb.client.types.QueryIndexRequest
import io.ekodb.client.types.Record
import io.ekodb.client.types.SearchQuery
import io.ekodb.client.types.SearchResponse
import io.ktor.client.*
import io.ktor.client.call.*
import io.ktor.client.engine.java.*
import io.ktor.client.plugins.*
import io.ktor.client.plugins.api.*
import io.ktor.client.plugins.compression.*
import io.ktor.client.plugins.contentnegotiation.*
import io.ktor.client.plugins.logging.*
import io.ktor.client.plugins.websocket.*
import io.ktor.client.request.*
import io.ktor.client.statement.*
import io.ktor.http.*
import io.ktor.http.content.*
import io.ktor.serialization.kotlinx.json.*
import io.ktor.util.*
import io.ktor.utils.io.*
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.json.*
import kotlin.time.Duration.Companion.seconds

/**
 * Serialization format for client-server communication
 */
enum class SerializationFormat {
    /** JSON format (default, human-readable, fully supported) */
    JSON,

    /**
     * MessagePack format (binary), for the CRUD routes: insert, update, delete and find, by id or by query.
     * Batch operations and every other route, and their Accept header, stay JSON.
     */
    MESSAGEPACK
}

/**
 * ekoDB Client for Kotlin
 *
 * Official Kotlin client library for ekoDB - A high-performance database with
 * intelligent caching, real-time capabilities, and automatic optimization.
 */
/** Possible [HealthStatus.status] values. */
/**
 * Canonical [HealthStatus.status] values. Like the Go client, `status` is a
 * String, so an off-contract status reported by the server is preserved verbatim.
 */
object HealthState {
    const val OK = "ok"
    const val DEGRADED = "degraded"
    const val UNKNOWN = "unknown"
}

/**
 * A snapshot of an ekoDB /api/health probe.
 *
 * Degraded-tolerant: a reachable server that reports `degraded` is a successful
 * snapshot (`reachable = true`, `status = "degraded"`), NOT an error. An
 * unreachable/unparseable probe yields `{ reachable = false, status = "unknown" }`.
 * A missing/non-string status on a reachable body fails safe to `"degraded"`; a
 * non-empty string status is preserved verbatim. Consumers base liveness on
 * [reachable] and treat degraded as a warning, never a fatal.
 *
 * [detail] (the full admin body, which includes internal metrics and collection
 * names) is excluded from the JSON summary; use [toJsonObject] to surface the
 * snapshot safely, and read [detail] in-process when the raw body is needed.
 */
data class HealthStatus(
    val reachable: Boolean,
    val status: String,
    val integrityOk: Boolean,
    val detail: JsonObject? = null,
) {
    /** A safe JSON summary (`reachable` / `status` / `integrity_ok`) that excludes [detail]. */
    fun toJsonObject(): JsonObject = buildJsonObject {
        put("reachable", reachable)
        put("status", status)
        put("integrity_ok", integrityOk)
    }
}

/** The health snapshot of a server that could not be reached. */
private fun unreachableHealth() = HealthStatus(false, HealthState.UNKNOWN, false, null)

/** The separator the server puts between the fields of a composite index's key. */
private const val QUERY_INDEX_KEY_SEPARATOR = '+'

/**
 * Interprets a parsed /api/health body per the shared health contract. A
 * missing/non-string `status` on a reachable body fails safe to `"degraded"`; a
 * non-empty string status is preserved verbatim (matching the Go client).
 * `integrity_ok` is read from the top-level field (public) or nested
 * `integrity.healthy` (admin). A null body yields an unreachable `"unknown"` snapshot.
 */
fun parseHealthStatus(body: JsonObject?): HealthStatus {
    if (body == null) {
        return unreachableHealth()
    }
    // Safe casts (as? JsonPrimitive) so a malformed (non-primitive) field
    // degrades gracefully; isString ensures only a real string status is kept.
    val statusPrim = body["status"] as? JsonPrimitive
    val status = if (statusPrim != null && statusPrim.isString && statusPrim.content.isNotEmpty()) {
        statusPrim.content
    } else {
        HealthState.DEGRADED
    }
    // Require an actual JSON boolean (exclude string primitives) to match Go.
    val integrityOk = (body["integrity_ok"] as? JsonPrimitive)?.takeIf { !it.isString }?.booleanOrNull
        ?: ((body["integrity"] as? JsonObject)?.get("healthy") as? JsonPrimitive)?.takeIf { !it.isString }?.booleanOrNull
        ?: false
    return HealthStatus(true, status, integrityOk, body)
}

/**
 * The ekoDB client.
 *
 * No request follows a redirect. A 3xx answer is an [EkoDBHttpException] with
 * the redirect status (an [IllegalStateException] from the admin client), and is
 * never retried; a WebSocket upgrade answered with one fails the same way. The
 * server that answered received the request and may already have acted on it,
 * so do not assume a refused write was not applied.
 */
class EkoDBClient private constructor(
    private val baseUrl: String,
    // Exactly one of these two is set: see [Builder.build].
    private val apiKey: String?,
    private val tokenSource: TokenSource?,
    private val timeout: Long = 30,
    private val maxRetries: Int = 3,
    private val format: SerializationFormat = SerializationFormat.JSON, // Default to JSON
    schemaCacheEnabled: Boolean = false,
    schemaCacheTtlMs: Long = 300_000,
    schemaCacheMax: Int = 100,
    injectedClient: HttpClient? = null // Optional caller-supplied engine and plugins
) {
    // Schema cache for primary_key_alias resolution (parity with the other
    // clients). Always created; a no-op when disabled. Shared with every
    // WebSocket client created via websocket() so WS CRUD is alias-aware and
    // SchemaChanged events invalidate the same cache.
    private val schemaCache = SchemaCache(schemaCacheEnabled, schemaCacheMax, schemaCacheTtlMs)

    // The path of the base URL (a deployment behind a path prefix), without its trailing slash.
    private val basePath = Url(baseUrl).encodedPath.trimEnd('/')

    // The single-record CRUD routes sent and read as MessagePack. Batch operations (`/api/batch/...`)
    // and every other route use JSON.
    private val messagePackRoutes = listOf(
        "/api/insert/", "/api/update/", "/api/delete/", "/api/find/",
    )

    // The MessagePack content type is registered on the whole client, and content negotiation adds
    // every registered type to Accept, so a route outside the MessagePack set excludes it and keeps
    // asking for JSON (#418).
    private val messagePackRoutesOnly = createClientPlugin("EkoDBMessagePackRoutes") {
        onRequest { request, _ ->
            if (shouldUseJSON(request.url.encodedPath)) request.exclude(MessagePackContentType)
        }
    }

    // No redirect is followed: see [NoRedirects].
    private val client: HttpClient = injectedClient?.refusingRedirects {
        if (format == SerializationFormat.MESSAGEPACK) {
            // Added to the caller's own content negotiation, which keeps its JSON converter.
            install(ContentNegotiation) { register(MessagePackContentType, MessagePackConverter()) }
            install(messagePackRoutesOnly)
        }
        install(HttpTimeout) {
            connectTimeoutMillis = timeout * 1000
            requestTimeoutMillis = timeout * 1000
            socketTimeoutMillis = timeout * 1000
        }
    } ?: HttpClient(Java) {
        followRedirects = false
        install(NoRedirects)

        install(ContentNegotiation) {
            json(Json {
                prettyPrint = true
                isLenient = true
                ignoreUnknownKeys = true
                // No global classDiscriminator - let sealed classes define their own
            })
            if (format == SerializationFormat.MESSAGEPACK) {
                register(MessagePackContentType, MessagePackConverter())
            }
        }

        if (format == SerializationFormat.MESSAGEPACK) install(messagePackRoutesOnly)

        // Enable compression with proper content negotiation
        // Client sends Accept-Encoding: gzip, server compresses only if it accepts
        install(ContentEncoding) {
            gzip()
            deflate()
        }

        install(HttpTimeout) {
            connectTimeoutMillis = timeout * 1000
            requestTimeoutMillis = timeout * 1000
            socketTimeoutMillis = timeout * 1000
        }

        install(Logging) {
            logger = Logger.DEFAULT
            level = LogLevel.INFO
            // LogLevel.INFO already omits headers and bodies; this redaction is
            // defense-in-depth so the bearer token can never leak if the level
            // is later raised to HEADERS/ALL.
            sanitizeHeader { header -> header.equals(HttpHeaders.Authorization, ignoreCase = true) }
        }

        install(WebSockets)
    }

    // Stored functions must fail on unknown fields so a read-modify-write can
    // never silently erase a stage or field introduced by a newer server.
    private val functionJson = Json { ignoreUnknownKeys = false }

    // Volatile: getCachedToken() may be read from another thread than the one that cached it.
    @Volatile
    private var authToken: String? = null

    @Volatile
    private var tokenExpiry: Long = 0

    // Held while a token is obtained, so callers that find the cache stale at
    // the same moment share one exchange or one call to the source.
    private val tokenLock = Mutex()
    private var lastRateLimitInfo: RateLimitInfo? = null

    // Shared authentication and HTTP transport for the separate admin facade.
    // Never call the data retry layer: an ambiguous POST must not be replayed.
    // With [authenticated] = false the request carries no token and makes no
    // token exchange; the body carries its own credential (bootstrap registration).
    internal suspend fun adminRequest(
        method: HttpMethod,
        path: String,
        body: JsonObject? = null,
        readDeleteBody: Boolean = false,
        authenticated: Boolean = true,
    ): JsonElement {
        try {
            for (attempt in 0..1) {
                val token = if (authenticated) getToken(admin = true).also { check(it.isNotEmpty()) } else null
                val response = client.request("$baseUrl$path") {
                    this.method = method
                    attributes.put(originOnlyRefusal, Unit)
                    if (token != null) bearerAuth(token)
                    contentType(ContentType.Application.Json)
                    accept(ContentType.Application.Json)
                    if (body != null) setBody(TextContent(body.toString(), ContentType.Application.Json))
                }
                if (token != null && response.status == HttpStatusCode.Unauthorized && attempt == 0) {
                    clearTokenCache()
                    continue
                }
                if (!response.status.isSuccess()) throw AdminStatusFailure(response.status.value)
                if (response.status == HttpStatusCode.NoContent || (method == HttpMethod.Delete && !readDeleteBody)) return JsonNull
                return Json.parseToJsonElement(response.bodyAsText())
            }
        } catch (error: AdminStatusFailure) {
            throw IllegalStateException("Admin request failed (HTTP ${error.status})")
        } catch (error: EkoDBHttpException) {
            // Only a refused redirect raises one here. Its message holds the
            // status and the target, and nothing else the server sent.
            throw IllegalStateException(error.message)
        } catch (error: kotlinx.coroutines.CancellationException) {
            throw error
        } catch (_: Exception) {
            throw IllegalStateException("Admin request failed")
        }
        throw IllegalStateException("Admin request failed")
    }

    /**
     * Get the last observed rate limit information.
     * Returns null if no rate limit headers have been received yet.
     */
    fun getRateLimitInfo(): RateLimitInfo? = lastRateLimitInfo

    /**
     * Check if the client is near the rate limit threshold (< 10% remaining).
     */
    fun isNearRateLimit(): Boolean = lastRateLimitInfo?.isNearLimit() ?: false

    /**
     * Extract rate limit info from response headers.
     */
    private fun extractRateLimitInfo(response: HttpResponse) {
        val limit = response.headers["X-RateLimit-Limit"]?.toIntOrNull()
        val remaining = response.headers["X-RateLimit-Remaining"]?.toIntOrNull()
        val reset = response.headers["X-RateLimit-Reset"]?.toLongOrNull()
        if (limit != null && remaining != null && reset != null) {
            lastRateLimitInfo = RateLimitInfo(limit, remaining, reset)
        }
    }

    /**
     * Get authentication token: the API key exchanged for a JWT, or the
     * [TokenSource]'s token.
     *
     * Returns a cached token if it has more than 60 seconds of validity remaining.
     * Otherwise obtains a new one, from `/api/auth/token` or from the source.
     * This means callers never need to handle token refresh themselves -- every
     * `getToken()` call returns a token that is valid for at least 60 more seconds.
     */
    private suspend fun getToken(admin: Boolean = false): String {
        freshToken()?.let { return it }
        return tokenLock.withLock {
            // Another caller may have obtained one while this one waited.
            freshToken() ?: fetchToken(admin)
        }
    }

    /** The cached token, when it has more than 60 seconds of validity remaining. */
    private fun freshToken(): String? {
        val cached = authToken ?: return null
        val now = System.currentTimeMillis() / 1000
        // Refresh 60s before expiry to avoid edge-case races
        return if (now + 60 < tokenExpiry) cached else null
    }

    /**
     * Replace a token the server answered 401 to.
     *
     * Requests that were all sent with [rejected] share one replacement: the
     * first obtains a new token, and the others take that one from the cache
     * without asking the server or the source again. When the refresh gives
     * [rejected] again there is nothing to take, and each of those requests asks
     * once.
     */
    private suspend fun replaceRejectedToken(rejected: String): String = tokenLock.withLock {
        val current = freshToken()
        if (current != null && current != rejected) return@withLock current
        clearTokenCache()
        fetchToken(admin = false)
    }

    /**
     * Open a streaming request with the current token. A client with a token
     * source that is answered 401 sends it once more with a replaced token. A
     * client with an API key gets the 401 back, as it always has.
     */
    private suspend fun openStream(send: suspend (String) -> HttpResponse): HttpResponse {
        val token = getToken()
        val response = send(token)
        if (response.status != HttpStatusCode.Unauthorized || tokenSource == null) return response
        return send(replaceRejectedToken(token))
    }

    /** Obtain a new token and cache it. Call with [tokenLock] held. */
    private suspend fun fetchToken(admin: Boolean): String {
        val token = tokenSource?.let { askTokenSource(it) } ?: exchangeApiKey(admin)

        // Extract expiry from JWT payload (base64-decode the middle segment)
        tokenExpiry = extractJWTExpiry(token)
            ?: (System.currentTimeMillis() / 1000 + 3600) // Fallback: assume 1 hour from now

        authToken = token
        return token
    }

    /** Exchange the API key for a JWT at `/api/auth/token`. */
    private suspend fun exchangeApiKey(admin: Boolean): String {
        val response = client.post("$baseUrl/api/auth/token") {
            if (admin) attributes.put(originOnlyRefusal, Unit)
            contentType(getContentTypeForRequest())
            header("Accept", getContentTypeForRequest().toString())
            setBody(buildJsonObject {
                put("api_key", apiKey)
            })
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("Authentication failed: $errorBody")
        }

        val tokenData = response.body<JsonObject>()
        return tokenData["token"]?.jsonPrimitive?.content
            ?: throw Exception("No token in authentication response")
    }

    /**
     * Extract the `exp` claim from a JWT without verifying the signature.
     * Returns the Unix timestamp (seconds) of expiry, or null if parsing fails.
     */
    internal fun extractJWTExpiry(token: String): Long? {
        val parts = token.split(".")
        if (parts.size != 3) return null
        return try {
            val payloadBytes = java.util.Base64.getUrlDecoder().decode(parts[1])
            val payload = Json.parseToJsonElement(String(payloadBytes)).jsonObject
            payload["exp"]?.jsonPrimitive?.long
        } catch (_: Exception) {
            null
        }
    }

    /**
     * Refresh the authentication token: exchange the API key for a new one, or
     * ask the [TokenSource] for one.
     */
    suspend fun refreshToken(): String = tokenLock.withLock {
        clearTokenCache()
        fetchToken(admin = false)
    }

    /**
     * The cached token, or null when there is none. It never contacts the server.
     *
     * The token is returned as cached, even when it is about to expire or has
     * expired: a request is what refreshes it. There is none before the first
     * exchange, after [clearTokenCache], and after a failed [refreshToken],
     * which clears the cache before it asks and which a request also runs after
     * a 401. A failed refresh of an expiring token leaves the old token cached.
     */
    fun getCachedToken(): String? = authToken

    /**
     * Clear the cached authentication token and expiry
     */
    fun clearTokenCache() {
        authToken = null
        tokenExpiry = 0
    }

    /**
     * Determine if a path should use JSON: every route outside [messagePackRoutes]
     * (metadata, schemas, transactions, KV, auth, chat and the rest are JSON-only)
     */
    private fun shouldUseJSON(requestPath: String): Boolean {
        // The route is the path after the base URL's own path.
        val path = if (basePath.isNotEmpty() && requestPath.startsWith(basePath)) requestPath.substring(basePath.length) else requestPath
        if (path.startsWith("/api/update/sequence/")) return true
        return messagePackRoutes.none { path.startsWith(it) }
    }

    /**
     * Get the ContentType based on the serialization format and request URL
     */
    private fun HttpRequestBuilder.getContentTypeForRequest(): ContentType {
        val path = url.encodedPath
        return if (shouldUseJSON(path)) {
            ContentType.Application.Json
        } else {
            when (this@EkoDBClient.format) {
                SerializationFormat.JSON -> ContentType.Application.Json
                SerializationFormat.MESSAGEPACK -> MessagePackContentType
            }
        }
    }

    /**
     * Insert a record into a collection
     */
    suspend fun insert(
        collection: String,
        record: Record,
        ttl: String? = null,
        bypassRipple: Boolean? = null,
        transactionId: String? = null,
        bypassCache: Boolean? = null
    ): Record {
        // Add TTL to record if provided
        val finalRecord = if (ttl != null) record.withTtl(ttl) else record

        // Build query parameters
        val params = mutableListOf<String>()
        bypassRipple?.let { params.add("bypass_ripple=$it") }
        transactionId?.let { params.add("transaction_id=${it.encodeURLQueryComponent(encodeFull = true)}") }
        bypassCache?.let { params.add("bypass_cache=$it") }

        val url = if (params.isNotEmpty()) {
            "$baseUrl/api/insert/${collection.encodeURLPathPart()}?${params.joinToString("&")}"
        } else {
            "$baseUrl/api/insert/${collection.encodeURLPathPart()}"
        }
        val response = executeWithRetry { token ->
            client.post(url) {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(finalRecord)
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("Insert failed with status ${response.status}: $errorBody")
        }

        return response.body()
    }

    /**
     * Insert a record with TTL
     */
    suspend fun insertWithTtl(collection: String, record: Record, ttl: String): Record {
        return insert(collection, record.withTtl(ttl))
    }

    /**
     * Find a record by ID.
     *
     * @param bypassRipple Optional flag to bypass ripple propagation for this
     *   read; sent as the `bypass_ripple` GET query param, the same way the
     *   non-transactional read carries it, and rides alongside `transaction_id`
     *   when both are set.
     * @param transactionId Optional transaction ID for read-your-writes — the
     *   read is served from the transaction's own view (its uncommitted staged
     *   writes, else the committed store) and recorded in its read set for
     *   commit-time conflict detection.
     */
    suspend fun findById(
        collection: String,
        id: String,
        bypassRipple: Boolean? = null,
        transactionId: String? = null
    ): Record {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/find/${collection.encodeURLPathPart()}/${id.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                bypassRipple?.let { parameter("bypass_ripple", it) }
                transactionId?.let { parameter("transaction_id", it) }
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("Find by ID failed with status ${response.status}: $errorBody")
        }

        return response.body()
    }

    /**
     * Find a record by ID with field projection.
     *
     * @param collection The collection name
     * @param id The record ID
     * @param selectFields Fields to include in the result (null for all)
     * @param excludeFields Fields to exclude from the result (null for none)
     * @param transactionId Optional transaction ID for read-your-writes
     */
    suspend fun findByIdWithProjection(
        collection: String,
        id: String,
        selectFields: List<String>? = null,
        excludeFields: List<String>? = null,
        transactionId: String? = null
    ): Record {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/find/${collection.encodeURLPathPart()}/${id.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                selectFields?.let { parameter("select_fields", it.joinToString(",")) }
                excludeFields?.let { parameter("exclude_fields", it.joinToString(",")) }
                transactionId?.let { parameter("transaction_id", it) }
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("Find by ID with projection failed with status ${response.status}: $errorBody")
        }

        return response.body()
    }

    /**
     * Find records with a query.
     *
     * @param bypassRipple Optional flag to bypass ripple propagation for this
     *   read; sent as the `bypass_ripple` query parameter (not part of the JSON
     *   Find body), the same way every other method carries it. When set it
     *   overrides any `bypass_ripple` carried on the query object, and rides
     *   alongside `transaction_id` when both are provided.
     * @param transactionId Optional transaction ID for read-your-writes over the
     *   matched records.
     */
    suspend fun find(
        collection: String,
        query: Query,
        bypassRipple: Boolean? = null,
        transactionId: String? = null
    ): List<Record> {
        // bypass_ripple and transaction_id are query parameters — the same way
        // every other method (insert/update/findById) carries bypass_ripple — not
        // part of the FindBody. Hoist any bypass_ripple carried on the query object
        // (Query.bypassRipple) out of the body so it is ALWAYS sent as a query
        // param; the explicit bypassRipple parameter wins.
        val effectiveBypassRipple = bypassRipple ?: query.bypassRipple
        val bodyQuery = if (query.bypassRipple != null) query.copy(bypassRipple = null) else query
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/find/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                effectiveBypassRipple?.let { parameter("bypass_ripple", it) }
                transactionId?.let { parameter("transaction_id", it) }
                setBody(bodyQuery)
            }
        }
        return response.body()
    }

    /**
     * Find all records in a collection
     */
    suspend fun findAll(collection: String): List<Record> {
        return find(collection, Query.new())
    }

    /**
     * Update a record
     */
    suspend fun update(
        collection: String,
        id: String,
        updates: Record,
        bypassRipple: Boolean? = null,
        transactionId: String? = null,
        bypassCache: Boolean? = null,
        selectFields: List<String>? = null,
        excludeFields: List<String>? = null
    ): Record {
        // Build query parameters
        val params = mutableListOf<String>()
        bypassRipple?.let { params.add("bypass_ripple=$it") }
        transactionId?.let { params.add("transaction_id=${it.encodeURLQueryComponent(encodeFull = true)}") }
        bypassCache?.let { params.add("bypass_cache=$it") }
        selectFields?.takeIf { it.isNotEmpty() }?.let {
            params.add("select_fields=${it.joinToString(",").encodeURLQueryComponent(encodeFull = true)}")
        }
        excludeFields?.takeIf { it.isNotEmpty() }?.let {
            params.add("exclude_fields=${it.joinToString(",").encodeURLQueryComponent(encodeFull = true)}")
        }

        val url = if (params.isNotEmpty()) {
            "$baseUrl/api/update/${collection.encodeURLPathPart()}/${id.encodeURLPathPart()}?${params.joinToString("&")}"
        } else {
            "$baseUrl/api/update/${collection.encodeURLPathPart()}/${id.encodeURLPathPart()}"
        }
        val response = executeWithRetry { token ->
            client.put(url) {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(updates)
            }
        }
        return response.body()
    }

    /**
     * Apply an atomic field action to a single field of a record.
     *
     * Use this instead of [update] for safe concurrent modifications like
     * incrementing counters, pushing to arrays, or arithmetic operations.
     *
     * @param collection Collection name
     * @param id Record ID
     * @param action The atomic action: increment, decrement, multiply, divide, modulo,
     *               push, pop, shift, unshift, remove, append, clear
     * @param field The field name to apply the action to
     * @param value The value for the action (null for pop/shift/clear)
     */
    suspend fun updateWithAction(
        collection: String,
        id: String,
        action: String,
        field: String,
        value: JsonElement? = null
    ): Record {
        val url = "$baseUrl/api/update/${collection.encodeURLPathPart()}/${id.encodeURLPathPart()}/action/${action.encodeURLPathPart()}"
        val body = buildJsonObject {
            put("field", field)
            put("value", value ?: JsonNull)
        }
        val response = executeWithRetry { token ->
            client.put(url) {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(body)
            }
        }
        return response.body()
    }

    /**
     * Apply a sequence of atomic field actions to a record in a single request.
     *
     * All actions are applied atomically — the record is fetched once, all actions
     * run in order, and the result is persisted in a single update.
     *
     * @param collection Collection name
     * @param id Record ID
     * @param actions List of Triple(action, field, value)
     */
    suspend fun updateWithActionSequence(
        collection: String,
        id: String,
        actions: List<Triple<String, String, JsonElement>>
    ): Record {
        val url = "$baseUrl/api/update/sequence/${collection.encodeURLPathPart()}/${id.encodeURLPathPart()}"
        val body = buildJsonArray {
            for ((action, field, value) in actions) {
                add(buildJsonArray {
                    add(action)
                    add(field)
                    add(value)
                })
            }
        }
        val response = executeWithRetry { token ->
            client.put(url) {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(body)
            }
        }
        return response.body()
    }

    /**
     * Delete a record
     */
    suspend fun delete(
        collection: String,
        id: String,
        bypassRipple: Boolean? = null,
        transactionId: String? = null
    ) {
        // Build query parameters
        val params = mutableListOf<String>()
        bypassRipple?.let { params.add("bypass_ripple=$it") }
        transactionId?.let { params.add("transaction_id=${it.encodeURLQueryComponent(encodeFull = true)}") }

        val url = if (params.isNotEmpty()) {
            "$baseUrl/api/delete/${collection.encodeURLPathPart()}/${id.encodeURLPathPart()}?${params.joinToString("&")}"
        } else {
            "$baseUrl/api/delete/${collection.encodeURLPathPart()}/${id.encodeURLPathPart()}"
        }
        val response = executeWithRetry { token ->
            client.delete(url) {
                header("Authorization", "Bearer $token")
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("Delete failed with status ${response.status}: $errorBody")
        }
    }

    /**
     * Batch insert records
     * @param collection The collection name
     * @param records List of records to insert
     * @param bypassRipple Optional flag to bypass ripple effects
     * @param transactionId Optional transaction ID — when set, the batch is
     *   staged into that MVCC transaction (sent as the `transaction_id` query
     *   param) instead of committed immediately. Mirrors single-record insert.
     */
    suspend fun batchInsert(
        collection: String,
        records: List<Record>,
        bypassRipple: Boolean? = null,
        transactionId: String? = null
    ): BatchResult {
        val params = mutableListOf<String>()
        transactionId?.let { params.add("transaction_id=${it.encodeURLQueryComponent(encodeFull = true)}") }
        val url = if (params.isNotEmpty()) {
            "$baseUrl/api/batch/insert/${collection.encodeURLPathPart()}?${params.joinToString("&")}"
        } else {
            "$baseUrl/api/batch/insert/${collection.encodeURLPathPart()}"
        }
        val response = executeWithRetry { token ->
            client.post(url) {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(buildJsonObject {
                    put("inserts", JsonArray(records.map { record ->
                        buildJsonObject {
                            put("data", Json.encodeToJsonElement(record))
                            if (bypassRipple != null) {
                                put("bypass_ripple", bypassRipple)
                            }
                        }
                    }))
                })
            }
        }

        val result = response.body<JsonObject>()
        val ids = records.map { (it["id"] as? FieldType.StringValue)?.value }
        return parseBatchResult(result, ids)
    }

    /**
     * Batch update records
     * @param collection The collection name
     * @param updates List of (id, data) pairs to update
     * @param transactionId Optional transaction ID for transactional updates
     * @param bypassRipple Optional flag to bypass ripple effects
     */
    suspend fun batchUpdate(
        collection: String,
        updates: List<Pair<String, Record>>,
        transactionId: String? = null,
        bypassRipple: Boolean? = null
    ): BatchResult {
        val urlPath = if (transactionId != null) {
            "$baseUrl/api/batch/update/${collection.encodeURLPathPart()}?transaction_id=${transactionId.encodeURLQueryComponent(encodeFull = true)}"
        } else {
            "$baseUrl/api/batch/update/${collection.encodeURLPathPart()}"
        }
        val response = executeWithRetry { token ->
            client.put(urlPath) {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(buildJsonObject {
                    put("updates", JsonArray(updates.map { (id, data) ->
                        buildJsonObject {
                            put("id", id)
                            put("data", Json.encodeToJsonElement(data))
                            if (bypassRipple != null) {
                                put("bypass_ripple", bypassRipple)
                            }
                        }
                    }))
                })
            }
        }

        val result = response.body<JsonObject>()
        return parseBatchResult(result, updates.map { it.first })
    }

    /** Preserve server failures and map an ID to an input position only when unique. */
    private fun parseBatchResult(result: JsonObject, inputIds: List<String?>): BatchResult {
        val positions = inputIds.withIndex().filter { it.value != null }.groupBy({ it.value }, { it.index })
        val successful = result["successful"]?.jsonArray ?: JsonArray(emptyList())
        val failed = result["failed"]?.jsonArray ?: JsonArray(emptyList())
        return BatchResult(
            successful = successful.map { element ->
                Record().apply { this["id"] = FieldType.string(element.jsonPrimitive.content) }
            },
            failed = failed.map { element ->
                val failure = element.jsonObject
                val id = (failure["id"] as? JsonPrimitive)?.contentOrNull
                val error = failure["error"]?.jsonPrimitive?.content
                    ?: throw IllegalStateException("Batch failure is missing an error message")
                BatchError(index = positions[id]?.singleOrNull(), error = error, id = id)
            }
        )
    }

    /**
     * Batch delete records by IDs
     * @param collection The collection name
     * @param ids List of record IDs to delete
     * @param bypassRipple Optional flag to bypass ripple effects
     * @param transactionId Optional transaction ID — when set, the batch is
     *   staged into that MVCC transaction (sent as the `transaction_id` query
     *   param) instead of committed immediately. Mirrors single-record delete.
     */
    suspend fun batchDelete(
        collection: String,
        ids: List<String>,
        bypassRipple: Boolean? = null,
        transactionId: String? = null
    ): Long {
        val params = mutableListOf<String>()
        transactionId?.let { params.add("transaction_id=${it.encodeURLQueryComponent(encodeFull = true)}") }
        val url = if (params.isNotEmpty()) {
            "$baseUrl/api/batch/delete/${collection.encodeURLPathPart()}?${params.joinToString("&")}"
        } else {
            "$baseUrl/api/batch/delete/${collection.encodeURLPathPart()}"
        }
        val response = executeWithRetry { token ->
            client.delete(url) {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(buildJsonObject {
                    put("deletes", JsonArray(ids.map { id ->
                        buildJsonObject {
                            put("id", id)
                            if (bypassRipple != null) {
                                put("bypass_ripple", bypassRipple)
                            }
                        }
                    }))
                })
            }
        }

        val result = response.body<JsonObject>()
        val successful = result["successful"]?.jsonArray ?: JsonArray(emptyList())
        return successful.size.toLong()
    }

    // ========== Convenience Methods ==========

    /**
     * Insert or update a record (upsert operation)
     *
     * Checks whether the caller-supplied ID exists before updating it. If it does
     * not exist, inserts it with the caller-supplied ID. The ID argument wins
     * if the record contains a different ID. This is a read followed by a
     * write, not an atomic operation.
     *
     * @param collection Collection name
     * @param id Record ID
     * @param record Record data to insert or update
     * @param bypassRipple Optional flag to bypass ripple effects
     * @return The inserted or updated record
     */
    suspend fun upsert(
        collection: String,
        id: String,
        record: Record,
        bypassRipple: Boolean? = null
    ): Record {
        try {
            findById(collection, id, bypassRipple)
        } catch (e: EkoDBHttpException) {
            if (e.statusCode == HttpStatusCode.NotFound.value) {
                val insertRecord = Record(record.toMutableMap())
                    .insert("id", id)
                return insert(collection, insertRecord, ttl = null, bypassRipple = bypassRipple)
            }
            throw e
        }

        return update(collection, id, record, bypassRipple)
    }

    /**
     * Find a single record by field value
     *
     * Convenience method for finding one record matching a specific field value.
     * Returns null if no record matches, or the first matching record.
     *
     * @param collection Collection name
     * @param field Field name to search
     * @param value Value to match (any JSON-serializable type)
     * @return The matching record or null if not found
     */
    suspend fun findOne(collection: String, field: String, value: Any): Record? {
        val query = QueryBuilder()
            .eq(field, value)
            .limit(1)
            .build()

        val results = find(collection, query)
        return results.firstOrNull()
    }

    /**
     * Check if a record exists by ID
     *
     * This is more efficient than fetching the record when you only need to check existence.
     *
     * @param collection Collection name
     * @param id Record ID to check
     * @return true if the record exists, false if it doesn't
     */
    suspend fun exists(collection: String, id: String): Boolean {
        return try {
            findById(collection, id)
            true
        } catch (e: Exception) {
            if (e.message?.contains("404") == true || e.message?.contains("Not found") == true) {
                false
            } else {
                throw e
            }
        }
    }

    /**
     * Paginate through records
     *
     * Convenience method for pagination with page numbers (1-indexed).
     *
     * @param collection Collection name
     * @param page Page number (1-indexed, i.e., first page is 1)
     * @param pageSize Number of records per page
     * @return List of records for the requested page
     */
    suspend fun paginate(collection: String, page: Int, pageSize: Int): List<Record> {
        // Page 1 = skip 0, Page 2 = skip pageSize, etc.
        val skip = if (page > 0) (page - 1) * pageSize else 0

        val query = QueryBuilder()
            .limit(pageSize)
            .skip(skip)
            .build()

        return find(collection, query)
    }

    /**
     * Count every document in a collection, exactly. Same as [countDocuments].
     */
    suspend fun count(collection: String): Long = countDocuments(collection)

    /**
     * List all collections
     */
    suspend fun listCollections(): List<String> {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/collections") {
                header("Authorization", "Bearer $token")
            }
        }
        val result = response.body<JsonObject>()
        val collections = result["collections"]?.jsonArray ?: JsonArray(emptyList())
        return collections.map { it.jsonPrimitive.content }
    }

    /**
     * List collections, excluding internal chat/system collections.
     */
    suspend fun listUserCollections(): List<String> {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/collections?exclude_internal=true") {
                header("Authorization", "Bearer $token")
            }
        }
        val result = response.body<JsonObject>()
        val collections = result["collections"]?.jsonArray ?: JsonArray(emptyList())
        return collections.map { it.jsonPrimitive.content }
    }

    /**
     * Delete a collection
     */
    suspend fun deleteCollection(collection: String) {
        executeWithRetry { token ->
            client.delete("$baseUrl/api/collections/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
    }

    /**
     * Create a query index on a collection. With several [QueryIndexRequest.fields] it is a
     * composite index over those fields, in order; with `unique = true` the combination of
     * values must be unique across the collection.
     *
     * Refuses a request with a blank label, no fields, an empty field name or a field name
     * containing `+` (IllegalArgumentException) before any request is sent. Throws
     * [EkoDBHttpException] when the server refuses it: 409 when an index on the same fields
     * already exists, or when `unique` is set over stored records that already repeat a
     * combination (the message names the values).
     */
    suspend fun createQueryIndex(collection: String, request: QueryIndexRequest): QueryIndex {
        require(request.label.isNotBlank()) { "A query index needs a label" }
        queryIndexKey(request.fields)
        val response = executeWithRetry(sendOnce = true) { token ->
            client.post("$baseUrl/api/indexes/query/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                header("Accept", ContentType.Application.Json.toString())
                // Every field is written out, so a default such as Hash is never left to the encoder.
                setBody(buildJsonObject {
                    put("label", request.label)
                    putJsonArray("fields") { request.fields.forEach { add(JsonPrimitive(it)) } }
                    put("index_type", request.indexType.name)
                    put("unique", request.unique)
                    put("sparse", request.sparse)
                })
            }
        }
        return response.body<QueryIndexCreated>().index
    }

    /** List the query indexes on a collection, single-field and composite. */
    suspend fun listQueryIndexes(collection: String): List<QueryIndex> {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/indexes/query/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                header("Accept", ContentType.Application.Json.toString())
            }
        }
        return response.body<QueryIndexList>().indexes
    }

    /**
     * Delete a query index. A composite index is named by the same [fields], in the order it
     * was created with: `listOf("person_id", "club_id")` names the index whose key the server
     * reports as `person_id+club_id`.
     */
    suspend fun deleteQueryIndex(collection: String, fields: List<String>) {
        val key = queryIndexKey(fields)
        executeWithRetry { token ->
            client.delete("$baseUrl/api/indexes/query/${collection.encodeURLPathPart()}/${key.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                header("Accept", ContentType.Application.Json.toString())
            }
        }
    }

    /**
     * The key a query index is addressed by: its fields joined with `+`. Refuses an empty field
     * list, an empty field name, and a field name containing the separator, since the key could
     * not then name the index unambiguously.
     */
    private fun queryIndexKey(fields: List<String>): String {
        require(fields.isNotEmpty()) { "A query index covers at least one field" }
        for (field in fields) {
            require(field.isNotBlank()) { "A query index field cannot be empty" }
            require(QUERY_INDEX_KEY_SEPARATOR !in field) {
                "A query index field name cannot contain '$QUERY_INDEX_KEY_SEPARATOR': $field"
            }
        }
        return fields.joinToString(QUERY_INDEX_KEY_SEPARATOR.toString())
    }

    /**
     * Restore a deleted record from trash
     * Records remain in trash for 30 days before permanent deletion
     */
    suspend fun restoreRecord(collection: String, id: String): Boolean {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/trash/${collection.encodeURLPathPart()}/${id.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
        val result: JsonObject = response.body()
        return result["status"]?.jsonPrimitive?.content == "success" &&
            result["restored"]?.jsonPrimitive?.booleanOrNull == true
    }

    /**
     * Restore all deleted records in a collection from trash.
     *
     * Returns the number of tombstones cleared (the server's `cleared_count`).
     * This is not the number of records recovered: a tombstone can be cleared
     * while the record's data is gone. Use [restoreCollectionCounts] for both
     * counts.
     */
    suspend fun restoreCollection(collection: String): Long =
        restoreCollectionCounts(collection).clearedCount

    /**
     * Restore all deleted records in a collection from trash, returning both
     * counts the server reports: tombstones cleared and records recovered.
     *
     * [RestoreCollectionResult.recordsRestored] is null on servers before
     * 0.72.7, which report only the cleared count.
     */
    suspend fun restoreCollectionCounts(collection: String): RestoreCollectionResult {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/trash/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
        val result: JsonObject = response.body()
        return RestoreCollectionResult(
            clearedCount = result["cleared_count"]?.jsonPrimitive?.longOrNull ?: 0L,
            recordsRestored = result["records_restored"]?.jsonPrimitive?.longOrNull,
        )
    }

    /**
     * Health check - verify the ekoDB server is responding. A server that
     * reports `degraded` is responding.
     *
     * @return false when the server cannot be reached
     * @throws EkoDBHttpException when the probe is answered with a redirect,
     * which is not followed. It carries the status and names the target.
     */
    suspend fun health(): Boolean {
        return probeHealth().reachable
    }

    /**
     * Structured, degraded-tolerant health. Returns a [HealthStatus] snapshot.
     * A reachable server that reports `degraded` yields `reachable = true`
     * (the server returns HTTP 200 while degraded on purpose, so it must not be
     * treated as down); an unreachable server yields
     * `{ reachable = false, status = UNKNOWN }`. It does not throw for such a
     * server, a refused redirect included; use [health] to learn of a refused
     * redirect.
     */
    suspend fun healthStatus(): HealthStatus {
        return try {
            probeHealth()
        } catch (e: EkoDBHttpException) {
            unreachableHealth()
        }
    }

    /** One health probe. Of its failures only a refused redirect is thrown. */
    private suspend fun probeHealth(): HealthStatus {
        return try {
            val response = client.get("$baseUrl/api/health")
            if (!response.status.isSuccess()) {
                unreachableHealth()
            } else {
                val body: JsonObject = response.body()
                parseHealthStatus(body)
            }
        } catch (refused: EkoDBHttpException) {
            // Thrown here only for a redirect.
            throw refused
        } catch (e: Exception) {
            unreachableHealth()
        }
    }

    /**
     * Create a collection with schema.
     *
     * Each field's `field_type` is sent in the server's exact case, whatever case
     * [schema] uses, and an unknown name throws [IllegalArgumentException] naming
     * the field, before any request.
     */
    suspend fun createCollection(collection: String, schema: JsonObject) {
        val body = withExactFieldTypes(schema)
        executeWithRetry { token ->
            client.post("$baseUrl/api/collections/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(body)
            }
        }
    }

    /**
     * Get collection metadata
     */
    suspend fun getCollection(collection: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/collections/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
        return response.body()
    }

    /**
     * Get collection schema
     */
    suspend fun getSchema(collection: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/schemas/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
        return response.body()
    }

    /**
     * Update constraints on one or more existing fields of a collection's
     * schema. Only the attributes set on each [SchemaConstraintUpdate] are
     * sent; current servers replace a named field's constraints, so each update
     * must set unique, required and enums, and max, min and regex are cleared
     * when left unset (see [SchemaConstraintUpdate]).
     */
    suspend fun updateSchemaConstraints(collection: String, constraints: Map<String, SchemaConstraintUpdate>) {
        val body = buildJsonObject {
            put("constraints", buildJsonObject {
                constraints.forEach { (name, update) ->
                    // An unknown field type throws here, before any request.
                    val field = try {
                        update.toJsonObject()
                    } catch (e: IllegalArgumentException) {
                        throw IllegalArgumentException("Field '$name': ${e.message}", e)
                    }
                    put(name, field)
                }
            })
        }
        executeWithRetry { token ->
            client.put("$baseUrl/api/schemas/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(body)
            }
        }
    }

    /**
     * Check if a collection exists.
     *
     * Returns `false` only when the server answered and the collection is not
     * listed. Any other failure (a timeout, a 5xx, an expired token, a refused
     * connection) is thrown, so an outage is never read as an absent collection.
     *
     * Cost: the answer comes from the full collection list
     * (`GET /api/collections`), so each call is proportional to the number of
     * collections on the deployment.
     *
     * @throws EkoDBHttpException when the server answers an error
     */
    suspend fun collectionExists(collection: String): Boolean {
        return listCollections().contains(collection)
    }

    /**
     * Count every document in a collection, exactly.
     *
     * Sends `POST /api/count/{collection}`, so the server counts every record
     * however many there are. Requires ekoDB server 0.84.0 or later: an older
     * server has no count route, and the call throws [EkoDBHttpException] with
     * status 404 and a message naming the required version. Any other failure
     * is thrown as [EkoDBHttpException] carrying the server's status and body.
     */
    suspend fun countDocuments(collection: String): Long = countMatching(collection, null)

    /**
     * Count the documents in a collection that match [filter], exactly.
     *
     * [filter] is a query expression in the same shape as [Query.filter] (for
     * example `QueryBuilder().eq("status", "active").build().filter`). Sends
     * `POST /api/count/{collection}` with `{"filter": filter}`. Requires ekoDB
     * server 0.84.0 or later; errors as for [countDocuments], including 400 for
     * a malformed filter and 403 for a filter on a field the key cannot read.
     */
    suspend fun countDocuments(collection: String, filter: JsonElement): Long =
        countMatching(collection, filter)

    /** `POST /api/count/{collection}`, with `{"filter": filter}` when [filter] is set. */
    private suspend fun countMatching(collection: String, filter: JsonElement?): Long {
        val body = buildJsonObject { if (filter != null) put("filter", filter) }
        val response = try {
            executeWithRetry { token ->
                client.post("$baseUrl/api/count/${collection.encodeURLPathPart()}") {
                    header("Authorization", "Bearer $token")
                    contentType(ContentType.Application.Json)
                    header("Accept", ContentType.Application.Json.toString())
                    setBody(body)
                }
            }
        } catch (e: EkoDBHttpException) {
            // The count route has no 404 answer of its own, so a 404 means the
            // server predates it.
            if (e.statusCode == HttpStatusCode.NotFound.value) {
                throw EkoDBHttpException(e.statusCode, e.responseBody, COUNT_UNSUPPORTED_MESSAGE)
            }
            throw e
        }
        // A count that is missing, null, a string, a fraction or negative is an error, never a
        // count, as the other SDKs refuse it.
        val count = response.body<JsonObject>()["count"] as? JsonPrimitive
        return count?.takeIf { !it.isString }?.longOrNull?.takeIf { it >= 0 }
            ?: throw IllegalStateException("count response has no non-negative integer count")
    }

    private val searchJson = Json { ignoreUnknownKeys = true }

    /** Typed text/vector/hybrid search, using the same transport and retries as raw search. */
    suspend fun search(collection: String, searchQuery: SearchQuery): SearchResponse =
        searchJson.decodeFromJsonElement(search(collection, searchJson.encodeToJsonElement(searchQuery).jsonObject))

    /** Build a typed search with discoverable options and canonical QueryBuilder filters. */
    suspend fun search(
        collection: String,
        query: String = "",
        configure: SearchQueryBuilder.() -> Unit = {}
    ): SearchResponse = search(collection, SearchQueryBuilder(query).apply(configure).build())

    /**
     * Raw search escape hatch. Preserves arbitrary request and response fields.
     */
    suspend fun search(collection: String, searchQuery: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/search/${collection.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                header("Accept", ContentType.Application.Json.toString())
                setBody(searchQuery)
            }
        }
        return response.body()
    }

    /**
     * Get distinct (unique) values for a field across a collection.
     *
     * Results are deduplicated and sorted alphabetically by the server.
     *
     * @param collection Collection name
     * @param field Field to get distinct values for
     * @param filter Optional filter expression (same format as find())
     * @param bypassRipple Optional flag to bypass ripple propagation
     * @param bypassCache Optional flag to bypass cache
     * @return JsonObject with keys: collection, field, values (array), count (int)
     *
     * Example:
     * ```kotlin
     * // All distinct statuses
     * val resp = client.distinctValues("orders", "status")
     *
     * // Statuses for US orders only
     * val filter = buildJsonObject {
     *     put("type", "Condition")
     *     put("content", buildJsonObject {
     *         put("field", "region")
     *         put("operator", "Eq")
     *         put("value", "us")
     *     })
     * }
     * val resp = client.distinctValues("orders", "status", filter = filter)
     * ```
     */
    suspend fun distinctValues(
        collection: String,
        field: String,
        filter: JsonObject? = null,
        bypassRipple: Boolean? = null,
        bypassCache: Boolean? = null,
    ): JsonObject {
        val body = buildJsonObject {
            if (filter != null) put("filter", filter)
            if (bypassRipple != null) put("bypass_ripple", bypassRipple)
            if (bypassCache != null) put("bypass_cache", bypassCache)
        }
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/distinct/${collection.encodeURLPathPart()}/${field.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                header("Accept", ContentType.Application.Json.toString())
                setBody(body)
            }
        }
        return response.body()
    }

    /**
     * Stateless raw LLM completion — no session, no history, no RAG.
     *
     * Sends a system prompt and user message directly to the LLM via ekoDB
     * and returns the raw text response without any context injection or
     * conversation management. Use this for structured-output tasks such as
     * planning where the response must be parsed programmatically.
     *
     * @param systemPrompt System prompt passed verbatim to the LLM
     * @param message User message passed verbatim to the LLM
     * @param provider Optional LLM provider override
     * @param model Optional model name override
     * @param maxTokens Optional max tokens override
     * @return JsonObject with "content" field containing the LLM response
     *
     * @example
     * ```kotlin
     * val resp = client.rawCompletion(
     *     systemPrompt = "You are a helpful assistant.",
     *     message = "Summarize this in JSON.",
     *     maxTokens = 2048
     * )
     * println(resp["content"]?.jsonPrimitive?.content)
     * ```
     */
    suspend fun rawCompletion(
        systemPrompt: String,
        message: String,
        provider: String? = null,
        model: String? = null,
        maxTokens: Int? = null,
    ): JsonObject {
        val body = buildJsonObject {
            put("system_prompt", systemPrompt)
            put("message", message)
            if (provider != null) put("provider", provider)
            if (model != null) put("model", model)
            if (maxTokens != null) put("max_tokens", maxTokens)
        }
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/complete") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                header("Accept", ContentType.Application.Json.toString())
                setBody(body)
            }
        }
        return response.body()
    }

    /**
     * Stateless raw LLM completion via SSE streaming.
     *
     * Same as [rawCompletion] but uses Server-Sent Events to keep the
     * connection alive. Preferred for deployed instances where reverse proxies
     * may kill idle HTTP connections before the LLM responds.
     *
     * @param systemPrompt System instructions for the LLM
     * @param message User message to send
     * @param provider LLM provider (optional, uses server default)
     * @param model Model name (optional, uses server default)
     * @param maxTokens Maximum tokens in response (optional)
     * @return JsonObject with "content" key containing the LLM response text
     *
     * ```kotlin
     * val resp = client.rawCompletionStream(
     *     systemPrompt = "You are a helpful assistant.",
     *     message = "Summarize this in JSON.",
     *     maxTokens = 2048
     * )
     * println(resp["content"]?.jsonPrimitive?.content)
     * ```
     */
    suspend fun rawCompletionStream(
        systemPrompt: String,
        message: String,
        provider: String? = null,
        model: String? = null,
        maxTokens: Int? = null,
    ): JsonObject {
        val body = buildJsonObject {
            put("system_prompt", systemPrompt)
            put("message", message)
            if (provider != null) put("provider", provider)
            if (model != null) put("model", model)
            if (maxTokens != null) put("max_tokens", maxTokens)
        }
        val response = openStream { token ->
            client.post("$baseUrl/api/chat/complete/stream") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                header("Accept", ContentType.Text.EventStream.toString())
                setBody(body)
            }
        }
        if (response.status != io.ktor.http.HttpStatusCode.OK) {
            val errBody = errorBodyText(response)
            throw RuntimeException("SSE raw completion failed (${response.status}): $errBody")
        }
        val sseBody = response.bodyAsText()
        var content = ""
        var lastError: String? = null
        for (line in sseBody.lines()) {
            if (!line.startsWith("data:")) continue
            val dataStr = line.removePrefix("data:").trim()
            if (dataStr.isEmpty()) continue
            try {
                val eventData = Json.parseToJsonElement(dataStr).jsonObject
                eventData["token"]?.jsonPrimitive?.content?.let { content += it }
                eventData["content"]?.jsonPrimitive?.content?.let { content = it }
                eventData["error"]?.jsonPrimitive?.content?.let { lastError = it }
            } catch (_: Exception) {
                // skip malformed SSE data
            }
        }
        if (lastError != null) throw RuntimeException("LLM error: $lastError")
        return buildJsonObject { put("content", content) }
    }

    /**
     * Stateless raw LLM completion via SSE with a per-token callback.
     *
     * Identical to [rawCompletionStream] but invokes [onToken] for every
     * token received, enabling real-time progress display.
     */
    suspend fun rawCompletionStreamWithProgress(
        systemPrompt: String,
        message: String,
        provider: String? = null,
        model: String? = null,
        maxTokens: Int? = null,
        onToken: (String) -> Unit,
    ): JsonObject {
        val body = buildJsonObject {
            put("system_prompt", systemPrompt)
            put("message", message)
            if (provider != null) put("provider", provider)
            if (model != null) put("model", model)
            if (maxTokens != null) put("max_tokens", maxTokens)
        }
        val response = openStream { token ->
            client.post("$baseUrl/api/chat/complete/stream") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                header("Accept", ContentType.Text.EventStream.toString())
                setBody(body)
            }
        }
        if (response.status != io.ktor.http.HttpStatusCode.OK) {
            val errBody = errorBodyText(response)
            throw RuntimeException("SSE raw completion failed (${response.status}): $errBody")
        }
        val sseBody = response.bodyAsText()
        var content = ""
        var lastError: String? = null
        for (line in sseBody.lines()) {
            if (!line.startsWith("data:")) continue
            val dataStr = line.removePrefix("data:").trim()
            if (dataStr.isEmpty()) continue
            try {
                val eventData = Json.parseToJsonElement(dataStr).jsonObject
                eventData["token"]?.jsonPrimitive?.content?.let {
                    content += it
                    onToken(it)
                }
                eventData["content"]?.jsonPrimitive?.content?.let { content = it }
                eventData["error"]?.jsonPrimitive?.content?.let { lastError = it }
            } catch (_: Exception) {
                // skip malformed SSE data
            }
        }
        if (lastError != null) throw RuntimeException("LLM error: $lastError")
        return buildJsonObject { put("content", content) }
    }

    /**
     * Key-Value: Set a key-value pair
     */
    suspend fun kvSet(key: String, value: JsonElement) {
        executeWithRetry { token ->
            client.post("$baseUrl/api/kv/set/${key.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(buildJsonObject {
                    put("value", value)
                })
            }
        }
    }

    /**
     * Key-Value: Set with TTL
     */
    suspend fun kvSetWithTtl(key: String, value: JsonElement, ttl: String) {
        executeWithRetry { token ->
            client.post("$baseUrl/api/kv/set/${key.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                // `ttl` belongs in the BODY. Sent as a query parameter it was
                // ignored outright: the route has no query filter, so the call
                // returned 200 and the key silently took the configured
                // default TTL instead of the one requested.
                setBody(buildJsonObject {
                    put("value", value)
                    put("ttl", ttl)
                })
            }
        }
    }

    /**
     * Key-Value: Get a value
     */
    suspend fun kvGet(key: String): Any? {
        val response = try {
            executeWithRetry { token ->
                client.get("$baseUrl/api/kv/get/${key.encodeURLPathPart()}") {
                    header("Authorization", "Bearer $token")
                }
            }
        } catch (error: EkoDBHttpException) {
            if (error.statusCode == HttpStatusCode.NotFound.value) return null
            throw error
        }

        val result = response.body<JsonObject>()
        return result["value"]
    }

    /**
     * Key-Value: Delete a key
     */
    suspend fun kvDelete(key: String) {
        val response = executeWithRetry { token ->
            client.delete("$baseUrl/api/kv/delete/${key.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }

        if (!response.status.isSuccess() && response.status != HttpStatusCode.NotFound) {
            val errorBody = errorBodyText(response)
            throw Exception("KV delete failed with status ${response.status}: $errorBody")
        }
    }

    /**
     * Key-Value: Clear the entire KV store (all keys in the namespace).
     */
    suspend fun kvClear() {
        val response = executeWithRetry { token ->
            client.delete("$baseUrl/api/kv/clear") {
                header("Authorization", "Bearer $token")
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("KV clear failed with status ${response.status}: $errorBody")
        }
    }

    /**
     * Key-Value: Batch get multiple keys
     */
    suspend fun kvBatchGet(keys: List<String>): List<JsonElement> {
        val body = buildJsonObject {
            put("keys", JsonArray(keys.map { JsonPrimitive(it) }))
        }

        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/kv/batch/get") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                setBody(body)
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("KV batch get failed with status ${response.status}: $errorBody")
        }

        return response.body<List<JsonElement>>()
    }

    /**
     * Key-Value: Batch set multiple key-value pairs.
     * Note: TTL from the first entry with a valid TTL is applied to all entries (server limitation).
     * @param entries List of Triple(key, value, ttl) - ttl from first entry applies to all
     */
    suspend fun kvBatchSet(entries: List<Triple<String, JsonElement, Int?>>): List<Pair<String, Boolean>> {
        val keys = entries.map { it.first }
        val values = entries.map { it.second }
        // Server applies a single TTL to all entries - use first entry's TTL if provided
        val ttl = entries.firstOrNull()?.third

        val body = buildJsonObject {
            put("keys", JsonArray(keys.map { JsonPrimitive(it) }))
            put("values", JsonArray(values))
            ttl?.let { put("ttl", JsonPrimitive(it)) }
        }

        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/kv/batch/set") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                setBody(body)
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("KV batch set failed with status ${response.status}: $errorBody")
        }

        val result = response.body<List<JsonArray>>()
        return result.map { arr ->
            Pair(arr[0].jsonPrimitive.content, arr[1].jsonPrimitive.boolean)
        }
    }

    /**
     * Key-Value: Batch delete multiple keys
     */
    suspend fun kvBatchDelete(keys: List<String>): List<Pair<String, Boolean>> {
        val body = buildJsonObject {
            put("keys", JsonArray(keys.map { JsonPrimitive(it) }))
        }

        val response = executeWithRetry { token ->
            client.delete("$baseUrl/api/kv/batch/delete") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                setBody(body)
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("KV batch delete failed with status ${response.status}: $errorBody")
        }

        val result = response.body<List<JsonArray>>()
        return result.map { arr ->
            Pair(arr[0].jsonPrimitive.content, arr[1].jsonPrimitive.boolean)
        }
    }

    /**
     * Key-Value: Check if a key exists
     */
    suspend fun kvExists(key: String): Boolean {
        return kvGet(key) != null
    }

    /**
     * Key-Value: Find/query entries with pattern matching
     */
    suspend fun kvFind(pattern: String? = null, includeExpired: Boolean = false): List<JsonElement> {
        val body = buildJsonObject {
            pattern?.let { put("pattern", it) }
            put("include_expired", includeExpired)
        }

        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/kv/find") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                setBody(body)
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("KV find failed with status ${response.status}: $errorBody")
        }

        return response.body<List<JsonElement>>()
    }

    /**
     * Key-Value: Query entries with pattern (alias for kvFind)
     */
    suspend fun kvQuery(pattern: String? = null, includeExpired: Boolean = false): List<JsonElement> {
        return kvFind(pattern, includeExpired)
    }

    // ============================================================================
    // Transaction Operations
    // ============================================================================

    /**
     * Begin a new transaction
     * @param isolationLevel Optional transaction isolation level; null uses the server default
     * @return Transaction ID
     */
    suspend fun beginTransaction(isolationLevel: String? = null): String {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/transactions") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                setBody(if (isolationLevel == null) emptyMap() else mapOf("isolation_level" to isolationLevel))
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("Begin transaction failed with status ${response.status}: $errorBody")
        }

        val result = response.body<JsonElement>()
        return result.jsonObject["transaction_id"]?.jsonPrimitive?.content
            ?: throw Exception("No transaction_id in response")
    }

    /**
     * Get transaction status
     * @param transactionId The transaction ID
     * @return Transaction status map
     */
    suspend fun getTransactionStatus(transactionId: String): Map<String, Any?> {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/transactions/${transactionId.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }

        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("Get transaction status failed with status ${response.status}: $errorBody")
        }

        val result = response.body<JsonElement>()
        return mapOf(
            "state" to result.jsonObject["state"]?.jsonPrimitive?.content,
            "operations_count" to result.jsonObject["operations_count"]?.jsonPrimitive?.int
        )
    }

    /**
     * Commit a transaction.
     *
     * Transactions are buffered: statements issued with this transaction ID (via
     * the `transactionId` parameter on insert/update/delete/find/findById/…) are
     * staged and applied atomically here. They are invisible to others until
     * commit, and visible to this transaction's own reads (read-your-writes) only
     * when those reads also pass the transaction ID. Commit may fail (HTTP 409)
     * if a record this transaction read or wrote was changed by another committed
     * transaction — retry the transaction in that case.
     *
     * Commit, rollback and the savepoint calls are sent once: a failure throws
     * [EkoDBHttpException] with the server's message and its `retryable` flag
     * (`true` means begin a new transaction and run the work again), and the
     * client never re-sends the call. Only a 401 is sent once more, after the
     * token is refreshed. [beginTransaction] and [getTransactionStatus] keep the
     * normal retry policy.
     *
     * @param transactionId The transaction ID to commit
     * @throws EkoDBHttpException when the server answers with a failure
     */
    suspend fun commitTransaction(transactionId: String) {
        executeWithRetry(transactional = true) { token ->
            client.post("$baseUrl/api/transactions/${transactionId.encodeURLPathPart()}/commit") {
                header("Authorization", "Bearer $token")
            }
        }
    }

    /**
     * Rollback a transaction, discarding all staged writes (nothing was applied).
     * @param transactionId The transaction ID to rollback
     */
    suspend fun rollbackTransaction(transactionId: String) {
        executeWithRetry(transactional = true) { token ->
            client.post("$baseUrl/api/transactions/${transactionId.encodeURLPathPart()}/rollback") {
                header("Authorization", "Bearer $token")
            }
        }
    }

    /**
     * Create a savepoint within a transaction. A later [rollbackToSavepoint]
     * discards everything staged after it.
     */
    suspend fun createSavepoint(transactionId: String, name: String) {
        executeWithRetry(transactional = true) { token ->
            client.post("$baseUrl/api/transactions/${transactionId.encodeURLPathPart()}/savepoints") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                setBody(buildJsonObject { put("name", name) })
            }
        }
    }

    /**
     * Roll the transaction back to a savepoint, discarding writes staged after it.
     */
    suspend fun rollbackToSavepoint(transactionId: String, name: String) {
        executeWithRetry(transactional = true) { token ->
            client.post("$baseUrl/api/transactions/${transactionId.encodeURLPathPart()}/savepoints/${name.encodeURLPathPart()}/rollback") {
                header("Authorization", "Bearer $token")
            }
        }
    }

    /**
     * Release (forget) a savepoint. Staged work is unaffected.
     */
    suspend fun releaseSavepoint(transactionId: String, name: String) {
        executeWithRetry(transactional = true) { token ->
            client.delete("$baseUrl/api/transactions/${transactionId.encodeURLPathPart()}/savepoints/${name.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
    }

    /**
     * Execute request with retry logic.
     *
     * With [transactional], the request acts on an existing transaction
     * (commit, rollback, or a create, rollback-to or release savepoint call)
     * and is never re-sent, whatever the status, the server's flag or a
     * transport failure: a failed commit has already discarded its transaction
     * when the server answers, so a re-sent call could only come back 404 and
     * hide the real cause. Any answer that is not a success is thrown as
     * [EkoDBHttpException] carrying the server's message and `retryable` flag,
     * which tells the caller to begin a new transaction, so a transactional
     * call returns only a successful response. A 401 still refreshes the token
     * and is sent once more: the request never reached the transaction. Begin
     * and status are not transactional here: they keep the normal retry
     * policy.
     *
     * With [sendOnce], the request is sent once, outside the retry policy, and
     * is never re-sent after a throttle, a server error or a transport failure:
     * a create whose response was lost may already have built the index, so a
     * re-sent create would answer 409 for an index that exists. Any answer that
     * is not a success is thrown as [EkoDBHttpException] with the server's
     * status and body, as the normal path throws it. A 401 still refreshes the
     * token and is sent once more: the request never reached the handler.
     */
    private suspend fun executeWithRetry(
        transactional: Boolean = false,
        sendOnce: Boolean = false,
        block: suspend (String) -> HttpResponse
    ): HttpResponse {
        var lastException: Exception? = null
        var tokenRefreshed = false

        repeat(maxRetries) { attempt ->
            try {
                // Fetch the token fresh on every attempt. After a 401 triggers
                // refreshToken() below, the retried attempt picks up the
                // refreshed token here rather than reusing a stale captured one.
                val token = getToken()
                val response = block(token)

                // Extract rate limit info from headers
                extractRateLimitInfo(response)

                // Check for unauthorized (401) - try refreshing token once.
                // Only refresh + retry if another attempt will follow (same
                // guard as the 5xx branch below): refreshing on the final
                // attempt would waste the call and then throw a generic error.
                // On the final attempt this falls through to the 400..499 branch
                // and throws the real status + body instead.
                if (response.status == HttpStatusCode.Unauthorized &&
                    !tokenRefreshed &&
                    attempt < maxRetries - 1
                ) {
                    println("Authentication failed, refreshing token...")
                    replaceRejectedToken(token)
                    tokenRefreshed = true
                    return@repeat
                }

                if (transactional && !response.status.isSuccess()) {
                    throw transactionHttpException(response.status.value, response.bodyAsText())
                }

                // Check for rate limiting — same "only if a retry follows" guard,
                // so the final attempt reports the real 429 (with body) instead of
                // sleeping pointlessly and throwing a generic error.
                if (!sendOnce && response.status == HttpStatusCode.TooManyRequests &&
                    attempt < maxRetries - 1
                ) {
                    // Clamp the server-supplied Retry-After so a hostile or
                    // misconfigured value can't sleep the caller indefinitely.
                    val retryAfter = clampRetryAfterSeconds(response.headers["Retry-After"]?.toLongOrNull())
                    delay(retryAfter.seconds)
                    return@repeat
                }

                // Check for server errors that should be retried
                if (!sendOnce && response.status.value in 500..599) {
                    if (attempt < maxRetries - 1) {
                        // Clamp the exponential backoff to a fixed ceiling.
                        delay(clampBackoffMs(attempt))
                        return@repeat
                    }
                }

                // Preserve terminal HTTP failures, including exhausted 5xx retries.
                if (response.status.value in 400..599) {
                    val errorBody = errorBodyText(response)
                    throw EkoDBHttpException(response.status.value, errorBody)
                }

                return response
            } catch (e: Exception) {
                // Never swallow cancellation -- rethrow it so structured
                // concurrency (coroutine cancellation) keeps working.
                if (e is kotlinx.coroutines.CancellationException) throw e
                if (e is EkoDBHttpException) throw e
                // A token source that gave no token fails the call: asking it again is the caller's choice.
                if (e is TokenSourceException) throw e
                // A body that cannot be packed fails the same way every attempt and sends nothing,
                // so retrying it only delays the error. A reply or a token that fails to decode is a
                // different failure and keeps its retries.
                if (e is UnencodableRequestBodyException || e.cause is UnencodableRequestBodyException) throw e
                // A call on an existing transaction is not re-sent after a
                // transport failure: the failed attempt may have reached the
                // server.
                if (transactional || sendOnce) throw e
                lastException = e
                if (attempt < maxRetries - 1) {
                    // Share the same clamped exponential backoff as the 5xx and
                    // Retry-After paths so no retry path can sleep unbounded.
                    delay(clampBackoffMs(attempt))
                }
            }
        }

        throw lastException ?: Exception("Request failed after $maxRetries attempts")
    }

    // ========================================================================
    // Chat/AI Methods
    // ========================================================================

    /**
     * Get all available chat models
     */
    /**
     * Get all built-in server-side chat tool definitions.
     * Returns a list of tool objects with name, description, and parameters fields.
     * Used by planning agents to discover available tools dynamically.
     */
    suspend fun getChatTools(): JsonArray {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/tools") {
                header("Authorization", "Bearer $token")
            }
        }
        return response.body()
    }

    suspend fun getChatModels(): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat_models") {
                header("Authorization", "Bearer $token")
            }
        }
        return response.body()
    }

    /**
     * The typed form of [getChatModels]: the four model lists plus the
     * `providers` status map, so a rejected key reads as
     * [io.ekodb.client.types.ChatProviderState.AUTH_FAILED] where a missing
     * one reads as [io.ekodb.client.types.ChatProviderState.NOT_CONFIGURED].
     * A status this build does not know decodes to
     * [io.ekodb.client.types.ChatProviderState.UNKNOWN]; a server that
     * predates `gemini` or `providers` yields empty defaults.
     */
    suspend fun chatModels(): ChatModels =
        chatModelsJson.decodeFromJsonElement(ChatModels.serializer(), getChatModels())

    /** Lenient decoder for `GET /api/chat_models`: unknown keys are a newer server. */
    private val chatModelsJson = Json { ignoreUnknownKeys = true }

    /**
     * Get specific chat model info
     */
    suspend fun getChatModel(modelName: String): JsonArray {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat_models/${modelName.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
        return response.body()
    }

    /**
     * Execute a tool via ekoDB's server-side tool pipeline.
     *
     * Calls POST /api/chat/tools/execute which goes through the same
     * execute_tool function as the LLM tool-calling loop — with all
     * collection filtering, permission enforcement, and internal collection
     * blocking. No LLM round-trip.
     *
     * @return The tool result if executed, or null if the server doesn't
     * support the endpoint (older ekoDB versions).
     */
    suspend fun executeTool(
        toolName: String,
        params: JsonObject,
        chatId: String? = null
    ): JsonElement? {
        val body = buildJsonObject {
            put("tool", toolName)
            put("params", params)
            if (chatId != null) {
                put("chat_id", chatId)
            }
        }

        return try {
            val response = executeWithRetry { token ->
                client.post("$baseUrl/api/chat/tools/execute") {
                    header("Authorization", "Bearer $token")
                    contentType(ContentType.Application.Json)
                    header("Accept", ContentType.Application.Json.toString())
                    setBody(body)
                }
            }
            val result: JsonObject = response.body()
            val success = result["success"]?.jsonPrimitive?.booleanOrNull ?: false
            if (success) {
                result["result"]
            } else {
                val error = result["error"]?.jsonPrimitive?.contentOrNull ?: "tool execution failed"
                throw RuntimeException(error)
            }
        } catch (e: Exception) {
            // Server doesn't have the endpoint (404) or route mismatch (405)
            // Parse status from executeWithRetry error: "Request failed with status NNN: ..."
            val statusMatch = Regex("""Request failed with status (\d+):""").find(e.message ?: "")
            val status = statusMatch?.groupValues?.get(1)?.toIntOrNull()
            if (status == 404 || status == 405) {
                null
            } else {
                throw e
            }
        }
    }

    /**
     * Create a new chat session
     */
    suspend fun createChatSession(request: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(request)
            }
        }
        return response.body()
    }

    /**
     * Get a chat session by ID
     */
    suspend fun getChatSession(chatId: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/${chatId.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
        return response.body()
    }

    /**
     * List all chat sessions
     */
    suspend fun listChatSessions(query: JsonObject = buildJsonObject {}): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat") {
                header("Authorization", "Bearer $token")
                query.forEach { (key, value) ->
                    parameter(key, value.toString())
                }
            }
        }
        return response.body()
    }

    /**
     * Update chat session metadata
     */
    suspend fun updateChatSession(chatId: String, request: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.put("$baseUrl/api/chat/${chatId.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(request)
            }
        }
        return response.body()
    }

    /**
     * Delete a chat session
     */
    suspend fun deleteChatSession(chatId: String) {
        executeWithRetry { token ->
            client.delete("$baseUrl/api/chat/${chatId.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
    }

    /**
     * Branch a chat session from an existing one
     */
    suspend fun branchChatSession(request: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/branch") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(request)
            }
        }
        return response.body()
    }

    /**
     * Merge multiple chat sessions
     */
    suspend fun mergeChatSessions(request: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/merge") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(request)
            }
        }
        return response.body()
    }

    /**
     * Send a message in an existing chat session
     */
    suspend fun chatMessage(chatId: String, request: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/messages") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(request)
            }
        }
        return response.body()
    }

    /**
     * Submit a client tool result for an in-flight SSE chat stream.
     * Unblocks ekoDB's tool loop so it can feed the result to the LLM.
     */
    suspend fun submitChatToolResult(
        chatId: String,
        callId: String,
        success: Boolean,
        result: JsonObject? = null,
        error: String? = null,
    ) {
        val body = buildJsonObject {
            put("call_id", callId)
            put("success", success)
            result?.let { put("result", it) }
            error?.let { put("error", it) }
        }
        executeWithRetry { token ->
            client.post("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/tool-result") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                setBody(body)
            }
        }
    }

    /**
     * Submit a client tool keepalive for an in-flight SSE chat stream.
     *
     * This is a liveness ping, NOT a result: it resets the server's
     * `client_tool_timeout_secs` (default 60s) wait deadline without counting
     * as a result, so slow confirmations or long-running client tools don't get
     * the turn timed out mid-response. Posts to the same
     * `/tool-result` endpoint as [submitChatToolResult] with `keepalive: true`.
     */
    suspend fun submitChatToolKeepalive(chatId: String, callId: String) {
        val body = buildJsonObject {
            put("call_id", callId)
            put("keepalive", true)
        }
        executeWithRetry { token ->
            client.post("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/tool-result") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                setBody(body)
            }
        }
    }

    /**
     * Send a message in an existing chat session via SSE streaming.
     *
     * Returns a Flow that emits [ChatStreamEvent] objects as they arrive:
     * - [ChatStreamEvent.Chunk] for each token
     * - [ChatStreamEvent.End] when the response is complete
     * - [ChatStreamEvent.Error] on failure
     *
     * Preferred over [chatMessage] for long-running responses where reverse
     * proxies may kill idle HTTP connections before the LLM responds.
     *
     * ```kotlin
     * client.chatMessageStream(chatId, request).collect { event ->
     *     when (event) {
     *         is ChatStreamEvent.Chunk -> print(event.content)
     *         is ChatStreamEvent.End -> println("\nDone: ${event.messageId}")
     *         is ChatStreamEvent.Error -> System.err.println(event.error)
     *         else -> {}
     *     }
     * }
     * ```
     */
    fun chatMessageStream(chatId: String, request: JsonObject): Flow<ChatStreamEvent> = flow {
        val response = openStream { token ->
            client.post("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/messages/stream") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                header("Accept", ContentType.Text.EventStream.toString())
                setBody(request)
            }
        }
        if (response.status != io.ktor.http.HttpStatusCode.OK) {
            val errBody = errorBodyText(response)
            emit(ChatStreamEvent.Error("SSE chat message stream failed (${response.status}): $errBody"))
            return@flow
        }
        val sseBody = response.bodyAsText()
        // The `event:` name applies to the data lines that follow it, until the
        // blank line that ends the frame.
        var eventName: String? = null
        for (line in sseBody.lines()) {
            if (line.startsWith("event:")) {
                eventName = line.removePrefix("event:").trim()
                continue
            }
            if (line.isBlank()) {
                eventName = null
                continue
            }
            if (!line.startsWith("data:")) continue
            val dataStr = line.removePrefix("data:").trim()
            if (dataStr.isEmpty()) continue
            try {
                val eventData = Json.parseToJsonElement(dataStr).jsonObject
                // An error frame is one the server names `error`, or whose
                // payload carries an `error`; the classification rides along
                // when it was sent, and a `message`-only payload is still an
                // error rather than a frame to skip.
                val hasError = eventData["error"].let { it != null && it !is JsonNull }
                if (eventName == "error" || hasError) {
                    // An error ends the stream: nothing the server sends after
                    // it is surfaced, matching the Rust and Go clients.
                    emit(ChatStreamEvent.Error.fromPayload(eventData))
                    return@flow
                } else if (eventData.containsKey("message_id") && eventData.containsKey("content")) {
                    // Done event — has full content + message_id
                    emit(ChatStreamEvent.End(
                        messageId = eventData["message_id"]!!.jsonPrimitive.content,
                        tokenUsage = eventData["token_usage"],
                        executionTimeMs = eventData["execution_time_ms"]?.jsonPrimitive?.long ?: 0L,
                        contextWindow = eventData["context_window"]?.jsonPrimitive?.int,
                    ))
                } else {
                    eventData["token"]?.jsonPrimitive?.content?.let {
                        emit(ChatStreamEvent.Chunk(it))
                    }
                }
            } catch (_: Exception) {
                // skip malformed SSE data
            }
        }
    }

    /**
     * Get messages from a chat session
     */
    suspend fun getChatSessionMessages(chatId: String, query: JsonObject = buildJsonObject {}): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/messages") {
                header("Authorization", "Bearer $token")
                query.forEach { (key, value) ->
                    parameter(key, value.toString())
                }
            }
        }
        return response.body()
    }

    /**
     * Get a specific message by ID
     */
    suspend fun getChatMessage(chatId: String, messageId: String): Record {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/messages/${messageId.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
        return response.body()
    }

    /**
     * Update a chat message
     */
    suspend fun updateChatMessage(chatId: String, messageId: String, request: JsonObject) {
        executeWithRetry { token ->
            client.put("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/messages/${messageId.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(request)
            }
        }
    }

    /**
     * Delete a chat message
     */
    suspend fun deleteChatMessage(chatId: String, messageId: String) {
        executeWithRetry { token ->
            client.delete("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/messages/${messageId.encodeURLPathPart()}") {
                header("Authorization", "Bearer $token")
            }
        }
    }

    /**
     * Regenerate a chat message
     */
    suspend fun regenerateChatMessage(chatId: String, messageId: String): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/messages/${messageId.encodeURLPathPart()}/regenerate") {
                header("Authorization", "Bearer $token")
            }
        }
        return response.body()
    }

    /**
     * Toggle forgotten status of a message
     */
    suspend fun toggleForgottenMessage(chatId: String, messageId: String, request: JsonObject): Record {
        val response = executeWithRetry { token ->
            client.patch("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/messages/${messageId.encodeURLPathPart()}/forgotten") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(request)
            }
        }
        return response.body()
    }

    /**
     * Compact a chat session's history on demand.
     *
     * Folds older, non-forgotten messages into a single synthetic summary
     * message and marks the folded originals forgotten so they stop being
     * replayed, reclaiming context window.
     *
     * @param chatId the chat session to compact
     * @param keepRecent number of most-recent messages to keep verbatim;
     *   defaults server-side to the session's `max_context_messages` (or 50)
     *   when null. `0` compacts the entire history.
     */
    suspend fun compactChat(
        chatId: String,
        keepRecent: Int? = null,
    ): CompactChatResponse {
        val body = buildJsonObject {
            keepRecent?.let { put("keep_recent", it) }
        }
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/${chatId.encodeURLPathPart()}/compact") {
                header("Authorization", "Bearer $token")
                contentType(getContentTypeForRequest())
                header("Accept", getContentTypeForRequest().toString())
                setBody(body)
            }
        }
        return response.body()
    }

    /**
     * Subscribe to collection mutations via SSE (Server-Sent Events).
     *
     * Returns a Flow that emits MutationNotification events. Use this when
     * WebSocket connections aren't available (e.g. behind reverse proxies
     * that block WS upgrades).
     */
    fun subscribeSSE(
        collection: String,
        filterField: String? = null,
        filterValue: String? = null,
    ): Flow<MutationNotification> = flow {
        val params = buildList {
            filterField?.let { add("filter_field=${it.encodeURLQueryComponent(encodeFull = true)}") }
            filterValue?.let { add("filter_value=${it.encodeURLQueryComponent(encodeFull = true)}") }
        }
        val query = if (params.isNotEmpty()) "?${params.joinToString("&")}" else ""
        val url = "$baseUrl/api/subscribe/${collection.encodeURLPathPart()}$query"

        // Opens the subscription with [token] and reads it to its end. Returns
        // false, having read nothing, when the server answers 401 and
        // [replaceable] says the token can still be replaced.
        suspend fun subscribe(token: String, replaceable: Boolean): Boolean = client.prepareGet(url) {
            header("Authorization", "Bearer $token")
            header("Accept", "text/event-stream")
        }.execute { response ->
            if (response.status == HttpStatusCode.Unauthorized && replaceable) return@execute false
            if (response.status != HttpStatusCode.OK) {
                val errBody = errorBodyText(response)
                throw RuntimeException("SSE subscribe failed (${response.status}): $errBody")
            }

            val channel = response.bodyAsChannel()
            var eventType = ""
            val dataLines = mutableListOf<String>()

            while (!channel.isClosedForRead) {
                val line = channel.readLine() ?: break

                if (line.isEmpty()) {
                    if (eventType == "mutation" && dataLines.isNotEmpty()) {
                        try {
                            val payload = Json.parseToJsonElement(dataLines.joinToString("\n")).jsonObject
                            emit(MutationNotification(
                                collection = payload["collection"]?.jsonPrimitive?.content ?: "",
                                event = payload["event"]?.jsonPrimitive?.content ?: "",
                                recordIds = payload["record_ids"]?.jsonArray?.map { it.jsonPrimitive.content } ?: emptyList(),
                                records = payload["records"],
                                timestamp = payload["timestamp"]?.jsonPrimitive?.content ?: "",
                            ))
                        } catch (ignored: Exception) {
                            // skip malformed data
                        }
                    }
                    eventType = ""
                    dataLines.clear()
                    continue
                }
                if (line.startsWith("event: ")) {
                    eventType = line.removePrefix("event: ").trim()
                } else if (line.startsWith("data: ")) {
                    dataLines.add(line.removePrefix("data: ").trim())
                }
            }
            true
        }

        // With a token source, a subscription answered 401 is opened once more
        // with a replaced token.
        val token = getToken()
        if (!subscribe(token, replaceable = tokenSource != null)) {
            subscribe(replaceRejectedToken(token), replaceable = false)
        }
    }

    /**
     * Create a WebSocket client for real-time operations.
     *
     * With an API key it carries the token current now, as it always has. With
     * a [TokenSource] it asks the source at every [WebSocketClient.connect],
     * and once more when the server answers the upgrade 401. Either way a
     * token is obtained here first, so a credential that cannot produce one
     * fails this call.
     */
    suspend fun websocket(wsUrl: String): WebSocketClient {
        val token = getToken()
        val ws = if (tokenSource == null) {
            WebSocketClient(wsUrl, token, client)
        } else {
            WebSocketClient(wsUrl, client) { rejected ->
                if (rejected == null) getToken() else replaceRejectedToken(rejected)
            }
        }
        // Share the client's schema cache so WS CRUD is alias-aware and
        // SchemaChanged events invalidate the same cache (no-op when disabled).
        ws.schemaCache = schemaCache
        return ws
    }

    /**
     * Close the client and release resources
     */
    fun close() {
        client.close()
    }

    /**
     * Builder for creating EkoDBClient instances
     */
    class Builder {
        private var baseUrl: String = "http://localhost:8080"
        private var apiKey: String? = null
        private var tokenSource: TokenSource? = null
        private var timeout: Long = 30
        private var maxRetries: Int = 3
        private var format: SerializationFormat = SerializationFormat.JSON // Default to JSON
        private var schemaCacheEnabled: Boolean = false
        private var schemaCacheTtlMs: Long = 300_000
        private var schemaCacheMax: Int = 100
        private var httpClient: HttpClient? = null

        // Requests are built as "$baseUrl/api/...", so a trailing slash would make "//api/...".
        fun baseUrl(url: String) = apply { this.baseUrl = url.trimEnd('/') }
        fun apiKey(key: String) = apply { this.apiKey = key }

        /**
         * Authenticate with tokens from [source] in place of an API key: see
         * [TokenSource]. A client takes exactly one credential, so [build]
         * refuses a builder given both this and [apiKey], or neither.
         */
        fun tokenSource(source: TokenSource) = apply { this.tokenSource = source }
        fun timeout(seconds: Long) = apply {
            require(seconds > 0 && seconds <= Long.MAX_VALUE / 1000) { "Timeout must be a positive number of seconds" }
            this.timeout = seconds
        }
        fun maxRetries(retries: Int) = apply { this.maxRetries = retries }

        /**
         * Enable the in-memory schema cache for primary_key_alias resolution.
         * When enabled, the cache is shared with WebSocket clients created via
         * [websocket] so WS CRUD resolves record ids correctly regardless of a
         * collection's primary_key_alias. Parity with the other clients.
         */
        fun schemaCache(enabled: Boolean) = apply { this.schemaCacheEnabled = enabled }

        /** Schema cache TTL in milliseconds (default 300000). */
        fun schemaCacheTtlMs(ms: Long) = apply { this.schemaCacheTtlMs = ms }

        /** Max collections the schema cache holds (default 100). */
        fun schemaCacheMax(max: Int) = apply { this.schemaCacheMax = max }

        /**
         * Set serialization format (default: JSON for compatibility, MESSAGEPACK experimental)
         * MESSAGEPACK sends and reads the CRUD routes as MessagePack; every other route stays JSON
         */
        fun format(format: SerializationFormat) = apply { this.format = format }

        /**
         * Use a caller-supplied HTTP client, including its engine and transport
         * plugins. The builder timeout is applied to a configured copy of this
         * client. Configure content negotiation, compression, logging, and
         * WebSockets on the supplied client; the defaults used by the built-in
         * client (Ktor's Java engine, on the JDK's TLS) are not installed on
         * it. The copy follows no redirect, and a `HttpRequestRetry` plugin on
         * it does not send a refused redirect again; leave redirects an engine
         * follows by itself, below Ktor, turned off. Close the original
         * supplied client separately.
         */
        fun httpClient(client: HttpClient) = apply { this.httpClient = client }

        fun build(): EkoDBClient {
            require(apiKey == null || tokenSource == null) {
                "API key and token source are both set: configure exactly one"
            }
            require(tokenSource != null || !apiKey.isNullOrEmpty()) { "API key or token source is required" }
            return EkoDBClient(
                baseUrl, apiKey, tokenSource, timeout, maxRetries, format,
                schemaCacheEnabled, schemaCacheTtlMs, schemaCacheMax, httpClient
            )
        }
    }

    // ========================================================================
    // SCRIPTS API
    // ========================================================================

    /**
     * Save a new function definition
     */
    suspend fun saveFunction(function: io.ekodb.client.functions.UserFunction): String {
        requireStageList(function)
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/functions") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(function)
            }
        }

        // Check for error response
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }

        val result = response.body<JsonObject>()
        return result["id"]?.jsonPrimitive?.content
            ?: throw IllegalStateException("No function ID returned")
    }

    /**
     * Get a function by ID
     */
    suspend fun getFunction(id: String): io.ekodb.client.functions.UserFunction {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/functions/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        return functionJson.decodeFromString(response.bodyAsText())
    }

    /**
     * List all functions, optionally filtered by tags
     */
    suspend fun listFunctions(tags: List<String>? = null): List<io.ekodb.client.functions.UserFunction> {
        val url = if (!tags.isNullOrEmpty()) {
            val query = tags.joinToString("&") { "tag=${it.encodeURLQueryComponent(encodeFull = true)}" }
            "$baseUrl/api/functions?$query"
        } else {
            "$baseUrl/api/functions"
        }
        val response = executeWithRetry { token ->
            client.get(url) {
                bearerAuth(token)
            }
        }
        return functionJson.decodeFromString(response.bodyAsText())
    }

    /**
     * Update an existing function by ID
     */
    suspend fun updateFunction(id: String, function: io.ekodb.client.functions.UserFunction) {
        requireStageList(function)
        executeWithRetry { token ->
            client.put("$baseUrl/api/functions/${id.encodeURLPathPart()}") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(function)
            }
        }
    }

    /**
     * Delete a function by ID
     */
    suspend fun deleteFunction(id: String) {
        executeWithRetry { token ->
            client.delete("$baseUrl/api/functions/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
    }

    /**
     * Call a function by label or ID
     * @param labelOrId Function label or encrypted ID
     * @param params Optional parameters for the function
     */
    suspend fun callFunction(
        labelOrId: String,
        params: Map<String, JsonElement>? = null
    ): io.ekodb.client.functions.FunctionResult {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/functions/${labelOrId.encodeURLPathPart()}") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                // Send parameters directly, or empty map if no params
                setBody(params ?: emptyMap<String, JsonElement>())
            }
        }
        return response.body<io.ekodb.client.functions.FunctionResult>()
    }

    // ========================================================================
    // USER FUNCTIONS API
    // ========================================================================

    /**
     * Why a raw function definition's `run_as` is unacceptable, or null when it is one of
     * the two names, explicitly null, or absent (a function saved before the server
     * recorded it). The typed [UserFunction] path enforces the same through [RunAs].
     */
    private fun runAsProblem(definition: JsonObject): String? {
        val value = definition["run_as"] ?: return null
        if (value is JsonNull) return null
        val name = (value as? JsonPrimitive)?.takeIf { it.isString }?.content
        return if (name == "caller" || name == "author") null else "run_as must be \"caller\" or \"author\", got $value"
    }

    /** Refuses a definition with an unknown `run_as` before it is sent. */
    private fun requireKnownRunAs(definition: JsonObject) {
        runAsProblem(definition)?.let { throw IllegalArgumentException(it) }
    }

    /** Keep legacy caller metadata off the wire without changing parameter defaults. */
    private fun functionRequestBody(definition: JsonObject): JsonObject {
        val parameters = definition["parameters"] as? JsonObject ?: return definition
        val wireParameters = JsonObject(parameters.mapValues { (_, value) ->
            if (value is JsonObject) JsonObject(value - "param_type") else value
        })
        return JsonObject(definition + ("parameters" to wireParameters))
    }

    /**
     * Refuses a save or update whose stage list is unset. The service requires `functions`
     * on write, so the request is never sent.
     */
    private fun requireStageList(definition: io.ekodb.client.functions.UserFunction) {
        if (definition.functions == null) {
            throw IllegalArgumentException(
                "UserFunction '${definition.label}' has no stage list; set functions (an empty list is valid) before saving or updating",
            )
        }
    }

    /** The same refusal for a raw definition: an absent or null `functions` key. */
    private fun requireStageList(definition: JsonObject) {
        val stages = definition["functions"]
        if (stages == null || stages is JsonNull) {
            throw IllegalArgumentException(
                "UserFunction has no stage list; set functions (an empty list is valid) before saving or updating",
            )
        }
    }

    /** Refuses a definition the server returned with an unknown `run_as`. */
    private fun checkReadRunAs(definition: JsonObject): JsonObject {
        runAsProblem(definition)?.let { throw IllegalStateException(it) }
        return definition
    }

    /**
     * Save a new user function
     * User functions are reusable sequences of Functions that can be called by functions.
     * @param userFunction The user function definition as JSON
     * @return The ID of the created user function
     */
    suspend fun saveUserFunction(userFunction: JsonObject): String {
        requireStageList(userFunction)
        requireKnownRunAs(userFunction)
        val body = functionRequestBody(userFunction)
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/functions") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(body)
            }
        }

        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }

        val result = response.body<JsonObject>()
        return result["id"]?.jsonPrimitive?.content
            ?: throw IllegalStateException("No user function ID returned")
    }

    /**
     * Get a user function by label
     * @param label The user function label
     * @return The user function definition
     */
    suspend fun getUserFunction(label: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/functions/${label.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }

        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }

        return checkReadRunAs(response.body())
    }

    /**
     * List all user functions, optionally filtered by tags
     * @param tags Optional list of tags to filter by
     * @return List of user functions
     */
    suspend fun listUserFunctions(tags: List<String>? = null): List<JsonObject> {
        val url = if (!tags.isNullOrEmpty()) {
            val query = tags.joinToString("&") { "tag=${it.encodeURLQueryComponent(encodeFull = true)}" }
            "$baseUrl/api/functions?$query"
        } else {
            "$baseUrl/api/functions"
        }
        val response = executeWithRetry { token ->
            client.get(url) {
                bearerAuth(token)
            }
        }

        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }

        return response.body<List<JsonObject>>().map { checkReadRunAs(it) }
    }

    /**
     * Update an existing user function by label
     * @param label The user function label
     * @param userFunction The updated user function definition
     */
    suspend fun updateUserFunction(label: String, userFunction: JsonObject) {
        requireStageList(userFunction)
        requireKnownRunAs(userFunction)
        val body = functionRequestBody(userFunction)
        val response = executeWithRetry { token ->
            client.put("$baseUrl/api/functions/${label.encodeURLPathPart()}") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(body)
            }
        }

        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
    }

    /**
     * Delete a user function by label
     * @param label The user function label
     */
    suspend fun deleteUserFunction(label: String) {
        val response = executeWithRetry { token ->
            client.delete("$baseUrl/api/functions/${label.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }

        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
    }

    // ========== RAG Helper Methods ==========

    /**
     * Generate embeddings for text using ekoDB's native Functions
     *
     * This helper simplifies embedding generation by:
     * 1. Creating a temporary collection with the text
     * 2. Running a function with FindAll + Embed Functions
     * 3. Extracting and returning the embedding vector
     * 4. Cleaning up temporary resources
     *
     * @param text The text to generate embeddings for
     * @param model The embedding model to use (e.g., "text-embedding-3-small")
     * @return List of floats representing the embedding vector
     *
     * @example
     * ```kotlin
     * val embedding = client.embed("Hello world", "text-embedding-3-small")
     * println("Generated ${embedding.size} dimensions")
     * ```
     */
    suspend fun embed(text: String, model: String): List<Double> {
        val response = embedRequest(buildJsonObject {
            put("text", text)
            put("model", model)
        })
        val embeddings = response["embeddings"]?.jsonArray
            ?: throw Exception("No embeddings in response")
        if (embeddings.isEmpty()) throw Exception("No embedding returned")
        return embeddings[0].jsonArray.map { it.jsonPrimitive.double }
    }

    /**
     * Generate embeddings for multiple texts in a single request
     *
     * @param texts List of texts to embed
     * @param model Embedding model name
     * @return List of embedding vectors
     *
     * ```kotlin
     * val embeddings = client.embedBatch(listOf("Hello", "World"), "text-embedding-3-small")
     * println("Generated ${embeddings.size} embeddings")
     * ```
     */
    suspend fun embedBatch(texts: List<String>, model: String): List<List<Double>> {
        val response = embedRequest(buildJsonObject {
            putJsonArray("texts") {
                texts.forEach { add(JsonPrimitive(it)) }
            }
            put("model", model)
        })
        val embeddings = response["embeddings"]?.jsonArray
            ?: throw Exception("No embeddings in response")
        return embeddings.map { arr -> arr.jsonArray.map { it.jsonPrimitive.double } }
    }

    private suspend fun embedRequest(body: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/embed") {
                header("Authorization", "Bearer $token")
                contentType(ContentType.Application.Json)
                setBody(body)
            }
        }
        if (!response.status.isSuccess()) {
            val errorBody = errorBodyText(response)
            throw Exception("Embed request failed with status ${response.status}: $errorBody")
        }
        return response.body<JsonObject>()
    }

    /**
     * Perform full-text search on a collection
     *
     * Searches documents using keyword matching with fuzzy matching and stemming.
     *
     * @param collection Collection name to search
     * @param queryText Search query text
     * @param limit Maximum number of results to return
     * @return List of matching records
     *
     * @example
     * ```kotlin
     * val results = client.textSearch("messages", "ownership system", 10)
     * ```
     */
    suspend fun textSearch(
        collection: String,
        queryText: String,
        limit: Int
    ): List<JsonObject> {
        val searchQuery = buildJsonObject {
            put("query", queryText)
            put("limit", limit)
        }

        val response = search(collection, searchQuery)
        val results = response["results"]?.jsonArray ?: return emptyList()

        return results.map { result ->
            val record = result.jsonObject["record"]?.jsonObject ?: buildJsonObject {}
            val score = result.jsonObject["score"]?.jsonPrimitive?.doubleOrNull ?: 0.0
            // Inject _score into the record so callers can access it
            buildJsonObject {
                record.forEach { (key, value) -> put(key, value) }
                put("_score", score)
            }
        }
    }

    /**
     * Perform hybrid search combining text and vector search
     *
     * Combines semantic similarity (vector search) with keyword matching (text search)
     * for more accurate and relevant results.
     *
     * @param collection Collection name to search
     * @param queryText Search query text
     * @param queryVector Embedding vector for semantic search
     * @param limit Maximum number of results to return
     * @return List of matching records
     *
     * @example
     * ```kotlin
     * val embedding = client.embed(query, "text-embedding-3-small")
     * val results = client.hybridSearch("documents", query, embedding, 5)
     * ```
     */
    suspend fun hybridSearch(
        collection: String,
        queryText: String,
        queryVector: List<Double>,
        limit: Int
    ): List<JsonObject> {
        val searchQuery = buildJsonObject {
            put("query", queryText)
            put("vector", JsonArray(queryVector.map { JsonPrimitive(it) }))
            put("limit", limit)
        }

        val response = search(collection, searchQuery)
        val results = response["results"]?.jsonArray ?: return emptyList()

        return results.map { result ->
            val record = result.jsonObject["record"]?.jsonObject ?: buildJsonObject {}
            val score = result.jsonObject["score"]?.jsonPrimitive?.doubleOrNull ?: 0.0
            // Inject _score into the record so callers can access it
            buildJsonObject {
                record.forEach { (key, value) -> put(key, value) }
                put("_score", score)
            }
        }
    }

    /**
     * Find all records in a collection with a limit
     *
     * Simplified method to query all documents in a collection.
     *
     * @param collection Collection name
     * @param limit Maximum number of records to return
     * @return List of records
     *
     * @example
     * ```kotlin
     * val allMessages = client.findAllWithLimit("messages", 1000)
     * println("Found ${allMessages.size} messages")
     * ```
     */
    suspend fun findAllWithLimit(collection: String, limit: Int): List<Record> {
        val query = QueryBuilder()
            .limit(limit)
            .build()
        return find(collection, query)
    }

    // ========================================================================
    // ── Goal CRUD ──
    // ========================================================================

    /**
     * Create a new goal.
     *
     * @param data Goal definition as a JSON object
     * @return The created goal
     */
    suspend fun goalCreate(data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/goals") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * List all goals.
     *
     * @return A JSON object containing the list of goals
     */
    suspend fun goalList(): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/goals") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Get a goal by ID.
     *
     * @param id Goal ID
     * @return The goal object
     */
    suspend fun goalGet(id: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/goals/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Update a goal by ID.
     *
     * @param id Goal ID
     * @param data Updated goal fields as a JSON object
     * @return The updated goal
     */
    suspend fun goalUpdate(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.put("$baseUrl/api/chat/goals/${id.encodeURLPathPart()}") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Delete a goal by ID.
     *
     * @param id Goal ID
     */
    suspend fun goalDelete(id: String) {
        val response = executeWithRetry { token ->
            client.delete("$baseUrl/api/chat/goals/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
    }

    // ── Goal Templates ──

    /**
     * Create a new goal template.
     *
     * @param data Template definition as a JSON object
     * @return The created goal template
     */
    suspend fun goalTemplateCreate(data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/goal-templates") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * List all goal templates.
     *
     * @return A JSON object containing the list of goal templates
     */
    suspend fun goalTemplateList(): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/goal-templates") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Get a goal template by ID.
     *
     * @param id Goal template ID
     * @return The goal template object
     */
    suspend fun goalTemplateGet(id: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/goal-templates/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Update a goal template by ID.
     *
     * @param id Goal template ID
     * @param data Updated template fields as a JSON object
     * @return The updated goal template
     */
    suspend fun goalTemplateUpdate(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.put("$baseUrl/api/chat/goal-templates/${id.encodeURLPathPart()}") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Delete a goal template by ID.
     *
     * @param id Goal template ID
     */
    suspend fun goalTemplateDelete(id: String) {
        val response = executeWithRetry { token ->
            client.delete("$baseUrl/api/chat/goal-templates/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
    }

    /**
     * Search goals by query string.
     *
     * @param query Search query
     * @return Matching goals
     */
    suspend fun goalSearch(query: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/goals/search") {
                bearerAuth(token)
                parameter("q", query)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    // ── Goal Lifecycle ──

    /**
     * Mark a goal as complete.
     *
     * @param id Goal ID
     * @param data Completion details (e.g., outcome summary)
     * @return The updated goal
     */
    suspend fun goalComplete(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/goals/${id.encodeURLPathPart()}/complete") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Approve a completed goal.
     *
     * @param id Goal ID
     * @return The updated goal
     */
    suspend fun goalApprove(id: String): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/goals/${id.encodeURLPathPart()}/approve") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Reject a completed goal.
     *
     * @param id Goal ID
     * @param data Rejection details (e.g., reason)
     * @return The updated goal
     */
    suspend fun goalReject(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/goals/${id.encodeURLPathPart()}/reject") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    // ── Goal Step Lifecycle ──

    /**
     * Start a goal step.
     *
     * @param id Goal ID
     * @param stepIndex Zero-based step index
     * @return The updated goal
     */
    suspend fun goalStepStart(id: String, stepIndex: Int): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/goals/${id.encodeURLPathPart()}/steps/${stepIndex.toString().encodeURLPathPart()}/start") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Complete a goal step.
     *
     * @param id Goal ID
     * @param stepIndex Zero-based step index
     * @param data Completion details for the step
     * @return The updated goal
     */
    suspend fun goalStepComplete(id: String, stepIndex: Int, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/goals/${id.encodeURLPathPart()}/steps/${stepIndex.toString().encodeURLPathPart()}/complete") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Fail a goal step.
     *
     * @param id Goal ID
     * @param stepIndex Zero-based step index
     * @param data Failure details for the step
     * @return The updated goal
     */
    suspend fun goalStepFail(id: String, stepIndex: Int, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/goals/${id.encodeURLPathPart()}/steps/${stepIndex.toString().encodeURLPathPart()}/fail") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    // ========================================================================
    // ── Task CRUD ──
    // ========================================================================

    /**
     * Create a new task.
     *
     * @param data Task definition as a JSON object
     * @return The created task
     */
    suspend fun taskCreate(data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/tasks") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * List all tasks.
     *
     * @return A JSON object containing the list of tasks
     */
    suspend fun taskList(): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/tasks") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Get a task by ID.
     *
     * @param id Task ID
     * @return The task object
     */
    suspend fun taskGet(id: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/tasks/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Update a task by ID.
     *
     * @param id Task ID
     * @param data Updated task fields as a JSON object
     * @return The updated task
     */
    suspend fun taskUpdate(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.put("$baseUrl/api/chat/tasks/${id.encodeURLPathPart()}") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Delete a task by ID.
     *
     * @param id Task ID
     */
    suspend fun taskDelete(id: String) {
        val response = executeWithRetry { token ->
            client.delete("$baseUrl/api/chat/tasks/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
    }

    /**
     * Get tasks that are due.
     *
     * @param now ISO-8601 timestamp representing the current time
     * @return Tasks that are due at or before the given time
     */
    suspend fun taskDue(now: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/tasks/due") {
                bearerAuth(token)
                parameter("now", now)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    // ── Task Lifecycle ──

    /**
     * Start a task.
     *
     * @param id Task ID
     * @return The updated task
     */
    suspend fun taskStart(id: String): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/tasks/${id.encodeURLPathPart()}/start") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Mark a task as succeeded.
     *
     * @param id Task ID
     * @param data Success details (e.g., output summary)
     * @return The updated task
     */
    suspend fun taskSucceed(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/tasks/${id.encodeURLPathPart()}/succeed") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Mark a task as failed.
     *
     * @param id Task ID
     * @param data Failure details (e.g., error message)
     * @return The updated task
     */
    suspend fun taskFail(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/tasks/${id.encodeURLPathPart()}/fail") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Pause a running task.
     *
     * @param id Task ID
     * @return The updated task
     */
    suspend fun taskPause(id: String): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/tasks/${id.encodeURLPathPart()}/pause") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Resume a paused task.
     *
     * @param id Task ID
     * @param data Resume details
     * @return The updated task
     */
    suspend fun taskResume(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/tasks/${id.encodeURLPathPart()}/resume") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    // ========================================================================
    // ── Agent CRUD ──
    // ========================================================================

    /**
     * Create a new agent.
     *
     * @param data Agent definition as a JSON object
     * @return The created agent
     */
    suspend fun agentCreate(data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/chat/agents") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * List all agents.
     *
     * @return A JSON object containing the list of agents
     */
    suspend fun agentList(): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/agents") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Get an agent by ID.
     *
     * @param id Agent ID
     * @return The agent object
     */
    suspend fun agentGet(id: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/agents/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Get an agent by name.
     *
     * @param name Agent name
     * @return The agent object
     */
    suspend fun agentGetByName(name: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/agents/by-name/${name.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Update an agent by ID.
     *
     * @param id Agent ID
     * @param data Updated agent fields as a JSON object
     * @return The updated agent
     */
    suspend fun agentUpdate(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.put("$baseUrl/api/chat/agents/${id.encodeURLPathPart()}") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * Delete an agent by ID.
     *
     * @param id Agent ID
     */
    suspend fun agentDelete(id: String) {
        val response = executeWithRetry { token ->
            client.delete("$baseUrl/api/chat/agents/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
    }

    /**
     * List agents by deployment ID.
     *
     * @param deploymentId Deployment ID
     * @return Agents associated with the given deployment
     */
    suspend fun agentsByDeployment(deploymentId: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/chat/agents/by-deployment/${deploymentId.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    // ── KV Document Linking ──────────────────────────────────────────────────

    /** Get documents linked to a KV key */
    suspend fun kvGetLinks(key: String): JsonArray {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/kv/${key.encodeURLPathPart()}/links") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonArray>()
    }

    /** Link a document to a KV key */
    suspend fun kvLink(
        key: String,
        collection: String,
        documentId: String,
        linkData: JsonObject = buildJsonObject { },
    ): JsonNull {
        // The identifying triple belongs in the PATH; the body carries the
        // optional link payload (keys / field_path / metadata).
        val path =
            "$baseUrl/api/kv/${key.encodeURLPathPart()}/links/" +
                "${collection.encodeURLPathPart()}/${documentId.encodeURLPathPart()}"
        val response = executeWithRetry { token ->
            client.post(path) {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(linkData)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        val result = response.body<JsonElement>()
        check(result is JsonNull) { "Expected null KV-link response, got: $result" }
        return result
    }

    /** Unlink a document from a KV key */
    suspend fun kvUnlink(key: String, collection: String, documentId: String): JsonNull {
        // DELETE, not POST, and no body — the previous POST to /api/kv/unlink
        // hit a route that does not exist.
        val path =
            "$baseUrl/api/kv/${key.encodeURLPathPart()}/links/" +
                "${collection.encodeURLPathPart()}/${documentId.encodeURLPathPart()}"
        val response = executeWithRetry { token ->
            client.delete(path) {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        val result = response.body<JsonElement>()
        check(result is JsonNull) { "Expected null KV-unlink response, got: $result" }
        return result
    }

    // ── Schedule Management ──────────────────────────────────────────────────

    /** Create a new schedule */
    suspend fun createSchedule(data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/schedules") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /** List all schedules */
    suspend fun listSchedules(): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/schedules") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /** Get a schedule by ID */
    suspend fun getSchedule(id: String): JsonObject {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/schedules/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /** Update a schedule */
    suspend fun updateSchedule(id: String, data: JsonObject): JsonObject {
        val response = executeWithRetry { token ->
            client.put("$baseUrl/api/schedules/${id.encodeURLPathPart()}") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(data)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /** Delete a schedule */
    suspend fun deleteSchedule(id: String) {
        val response = executeWithRetry { token ->
            client.delete("$baseUrl/api/schedules/${id.encodeURLPathPart()}") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
    }

    /**
     * Pause a schedule.
     *
     * There is no `/pause` endpoint — pausing is a partial update of the
     * schedule's `enabled` flag. This previously POSTed to
     * `/api/schedules/{id}/pause`, which has never existed and always 404'd.
     */
    suspend fun pauseSchedule(id: String): JsonObject = setScheduleEnabled(id, false)

    /**
     * Resume a paused schedule. See [pauseSchedule] for why this is an update
     * rather than its own endpoint.
     */
    suspend fun resumeSchedule(id: String): JsonObject = setScheduleEnabled(id, true)

    /** Trigger a schedule immediately. */
    suspend fun triggerSchedule(id: String): JsonObject {
        val response = executeWithRetry { token ->
            client.post("$baseUrl/api/schedules/${id.encodeURLPathPart()}/trigger") {
                bearerAuth(token)
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    /**
     * The server's schedule summary (`GET /api/schedules/stats`): how many
     * schedules it is running. Needs an admin key, like the other schedule
     * calls. An error answer throws [EkoDBHttpException].
     */
    suspend fun getScheduleStats(): ScheduleStats {
        val response = executeWithRetry { token ->
            client.get("$baseUrl/api/schedules/stats") {
                bearerAuth(token)
            }
        }
        val result: JsonObject = response.body()
        val active = result["active_schedules"]?.jsonPrimitive?.longOrNull
            ?: throw IllegalStateException("Schedule stats response has no numeric active_schedules: $result")
        return ScheduleStats(activeSchedules = active)
    }

    /**
     * Shared implementation for pause/resume: a partial update carrying only
     * `enabled`. The server recomputes the next execution time when `enabled`
     * changes, so nothing else needs sending.
     */
    private suspend fun setScheduleEnabled(id: String, enabled: Boolean): JsonObject {
        val response = executeWithRetry { token ->
            client.put("$baseUrl/api/schedules/${id.encodeURLPathPart()}") {
                bearerAuth(token)
                contentType(ContentType.Application.Json)
                setBody(
                    buildJsonObject {
                        put("enabled", enabled)
                    },
                )
            }
        }
        if (response.status.value >= 400) {
            val errorText = response.bodyAsText()
            throw IllegalStateException("Server error ${response.status.value}: $errorText")
        }
        return response.body<JsonObject>()
    }

    companion object {
        fun builder() = Builder()

        /**
         * Upper bound on a server-supplied `Retry-After` (seconds). A hostile or
         * misconfigured value would otherwise sleep the caller for an unbounded
         * time. Mirrors the Rust client's `MAX_RETRY_AFTER_SECS`.
         */
        const val MAX_RETRY_AFTER_SECONDS = 60L

        /**
         * Upper bound on a single exponential-backoff sleep (milliseconds) for
         * retried 5xx responses. Mirrors the Rust client's `MAX_BACKOFF` (30s).
         */
        const val MAX_BACKOFF_MS = 30_000L

        /**
         * The message of the [EkoDBHttpException] [countDocuments] throws when
         * the server has no `POST /api/count` route: an ekoDB server older
         * than 0.84.0.
         */
        internal const val COUNT_UNSUPPORTED_MESSAGE =
            "count requires ekoDB server 0.84.0 or later (POST /api/count is not available on this server)"

        /**
         * Clamp a server-supplied `Retry-After` (seconds) to `[0, MAX_RETRY_AFTER_SECONDS]`.
         * A missing/unparseable value defaults to 1s.
         */
        internal fun clampRetryAfterSeconds(rawSeconds: Long?): Long =
            (rawSeconds ?: 1L).coerceIn(0L, MAX_RETRY_AFTER_SECONDS)

        /**
         * Exponential backoff (milliseconds) for the given 0-based retry
         * attempt, clamped to `MAX_BACKOFF_MS`.
         */
        internal fun clampBackoffMs(attempt: Int): Long =
            (Math.pow(2.0, attempt.toDouble()) * 1000).toLong().coerceAtMost(MAX_BACKOFF_MS)
    }
}

/**
 * Batch operation result
 */
data class BatchResult(
    val successful: List<Record>,
    val failed: List<BatchError>
)

/**
 * Batch operation error
 */
data class BatchError(
    /** Input position, if the server returned an ID that uniquely identifies one input. */
    val index: Int?,
    val error: String,
    /** Record ID supplied by the server, when known. */
    val id: String? = null
)

/**
 * Rate limit information from the server.
 * Extracted from X-RateLimit-* response headers.
 */
data class RateLimitInfo(
    /** Maximum requests allowed per window */
    val limit: Int,
    /** Remaining requests in current window */
    val remaining: Int,
    /** Unix timestamp when the limit resets */
    val reset: Long
) {
    /** True if less than 10% of the rate limit quota remains. */
    fun isNearLimit(): Boolean {
        val threshold = (limit * 0.1).toInt()
        return remaining <= threshold
    }

    /** True if the rate limit has been exceeded. */
    fun isExceeded(): Boolean = remaining == 0

    /** Percentage of rate limit quota remaining (0.0 - 100.0). */
    fun remainingPercentage(): Double {
        if (limit == 0) return 0.0
        return (remaining.toDouble() / limit.toDouble()) * 100.0
    }
}

private class AdminStatusFailure(val status: Int) : Exception()

/**
 * Build the [EkoDBHttpException] for a failed call on an existing transaction
 * (commit, rollback, or a savepoint call). The server
 * answers `{"error", "transaction_id", "retryable"}`; a body that is not that
 * JSON keeps its raw text as the message (the status when it is blank), and an
 * absent or non-boolean flag is `false`.
 */
internal fun transactionHttpException(statusCode: Int, responseBody: String): EkoDBHttpException {
    val answer = try {
        Json.parseToJsonElement(responseBody) as? JsonObject
    } catch (e: kotlinx.serialization.SerializationException) {
        null
    }
    val serverMessage = (answer?.get("error") as? JsonPrimitive)?.takeIf { it.isString }?.content
    val retryable = (answer?.get("retryable") as? JsonPrimitive)?.takeUnless { it.isString }?.booleanOrNull ?: false
    val message = (serverMessage ?: responseBody.trim()).ifBlank { HttpStatusCode.fromValue(statusCode).toString() }
    return EkoDBHttpException(statusCode, responseBody, message, retryable)
}

/**
 * The text of a failed response's body (#408). The server encodes an error in the format the
 * request's `Accept` asks for, so on a MessagePack route the body is MessagePack. A body whose
 * `Content-Type` names MessagePack and that decodes as a map is rendered as JSON, so it reads like
 * the JSON answer for the same failure. Any other body is its text.
 */
internal suspend fun errorBodyText(response: HttpResponse): String {
    val contentType = response.headers[HttpHeaders.ContentType].orEmpty()
    if (!contentType.contains("msgpack", ignoreCase = true)) return response.bodyAsText()
    val bytes: ByteArray = response.body()
    val decoded = runCatching { msgpackToJsonElement(bytes) }.getOrNull()
    return if (decoded is JsonObject) decoded.toString() else String(bytes, Charsets.UTF_8)
}
