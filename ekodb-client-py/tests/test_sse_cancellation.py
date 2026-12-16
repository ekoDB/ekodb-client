"""Stopping an SSE subscription releases its HTTP stream.

`Client.subscribe_sse` returns a `SubscriptionReceiver`. Closing it, leaving an
`async with` block, or dropping the last reference to it must end any pending
`recv()` and close the connection, even when the server is sending nothing.
Each test serves a synthetic event stream from a local socket and reads, on the
server side, whether the client closed the connection.
"""

import asyncio
import base64
import gc
import json
import socket
import threading
import time
from contextlib import contextmanager

import pytest

from ekodb_client import Client, SubscriptionReceiver

# The streams are idle, so within this window only the client noticing that
# its subscription ended can close the connection.
TEARDOWN = 3.0

HEADERS = (
    b"HTTP/1.1 200 OK\r\n"
    b"Content-Type: text/event-stream\r\n"
    b"Transfer-Encoding: chunked\r\n"
    b"Cache-Control: no-cache\r\n\r\n"
)
MUTATION = json.dumps(
    {
        "collection": "orders",
        "event": "insert",
        "record_ids": ["a"],
        "timestamp": "2026-01-01T00:00:00Z",
    }
)


def chunk(text):
    data = text.encode()
    return b"%x\r\n" % len(data) + data + b"\r\n"


def token():
    claims = {"exp": int(time.time()) + 3600, "sub": "synthetic"}
    body = base64.urlsafe_b64encode(json.dumps(claims).encode()).rstrip(b"=")
    return f"header.{body.decode()}.signature"


class Stream:
    """One subscription's server side: answers the request with an event
    stream, optionally sends `events`, then waits for the client to close."""

    def __init__(self, events=()):
        self.events = events
        self.listener = socket.create_server(("127.0.0.1", 0))
        self.url = f"http://127.0.0.1:{self.listener.getsockname()[1]}"
        self.answered = threading.Event()
        self.closed = threading.Event()
        self.thread = threading.Thread(target=self.serve, daemon=True)

    def serve(self):
        conn, _ = self.listener.accept()
        with conn:
            head = b""
            while b"\r\n\r\n" not in head:
                data = conn.recv(1024)
                if not data:
                    return
                head += data
            assert head.startswith(b"GET /api/subscribe/orders"), head
            conn.sendall(HEADERS + chunk("event: subscribed\ndata: {}\n\n"))
            for event in self.events:
                conn.sendall(chunk(event))
            self.answered.set()
            try:
                while conn.recv(1024):
                    pass
            except OSError:
                # A reset from the closing client ends the connection as
                # surely as an orderly EOF; both count as closed.
                pass
            self.closed.set()

    def client(self):
        return Client.new(
            self.url, should_retry=False, timeout_secs=10, token_source=token
        )

    async def closed_by_client(self):
        """Whether the client closed the connection within TEARDOWN."""
        return await asyncio.to_thread(self.closed.wait, TEARDOWN)


@contextmanager
def stream(events=()):
    server = Stream(events)
    server.thread.start()
    try:
        yield server
    finally:
        server.listener.close()


async def subscribe(server):
    sub = await server.client().subscribe_sse("orders")
    assert isinstance(sub, SubscriptionReceiver)
    return sub


@pytest.mark.asyncio
async def test_close_while_idle_closes_the_connection():
    with stream() as server:
        sub = await subscribe(server)
        assert not sub.closed

        sub.close()

        assert sub.closed
        assert await server.closed_by_client(), "the stream stayed open"
        assert await asyncio.wait_for(sub.recv(), 1) is None


@pytest.mark.asyncio
async def test_close_during_recv_ends_the_receive_and_the_connection():
    with stream() as server:
        sub = await subscribe(server)
        pending = asyncio.ensure_future(sub.recv())
        await asyncio.sleep(0.1)
        assert not pending.done(), "nothing was sent, so recv() is waiting"

        sub.close()

        assert await asyncio.wait_for(pending, 1) is None
        assert await server.closed_by_client(), "the stream stayed open"


