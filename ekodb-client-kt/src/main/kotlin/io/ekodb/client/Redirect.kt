package io.ekodb.client

import io.ktor.client.HttpClient
import io.ktor.client.HttpClientConfig
import io.ktor.client.plugins.HttpRequestRetry
import io.ktor.client.plugins.api.Send
import io.ktor.client.plugins.api.createClientPlugin
import io.ktor.client.plugins.pluginOrNull
import io.ktor.http.HttpHeaders
import io.ktor.util.AttributeKey
import java.net.URI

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

/**
 * Refuses every 3xx answer with an [EkoDBHttpException], before anything else
 * can follow it: it is installed after the plugins a caller's client brings, so
 * it sits closest to the engine. The token exchange carries the API key and
 * every other request the token, so no redirect is followed.
 */
internal val NoRedirects = createClientPlugin("EkoDBNoRedirects") {
    on(Send) { request ->
        val call = proceed(request)
        val status = call.response.status.value
        // Told apart here because the WebSocket plugin reports a refused
        // upgrade as text only.
        if (status == 401 && request.attributes.contains(replaceableUpgradeToken)) throw RejectedUpgradeToken()
        if (status in 300..399) {
            val target = call.response.headers[HttpHeaders.Location]
                ?.let { resolveLocation(request.url.buildString(), it) }
            val shown = shownTarget(target, originOnly = request.attributes.contains(originOnlyRefusal))
            throw EkoDBHttpException(status, "", "Refused to follow a redirect (HTTP $status) to $shown: $REASON")
        }
        call
    }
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
