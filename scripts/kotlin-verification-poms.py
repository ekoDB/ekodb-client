#!/usr/bin/env python3
"""Ensure Gradle verification-metadata.xml lists a .pom entry for every .module component.

Online Gradle reads a dependency's Gradle module metadata (.module) first and
never downloads its .pom, so `--write-verification-metadata sha256` records the
component without a .pom checksum. Offline Gradle builds need each module's
.pom in the mirrored repository, so missing .pom entries break offline builds.

Usage:
    python3 scripts/kotlin-verification-poms.py [--check] [--repo [LABEL=]URL ...] <xml> [<xml> ...]
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import sys
import tempfile
import urllib.error
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path
from xml.sax.saxutils import escape

GRADLE_NS = "https://schema.gradle.org/dependency-verification"
NS = {"g": GRADLE_NS}

DEFAULT_REPOS: tuple[tuple[str, str], ...] = (
    ("Maven Central", "https://repo.maven.apache.org/maven2"),
    ("Gradle Plugin Portal", "https://plugins.gradle.org/m2"),
)

MAX_POM_BYTES = 10 * 1024 * 1024  # 10 MiB hard cap for a single POM file

COMMENT_OR_COMPONENT_RE = re.compile(
    r"<!--.*?-->|(<component\b([^>]*)>(.*?)</component>)",
    re.DOTALL,
)
ATTR_RE = re.compile(r'\b([A-Za-z_][A-Za-z0-9_.-]*)\s*=\s*"([^"]*)"')
ARTIFACT_BLOCK_RE = re.compile(
    r"(?P<indent>[ \t]*)<artifact\b(?P<attrs>[^>]*)>.*?</artifact>[ \t]*\r?\n?",
    re.DOTALL,
)
SHA_INDENT_RE = re.compile(r"^([ \t]*)<sha256\b", re.MULTILINE)


@dataclass(frozen=True)
class ComponentCoord:
    group: str
    name: str
    version: str

    @property
    def pom_name(self) -> str:
        return f"{self.name}-{self.version}.pom"

    @property
    def label(self) -> str:
        return f"{self.group}:{self.name}:{self.version}"

    def maven_relpath(self) -> str:
        group_path = "/".join(
            urllib.parse.quote(part, safe="") for part in self.group.split(".")
        )
        name_part = urllib.parse.quote(self.name, safe="")
        version_part = urllib.parse.quote(self.version, safe="")
        pom_part = urllib.parse.quote(self.pom_name, safe="")
        return f"{group_path}/{name_part}/{version_part}/{pom_part}"


@dataclass(frozen=True)
class FetchedPom:
    sha256: str
    origin: str


class SafeHttpRedirectHandler(urllib.request.HTTPRedirectHandler):
    """Allow HTTP(S) redirects only so a server cannot redirect to file://."""

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        scheme = urllib.parse.urlsplit(newurl).scheme.lower()
        if scheme not in ("http", "https"):
            raise urllib.error.URLError(f"refused redirect to unsupported scheme: {scheme!r}")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def parse_repo_arg(value: str) -> tuple[str, str]:
    if "=" in value and not value.startswith(("http://", "https://")):
        label, url = value.split("=", 1)
        label = label.strip()
        url = url.strip()
    else:
        url = value.strip()
        parsed = urllib.parse.urlsplit(url)
        label = parsed.netloc or url
    scheme = urllib.parse.urlsplit(url).scheme.lower()
    if scheme not in ("http", "https"):
        raise ValueError(f"unsupported repository URL scheme (expected http or https): {url!r}")
    if not label:
        raise ValueError(f"repository label cannot be empty: {value!r}")
    return label, url.rstrip("/")


def find_module_only_components(xml_bytes: bytes, path: Path) -> list[ComponentCoord]:
    """Return every component that declares a .module artifact without a .pom artifact."""
    try:
        root = ET.fromstring(xml_bytes)
    except ET.ParseError as exc:
        raise ValueError(f"{path}: invalid XML: {exc}") from exc

    missing: list[ComponentCoord] = []
    for component in root.findall(".//g:component", NS):
        group = component.attrib.get("group", "")
        name = component.attrib.get("name", "")
        version = component.attrib.get("version", "")
        if not (group and name and version):
            continue
        artifact_names = [
            artifact.attrib.get("name", "")
            for artifact in component.findall("g:artifact", NS)
        ]
        has_module = any(art.endswith(".module") for art in artifact_names)
        has_pom = any(art.endswith(".pom") for art in artifact_names)
        if has_module and not has_pom:
            missing.append(ComponentCoord(group=group, name=name, version=version))
    return missing


