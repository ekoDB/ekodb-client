//! Functions API for ekoDB client
//!
//! This module provides types and methods for working with functions,
//! allowing you to create, manage, and execute server-side sequences of Functions.

use crate::types::FieldType;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Build the structural placeholder `{"type": "Parameter", "name": <name>}`
/// that ekoDB's `resolve_json_parameters` recognizes inside
/// `Function::Insert.record`, `Function::Update.updates`,
/// `Function::UpdateById.updates`, `Function::FindOneAndUpdate.updates`,
/// `Function::BatchInsert.records`, and any `QueryExpression` filter value.
///
/// This is the structural alternative to the text-level `"{{name}}"`
/// placeholder form — use it when the parameter is a whole-object record or
/// a value whose type would be lost on a raw-JSON round-trip (Binary,
/// DateTime, UUID, Decimal, Duration, Number, Set, Vector). Requires
/// ekoDB >= 0.41.0 for the mutation-stage parameter-resolution
/// consistency fix.
///
/// # Example
///
/// ```
/// use ekodb_client::{parameter_ref, Function, UserFunction};
///
/// let create = UserFunction::new("items_create", "Create item")
///     .with_function(Function::Insert {
///         collection: "items".to_string(),
///         record: parameter_ref("record"),
///         bypass_ripple: None,
///         ttl: None,
///     });
/// ```
pub fn parameter_ref(name: impl Into<String>) -> serde_json::Value {
    serde_json::json!({
        "type": "Parameter",
        "name": name.into(),
    })
}

/// A validated, adjacently-tagged filter expression for function stages.
///
/// Use [`QueryExpression::condition`] and [`QueryExpression::logical`] for
/// typed construction. Existing raw JSON remains supported through
/// [`TryFrom<serde_json::Value>`], but malformed objects fail before a request
/// can be sent.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct QueryExpression(serde_json::Value);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryConditionOperator {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    In,
    NotIn,
    Contains,
    StartsWith,
    EndsWith,
    Equals,
    Equal,
    NotEquals,
    NotEqual,
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,
}

impl QueryConditionOperator {
    fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "Eq",
            Self::Ne => "Ne",
            Self::Gt => "Gt",
            Self::Gte => "Gte",
            Self::Lt => "Lt",
            Self::Lte => "Lte",
            Self::In => "In",
            Self::NotIn => "NotIn",
            Self::Contains => "Contains",
            Self::StartsWith => "StartsWith",
            Self::EndsWith => "EndsWith",
            Self::Equals => "Equals",
            Self::Equal => "Equal",
            Self::NotEquals => "NotEquals",
            Self::NotEqual => "NotEqual",
            Self::GreaterThan => "GreaterThan",
            Self::LessThan => "LessThan",
            Self::GreaterThanOrEqual => "GreaterThanOrEqual",
            Self::LessThanOrEqual => "LessThanOrEqual",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryLogicalOperator {
    And,
    Or,
    Not,
}

impl QueryLogicalOperator {
    fn as_str(self) -> &'static str {
        match self {
            Self::And => "And",
            Self::Or => "Or",
            Self::Not => "Not",
        }
    }
}

impl QueryExpression {
    pub fn condition(
        field: impl Into<String>,
        operator: QueryConditionOperator,
        value: serde_json::Value,
    ) -> Self {
        Self(serde_json::json!({
            "type": "Condition",
            "content": {
                "field": field.into(),
                "operator": operator.as_str(),
                "value": value,
            },
        }))
    }

    pub fn logical(operator: QueryLogicalOperator, expressions: Vec<Self>) -> Result<Self, String> {
        Self::try_from(serde_json::json!({
            "type": "Logical",
            "content": {
                "operator": operator.as_str(),
                "expressions": expressions,
            },
        }))
    }

    pub fn into_value(self) -> serde_json::Value {
        self.0
    }

    fn validate(value: &serde_json::Value) -> Result<(), String> {
        let object = value
            .as_object()
            .ok_or_else(|| "query expression must be a JSON object".to_string())?;
        let expression_type = object
            .get("type")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "query expression must contain a string `type`".to_string())?;
        let content = object
            .get("content")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "query expression must contain an object `content`".to_string())?;

        match expression_type {
            "Condition" => {
                if content
                    .get("field")
                    .and_then(serde_json::Value::as_str)
                    .is_none()
                {
                    return Err("Condition content must contain a string `field`".to_string());
                }
                let operator = content
                    .get("operator")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| {
                        "Condition content must contain a string `operator`".to_string()
                    })?;
                if !matches!(
                    operator,
                    "Eq" | "Ne"
                        | "Gt"
                        | "Gte"
                        | "Lt"
                        | "Lte"
                        | "In"
                        | "NotIn"
                        | "Contains"
                        | "StartsWith"
                        | "EndsWith"
                        | "Equals"
                        | "Equal"
                        | "NotEquals"
                        | "NotEqual"
                        | "GreaterThan"
                        | "LessThan"
                        | "GreaterThanOrEqual"
                        | "LessThanOrEqual"
                ) {
                    return Err(format!("unsupported condition operator `{operator}`"));
                }
                if !content.contains_key("value") {
                    return Err("Condition content must contain `value`".to_string());
                }
            }
            "Logical" => {
                let operator = content
                    .get("operator")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| {
                        "Logical content must contain a string `operator`".to_string()
                    })?;
                let expressions = content
                    .get("expressions")
                    .and_then(serde_json::Value::as_array)
                    .ok_or_else(|| {
                        "Logical content must contain an array `expressions`".to_string()
                    })?;
                match operator {
                    "And" | "Or" if expressions.is_empty() => {
                        return Err(format!(
                            "logical operator `{operator}` requires at least one expression"
                        ));
                    }
                    "Not" if expressions.len() != 1 => {
                        return Err(
                            "logical operator `Not` requires exactly one expression".to_string()
                        );
                    }
                    "And" | "Or" | "Not" => {}
                    _ => return Err(format!("unsupported logical operator `{operator}`")),
                }
                for expression in expressions {
                    Self::validate(expression)?;
                }
            }
            other => return Err(format!("unsupported query expression type `{other}`")),
        }

        Ok(())
    }
}

