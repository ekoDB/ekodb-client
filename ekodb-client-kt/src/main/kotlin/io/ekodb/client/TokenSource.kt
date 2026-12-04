package io.ekodb.client

/**
 * A caller-supplied source of bearer tokens: the alternative to an API key.
 *
 * Use it when another service issues and renews the token, so this application
 * never holds the API key. The client calls it when it has no token, when the
 * cached one is within 60 seconds of its `exp` claim, and once after a request
 * is answered 401, which is then sent once more. It never calls
 * `/api/auth/token`. If the source throws, or returns a blank token, the call
 * fails with a [TokenSourceException]: there is no other credential to fall
 * back on. REST, streaming and WebSocket connections all take their token from
 * it, each [WebSocketClient.connect] included.
 *
 * A token with no readable `exp` claim is kept for one hour, or until a 401.
 * After a 401 the source is called again, so it should return a token other
 * than the one it last gave. A source must not call the client it was given
 * to.
 */
typealias TokenSource = suspend () -> String

/**
 * A [TokenSource] threw or returned a blank token. The call that needed the
 * token fails with this and is not retried. The message never carries a token.
 */
class TokenSourceException internal constructor(message: String, cause: Throwable? = null) :
    IllegalStateException(message, cause)

/** Ask [source] for a token: whatever it throws, and a blank answer, is a [TokenSourceException]. */
internal suspend fun askTokenSource(source: TokenSource): String {
    val token = try {
        source()
    } catch (e: kotlinx.coroutines.CancellationException) {
        throw e
    } catch (e: Exception) {
        throw TokenSourceException("Token source failed: ${e.message ?: e::class.simpleName}", e)
    }
    if (token.isBlank()) throw TokenSourceException("Token source returned an empty token")
    return token
}
