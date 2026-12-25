"""
Binding-level test for the WebSocket ws_create_collection with a schema dict.

The server compares each field's `field_type` in exact case, so a dict that
spells a type in any case must reach the wire in the server's exact case, and
an unknown name must be refused before anything is sent.

A local HTTP server answers the token exchange and a minimal standard-library
WebSocket server captures the real CreateCollection frame, so this test drives
the real binding rather than reimplementing the payload by hand.
"""

import base64
import hashlib
import json
import socket
import struct
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import pytest
from ekodb_client import Client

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

WS_GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11"


class TokenHandler(BaseHTTPRequestHandler):
    def log_message(self, *_):  # keep pytest output clean
        pass

    def do_POST(self):
        length = int(self.headers.get("Content-Length") or 0)
        self.rfile.read(length)
        body = b'{"token":"mock_jwt_token"}'
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def read_exact(conn, size):
    data = b""
    while len(data) < size:
        chunk = conn.recv(size - len(data))
        if not chunk:
            raise ConnectionError("closed")
        data += chunk
    return data


def read_frame(conn):
    """(opcode, payload) of one client frame; client frames are always masked."""
    first, second = read_exact(conn, 2)
    opcode = first & 0x0F
    length = second & 0x7F
    if length == 126:
        (length,) = struct.unpack("!H", read_exact(conn, 2))
    elif length == 127:
        (length,) = struct.unpack("!Q", read_exact(conn, 8))
    mask = read_exact(conn, 4) if second & 0x80 else b"\x00\x00\x00\x00"
    payload = bytes(b ^ mask[i % 4] for i, b in enumerate(read_exact(conn, length)))
    return opcode, payload


def send_text(conn, text):
    data = text.encode()
    if len(data) < 126:
        header = bytes([0x81, len(data)])
    else:
        header = bytes([0x81, 126]) + struct.pack("!H", len(data))
    conn.sendall(header + data)


class WsServer:
    """Accepts WebSocket connections and records each CreateCollection frame, answering Success."""

    def __init__(self):
        self.listener = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.listener.bind(("127.0.0.1", 0))
        self.listener.listen()
        self.port = self.listener.getsockname()[1]
        self.requests = []
        self.connections = 0
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                conn, _ = self.listener.accept()
            except OSError:
                return
            self.connections += 1
            threading.Thread(target=self.handle, args=(conn,), daemon=True).start()

    def handle(self, conn):
        try:
            request = b""
            while b"\r\n\r\n" not in request:
                request += conn.recv(4096)
            key = ""
            for line in request.decode("latin-1").split("\r\n"):
                if line.lower().startswith("sec-websocket-key:"):
                    key = line.split(":", 1)[1].strip()
            accept = base64.b64encode(
                hashlib.sha1((key + WS_GUID).encode()).digest()
            ).decode()
            conn.sendall(
                (
                    "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
                    f"Sec-WebSocket-Accept: {accept}\r\n\r\n"
                ).encode()
            )
            while True:
                opcode, payload = read_frame(conn)
                if opcode == 0x8:
                    return
                if opcode != 0x1:
                    continue
                message = json.loads(payload)
                if message.get("type") != "CreateCollection":
                    continue
                self.requests.append(message)
                reply = {
                    "type": "Success",
                    "messageId": message.get("messageId"),
                    "payload": {"data": None},
                }
                send_text(conn, json.dumps(reply))
        except (ConnectionError, OSError):
            return
        finally:
            conn.close()

    def close(self):
        self.listener.close()


@pytest.fixture(scope="module")
def token_server():
    httpd = ThreadingHTTPServer(("127.0.0.1", 0), TokenHandler)
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    yield f"http://127.0.0.1:{httpd.server_address[1]}"
    httpd.shutdown()


@pytest.fixture
def ws_server():
    server = WsServer()
    yield server
    server.close()


@pytest.mark.asyncio
@pytest.mark.parametrize("name", VALID_FIELD_TYPES)
async def test_ws_create_collection_sends_dict_field_type_in_exact_case(
    token_server, ws_server, name
):
    client = Client.new(
        token_server, "test-api-key", should_retry=False, timeout_secs=10
    )
    ws = await client.websocket(f"ws://127.0.0.1:{ws_server.port}/api/ws")
    try:
        for given in (name, name.lower(), name.upper()):
            field = {"field_type": given, "required": True}
            await ws.ws_create_collection("users", {"fields": {"f": field}})

            sent = ws_server.requests[-1]["payload"]
            assert sent["name"] == "users"
            assert sent["schema"]["fields"]["f"] == {
                "field_type": name,
                "required": True,
            }
            # The caller's dict is not modified.
            assert field["field_type"] == given
    finally:
        await ws.close()


@pytest.mark.asyncio
@pytest.mark.parametrize("name", ["", "str", "Strings", "Text", " String"])
async def test_ws_create_collection_rejects_unknown_field_type_before_sending(
    token_server, ws_server, name
):
    client = Client.new(
        token_server, "test-api-key", should_retry=False, timeout_secs=10
    )
    ws = await client.websocket(f"ws://127.0.0.1:{ws_server.port}/api/ws")
    try:
        with pytest.raises(RuntimeError, match='Field "bad": Unknown field type'):
            await ws.ws_create_collection(
                "users", {"fields": {"bad": {"field_type": name}}}
            )

        assert ws_server.requests == []
    finally:
        await ws.close()
