"""Minimal JSON Schema validator for the artifact schema (standard library only).

Supports the keywords the artifact schema uses: ``$ref`` into ``#/$defs``,
``type`` (a name or a list of names), ``enum``, ``const``, ``required``,
``properties``, ``additionalProperties`` (boolean or schema), ``items`` and
``minimum``. Anything else in a schema is an error, so a schema can never rely
on a keyword this validator silently ignores.
"""

from __future__ import annotations

import json
import math
from pathlib import Path
from typing import Any

SCHEMA_PATH = (
    Path(__file__).resolve().parent / "schema" / "prompt_to_backend.schema.json"
)

_SUPPORTED = frozenset(
    {
        "$schema",
        "$ref",
        "$defs",
        "title",
        "description",
        "type",
        "enum",
        "const",
        "required",
        "properties",
        "additionalProperties",
        "items",
        "minimum",
    }
)


class SchemaError(ValueError):
    """Raised when an instance does not match the schema."""


def _reject_constant(token: str) -> float:
    """Standard JSON has no Infinity or NaN; a schema bound must be a real number."""
    raise SchemaError(f"non-standard JSON constant {token!r} is not allowed")


def load_schema(path: Path = SCHEMA_PATH) -> dict[str, Any]:
    return json.loads(path.read_text(encoding="utf-8"), parse_constant=_reject_constant)


def _type_ok(value: Any, name: str) -> bool:
    if name == "null":
        return value is None
    if name == "boolean":
        return isinstance(value, bool)
    if name == "integer":
        return isinstance(value, int) and not isinstance(value, bool)
    if name == "number":
        return isinstance(value, (int, float)) and not isinstance(value, bool)
    if name == "string":
        return isinstance(value, str)
    if name == "array":
        return isinstance(value, list)
    if name == "object":
        return isinstance(value, dict)
    raise SchemaError(f"unsupported type name in schema: {name!r}")


def _resolve(root: dict[str, Any], ref: str) -> dict[str, Any]:
    prefix = "#/$defs/"
    if not ref.startswith(prefix):
        raise SchemaError(f"unsupported $ref (only {prefix}<name>): {ref!r}")
    name = ref[len(prefix) :]
    defs = root.get("$defs", {})
    if name not in defs:
        raise SchemaError(f"$ref target not defined: {ref!r}")
    return defs[name]


def _check(
    value: Any, schema: Any, root: dict[str, Any], path: str, errors: list[str]
) -> None:
    if isinstance(value, float) and not math.isfinite(value):
        errors.append(f"{path}: non-finite numbers are not valid JSON")
        return
    if schema is True:
        return
    if not isinstance(schema, dict):
        raise SchemaError(f"schema at {path} is not an object or boolean")
    unknown = set(schema) - _SUPPORTED
    if unknown:
        raise SchemaError(f"unsupported keyword(s) at {path}: {sorted(unknown)}")
    if "$ref" in schema:
        if set(schema) - {"$defs"} != {"$ref"}:
            raise SchemaError(
                f"$ref at {path} must be the only keyword in its schema object"
            )
        _check(value, _resolve(root, schema["$ref"]), root, path, errors)
        return
    if "const" in schema and value != schema["const"]:
        errors.append(f"{path}: expected const {schema['const']!r}, got {value!r}")
        return
    if "enum" in schema and value not in schema["enum"]:
        errors.append(f"{path}: {value!r} is not one of {schema['enum']!r}")
        return
    if "type" in schema:
        names = schema["type"] if isinstance(schema["type"], list) else [schema["type"]]
        if not any(_type_ok(value, name) for name in names):
            errors.append(
                f"{path}: expected type {names!r}, got {type(value).__name__}"
            )
            return
    if (
        "minimum" in schema
        and isinstance(value, (int, float))
        and not isinstance(value, bool)
        and value < schema["minimum"]
    ):
        errors.append(f"{path}: {value!r} is below minimum {schema['minimum']!r}")
    if isinstance(value, dict):
        for key in schema.get("required", []):
            if key not in value:
                errors.append(f"{path}: missing required property {key!r}")
        properties = schema.get("properties", {})
        extra = schema.get("additionalProperties", True)
        for key, item in value.items():
            child = f"{path}.{key}"
            if key in properties:
                _check(item, properties[key], root, child, errors)
            elif extra is False:
                errors.append(f"{path}: unexpected property {key!r}")
            elif isinstance(extra, dict):
                _check(item, extra, root, child, errors)
    if isinstance(value, list) and "items" in schema:
        for index, item in enumerate(value):
            _check(item, schema["items"], root, f"{path}[{index}]", errors)


def validate(instance: Any, schema: dict[str, Any] | None = None) -> list[str]:
    """Return every violation found, or an empty list when the instance conforms."""
    root = schema if schema is not None else load_schema()
    errors: list[str] = []
    _check(instance, root, root, "$", errors)
    return errors


def assert_valid(instance: Any, schema: dict[str, Any] | None = None) -> None:
    """Raise SchemaError listing every violation, so a bad artifact is never returned."""
    errors = validate(instance, schema)
    if errors:
        raise SchemaError("artifact does not match schema:\n" + "\n".join(errors))
