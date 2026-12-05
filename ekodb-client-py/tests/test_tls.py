"""The default build's TLS handshake, through the compiled binding (#467).

The binding trusts only the bundled public roots, so no loopback peer can
complete a handshake with it. What a peer can observe is checked instead: the
groups the ClientHello offers, that a classical-only peer gets as far as
certificate verification, and that verification refuses its certificate. The
negotiated group and the hostname check are covered by the Rust client's own
TLS tests, which run the same configuration.

All servers listen on ephemeral loopback ports with a certificate generated for
the run.
"""

import asyncio
import json
import shutil
import socket
import ssl
import subprocess
import threading
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import pytest

from ekodb_client import Client

API_KEY = "mock-api-key"
X25519MLKEM768 = 0x11EC
X25519 = 0x001D
SECP256R1 = 0x0017
SUPPORTED_GROUPS = 10
KEY_SHARE = 51


def read_exactly(connection, length):
    data = b""
    while len(data) < length:
        chunk = connection.recv(length - len(data))
        if not chunk:
            raise ConnectionError("peer closed during the ClientHello")
        data += chunk
    return data


def offered_groups(record):
    """`(supported_groups, key_share_groups)` of a ClientHello record body."""

    def number(at, size):
        return int.from_bytes(record[at : at + size], "big")

    assert record[0] == 1, "not a ClientHello"
    at = 4 + 2 + 32  # handshake header, version, random
    at += 1 + number(at, 1)  # session id
    at += 2 + number(at, 2)  # cipher suites
    at += 1 + number(at, 1)  # compression methods
    end = at + 2 + number(at, 2)
    at += 2
    groups, shares = [], []
    while at < end:
        kind, length = number(at, 2), number(at + 2, 2)
        body = at + 4
        if kind == SUPPORTED_GROUPS:
            groups = [number(i, 2) for i in range(body + 2, body + length, 2)]
        if kind == KEY_SHARE:
            entry = body + 2
            while entry < body + length:
                shares.append(number(entry, 2))
                entry += 4 + number(entry + 2, 2)
        at = body + length
    return groups, shares


@contextmanager
def peer(handle):
    """Run `handle(connection)` once on an ephemeral port; yields `(port, result)`."""
    listener = socket.create_server(("127.0.0.1", 0))
    listener.settimeout(10)
    result = {}

    def serve():
        try:
            connection, _ = listener.accept()
            with connection:
                connection.settimeout(10)
                result["value"] = handle(connection)
        except Exception as error:  # reported by the test through `result`
            result["error"] = error

    thread = threading.Thread(target=serve, daemon=True)
    thread.start()
    try:
        yield listener.getsockname()[1], result
    finally:
        thread.join(15)
        listener.close()


@contextmanager
def token_server():
    """A plain HTTP token exchange, so a WebSocket test reaches its upgrade."""

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def do_POST(self):
            self.rfile.read(int(self.headers.get("Content-Length") or 0))
            payload = json.dumps({"token": "synthetic-token"}).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        yield f"http://127.0.0.1:{server.server_address[1]}"
    finally:
        server.shutdown()
        server.server_close()


def client(base_url):
    return Client.new(base_url, API_KEY, should_retry=False, timeout_secs=5)


async def over_http(port):
    """The token exchange is the first request an HTTP call sends."""
    await client(f"https://localhost:{port}").find_by_id("fixture", "record")


async def over_websocket(port, token_url):
    socket_client = await client(token_url).websocket(f"wss://localhost:{port}")
    await socket_client.find_all("fixture")


async def attempt(transport, port):
    """Drive one transport at the peer and return the error it must raise."""
    with token_server() as token_url:
        with pytest.raises(Exception) as raised:
            if transport == "http":
                await asyncio.wait_for(over_http(port), 10)
            else:
                await asyncio.wait_for(over_websocket(port, token_url), 10)
    return str(raised.value)


@pytest.mark.asyncio
@pytest.mark.parametrize("transport", ["http", "websocket"])
async def test_the_hybrid_group_is_offered_first_with_classical_fallback(transport):
    def capture(connection):
        header = read_exactly(connection, 5)
        assert header[0] == 22, "not a TLS handshake record"
        return offered_groups(
            read_exactly(connection, int.from_bytes(header[3:], "big"))
        )

    with peer(capture) as (port, result):
        await attempt(transport, port)
    assert "error" not in result, result.get("error")
    groups, shares = result["value"]
    assert groups[0] == X25519MLKEM768
    assert X25519 in groups and SECP256R1 in groups
    # A key share for each lets either kind of peer answer without a retry.
    assert X25519MLKEM768 in shares and X25519 in shares


@pytest.fixture(scope="module")
def self_signed(tmp_path_factory):
    openssl = shutil.which("openssl")
    assert openssl, "the openssl command is needed to generate the test certificate"
    directory = tmp_path_factory.mktemp("tls")
    cert, key = directory / "cert.pem", directory / "key.pem"
    subprocess.run(
        [
            openssl,
            "req",
            "-x509",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:prime256v1",
        ]
        + ["-nodes", "-days", "1", "-subj", "/CN=localhost"]
        + ["-addext", "subjectAltName=DNS:localhost"]
        + ["-addext", "basicConstraints=critical,CA:FALSE"]
        + ["-keyout", str(key), "-out", str(cert)],
        check=True,
        capture_output=True,
    )
    return cert, key


def handshake_failure(self_signed, curve):
    """A peer limited to `curve`; returns how its side of the handshake ended."""
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(*self_signed)
    context.set_ecdh_curve(curve)

    def handshake(connection):
        try:
            with context.wrap_socket(connection, server_side=True) as tls:
                # A refusal of the certificate can arrive after the server's
                # side of the handshake returns.
                tls.recv(1)
        except ssl.SSLError as error:
            return error.reason
        return "completed"

    return peer(handshake)


@pytest.mark.asyncio
@pytest.mark.parametrize("transport", ["http", "websocket"])
async def test_a_classical_only_peer_reaches_verification_and_is_refused(
    self_signed, transport
):
    with handshake_failure(self_signed, "X25519") as (port, result):
        message = await attempt(transport, port)
    assert "error" not in result, result.get("error")
    # The client's alert about the certificate: key exchange had succeeded.
    assert result["value"] == "TLSV1_ALERT_UNKNOWN_CA", (result["value"], message)


@pytest.mark.asyncio
async def test_a_peer_with_no_offered_group_fails_before_verification(self_signed):
    """The control for the test above: its reading depends on the key exchange."""
    with handshake_failure(self_signed, "secp521r1") as (port, result):
        await attempt("http", port)
    assert "error" not in result, result.get("error")
    assert result["value"] not in ("completed", "TLSV1_ALERT_UNKNOWN_CA"), result[
        "value"
    ]