impl TryFrom<serde_json::Value> for QueryExpression {
    type Error = String;

    fn try_from(value: serde_json::Value) -> Result<Self, Self::Error> {
        Self::validate(&value)?;
        Ok(Self(value))
    }
}

impl<'de> Deserialize<'de> for QueryExpression {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        Self::try_from(value).map_err(serde::de::Error::custom)
    }
}

/// A reusable sequence of Functions stored in ekoDB.
/// Called by label via the `call_function` chat tool or REST API.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserFunction {
    /// Unique identifier (ekoDB-generated)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// User-defined label (unique identifier)
    pub label: String,

    /// Human-readable name
    pub name: String,

    /// Optional description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Version string (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    /// Parameter definitions (keyed by parameter name)
    #[serde(default)]
    pub parameters: HashMap<String, ParameterDefinition>,

    /// Functions to execute in sequence. `None` when the server omitted the
    /// stage list (a read-only discovery view); `Some(vec![])` is a definition
    /// whose stage list is present and empty. The two are kept distinct. A save
    /// or update with `None` is refused before any request is sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub functions: Option<Vec<Function>>,

    /// Tags for categorization
    #[serde(default)]
    pub tags: Vec<String>,

    /// Optional transaction settings for atomic function execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_config: Option<TransactionConfig>,

    /// Creation timestamp (server-managed, read-only)
    #[serde(skip_serializing)]
    pub created_at: Option<DateTime<Utc>>,

    /// Last update timestamp (server-managed, read-only)
    #[serde(skip_serializing)]
    pub updated_at: Option<DateTime<Utc>>,

    /// REST method this function answers (`"GET"`, `"POST"`, etc.).
    /// Pair with `http_path` to expose the function under the
    /// path-routed dispatcher. Requires ekoDB >= 0.42.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_method: Option<String>,

    /// REST path pattern (e.g. `/users/:id`). Path segments
    /// prefixed with `:` are extracted into the function's params
    /// map. Requires ekoDB >= 0.42.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_path: Option<String>,

    /// The key (and the subject its token named) that saved the function.
    /// Server-managed and read-only: the server sets it when the function is
    /// created and keeps it across updates, and replaces any value sent in a
    /// request. `None` for a function saved before the server recorded
    /// authors, which reads as unrecorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Principal>,

    /// Whose grants every step of the function runs with: [`RunAs::Caller`]
    /// (the calling key's grants) or [`RunAs::Author`] (the recorded author's).
    /// Leave unset to let the server apply its default; a server reports
    /// `None` for a function saved before the field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_as: Option<RunAs>,
}

/// Whose grants the steps of a stored function run with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunAs {
    /// The key that calls the function.
    Caller,
    /// The key recorded as the function's author ([`UserFunction::created_by`]).
    Author,
}

/// The key, and the subject its token named, that created a function or a
/// schedule. Read-only: the server records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Principal {
    /// The key's non-secret id, never the key itself.
    pub key_id: String,
    /// The key's label, when it was registered with one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_label: Option<String>,
    /// The subject the token was minted for, when it named one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
}

impl UserFunction {
    /// Refuses a save or update whose stage list is unset. The service requires
    /// `functions` on write, so an unset list is an error before anything is sent.
    pub(crate) fn require_stage_list(&self) -> crate::error::Result<()> {
        if self.functions.is_none() {
            return Err(crate::error::Error::Validation(format!(
                "UserFunction '{}' has no stage list; set functions (an empty Vec is a valid stage list) before saving or updating",
                self.label
            )));
        }
        Ok(())
    }

    /// Create a new UserFunction
    pub fn new(label: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: None,
            label: label.into(),
            name: name.into(),
            description: None,
            version: None,
            parameters: HashMap::new(),
            functions: Some(Vec::new()),
            tags: Vec::new(),
            transaction_config: None,
            created_at: None,
            updated_at: None,
            http_method: None,
            http_path: None,
            created_by: None,
            run_as: None,
        }
    }

    /// Choose whose grants the function's steps run with.
    pub fn with_run_as(mut self, run_as: RunAs) -> Self {
        self.run_as = Some(run_as);
        self
    }

    /// Execute supported write stages atomically with the supplied settings.
    pub fn with_transaction_config(mut self, config: TransactionConfig) -> Self {
        self.transaction_config = Some(config);
        self
    }

    /// Expose this function under the REST path-router. `method` is
    /// e.g. `"GET"` / `"POST"`; `path` is a pattern like
    /// `"/users/:id"` (path segments starting with `:` become params
    /// at call time). Requires ekoDB >= 0.42.0.
    pub fn with_http_route(mut self, method: impl Into<String>, path: impl Into<String>) -> Self {
        self.http_method = Some(method.into());
        self.http_path = Some(path.into());
        self
    }

    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the version
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }

    /// Add a parameter definition
    pub fn with_parameter(mut self, param: ParameterDefinition) -> Self {
        self.parameters.insert(param.name.clone(), param);
        self
    }

    /// Add a Function
    pub fn with_function(mut self, function: Function) -> Self {
        self.functions.get_or_insert_with(Vec::new).push(function);
        self
    }

    /// Add a tag
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }
}

/// Transaction settings attached to a stored function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransactionConfig {
    pub enabled: bool,
    pub auto_rollback: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isolation_level: Option<String>,
}

