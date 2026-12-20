"""Bootstrap registration through the real PyO3/Rust HTTP boundary."""

import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import pytest
from ekodb_client.admin import AdminClient

BOOTSTRAP_KEY = "bootstrap-test-key-0001"


@pytest.fixture
def server():
    state = {"requests": [], "status": 200, "reply": None}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def do_POST(self):
            body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
            state["requests"].append(
                (self.path, json.loads(body) if body else None, self.headers)
            )
            reply = state["reply"] or {
                "id": "0123456789abcdef0123456789abcdef",
                "key": "registered-test-key-0001",
                "is_admin": False,
                "collection_permissions": {"users": {"read": True, "write": True}},
            }
            payload = json.dumps(reply).encode()
            self.send_response(state["status"])
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

    httpd = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(
        target=lambda: httpd.serve_forever(poll_interval=0.01), daemon=True
    )
    thread.start()
    yield f"http://127.0.0.1:{httpd.server_address[1]}", state
    httpd.shutdown()
    httpd.server_close()
    thread.join()


@pytest.mark.asyncio
async def test_bootstrap_registration_posts_body_key_without_token(server):
    base_url, state = server
    created = await AdminClient.register_bootstrap_api_key(
        base_url,
        BOOTSTRAP_KEY,
        {
            "label": "first",
            "is_admin": False,
            "collection_permissions": {"users": ["read", "write"]},
            "function_permissions": {"report_*": ["call"]},
        },
    )

    assert created["key"] == "registered-test-key-0001"
    assert created["collection_permissions"]["users"]["read"] is True
    paths = [request[0] for request in state["requests"]]
    assert paths == ["/api/auth/register"]
    _, body, headers = state["requests"][0]
    assert body == {
        "api_key": BOOTSTRAP_KEY,
        "label": "first",
        "is_admin": False,
        "collection_permissions": {"users": ["read", "write"]},
        "function_permissions": {"report_*": ["call"]},
    }
    assert headers.get("Authorization") is None


@pytest.mark.asyncio
async def test_bootstrap_registration_error_never_echoes_either_key(server):
    base_url, state = server
    state["status"] = 409
    state["reply"] = {"error": "This key is already registered"}

    with pytest.raises(RuntimeError) as failure:
        await AdminClient.register_bootstrap_api_key(base_url, BOOTSTRAP_KEY)

    message = str(failure.value)
    assert BOOTSTRAP_KEY not in message
    assert "already registered" not in message
    assert BOOTSTRAP_KEY not in repr(failure.value)


@pytest.mark.asyncio
async def test_bootstrap_registration_is_sent_once_when_the_server_is_unavailable(
    server,
):
    base_url, state = server
    state["status"] = 503
    state["reply"] = {"error": "unavailable"}

    with pytest.raises(RuntimeError) as failure:
        await AdminClient.register_bootstrap_api_key(base_url, BOOTSTRAP_KEY)

    assert BOOTSTRAP_KEY not in str(failure.value)
    assert len(state["requests"]) == 1


@pytest.mark.asyncio
async def test_bootstrap_registration_rejects_blank_key_before_any_request(server):
    base_url, state = server
    with pytest.raises(ValueError):
        await AdminClient.register_bootstrap_api_key(base_url, "   ")
    assert state["requests"] == []
