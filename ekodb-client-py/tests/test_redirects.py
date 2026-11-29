"""Redirect handling through the binding's real HTTP boundary (#438).

The token exchange carries the API key in its body and every other call carries
a bearer token, so a redirect is followed only on the origin of the request and
never for the token exchange. Both mock servers listen on ephemeral ports.
"""

import json
import socket
import threading
from contextlib import contextmanager, suppress
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import pytest

from ekodb_client import ApiError, Client
from ekodb_client.admin import AdminClient

API_KEY = "mock-api-key"
TOKEN = "mock-bearer-token"


class ServerV6(ThreadingHTTPServer):
    address_family = socket.AF_INET6


@contextmanager
def serve(answer, host="127.0.0.1"):
    """Serve `answer(path, earlier) -> (status, location, body)`.

    Yields `(base_url, seen)`, where `seen` gains one
    `(method, path, authorization, body)` entry per request.
    """
    seen = []

    class Handler(BaseHTTPRequestHandler):
        # A WebSocket handshake needs an HTTP/1.1 answer.
        protocol_version = "HTTP/1.1"

        def log_message(self, *_):
            pass

        def handle_any(self):
            length = int(self.headers.get("Content-Length") or 0)
            body = self.rfile.read(length).decode(errors="replace") if length else ""
            path = self.path.split("?")[0]
            earlier = sum(1 for request in seen if request[1] == path)
            seen.append((self.command, path, self.headers.get("Authorization"), body))
            status, location, text = answer(path, earlier)
            payload = text.encode()
            self.send_response(status)
            if location:
                self.send_header("Location", location)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(payload)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(payload)

        do_GET = do_POST = do_PUT = do_PATCH = do_DELETE = handle_any

    kind = ServerV6 if ":" in host else ThreadingHTTPServer
    server = kind((host, 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        named = f"[{host}]" if ":" in host else host
        yield f"http://{named}:{server.server_address[1]}", seen
    finally:
        server.shutdown()
        server.server_close()
        thread.join()


def token_reply():
    return 200, None, json.dumps({"token": TOKEN})


def other_server():
    """A second server that would accept whatever is sent to it."""
    return serve(
        lambda path, earlier: (
            200,
            None,
            json.dumps({"token": "stolen", "collections": []}),
        )
    )


def with_secrets(url):
    host = url.removeprefix("http://")
    return f"http://someone:hunter2@{host}/moved?q=query-secret#fragment-secret"


def redirecting_data(status, location):
    return serve(
        lambda path, earlier: (
            token_reply() if path == "/api/auth/token" else (status, location, "")
        )
    )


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


def assert_names(message, status, target):
    check(str(status) in message, f"the refusal does not name status {status}")
    check(target in message, "the refusal does not name the target")


def assert_no_leak(message, path_too=False):
    """Fail naming the kind of a leak; every failure text is a literal."""
    check("someone" not in message, "the refusal leaked the user name")
    check("hunter2" not in message, "the refusal leaked the user information")
    check("query-secret" not in message, "the refusal leaked the query")
    check("fragment-secret" not in message, "the refusal leaked the fragment")
    check(API_KEY not in message, "the refusal leaked the API key")
    check(not path_too or "/moved" not in message, "the refusal leaked the path")


def assert_refused(message, status, target):
    assert_names(message, status, f"{target}/moved")
    assert_no_leak(message)


def assert_refused_admin(message, status, target):
    """An admin refusal names the target's origin and no path."""
    assert_names(message, status, f"{target}/:")
    assert_no_leak(message, path_too=True)


def hits(seen, path):
    return sum(1 for request in seen if request[1] == path)


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [301, 302, 303, 307, 308])
async def test_the_token_exchange_never_follows_a_redirect(status):
    with other_server() as (target, received):
        location = with_secrets(target)
        with serve(lambda path, earlier: (status, location, "")) as (url, seen):
            with pytest.raises(ApiError) as caught:
                await client(url).list_collections()

            check(received == [], "the target was asked")
            assert caught.value.status == status
            assert caught.value.retryable is False
            assert_refused(str(caught.value), status, target)
            assert hits(seen, "/api/auth/token") == 1


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [307, 308])
async def test_a_refresh_after_a_401_never_follows_a_redirect(status):
    with other_server() as (target, received):
        location = with_secrets(target)

        def answer(path, earlier):
            if path != "/api/auth/token":
                return 401, None, ""
            return token_reply() if earlier == 0 else (status, location, "")

        with serve(answer) as (url, seen):
            with pytest.raises(ApiError) as caught:
                await client(url).list_collections()

            check(received == [], "the target was asked")
            assert_refused(str(caught.value), status, target)
            assert hits(seen, "/api/auth/token") == 2


