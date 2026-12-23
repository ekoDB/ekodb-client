#!/usr/bin/env python3
"""Turn the code samples in the SDK documents into sources each SDK compiles.

A sample that no longer matches a signature then fails that SDK's unit suite,
and so `make test` and CI, instead of failing the reader who copies it.

    python3 scripts/doc-snippets.py            write the generated sources
    python3 scripts/doc-snippets.py --check    fail if they are out of date
    python3 scripts/doc-snippets.py --list     one line per sample

The documents are the source of truth. The generated files are committed, so
each SDK's own suite compiles them with no extra step:

    Rust        ekodb_client/tests/doc_snippets.rs       cargo test
    TypeScript  ekodb-client-ts/doc-snippets/*.ts        src/doc-snippets.test.ts runs tsc on them
    Kotlin      ekodb-client-kt/src/test/kotlin/io/ekodb/client/docsnippets/*.kt   gradle test
    Python      none: ekodb-client-py/tests/test_doc_snippets.py reads the documents
                through this file and runs each sample against the built module

How a sample is read
--------------------

Every fenced block tagged `rust`, `typescript`/`ts`, `javascript`/`js`,
`kotlin` or `python`/`py` in a document listed in DOCUMENTS is compiled. A
block in any other language must be listed in NOT_SDK_SOURCE (shell, build
files, Go, whose SDK is built in its own repository); an untagged block or an
unknown tag is an error, so nothing is left out by accident.

A sample is one of two things:

  * A whole program: it declares `main` (Rust `fn main`, Kotlin `fun main`).
    It is compiled as written and must import everything it uses: a Rust
    program is a module of its own, and a Kotlin program that uses a name
    another sample imports, without importing it too, is refused here.
    A TypeScript, JavaScript or Python sample is always wrapped, since those
    languages let a program run inside a function or a script as it stands.

  * A fragment: anything else. It is compiled as the body of an async function
    in which
      - `client` is a connected client, unless the fragment creates its own;
      - every name imported by any sample in the same document is in scope, so
        a document introduces an import once;
      - each name in a `given` directive is a parameter.

A directive is an HTML comment above the fence, on the lines before it:

    <!-- doc-snippets: given chatId: String; messageId: String -->

Declarations are separated by `;` and written in the sample's own language
(`chat_id: &str`, `chatId: string`, `chatId: String`). Python takes a bare name
or `name: Type`; the type is read only to check calls made on that name.

A block in an SDK language that is not code written against an SDK (the
server's own code, quoted to explain a behaviour) carries the other directive,
which must give the reason. `--list` prints the block and the reason:

    <!-- doc-snippets: not compiled: server code, not SDK code -->

A JavaScript sample is checked as TypeScript, with a destructuring `require`
read as the import it stands for. In TypeScript the package name is rewritten
to the source tree (`@ekodb/ekodb-client` to `../src/index`), so the check
reads this checkout's sources and not a build.
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# The documents whose samples are compiled, with the name each one takes in the
# generated sources.
DOCUMENTS = {
    "ekodb_client/README.md": "rust_readme",
    "ekodb-client-ts/README.md": "typescript_readme",
    "ekodb-client-py/README.md": "python_readme",
    "ekodb-client-kt/README.md": "kotlin_readme",
    "ekodb-client-kt/QUICKSTART.md": "kotlin_quickstart",
    "COMPRESSION.md": "compression",
}

LANGUAGES = {
    "rust": "rust",
    "typescript": "typescript",
    "ts": "typescript",
    "javascript": "typescript",
    "js": "typescript",
    "kotlin": "kotlin",
    "python": "python",
    "py": "python",
}

# Fence tags that are not source of an SDK built in this repository.
NOT_SDK_SOURCE = {"bash", "sh", "toml", "xml", "groovy", "kts", "json", "text", "go"}

RUST_OUT = "ekodb_client/tests/doc_snippets.rs"
TYPESCRIPT_OUT = "ekodb-client-ts/doc-snippets"
KOTLIN_OUT = "ekodb-client-kt/src/test/kotlin/io/ekodb/client/docsnippets"

TYPESCRIPT_MODULES = {
    "@ekodb/ekodb-client": "../src/index",
    "@ekodb/ekodb-client/admin": "../src/admin",
}

FENCE = re.compile(r"^```\s*([A-Za-z0-9_+-]*)\s*$")
DIRECTIVE = re.compile(r"^<!--\s*doc-snippets:\s*(.*?)\s*-->$")


class DocSnippetError(Exception):
    """A document the generator cannot read as the convention describes."""


@dataclass
class Snippet:
    document: str  # path from the repository root
    line: int  # line of the opening fence
    tag: str  # the fence tag as written
    language: str  # rust | typescript | kotlin | python
    code: str
    given: list[str] = field(default_factory=list)

    @property
    def where(self) -> str:
        return f"{self.document}:{self.line}"

    @property
    def name(self) -> str:
        return f"l{self.line}"


def read_document(document: str) -> tuple[list[Snippet], list[tuple[int, str]]]:
    """The compiled samples of one document, and its (line, tag) blocks that are not SDK source."""
    snippets: list[Snippet] = []
    other: list[tuple[int, str]] = []
    lines = (ROOT / document).read_text(encoding="utf-8").split("\n")
    given: list[str] | None = None
    reason: str | None = None  # why the next block is not compiled
    index = 0
    while index < len(lines):
        text = lines[index]
        directive = DIRECTIVE.match(text.strip())
        if directive:
            body = directive.group(1)
            if given is not None or reason is not None:
                raise DocSnippetError(
                    f"{document}:{index + 1}: a second doc-snippets directive above one fence"
                )
            if body.startswith("given "):
                given = [part.strip() for part in body[len("given ") :].split(";") if part.strip()]
            elif body.startswith("not compiled:") and body[len("not compiled:") :].strip():
                reason = body[len("not compiled:") :].strip()
            else:
                raise DocSnippetError(
                    f"{document}:{index + 1}: unknown doc-snippets directive: {body!r}"
                )
            index += 1
            continue
        fence = FENCE.match(text)
        if not fence:
            if text.strip() and (given is not None or reason is not None):
                raise DocSnippetError(
                    f"{document}:{index + 1}: a doc-snippets directive must sit above a fence"
                )
            index += 1
            continue
        start = index + 1
        tag = fence.group(1).lower()
        end = start
        while end < len(lines) and lines[end].rstrip() != "```":
            end += 1
        if end == len(lines):
            raise DocSnippetError(f"{document}:{start}: the fence is never closed")
        code = "\n".join(lines[start:end]).rstrip("\n")
        if tag in LANGUAGES and reason is not None:
            other.append((start, f"{tag}, not compiled: {reason}"))
        elif tag in LANGUAGES:
            snippets.append(Snippet(document, start, tag, LANGUAGES[tag], code, given or []))
        elif tag in NOT_SDK_SOURCE:
            if given is not None or reason is not None:
                raise DocSnippetError(
                    f"{document}:{start}: a doc-snippets directive on a `{tag}` block, which is never compiled"
                )
            other.append((start, tag))
        else:
            raise DocSnippetError(
                f"{document}:{start}: fence tag {tag or '(none)'!r} is neither an SDK language nor listed in NOT_SDK_SOURCE"
            )
        given = reason = None
        index = end + 1
    if given is not None or reason is not None:
        raise DocSnippetError(f"{document}: a doc-snippets directive is followed by no fence")
    return snippets, other


def snippets(language: str | None = None) -> list[Snippet]:
    """Every compiled sample, in document order, optionally for one language."""
    found = [s for document in DOCUMENTS for s in read_document(document)[0]]
    return [s for s in found if language is None or s.language == language]


def by_document(language: str) -> dict[str, list[Snippet]]:
    grouped: dict[str, list[Snippet]] = {}
    for snippet in snippets(language):
        grouped.setdefault(snippet.document, []).append(snippet)
    return grouped


def indent(code: str, prefix: str) -> str:
    return "\n".join(prefix + line if line.strip() else "" for line in code.split("\n"))


def header(comment: str, document: str | None = None) -> str:
    source = f"the samples in {document}" if document else "the samples in the SDK documents"
    return (
        f"{comment} @generated by scripts/doc-snippets.py from {source}.\n"
        f"{comment} Do not edit: change the document, then run `make doc-snippets`.\n"
        f"{comment} The convention a sample is read by is at the top of that script.\n"
    )


# ---------------------------------------------------------------------------
# Rust
# ---------------------------------------------------------------------------

RUST_MAIN = re.compile(r"^\s*(?:pub\s+)?(?:async\s+)?fn\s+main\s*\(", re.M)
RUST_USE = re.compile(r"^use\s+([^;]+);[ \t]*\n?", re.M)


def rust_use_leaves(tree: str) -> list[str]:
    """`a::{b, c::{d, e as f}}` as its leaf paths: a::b, a::c::d, a::c::e as f."""
    # Drop every space but the ones around a rename.
    tree = "".join(re.sub(r"\s+as\s+", "\0", tree).split()).replace("\0", " as ")
    brace = tree.find("{")
    if brace == -1:
        return [tree.strip()]
    if not tree.rstrip().endswith("}"):
        raise DocSnippetError(f"cannot read the use tree {tree!r}")
    prefix, inner = tree[:brace], tree.rstrip()[brace + 1 : -1]
    parts, depth, current = [], 0, ""
    for char in inner:
        if char == "," and depth == 0:
            parts.append(current)
            current = ""
            continue
        depth += char == "{"
        depth -= char == "}"
        current += char
    parts.append(current)
    leaves = []
    for part in (p.strip() for p in parts):
        if not part:
            continue
        if part == "self":
            leaves.append(prefix.rstrip(":"))
        else:
            leaves.extend(rust_use_leaves(prefix + part))
    return leaves


def generate_rust() -> dict[str, str]:
    out = [
        header("//"),
        "//",
        "// Nothing here runs: every sample is compiled, which is the check.",
        "#![allow(warnings, clippy::all)]",
        "",
    ]
    for document, found in by_document("rust").items():
        uses: list[str] = []
        bodies: list[str] = []
        for snippet in found:
            # What a whole program imports is in scope for the fragments too.
            for match in RUST_USE.finditer(snippet.code):
                for leaf in rust_use_leaves(match.group(1)):
                    if leaf not in uses:
                        uses.append(leaf)
            if RUST_MAIN.search(snippet.code):
                bodies.append(
                    f"    // {snippet.where}\n    mod {snippet.name} {{\n{indent(snippet.code, '        ')}\n    }}\n"
                )
                continue
            body = RUST_USE.sub("", snippet.code).strip("\n")
            params = "".join(f", {declaration}" for declaration in snippet.given)
            bodies.append(
                f"    // {snippet.where}\n"
                f"    async fn {snippet.name}(client: ekodb_client::Client{params}) -> Result<(), Box<dyn std::error::Error>> {{\n"
                f"{indent(body, '        ')}\n"
                f"        Ok(())\n"
                f"    }}\n"
            )
        out.append(f"// {document}")
        out.append("#[rustfmt::skip]")
        out.append(f"mod {DOCUMENTS[document]} {{")
        out.extend(f"    use {leaf};" for leaf in sorted(uses))
        if uses:
            out.append("")
        out.append("\n".join(bodies).rstrip("\n"))
        out.append("}")
        out.append("")
    return {RUST_OUT: "\n".join(out).rstrip("\n") + "\n"}


# ---------------------------------------------------------------------------
# TypeScript (and JavaScript, checked as TypeScript)
# ---------------------------------------------------------------------------

TS_IMPORT = re.compile(
    r"^import\s+(type\s+)?(?:(\*\s+as\s+\w+|\w+)\s*,?\s*)?(?:\{([^}]*)\})?\s*from\s+[\"']([^\"']+)[\"'];?[ \t]*\n?",
    re.M,
)
TS_REQUIRE = re.compile(
    r"^const\s+\{([^}]*)\}\s*=\s*require\(\s*[\"']([^\"']+)[\"']\s*\);?[ \t]*\n?", re.M
)
TS_DECLARES_CLIENT = re.compile(r"^\s*(?:const|let|var)\s+client\b", re.M)


def generate_typescript() -> dict[str, str]:
    files: dict[str, str] = {}
    for document, found in by_document("typescript").items():
        named: dict[str, list[str]] = {}
        whole: list[str] = []
        bodies: list[str] = []

        def module_path(name: str, where: str) -> str:
            if name not in TYPESCRIPT_MODULES:
                raise DocSnippetError(f"{where}: no source path is known for the module {name!r}")
            return TYPESCRIPT_MODULES[name]

        def add_named(module: str, names: str, type_only: bool) -> None:
            for item in (n.strip() for n in names.split(",")):
                if not item:
                    continue
                if type_only and not item.startswith("type "):
                    item = f"type {item}"
                bucket = named.setdefault(module, [])
                plain = item.removeprefix("type ")
                # A value import also serves as the type, so it replaces a type-only one.
                if plain in bucket or (item.startswith("type ") and item in bucket):
                    continue
                if not item.startswith("type ") and f"type {plain}" in bucket:
                    bucket.remove(f"type {plain}")
                bucket.append(item)

        add_named(TYPESCRIPT_MODULES["@ekodb/ekodb-client"], "EkoDBClient", False)
        for snippet in found:
            body = snippet.code
            for match in TS_IMPORT.finditer(body):
                type_only, default, names, module = match.groups()
                path = module_path(module, snippet.where)
                if default:
                    line = f'import {"type " if type_only else ""}{default} from "{path}";'
                    if line not in whole:
                        whole.append(line)
                if names:
                    add_named(path, names, bool(type_only))
            body = TS_IMPORT.sub("", body)
            for match in TS_REQUIRE.finditer(body):
                add_named(module_path(match.group(2), snippet.where), match.group(1), False)
            body = TS_REQUIRE.sub("", body).strip("\n")
            params = [] if TS_DECLARES_CLIENT.search(body) else ["client: EkoDBClient"]
            params.extend(snippet.given)
            bodies.append(
                f"// {snippet.where}\n"
                f"export async function {snippet.name}({', '.join(params)}): Promise<void> {{\n"
                f"{indent(body, '  ')}\n"
                f"}}\n"
            )
        imports = [
            f'import {{ {", ".join(sorted(names, key=lambda n: n.removeprefix("type ")))} }} from "{module}";'
            for module, names in sorted(named.items())
        ]
        text = (
            header("//", document) + "\n" + "\n".join(whole + imports) + "\n\n" + "\n".join(bodies)
        )
        files[f"{TYPESCRIPT_OUT}/{DOCUMENTS[document].replace('_', '-')}.ts"] = (
            text.rstrip("\n") + "\n"
        )
    return files


# ---------------------------------------------------------------------------
# Kotlin
# ---------------------------------------------------------------------------

KOTLIN_MAIN = re.compile(r"^\s*(?:suspend\s+)?fun\s+main\s*\(", re.M)
KOTLIN_IMPORT = re.compile(r"^import\s+(\S+(?:\s+as\s+\w+)?)[ \t]*\n?", re.M)


def generate_kotlin() -> dict[str, str]:
    files: dict[str, str] = {}
    for document, found in by_document("kotlin").items():
        name = DOCUMENTS[document]
        imports = ["io.ekodb.client.EkoDBClient"]
        bodies: list[str] = []
        for snippet in found:
            for match in KOTLIN_IMPORT.finditer(snippet.code):
                if match.group(1) not in imports:
                    imports.append(match.group(1))
        for snippet in found:
            own = [match.group(1) for match in KOTLIN_IMPORT.finditer(snippet.code)]
            body = KOTLIN_IMPORT.sub("", snippet.code).strip("\n")
            if KOTLIN_MAIN.search(body):
                # One file holds a document's samples, so the compiler would lend
                # a whole program the imports of the others. Refuse that here.
                for item in imports:
                    simple = item.split(" as ")[-1].rsplit(".", 1)[-1]
                    if (
                        simple != "*"
                        and item not in own
                        and re.search(rf"\b{re.escape(simple)}\b", body)
                    ):
                        raise DocSnippetError(
                            f"{snippet.where}: the program uses `{simple}` and does not import {item}"
                        )
                bodies.append(
                    f"// {snippet.where}\nobject {snippet.name.upper()} {{\n{indent(body, '    ')}\n}}\n"
                )
                continue
            params = "".join(f", {declaration}" for declaration in snippet.given)
            bodies.append(
                f"// {snippet.where}\n"
                f"suspend fun {snippet.name}(client: EkoDBClient{params}) {{\n"
                f"{indent(body, '    ')}\n"
                f"}}\n"
            )
        text = (
            header("//", document)
            + "//\n// Nothing here runs: every sample is compiled with the test sources, which is the check.\n"
            + '@file:Suppress("unused", "UNUSED_VARIABLE", "UNUSED_PARAMETER", "NAME_SHADOWING", "RedundantSuspendModifier")\n\n'
            + f"package io.ekodb.client.docsnippets.{name.replace('_', '')}\n\n"
            + "\n".join(f"import {item}" for item in sorted(imports))
            + "\n\n"
            + "\n".join(bodies)
        )
        class_name = "".join(part.capitalize() for part in name.split("_"))
        files[f"{KOTLIN_OUT}/{class_name}Snippets.kt"] = text.rstrip("\n") + "\n"
    return files


# ---------------------------------------------------------------------------
# Command line
# ---------------------------------------------------------------------------


def generated() -> dict[str, str]:
    files: dict[str, str] = {}
    files.update(generate_rust())
    files.update(generate_typescript())
    files.update(generate_kotlin())
    return files


def existing() -> set[str]:
    """The generated files on disk, so one a document no longer feeds is noticed."""
    found = set()
    if (ROOT / RUST_OUT).exists():
        found.add(RUST_OUT)
    for directory, pattern in ((TYPESCRIPT_OUT, "*.ts"), (KOTLIN_OUT, "*.kt")):
        found.update(str(path.relative_to(ROOT)) for path in (ROOT / directory).glob(pattern))
    return found


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--check", action="store_true", help="fail if a generated source is out of date"
    )
    mode.add_argument(
        "--list",
        action="store_true",
        help="print one line per sample and per block that is not compiled",
    )
    args = parser.parse_args()

    try:
        if args.list:
            for document in DOCUMENTS:
                found, other = read_document(document)
                for snippet in found:
                    print(f"{snippet.where}\t{snippet.language}\tcompiled")
                for line, tag in other:
                    print(f"{document}:{line}\t{tag}\tnot SDK source")
            return 0
        files = generated()
    except DocSnippetError as error:
        print(f"doc-snippets: {error}", file=sys.stderr)
        return 1

    stale = sorted(existing() - set(files))
    if args.check:
        wrong = [
            path
            for path, text in files.items()
            if not (ROOT / path).exists() or (ROOT / path).read_text(encoding="utf-8") != text
        ]
        for path in wrong:
            print(f"doc-snippets: {path} does not match the documents", file=sys.stderr)
        for path in stale:
            print(f"doc-snippets: {path} is generated from no document", file=sys.stderr)
        if wrong or stale:
            print("doc-snippets: run `make doc-snippets` and commit the result", file=sys.stderr)
            return 1
        print(
            f"doc-snippets: {len(files)} generated sources match the {len(DOCUMENTS)} documents"
        )
        return 0

    for path, text in files.items():
        target = ROOT / path
        target.parent.mkdir(parents=True, exist_ok=True)
        if not target.exists() or target.read_text(encoding="utf-8") != text:
            target.write_text(text, encoding="utf-8")
            print(f"doc-snippets: wrote {path}")
    for path in stale:
        (ROOT / path).unlink()
        print(f"doc-snippets: removed {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
