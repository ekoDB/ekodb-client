"""Redirect handling through the binding's real HTTP boundary (#438).

The token exchange carries the API key in its body and every other call carries
a bearer token, so a redirect is followed only on the origin of the request and
never for the token exchange. Both mock servers listen on ephemeral ports.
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
SECRETS = ("someone", "hunter2", "query-secret", "fragment-secret", API_KEY)


@contextmanager
def serve(answer):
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

        do_GET = do_POST = do_PUT = do_DELETE = handle_any

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        yield f"http://127.0.0.1:{server.server_address[1]}", seen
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


def assert_refused(message, status, target):
    assert str(status) in message
    assert f"{target}/moved" in message
    for secret in SECRETS:
        assert secret not in message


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

            assert received == []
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

            assert received == []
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
                assert location in str(caught.value)

            assert received == []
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
async def test_follow_redirects_false_follows_nothing():
    with redirecting_data(307, "/moved") as (url, seen):
        with pytest.raises(ApiError) as caught:
            await client(url, follow_redirects=False).list_collections()

        assert caught.value.status == 307
        assert f"{url}/moved" in str(caught.value)
        assert "the redirect policy follows no redirect" in str(caught.value)
        assert hits(seen, "/moved") == 0


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [307, 308])
async def test_a_websocket_upgrade_never_follows_a_redirect(status):
    with other_server() as (target, received):
        with redirecting_data(status, with_secrets(target)) as (url, seen):
            socket = await client(url).websocket(url.replace("http://", "ws://"))
            with pytest.raises(ApiError) as caught:
                await socket.subscribe("things")

            assert received == []
            assert caught.value.status == status
            assert_refused(str(caught.value), status, target)
            assert hits(seen, "/api/ws") == 1


@pytest.mark.asyncio
@pytest.mark.parametrize("status", [307, 308])
async def test_an_admin_client_never_re_sends_the_key(status):
    with other_server() as (target, received):
        location = with_secrets(target)
        with serve(lambda path, earlier: (status, location, "")) as (url, seen):
            with pytest.raises(RuntimeError) as caught:
                await AdminClient(url, API_KEY).list_api_keys()
            assert_refused(str(caught.value), status, target)
            assert hits(seen, "/api/auth/token") == 1

        with redirecting_data(status, location) as (url, seen):
            with pytest.raises(RuntimeError) as caught:
                await AdminClient(url, API_KEY).create_api_key({})
            message = str(caught.value)
            assert str(status) in message and f"{target}/:" in message
            for secret in (*SECRETS, "/moved"):
                assert secret not in message
            assert hits(seen, "/api/auth/register") == 1

        assert received == []