/// Parameter definition for a function
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterDefinition {
    /// Parameter name (used as key in HashMap, not serialized)
    #[serde(skip_serializing, default)]
    pub name: String,

    /// Whether this parameter is required
    #[serde(default)]
    pub required: bool,

    /// Default value if not provided
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<FieldType>,

    /// Parameter description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl ParameterDefinition {
    /// Create a new parameter definition
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            required: false,
            default: None,
            description: None,
        }
    }

    /// Mark as required
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Set default value
    pub fn with_default(mut self, default: FieldType) -> Self {
        self.default = Some(default);
        self
    }

    /// Set description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Condition evaluation for function control flow (If statements)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", deny_unknown_fields)]
pub enum FunctionCondition {
    /// Check if field equals value in current records
    FieldEquals {
        field: String,
        value: serde_json::Value,
    },
    /// Check if field exists in current records
    FieldExists { field: String },
    /// Field is strictly greater than `value`.
    ///
    /// Comparison follows `serde_json::Value` ordering, so it works for
    /// numbers, strings and ISO-8601 datetimes alike.
    FieldGreaterThan {
        field: String,
        value: serde_json::Value,
    },
    /// Field is strictly less than `value`.
    FieldLessThan {
        field: String,
        value: serde_json::Value,
    },
    /// Field is greater than or equal to `value` — the inclusive form that
    /// expresses "stock >= qty" without an awkward `Not(FieldLessThan)`.
    FieldGreaterThanOrEqual {
        field: String,
        value: serde_json::Value,
    },
    /// Field is less than or equal to `value`.
    FieldLessThanOrEqual {
        field: String,
        value: serde_json::Value,
    },
    /// Check if we have any records
    HasRecords,
    /// Check if record count equals N
    CountEquals { count: usize },
    /// Check if record count > N
    CountGreaterThan { count: usize },
    /// Check if record count < N
    CountLessThan { count: usize },
    /// Logical AND
    And { conditions: Vec<FunctionCondition> },
    /// Logical OR
    Or { conditions: Vec<FunctionCondition> },
    /// Logical NOT
    Not { condition: Box<FunctionCondition> },
}

/// Function step in a pipeline
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "PascalCase", deny_unknown_fields)]
#[allow(
    clippy::enum_variant_names,
    clippy::vec_box,
    clippy::upper_case_acronyms
)]
pub enum Function {
    /// Find all records in collection
    FindAll { collection: String },

    /// Query records with advanced options
    Query {
        collection: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        filter: Option<QueryExpression>,
        #[serde(skip_serializing_if = "Option::is_none")]
        sort: Option<Vec<SortFieldConfig>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        limit: Option<serde_json::Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        skip: Option<serde_json::Value>,
    },

    /// Project specific fields
    Project { fields: Vec<String>, exclude: bool },

    /// Group records with functions
    Group {
        by_fields: Vec<String>,
        functions: Vec<GroupFunctionConfig>,
    },

    /// Count records
    Count { output_field: String },

    /// Find record by ID
    FindById {
        collection: String,
        record_id: String,
    },

    /// Find one record by key/value
    FindOne {
        collection: String,
        key: String,
        value: serde_json::Value,
    },

    /// Insert a record
    Insert {
        collection: String,
        record: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ttl: Option<serde_json::Value>,
    },

    /// Update records matching filter
    Update {
        collection: String,
        filter: QueryExpression,
        updates: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ttl: Option<serde_json::Value>,
    },

    /// Update record by ID
    UpdateById {
        collection: String,
        record_id: String,
        updates: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ttl: Option<serde_json::Value>,
    },

    /// Find one record and update atomically
    FindOneAndUpdate {
        collection: String,
        record_id: String,
        updates: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ttl: Option<serde_json::Value>,
    },

    /// Update with actions (increment/decrement)
    UpdateWithAction {
        collection: String,
        record_id: String,
        action: String,
        field: String,
        value: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
    },

    /// Insert or update a record selected by a key/value pair.
    Upsert {
        collection: String,
        key: String,
        value: serde_json::Value,
        record: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ttl: Option<serde_json::Value>,
    },

    /// Increment a numeric field on a record.
    Increment {
        collection: String,
        record_id: String,
        field: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<serde_json::Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
    },

    /// Append a value to an array field on a record.
    Push {
        collection: String,
        record_id: String,
        field: String,
        value: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
    },

    /// Delete records matching filter
    Delete {
        collection: String,
        filter: QueryExpression,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
    },

    /// Delete record by ID
    DeleteById {
        collection: String,
        record_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
    },

    /// Batch insert records
    BatchInsert {
        collection: String,
        records: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
    },

    /// Batch delete records.
    ///
    /// The server requires `collection` and `record_ids`; this previously sent
    /// `ids` with no collection at all, so every `BatchDelete` stage was
    /// rejected before it ran.
    BatchDelete {
        collection: String,
        record_ids: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        bypass_ripple: Option<bool>,
    },

    /// HTTP request
    HttpRequest {
        url: String,
        #[serde(default = "default_method")]
        method: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        headers: Option<HashMap<String, String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        body: Option<serde_json::Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        timeout_seconds: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        output_field: Option<String>,
    },

    /// Vector search
    VectorSearch {
        collection: String,
        query_vector: Vec<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        limit: Option<usize>,
        #[serde(skip_serializing_if = "Option::is_none")]
        threshold: Option<f64>,
    },

    /// Text search
    TextSearch {
        collection: String,
        query_text: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        fields: Option<Vec<String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        limit: Option<serde_json::Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        fuzzy: Option<bool>,
    },

    /// Hybrid search (text + vector)
    HybridSearch {
        collection: String,
        query_text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        query_vector: Option<Vec<f64>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        limit: Option<usize>,
    },

