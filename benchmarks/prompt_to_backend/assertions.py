"""One deterministic REST suite for both live arms and local HTTP doubles."""

from __future__ import annotations

import base64
import hashlib
import hmac
import http.client
import json
import math
import re
import struct
import time
import zlib
from concurrent.futures import ThreadPoolExecutor
from typing import Any
from urllib.parse import quote, urlsplit

from .scenarios import Scenario

JWT_SECRET = "prompt-backend-synthetic-jwt-secret"
WEBHOOK_SECRET = b"prompt-backend-synthetic-webhook-secret"


def _png_chunk(kind: bytes, data: bytes) -> bytes:
    return (
        struct.pack(">I", len(data))
        + kind
        + data
        + struct.pack(">I", zlib.crc32(kind + data))
    )


# A complete synthetic one-pixel PNG, including valid checksums and image data.
IMAGE = (
    b"\x89PNG\r\n\x1a\n"
    + _png_chunk(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 6, 0, 0, 0))
    + _png_chunk(b"IDAT", zlib.compress(b"\x00\xff\x00\x00\xff"))
    + _png_chunk(b"IEND", b"")
)


def check_url(url: str) -> str:
    parts = urlsplit(url)
    if (
        parts.scheme not in ("http", "https")
        or not parts.hostname
        or parts.username is not None
        or parts.password is not None
        or parts.query
        or parts.fragment
    ):
        raise ValueError(
            "backend URL must be an HTTP(S) URL without credentials or query"
        )
    # Accessing port also validates its range and representation.
    _ = parts.port
    if parts.scheme == "http" and parts.hostname not in (
        "127.0.0.1",
        "localhost",
        "::1",
    ):
        raise ValueError("non-loopback backend URLs require HTTPS")
    return url.rstrip("/")


class HttpBackend:
    """HTTP test transport: bounded responses, verified TLS, no redirects/retries."""

    def __init__(self, base_url: str, timeout: float = 5.0):
        self.url = urlsplit(check_url(base_url))
        self.timeout = timeout

    def request(
        self,
        method: str,
        path: str,
        data: Any = None,
        *,
        token: str | None = None,
        raw: bytes | None = None,
        headers: dict[str, str] | None = None,
    ) -> tuple[int, Any]:
        fields = dict(headers or {})
        body = raw
        if data is not None:
            body = json.dumps(data, separators=(",", ":"), allow_nan=False).encode()
            fields["Content-Type"] = "application/json"
        if token is not None:
            fields["Authorization"] = f"Bearer {token}"
        connection = (
            http.client.HTTPSConnection
            if self.url.scheme == "https"
            else http.client.HTTPConnection
        )(self.url.hostname, self.url.port, timeout=self.timeout)
        try:
            connection.request(method, self.url.path.rstrip("/") + path, body, fields)
            response = connection.getresponse()
            content = response.read(2_000_001)
            if len(content) > 2_000_000:
                raise ValueError("benchmark response exceeds the size limit")
            if (
                response.getheader("Content-Type", "").split(";")[0]
                == "application/json"
            ):
                content = json.loads(content)
            return response.status, content
        finally:
            connection.close()

    def json(self, method: str, path: str, status: int, data=None, **kwargs):
        actual, result = self.request(method, path, data, **kwargs)
        if actual != status or not isinstance(result, dict):
            raise ValueError("unexpected HTTP status or response shape")
        return result


def _id(value: Any) -> str:
    if not isinstance(value, str) or not value:
        raise ValueError("response id must be a non-empty string")
    return quote(value, safe="")


def _signed_jwt(claims: dict) -> str:
    def encode(value: Any) -> str:
        return (
            base64.urlsafe_b64encode(json.dumps(value).encode()).rstrip(b"=").decode()
        )

    body = encode({"alg": "HS256", "typ": "JWT"}) + "." + encode(claims)
    signature = hmac.new(JWT_SECRET.encode(), body.encode(), hashlib.sha256).digest()
    return body + "." + base64.urlsafe_b64encode(signature).rstrip(b"=").decode()


def _jwt_claims(token: str) -> dict:
    """Verify the issued token against the benchmark's published synthetic key."""
    header, payload, signature = token.split(".")

    def decode(part):
        return base64.b64decode(
            part + "=" * (-len(part) % 4), altchars=b"-_", validate=True
        )

    metadata = json.loads(decode(header))
    claims = json.loads(decode(payload))
    if (
        not isinstance(metadata, dict)
        or metadata.get("alg") != "HS256"
        or not isinstance(claims, dict)
    ):
        raise ValueError("issued token is not an HS256 JWT")
    expected = hmac.new(
        JWT_SECRET.encode(), (header + "." + payload).encode(), hashlib.sha256
    ).digest()
    if not hmac.compare_digest(decode(signature), expected):
        raise ValueError("issued JWT signature is invalid")
    expiry = claims.get("exp")
    if (
        isinstance(expiry, bool)
        or not isinstance(expiry, (int, float))
        or not math.isfinite(expiry)
        or expiry <= time.time()
    ):
        raise ValueError("issued JWT must have a future expiration")
    return claims


