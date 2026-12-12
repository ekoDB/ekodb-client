//! Public API types for ekoDB client
//!
//! These types represent the data structures used in the ekoDB API.
//! They are intentionally separate from server internals.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::de::Error as DeError;
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;
use std::time::Duration;
use uuid::Uuid;

/// The outcome of a batch write (insert, update or delete).
///
/// A batch call succeeds even when the server refuses some of its rows. Each
/// refused row is listed in `failed` with the server's reason, so a rejected
/// row is never mistaken for a written one. The shape matches the TypeScript
/// client's `BatchOperationResult`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchResult {
    /// IDs of the rows the server wrote, in the server's order.
    pub successful: Vec<String>,
    /// Rows the server refused, each with the reason.
    pub failed: Vec<BatchFailure>,
}

/// One row a batch write refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchFailure {
    /// The refused row's ID, when the server could attribute the refusal to
    /// one. An insert refused before an ID exists carries `None`.
    pub id: Option<String>,
    /// The server's reason for refusing the row.
    pub error: String,
}

/// The server's schedule summary (`GET /api/schedules/stats`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleStats {
    /// The number of schedules the server is running.
    pub active_schedules: u64,
}

/// What restoring a whole collection from trash reported.
///
/// The two counts differ: a tombstone can be cleared while the record's data
/// is no longer recoverable, so `records_restored` can be lower than
/// `cleared_count`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreCollectionResult {
    /// Tombstones removed from the collection (the server's `cleared_count`).
    pub cleared_count: usize,
    /// Records whose data was actually recovered (the server's
    /// `records_restored`). `None` when the server does not send it: servers
    /// before 0.72.7 report only `cleared_count`.
    pub records_restored: Option<usize>,
}

/// Serialization format for client-server communication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerializationFormat {
    /// JSON format (default, human-readable)
    Json,
    /// MessagePack format (binary, faster)
    MessagePack,
}

/// Flexible numeric value that can be Integer, Float, or Decimal
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum NumberValue {
    /// Integer value
    Integer(i64),
    /// Float value
    Float(f64),
    /// Decimal value
    Decimal(Decimal),
}

/// Field type representing all supported data types in ekoDB
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::upper_case_acronyms)]
pub enum FieldType {
    /// String value
    String(String),
    /// 64-bit signed integer
    Integer(i64),
    /// 64-bit floating point number
    Float(f64),
    /// Flexible numeric type (can be Integer, Float, or Decimal)
    Number(NumberValue),
    /// Boolean value
    Boolean(bool),
    /// Nested object (key-value map)
    Object(HashMap<String, FieldType>),
    /// Ordered array of values
    Array(Vec<FieldType>),
    /// Unordered set (automatically deduplicated)
    Set(Vec<FieldType>),
    /// Vector embeddings for similarity search
    Vector(Vec<FieldType>),
    /// ISO-8601 datetime
    DateTime(DateTime<Utc>),
    /// UUID
    UUID(Uuid),
    /// High-precision decimal number
    Decimal(Decimal),
    /// Time duration
    Duration(Duration),
    /// Binary data (base64 encoded)
    Binary(Vec<u8>),
    /// Raw bytes
    Bytes(Vec<u8>),
    /// Null value
    Null,
}

impl Serialize for FieldType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            FieldType::String(value) => value.serialize(serializer),
            FieldType::Integer(value) => value.serialize(serializer),
            FieldType::Float(value) => value.serialize(serializer),
            FieldType::Number(value) => value.serialize(serializer),
            FieldType::Boolean(value) => value.serialize(serializer),
            FieldType::Object(value) => value.serialize(serializer),
            FieldType::Array(value) | FieldType::Set(value) => value.serialize(serializer),
            FieldType::Vector(value) => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("type", "Vector")?;
                map.serialize_entry("value", value)?;
                map.end()
            }
            FieldType::DateTime(value) => value.serialize(serializer),
            FieldType::UUID(value) => value.serialize(serializer),
            FieldType::Decimal(value) => Serialize::serialize(value, serializer),
            FieldType::Duration(value) => value.serialize(serializer),
            FieldType::Binary(value) | FieldType::Bytes(value) => value.serialize(serializer),
            FieldType::Null => serializer.serialize_none(),
        }
    }
}