    /// Set one field on each record in the working set.
    SetField {
        field: String,
        value: serde_json::Value,
    },

    /// Add several computed fields to each record in the working set.
    AddFields { fields: Vec<serde_json::Value> },

    /// Write the current UTC datetime to a field.
    CurrentDatetime { output_field: String },

    /// AI Chat completion
    Chat {
        messages: Vec<ChatMessage>,
        #[serde(skip_serializing_if = "Option::is_none")]
        model: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        temperature: Option<f32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        max_tokens: Option<i32>,
    },

    /// Generate embeddings for field in records
    Embed {
        input_field: String,
        output_field: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },

    /// Conditional execution
    If {
        condition: FunctionCondition,
        then_functions: Vec<Box<Function>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        else_functions: Option<Vec<Box<Function>>>,
    },

    /// For each record, execute Functions
    ForEach { functions: Vec<Box<Function>> },

    /// Call a saved UserFunction by label
    CallFunction {
        function_label: String,
        params: Option<HashMap<String, serde_json::Value>>,
    },

    /// Create a savepoint for partial rollback
    CreateSavepoint { name: String },

    /// Rollback to a specific savepoint
    RollbackToSavepoint { name: String },

    /// Release a savepoint (no longer needed)
    ReleaseSavepoint { name: String },

    // =========================================================================
    // KV Store Operations
    // =========================================================================
    /// Get a value from the KV store
    /// Returns {value: <data>} on hit, {value: null} on miss
    KvGet { key: serde_json::Value },

    /// Set a value in the KV store
    KvSet {
        key: serde_json::Value,
        value: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        ttl: Option<serde_json::Value>,
    },

    /// Delete a key from the KV store
    KvDelete { key: serde_json::Value },

    /// Check if a key exists in the KV store
    KvExists {
        key: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        output_field: Option<String>,
    },

    /// Query the KV store with a pattern
    KvQuery {
        #[serde(skip_serializing_if = "Option::is_none")]
        pattern: Option<serde_json::Value>,
        #[serde(default)]
        include_expired: bool,
    },

    /// SWR (Stale-While-Revalidate) pattern for external API caching
    /// Automatically handles: KV cache check → HTTP request → KV cache set → optional audit storage
    SWR {
        cache_key: String,
        ttl: serde_json::Value,
        url: String,
        method: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        headers: Option<HashMap<String, String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        body: Option<serde_json::Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        timeout_seconds: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        output_field: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        collection: Option<String>,
    },

    /// Bcrypt-hash a plaintext value and write the result onto every
    /// record in the working data (creates a single result record if the
    /// working set is empty). Use in a compound `users_register` function.
    /// Requires ekoDB >= 0.41.0.
    BcryptHash {
        /// Plaintext to hash, typically `"{{password}}"`.
        plain: String,
        /// bcrypt cost factor (4..=31). Defaults to 12 when None.
        #[serde(skip_serializing_if = "Option::is_none")]
        cost: Option<u32>,
        /// Field name to write the bcrypt hash string into.
        output_field: String,
    },

    /// Verify a plaintext against a bcrypt hash stored on the first
    /// record in the working data; writes a boolean result into
    /// `output_field`. Pair with an `If` stage for login flows.
    /// Requires ekoDB >= 0.41.0.
    BcryptVerify {
        /// Plaintext to verify, typically `"{{password}}"`.
        plain: String,
        /// Name of the field on the current record holding the stored
        /// bcrypt hash (e.g. `"password_hash"`).
        hash_field: String,
        /// Field name to write the boolean result into.
        output_field: String,
    },

    /// Generate a cryptographically-random token and add it to every
    /// record in the working data. Requires ekoDB >= 0.41.0.
    RandomToken {
        /// Number of random bytes (1..=1024).
        bytes: usize,
        /// "hex" | "base64" | "base64url" (default "hex").
        #[serde(skip_serializing_if = "Option::is_none")]
        encoding: Option<String>,
        /// Field name to write the encoded token into.
        output_field: String,
    },

    /// Sign a JWT and write the resulting token to every working
    /// record. `claims` is the payload; `iat` and `exp` are
    /// auto-stamped when `expires_in_secs` is set. Pair with
    /// `BcryptVerify` to issue a session token after login. Use
    /// `"{{env.JWT_SECRET}}"` for `secret` so the LLM never sees
    /// the operator-owned signing key. Requires ekoDB >= 0.42.0.
    JwtSign {
        /// JWT payload claims (raw JSON values).
        claims: HashMap<String, serde_json::Value>,
        /// Signing secret. Typically `"{{env.JWT_SECRET}}"`.
        secret: String,
        /// "HS256" | "HS384" | "HS512" (default "HS256").
        #[serde(skip_serializing_if = "Option::is_none")]
        algorithm: Option<String>,
        /// Lifetime in seconds. Auto-stamps `iat` + `exp` when set.
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_in_secs: Option<i64>,
        /// Field name to write the signed JWT into.
        output_field: String,
    },

    /// Verify a JWT held in `token_field` on the first working
    /// record. On success, writes the decoded claims object into
    /// `output_field`. On failure (invalid signature, malformed,
    /// expired, missing token), writes `null`. Branch with
    /// `If { FieldEquals { field: output_field, value: null } }` to
    /// reject. Requires ekoDB >= 0.42.0.
    JwtVerify {
        /// Field on the working record holding the JWT string.
        token_field: String,
        /// Verification secret. Must match the signing secret.
        secret: String,
        /// Expected algorithm (default "HS256").
        #[serde(skip_serializing_if = "Option::is_none")]
        algorithm: Option<String>,
        /// Field name to write the decoded claims object into.
        output_field: String,
    },