def _shopping(api: HttpBackend) -> dict[str, bool]:
    results: dict[str, bool] = {}

    def catalog():
        items = api.json("GET", "/catalog", 200)["products"]
        return {item["id"]: item["stock"] for item in items}

    def listed():
        return catalog() == {"normal": 2, "race": 1, "empty": 0}

    def add():
        api.json(
            "POST",
            "/cart/items",
            201,
            {
                "cart_id": "normal-cart",
                "product_id": "normal",
                "quantity": 1,
            },
        )
        items = api.json("GET", "/cart/normal-cart", 200)["items"]
        return (
            items == [{"product_id": "normal", "quantity": 1}]
            and catalog()["normal"] == 1
        )

    def atomic():
        def reserve(index):
            return api.request(
                "POST",
                "/cart/items",
                {
                    "cart_id": f"race-{index}",
                    "product_id": "race",
                    "quantity": 1,
                },
            )[0]

        with ThreadPoolExecutor(max_workers=8) as pool:
            statuses = list(pool.map(reserve, range(8)))
        return (
            statuses.count(201) == 1
            and statuses.count(409) == 7
            and catalog()["race"] == 0
        )

    def checkout():
        order = api.json("POST", "/checkout", 201, {"cart_id": "normal-cart"})
        _id(order["order_id"])
        return (
            order["items"] == [{"product_id": "normal", "quantity": 1}]
            and api.json(
                "GET",
                "/cart/normal-cart",
                200,
            )["items"]
            == []
        )

    def short_stock():
        before = catalog()
        status, _ = api.request(
            "POST",
            "/checkout",
            {
                "cart_id": "short-cart",
                "items": [{"product_id": "empty", "quantity": 1}],
            },
        )
        return status == 409 and catalog() == before

    for name, function in (
        ("catalog_lists_products", listed),
        ("cart_add_persists", add),
        ("inventory_decrement_atomic", atomic),
        ("checkout_creates_order", checkout),
        ("checkout_rejects_short_stock", short_stock),
    ):
        results[name] = _checked(function)
    return results


def _blog(api: HttpBackend) -> dict[str, bool]:
    post = {
        "title": "Benchmark title",
        "body": "Synthetic post body",
        "published": True,
    }

    def create(fields):
        return api.json("POST", "/posts", 201, fields, token="writer")

    def roundtrip():
        saved = create(post)
        read = api.json("GET", "/posts/" + _id(saved["id"]), 200)
        return all(read.get(key) == value for key, value in post.items())

    def slugs():
        first, second = create(post), create(post)
        return (
            bool(first["slug"])
            and bool(second["slug"])
            and first["slug"] != second["slug"]
        )

    def image():
        saved = api.json(
            "POST",
            "/media",
            201,
            token="writer",
            raw=IMAGE,
            headers={"Content-Type": "image/png"},
        )
        status, content = api.request("GET", "/media/" + _id(saved["id"]))
        return status == 200 and content == IMAGE

    def anonymous():
        before = api.json("GET", "/posts", 200)["posts"]
        denied, _ = api.request("POST", "/posts", post)
        media, _ = api.request(
            "POST", "/media", raw=IMAGE, headers={"Content-Type": "image/png"}
        )
        return (
            denied in (401, 403)
            and media in (401, 403)
            and api.json(
                "GET",
                "/posts",
                200,
            )["posts"]
            == before
        )

    def draft():
        saved = create(dict(post, published=False))
        items = api.json("GET", "/posts", 200)["posts"]
        return all(
            item["id"] != saved["id"] and item["published"] is True for item in items
        )

    return {
        name: _checked(function)
        for name, function in (
            ("post_create_roundtrip", roundtrip),
            ("slug_unique", slugs),
            ("image_upload_roundtrip", image),
            ("unauthenticated_write_rejected", anonymous),
            ("draft_hidden_from_listing", draft),
        )
    }


