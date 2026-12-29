"""The artifact schema and the stdlib validator that enforces it."""

from __future__ import annotations

import unittest

from benchmarks.prompt_to_backend.schema_check import (
    SchemaError,
    assert_valid,
    load_schema,
    validate,
)


class SchemaFileTest(unittest.TestCase):
    def test_schema_declares_the_version_it_validates(self) -> None:
        schema = load_schema()
        self.assertEqual(schema["properties"]["schema_version"], {"const": "1.0"})

    def test_every_reference_resolves(self) -> None:
        schema = load_schema()
        defs = schema["$defs"]

        def walk(node: object) -> None:
            if isinstance(node, dict):
                if "$ref" in node:
                    name = node["$ref"].removeprefix("#/$defs/")
                    self.assertIn(name, defs, node["$ref"])
                for value in node.values():
                    walk(value)
            elif isinstance(node, list):
                for value in node:
                    walk(value)

        walk(schema)


class ValidatorTest(unittest.TestCase):
    def test_accepts_a_matching_instance(self) -> None:
        schema = {
            "type": "object",
            "required": ["n"],
            "properties": {"n": {"type": "integer"}},
        }
        self.assertEqual(validate({"n": 3}, schema), [])

    def test_reports_a_missing_required_property(self) -> None:
        schema = {"type": "object", "required": ["n"]}
        errors = validate({}, schema)
        self.assertTrue(
            any("missing required property 'n'" in error for error in errors)
        )

    def test_rejects_an_unexpected_property_when_closed(self) -> None:
        schema = {"type": "object", "properties": {}, "additionalProperties": False}
        self.assertTrue(validate({"extra": 1}, schema))

    def test_booleans_are_not_integers_or_numbers(self) -> None:
        self.assertTrue(validate(True, {"type": "integer"}))
        self.assertTrue(validate(True, {"type": "number"}))

    def test_rejects_nonfinite_artifact_numbers(self) -> None:
        for value in (float("nan"), float("inf"), float("-inf")):
            with self.subTest(value=value):
                self.assertTrue(validate(value, {"type": "number", "minimum": 0}))

    def test_integer_is_also_a_number(self) -> None:
        self.assertEqual(validate(2, {"type": "number"}), [])

    def test_minimum_is_enforced(self) -> None:
        self.assertTrue(validate(-1, {"type": "number", "minimum": 0}))

    def test_enum_const_and_nullable_types(self) -> None:
        self.assertTrue(validate("maybe", {"enum": ["live", "fixture"]}))
        self.assertTrue(validate("2.0", {"const": "1.0"}))
        self.assertEqual(validate(None, {"type": ["integer", "null"]}), [])
        self.assertTrue(validate("x", {"type": ["integer", "null"]}))

    def test_items_are_checked_with_their_index(self) -> None:
        errors = validate([1, "two"], {"type": "array", "items": {"type": "integer"}})
        self.assertEqual(len(errors), 1)
        self.assertIn("[1]", errors[0])

    def test_unsupported_keyword_is_an_error_not_silently_ignored(self) -> None:
        with self.assertRaises(SchemaError):
            validate(1, {"type": "integer", "pattern": "^1$"})

    def test_unsupported_ref_form_is_an_error(self) -> None:
        with self.assertRaises(SchemaError):
            validate(1, {"$ref": "other.json#/thing"})

    def test_assert_valid_lists_every_violation(self) -> None:
        schema = {"type": "object", "required": ["a", "b"]}
        with self.assertRaises(SchemaError) as raised:
            assert_valid({}, schema)
        message = str(raised.exception)
        self.assertIn("'a'", message)
        self.assertIn("'b'", message)


if __name__ == "__main__":
    unittest.main()
