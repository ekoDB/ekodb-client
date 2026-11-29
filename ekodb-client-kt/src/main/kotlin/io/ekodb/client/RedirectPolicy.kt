package io.ekodb.client

import io.ktor.client.plugins.api.Send
import io.ktor.client.plugins.api.createClientPlugin
import io.ktor.client.request.HttpRequestBuilder
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpMethod
import io.ktor.http.Url
import io.ktor.http.takeFrom
import io.ktor.util.AttributeKey
import java.net.URI

/**
 * What the client does when a server answers a request with a redirect. Set it
 * with [EkoDBClient.Builder.redirectPolicy].
 *
 * Whatever the policy, the token exchange and the admin client never follow a
 * redirect, and a WebSocket upgrade is never redirected. A refused redirect is
 * an [EkoDBHttpException] carrying the redirect status, whose message names the
 * target without its user information, query or fragment. It is never retried.
 */
enum class RedirectPolicy {
    /**
     * Follow up to 10 redirects that stay on the origin (scheme, host and port)
     * of the request. A redirect that leaves the origin is refused, and so is a
     * 301, 302 or 303 answering anything other than GET or HEAD, which would
     * change the request: only a 307 or 308 keeps its method and body. The
     * server that answered with the redirect received the request and may
     * already have acted on it, so do not assume a refused write was not
     * applied. The default.
     */
    SAME_ORIGIN,

    /** Follow no redirect. */
    NEVER,
}

private const val TOKEN_REASON =
    "the token exchange is never redirected; set the base URL to the address the server answers on"

/**
 * A request that is never redirected, whatever the client's policy. A refusal
 * an admin client raises names the target's origin only ([originOnly]), because
 * an admin path can name a key.
 */
internal enum class UnredirectedRequest(val reason: String, val originOnly: Boolean) {
    /** The token exchange, whose body is the API key. */
    TOKEN_EXCHANGE(TOKEN_REASON, false),

    /** The token exchange of an admin client. */
    ADMIN_TOKEN_EXCHANGE(TOKEN_REASON, true),
    ADMIN("admin requests are never redirected; set the base URL to the address the server answers on", true),

    /**
     * A WebSocket upgrade, which carries the bearer token. [WebSocketClient]
     * marks it, because an upgrade to an http or https address keeps that scheme
     * when it is sent.
     */
    WEBSOCKET_UPGRADE("a WebSocket upgrade is never redirected; use the address the server answers on", false),
}

internal val unredirectedRequest = AttributeKey<UnredirectedRequest>("EkoDBUnredirectedRequest")

private const val MAX_REDIRECTS = 10
private val redirectStatuses = setOf(301, 302, 303, 307, 308)

// Following one of these may send another request than the one it answered: another method, or no body.
private val changingStatuses = setOf(301, 302, 303)
private val unchangedMethods = setOf(HttpMethod.Get, HttpMethod.Head)

internal class RedirectGuardConfig {
    var policy: RedirectPolicy = RedirectPolicy.SAME_ORIGIN
}

/**
 * Reads every redirect before anything else can follow it, and follows only one
 * that stays on the origin of the request and leaves its method and body as
 * they are. It is installed after the plugins a caller's client brings, so it
 * sits closest to the engine.
 */
internal val RedirectGuard = createClientPlugin("EkoDBRedirectGuard", ::RedirectGuardConfig) {
    val policy = pluginConfig.policy
    on(Send) { request ->
        val unredirected = request.attributes.getOrNull(unredirectedRequest)
        val origin = request.url.build()
        var call = proceed(request)
        var followed = 0
        while (call.response.status.value in redirectStatuses) {
            val status = call.response.status.value
            val location = call.response.headers[HttpHeaders.Location] ?: break
            val next = resolveLocation(request.url.buildString(), location)
            val nextUrl = next?.let { runCatching { Url(it.toString()) }.getOrNull() }
            val reason = when {
                unredirected != null -> unredirected.reason
                policy == RedirectPolicy.NEVER -> "the redirect policy follows no redirect"
                nextUrl == null -> "the server named an address that cannot be read"
                !sameOrigin(origin, nextUrl) ->
                    "the redirect leaves the origin of the request; " +
                        "set the base URL to the address the server answers on"
                status in changingStatuses && request.method !in unchangedMethods ->
                    "the redirect would change the request to a GET without its body; " +
                        "the server or a proxy in front of it must answer this address without that redirect"
                followed >= MAX_REDIRECTS -> "too many redirects"
                else -> null
            }
            if (reason != null || next == null) {
                val target = shownTarget(next, originOnly = unredirected?.originOnly == true)
                throw EkoDBHttpException(
                    status,
                    "",
                    "Refused to follow a redirect (HTTP $status) to $target: $reason",
                )
            }
            retarget(request, next)
            call = proceed(request)
            followed++
        }
        call
    }
}

/** The URL a `Location` header names, or null when it cannot be read. */
private fun resolveLocation(base: String, location: String): URI? =
    runCatching { URI(base).resolve(URI(location)) }.getOrNull()

private fun sameOrigin(a: Url, b: Url): Boolean =
    a.protocol.name.equals(b.protocol.name, ignoreCase = true) &&
        a.host.equals(b.host, ignoreCase = true) &&
        a.port == b.port

/**
 * A redirect target as an error may show it: no user information, query or
 * fragment. An admin target is shown as its origin alone, because an admin path
 * can name a key.
 */
private fun shownTarget(target: URI?, originOnly: Boolean): String {
    if (target == null) return "an unreadable address"
    val authority = target.rawAuthority?.substringAfterLast('@') ?: return "a ${target.scheme}: address"
    val path = if (originOnly) "" else target.rawPath.orEmpty()
    return "${target.scheme}://$authority$path"
}

/** Point a request at the target of a followed redirect; its method and body stay. */
private fun retarget(request: HttpRequestBuilder, target: URI) {
    request.url.parameters.clear()
    request.url.fragment = ""
    val authority = target.rawAuthority.substringAfterLast('@')
    val query = target.rawQuery?.let { "?$it" }.orEmpty()
    request.url.takeFrom("${target.scheme}://$authority${target.rawPath.orEmpty()}$query")
    request.url.user = null
    request.url.password = null
}