@pytest.mark.asyncio
async def test_close_twice_is_safe():
    with stream() as server:
        sub = await subscribe(server)
        sub.close()
        sub.close()
        assert sub.closed
        assert await server.closed_by_client()
        assert await sub.recv() is None


@pytest.mark.asyncio
async def test_async_with_closes_on_exit():
    with stream() as server:
        async with await subscribe(server) as sub:
            assert not sub.closed
        assert sub.closed
        assert await server.closed_by_client(), "the stream stayed open"


@pytest.mark.asyncio
async def test_dropping_the_receiver_closes_the_connection():
    with stream() as server:
        sub = await subscribe(server)
        del sub
        gc.collect()

        assert await server.closed_by_client(), "the stream stayed open"


@pytest.mark.asyncio
async def test_dropping_the_receiver_ends_a_pending_recv():
    with stream() as server:
        sub = await subscribe(server)
        pending = asyncio.ensure_future(sub.recv())
        await asyncio.sleep(0.1)
        del sub
        gc.collect()

        assert await asyncio.wait_for(pending, 1) is None
        assert await server.closed_by_client(), "the stream stayed open"


@pytest.mark.asyncio
async def test_cancelling_a_recv_task_then_closing_closes_the_connection():
    with stream() as server:
        sub = await subscribe(server)
        pending = asyncio.ensure_future(sub.recv())
        await asyncio.sleep(0.1)
        pending.cancel()
        with pytest.raises(asyncio.CancelledError):
            await pending

        sub.close()

        assert await server.closed_by_client(), "the stream stayed open"


@pytest.mark.asyncio
async def test_mutations_arrive_until_closed():
    with stream([f"event: mutation\ndata: {MUTATION}\n\n"]) as server:
        sub = await subscribe(server)
        event = await asyncio.wait_for(sub.recv(), 3)
        assert event["collection"] == "orders"
        assert event["record_ids"] == ["a"]

        sub.close()

        assert await server.closed_by_client(), "the stream stayed open"


@pytest.mark.asyncio
async def test_cancelling_subscribe_during_setup_closes_the_connection():
    listener = socket.create_server(("127.0.0.1", 0))
    url = f"http://127.0.0.1:{listener.getsockname()[1]}"
    closed = threading.Event()

    def never_answer():
        conn, _ = listener.accept()
        with conn:
            try:
                while conn.recv(1024):
                    pass
            except OSError:
                # A reset from the abandoning client counts as closed too.
                pass
            closed.set()

    thread = threading.Thread(target=never_answer, daemon=True)
    thread.start()
    try:
        client = Client.new(
            url, should_retry=False, timeout_secs=10, token_source=token
        )
        setup = asyncio.ensure_future(client.subscribe_sse("orders"))
        await asyncio.sleep(0.2)
        assert not setup.done(), "the server never answers, so setup is waiting"

        setup.cancel()
        with pytest.raises(asyncio.CancelledError):
            await setup

        assert await asyncio.to_thread(closed.wait, TEARDOWN), "the request stayed open"
    finally:
        listener.close()


@pytest.mark.asyncio
async def test_close_discards_events_not_yet_received():
    def mutation(record_id):
        data = json.loads(MUTATION)
        data["record_ids"] = [record_id]
        return f"event: mutation\ndata: {json.dumps(data)}\n\n"

    with stream([mutation("a") + mutation("b")]) as server:
        sub = await subscribe(server)
        # Python cannot see into the channel, so let the reader take in both
        # events, written before `answered` is set, before closing. If they
        # were not buffered yet, the test could only pass, not fail falsely.
        assert await asyncio.to_thread(server.answered.wait, TEARDOWN)
        await asyncio.sleep(0.3)

        sub.close()

        assert await asyncio.wait_for(sub.recv(), 1) is None
        assert await asyncio.wait_for(sub.recv(), 1) is None
        assert await server.closed_by_client(), "the stream stayed open"