@pytest.mark.asyncio
@pytest.mark.parametrize("host", ["127.0.0.1", "localhost"])
async def test_a_redirect_to_another_origin_is_refused(host):
    with other_server() as (target, received):
        location = target.replace("127.0.0.1", host) + "/moved"
        with redirecting_data(307, location) as (url, seen):
            sdk = client(url)
            for call in (sdk.list_collections, lambda: sdk.subscribe_sse("things")):
                with pytest.raises(ApiError) as caught:
                    await call()
                assert caught.value.status == 307
                assert_names(str(caught.value), 307, location)

            check(received == [], "the target was asked")
            assert hits(seen, "/api/collections") == 1


@pytest.mark.asyncio
async def test_a_redirect_on_the_same_origin_is_followed_by_default():
    def answer(path, earlier):
        if path == "/api/auth/token":
            return token_reply()
        if path == "/moved":
            return 200, None, json.dumps({"collections": ["things"]})
        return 307, "/moved", ""

    with serve(answer) as (url, seen):
        assert await client(url).list_collections() == ["things"]
        moved = [request for request in seen if request[1] == "/moved"]
        assert [request[2] for request in moved] == [f"Bearer {TOKEN}"]


@pytest.mark.asyncio
async def test_a_redirect_loop_stops_after_ten():
    with redirecting_data(307, "/api/collections") as (url, seen):
        with pytest.raises(ApiError) as caught:
            await client(url).list_collections()

        check(
            "too many redirects" in str(caught.value),
            "the refusal does not say the limit was reached",
        )
        assert hits(seen, "/api/collections") == 11


@pytest.mark.asyncio
async def test_follow_redirects_false_follows_nothing():
    with redirecting_data(307, "/moved") as (url, seen):
        with pytest.raises(ApiError) as caught:
            await client(url, follow_redirects=False).list_collections()

        assert caught.value.status == 307
        assert_names(str(caught.value), 307, f"{url}/moved")
        check(
            "the redirect policy follows no redirect" in str(caught.value),
            "the refusal does not say why",
        )
        assert hits(seen, "/moved") == 0


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [307, 308])
async def test_a_websocket_upgrade_never_follows_a_redirect(status):
    with other_server() as (target, received):
        with redirecting_data(status, with_secrets(target)) as (url, seen):
            socket = await client(url).websocket(url.replace("http://", "ws://"))
            with pytest.raises(ApiError) as caught:
                await socket.subscribe("things")

            check(received == [], "the target was asked")
            assert caught.value.status == status
            assert_refused(str(caught.value), status, target)
            assert hits(seen, "/api/ws") == 1


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [301, 302, 303, 307, 308])
async def test_an_admin_client_never_re_sends_the_key(status):
    with other_server() as (target, received):
        location = with_secrets(target)
        with serve(lambda path, earlier: (status, location, "")) as (url, seen):
            with pytest.raises(RuntimeError) as caught:
                await AdminClient(url, API_KEY).list_api_keys()
            assert_refused_admin(str(caught.value), status, target)
            assert hits(seen, "/api/auth/token") == 1

        def refreshed(path, earlier):
            if path != "/api/auth/token":
                return 401, None, ""
            return token_reply() if earlier == 0 else (status, location, "")

        with serve(refreshed) as (url, seen):
            with pytest.raises(RuntimeError) as caught:
                await AdminClient(url, API_KEY).list_api_keys()
            assert_refused_admin(str(caught.value), status, target)
            assert hits(seen, "/api/auth/token") == 2

        with redirecting_data(status, location) as (url, seen):
            with pytest.raises(RuntimeError) as caught:
                await AdminClient(url, API_KEY).create_api_key({})
            assert_refused_admin(str(caught.value), status, target)
            assert hits(seen, "/api/auth/register") == 1

        check(received == [], "the target was asked")


def moved_to(location):
    """Redirect `/api/collections` to `location(port)`, answered at `/moved`."""
    port = []

    def answer(path, earlier):
        if path == "/api/auth/token":
            return token_reply()
        if path == "/moved":
            return 200, None, json.dumps({"collections": ["things"]})
        return 307, location(port[0]), ""

    return answer, port


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "host, asked, location",
    [
        ("127.0.0.1", "localhost", "http://LOCALHOST:{port}/moved"),
        ("::1", "[::1]", "http://[0:0:0:0:0:0:0:1]:{port}/moved"),
    ],
    ids=["host case", "IPv6 literal"],
)
async def test_another_spelling_of_the_origin_is_followed(host, asked, location):
    answer, port = moved_to(lambda port: location.format(port=port))
    with serve(answer, host) as (url, seen):
        port.append(url.rsplit(":", 1)[1])

        sdk = client(f"http://{asked}:{port[0]}")

        assert await sdk.list_collections() == ["things"]


