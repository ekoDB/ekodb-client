"""Check the Python samples in the SDK documents against the built module.

Python has no compiler to hand the samples to, so each one is checked twice:

1. Every call on a client, a WebSocket client, a receiver or an admin client is
   bound to the real method's signature: the method exists, and the sample
   passes a number of arguments and keyword names it accepts. This reads the
   whole sample, the branches that do not run included.
2. The sample runs. A call reaches the real method, so the binding converts
   each argument and refuses one of the wrong type, as it would for a reader.
   The client points at a local server that only issues a token and answers
   404, so nothing leaves this machine and no data is written. What the server
   would have returned is replaced by a stand-in value the sample can index,
   iterate and print.

scripts/doc-snippets.py finds the samples and describes how one is read (what
`client` is, what a `given` directive adds).
"""

import ast
import asyncio
import importlib.util
import inspect
import json
import sys
import threading
import traceback
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from unittest import mock

import pytest

import ekodb_client
from ekodb_client import admin as ekodb_admin

ROOT = Path(__file__).resolve().parents[2]

# The real classes: the names in `ekodb_client` are replaced while a sample runs.
CLIENT = ekodb_client.Client
ADMIN_CLIENT = ekodb_admin.AdminClient
KNOWN_TYPES = {
    "Client": CLIENT,
    "AdminClient": ADMIN_CLIENT,
    "WebSocketClient": ekodb_client.WebSocketClient,
    "SubscriptionReceiver": ekodb_client.SubscriptionReceiver,
    "ChatStreamReceiver": ekodb_client.ChatStreamReceiver,
}
# What a method call returns, where the sample goes on to call the result.
RETURNS = {
    (CLIENT, "websocket"): ekodb_client.WebSocketClient,
    (CLIENT, "subscribe_sse"): ekodb_client.SubscriptionReceiver,
    (ekodb_client.WebSocketClient, "chat_send"): ekodb_client.ChatStreamReceiver,
}
URL_SCHEMES = ("http://", "https://", "ws://", "wss://")
RUN_SECONDS = 60


