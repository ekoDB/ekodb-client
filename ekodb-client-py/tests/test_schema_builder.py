"""Tests for SchemaBuilder and FieldTypeSchemaBuilder."""

import pytest

from ekodb_client.schema_builder import (
    VALID_FIELD_TYPES,
    FieldTypeSchemaBuilder,
    SchemaBuilder,
)


class TestFieldTypeSchemaBuilder:
    def test_basic(self):
        schema = FieldTypeSchemaBuilder("String").build()
        assert schema["field_type"] == "String"
        assert schema["required"] is False
        assert schema["unique"] is False

    def test_lowercase_name_normalizes_to_exact_case(self):
        assert FieldTypeSchemaBuilder("string").build()["field_type"] == "String"

    def test_every_valid_type_normalizes_case_insensitively(self):
        for name in VALID_FIELD_TYPES:
            for variant in (name, name.lower(), name.upper()):
                assert FieldTypeSchemaBuilder(variant).build()["field_type"] == name

    def test_unknown_type_raises_at_build_time(self):
        with pytest.raises(ValueError, match="Unknown field type"):
            FieldTypeSchemaBuilder("strnig")

    def test_required(self):
        assert FieldTypeSchemaBuilder("String").required().build()["required"] is True

    def test_unique(self):
        assert FieldTypeSchemaBuilder("String").unique().build()["unique"] is True

    def test_default_value(self):
        schema = FieldTypeSchemaBuilder("String").default_value("hello").build()
        assert schema["default"] == "hello"

    def test_enums(self):
        schema = FieldTypeSchemaBuilder("String").enums(["a", "b", "c"]).build()
        assert schema["enums"] == ["a", "b", "c"]

    def test_range(self):
        schema = FieldTypeSchemaBuilder("Number").range(0, 100).build()
        assert schema["min"] == 0
        assert schema["max"] == 100

    def test_range_partial(self):
        schema = FieldTypeSchemaBuilder("Number").range(min_val=0).build()
        assert schema["min"] == 0
        assert "max" not in schema

    def test_pattern(self):
        schema = FieldTypeSchemaBuilder("String").pattern("^[a-z]+$").build()
        assert schema["regex"] == "^[a-z]+$"

    def test_text_index(self):
        schema = FieldTypeSchemaBuilder("String").text_index().build()
        assert schema["index"] == {"type": "text", "language": "english"}

    def test_text_index_custom(self):
        schema = (
            FieldTypeSchemaBuilder("String")
            .text_index(language="french", analyzer="standard")
            .build()
        )
        assert schema["index"]["language"] == "french"
        assert schema["index"]["analyzer"] == "standard"

    def test_vector_index(self):
        schema = FieldTypeSchemaBuilder("Vector").vector_index().build()
        assert schema["index"]["type"] == "vector"
        assert schema["index"]["algorithm"] == "flat"
        assert schema["index"]["metric"] == "cosine"
        assert schema["index"]["m"] == 16
        assert schema["index"]["ef_construction"] == 200
        assert "ef_search" not in schema["index"]

    def test_vector_index_custom(self):
        schema = (
            FieldTypeSchemaBuilder("Vector")
            .vector_index(
                algorithm="hnsw",
                metric="euclidean",
                m=32,
                ef_construction=400,
                ef_search=128,
            )
            .build()
        )
        assert schema["index"]["algorithm"] == "hnsw"
        assert schema["index"]["metric"] == "euclidean"
        assert schema["index"]["m"] == 32
        assert schema["index"]["ef_construction"] == 400
        assert schema["index"]["ef_search"] == 128

    def test_vector_index_dimension(self):
        with_dim = FieldTypeSchemaBuilder("Vector").vector_index(dimension=384).build()
        assert with_dim["index"]["dimension"] == 384
        without = FieldTypeSchemaBuilder("Vector").vector_index().build()
        assert "dimension" not in without["index"]

    def test_btree_index(self):
        assert FieldTypeSchemaBuilder("Number").btree_index().build()["index"] == {
            "type": "btree"
        }

    def test_hash_index(self):
        assert FieldTypeSchemaBuilder("String").hash_index().build()["index"] == {
            "type": "hash"
        }

    def test_chaining(self):
        schema = (
            FieldTypeSchemaBuilder("String")
            .required()
            .unique()
            .pattern("^[a-z]+$")
            .text_index()
            .build()
        )
        assert schema["required"] is True
        assert schema["unique"] is True
        assert schema["regex"] == "^[a-z]+$"
        assert schema["index"]["type"] == "text"


class TestSchemaBuilder:
    def test_basic(self):
        schema = (
            SchemaBuilder()
            .add_field("name", FieldTypeSchemaBuilder("String").required().build())
            .build()
        )
        assert schema["fields"]["name"]["field_type"] == "String"
        assert schema["fields"]["name"]["required"] is True
        assert schema["version"] == 1
        assert schema["bypass_ripple"] is True

    def test_multiple_fields(self):
        schema = (
            SchemaBuilder()
            .add_field("name", FieldTypeSchemaBuilder("String").required().build())
            .add_field("email", FieldTypeSchemaBuilder("String").unique().build())
            .add_field("age", FieldTypeSchemaBuilder("Number").range(0, 150).build())
            .build()
        )
        assert len(schema["fields"]) == 3
        assert schema["fields"]["email"]["unique"] is True
        assert schema["fields"]["age"]["min"] == 0

    def test_auto_build_field(self):
        schema = (
            SchemaBuilder()
            .add_field("name", FieldTypeSchemaBuilder("String").required())
            .build()
        )
        assert schema["fields"]["name"]["required"] is True

    def test_bypass_ripple(self):
        assert SchemaBuilder().bypass_ripple(False).build()["bypass_ripple"] is False

    def test_version(self):
        assert SchemaBuilder().version(2).build()["version"] == 2

    def test_full_schema(self):
        schema = (
            SchemaBuilder()
            .add_field(
                "title",
                FieldTypeSchemaBuilder("String").required().text_index().build(),
            )
            .add_field(
                "embedding",
                FieldTypeSchemaBuilder("Vector")
                .vector_index(algorithm="hnsw", metric="cosine")
                .build(),
            )
            .add_field(
                "category",
                FieldTypeSchemaBuilder("String").enums(["A", "B", "C"]).build(),
            )
            .add_field(
                "score",
                FieldTypeSchemaBuilder("Number").range(0, 100).btree_index().build(),
            )
            .version(2)
            .bypass_ripple(False)
            .build()
        )
        assert schema["version"] == 2
        assert schema["bypass_ripple"] is False
        assert len(schema["fields"]) == 4
        assert schema["fields"]["title"]["index"]["type"] == "text"
        assert schema["fields"]["embedding"]["index"]["type"] == "vector"
        assert schema["fields"]["category"]["enums"] == ["A", "B", "C"]
        assert schema["fields"]["score"]["index"]["type"] == "btree"
