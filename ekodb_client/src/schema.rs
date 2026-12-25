//! Schema management for collections
//!
//! This module provides types and utilities for defining and managing
//! collection schemas with field types, constraints, and indexes.

use crate::error::Error;
use crate::types::FieldType;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Index configuration for a field
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum IndexConfig {
    /// Full-text search index with inverted index
    Text {
        #[serde(default = "default_language")]
        language: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        analyzer: Option<String>,
    },
    /// Vector similarity search index (HNSW)
    Vector {
        #[serde(default = "default_vector_algorithm")]
        algorithm: VectorIndexAlgorithm,
        #[serde(default = "default_distance_metric")]
        metric: DistanceMetric,
        #[serde(default = "default_hnsw_m")]
        m: usize,
        #[serde(default = "default_hnsw_ef_construction")]
        ef_construction: usize,
        /// Default HNSW search beam width for this index
        #[serde(skip_serializing_if = "Option::is_none")]
        ef_search: Option<usize>,
        /// Fixed vector length enforced from the first write; the server
        /// refuses a value that is not a positive integer
        #[serde(skip_serializing_if = "Option::is_none")]
        dimension: Option<usize>,
    },
    /// B-tree index for range queries and exact matches
    BTree,
    /// Hash index for exact matches only (faster than BTree)
    Hash,
}

fn default_language() -> String {
    "english".to_string()
}

fn default_vector_algorithm() -> VectorIndexAlgorithm {
    VectorIndexAlgorithm::Flat
}

fn default_distance_metric() -> DistanceMetric {
    DistanceMetric::Cosine
}

fn default_hnsw_m() -> usize {
    16
}

fn default_hnsw_ef_construction() -> usize {
    200
}

/// Vector index algorithm
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
#[allow(clippy::upper_case_acronyms)]
pub enum VectorIndexAlgorithm {
    /// Simple flat index (brute force)
    Flat,
    /// Hierarchical Navigable Small World
    HNSW,
    /// Inverted File Index (for future)
    IVF,
}

/// Distance metric for vector similarity
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DistanceMetric {
    Cosine,
    Euclidean,
    DotProduct,
}

/// Field type names the server accepts for a schema's `field_type`, in exact
/// case.
pub const VALID_FIELD_TYPES: &[&str] = &[
    "String", "Integer", "Float", "Boolean", "DateTime", "UUID", "Array", "Object", "Decimal",
    "Bytes", "Null", "Number", "Set", "Vector", "Binary", "Duration",
];

/// Return the server's exact-case spelling of `field_type`, ignoring case, or
/// `None` when the server does not know the name (for example `"string"` gives
/// `Some("String")` and `"text"` gives `None`).
pub fn canonical_field_type(field_type: &str) -> Option<&'static str> {
    VALID_FIELD_TYPES
        .iter()
        .copied()
        .find(|name| name.eq_ignore_ascii_case(field_type))
}

/// Field type schema with constraints
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct FieldTypeSchema {
    /// Field type in the server's exact case (e.g., "String", "Number",
    /// "Boolean"); see [`VALID_FIELD_TYPES`]
    pub field_type: String,

    /// Default value for the field
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<FieldType>,

    /// Whether the field must be unique across records
    #[serde(default)]
    pub unique: bool,

    /// Whether the field is required
    #[serde(default)]
    pub required: bool,

    /// Allowed enum values
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enums: Vec<FieldType>,

    /// Maximum value (for numbers/dates)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<FieldType>,

    /// Minimum value (for numbers/dates)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<FieldType>,

    /// Regex pattern for string validation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regex: Option<String>,

    /// Index configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<IndexConfig>,
}

impl FieldTypeSchema {
    /// Create a new field schema with just the type.
    ///
    /// A known type name is matched without regard to case and stored in the
    /// server's exact case, so `FieldTypeSchema::new("String")` sends
    /// `"String"`. A name the server does not know is stored as given, and
    /// `Client::create_collection` refuses it with [`Error::Validation`] before
    /// any request; use [`FieldTypeSchema::try_new`] to catch it when the
    /// schema is built.
    pub fn new(field_type: impl Into<String>) -> Self {
        let field_type = field_type.into();
        let field_type = canonical_field_type(&field_type)
            .map(str::to_string)
            .unwrap_or(field_type);
        Self::with_exact_type(field_type)
    }