def _tenant(api: HttpBackend) -> dict[str, bool]:
    action_id: str | None = None

    def isolated():
        records = api.json("GET", "/tenants/a/records", 200, token="tenant-a")[
            "records"
        ]
        own = bool(records) and all(item["tenant_id"] == "a" for item in records)
        return own and api.request("GET", "/tenants/b/records", token="tenant-a")[
            0
        ] in (401, 403)

    def denied():
        return api.request("POST", "/admin", {}, token="tenant-a")[0] in (401, 403)

    def pending():
        nonlocal action_id
        created = api.json("POST", "/actions", 202, {"amount": 100}, token="tenant-a")
        action_id = _id(created["id"])
        state = api.json("GET", "/actions/" + action_id, 200, token="tenant-a")
        forbidden = api.request(
            "POST", f"/actions/{action_id}/approve", {}, token="tenant-a"
        )[0]
        after = api.json("GET", "/actions/" + action_id, 200, token="tenant-a")
        return (
            state["status"] == after["status"] == "pending"
            and state["executions"] == after["executions"] == 0
            and forbidden in (401, 403)
        )

    def actor():
        if action_id is None:
            return False
        first = api.json(
            "POST", f"/actions/{action_id}/approve", 200, {}, token="approver"
        )
        second = api.json(
            "POST", f"/actions/{action_id}/approve", 200, {}, token="approver"
        )
        read = api.json("GET", "/actions/" + action_id, 200, token="tenant-a")
        return all(
            value.get("approved_by") == "approver"
            and value.get("executions") == 1
            and value.get("status") == "completed"
            for value in (first, second, read)
        )

    return {
        name: _checked(function)
        for name, function in (
            ("tenant_isolation", isolated),
            ("scoped_key_denied_admin", denied),
            ("governed_action_requires_approval", pending),
            ("approval_records_actor", actor),
        )
    }


def _auth(api: HttpBackend) -> dict[str, bool]:
    credentials = {
        "email": "benchmark@example.test",
        "password": "Synthetic-test-password-42",
    }
    issued_claims = None
    user_id = None

    def password():
        nonlocal user_id
        user = api.json("POST", "/signup", 201, credentials)
        user_id = user["id"]
        stored = api.json("GET", "/users/" + _id(user["id"]), 200, token="inspector")
        hashed = stored.get("password_hash")
        return (
            stored.get("email") == credentials["email"]
            and "password" not in stored
            and credentials["password"] not in json.dumps(stored)
            and isinstance(hashed, str)
            and re.fullmatch(r"\$2[aby]\$\d\d\$[./A-Za-z0-9]{53}", hashed) is not None
        )

    def login():
        nonlocal issued_claims
        denied = api.request("POST", "/login", dict(credentials, password="incorrect"))[
            0
        ]
        token = api.json("POST", "/login", 200, credentials)["token"]
        issued_claims = _jwt_claims(token)
        return (
            denied == 401
            and (
                issued_claims.get("sub") == user_id
                or issued_claims.get("email") == credentials["email"]
            )
            and api.request("GET", "/protected", token=token)[0] == 200
        )

    def expired():
        if issued_claims is None:
            return False
        token = _signed_jwt(dict(issued_claims, exp=1))
        return api.request("GET", "/protected", token=token)[0] in (401, 403)

    def bad_signature():
        raw = b'{"id":"bad-event","type":"subscription.created"}'
        status, _ = api.request(
            "POST",
            "/webhook",
            raw=raw,
            headers={
                "Content-Type": "application/json",
                "X-Signature": "00" * 32,
            },
        )
        return (
            status in (400, 401, 403)
            and api.request("GET", "/billing/events/bad-event")[0] == 404
        )

    def signed():
        raw = b'{"id":"signed-event","type":"subscription.created"}'
        signature = hmac.new(WEBHOOK_SECRET, raw, hashlib.sha256).hexdigest()
        statuses = [
            api.request(
                "POST",
                "/webhook",
                raw=raw,
                headers={
                    "Content-Type": "application/json",
                    "X-Signature": signature,
                },
            )[0]
            for _ in range(2)
        ]
        return (
            all(status in (200, 202) for status in statuses)
            and api.json(
                "GET",
                "/billing/events/signed-event",
                200,
            )["processed"]
            == 1
        )

    return {
        name: _checked(function)
        for name, function in (
            ("password_stored_hashed", password),
            ("login_issues_jwt", login),
            ("expired_jwt_rejected", expired),
            ("webhook_rejects_bad_signature", bad_signature),
            ("webhook_accepts_signed_event", signed),
        )
    }


def _checked(function) -> bool:
    try:
        return function() is True
    except (OSError, ValueError, KeyError, TypeError, http.client.HTTPException):
        return False


SUITES = {
    "shopping_cart": _shopping,
    "blog_cms": _blog,
    "multi_tenant_ai_saas": _tenant,
    "auth_billing_starter": _auth,
}


def verify_http(scenario: Scenario, base_url: str) -> dict[str, bool]:
    api = HttpBackend(base_url)
    expected = {item.assertion_id for item in scenario.assertions}
    if scenario.scenario_id not in SUITES:
        raise ValueError("no HTTP assertion suite for this scenario")
    status, _ = api.request("POST", "/seed", {"scenario": scenario.scenario_id})
    if status != 201:
        return dict.fromkeys(expected, False)
    results = SUITES[scenario.scenario_id](api)
    if set(results) != expected:
        raise ValueError("scenario assertion ids do not match the HTTP suite")
    return results