def fetch_pom(
    coord: ComponentCoord,
    repos: tuple[tuple[str, str], ...],
    timeout: float,
) -> FetchedPom:
    """Download coord's .pom from the first repository holding it and return its SHA-256."""
    opener = urllib.request.build_opener(SafeHttpRedirectHandler())
    relpath = coord.maven_relpath()
    errors: list[str] = []

    for label, base_url in repos:
        url = f"{base_url}/{relpath}"
        request = urllib.request.Request(
            url,
            headers={"User-Agent": "ekodb-client-kotlin-verification-poms/1.0"},
        )
        try:
            with opener.open(request, timeout=timeout) as response:
                status = getattr(response, "status", 200)
                if status != 200:
                    errors.append(f"{label} ({url}): HTTP {status}")
                    continue
                data = response.read(MAX_POM_BYTES + 1)
                if len(data) > MAX_POM_BYTES:
                    errors.append(f"{label} ({url}): response exceeded {MAX_POM_BYTES} bytes")
                    continue
                if not data.strip():
                    errors.append(f"{label} ({url}): empty response body")
                    continue
                try:
                    pom_root = ET.fromstring(data)
                except ET.ParseError as exc:
                    errors.append(f"{label} ({url}): invalid POM XML ({exc})")
                    continue
                if pom_root.tag != "project" and not pom_root.tag.endswith("}project"):
                    errors.append(
                        f"{label} ({url}): unexpected POM root element {pom_root.tag!r}"
                    )
                    continue
                digest = hashlib.sha256(data).hexdigest()
                return FetchedPom(sha256=digest, origin=f"Fetched from {label}")
        except urllib.error.HTTPError as exc:
            errors.append(f"{label} ({url}): HTTP {exc.code}")
        except (urllib.error.URLError, TimeoutError, OSError) as exc:
            errors.append(f"{label} ({url}): {exc}")

    detail = "; ".join(errors) if errors else "no repositories configured"
    raise RuntimeError(
        f"could not fetch {coord.pom_name} for {coord.label} from any repository ({detail})"
    )


def insert_pom_entries(
    raw_text: str,
    poms: dict[ComponentCoord, FetchedPom],
    path: Path,
) -> str:
    """Insert missing .pom <artifact> entries without modifying any existing lines."""
    newline = "\r\n" if "\r\n" in raw_text else "\n"
    remaining = dict(poms)

    def replace_component(match: re.Match[str]) -> str:
        full_block = match.group(1)
        if full_block is None:
            # XML comment — preserve verbatim.
            return match.group(0)
        attrs_text = match.group(2)
        attrs = dict(ATTR_RE.findall(attrs_text))
        coord = ComponentCoord(
            group=attrs.get("group", ""),
            name=attrs.get("name", ""),
            version=attrs.get("version", ""),
        )
        fetched = remaining.pop(coord, None)
        if fetched is None:
            return full_block

        artifact_matches = list(ARTIFACT_BLOCK_RE.finditer(full_block))
        art_indent = artifact_matches[0].group("indent") if artifact_matches else "         "
        sha_match = SHA_INDENT_RE.search(full_block)
        sha_indent = sha_match.group(1) if sha_match else art_indent + "   "

        pom_name_attr = escape(coord.pom_name, {'"': "&quot;"})
        origin_attr = escape(fetched.origin, {'"': "&quot;"})
        entry = (
            f'{art_indent}<artifact name="{pom_name_attr}">{newline}'
            f'{sha_indent}<sha256 value="{fetched.sha256}" origin="{origin_attr}"/>{newline}'
            f"{art_indent}</artifact>{newline}"
        )

        # Insert in alphabetical artifact-name order (matching Gradle's canonical sort).
        insert_pos: int | None = None
        for art_match in artifact_matches:
            art_attrs = dict(ATTR_RE.findall(art_match.group("attrs")))
            existing_name = art_attrs.get("name", "")
            if existing_name > coord.pom_name:
                insert_pos = art_match.start()
                break

        if insert_pos is None:
            close_idx = full_block.rfind("</component>")
            line_start = full_block.rfind("\n", 0, close_idx)
            insert_pos = 0 if line_start == -1 else line_start + 1

        return full_block[:insert_pos] + entry + full_block[insert_pos:]

    updated = COMMENT_OR_COMPONENT_RE.sub(replace_component, raw_text)
    if remaining:
        unresolved = ", ".join(sorted(c.label for c in remaining))
        raise RuntimeError(f"{path}: failed to locate component block(s) in raw XML: {unresolved}")

    # Verify the resulting XML is well-formed and has zero module-only components left.
    still_missing = find_module_only_components(updated.encode("utf-8"), path)
    if still_missing:
        names = ", ".join(c.label for c in still_missing)
        raise RuntimeError(f"{path}: components still missing .pom after update: {names}")

    return updated


