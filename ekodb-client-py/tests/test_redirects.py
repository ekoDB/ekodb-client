"""No request follows a redirect, through the binding's real HTTP boundary (#438).

The token exchange carries the API key in its body and every other call carries
a bearer token. Each request path is answered with each redirect status, pointing
at the same origin and at another one. All mock servers listen on ephemeral
ports.
"""

import json
import threading
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import pytest

from ekodb_client import ApiError, Client
from ekodb_client.admin import AdminClient

API_KEY = "mock-api-key"
TOKEN = "mock-bearer-token"
STATUSES = [301, 302, 303, 307, 308]
TARGETS = ["same origin", "other origin"]
# Why every redirect is refused.
REASON = (
    "redirects are not followed; use an address the server answers without a redirect"
)
PERMISSIONS = json.dumps({"admin": True, "collections": {}, "kv": []})
ACCEPTED = json.dumps({"token": "stolen", "collections": []})


@contextmanager
def serve(answer):
    """Serve `answer(path, earlier) -> (status, location, body)`.

    Yields `(base_url, seen)`, where `seen` gains the path of each request.
    """
    seen = []

    class Handler(BaseHTTPRequestHandler):
        # A WebSocket handshake needs an HTTP/1.1 answer.
        protocol_version = "HTTP/1.1"

        def log_message(self, *_):
            pass

        def handle_any(self):
            length = int(self.headers.get("Content-Length") or 0)
            if length:
                self.rfile.read(length)
            path = self.path.split("?")[0]
            earlier = seen.count(path)
            seen.append(path)
            status, location, text = answer(path, earlier)
            payload = text.encode()
            self.send_response(status)
            if location:
                self.send_header("Location", location)
            # A throttled request is sent again at once.
            if status == 429:
                self.send_header("Retry-After", "0")
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(payload)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(payload)

        do_GET = do_POST = do_PUT = do_PATCH = do_DELETE = handle_any

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    # Many servers are started: shutdown() waits out one poll interval.
    thread = threading.Thread(
        target=server.serve_forever, kwargs={"poll_interval": 0.01}, daemon=True
    )
    thread.start()
    try:
        yield f"http://127.0.0.1:{server.server_address[1]}", seen
    finally:
        server.shutdown()
        server.server_close()
        thread.join()


def token_reply():
    return 200, None, json.dumps({"token": TOKEN})


# How many requests the server receives when the redirect ends the call, by which
# request of the call is answered with it.
REQUESTS = {
    "token exchange": 1,
    "request": 2,
    "refresh": 3,
    "after discovery": 3,
    "retried": 3,
    "resent": 4,
}


def reply_at(at, path, earlier, moved):
    exchange = path == "/api/auth/token"
    if at == "token exchange":
        return moved
    if at == "refresh":
        if not exchange:
            return 401, None, ""
        return token_reply() if earlier == 0 else moved
    if exchange:
        return token_reply()
    if at == "after discovery" and path == "/api/auth/keys/me/permissions":
        return 200, None, PERMISSIONS
    if at in ("resent", "retried") and earlier == 0:
        return (401 if at == "resent" else 429), None, ""
    return moved


@contextmanager
def redirecting(status, to, at):
    """A server that redirects the request `at` names.

    Yields `(url, seen, received, target)`: what the server and the server of
    another origin received, and the origin the redirect points at.
    """
    with serve(lambda path, earlier: (200, None, ACCEPTED)) as (other, received):
        origin = []

        def answer(path, earlier):
            if path == "/moved":
                return 200, None, ACCEPTED
            named = origin[0] if to == "same origin" else other
            host = named.removeprefix("http://")
            location = (
                f"http://someone:hunter2@{host}" "/moved?q=query-secret#fragment-secret"
            )
            return reply_at(at, path, earlier, (status, location, ""))

        with serve(answer) as (url, seen):
            origin.append(url)
            target = url if to == "same origin" else other
            yield url, seen, received, target


def client(url, **options):
    return Client.new(
        url,
        API_KEY,
        should_retry=True,
        max_retries=3,
        timeout_secs=10,
        **options,
    )


def check(condition, failure):
    """Fail with `failure` alone: no value or message is printed."""
    if not condition:
        pytest.fail(failure, pytrace=False)