impl<'de> Deserialize<'de> for FieldType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        fn from_json(value: serde_json::Value) -> Result<FieldType, String> {
            match value {
                serde_json::Value::Null => Ok(FieldType::Null),
                serde_json::Value::Bool(value) => Ok(FieldType::Boolean(value)),
                serde_json::Value::Number(value) => {
                    if let Some(value) = value.as_i64() {
                        Ok(FieldType::Integer(value))
                    } else {
                        value
                            .as_f64()
                            .map(FieldType::Float)
                            .ok_or_else(|| "number cannot be represented as i64 or f64".to_string())
                    }
                }
                serde_json::Value::String(value) => Ok(FieldType::String(value)),
                serde_json::Value::Array(values) => values
                    .into_iter()
                    .map(from_json)
                    .collect::<Result<Vec<_>, _>>()
                    .map(FieldType::Array),
                serde_json::Value::Object(mut values) => {
                    if values.get("type").and_then(serde_json::Value::as_str) == Some("Vector") {
                        let vector = values
                            .remove("value")
                            .ok_or_else(|| "Vector envelope is missing value".to_string())?;
                        let serde_json::Value::Array(items) = vector else {
                            return Err("Vector envelope value must be an array".to_string());
                        };
                        return items
                            .into_iter()
                            .map(from_json)
                            .collect::<Result<Vec<_>, _>>()
                            .map(FieldType::Vector);
                    }

                    values
                        .into_iter()
                        .map(|(key, value)| from_json(value).map(|value| (key, value)))
                        .collect::<Result<HashMap<_, _>, _>>()
                        .map(FieldType::Object)
                }
            }
        }

        from_json(serde_json::Value::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl FieldType {
    /// Create a String field
    pub fn string(s: impl Into<String>) -> Self {
        FieldType::String(s.into())
    }

    /// Create an Integer field
    pub fn integer(i: i64) -> Self {
        FieldType::Integer(i)
    }

    /// Create a Float field
    pub fn float(f: f64) -> Self {
        FieldType::Float(f)
    }

    /// Create a Number field from an integer
    pub fn number_int(i: i64) -> Self {
        FieldType::Number(NumberValue::Integer(i))
    }

    /// Create a Number field from a float
    pub fn number_float(f: f64) -> Self {
        FieldType::Number(NumberValue::Float(f))
    }

    /// Create a Number field from a decimal
    pub fn number_decimal(d: Decimal) -> Self {
        FieldType::Number(NumberValue::Decimal(d))
    }

    /// Create a Boolean field
    pub fn boolean(b: bool) -> Self {
        FieldType::Boolean(b)
    }

    /// Create an Array field
    pub fn array(items: Vec<FieldType>) -> Self {
        FieldType::Array(items)
    }

    /// Create a Set field (automatically deduplicated by server)
    pub fn set(items: Vec<FieldType>) -> Self {
        FieldType::Set(items)
    }

    /// Create a Vector field for embeddings
    pub fn vector(embeddings: Vec<f64>) -> Self {
        FieldType::Vector(embeddings.into_iter().map(FieldType::Float).collect())
    }

    /// Create a DateTime field
    pub fn datetime(dt: DateTime<Utc>) -> Self {
        FieldType::DateTime(dt)
    }

    /// Create a UUID field
    pub fn uuid(uuid: Uuid) -> Self {
        FieldType::UUID(uuid)
    }

    /// Create a Decimal field
    pub fn decimal(d: Decimal) -> Self {
        FieldType::Decimal(d)
    }

    /// Create a Null field
    pub fn null() -> Self {
        FieldType::Null
    }

    /// Extract the inner string value, handling both direct `String("x")`
    /// and ekoDB's typed wrapper format `Object({"type": "String", "value": "x"})`.
    pub fn as_string(&self) -> Option<&str> {
        match self {
            FieldType::String(s) => Some(s),
            FieldType::Object(map) => {
                if let Some(FieldType::String(v)) = map.get("value") {
                    Some(v)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Extract the inner boolean value, handling both direct `Boolean(x)`
    /// and ekoDB's typed wrapper format `Object({"type": "Boolean", "value": true})`.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            FieldType::Boolean(b) => Some(*b),
            FieldType::Object(map) => {
                if let Some(FieldType::Boolean(b)) = map.get("value") {
                    Some(*b)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

/// A record in ekoDB - transparently wraps HashMap for convenience methods
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Record(HashMap<String, FieldType>);

impl Record {
    /// Create a new empty record
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    /// Insert a field with automatic type conversion
    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<FieldType>) {
        self.0.insert(key.into(), value.into());
    }

    /// Insert a field and return self for fluent chaining
    pub fn field(mut self, key: impl Into<String>, value: impl Into<FieldType>) -> Self {
        self.0.insert(key.into(), value.into());
        self
    }

    /// Get a field from the record
    pub fn get(&self, key: &str) -> Option<&FieldType> {
        self.0.get(key)
    }

    /// Get a field's string value, unwrapping ekoDB's typed wrapper if needed.
    pub fn get_string(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(|f| f.as_string())
    }

    /// Get a field's boolean value, unwrapping ekoDB's typed wrapper if needed.
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.0.get(key).and_then(|f| f.as_bool())
    }

    /// Remove a field from the record
    pub fn remove(&mut self, key: &str) -> Option<FieldType> {
        self.0.remove(key)
    }

    /// Check if a field exists
    pub fn contains_key(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    /// Get the number of fields
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Check if the record is empty
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Set TTL duration for this record
    pub fn with_ttl(mut self, duration: impl Into<String>) -> Self {
        self.0
            .insert("ttl".to_string(), FieldType::String(duration.into()));
        self
    }

    /// Set TTL with update-on-access behavior
    pub fn with_ttl_update_on_access(
        mut self,
        duration: impl Into<String>,
        update_on_access: bool,
    ) -> Self {
        self.0
            .insert("ttl".to_string(), FieldType::String(duration.into()));
        self.0.insert(
            "ttl_update_on_access".to_string(),
            FieldType::Boolean(update_on_access),
        );
        self
    }
}

impl Default for Record {
    fn default() -> Self {
        Self::new()
    }
}

impl std::ops::Deref for Record {
    type Target = HashMap<String, FieldType>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Record {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<HashMap<String, FieldType>> for Record {
    fn from(map: HashMap<String, FieldType>) -> Self {
        Self(map)
    }
}

impl From<Record> for HashMap<String, FieldType> {
    fn from(record: Record) -> Self {
        record.0
    }
}

/// Query operators for filtering
///
/// ekoDB uses its own operator format, not MongoDB-style $ operators
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum QueryOperator {
    /// Equal to
    Eq(FieldType),
    /// Not equal to
    Ne(FieldType),
    /// Greater than
    Gt(FieldType),
    /// Greater than or equal to
    Gte(FieldType),
    /// Less than
    Lt(FieldType),
    /// Less than or equal to
    Lte(FieldType),
    /// In array
    In(Vec<FieldType>),
    /// Not in array
    #[serde(rename = "NotIn")]
    Nin(Vec<FieldType>),
    /// Exists
    Exists(bool),
}

/// Query for finding records
///
/// Matches the server's FindBody structure with optional fields
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Query {
    /// Filter expression (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<serde_json::Value>,

    /// Sort expression (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<serde_json::Value>,

    /// Limit number of results (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,

    /// Skip number of results for pagination (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip: Option<usize>,

    /// Join configuration (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<serde_json::Value>,

    /// Bypass cache (optional)
    #[serde(default)]
    pub bypass_cache: Option<bool>,

    /// Select fields (optional)
    #[serde(default)]
    pub select_fields: Option<Vec<String>>,

    /// Exclude fields (optional)
    #[serde(default)]
    pub exclude_fields: Option<Vec<String>>,

    /// Bypass ripple (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bypass_ripple: Option<bool>,
}

impl Query {
    /// Create a new empty query
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the filter expression
    pub fn filter(mut self, filter: serde_json::Value) -> Self {
        self.filter = Some(filter);
        self
    }

    /// Set the sort expression
    pub fn sort(mut self, sort: serde_json::Value) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Set the limit
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set the skip for pagination
    pub fn skip(mut self, skip: usize) -> Self {
        self.skip = Some(skip);
        self
    }

    /// Set bypass_cache flag
    pub fn bypass_cache(mut self, bypass: bool) -> Self {
        self.bypass_cache = Some(bypass);
        self
    }

    /// Set bypass_ripple flag
    pub fn bypass_ripple(mut self, bypass: bool) -> Self {
        self.bypass_ripple = Some(bypass);
        self
    }

    /// Set join configuration
    pub fn join(mut self, join: serde_json::Value) -> Self {
        self.join = Some(join);
        self
    }

    /// Set the fields to include in results (projection). Only the named fields
    /// are returned; all others are omitted. Reduces token usage for large schemas.
    pub fn select_fields(mut self, fields: Vec<String>) -> Self {
        self.select_fields = Some(fields);
        self
    }

    /// Set the fields to exclude from results. All fields except the named ones
    /// are returned. Useful for dropping large blobs while keeping everything else.
    pub fn exclude_fields(mut self, fields: Vec<String>) -> Self {
        self.exclude_fields = Some(fields);
        self
    }
}

// Implement From traits for convenient conversions
impl From<String> for FieldType {
    fn from(s: String) -> Self {
        FieldType::String(s)
    }
}

impl From<&str> for FieldType {
    fn from(s: &str) -> Self {
        FieldType::String(s.to_string())
    }
}

impl From<i64> for FieldType {
    fn from(i: i64) -> Self {
        FieldType::Integer(i)
    }
}

impl From<i32> for FieldType {
    fn from(i: i32) -> Self {
        FieldType::Integer(i as i64)
    }
}

impl From<f64> for FieldType {
    fn from(f: f64) -> Self {
        FieldType::Float(f)
    }
}

impl From<bool> for FieldType {
    fn from(b: bool) -> Self {
        FieldType::Boolean(b)
    }
}

impl From<DateTime<Utc>> for FieldType {
    fn from(dt: DateTime<Utc>) -> Self {
        FieldType::DateTime(dt)
    }
}

impl From<Uuid> for FieldType {
    fn from(uuid: Uuid) -> Self {
        FieldType::UUID(uuid)
    }
}

impl From<Decimal> for FieldType {
    fn from(d: Decimal) -> Self {
        FieldType::Decimal(d)
    }
}

impl From<serde_json::Value> for FieldType {
    fn from(value: serde_json::Value) -> Self {
        match value {
            serde_json::Value::Null => FieldType::Null,
            serde_json::Value::Bool(b) => FieldType::Boolean(b),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    FieldType::Integer(i)
                } else if let Some(f) = n.as_f64() {
                    FieldType::Float(f)
                } else {
                    FieldType::String(n.to_string())
                }
            }
            serde_json::Value::String(s) => FieldType::String(s),
            serde_json::Value::Array(arr) => {
                FieldType::Array(arr.into_iter().map(FieldType::from).collect())
            }
            serde_json::Value::Object(obj) => FieldType::Object(
                obj.into_iter()
                    .map(|(k, v)| (k, FieldType::from(v)))
                    .collect(),
            ),
        }
    }
}

/// The structure a query index is built on. Serialized as the server's `index_type`
/// string (`"Hash"` or `"BTree"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueryIndexType {
    /// Equality lookups.
    Hash,
    /// Equality and range lookups.
    BTree,
}

/// A query index to create on a collection.
///
/// `fields` with one entry is a single-field index; with several it is a composite
/// index over those fields, in order. `unique` refuses a write that repeats an existing
/// combination of values; `sparse` leaves out records that lack a field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryIndexRequest {
    /// Name of the index, as the caller wants to see it in listings.
    pub label: String,
    /// The fields the index covers, in order.
    pub fields: Vec<String>,
    /// The index structure.
    pub index_type: QueryIndexType,
    /// Whether the combination of values must be unique across the collection.
    pub unique: bool,
    /// Whether records that lack one of the fields are left out of the index.
    pub sparse: bool,
}

/// A query index as the server reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryIndex {
    /// The index's label.
    pub label: String,
    /// The collection the index is on.
    pub collection: String,
    /// The field, for a single-field index.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// The fields the index covers, in order.
    pub fields: Vec<String>,
    /// The index structure.
    pub index_type: QueryIndexType,
    /// Whether the index is unique.
    pub unique: bool,
    /// Whether the index is sparse.
    pub sparse: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_field_type_string() {
        let field: FieldType = "hello".into();
        assert!(matches!(field, FieldType::String(_)));
    }

    #[test]
    fn test_field_type_integer() {
        let field: FieldType = 42i64.into();
        assert!(matches!(field, FieldType::Integer(42)));
    }

    #[test]
    fn test_field_type_float() {
        let field: FieldType = 3.15f64.into();
        assert!(matches!(field, FieldType::Float(_)));
    }

    #[test]
    fn test_field_type_boolean() {
        let field: FieldType = true.into();
        assert!(matches!(field, FieldType::Boolean(true)));
    }

    #[test]
    fn test_field_type_datetime() {
        let now = Utc::now();
        let field: FieldType = now.into();
        assert!(matches!(field, FieldType::DateTime(_)));
    }

    #[test]
    fn test_field_type_uuid() {
        let uuid = Uuid::new_v4();
        let field: FieldType = uuid.into();
        assert!(matches!(field, FieldType::UUID(_)));
    }

    #[test]
    fn test_field_type_decimal() {
        let decimal = Decimal::new(12345, 2);
        let field: FieldType = decimal.into();
        assert!(matches!(field, FieldType::Decimal(_)));
    }

    #[test]
    fn test_number_value_integer() {
        let num = NumberValue::Integer(42);
        assert!(matches!(num, NumberValue::Integer(42)));
    }

    #[test]
    fn test_number_value_float() {
        let num = NumberValue::Float(3.15);
        assert!(matches!(num, NumberValue::Float(_)));
    }

    #[test]
    fn test_number_value_decimal() {
        let decimal = Decimal::new(12345, 2);
        let num = NumberValue::Decimal(decimal);
        assert!(matches!(num, NumberValue::Decimal(_)));
    }

    #[test]
    fn test_query_operator_eq() {
        let op = QueryOperator::Eq(FieldType::String("test".to_string()));
        assert!(matches!(op, QueryOperator::Eq(_)));
    }

    #[test]
    fn test_query_operator_ne() {
        let op = QueryOperator::Ne(FieldType::Integer(42));
        assert!(matches!(op, QueryOperator::Ne(_)));
    }

    #[test]
    fn test_query_operator_gt() {
        let op = QueryOperator::Gt(FieldType::Integer(10));
        assert!(matches!(op, QueryOperator::Gt(_)));
    }

    #[test]
    fn test_query_operator_gte() {
        let op = QueryOperator::Gte(FieldType::Integer(10));
        assert!(matches!(op, QueryOperator::Gte(_)));
    }

    #[test]
    fn test_query_operator_lt() {
        let op = QueryOperator::Lt(FieldType::Integer(100));
        assert!(matches!(op, QueryOperator::Lt(_)));
    }

    #[test]
    fn test_query_operator_lte() {
        let op = QueryOperator::Lte(FieldType::Integer(100));
        assert!(matches!(op, QueryOperator::Lte(_)));
    }

    #[test]
    fn test_query_operator_in() {
        let op = QueryOperator::In(vec![FieldType::Integer(1), FieldType::Integer(2)]);
        assert!(matches!(op, QueryOperator::In(_)));
    }

    #[test]
    fn test_query_operator_nin() {
        let op = QueryOperator::Nin(vec![FieldType::Integer(1), FieldType::Integer(2)]);
        assert!(matches!(op, QueryOperator::Nin(_)));
    }

    #[test]
    fn test_query_operator_exists() {
        let op = QueryOperator::Exists(true);
        assert!(matches!(op, QueryOperator::Exists(true)));
    }

    #[test]
    fn test_query_default() {
        let query = Query::default();
        assert!(query.filter.is_none());
        assert!(query.sort.is_none());
        assert!(query.limit.is_none());
        assert!(query.skip.is_none());
    }

    #[test]
    fn test_query_serialization() {
        let query = Query::new()
            .filter(serde_json::json!({"name": "test"}))
            .limit(10);

        let json = serde_json::to_value(&query).unwrap();
        assert!(json["filter"].is_object());
        assert_eq!(json["limit"], 10);
    }

    #[test]
    fn test_query_deserialization() {
        let json = serde_json::json!({
            "filter": {"name": "test"},
            "limit": 10,
            "skip": 5
        });

        let query: Query = serde_json::from_value(json).unwrap();
        assert!(query.filter.is_some());
        assert_eq!(query.limit, Some(10));
        assert_eq!(query.skip, Some(5));
    }

    #[test]
    fn test_record_serialization() {
        let mut record = Record::new();
        record.insert("name", "test");
        record.insert("age", 30);

        let json = serde_json::to_value(&record).unwrap();
        assert!(json.is_object());
    }

    #[test]
    fn test_record_deserialization() {
        let json = serde_json::json!({
            "name": "test",
            "age": 30
        });

        let record: Record = serde_json::from_value(json).unwrap();
        assert!(record.contains_key("name"));
        assert!(record.contains_key("age"));
    }

    #[test]
    fn test_as_string_direct() {
        let field = FieldType::String("hello".into());
        assert_eq!(field.as_string(), Some("hello"));
    }

    #[test]
    fn test_as_string_typed_wrapper() {
        // ekoDB returns fields as {"type": "String", "value": "hello"}
        let field = FieldType::Object(
            [
                ("type".into(), FieldType::String("String".into())),
                ("value".into(), FieldType::String("hello".into())),
            ]
            .into_iter()
            .collect(),
        );
        assert_eq!(field.as_string(), Some("hello"));
    }

    #[test]
    fn test_as_string_non_string() {
        let field = FieldType::Integer(42);
        assert_eq!(field.as_string(), None);
    }

    #[test]
    fn test_as_bool_direct() {
        assert_eq!(FieldType::Boolean(true).as_bool(), Some(true));
        assert_eq!(FieldType::Boolean(false).as_bool(), Some(false));
    }

    #[test]
    fn test_as_bool_typed_wrapper() {
        let field = FieldType::Object(
            [
                ("type".into(), FieldType::String("Boolean".into())),
                ("value".into(), FieldType::Boolean(true)),
            ]
            .into_iter()
            .collect(),
        );
        assert_eq!(field.as_bool(), Some(true));
    }

    #[test]
    fn test_record_get_string() {
        let record = Record::new().field("name", "direct").field(
            "wrapped",
            FieldType::Object(
                [
                    ("type".into(), FieldType::String("String".into())),
                    ("value".into(), FieldType::String("wrapped_val".into())),
                ]
                .into_iter()
                .collect(),
            ),
        );
        assert_eq!(record.get_string("name"), Some("direct"));
        assert_eq!(record.get_string("wrapped"), Some("wrapped_val"));
        assert_eq!(record.get_string("missing"), None);
    }

    #[test]
    fn test_record_get_bool() {
        let record = Record::new().field("flag", true);
        assert_eq!(record.get_bool("flag"), Some(true));
        assert_eq!(record.get_bool("missing"), None);
    }
}