    /// Create a new field schema, rejecting a type name the server does not
    /// know.
    ///
    /// The name is matched without regard to case and stored in the server's
    /// exact case. An unknown name returns [`Error::Validation`] before any
    /// request is made, instead of a 400 from the server.
    pub fn try_new(field_type: impl AsRef<str>) -> Result<Self, Error> {
        let field_type = field_type.as_ref();
        canonical_field_type(field_type)
            .map(|name| Self::with_exact_type(name.to_string()))
            .ok_or_else(|| {
                Error::Validation(format!(
                    "Unknown field type {field_type:?}; expected one of: {}",
                    VALID_FIELD_TYPES.join(", ")
                ))
            })
    }

    fn with_exact_type(field_type: String) -> Self {
        Self {
            field_type,
            default: None,
            unique: false,
            required: false,
            enums: Vec::new(),
            max: None,
            min: None,
            regex: None,
            index: None,
        }
    }

    /// Set the field as required
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Set the field as unique
    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    /// Set a default value
    pub fn default_value(mut self, value: FieldType) -> Self {
        self.default = Some(value);
        self
    }

    /// Set enum values
    pub fn enums(mut self, values: Vec<FieldType>) -> Self {
        self.enums = values;
        self
    }

    /// Set min/max range
    pub fn range(mut self, min: Option<FieldType>, max: Option<FieldType>) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Set regex pattern
    pub fn pattern(mut self, regex: impl Into<String>) -> Self {
        self.regex = Some(regex.into());
        self
    }

    /// Add an index
    pub fn with_index(mut self, index: IndexConfig) -> Self {
        self.index = Some(index);
        self
    }
}

/// Collection schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schema {
    /// Field definitions
    pub fields: HashMap<String, FieldTypeSchema>,

    /// Schema version
    #[serde(default)]
    pub version: u32,

    /// Creation timestamp
    #[serde(default)]
    pub created_at: DateTime<Utc>,

    /// Last modification timestamp
    #[serde(default)]
    pub last_modified: DateTime<Utc>,

    /// Whether to bypass ripple replication
    #[serde(default)]
    pub bypass_ripple: bool,
}

impl Schema {
    /// Create a new empty schema
    pub fn new() -> Self {
        Self {
            fields: HashMap::new(),
            version: 1,
            created_at: Utc::now(),
            last_modified: Utc::now(),
            bypass_ripple: true,
        }
    }

    /// Add a field to the schema
    pub fn add_field(mut self, name: impl Into<String>, field: FieldTypeSchema) -> Self {
        self.fields.insert(name.into(), field);
        self
    }

    /// Set bypass_ripple flag
    pub fn bypass_ripple(mut self, bypass: bool) -> Self {
        self.bypass_ripple = bypass;
        self
    }
}

impl Default for Schema {
    fn default() -> Self {
        Self::new()
    }
}

/// One field's entry in a `PUT /api/schemas/{collection}` request.
///
/// Every attribute is optional and only the ones that are set are serialized.
/// What the server does with an omitted attribute: current servers replace a
/// named field's constraints rather than merging them, so each update must set
/// `unique`, `required` and `enums` (an update without one is refused), `max`,
/// `min` and `regex` are cleared when left unset, and `default` and
/// `field_type` change only when set. `enums: Some(vec![])` sends an empty
/// list, which clears the field's enums.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct SchemaConstraintUpdate {
    /// New field type (e.g. "String", "Number", "Boolean"). Any casing of a
    /// name in [`VALID_FIELD_TYPES`] is sent in the server's exact case; an
    /// unknown name makes `update_schema_constraints` fail before any request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<String>,

    /// New default value for the field
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,

    /// Whether the field must be unique across records
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique: Option<bool>,

    /// Whether the field is required
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,

    /// Allowed enum values
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enums: Option<Vec<serde_json::Value>>,

    /// Maximum value (for numbers/dates)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,

    /// Minimum value (for numbers/dates)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,

    /// Regex pattern for string validation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regex: Option<String>,
}