def _load_extractor():
    path = ROOT / "scripts" / "doc-snippets.py"
    spec = importlib.util.spec_from_file_location("doc_snippets", path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


EXTRACTOR = _load_extractor()
SNIPPETS = EXTRACTOR.snippets("python")


def _given(snippet):
    """The names a `given` directive declares, each with its type name or None."""
    names = {}
    for declaration in snippet.given:
        name, _, kind = declaration.partition(":")
        names[name.strip()] = kind.strip() or None
    return names


def _document_imports(document):
    """Every import statement of every sample in the document, as source."""
    lines = []
    for snippet in SNIPPETS:
        if snippet.document != document:
            continue
        for node in ast.parse(snippet.code).body:
            if isinstance(node, (ast.Import, ast.ImportFrom)):
                lines.append(ast.unparse(node))
    return "\n".join(lines)


# ---------------------------------------------------------------------------
# 1. Signatures
# ---------------------------------------------------------------------------


def _dotted(node):
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        owner = _dotted(node.value)
        return f"{owner}.{node.attr}" if owner else None
    return None


def _call(node):
    """The call an expression makes, awaited or not."""
    if isinstance(node, ast.Await):
        node = node.value
    return node if isinstance(node, ast.Call) else None


def _result_type(call, types):
    callee = _dotted(call.func)
    if callee == "Client.new":
        return CLIENT
    if callee == "AdminClient":
        return ADMIN_CLIENT
    if isinstance(call.func, ast.Attribute) and isinstance(call.func.value, ast.Name):
        return RETURNS.get((types.get(call.func.value.id), call.func.attr))
    return None


def _receiver_types(tree, snippet):
    """The SDK type of each name the sample calls methods on."""
    types = {"client": CLIENT}
    for name, kind in _given(snippet).items():
        if kind in KNOWN_TYPES:
            types[name] = KNOWN_TYPES[kind]
    # Twice, so a name assigned from a call on a name assigned further down
    # the walk is still found.
    for _ in range(2):
        for node in ast.walk(tree):
            targets, value = [], None
            if isinstance(node, ast.Assign):
                targets, value = node.targets, node.value
            elif isinstance(node, (ast.AnnAssign, ast.NamedExpr)):
                targets, value = [node.target], node.value
            elif isinstance(node, ast.withitem) and node.optional_vars is not None:
                targets, value = [node.optional_vars], node.context_expr
            call = _call(value) if value is not None else None
            if call is None:
                continue
            kind = _result_type(call, types)
            for target in targets:
                if kind is not None and isinstance(target, ast.Name):
                    types[target.id] = kind
    return types


def _bind(function, positional, keywords, where):
    """Fail unless `function` accepts this many arguments and these keywords."""
    try:
        signature = inspect.signature(function)
    except (TypeError, ValueError) as error:
        pytest.fail(f"{where}: cannot read the signature to check against: {error}")
    parameters = list(signature.parameters)
    receiver = [None] if parameters[:1] == ["self"] else []
    try:
        signature.bind(*receiver, *positional, **keywords)
    except TypeError as error:
        pytest.fail(f"{where} does not match {signature}: {error}")


def _check_signatures(snippet, tree):
    types = _receiver_types(tree, snippet)
    for node in ast.walk(tree):
        if not isinstance(node, ast.Call):
            continue
        line = snippet.line + node.lineno
        if any(isinstance(argument, ast.Starred) for argument in node.args) or any(
            keyword.arg is None for keyword in node.keywords
        ):
            continue  # *args or **kwargs: the run checks these
        positional = [None] * len(node.args)
        keywords = {keyword.arg: None for keyword in node.keywords}
        callee = _dotted(node.func)
        if callee == "Client.new":
            _bind(
                CLIENT.new,
                positional,
                keywords,
                f"{snippet.document}:{line}: Client.new",
            )
        elif callee == "AdminClient":
            _bind(
                ADMIN_CLIENT,
                positional,
                keywords,
                f"{snippet.document}:{line}: AdminClient",
            )
        elif isinstance(node.func, ast.Attribute) and isinstance(
            node.func.value, ast.Name
        ):
            owner = types.get(node.func.value.id)
            if owner is None:
                continue
            where = f"{snippet.document}:{line}: {owner.__name__}.{node.func.attr}"
            method = getattr(owner, node.func.attr, None)
            if method is None:
                pytest.fail(f"{where} does not exist")
            _bind(method, positional, keywords, where)


def _check_addresses(snippet, tree):
    """An address may only be written where the run replaces it with the stub's.

    Anywhere else it would be dialled for real, so the sample is refused before
    it runs.
    """
    replaced = set()
    for node in ast.walk(tree):
        if not isinstance(node, ast.Call) or not node.args:
            continue
        callee = _dotted(node.func) or ""
        if callee in ("Client.new", "AdminClient") or callee.endswith(".websocket"):
            replaced.add(id(node.args[0]))
    for node in ast.walk(tree):
        if (
            isinstance(node, ast.Constant)
            and isinstance(node.value, str)
            and any(scheme in node.value for scheme in URL_SCHEMES)
            and id(node) not in replaced
        ):
            pytest.fail(
                f"{snippet.document}:{snippet.line + node.lineno}: an address outside "
                "Client.new(), AdminClient() and websocket(): this check cannot keep "
                "the sample from dialling it"
            )


def _check_main_runs(snippet, tree):
    defines = any(
        isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))
        and node.name == "main"
        for node in tree.body
    )
    calls = any(
        isinstance(node, ast.Call) and _dotted(node.func) == "main"
        for node in ast.walk(tree)
    )
    if defines and not calls:
        pytest.fail(f"{snippet.where}: defines main() and never runs it")


# ---------------------------------------------------------------------------
# 2. The run
# ---------------------------------------------------------------------------


async def _resolved(value):
    return value


class Stub(str):
    """What a call the stub server refused resolves to.

    It is a `str`, so the binding accepts it where a sample passes on an id it
    read from an earlier answer. It can also be indexed, iterated (one item),
    measured, formatted, called and awaited, each giving another stand-in.
    `recv()` gives one event and then `None`, so a receive loop ends.
    """

    def __new__(cls):
        return super().__new__(cls, "stub")

    def __init__(self):
        self._received = False

    def __getitem__(self, key):
        return Stub()

    def __iter__(self):
        return iter([Stub()])

    def __len__(self):
        return 1

    def __format__(self, spec):
        return "stub"

    def __eq__(self, other):
        return False

    __hash__ = str.__hash__

    def __call__(self, *args, **kwargs):
        return Stub()

    def __await__(self):
        return _resolved(Stub()).__await__()

    async def __aenter__(self):
        return self

    async def __aexit__(self, *error):
        return False

    async def _recv(self):
        first, self._received = not self._received, True
        return Stub() if first else None

    def __getattr__(self, name):
        if name.startswith("__"):
            raise AttributeError(name)
        return self._recv if name == "recv" else Stub()


async def _settled(awaitable):
    """The answer, or a stand-in when the stub server refused the request.

    A TypeError or ValueError is the binding refusing an argument, which is what
    this check is for, so it is raised.
    """
    try:
        return await awaitable
    except (TypeError, ValueError):
        raise
    except Exception:
        return Stub()