@pytest.mark.asyncio
async def test_a_data_redirect_from_http_to_https_is_refused():
    answer, port = moved_to(lambda port: f"https://127.0.0.1:{port}/moved")
    with serve(answer) as (url, seen):
        port.append(url.rsplit(":", 1)[1])

        with pytest.raises(ApiError) as caught:
            await client(url).list_collections()

        assert_names(str(caught.value), 307, f"https://127.0.0.1:{port[0]}/moved")
        assert hits(seen, "/moved") == 0


def changing_requests(sdk):
    """A request of each method other than GET the client sends, a POST that
    reads and one that streams its answer included."""
    return [
        ("POST find", lambda: sdk.find("things")),
        ("POST insert", lambda: sdk.insert("things", {"kept": "yes"})),
        ("PUT", lambda: sdk.update("things", "one", {"kept": "yes"})),
        ("PATCH", lambda: sdk.toggle_forgotten_message("chat", "message", True)),
        ("DELETE", lambda: sdk.delete("things", "one")),
        ("POST stream", lambda: sdk.chat_message_stream("chat", "hi")),
    ]


# The reason of a refused redirect that would change the request.
WOULD_CHANGE = (
    "the redirect would change the request to a GET without its body; "
    "the server or a proxy in front of it must answer this address without that "
    "redirect"
)


def moved_within(status):
    """Redirect every route but the token exchange to `/moved` on its origin."""

    def answer(path, earlier):
        if path == "/api/auth/token":
            return token_reply()
        if path == "/moved":
            return 200, None, "{}"
        return status, "/moved", ""

    return serve(answer)


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [301, 302, 303])
async def test_a_redirect_that_would_change_the_request_is_refused(status):
    with moved_within(status) as (url, seen):
        requests = changing_requests(client(url))
        for name, request in requests:
            with pytest.raises(ApiError) as caught:
                await request()

            assert caught.value.status == status, name
            assert caught.value.retryable is False, name
            assert_names(str(caught.value), status, f"{url}/moved")
            check(
                WOULD_CHANGE in str(caught.value),
                f"{name}: the refusal does not say why",
            )

        check(hits(seen, "/moved") == 0, "the target was asked")
        sent = [entry for entry in seen if entry[1] != "/api/auth/token"]
        check(len(sent) == len(requests), "a request was sent again")


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [307, 308])
async def test_a_307_or_308_on_the_same_origin_keeps_the_method_and_body(status):
    with moved_within(status) as (url, seen):
        requests = changing_requests(client(url))
        for _, request in requests:
            # The answers are not read: what the target received is asserted.
            with suppress(Exception):
                await request()

        asked = [
            entry for entry in seen if entry[1] not in ("/moved", "/api/auth/token")
        ]
        moved = [entry for entry in seen if entry[1] == "/moved"]
        assert len(asked) == len(requests)
        assert len(moved) == len(requests)
        for (method, _, _, body), again in zip(asked, moved):
            # A DELETE has no body; every other request here has one.
            assert (body == "") == (method == "DELETE"), method
            assert again == (method, "/moved", f"Bearer {TOKEN}", body), method


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [301, 302, 303])
async def test_a_get_follows_a_redirect_on_the_same_origin(status):
    def answer(path, earlier):
        if path == "/api/auth/token":
            return token_reply()
        if path == "/moved":
            return 200, None, json.dumps({"collections": ["things"]})
        return status, "/moved", ""

    with serve(answer) as (url, seen):
        assert await client(url).list_collections() == ["things"]
        assert [entry[0] for entry in seen if entry[1] == "/moved"] == ["GET"]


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


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [301, 302, 303, 307, 308])
async def test_a_websocket_opened_with_an_http_address_sends_nothing(status):
    # Not a WebSocket address: no upgrade is sent, so nothing can be redirected.
    with moved_within(status) as (url, seen):
        socket = await client(url).websocket(url)
        with pytest.raises(Exception) as caught:
            await socket.subscribe("things")

        check(
            "URL scheme not supported" in str(caught.value),
            "the failure does not name the scheme",
        )
        # Only the token exchange reached the server.
        assert [entry[1] for entry in seen] == ["/api/auth/token"]