    /// Send a transactional email through a provider's REST API.
    /// Today only `provider = "sendgrid"` is supported. Pull the
    /// API key from `{{env.SENDGRID_API_KEY}}` so the LLM never
    /// sees the operator-owned secret. Result envelope
    /// `{provider_status, provider_message, provider}` is written
    /// to `output_field` (defaults to `"email_send"`).
    /// Requires ekoDB >= 0.42.0.
    EmailSend {
        /// Recipient email.
        to: String,
        /// Subject line.
        subject: String,
        /// Plain-text or HTML body (set `html: Some(true)` for HTML).
        body: String,
        /// Sender email (must be verified with the provider).
        from: String,
        /// Optional reply-to header.
        #[serde(skip_serializing_if = "Option::is_none")]
        reply_to: Option<String>,
        /// Provider API key (typically `"{{env.SENDGRID_API_KEY}}"`).
        api_key: String,
        /// Provider name. `None` defaults to `"sendgrid"`.
        #[serde(skip_serializing_if = "Option::is_none")]
        provider: Option<String>,
        /// When true, body is sent as `text/html`. Default: false.
        #[serde(skip_serializing_if = "Option::is_none")]
        html: Option<bool>,
        /// Field name for the result envelope. Defaults to
        /// `"email_send"`.
        #[serde(skip_serializing_if = "Option::is_none")]
        output_field: Option<String>,
    },

    // =========================================================================
    // Crypto Primitives (Hmac, AES, UUID, TOTP, Base64, Hex, Slugify)
    // =========================================================================
    /// HMAC-SHA256/384/512 message authentication. Pair with
    /// `HmacVerify` for inbound webhook signing or pre-signed URL
    /// generation. Requires ekoDB >= 0.42.0.
    HmacSign {
        input: String,
        secret: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        algorithm: Option<String>,
        output_field: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        encoding: Option<String>,
    },
    /// HMAC verification (constant-time). Writes a boolean.
    HmacVerify {
        input: String,
        provided_mac: String,
        secret: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        algorithm: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        encoding: Option<String>,
        output_field: String,
    },
    /// AES-256-GCM authenticated encryption. Writes
    /// `{ciphertext, nonce}` (both base64) to `output_field`.
    AesEncrypt {
        plaintext: String,
        key: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        key_encoding: Option<String>,
        output_field: String,
    },
    /// AES-256-GCM authenticated decryption. Reads the envelope
    /// from `ciphertext_field`, writes the recovered plaintext or
    /// `null` (fail-closed).
    AesDecrypt {
        ciphertext_field: String,
        key: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        key_encoding: Option<String>,
        output_field: String,
    },
    /// Generate a v4 UUID into `output_field`.
    UuidGenerate { output_field: String },
    /// Generate a TOTP code (RFC 6238) from a base32 secret.
    TotpGenerate {
        secret: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        digits: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        period: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        algorithm: Option<String>,
        output_field: String,
    },
    /// Verify a user-submitted TOTP code; tolerates `skew`
    /// time-steps either side (default 1).
    TotpVerify {
        code: String,
        secret: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        digits: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        period: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        algorithm: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        skew: Option<u8>,
        output_field: String,
    },
    /// Base64 encode (`url_safe = Some(true)` for URL-safe / no-pad).
    Base64Encode {
        input: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        url_safe: Option<bool>,
        output_field: String,
    },
    /// Base64 decode → UTF-8 string. Fail-closed.
    Base64Decode {
        input: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        url_safe: Option<bool>,
        output_field: String,
    },
    /// Hex encode (lowercase).
    HexEncode { input: String, output_field: String },
    /// Hex decode → UTF-8 string. Fail-closed.
    HexDecode { input: String, output_field: String },
    /// URL-friendly slug.
    Slugify { input: String, output_field: String },

    // =========================================================================
    // Concurrency Primitives (idempotency / rate limit / lock)
    // =========================================================================
    /// Idempotency-key claim. Atomically claims the key (KV SETNX
    /// with TTL); on first call writes `{claimed: true, key}`, on
    /// replay writes `{claimed: false, key, response}`.
    /// Requires ekoDB >= 0.42.0.
    IdempotencyClaim {
        key: String,
        ttl_secs: u64,
        output_field: String,
    },
    /// Fixed-window rate-limit gate. Increments a counter under
    /// `rate:<key>:<window-floor>`; over-limit either errors
    /// (`on_exceed = "fail"`, default) or writes `allowed: false`
    /// (`on_exceed = "skip"`).
    RateLimit {
        key: String,
        limit: u64,
        window_secs: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        on_exceed: Option<String>,
        output_field: String,
    },
    /// Distributed-lock acquire (token-fenced). On success writes
    /// `{acquired: true, token}`; pass that token to `LockRelease`.
    LockAcquire {
        key: String,
        ttl_secs: u64,
        output_field: String,
    },
    /// Distributed-lock release; only deletes the key when the
    /// stored token matches `token` (prevents foreign release).
    LockRelease {
        key: String,
        token: String,
        output_field: String,
    },

    // =========================================================================
    // Error Handling & Control Flow
    // =========================================================================
    /// Try/Catch error handling for graceful failure recovery.
    /// Executes try_functions, and if any fail, executes catch_functions.
    TryCatch {
        try_functions: Vec<Box<Function>>,
        catch_functions: Vec<Box<Function>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        output_error_field: Option<String>,
    },

    /// Execute multiple functions in parallel (concurrently).
    /// All functions run simultaneously, results are merged.
    Parallel {
        functions: Vec<Box<Function>>,
        wait_for_all: bool,
    },

    /// Sleep/delay execution for rate limiting or timing control.
    Sleep { duration_ms: serde_json::Value },

