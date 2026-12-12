"""Query index management: the typed Python methods over /api/indexes/query.

A local HTTP server records what the Rust transport actually sends, so each test
asserts the method, path and JSON body on the wire, not only the return value.
"""

import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import pytest
from ekodb_client import ApiError, Client
from ekodb_client._ekodb_client import SerializationFormat

COMPOSITE = {
    "label": "one_membership_per_person",
    "collection": "memberships",
    "fields": ["person_id", "club_id"],
    "index_type": "Hash",
    "unique": True,
    "sparse": False,
}


@pytest.fixture
def server():
    """A server whose answers are set per test in `replies`, recording each request."""
    state = {"recorded": [], "replies": {}}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def send_json(self, status, value):
            body = json.dumps(value).encode()
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def read_body(self):
            length = int(self.headers.get("Content-Length") or 0)
            return self.rfile.read(length).decode() if length else ""

        def route(self, method):
            body = self.read_body()
            if self.path == "/api/auth/token":
                self.send_json(200, {"token": "mock_jwt_token"})
                return
            state["recorded"].append(
                {
                    "method": method,
                    "path": self.path,
                    "body": json.loads(body) if body else None,
                    "authorization": self.headers.get("Authorization"),
                }
            )
            status, value = state["replies"][(method, self.path)]
            self.send_json(status, value)

        def do_POST(self):
            self.route("POST")

        def do_GET(self):
            self.route("GET")

        def do_DELETE(self):
            self.route("DELETE")

    httpd = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    state["url"] = f"http://127.0.0.1:{httpd.server_address[1]}"
    try:
        yield state
    finally:
        httpd.shutdown()
        httpd.server_close()
        thread.join()


def make_client(url):
    return Client.new(
        url,
        "test-api-key",
        should_retry=False,
        format=SerializationFormat.Json,
    )


@pytest.mark.asyncio
async def test_create_query_index_posts_the_composite_unique_definition(server):
    server["replies"][("POST", "/api/indexes/query/memberships")] = (
        201,
        {"status": "success", "message": "created", "index": COMPOSITE},
    )
    client = make_client(server["url"])

    index = await client.create_query_index(
        "memberships",
        "one_membership_per_person",
        ["person_id", "club_id"],
        index_type="Hash",
        unique=True,
        sparse=False,
    )

    (sent,) = server["recorded"]
    assert sent["method"] == "POST"
    assert sent["path"] == "/api/indexes/query/memberships"
    assert sent["authorization"] == "Bearer mock_jwt_token"
    assert sent["body"] == {
        "label": "one_membership_per_person",
        "fields": ["person_id", "club_id"],
        "index_type": "Hash",
        "unique": True,
        "sparse": False,
    }
    assert index == {
        "label": "one_membership_per_person",
        "collection": "memberships",
        "field": None,
        "fields": ["person_id", "club_id"],
        "index_type": "Hash",
        "unique": True,
        "sparse": False,
    }


@pytest.mark.asyncio
async def test_create_query_index_defaults_to_a_non_unique_hash_index(server):
    server["replies"][("POST", "/api/indexes/query/memberships")] = (
        201,
        {
            "status": "success",
            "message": "created",
            "index": {
                **COMPOSITE,
                "fields": ["person_id"],
                "field": "person_id",
                "unique": False,
            },
        },
    )
    client = make_client(server["url"])

    await client.create_query_index("memberships", "by_person", ["person_id"])

    assert server["recorded"][0]["body"] == {
        "label": "by_person",
        "fields": ["person_id"],
        "index_type": "Hash",
        "unique": False,
        "sparse": False,
    }


@pytest.mark.asyncio
async def test_create_query_index_sends_btree_and_accepts_any_case(server):
    server["replies"][("POST", "/api/indexes/query/memberships")] = (
        201,
        {
            "status": "success",
            "message": "created",
            "index": {**COMPOSITE, "index_type": "BTree"},
        },
    )
    client = make_client(server["url"])

    index = await client.create_query_index(
        "memberships", "by_person", ["person_id"], index_type="btree"
    )

    assert server["recorded"][0]["body"]["index_type"] == "BTree"
    assert index["index_type"] == "BTree"


@pytest.mark.asyncio
async def test_create_query_index_refuses_an_unknown_index_type_before_sending(server):
    client = make_client(server["url"])

    with pytest.raises(ValueError, match="index_type must be"):
        await client.create_query_index(
            "memberships", "x", ["person_id"], index_type="GIN"
        )
    assert server["recorded"] == []


@pytest.mark.asyncio
async def test_create_query_index_refuses_a_blank_label_before_sending(server):
    client = make_client(server["url"])

    with pytest.raises(ValueError, match="A query index needs a label"):
        await client.create_query_index("memberships", "   ", ["person_id"])
    assert server["recorded"] == []


@pytest.mark.asyncio
async def test_create_query_index_refuses_a_plus_in_a_field_name_before_sending(server):
    client = make_client(server["url"])

    with pytest.raises(ValueError, match="cannot contain '\\+'"):
        await client.create_query_index("memberships", "x", ["person+id"])
    assert server["recorded"] == []


@pytest.mark.asyncio
async def test_create_query_index_surfaces_a_409_as_an_api_error_naming_the_values(
    server,
):
    server["replies"][("POST", "/api/indexes/query/memberships")] = (
        409,
        {
            "error": "cannot create a unique index on [person_id, club_id] in collection "
            "'memberships': stored records already share values"
        },
    )
    client = make_client(server["url"])

    with pytest.raises(ApiError) as failure:
        await client.create_query_index(
            "memberships",
            "one_membership_per_person",
            ["person_id", "club_id"],
            unique=True,
        )

    assert failure.value.status == 409
    assert "stored records already share values" in failure.value.message


@pytest.mark.asyncio
async def test_list_query_indexes_reads_single_and_composite_indexes(server):
    single = {
        "label": "by_person",
        "collection": "memberships",
        "field": "person_id",
        "fields": ["person_id"],
        "index_type": "BTree",
        "unique": False,
        "sparse": True,
    }
    server["replies"][("GET", "/api/indexes/query/memberships")] = (
        200,
        {"collection": "memberships", "indexes": [single, COMPOSITE], "count": 2},
    )
    client = make_client(server["url"])

    indexes = await client.list_query_indexes("memberships")

    assert server["recorded"][0]["method"] == "GET"
    assert server["recorded"][0]["path"] == "/api/indexes/query/memberships"
    assert indexes == [single, {**COMPOSITE, "field": None}]
    assert indexes[1]["field"] is None


@pytest.mark.asyncio
async def test_delete_query_index_names_a_composite_index_by_its_joined_fields(server):
    server["replies"][
        ("DELETE", "/api/indexes/query/memberships/person_id+club_id")
    ] = (200, {"status": "success", "message": "deleted", "index": None})
    client = make_client(server["url"])

    await client.delete_query_index("memberships", ["person_id", "club_id"])

    assert server["recorded"][0]["method"] == "DELETE"
    assert (
        server["recorded"][0]["path"]
        == "/api/indexes/query/memberships/person_id+club_id"
    )


@pytest.mark.asyncio
async def test_delete_query_index_refuses_a_plus_in_a_field_before_sending(server):
    client = make_client(server["url"])

    with pytest.raises(ValueError, match="cannot contain '\\+'"):
        await client.delete_query_index("memberships", ["a+b"])
    assert server["recorded"] == []
