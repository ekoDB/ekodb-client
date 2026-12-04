"""A client that takes its tokens from a caller's source, not an API key.

Every test goes through the binding's real HTTP boundary: a server on an
ephemeral port records the path and the `Authorization` header of each request
it receives, and answers as the test says.
"""

import asyncio
import base64
import json
import socket
import threading
import time
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import pytest

from ekodb_client import ApiError, Client

EXCHANGE = "/api/auth/token"
COLLECTIONS = json.dumps({"collections": []})
STREAM = 'data: {"token": "Hel"}\n\ndata: {"token": "lo"}\n\n'
FAR = 3600


def jwt(label, expires_in=FAR):
    """A token shaped like a JWT whose `exp` is `expires_in` seconds away."""
    claims = {"exp": int(time.time()) + expires_in, "label": label}
    body = base64.urlsafe_b64encode(json.dumps(claims).encode()).rstrip(b"=")
    return f"header.{body.decode()}.signature-{label}"


def bearer(token):
    return f"Bearer {token}"


class Source:
    """A token source that hands out `tokens` in order and counts its calls."""

    def __init__(self, *tokens):
        self.tokens = list(tokens)
        self.asked = 0

    def __call__(self):
        self.asked += 1
        answer = self.tokens[min(self.asked, len(self.tokens)) - 1]
        if isinstance(answer, Exception):
            raise answer
        return answer