    // =========================================================================
    // Response Formatting
    // =========================================================================
    /// Return a shaped response (final output formatting).
    /// Constructs the final response object from current execution context.
    Return {
        fields: HashMap<String, serde_json::Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        status_code: Option<u16>,
    },

    // =========================================================================
    // Data Validation
    // =========================================================================
    /// Validate data against a JSON schema before processing.
    Validate {
        schema: serde_json::Value,
        data_field: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        on_error: Option<Vec<Box<Function>>>,
    },
}

fn default_method() -> String {
    "GET".to_string()
}

/// Chat message for AI operations
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    /// Create a system message
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: content.into(),
        }
    }

    /// Create a user message
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    /// Create an assistant message
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: content.into(),
        }
    }
}

/// Group function configuration for Group stage
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupFunctionConfig {
    pub output_field: String,
    pub operation: GroupFunctionOp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_field: Option<String>,
}

impl GroupFunctionConfig {
    /// Create a new group function
    pub fn new(output_field: impl Into<String>, operation: GroupFunctionOp) -> Self {
        Self {
            output_field: output_field.into(),
            operation,
            input_field: None,
        }
    }

    /// Set the input field
    pub fn with_input_field(mut self, field: impl Into<String>) -> Self {
        self.input_field = Some(field.into());
        self
    }
}

/// Group function operation type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum GroupFunctionOp {
    Sum,
    Average,
    Count,
    Min,
    Max,
    First,
    Last,
    Push,
    AddToSet,
    StandardDeviation,
    ApproxDistinct,
}

/// Sort field configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SortFieldConfig {
    pub field: String,
    #[serde(default = "default_ascending")]
    pub ascending: bool,
}

impl SortFieldConfig {
    /// Create a new sort field (ascending by default)
    pub fn new(field: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            ascending: true,
        }
    }

    /// Set descending order
    pub fn descending(mut self) -> Self {
        self.ascending = false;
        self
    }

    /// Set ascending order
    pub fn ascending(mut self) -> Self {
        self.ascending = true;
        self
    }
}

fn default_ascending() -> bool {
    true
}

/// Function execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionResult {
    /// Resulting records from the pipeline
    pub records: Vec<crate::Record>,

    /// Statistics about the function execution
    pub stats: FunctionStats,
}

/// Statistics about function execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionStats {
    /// Number of input records
    pub input_count: usize,

    /// Number of output records
    pub output_count: usize,

    /// Execution time in milliseconds
    pub execution_time_ms: u128,

    /// Number of stages executed
    pub stages_executed: usize,

    /// Per-stage statistics
    pub stage_stats: Vec<StageStats>,
}

