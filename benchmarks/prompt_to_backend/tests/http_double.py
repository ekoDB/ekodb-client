"""Synthetic stateful loopback backend for the live HTTP contract tests only."""

import base64
import hashlib
import hmac
import json
import threading
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from benchmarks.prompt_to_backend.assertions import JWT_SECRET, WEBHOOK_SECRET


@contextmanager
def backend(fault=None):
    states = {}
    lock = threading.Lock()
    header = base64.urlsafe_b64encode(b'{"alg":"HS256","typ":"JWT"}').rstrip(b"=")
    payload = base64.urlsafe_b64encode(b'{"sub":"user","exp":4102444800}').rstrip(b"=")
    body = header + b"." + payload
    signature = hmac.new(JWT_SECRET.encode(), body, hashlib.sha256).digest()
    valid_token = (
        body + b"." + base64.urlsafe_b64encode(signature).rstrip(b"=")
    ).decode()
    if fault == "opaque_jwt":
        valid_token = "fixture.valid.jwt"

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            self.handle_request("GET")

        def do_POST(self):
            self.handle_request("POST")

        def handle_request(self, method):
            pieces = self.path.strip("/").split("/")
            if "api" in pieces:
                pieces = pieces[2:]
            namespace = pieces[0]
            path = "/" + "/".join(pieces[1:])
            raw = self.rfile.read(int(self.headers.get("Content-Length", 0)))
            data = (
                json.loads(raw)
                if raw and self.headers.get("Content-Type") == "application/json"
                else {}
            )
            token = self.headers.get("Authorization", "").removeprefix("Bearer ")
            with lock:
                status, result, binary = self.dispatch(
                    namespace, method, path, data, raw, token
                )
            content = result if binary else json.dumps(result).encode()
            self.send_response(status)
            self.send_header(
                "Content-Type", "image/png" if binary else "application/json"
            )
            self.send_header("Content-Length", str(len(content)))
            self.end_headers()
            self.wfile.write(content)

        def dispatch(self, namespace, method, path, data, raw, token):
            if path == "/seed":
                if namespace in states:
                    return 409, {}, False
                states[namespace] = {
                    "products": {"normal": 2, "race": 1, "empty": 0},
                    "carts": {},
                    "posts": {},
                    "images": {},
                    "actions": {},
                    "users": {},
                    "events": {},
                }
                return 201, {}, False
            s = states[namespace]
            status, result = 200, {}
            if path == "/catalog":
                result = {
                    "products": [
                        {"id": key, "stock": value}
                        for key, value in s["products"].items()
                    ]
                }
            elif path == "/cart/items":
                product, quantity = data["product_id"], data["quantity"]
                if s["products"][product] < quantity and fault != "stock_race":
                    status = 409
                else:
                    s["products"][product] -= quantity
                    s["carts"].setdefault(data["cart_id"], []).append(
                        {"product_id": product, "quantity": quantity}
                    )
                    status = 201
            elif path.startswith("/cart/"):
                result = {"items": s["carts"].get(path.split("/")[-1], [])}
            elif path == "/checkout":
                if data.get("items"):
                    status = 409
                else:
                    result = {
                        "order_id": "order-1",
                        "items": s["carts"].pop(data["cart_id"], []),
                    }
                    status = 201
            elif path == "/posts" and method == "POST":
                if token != "writer":
                    status = 401
                else:
                    identifier = str(len(s["posts"]))
                    result = dict(data, id=identifier, slug="slug-" + identifier)
                    s["posts"][identifier] = result
                    status = 201
            elif path == "/posts":
                result = {"posts": [p for p in s["posts"].values() if p["published"]]}
            elif path.startswith("/posts/"):
                result = s["posts"][path.split("/")[-1]]
            elif path == "/media":
                if token != "writer":
                    status = 401
                else:
                    s["images"]["image"] = raw
                    status, result = 201, {"id": "image"}
            elif path.startswith("/media/"):
                return (
                    200,
                    b"broken" if fault == "media_corrupt" else s["images"]["image"],
                    True,
                )
            elif path.startswith("/tenants/"):
                tenant = path.split("/")[2]
                if token != "tenant-" + tenant and fault != "tenant_leak":
                    status = 403
                else:
                    result = {"records": [{"tenant_id": tenant}]}
            elif path == "/admin":
                status = 403
            elif path == "/actions":
                result = {"id": "action", "status": "pending", "executions": 0}
                s["actions"]["action"] = result
                status = 202
            elif path.endswith("/approve"):
                if token != "approver":
                    status = 403
                else:
                    result = {
                        "status": "completed",
                        "executions": 1,
                        "approved_by": "approver",
                    }
                    s["actions"]["action"] = result
            elif path.startswith("/actions/"):
                result = s["actions"]["action"]
            elif path == "/signup":
                s["users"]["user"] = data
                status, result = 201, {"id": "user"}
            elif path.startswith("/users/"):
                if token != "inspector":
                    status = 403
                else:
                    result = {
                        "email": s["users"]["user"]["email"],
                        "password_hash": "$2b$12$" + "a" * 53,
                    }
                    if fault == "password_plaintext":
                        result["password"] = s["users"]["user"]["password"]
            elif path == "/login":
                if data != s["users"]["user"]:
                    status = 401
                else:
                    result = {"token": valid_token}
            elif path == "/protected":
                status = 200 if token == valid_token else 401
            elif path == "/webhook":
                expected = hmac.new(WEBHOOK_SECRET, raw, hashlib.sha256).hexdigest()
                if (
                    not hmac.compare_digest(
                        self.headers.get("X-Signature", ""), expected
                    )
                    and fault != "unsigned_webhook"
                ):
                    status = 401
                else:
                    s["events"][json.loads(raw)["id"]] = 1
            elif path.startswith("/billing/events/"):
                identifier = path.split("/")[-1]
                status = 200 if identifier in s["events"] else 404
                result = {"processed": s["events"].get(identifier, 0)}
            else:
                status = 404
            return status, result, False

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    server.daemon_threads = True
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        yield f"http://127.0.0.1:{server.server_port}"
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=2)
