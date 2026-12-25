"""
Binding-level test for create_collection with a schema written as a dict.

The Python client wraps the Rust core (ekodb_client), which sends
`POST /api/collections/{collection}` with the schema as its body. The server
compares each field's `field_type` in exact case, so a dict that spells a type
in any case must reach the wire in the server's exact case, and an unknown
name must be refused before any request.

A local HTTP server captures the real outgoing POST body so this test drives
the real binding rather than reimplementing the serialization by hand.
"""

import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import pytest
from ekodb_client import Client

captured = {}

VALID_FIELD_TYPES = [
    "String",
    "Integer",
    "Float",
    "Boolean",
    "DateTime",
    "UUID",
    "Array",
    "Object",
    "Decimal",
    "Bytes",
    "Null",
    "Number",
    "Set",
    "Vector",
    "Binary",
    "Duration",
]


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):  # keep pytest output clean
        pass

    def _reply(self, body):
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        length = int(self.headers.get("Content-Length") or 0)
        raw = self.rfile.read(length)
        if self.path == "/api/auth/token":
            self._reply(b'{"token":"mock_jwt_token"}')
            return
        if self.path.startswith("/api/collections/"):
            captured["path"] = self.path
            captured["body"] = json.loads(raw)
            self._reply(b"{}")
            return
        self.send_response(404)
        self.end_headers()


@pytest.fixture(scope="module")
def server():
    httpd = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    yield f"http://127.0.0.1:{httpd.server_address[1]}"
    httpd.shutdown()


@pytest.mark.asyncio
@pytest.mark.parametrize("name", VALID_FIELD_TYPES)
async def test_create_collection_sends_dict_field_type_in_exact_case(server, name):
    client = Client.new(server, "test-api-key", should_retry=False, timeout_secs=10)
    for given in (name, name.lower(), name.upper()):
        captured.clear()
        field = {"field_type": given, "required": True}
        await client.create_collection("users", {"fields": {"f": field}})

        assert captured["path"] == "/api/collections/users"
        sent = captured["body"]["fields"]["f"]
        assert sent["field_type"] == name
        assert sent["required"] is True
        # The caller's dict is not modified.
        assert field["field_type"] == given


@pytest.mark.asyncio
@pytest.mark.parametrize("name", ["", "str", "Strings", "Text", " String"])
async def test_create_collection_rejects_unknown_field_type_before_request(
    server, name
):
    client = Client.new(server, "test-api-key", should_retry=False, timeout_secs=10)
    captured.clear()

    with pytest.raises(RuntimeError, match='Field "bad": Unknown field type'):
        await client.create_collection(
            "users", {"fields": {"bad": {"field_type": name}}}
        )

    assert "path" not in captured