/// Statistics for a single stage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageStats {
    /// Stage name
    pub stage: String,

    /// Input count to stage
    pub input_count: usize,

    /// Output count from stage
    pub output_count: usize,

    /// Execution time for this stage in milliseconds
    pub execution_time_ms: u128,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[derive(Deserialize)]
    struct FunctionContractFixture {
        coverage_floor: usize,
        variant_count: usize,
        variants: Vec<FunctionContractCase>,
    }

    #[derive(Deserialize)]
    struct FunctionContractCase {
        name: String,
        stage: serde_json::Value,
    }

    #[test]
    fn every_generated_function_stage_round_trips_without_loss() {
        let fixture: FunctionContractFixture = serde_json::from_str(include_str!(
            "../../test-fixtures/function-stage-contract.json"
        ))
        .unwrap();
        assert_eq!(fixture.variant_count, fixture.variants.len());
        assert!(fixture.variants.len() >= fixture.coverage_floor);

        for case in fixture.variants {
            let decoded: Function = serde_json::from_value(case.stage.clone())
                .unwrap_or_else(|error| panic!("{} failed to decode: {error}", case.name));
            let encoded = serde_json::to_value(decoded)
                .unwrap_or_else(|error| panic!("{} failed to encode: {error}", case.name));
            assert_eq!(encoded, case.stage, "{} lost contract data", case.name);
        }
    }

    #[test]
    fn stored_function_decode_rejects_unknown_fields_and_variants() {
        let unknown_field = json!({
            "type": "FindAll",
            "collection": "items",
            "future_field": true
        });
        let unknown_variant = json!({"type": "FutureStage", "value": true});
        assert!(serde_json::from_value::<Function>(unknown_field).is_err());
        assert!(serde_json::from_value::<Function>(unknown_variant).is_err());

        let unknown_top_level = json!({
            "label": "sample",
            "name": "Sample",
            "parameters": {},
            "functions": [{"type": "FindAll", "collection": "items"}],
            "tags": [],
            "future_field": true
        });
        assert!(serde_json::from_value::<UserFunction>(unknown_top_level).is_err());
    }

    #[test]
    fn user_function_preserves_transaction_config() {
        let wire = json!({
            "label": "atomic_transfer",
            "name": "Atomic transfer",
            "parameters": {},
            "functions": [{"type": "FindAll", "collection": "accounts"}],
            "tags": [],
            "transaction_config": {
                "enabled": true,
                "auto_rollback": true,
                "isolation_level": "Serializable"
            }
        });

        let function: UserFunction = serde_json::from_value(wire.clone()).unwrap();

        assert_eq!(
            function.transaction_config,
            Some(TransactionConfig {
                enabled: true,
                auto_rollback: true,
                isolation_level: Some("Serializable".to_string()),
            })
        );
        assert_eq!(serde_json::to_value(function).unwrap(), wire);
    }

    #[test]
    fn group_function_operations_include_the_full_wire_set() {
        let operations = [
            (GroupFunctionOp::AddToSet, "\"AddToSet\""),
            (GroupFunctionOp::StandardDeviation, "\"StandardDeviation\""),
            (GroupFunctionOp::ApproxDistinct, "\"ApproxDistinct\""),
        ];

        for (operation, expected) in operations {
            assert_eq!(serde_json::to_string(&operation).unwrap(), expected);
        }
    }

    #[test]
    fn corrected_and_new_function_stages_round_trip_without_field_loss() {
        let stages = vec![
            json!({
                "type": "VectorSearch",
                "collection": "items",
                "query_vector": [0.12345678901234568, 0.2],
                "limit": 5,
                "threshold": 0.8
            }),
            json!({
                "type": "HybridSearch",
                "collection": "items",
                "query_text": "blue",
                "query_vector": [0.1, 0.2],
                "limit": 7
            }),
            json!({
                "type": "FindOneAndUpdate",
                "collection": "items",
                "record_id": "item-1",
                "updates": {"status": "done"},
                "bypass_ripple": true,
                "ttl": {"type": "Parameter", "name": "ttl"}
            }),
            json!({
                "type": "UpdateWithAction",
                "collection": "items",
                "record_id": "item-1",
                "action": "Increment",
                "field": "count",
                "value": 2,
                "bypass_ripple": true
            }),
            json!({
                "type": "BatchDelete",
                "collection": "items",
                "record_ids": ["item-1", "item-2"],
                "bypass_ripple": true
            }),
            json!({
                "type": "Upsert",
                "collection": "items",
                "key": "sku",
                "value": "A-1",
                "record": {"name": "widget"},
                "bypass_ripple": true,
                "ttl": 3600
            }),
            json!({
                "type": "Increment",
                "collection": "items",
                "record_id": "item-1",
                "field": "count",
                "by": {"type": "Parameter", "name": "amount"},
                "bypass_ripple": true
            }),
            json!({
                "type": "Push",
                "collection": "items",
                "record_id": "item-1",
                "field": "tags",
                "value": "new",
                "bypass_ripple": true
            }),
            json!({"type": "SetField", "field": "active", "value": true}),
            json!({
                "type": "AddFields",
                "fields": [{"field": "total", "expression": {"type": "Literal", "value": 1}}]
            }),
            json!({"type": "CurrentDatetime", "output_field": "processed_at"}),
        ];

        assert!(
            stages.len() >= 11,
            "the regression matrix must not be vacuous"
        );
        for wire in stages {
            let decoded: Function = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(serde_json::to_value(decoded).unwrap(), wire);
        }
    }

    #[test]
    fn query_expression_accepts_typed_and_correct_raw_forms() {
        let typed = QueryExpression::logical(
            QueryLogicalOperator::And,
            vec![QueryExpression::condition(
                "status",
                QueryConditionOperator::Eq,
                json!("active"),
            )],
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(typed).unwrap(),
            json!({
                "type": "Logical",
                "content": {
                    "operator": "And",
                    "expressions": [{
                        "type": "Condition",
                        "content": {"field": "status", "operator": "Eq", "value": "active"}
                    }]
                }
            })
        );

        let raw = json!({
            "type": "Condition",
            "content": {"field": "status", "operator": "Eq", "value": "active"}
        });
        assert!(QueryExpression::try_from(raw).is_ok());
    }

    #[test]
    fn query_expression_rejects_bare_filter_objects() {
        let error = QueryExpression::try_from(json!({"status": "active"})).unwrap_err();
        assert!(error.contains("string `type`"));

        let stage = json!({
            "type": "Delete",
            "collection": "items",
            "filter": {"status": "active"}
        });
        assert!(serde_json::from_value::<Function>(stage).is_err());
    }

    #[test]
    fn query_expression_rejects_invalid_operators_and_cardinality() {
        let condition = |operator: &str| {
            json!({
                "type": "Condition",
                "content": {"field": "status", "operator": operator, "value": "active"}
            })
        };
        assert!(QueryExpression::try_from(condition("CustomOp")).is_err());
        for alias in [
            "Equals",
            "Equal",
            "NotEquals",
            "NotEqual",
            "GreaterThan",
            "LessThan",
            "GreaterThanOrEqual",
            "LessThanOrEqual",
        ] {
            assert!(
                QueryExpression::try_from(condition(alias)).is_ok(),
                "{alias}"
            );
        }

        for expression in [
            json!({"type": "Logical", "content": {"operator": "And", "expressions": []}}),
            json!({"type": "Logical", "content": {"operator": "Custom", "expressions": [condition("Eq")]}}),
            json!({"type": "Logical", "content": {"operator": "Not", "expressions": [condition("Eq"), condition("Ne")]}}),
        ] {
            assert!(QueryExpression::try_from(expression).is_err());
        }

        assert!(QueryExpression::logical(QueryLogicalOperator::Not, Vec::new()).is_err());
    }

    #[test]
    fn try_catch_round_trip() {
        let stage = Function::TryCatch {
            try_functions: vec![Box::new(Function::FindAll {
                collection: "users".to_string(),
            })],
            catch_functions: vec![Box::new(Function::Insert {
                collection: "errors".to_string(),
                record: json!({"msg": "failed"}),
                bypass_ripple: None,
                ttl: None,
            })],
            output_error_field: Some("api_error".to_string()),
        };
        let json = serde_json::to_string(&stage).unwrap();
        let parsed: Function = serde_json::from_str(&json).unwrap();
        match parsed {
            Function::TryCatch {
                try_functions,
                catch_functions,
                output_error_field,
            } => {
                assert_eq!(try_functions.len(), 1);
                assert_eq!(catch_functions.len(), 1);
                assert_eq!(output_error_field, Some("api_error".to_string()));
            }
            other => panic!("Expected TryCatch, got {:?}", other),
        }
    }

    #[test]
    fn parallel_round_trip() {
        let stage = Function::Parallel {
            functions: vec![
                Box::new(Function::FindAll {
                    collection: "a".to_string(),
                }),
                Box::new(Function::FindAll {
                    collection: "b".to_string(),
                }),
            ],
            wait_for_all: false,
        };
        let json = serde_json::to_string(&stage).unwrap();
        let parsed: Function = serde_json::from_str(&json).unwrap();
        match parsed {
            Function::Parallel {
                functions,
                wait_for_all,
            } => {
                assert_eq!(functions.len(), 2);
                assert!(!wait_for_all);
            }
            other => panic!("Expected Parallel, got {:?}", other),
        }
    }

    #[test]
    fn sleep_round_trip() {
        let stage = Function::Sleep {
            duration_ms: json!(1000),
        };
        let json = serde_json::to_string(&stage).unwrap();
        let parsed: Function = serde_json::from_str(&json).unwrap();
        match parsed {
            Function::Sleep { duration_ms } => {
                assert_eq!(duration_ms, json!(1000));
            }
            other => panic!("Expected Sleep, got {:?}", other),
        }
    }

    #[test]
    fn sleep_with_placeholder() {
        let stage = Function::Sleep {
            duration_ms: json!("{{delay}}"),
        };
        let json = serde_json::to_string(&stage).unwrap();
        assert!(json.contains("{{delay}}"));
        let parsed: Function = serde_json::from_str(&json).unwrap();
        match parsed {
            Function::Sleep { duration_ms } => {
                assert_eq!(duration_ms, json!("{{delay}}"));
            }
            other => panic!("Expected Sleep, got {:?}", other),
        }
    }

    #[test]
    fn return_round_trip() {
        let mut fields = HashMap::new();
        fields.insert("message".to_string(), json!("ok"));
        fields.insert("user_id".to_string(), json!("{{id}}"));
        let stage = Function::Return {
            fields,
            status_code: Some(201),
        };
        let json = serde_json::to_string(&stage).unwrap();
        let parsed: Function = serde_json::from_str(&json).unwrap();
        match parsed {
            Function::Return {
                fields,
                status_code,
            } => {
                assert_eq!(fields.get("message"), Some(&json!("ok")));
                assert_eq!(status_code, Some(201));
            }
            other => panic!("Expected Return, got {:?}", other),
        }
    }

    #[test]
    fn return_omits_status_code_when_none() {
        let mut fields = HashMap::new();
        fields.insert("success".to_string(), json!(true));
        let stage = Function::Return {
            fields,
            status_code: None,
        };
        let json = serde_json::to_string(&stage).unwrap();
        assert!(!json.contains("status_code"));
    }

    #[test]
    fn validate_round_trip() {
        let stage = Function::Validate {
            schema: json!({"type": "object", "required": ["name"]}),
            data_field: "{{input}}".to_string(),
            on_error: Some(vec![Box::new(Function::FindAll {
                collection: "errors".to_string(),
            })]),
        };
        let json = serde_json::to_string(&stage).unwrap();
        let parsed: Function = serde_json::from_str(&json).unwrap();
        match parsed {
            Function::Validate {
                schema,
                data_field,
                on_error,
            } => {
                assert_eq!(schema, json!({"type": "object", "required": ["name"]}));
                assert_eq!(data_field, "{{input}}");
                assert_eq!(on_error.unwrap().len(), 1);
            }
            other => panic!("Expected Validate, got {:?}", other),
        }
    }

    #[test]
    fn validate_omits_on_error_when_none() {
        let stage = Function::Validate {
            schema: json!({"type": "object"}),
            data_field: "record".to_string(),
            on_error: None,
        };
        let json = serde_json::to_string(&stage).unwrap();
        assert!(!json.contains("on_error"));
    }

    /// A read-only discovery view carries no stage list. It must deserialize
    /// (not fail on a missing `functions`) and stay distinct from an empty list.
    #[test]
    fn deserialize_discovery_view_without_functions() {
        let json = r#"{"label":"orders_lookup","name":"Orders lookup"}"#;
        let uf: UserFunction = serde_json::from_str(json).unwrap();
        assert!(uf.functions.is_none());
        let wire = serde_json::to_value(&uf).unwrap();
        assert!(wire.get("functions").is_none());
    }

    /// An explicitly empty stage list is a definition, not a discovery view.
    #[test]
    fn deserialize_empty_stage_list_is_not_omitted() {
        let json = r#"{"label":"noop","name":"No-op","functions":[]}"#;
        let uf: UserFunction = serde_json::from_str(json).unwrap();
        assert_eq!(uf.functions.as_ref().map(Vec::len), Some(0));
        let wire = serde_json::to_value(&uf).unwrap();
        assert_eq!(wire["functions"], serde_json::json!([]));
    }

    /// Regression test: the server may store functions with newer stage types
    /// (Return, TryCatch, etc.). When the client deserializes a list of
    /// UserFunctions, it must not choke on these variants.
    #[test]
    fn deserialize_user_function_with_return_stage() {
        let json = r#"{
            "id": "abc123",
            "label": "api_handler",
            "name": "API Handler",
            "functions": [
                {"type": "FindAll", "collection": "users"},
                {"type": "Return", "fields": {"data": "{{result}}"}, "status_code": 200}
            ]
        }"#;
        let uf: UserFunction = serde_json::from_str(json).unwrap();
        let stages = uf.functions.as_ref().expect("stage list is present");
        assert_eq!(stages.len(), 2);
        match &stages[1] {
            Function::Return {
                fields,
                status_code,
            } => {
                assert!(fields.contains_key("data"));
                assert_eq!(*status_code, Some(200));
            }
            other => panic!("Expected Return, got {:?}", other),
        }
    }
}