def assert_refusal(message, status, target, case):
    """Fail naming the case and what is wrong; the message is not printed."""
    refusal = f"Refused to follow a redirect (HTTP {status}) to {target}: {REASON}"
    check(refusal in message, f"{case}: not the refusal")
    for secret in ("someone", "hunter2", "query-secret", "fragment-secret", API_KEY):
        check(secret not in message, f"{case}: the refusal leaked a secret")


def assert_not_followed(seen, received, at, case):
    check("/moved" not in seen, f"{case}: the target was asked")
    check(received == [], f"{case}: the other origin was asked")
    check(len(seen) == REQUESTS[at], f"{case}: sent again")


async def subscribe_websocket(sdk, url):
    socket = await sdk.websocket(url.replace("http://", "ws://"))
    await socket.subscribe("things")


# One request path of the data client each.
CALLS = {
    "GET": lambda sdk: sdk.list_collections(),
    "POST find": lambda sdk: sdk.find("things"),
    "POST insert": lambda sdk: sdk.insert("things", {"kept": "yes"}),
    "PUT": lambda sdk: sdk.update("things", "one", {"kept": "yes"}),
    "PATCH": lambda sdk: sdk.toggle_forgotten_message("chat", "message", True),
    "DELETE": lambda sdk: sdk.delete("things", "one"),
    "chat stream": lambda sdk: sdk.chat_message_stream("chat", "hi"),
    "completion stream": lambda sdk: sdk.raw_completion_stream("system", "hi"),
    "completion stream with progress": lambda sdk: (
        sdk.raw_completion_stream_with_progress("system", "hi", lambda token: None)
    ),
    "SSE": lambda sdk: sdk.subscribe_sse("things"),
}


@pytest.mark.asyncio
@pytest.mark.parametrize("to", TARGETS)
@pytest.mark.parametrize("status", STATUSES)
async def test_no_data_request_follows_a_redirect(status, to):
    for case, call in CALLS.items():
        with redirecting(status, to, "request") as (url, seen, received, target):
            with pytest.raises(ApiError) as caught:
                await call(client(url))

            assert caught.value.status == status, case
            assert caught.value.retryable is False, case
            assert_refusal(str(caught.value), status, f"{target}/moved", case)
            assert_not_followed(seen, received, "request", case)


@pytest.mark.asyncio
@pytest.mark.parametrize("to", TARGETS)
@pytest.mark.parametrize("status", STATUSES)
async def test_no_token_exchange_resend_or_retry_follows_a_redirect(status, to):
    for at, name in (
        ("token exchange", "GET"),
        ("token exchange", "POST insert"),
        ("token exchange", "SSE"),
        ("refresh", "GET"),
        ("refresh", "POST insert"),
        ("resent", "GET"),
        ("resent", "POST insert"),
        ("retried", "GET"),
        ("retried", "POST insert"),
    ):
        case = f"{at} {name}"
        with redirecting(status, to, at) as (url, seen, received, target):
            with pytest.raises(ApiError) as caught:
                await CALLS[name](client(url))

            assert caught.value.status == status, case
            assert_refusal(str(caught.value), status, f"{target}/moved", case)
            assert_not_followed(seen, received, at, case)


@pytest.mark.asyncio
@pytest.mark.parametrize("to", TARGETS)
@pytest.mark.parametrize("status", STATUSES)
async def test_a_websocket_upgrade_follows_no_redirect(status, to):
    with redirecting(status, to, "request") as (url, seen, received, target):
        with pytest.raises(ApiError) as caught:
            await subscribe_websocket(client(url), url)

        assert caught.value.status == status
        assert_refusal(str(caught.value), status, f"{target}/moved", "WebSocket")
        assert_not_followed(seen, received, "request", "WebSocket")


@pytest.mark.asyncio
@pytest.mark.parametrize("status", STATUSES)
async def test_a_websocket_opened_with_an_http_address_sends_nothing(status):
    # Not a WebSocket address: no upgrade is sent, so nothing can be redirected.
    with redirecting(status, "same origin", "request") as (url, seen, received, _):
        socket = await client(url).websocket(url)
        with pytest.raises(Exception) as caught:
            await socket.subscribe("things")

        check(
            "URL scheme not supported" in str(caught.value),
            "the failure does not name the scheme",
        )
        # Only the token exchange reached the server.
        assert seen == ["/api/auth/token"]
        assert received == []