def atomic_write_utf8(path: Path, text: str) -> None:
    """Write text atomically to path while preserving its file mode."""
    mode = path.stat().st_mode & 0o777
    fd, tmp_name = tempfile.mkstemp(prefix=f".{path.name}.", dir=path.parent)
    tmp_path = Path(tmp_name)
    try:
        with os.fdopen(fd, "wb") as handle:
            handle.write(text.encode("utf-8"))
        os.chmod(tmp_path, mode)
        os.replace(tmp_path, path)
    except BaseException:
        tmp_path.unlink(missing_ok=True)
        raise


def run_check(paths: list[Path]) -> int:
    total_missing = 0
    for path in paths:
        if not path.is_file():
            print(f"kotlin-verification-poms: file not found: {path}", file=sys.stderr)
            return 1
        missing = find_module_only_components(path.read_bytes(), path)
        for coord in missing:
            print(
                f"kotlin-verification-poms: {path}: missing {coord.pom_name} for {coord.label}",
                file=sys.stderr,
            )
        total_missing += len(missing)

    if total_missing > 0:
        print(
            f"kotlin-verification-poms: {total_missing} module-only component(s) lack a .pom entry. "
            "Run 'make lock-kotlin' (or 'python3 scripts/kotlin-verification-poms.py <files>') to populate them.",
            file=sys.stderr,
        )
        return 1

    print(
        f"kotlin-verification-poms: OK ({len(paths)} file(s) checked, 0 module-only components without a .pom)"
    )
    return 0


def run_fix(
    paths: list[Path],
    repos: tuple[tuple[str, str], ...],
    timeout: float,
    workers: int,
) -> int:
    per_file_missing: dict[Path, list[ComponentCoord]] = {}
    unique_coords: list[ComponentCoord] = []
    seen_coords: set[ComponentCoord] = set()

    for path in paths:
        if not path.is_file():
            print(f"kotlin-verification-poms: file not found: {path}", file=sys.stderr)
            return 1
        missing = find_module_only_components(path.read_bytes(), path)
        per_file_missing[path] = missing
        for coord in missing:
            if coord not in seen_coords:
                seen_coords.add(coord)
                unique_coords.append(coord)

    if not unique_coords:
        print(
            f"kotlin-verification-poms: all {len(paths)} file(s) already include .pom entries for every .module component"
        )
        return 0

    fetched: dict[ComponentCoord, FetchedPom] = {}
    failures: list[str] = []

    with ThreadPoolExecutor(max_workers=max(1, min(workers, len(unique_coords)))) as pool:
        futures = {
            coord: pool.submit(fetch_pom, coord, repos, timeout)
            for coord in unique_coords
        }
        for coord in unique_coords:
            try:
                fetched[coord] = futures[coord].result()
            except Exception as exc:  # noqa: BLE001 — aggregate every missing POM failure clearly
                failures.append(str(exc))

    if failures:
        for failure in failures:
            print(f"kotlin-verification-poms: ERROR: {failure}", file=sys.stderr)
        return 1

    for path in paths:
        missing = per_file_missing[path]
        if not missing:
            continue
        raw_text = path.read_bytes().decode("utf-8")
        file_poms = {coord: fetched[coord] for coord in missing}
        updated = insert_pom_entries(raw_text, file_poms, path)
        atomic_write_utf8(path, updated)
        print(f"kotlin-verification-poms: added {len(missing)} .pom entry(s) to {path}")

    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Populate or verify .pom entries for module-only components in Gradle verification-metadata.xml."
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="Offline check: fail if any component lists a .module without a .pom.",
    )
    parser.add_argument(
        "--repo",
        action="append",
        dest="repos",
        metavar="[LABEL=]URL",
        help="Maven repository base URL to query in order (repeatable; defaults to Maven Central then Gradle Plugin Portal).",
    )
    parser.add_argument(
        "--timeout",
        type=float,
        default=30.0,
        help="Per-request HTTP timeout in seconds (default: 30).",
    )
    parser.add_argument(
        "--workers",
        type=int,
        default=8,
        help="Maximum concurrent POM downloads (default: 8).",
    )
    parser.add_argument(
        "files",
        nargs="+",
        type=Path,
        help="One or more gradle/verification-metadata.xml files.",
    )
    args = parser.parse_args(argv)

    if args.check:
        return run_check(args.files)

    try:
        repos = (
            tuple(parse_repo_arg(item) for item in args.repos)
            if args.repos
            else DEFAULT_REPOS
        )
    except ValueError as exc:
        print(f"kotlin-verification-poms: {exc}", file=sys.stderr)
        return 2

    return run_fix(args.files, repos=repos, timeout=args.timeout, workers=args.workers)


if __name__ == "__main__":
    sys.exit(main())