/// Returns `constraints` with every set `field_type` in the server's exact case.
///
/// The server compares a constraint update's `field_type` in exact case, so
/// `"string"` is sent as `"String"`. An unknown name fails with
/// [`Error::Validation`] naming the field, before any request is made. Fields
/// are checked in name order so the reported field is deterministic. The
/// caller's map is not modified.
pub(crate) fn canonical_constraint_updates(
    constraints: &std::collections::HashMap<String, SchemaConstraintUpdate>,
) -> Result<std::collections::HashMap<String, SchemaConstraintUpdate>, Error> {
    let mut names: Vec<&String> = constraints.keys().collect();
    names.sort();
    let mut checked = std::collections::HashMap::with_capacity(constraints.len());
    for name in names {
        let mut update = constraints[name].clone();
        if let Some(field_type) = update.field_type.take() {
            let canonical = canonical_field_type(&field_type).ok_or_else(|| {
                Error::Validation(format!(
                    "Field {name:?}: Unknown field type {field_type:?}; expected one of: {}",
                    VALID_FIELD_TYPES.join(", ")
                ))
            })?;
            update.field_type = Some(canonical.to_string());
        }
        checked.insert(name.clone(), update);
    }
    Ok(checked)
}

/// Returns `schema` with every field's `field_type` in the server's exact case.
///
/// The server compares a schema's `field_type` in exact case, so a schema built
/// as a struct literal or deserialized from JSON with `"string"` is sent as
/// `"String"`. An unknown name fails with [`Error::Validation`] naming the
/// field, before any request is made. Fields are checked in name order so the
/// reported field is deterministic. The caller's schema is not modified.
pub(crate) fn canonical_schema(schema: &Schema) -> Result<Schema, Error> {
    let mut checked = schema.clone();
    let mut names: Vec<String> = checked.fields.keys().cloned().collect();
    names.sort();
    for name in &names {
        if let Some(field) = checked.fields.get_mut(name) {
            let canonical = canonical_field_type(&field.field_type).ok_or_else(|| {
                Error::Validation(format!(
                    "Field {name:?}: Unknown field type {:?}; expected one of: {}",
                    field.field_type,
                    VALID_FIELD_TYPES.join(", ")
                ))
            })?;
            field.field_type = canonical.to_string();
        }
    }
    Ok(checked)
}

/// Returns a schema sent as JSON (`{"fields": {"name": {"field_type": ..}}}`)
/// with every field's `field_type` in the server's exact case.
///
/// The JSON counterpart of what `Client::create_collection` does for a
/// [`Schema`], for a schema that is never one: the WebSocket
/// `create_collection` and the Python binding's. `"string"` is sent as
/// `"String"`; an unknown or non-string name fails with [`Error::Validation`]
/// naming the field, before any request. A schema without a `fields` object,
/// and a field without a `field_type`, are returned as given. Fields are
/// checked in name order so the reported field is deterministic. The caller's
/// value is not modified.
pub fn canonical_schema_value(schema: &serde_json::Value) -> Result<serde_json::Value, Error> {
    let mut checked = schema.clone();
    let Some(fields) = checked
        .get_mut("fields")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return Ok(checked);
    };
    let mut names: Vec<String> = fields.keys().cloned().collect();
    names.sort();
    for name in &names {
        let Some(field) = fields
            .get_mut(name)
            .and_then(serde_json::Value::as_object_mut)
        else {
            continue;
        };
        let Some(field_type) = field.get("field_type") else {
            continue;
        };
        let canonical = field_type
            .as_str()
            .and_then(canonical_field_type)
            .ok_or_else(|| {
                let given = match field_type.as_str() {
                    Some(text) => format!("{text:?}"),
                    None => field_type.to_string(),
                };
                Error::Validation(format!(
                    "Field {name:?}: Unknown field type {given}; expected one of: {}",
                    VALID_FIELD_TYPES.join(", ")
                ))
            })?;
        field.insert(
            "field_type".to_string(),
            serde_json::Value::String(canonical.to_string()),
        );
    }
    Ok(checked)
}