@pytest.mark.asyncio
@pytest.mark.parametrize("to", TARGETS)
@pytest.mark.parametrize("status", STATUSES)
async def test_a_health_probe_follows_no_redirect(status, to):
    with redirecting(status, to, "token exchange") as (url, seen, received, target):
        sdk = client(url)
        with pytest.raises(ApiError) as caught:
            await sdk.health()
        snapshot = await sdk.health_status()

        assert caught.value.status == status
        assert_refusal(str(caught.value), status, f"{target}/moved", "health")
        assert snapshot.reachable is False
        check("/moved" not in seen, "the target was asked")
        check(received == [], "the other origin was asked")
        # One probe each.
        check(len(seen) == 2, "sent again")


@pytest.mark.asyncio
async def test_a_failed_health_probe_is_not_a_refusal():
    with serve(lambda path, earlier: (500, None, "")) as (url, _):
        sdk = client(url)

        assert await sdk.health() is False
        assert (await sdk.health_status()).reachable is False


# One request path of the admin client each: which request is redirected, and the
# call.
ADMIN_CALLS = [
    ("token exchange", "GET", lambda admin: admin.list_api_keys()),
    ("refresh", "GET", lambda admin: admin.list_api_keys()),
    ("request", "GET", lambda admin: admin.list_api_keys()),
    ("request", "POST", lambda admin: admin.create_api_key({})),
    ("request", "DELETE", lambda admin: admin.revoke_api_key("a-key-to-revoke")),
    # The permission route discovery itself.
    ("request", "discovery", lambda admin: admin.get_permissions()),
    (
        "after discovery",
        "PUT",
        lambda admin: admin.put_api_key_kv_permissions(
            {"key_id": "me", "prefix": "session:", "read": True, "write": False}
        ),
    ),
    (
        "after discovery",
        "PATCH",
        lambda admin: admin.patch_api_key_kv_permissions(
            {"key_id": "me", "prefix": "session:", "read": True}
        ),
    ),
    ("resent", "GET", lambda admin: admin.list_api_keys()),
]


@pytest.mark.asyncio
@pytest.mark.parametrize("to", TARGETS)
@pytest.mark.parametrize("status", STATUSES)
async def test_no_admin_request_follows_a_redirect(status, to):
    for at, name, call in ADMIN_CALLS:
        case = f"{at} {name}"
        with redirecting(status, to, at) as (url, seen, received, target):
            with pytest.raises(RuntimeError) as caught:
                await call(AdminClient(url, API_KEY))

            # An admin refusal names the target's origin and no path.
            assert_refusal(str(caught.value), status, f"{target}/", case)
            assert_not_followed(seen, received, at, case)


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [300, 301, 304, 308])
async def test_any_3xx_is_refused(status):
    def answer(path, earlier):
        if path == "/api/auth/token":
            return token_reply()
        return status, None, ""

    with serve(answer) as (url, seen):
        with pytest.raises(ApiError) as caught:
            await client(url).list_collections()

        assert caught.value.status == status
        assert_refusal(str(caught.value), status, "an unreadable address", "data")
        assert len(seen) == 2


def test_there_is_no_option_to_follow_redirects():
    with pytest.raises(TypeError):
        Client.new("http://127.0.0.1:1", API_KEY, follow_redirects=True)


@pytest.mark.asyncio
async def test_the_cached_token_is_read_without_a_request():
    # A JWT whose `exp` claim is one second after the epoch, so it has expired.
    expired = "mock.eyJleHAiOjF9.signature"

    def answer(path, earlier):
        if earlier == 0:
            return 200, None, json.dumps({"token": expired})
        return 500, None, ""

    with serve(answer) as (url, seen):
        sdk = Client.new(url, API_KEY, should_retry=False, timeout_secs=10)

        assert await sdk.cached_token() is None
        check(len(seen) == 0, "asked before any exchange")

        await sdk.refresh_token()
        # Returned as cached, although it has expired.
        assert await sdk.cached_token() == expired
        check(len(seen) == 1, "asked to read the token")

        # A request refreshes the expired token; the failure leaves it cached.
        with pytest.raises(Exception):
            await sdk.list_collections()
        assert await sdk.cached_token() == expired
        check(len(seen) == 2, "asked to read the token")

        # refresh_token() clears the cache before it asks.
        with pytest.raises(Exception):
            await sdk.refresh_token()
        assert await sdk.cached_token() is None
        check(len(seen) == 3, "asked after a failed refresh")