@contextmanager
def serve(answer):
    """Serve `answer(path, authorization) -> (status, body)`.

    Yields `(base_url, seen)`, where `seen` gains `(path, authorization)` for
    each request received.
    """
    seen = []

    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, *_):
            pass

        def handle_any(self):
            length = int(self.headers.get("Content-Length") or 0)
            if length:
                self.rfile.read(length)
            path = self.path.split("?")[0]
            authorization = self.headers.get("Authorization")
            seen.append((path, authorization))
            status, text = answer(path, authorization)
            payload = text.encode()
            self.send_response(status)
            kind = "text/event-stream" if text == STREAM else "application/json"
            self.send_header("Content-Type", kind)
            self.send_header("Content-Length", str(len(payload)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(payload)

        do_GET = do_POST = do_PUT = do_PATCH = do_DELETE = handle_any

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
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


def accepting(*tokens, body=COLLECTIONS):
    """Answer 200 to a request carrying one of `tokens`, and 401 to any other."""
    accepted = {bearer(token) for token in tokens}

    def answer(_, authorization):
        return (200, body) if authorization in accepted else (401, "")

    return answer


def client(url, source):
    return Client.new(url, should_retry=False, timeout_secs=10, token_source=source)


def paths(seen):
    return [path for path, _ in seen]


@pytest.mark.asyncio
async def test_the_sources_token_is_sent_and_the_exchange_is_never_requested():
    token = jwt("only")
    source = Source(token)
    with serve(accepting(token)) as (url, seen):
        sdk = client(url, source)

        assert await sdk.list_collections() == []
        assert await sdk.list_collections() == []

        assert seen == [("/api/collections", bearer(token))] * 2
        assert EXCHANGE not in paths(seen)
        # One token serves both requests.
        assert source.asked == 1
        assert await sdk.cached_token() == token


@pytest.mark.asyncio
async def test_an_async_source_is_awaited():
    token = jwt("awaited")
    asked = []

    async def source():
        asked.append(1)
        return token

    with serve(accepting(token)) as (url, seen):
        assert await client(url, source).list_collections() == []

        assert seen == [("/api/collections", bearer(token))]
        assert len(asked) == 1


@pytest.mark.asyncio
async def test_a_401_asks_the_source_once_and_sends_the_request_once_more():
    first, second = jwt("first"), jwt("second")
    source = Source(first, second)
    with serve(accepting(second)) as (url, seen):
        assert await client(url, source).list_collections() == []

        assert seen == [
            ("/api/collections", bearer(first)),
            ("/api/collections", bearer(second)),
        ]
        assert source.asked == 2


@pytest.mark.asyncio
async def test_a_second_401_is_raised_after_exactly_two_sends():
    first, second = jwt("first"), jwt("second")
    source = Source(first, second, jwt("third"))
    with serve(accepting()) as (url, seen):
        with pytest.raises(ApiError) as caught:
            await client(url, source).list_collections()

        assert caught.value.status == 401
        assert [sent for _, sent in seen] == [bearer(first), bearer(second)]
        assert source.asked == 2
        assert first not in str(caught.value) and second not in str(caught.value)


@pytest.mark.asyncio
async def test_callers_share_the_first_token_and_a_repeated_token_is_asked_for_by_each():
    only = jwt("only")
    source = Source(only)
    with serve(accepting()) as (url, seen):
        sdk = client(url, source)

        results = await asyncio.gather(
            *(sdk.list_collections() for _ in range(4)), return_exceptions=True
        )

        assert all(isinstance(result, ApiError) for result in results)
        # Four callers found no token and shared one ask. The source then gave
        # the rejected token again, so each rejected request asked once more
        # and was sent once more.
        assert [sent for _, sent in seen] == [bearer(only)] * 8
        assert source.asked == 5


@pytest.mark.asyncio
async def test_an_expiring_token_is_replaced_before_the_next_request():
    # Thirty seconds left is inside the 60-second margin.
    expiring, renewed = jwt("expiring", expires_in=30), jwt("renewed")
    source = Source(expiring, renewed)
    with serve(accepting(expiring, renewed)) as (url, seen):
        sdk = client(url, source)

        await sdk.list_collections()
        await sdk.list_collections()

        assert [sent for _, sent in seen] == [bearer(expiring), bearer(renewed)]
        assert source.asked == 2


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "answer",
    [RuntimeError("the issuer is down"), "", "   ", None, 7, b"bytes"],
    ids=["raises", "empty", "blank", "None", "a number", "bytes"],
)
async def test_a_source_that_gives_no_token_fails_the_call_and_sends_nothing(answer):
    source = Source(answer)
    with serve(accepting()) as (url, seen):
        with pytest.raises(Exception) as caught:
            await client(url, source).list_collections()

        assert not isinstance(caught.value, ApiError)
        assert seen == []
        assert source.asked == 1


@pytest.mark.asyncio
async def test_a_source_that_fails_after_a_401_fails_the_call():
    first = jwt("first")
    source = Source(first, RuntimeError("the issuer is down"))
    with serve(accepting()) as (url, seen):
        sdk = client(url, source)
        with pytest.raises(RuntimeError) as caught:
            await sdk.list_collections()

        assert "the issuer is down" in str(caught.value)
        assert first not in str(caught.value)
        # The rejected token is sent once and is not kept.
        assert [sent for _, sent in seen] == [bearer(first)]
        assert await sdk.cached_token() is None


def test_a_client_takes_exactly_one_credential():
    def source():
        return jwt("unused")

    with pytest.raises(RuntimeError, match="configure exactly one"):
        Client.new("http://127.0.0.1:1", "an-api-key", token_source=source)
    with pytest.raises(RuntimeError, match="api_key or token_source is required"):
        Client.new("http://127.0.0.1:1")
    with pytest.raises(TypeError, match="token_source must be callable"):
        Client.new("http://127.0.0.1:1", token_source=jwt("not a callable"))
    with pytest.raises(TypeError):
        # Keyword only: a second positional argument is the API key.
        Client.new(
            "http://127.0.0.1:1", None, True, 3, 30, None, False, None, None, source
        )


@pytest.mark.asyncio
async def test_a_stream_takes_its_token_from_the_source_and_retries_a_401_once():
    first, second = jwt("first"), jwt("second")
    source = Source(first, second)
    with serve(accepting(second, body=STREAM)) as (url, seen):
        reply = await client(url, source).raw_completion_stream("system", "hi")

        assert reply == {"content": "Hello"}
        assert seen == [
            ("/api/chat/complete/stream", bearer(first)),
            ("/api/chat/complete/stream", bearer(second)),
        ]
        assert source.asked == 2


@contextmanager
def upgrades(refusals):
    """A server that reads WebSocket upgrade requests.

    It answers 401 to the first `refusals` of them and closes every later one
    unanswered. Yields `(ws_url, seen)`, where `seen` gains each request's
    `Authorization` header.
    """
    seen = []
    listener = socket.create_server(("127.0.0.1", 0))
    listener.settimeout(0.05)
    stop = threading.Event()

    def run():
        while not stop.is_set():
            try:
                connection, _ = listener.accept()
            except TimeoutError:
                continue
            with connection:
                connection.settimeout(5)
                request = b""
                while b"\r\n\r\n" not in request:
                    chunk = connection.recv(4096)
                    if not chunk:
                        break
                    request += chunk
                headers = dict(
                    line.split(": ", 1)
                    for line in request.decode().split("\r\n")[1:]
                    if ": " in line
                )
                seen.append(
                    next(
                        (v for k, v in headers.items() if k.lower() == "authorization"),
                        None,
                    )
                )
                if len(seen) <= refusals:
                    connection.sendall(
                        b"HTTP/1.1 401 Unauthorized\r\n"
                        b"Content-Length: 0\r\nConnection: close\r\n\r\n"
                    )

    thread = threading.Thread(target=run, daemon=True)
    thread.start()
    try:
        yield f"ws://127.0.0.1:{listener.getsockname()[1]}", seen
    finally:
        stop.set()
        thread.join()
        listener.close()


@pytest.mark.asyncio
async def test_a_websocket_handshake_carries_the_sources_token_and_retries_a_401_once():
    first, second = jwt("first"), jwt("second")
    source = Source(first, second, jwt("third"))
    with serve(accepting()) as (url, requests), upgrades(refusals=2) as (ws_url, seen):
        sdk = client(url, source)
        connection = await sdk.websocket(ws_url)

        with pytest.raises(Exception) as caught:
            await connection.subscribe("things")

        # The first token, then the one replacement: never a third handshake.
        assert seen == [bearer(first), bearer(second)]
        assert source.asked == 2
        assert first not in str(caught.value) and second not in str(caught.value)
        # Nothing was exchanged or sent over HTTP to connect.
        assert requests == []


@pytest.mark.asyncio
async def test_a_websocket_reconnect_asks_the_source_again():
    first, second = jwt("first"), jwt("second")
    source = Source(first, second)
    with serve(accepting()) as (url, _), upgrades(refusals=0) as (ws_url, seen):
        sdk = client(url, source)
        connection = await sdk.websocket(ws_url)
        with pytest.raises(Exception):
            await connection.subscribe("things")
        # The source renews the token; the next connect must carry the new one.
        await sdk.clear_token_cache()
        with pytest.raises(Exception):
            await connection.subscribe("things")

        assert seen == [bearer(first), bearer(second)]


@pytest.mark.asyncio
async def test_an_api_key_client_still_exchanges_its_key():
    token = jwt("exchanged")

    def answer(path, authorization):
        if path == EXCHANGE:
            return 200, json.dumps({"token": token})
        return (200, COLLECTIONS) if authorization == bearer(token) else (401, "")

    with serve(answer) as (url, seen):
        sdk = Client.new(url, "an-api-key", should_retry=False, timeout_secs=10)

        assert await sdk.list_collections() == []
        assert seen == [(EXCHANGE, None), ("/api/collections", bearer(token))]