/// Collection metadata with analytics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionMetadata {
    /// Schema definition
    pub collection: Schema,

    /// Analytics data (if available)
    #[serde(default)]
    pub analytics: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    // The server validates a schema's field_type in exact case, so every
    // constructor must emit the exact name for any casing of a valid type.
    #[test]
    fn every_valid_field_type_is_emitted_in_exact_case() {
        assert_eq!(VALID_FIELD_TYPES.len(), 16);
        for name in VALID_FIELD_TYPES {
            for input in [name.to_string(), name.to_lowercase(), name.to_uppercase()] {
                assert_eq!(canonical_field_type(&input), Some(*name), "{input}");
                assert_eq!(FieldTypeSchema::new(input.clone()).field_type, *name);
                assert_eq!(
                    FieldTypeSchema::try_new(&input).expect(&input).field_type,
                    *name
                );
            }
        }
    }

    #[test]
    fn try_new_rejects_an_unknown_field_type_before_any_request() {
        for name in ["", "str", "Strings", "Text", " String", "string "] {
            let err = FieldTypeSchema::try_new(name).expect_err(name);
            assert!(
                matches!(&err, Error::Validation(m) if m.contains("Unknown field type")),
                "{name:?}: {err}"
            );
            assert_eq!(canonical_field_type(name), None, "{name:?}");
        }
    }

    fn update_with_type(field_type: &str) -> SchemaConstraintUpdate {
        SchemaConstraintUpdate {
            field_type: Some(field_type.to_string()),
            required: Some(true),
            ..Default::default()
        }
    }

    #[test]
    fn constraint_updates_send_every_valid_field_type_in_exact_case() {
        for name in VALID_FIELD_TYPES {
            for input in [name.to_string(), name.to_lowercase(), name.to_uppercase()] {
                let constraints =
                    std::collections::HashMap::from([("f".to_string(), update_with_type(&input))]);
                let checked = canonical_constraint_updates(&constraints).expect(&input);
                assert_eq!(checked["f"].field_type.as_deref(), Some(*name), "{input}");
                // The caller's map is not modified.
                assert_eq!(constraints["f"].field_type.as_deref(), Some(input.as_str()));
                assert_eq!(checked["f"].required, Some(true));
            }
        }
    }

    #[test]
    fn constraint_updates_without_a_field_type_are_unchanged() {
        let constraints = std::collections::HashMap::from([(
            "f".to_string(),
            SchemaConstraintUpdate {
                min: Some(1.0),
                ..Default::default()
            },
        )]);
        assert_eq!(
            canonical_constraint_updates(&constraints).unwrap(),
            constraints
        );
    }

    #[test]
    fn constraint_updates_reject_an_unknown_field_type_naming_the_field() {
        for name in ["", "str", "Strings", "Text", " String", "string "] {
            let constraints = std::collections::HashMap::from([
                ("b_ok".to_string(), update_with_type("string")),
                ("a_bad".to_string(), update_with_type(name)),
            ]);
            let err = canonical_constraint_updates(&constraints).expect_err(name);
            assert!(
                matches!(&err, Error::Validation(m)
                    if m.contains("\"a_bad\"") && m.contains("Unknown field type")),
                "{name:?}: {err}"
            );
        }
    }

    #[test]
    fn new_keeps_an_unknown_field_type_as_given_for_the_server_to_refuse() {
        assert_eq!(FieldTypeSchema::new("Text").field_type, "Text");
    }

    #[test]
    fn test_field_type_schema_builder() {
        let field = FieldTypeSchema::new("String")
            .required()
            .unique()
            .pattern("^[a-z]+$");

        assert_eq!(field.field_type, "String");
        assert!(field.required);
        assert!(field.unique);
        assert_eq!(field.regex, Some("^[a-z]+$".to_string()));
    }

    #[test]
    fn test_field_with_default_value() {
        let field = FieldTypeSchema::new("Number").default_value(FieldType::Integer(0));

        assert_eq!(field.default, Some(FieldType::Integer(0)));
    }

    #[test]
    fn test_field_with_enums() {
        let field = FieldTypeSchema::new("String").enums(vec![
            FieldType::String("active".to_string()),
            FieldType::String("inactive".to_string()),
        ]);

        assert_eq!(field.enums.len(), 2);
    }

    #[test]
    fn test_field_with_range() {
        let field = FieldTypeSchema::new("Number")
            .range(Some(FieldType::Integer(0)), Some(FieldType::Integer(100)));

        assert_eq!(field.min, Some(FieldType::Integer(0)));
        assert_eq!(field.max, Some(FieldType::Integer(100)));
    }

    #[test]
    fn test_field_with_text_index() {
        let field = FieldTypeSchema::new("String").with_index(IndexConfig::Text {
            language: "english".to_string(),
            analyzer: None,
        });

        assert!(field.index.is_some());
        match field.index.unwrap() {
            IndexConfig::Text { language, .. } => {
                assert_eq!(language, "english");
            }
            _ => panic!("Expected Text index"),
        }
    }

    #[test]
    fn test_field_with_vector_index() {
        let field = FieldTypeSchema::new("Vector").with_index(IndexConfig::Vector {
            algorithm: VectorIndexAlgorithm::HNSW,
            metric: DistanceMetric::Cosine,
            m: 16,
            ef_construction: 200,
            ef_search: Some(128),
            dimension: Some(384),
        });

        assert!(field.index.is_some());
        match field.index.unwrap() {
            IndexConfig::Vector {
                algorithm,
                metric,
                m,
                ef_construction,
                ef_search,
                dimension,
            } => {
                assert_eq!(algorithm, VectorIndexAlgorithm::HNSW);
                assert_eq!(metric, DistanceMetric::Cosine);
                assert_eq!(m, 16);
                assert_eq!(ef_construction, 200);
                assert_eq!(ef_search, Some(128));
                assert_eq!(dimension, Some(384));
            }
            _ => panic!("Expected Vector index"),
        }
    }

    #[test]
    fn vector_index_omits_unset_search_width() {
        let index: IndexConfig = serde_json::from_value(serde_json::json!({
            "type": "vector", "algorithm": "hnsw"
        }))
        .unwrap();
        assert_eq!(
            index,
            IndexConfig::Vector {
                algorithm: VectorIndexAlgorithm::HNSW,
                metric: DistanceMetric::Cosine,
                m: 16,
                ef_construction: 200,
                ef_search: None,
                dimension: None,
            }
        );
        assert!(
            serde_json::to_value(index)
                .unwrap()
                .get("ef_search")
                .is_none()
        );
    }

    #[test]
    fn vector_index_dimension_is_sent_only_when_set() {
        let set: IndexConfig = serde_json::from_value(serde_json::json!({
            "type": "vector", "algorithm": "hnsw", "dimension": 384
        }))
        .unwrap();
        let wire = serde_json::to_value(&set).unwrap();
        assert_eq!(wire.get("dimension"), Some(&serde_json::json!(384)));

        let unset: IndexConfig = serde_json::from_value(serde_json::json!({
            "type": "vector", "algorithm": "hnsw"
        }))
        .unwrap();
        assert!(
            serde_json::to_value(unset)
                .unwrap()
                .get("dimension")
                .is_none()
        );
    }

    #[test]
    fn test_schema_builder() {
        let schema = Schema::new()
            .add_field("name", FieldTypeSchema::new("String").required())
            .add_field("email", FieldTypeSchema::new("String").unique())
            .add_field("age", FieldTypeSchema::new("Number"))
            .bypass_ripple(false);

        assert_eq!(schema.fields.len(), 3);
        assert!(schema.fields.contains_key("name"));
        assert!(schema.fields.contains_key("email"));
        assert!(schema.fields.contains_key("age"));
        assert!(!schema.bypass_ripple);
    }

    #[test]
    fn test_schema_default() {
        let schema = Schema::default();
        assert_eq!(schema.fields.len(), 0);
        assert_eq!(schema.version, 1);
        assert!(schema.bypass_ripple);
    }

    #[test]
    fn test_schema_serialization() {
        let schema = Schema::new().add_field("name", FieldTypeSchema::new("String").required());

        let json = serde_json::to_value(&schema).unwrap();
        assert!(json["fields"]["name"]["required"].as_bool().unwrap());
        assert_eq!(json["fields"]["name"]["field_type"], "String");
    }

    #[test]
    fn test_index_config_serialization() {
        let index = IndexConfig::Text {
            language: "english".to_string(),
            analyzer: None,
        };

        let json = serde_json::to_value(&index).unwrap();
        assert_eq!(json["type"], "text");
        assert_eq!(json["language"], "english");
    }

    #[test]
    fn test_vector_index_algorithm() {
        let flat = VectorIndexAlgorithm::Flat;
        let hnsw = VectorIndexAlgorithm::HNSW;
        let ivf = VectorIndexAlgorithm::IVF;

        let json_flat = serde_json::to_value(&flat).unwrap();
        let json_hnsw = serde_json::to_value(&hnsw).unwrap();
        let json_ivf = serde_json::to_value(&ivf).unwrap();

        assert_eq!(json_flat, "flat");
        assert_eq!(json_hnsw, "hnsw");
        assert_eq!(json_ivf, "ivf");
    }

    #[test]
    fn test_distance_metric() {
        let cosine = DistanceMetric::Cosine;
        let euclidean = DistanceMetric::Euclidean;
        let dot = DistanceMetric::DotProduct;

        let json_cosine = serde_json::to_value(&cosine).unwrap();
        let json_euclidean = serde_json::to_value(&euclidean).unwrap();
        let json_dot = serde_json::to_value(&dot).unwrap();

        assert_eq!(json_cosine, "cosine");
        assert_eq!(json_euclidean, "euclidean");
        assert_eq!(json_dot, "dotproduct");
    }
}
