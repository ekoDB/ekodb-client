package io.ekodb.client

import io.ktor.client.HttpClient
import io.ktor.client.HttpClientConfig
import io.ktor.client.plugins.HttpRequestRetry
import io.ktor.client.plugins.api.Send
import io.ktor.client.plugins.api.createClientPlugin
import io.ktor.client.plugins.pluginOrNull
import io.ktor.client.plugins.websocket.WebSocketException
import io.ktor.client.request.HttpRequestBuilder
import io.ktor.http.HttpHeaders
import io.ktor.util.AttributeKey
import java.net.URI
import java.net.http.WebSocketHandshakeException

private const val REASON =
    "redirects are not followed; use an address the server answers without a redirect"

/**
 * Set on a request whose refusal names the target's origin only, as an admin
 * client's does, because an admin path can name a key.
 */
internal val originOnlyRefusal = AttributeKey<Unit>("EkoDBOriginOnlyRefusal")

/**
 * Set on a WebSocket upgrade whose token can still be replaced: a 401 answer to
 * it is thrown as [RejectedUpgradeToken].
 */
internal val replaceableUpgradeToken = AttributeKey<Unit>("EkoDBReplaceableUpgradeToken")

/** The server answered 401 to an upgrade marked [replaceableUpgradeToken]. */
internal class RejectedUpgradeToken : Exception("The server refused the upgrade's token (HTTP 401)")

/** Named as text, so that matching it loads nothing where `java.net.http` does not exist. */
private const val JDK_HANDSHAKE_FAILURE = "java.net.http.WebSocketHandshakeException"

/**
 * Refuses every 3xx answer with an [EkoDBHttpException], before anything else
 * can follow it: it is installed after the plugins a caller's client brings, so
 * it sits closest to the engine. The token exchange carries the API key and
 * every other request the token, so no redirect is followed.
 */
internal val NoRedirects = createClientPlugin("EkoDBNoRedirects") {
    on(Send) { request ->
        val call = try {
            proceed(request)
        } catch (cause: Exception) {
            throw sendFailure(request, cause)
        }
        val status = call.response.status.value
        // Told apart here because the WebSocket plugin reports a refused
        // upgrade as text only.
        if (status == 401 && request.attributes.contains(replaceableUpgradeToken)) throw RejectedUpgradeToken()
        if (status in 300..399) throw redirectRefusal(request, status, call.response.headers[HttpHeaders.Location])
        call
    }
}

/** The refusal of a 3xx answer to [request] whose `Location` header is [location]. */
private fun redirectRefusal(request: HttpRequestBuilder, status: Int, location: String?): EkoDBHttpException {
    val target = location?.let { resolveLocation(request.url.buildString(), it) }
    val shown = shownTarget(target, originOnly = request.attributes.contains(originOnlyRefusal))
    return EkoDBHttpException(status, "", "Refused to follow a redirect (HTTP $status) to $shown: $REASON")
}

/**
 * What to throw for a send that failed with [cause]. The JDK engine throws its
 * own exception for a WebSocket upgrade answered with neither 101 nor 401, so
 * that answer is read from it: a 3xx is the redirect refusal, and any other
 * status is the WebSocket handshake failure Ktor reports for other engines.
 */
private fun sendFailure(request: HttpRequestBuilder, cause: Exception): Exception {
    if (cause.javaClass.name != JDK_HANDSHAKE_FAILURE) return cause
    val response = (cause as WebSocketHandshakeException).response
    val status = response.statusCode()
    if (status in 300..399) {
        return redirectRefusal(request, status, response.headers().firstValue(HttpHeaders.Location).orElse(null))
    }
    return WebSocketException("Handshake exception, expected status code 101 but was $status", cause)
}

/**
 * A copy of this client, on the same engine, that follows no redirect.
 * [configure] adds to the copy.
 */
internal fun HttpClient.refusingRedirects(configure: HttpClientConfig<*>.() -> Unit = {}): HttpClient {
    val retries = pluginOrNull(HttpRequestRetry) != null
    return config {
        followRedirects = false
        // A caller's retry plugin sees the refusal as a failed send: it must not send it again.
        if (retries) {
            install(HttpRequestRetry) {
                val callers = retryOnExceptionIf
                retryOnExceptionIf { request, cause ->
                    cause !is EkoDBHttpException && callers?.invoke(this, request, cause) == true
                }
            }
        }
        configure()
        install(NoRedirects)
    }
}

/** The URL a `Location` header names, or null when it cannot be read. */
private fun resolveLocation(base: String, location: String): URI? =
    runCatching { URI(base).resolve(URI(location)) }.getOrNull()

/**
 * A redirect target as an error may show it: no user information, query or
 * fragment, and with [originOnly] no path.
 */
private fun shownTarget(target: URI?, originOnly: Boolean): String {
    if (target == null) return "an unreadable address"
    val authority = target.rawAuthority?.substringAfterLast('@') ?: return "a ${target.scheme}: address"
    val path = if (originOnly) "" else target.rawPath.orEmpty()
    return "${target.scheme}://$authority$path"
}
