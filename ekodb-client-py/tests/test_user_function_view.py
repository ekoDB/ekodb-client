"""Read-only discovery views omit `functions` through the public PyO3 boundary.

The discovery payload has no stage list; the Python dict must not gain a
`functions` key (omitted, not empty), while a full definition keeps its list.
"""

import copy
import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import pytest
from ekodb_client import Client

FIXTURE = json.loads(
    (
        Path(__file__).parents[2] / "test-fixtures/user-function-view-contract.json"
    ).read_text()
)


@pytest.fixture
def endpoint():
    """A local server answering from `state["routes"]` keyed by (method, path)."""
    state = {"requests": [], "routes": {}}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def handle_request(self):
            raw = self.rfile.read(int(self.headers.get("Content-Length") or 0))
            body = json.loads(raw) if raw else None
            state["requests"].append((self.command, self.path, body))
            if self.path == "/api/auth/token":
                status, response = 200, {"token": "jwt-synthetic"}
            else:
                status, response = state["routes"].get(
                    (self.command, self.path), (404, {"error": "not routed"})
                )
            encoded = json.dumps(response).encode()
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(encoded)))
            self.end_headers()
            self.wfile.write(encoded)

        do_GET = do_POST = do_PUT = do_DELETE = handle_request

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(
        target=lambda: server.serve_forever(poll_interval=0.01), daemon=True
    )
    thread.start()
    try:
        yield state, f"http://127.0.0.1:{server.server_address[1]}"
    finally:
        server.shutdown()
        server.server_close()
        thread.join()


def make_client(base):
    return Client.new(base, "synthetic-api-key", should_retry=False, timeout_secs=10)


@pytest.mark.asyncio
async def test_list_returns_discovery_view_without_a_functions_key(endpoint):
    state, base = endpoint
    state["routes"][("GET", "/api/functions")] = (
        200,
        [FIXTURE["discovery_view"]],
    )
    listed = await make_client(base).list_user_functions()
    assert len(listed) == 1
    assert listed[0]["label"] == "orders_lookup"
    assert "functions" not in listed[0]


@pytest.mark.asyncio
async def test_get_returns_discovery_view_without_a_functions_key(endpoint):
    state, base = endpoint
    state["routes"][("GET", "/api/functions/orders_lookup")] = (
        200,
        FIXTURE["discovery_view"],
    )
    fetched = await make_client(base).get_user_function("orders_lookup")
    assert fetched["http_path"] == "/orders/:id"
    assert "functions" not in fetched


@pytest.mark.asyncio
async def test_get_keeps_full_definition_stages(endpoint):
    state, base = endpoint
    state["routes"][("GET", "/api/functions/orders_lookup")] = (
        200,
        FIXTURE["full_definition"],
    )
    fetched = await make_client(base).get_user_function("orders_lookup")
    assert fetched["functions"] == FIXTURE["full_definition"]["functions"]


@pytest.mark.asyncio
async def test_get_keeps_empty_stage_list_present(endpoint):
    state, base = endpoint
    state["routes"][("GET", "/api/functions/orders_noop")] = (
        200,
        FIXTURE["empty_stage_list"],
    )
    fetched = await make_client(base).get_user_function("orders_noop")
    assert fetched["functions"] == []


@pytest.mark.asyncio
async def test_save_and_update_without_stages_are_refused_before_anything_is_sent(
    endpoint,
):
    state, base = endpoint
    definition = copy.deepcopy(FIXTURE["discovery_view"])
    definition.pop("id")
    client = make_client(base)
    with pytest.raises(Exception, match="no stage list"):
        await client.save_user_function(definition)
    with pytest.raises(Exception, match="no stage list"):
        await client.update_user_function("orders_lookup", definition)
    assert state["requests"] == []


@pytest.mark.asyncio
async def test_save_with_an_empty_stage_list_sends_an_empty_array(endpoint):
    state, base = endpoint
    state["routes"][("POST", "/api/functions")] = (
        200,
        {"status": "success", "id": "noop-id"},
    )
    definition = copy.deepcopy(FIXTURE["discovery_view"])
    definition.pop("id")
    definition["functions"] = []
    await make_client(base).save_user_function(definition)
    sent = [r for r in state["requests"] if r[1] == "/api/functions"][0][2]
    assert sent["functions"] == []
