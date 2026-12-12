"""Batch write results (#489) and collection existence (#491), end to end.

The binding calls the Rust client, which sends real HTTP. Each test answers
that HTTP from a loopback stdlib server, so the path under test is the binding,
the Rust client and the wire together, not an in-process stub.
"""

import asyncio
import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer

import pytest
from ekodb_client import ApiError, Client
from ekodb_client._ekodb_client import SerializationFormat

TOKEN_ROUTE = ("POST", "/api/auth/token")


def run(make_awaitable):
    """Run one binding call inside a running event loop.

    The binding's awaitable needs a loop running when it is created, so the
    call is made from inside the coroutine, not before ``asyncio.run``.
    """

    async def main():
        return await make_awaitable()

    return asyncio.run(main())


class _Handler(BaseHTTPRequestHandler):
    def _answer(self, method):
        length = int(self.headers.get("Content-Length") or 0)
        if length:
            self.rfile.read(length)
        self.server.seen.append((method, self.path))
        path = self.path.split("?", 1)[0]
        status, body = self.server.routes.get(
            (method, path), (404, {"error": "no route"})
        )
        payload = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def do_GET(self):
        self._answer("GET")

    def do_POST(self):
        self._answer("POST")

    def do_PUT(self):
        self._answer("PUT")

    def do_DELETE(self):
        self._answer("DELETE")

    def log_message(self, *args):
        pass


@pytest.fixture
def server():
    httpd = HTTPServer(("127.0.0.1", 0), _Handler)
    httpd.routes = {TOKEN_ROUTE: (200, {"token": "test-jwt-token"})}
    httpd.seen = []
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    yield httpd
    httpd.shutdown()
    httpd.server_close()


def _client(httpd):
    # The stdlib server answers JSON, so the client reads JSON. Batch routes
    # default to MessagePack, which this server does not speak.
    return Client.new(
        f"http://127.0.0.1:{httpd.server_port}",
        "test-api-key",
        should_retry=False,
        timeout_secs=30,
        format=SerializationFormat.Json,
    )


REFUSED = {"id": "id_2", "error": "role: invalid enum value"}


# ---------------------------------------------------------------------------
# #489: every batch write returns successful and failed
# ---------------------------------------------------------------------------


def test_batch_insert_returns_successful_and_failed(server):
    server.routes[("POST", "/api/batch/insert/users")] = (
        200,
        {"successful": ["id_1", "id_3"], "failed": [REFUSED]},
    )
    client = _client(server)

    result = run(
        lambda: client.batch_insert(
            "users", [{"name": "A"}, {"name": "B"}, {"name": "C"}]
        )
    )

    assert result == {
        "successful": ["id_1", "id_3"],
        "failed": [{"id": "id_2", "error": "role: invalid enum value"}],
    }


def test_batch_insert_keeps_refused_row_without_id(server):
    server.routes[("POST", "/api/batch/insert/users")] = (
        200,
        {"successful": [], "failed": [{"error": "missing required field: name"}]},
    )
    client = _client(server)

    result = run(lambda: client.batch_insert("users", [{"role": "admin"}]))

    assert result == {
        "successful": [],
        "failed": [{"id": None, "error": "missing required field: name"}],
    }


def test_batch_insert_with_transaction_id_returns_refused_rows(server):
    server.routes[("POST", "/api/batch/insert/users")] = (
        200,
        {"successful": ["id_1"], "failed": [REFUSED]},
    )
    client = _client(server)

    result = run(
        lambda: client.batch_insert(
            "users", [{"name": "A"}, {"name": "B"}], transaction_id="tx_123"
        )
    )

    assert ("POST", "/api/batch/insert/users?transaction_id=tx_123") in server.seen
    assert result["successful"] == ["id_1"]
    assert result["failed"] == [{"id": "id_2", "error": "role: invalid enum value"}]


def test_batch_update_returns_successful_and_failed(server):
    server.routes[("PUT", "/api/batch/update/users")] = (
        200,
        {"successful": ["id_1"], "failed": [{"id": "id_2", "error": "not found"}]},
    )
    client = _client(server)

    result = run(
        lambda: client.batch_update(
            "users", [("id_1", {"name": "X"}), ("id_2", {"name": "Y"})]
        )
    )

    assert result == {
        "successful": ["id_1"],
        "failed": [{"id": "id_2", "error": "not found"}],
    }


def test_batch_delete_returns_successful_and_failed(server):
    server.routes[("DELETE", "/api/batch/delete/users")] = (
        200,
        {
            "successful": ["id_1"],
            "failed": [{"id": "id_2", "error": "record is referenced"}],
        },
    )
    client = _client(server)

    result = run(lambda: client.batch_delete("users", ["id_1", "id_2"]))

    assert result == {
        "successful": ["id_1"],
        "failed": [{"id": "id_2", "error": "record is referenced"}],
    }


def test_batch_delete_all_successful_has_empty_failed(server):
    server.routes[("DELETE", "/api/batch/delete/users")] = (
        200,
        {"successful": ["id_1", "id_2"], "failed": []},
    )
    client = _client(server)

    result = run(lambda: client.batch_delete("users", ["id_1", "id_2"]))

    assert result == {"successful": ["id_1", "id_2"], "failed": []}


# ---------------------------------------------------------------------------
# #491: collection_exists answers false only for a genuine absence
# ---------------------------------------------------------------------------


def test_collection_exists_true_when_listed(server):
    server.routes[("GET", "/api/collections")] = (
        200,
        {"collections": ["users", "orders"]},
    )
    client = _client(server)

    assert run(lambda: client.collection_exists("users")) is True


def test_collection_exists_false_when_server_answers_without_it(server):
    server.routes[("GET", "/api/collections")] = (200, {"collections": ["orders"]})
    client = _client(server)

    assert run(lambda: client.collection_exists("users")) is False


def test_collection_exists_raises_on_server_error_instead_of_false(server):
    server.routes[("GET", "/api/collections")] = (
        500,
        {"error": "internal failure"},
    )
    client = _client(server)

    with pytest.raises(ApiError) as excinfo:
        run(lambda: client.collection_exists("users"))
    assert excinfo.value.status == 500