class Checked:
    """A real SDK object: each call reaches the real method."""

    def __init__(self, target):
        self._target = target

    def __getattr__(self, name):
        attribute = getattr(self._target, name)
        if not callable(attribute):
            return attribute

        def call(*args, **kwargs):
            if name == "websocket":
                # A connection needs a server that speaks WebSocket.
                _bind(
                    attribute, [None] * len(args), dict.fromkeys(kwargs), "websocket()"
                )
                return _resolved(Typed(ekodb_client.WebSocketClient))
            result = attribute(*args, **kwargs)
            return _settled(result) if inspect.isawaitable(result) else result

        return call


class Typed:
    """An SDK object that exists only with a live server behind it.

    A call is bound to the real method's signature and gives a stand-in; the
    binding does not see the arguments, so their types are not checked.
    """

    def __init__(self, kind):
        self._kind = kind

    def __getattr__(self, name):
        method = getattr(self._kind, name)

        def call(*args, **kwargs):
            where = f"{self._kind.__name__}.{name}"
            _bind(method, [None] * len(args), dict.fromkeys(kwargs), where)
            return Stub()

        return call


@pytest.fixture(scope="module")
def stub_url():
    """A server that issues a token and answers 404 to everything else."""

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def reply(self, status, value):
            body = json.dumps(value).encode()
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def answer(self):
            self.rfile.read(int(self.headers.get("Content-Length") or 0))
            if self.command == "POST" and self.path == "/api/auth/token":
                self.reply(200, {"token": "doc.snippet.token"})
            else:
                self.reply(404, {"error": "Not found"})

        do_GET = do_POST = do_PUT = do_PATCH = do_DELETE = answer

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        yield f"http://127.0.0.1:{server.server_address[1]}"
    finally:
        server.shutdown()
        server.server_close()
        thread.join()


def _facades(stub_url):
    """`Client` and `AdminClient` as the sample sees them: real, at the stub's address."""

    class Client:
        @staticmethod
        def new(*args, **kwargs):
            bound = inspect.signature(CLIENT.new).bind(*args, **kwargs)
            bound.arguments["base_url"] = stub_url
            bound.arguments["should_retry"] = False
            return Checked(CLIENT.new(*bound.args, **bound.kwargs))

    def AdminClient(base_url, *args, **kwargs):
        return Checked(ADMIN_CLIENT(stub_url, *args, **kwargs))

    return Client, AdminClient


def _run(snippet, namespace):
    """Run the sample in a thread of its own, so `asyncio.run` in it works."""
    failure = []

    def target():
        try:
            code = compile(
                snippet.code,
                snippet.where,
                "exec",
                flags=ast.PyCF_ALLOW_TOP_LEVEL_AWAIT,
            )
            # The code run here is this repository's own documentation, which
            # is reviewed as code is. Running it is the check.
            if code.co_flags & inspect.CO_COROUTINE:
                asyncio.run(eval(code, namespace))
            else:
                exec(code, namespace)
        except BaseException as error:
            lines = [
                frame.lineno
                for frame in traceback.extract_tb(error.__traceback__)
                if frame.filename == snippet.where
            ]
            line = snippet.line + lines[-1] if lines else snippet.line
            failure.append(
                f"{snippet.document}:{line}: {type(error).__name__}: {error}"
            )

    thread = threading.Thread(target=target, daemon=True)
    thread.start()
    thread.join(RUN_SECONDS)
    if thread.is_alive():
        pytest.fail(f"{snippet.where}: still running after {RUN_SECONDS} seconds")
    if failure:
        pytest.fail(failure[0])


def test_the_documents_have_python_samples():
    assert SNIPPETS, "scripts/doc-snippets.py found no Python sample in the documents"


@pytest.mark.parametrize("snippet", SNIPPETS, ids=[s.where for s in SNIPPETS])
def test_sample_matches_the_built_module(snippet, stub_url):
    tree = ast.parse(snippet.code, snippet.where)
    _check_main_runs(snippet, tree)
    _check_addresses(snippet, tree)
    _check_signatures(snippet, tree)

    client_facade, admin_facade = _facades(stub_url)
    with (
        mock.patch.object(ekodb_client, "Client", client_facade),
        mock.patch.object(ekodb_admin, "AdminClient", admin_facade),
    ):
        namespace = {"__name__": "__doc_snippet__"}
        exec(_document_imports(snippet.document), namespace)
        namespace["client"] = client_facade.new(stub_url, "doc-snippet-key")
        for name, kind in _given(snippet).items():
            if kind == "WebSocketClient":
                namespace[name] = Typed(ekodb_client.WebSocketClient)
            else:
                namespace[name] = Stub()
        _run(snippet, namespace)
