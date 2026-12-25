//! Python bindings for ekoDB client library
//!
//! This module provides Python bindings for the ekoDB Rust client library using PyO3.

mod admin;

use ekodb_client::{
    Attachment, BatchResult as RustBatchResult, ChatMessageRequest, ChatResponse,
    Client as RustClient, CollectionConfig, CreateChatSessionRequest,
    DistinctValuesQuery as RustDistinctValuesQuery, FieldSearchOptions, FieldType,
    GetMessagesQuery, GetMessagesResponse, ListSessionsQuery, ListSessionsResponse,
    Query as RustQuery, QueryIndex as RustQueryIndex, QueryIndexRequest as RustQueryIndexRequest,
    QueryIndexType as RustQueryIndexType, RateLimitInfo as RustRateLimitInfo,
    RawCompletionRequest as RustRawCompletionRequest, Record as RustRecord, SchemaConstraintUpdate,
    SearchQuery as RustSearchQuery, SerializationFormat as RustSerializationFormat,
    UpdateSessionRequest, UserFunction as RustUserFunction, WebSocketClient as RustWebSocketClient,
};
use pyo3::create_exception;
use pyo3::exceptions::{PyException, PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use pyo3_async_runtimes::tokio::future_into_py;
use serde_json;

// Create a custom exception for rate limiting
create_exception!(
    ekodb_client,
    RateLimitError,
    PyException,
    "Rate limit exceeded (HTTP 429). `retry_after_secs` is the server's wait."
);

// An HTTP error answer from the server. A subclass of RuntimeError, so code
// that caught RuntimeError before still catches it.
create_exception!(
    ekodb_client,
    ApiError,
    PyRuntimeError,
    "HTTP error answer from the server. `status` is the HTTP status code; \
     `message` is the server's error message, or the client's description \
     when the client does not keep it (a 404, or a 401 it could not refresh); \
     `retryable` says whether trying again can succeed: for a call on an \
     existing transaction (commit, rollback, or a savepoint call) it is the \
     server's flag, and `True` means begin a new transaction and run the work \
     again (the client never re-sends those calls)."
);

/// A query index as a dict: `label`, `collection`, `field` (None for a composite index),
/// `fields`, `index_type` (`"Hash"` or `"BTree"`), `unique` and `sparse`.
fn query_index_to_dict(py: Python, index: &RustQueryIndex) -> PyResult<Py<PyAny>> {
    let dict = PyDict::new(py);
    dict.set_item("label", index.label.as_str())?;
    dict.set_item("collection", index.collection.as_str())?;
    dict.set_item("field", index.field.as_deref())?;
    dict.set_item("fields", PyList::new(py, &index.fields)?)?;
    let index_type = match index.index_type {
        RustQueryIndexType::Hash => "Hash",
        RustQueryIndexType::BTree => "BTree",
    };
    dict.set_item("index_type", index_type)?;
    dict.set_item("unique", index.unique)?;
    dict.set_item("sparse", index.sparse)?;
    Ok(dict.into())
}

/// Read an `index_type` argument: `"Hash"` or `"BTree"`, in either case.
fn parse_query_index_type(index_type: &str) -> PyResult<RustQueryIndexType> {
    match index_type.to_ascii_lowercase().as_str() {
        "hash" => Ok(RustQueryIndexType::Hash),
        "btree" => Ok(RustQueryIndexType::BTree),
        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "index_type must be \"Hash\" or \"BTree\", got {index_type:?}"
        ))),
    }
}

/// Errors from the query index methods. A request the client refuses before sending
/// (a blank label, no fields, a field name containing `+`) is a bad argument, so it is a
/// `ValueError`; everything else maps as `map_client_err` maps it.
fn map_query_index_err(context: &str, e: ekodb_client::Error) -> PyErr {
    match e {
        ekodb_client::Error::Validation(message) => {
            pyo3::exceptions::PyValueError::new_err(format!("{context}: {message}"))
        }
        other => map_client_err(context, other),
    }
}

/// Map an `ekodb_client::Error` to the most specific Python exception.
///
/// - A `RateLimit` error (HTTP 429) is surfaced as `RateLimitError`, with the
///   server-provided wait as `exc.retry_after_secs` and also as `exc.args[0]`
///   (kept for callers written before the attribute existed), and `exc.status`
///   429.
/// - An error the server answered with an HTTP status (`Api`, `Transaction`,
///   `NotFound`, `ServiceUnavailable`, and a `TokenExpired` the client could
///   not refresh away) is surfaced as `ApiError`, with `exc.status`,
///   `exc.message` and `exc.retryable`. For a call on an existing transaction
///   (`Transaction`) `retryable` is the server's flag (`True`: begin a new
///   transaction and run the work again; the client never re-sends the call);
///   otherwise it is the Rust error's `is_retryable()`.
///   `Api` also covers a WebSocket error frame (its status) and a failure the
///   server reports inside a streamed completion (status 500).
///   `message` is the server's message where the Rust client keeps it (`Api`,
///   `Transaction`, `ServiceUnavailable`); for `NotFound` and `TokenExpired` the Rust client
///   does not keep the server's body, so `message` is the client's text.
/// - Every other error becomes a `RuntimeError`.
///
/// The message is always `"{context}: {error}"` (for a rate limit, its args
/// tuple), as before.
fn map_client_err(context: &str, e: ekodb_client::Error) -> PyErr {
    use ekodb_client::Error as E;
    let (status, message, retryable) = match &e {
        E::RateLimit { retry_after_secs } => {
            let secs = *retry_after_secs;
            let err = RateLimitError::new_err((secs,));
            return with_attrs(err, |value| {
                value.setattr("retry_after_secs", secs)?;
                value.setattr("status", 429u16)
            });
        }
        E::Api { code, message } => (*code, message.clone(), e.is_retryable()),
        E::Transaction {
            code,
            message,
            retryable,
        } => (*code, message.clone(), *retryable),
        E::NotFound => (404, e.to_string(), e.is_retryable()),
        E::ServiceUnavailable(message) => (503, message.clone(), e.is_retryable()),
        E::TokenExpired => (401, e.to_string(), e.is_retryable()),
        _ => return PyRuntimeError::new_err(format!("{context}: {e}")),
    };
    with_attrs(ApiError::new_err(format!("{context}: {e}")), |value| {
        value.setattr("status", status)?;
        value.setattr("message", message)?;
        value.setattr("retryable", retryable)
    })
}

/// Set attributes on a new exception instance. If setting one fails, that
/// failure is raised in place of the exception, never dropped.
fn with_attrs(
    err: PyErr,
    set: impl FnOnce(&Bound<'_, pyo3::exceptions::PyBaseException>) -> PyResult<()>,
) -> PyErr {
    Python::attach(|py| match set(err.value(py)) {
        Ok(()) => err,
        Err(set_err) => set_err,
    })
}

/// Serialization format for client-server communication
//
// `from_py_object` is opt-in as of pyo3 0.29 for `#[pyclass]` types that derive
// `Clone`. This enum is accepted as a Python->Rust argument (e.g. the `format`
// parameter on `Client.new`), so it must keep the `FromPyObject` derive.
#[pyclass(from_py_object)]
#[derive(Clone, Copy)]
enum SerializationFormat {
    /// JSON format (human-readable)
    Json,
    /// MessagePack format (binary, 2-3x faster; the default)
    MessagePack,
}

impl From<SerializationFormat> for RustSerializationFormat {
    fn from(format: SerializationFormat) -> Self {
        match format {
            SerializationFormat::Json => RustSerializationFormat::Json,
            SerializationFormat::MessagePack => RustSerializationFormat::MessagePack,
        }
    }
}

/// Rate limit information from the server
//
// `skip_from_py_object` opts out of the auto `FromPyObject` derive (opt-in as of
// pyo3 0.29 for `Clone` `#[pyclass]` types). This struct is only constructed in
// Rust and returned to Python; it is never accepted as a Python->Rust argument,
// so it does not need a `FromPyObject` impl.
#[pyclass(skip_from_py_object)]
#[derive(Clone)]
struct RateLimitInfo {
    /// Maximum requests allowed per window
    #[pyo3(get)]
    limit: usize,
    /// Requests remaining in current window
    #[pyo3(get)]
    remaining: usize,
    /// Unix timestamp when the rate limit resets
    #[pyo3(get)]
    reset: i64,
}

#[pymethods]
impl RateLimitInfo {
    /// Check if approaching rate limit (less than 10% remaining)
    fn is_near_limit(&self) -> bool {
        let threshold = (self.limit as f64 * 0.1) as usize;
        self.remaining <= threshold
    }

    /// Check if the rate limit has been exceeded
    fn is_exceeded(&self) -> bool {
        self.remaining == 0
    }

    /// Get the percentage of requests remaining
    fn remaining_percentage(&self) -> f64 {
        (self.remaining as f64 / self.limit as f64) * 100.0
    }

    fn __repr__(&self) -> String {
        format!(
            "RateLimitInfo(limit={}, remaining={}, reset={})",
            self.limit, self.remaining, self.reset
        )
    }
}

impl From<RustRateLimitInfo> for RateLimitInfo {
    fn from(info: RustRateLimitInfo) -> Self {
        RateLimitInfo {
            limit: info.limit,
            remaining: info.remaining,
            reset: info.reset,
        }
    }
}

/// A token source's answer: the token, or the awaitable that will produce it.
enum Asked<F> {
    Token(String),
    Pending(F),
}

/// Ask a Python token source for a token.
///
/// `source` is called with no arguments. It returns the token as a `str`, or
/// an awaitable resolving to one, which is awaited on the event loop of the
/// coroutine that made the client call. Whatever it raises is the error, and so
/// is an answer that is not a `str`.
async fn ask_token_source(source: std::sync::Arc<Py<PyAny>>) -> PyResult<String> {
    let asked = Python::attach(|py| {
        let answer = source.bind(py).call0()?;
        if answer.hasattr("__await__")? {
            pyo3_async_runtimes::tokio::into_future(answer).map(Asked::Pending)
        } else {
            answer.extract::<String>().map(Asked::Token)
        }
    })?;
    match asked {
        Asked::Token(token) => Ok(token),
        Asked::Pending(pending) => {
            let answer = pending.await?;
            Python::attach(|py| answer.extract::<String>(py))
        }
    }
}

/// Python wrapper for ekoDB Client
#[pyclass]
struct Client {
    inner: RustClient,
}

#[pymethods]
impl Client {
    /// Create a new ekoDB client
    ///
    /// Args:
    ///     base_url: The base URL of the ekoDB server
    ///     api_key: Your API key. Give this or `token_source`, never both.
    ///     token_source: Keyword only. A callable that returns the current
    ///             bearer token as a `str`, or an awaitable resolving to one
    ///             (an `async def` works), in place of an API key. Use it when
    ///             another service issues and renews the token. The client
    ///             calls it when it has no token, when the cached one is
    ///             within 60 seconds of its `exp` claim, and once after a
    ///             request is answered 401, which is then sent once more. It
    ///             never calls `/api/auth/token`. If the callable raises, or
    ///             returns an empty token or anything but a `str`, the call
    ///             fails: there is no other credential to fall back on. REST,
    ///             streaming and WebSocket connections all use it, WebSocket
    ///             reconnects included. It must not call this client.
    ///     should_retry: Enable automatic retries (default: True)
    ///     max_retries: Maximum number of retry attempts (default: 3)
    ///     timeout_secs: Request timeout in seconds (default: 30)
    ///     format: Serialization format for the routes that accept MessagePack
    ///             (insert, update, delete and their batch forms). Default:
    ///             SerializationFormat.MessagePack. Pass SerializationFormat.Json
    ///             to send JSON on those routes too; every other route always
    ///             uses JSON.
    ///
    /// No request follows a redirect: one raises ApiError with the redirect
    /// status and is not retried. The server that answered with it received the
    /// request and may already have acted on it, so do not assume a refused
    /// write was not applied.
    ///
    /// Returns:
    ///     A new Client instance
    #[staticmethod]
    #[pyo3(signature = (base_url, api_key=None, should_retry=true, max_retries=3, timeout_secs=30, format=None, schema_cache=false, schema_cache_ttl_secs=None, schema_cache_max=None, *, token_source=None))]
    fn new(
        py: Python<'_>,
        base_url: String,
        api_key: Option<String>,
        should_retry: bool,
        max_retries: usize,
        timeout_secs: u64,
        format: Option<SerializationFormat>,
        schema_cache: bool,
        schema_cache_ttl_secs: Option<u64>,
        schema_cache_max: Option<usize>,
        token_source: Option<Py<PyAny>>,
    ) -> PyResult<Self> {
        let mut builder = RustClient::builder()
            .base_url(&base_url)
            .should_retry(should_retry)
            .max_retries(max_retries)
            .timeout(std::time::Duration::from_secs(timeout_secs));

        // The builder refuses both credentials, and neither.
        if let Some(api_key) = &api_key {
            builder = builder.api_key(api_key);
        }
        if let Some(source) = token_source {
            if !source.bind(py).is_callable() {
                return Err(PyTypeError::new_err("token_source must be callable"));
            }
            let source = std::sync::Arc::new(source);
            builder = builder.token_source(move || ask_token_source(source.clone()));
        }

        if let Some(fmt) = format {
            builder = builder.serialization_format(fmt.into());
        }

        // Schema cache for primary_key_alias resolution (parity with the other
        // clients). Enabling it lets CRUD results resolve record ids correctly
        // regardless of a collection's primary_key_alias.
        builder = builder.schema_cache(schema_cache);
        if let Some(ttl) = schema_cache_ttl_secs {
            builder = builder.schema_cache_ttl(ttl);
        }
        if let Some(max) = schema_cache_max {
            builder = builder.schema_cache_max(max);
        }

        let client = builder
            .build()
            .map_err(|e| PyRuntimeError::new_err(format!("Failed to create client: {}", e)))?;

        Ok(Client { inner: client })
    }

    /// Insert a document into a collection
    ///
    /// Args:
    ///     collection: Collection name
    ///     record: Document data as a dict
    ///     ttl: Optional TTL duration (e.g., "30s", "5m", "1h", "1d")
    ///     bypass_ripple: Optional flag to bypass ripple propagation
    ///     transaction_id: Optional transaction ID for atomic operations
    ///     bypass_cache: Optional flag to bypass cache
    #[pyo3(signature = (collection, record, ttl=None, bypass_ripple=None, transaction_id=None, bypass_cache=None))]
    fn insert<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        record: &Bound<'py, PyDict>,
        ttl: Option<String>,
        bypass_ripple: Option<bool>,
        transaction_id: Option<String>,
        bypass_cache: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let rust_record = dict_to_record(record)?;

        // Build InsertOptions from Python parameters
        let options = if ttl.is_some()
            || bypass_ripple.is_some()
            || transaction_id.is_some()
            || bypass_cache.is_some()
        {
            let mut opts = ekodb_client::options::InsertOptions::new();
            if let Some(t) = ttl {
                opts = opts.ttl(t);
            }
            if let Some(br) = bypass_ripple {
                opts = opts.bypass_ripple(br);
            }
            if let Some(tx) = transaction_id {
                opts = opts.transaction_id(tx);
            }
            if let Some(bc) = bypass_cache {
                opts = opts.bypass_cache(bc);
            }
            Some(opts)
        } else {
            None
        };

        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let result = client
                .insert(&collection, rust_record, options)
                .await
                .map_err(|e| map_client_err("Insert failed", e))?;

            Ok(Python::attach(|py| record_to_dict(py, &result))?)
        })
    }

    /// Find a document by ID.
    ///
    /// Args:
    ///     collection: Collection name
    ///     id: Record ID
    ///     bypass_ripple: Optional ripple bypass
    ///     transaction_id: Optional transaction ID for read-your-writes — the
    ///         read is served from the transaction's own view (its uncommitted
    ///         staged writes, else the committed store) and recorded in its read
    ///         set for commit-time conflict detection.
    #[pyo3(signature = (collection, id, bypass_ripple=None, transaction_id=None))]
    fn find_by_id<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        bypass_ripple: Option<bool>,
        transaction_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let result = match transaction_id {
                Some(tx) => client
                    .find_by_id_in_transaction(&collection, &id, &tx, bypass_ripple)
                    .await
                    .map_err(|e| map_client_err("Find failed", e))?,
                None => client
                    .find_by_id(&collection, &id, bypass_ripple)
                    .await
                    .map_err(|e| map_client_err("Find failed", e))?,
            };

            Python::attach(|py| record_to_dict(py, &result))
        })
    }

    /// Find a record by ID returning only a projection of its fields.
    ///
    /// Args:
    ///     collection: Collection name
    ///     id: Record ID
    ///     select_fields: Optional list of field names to keep (plus the primary key)
    ///     exclude_fields: Optional list of field names to remove
    #[pyo3(signature = (collection, id, select_fields=None, exclude_fields=None))]
    fn find_by_id_with_projection<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        select_fields: Option<Vec<String>>,
        exclude_fields: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let result = client
                .find_by_id_with_projection(&collection, &id, select_fields, exclude_fields)
                .await
                .map_err(|e| map_client_err("Find failed", e))?;

            Python::attach(|py| record_to_dict(py, &result))
        })
    }

    /// Find documents matching a query
    ///
    /// Args:
    ///     collection: Collection name
    ///     query: Optional query dict with filters, joins, etc.
    ///     limit: Optional limit (deprecated, use query dict instead)
    ///     bypass_ripple: Optional; skip ripple propagation for this read. Sent
    ///         as the `bypass_ripple` query parameter (the same way every other
    ///         method carries it), not in the request body.
    ///     transaction_id: Optional; read within a transaction (read-your-writes)
    ///         over the matched records.
    #[pyo3(signature = (collection, query=None, limit=None, bypass_ripple=None, transaction_id=None))]
    fn find<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        query: Option<&Bound<'py, PyDict>>,
        limit: Option<usize>,
        bypass_ripple: Option<bool>,
        transaction_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let query_json = if let Some(q) = query {
            Some(dict_to_json(q)?)
        } else {
            None
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            let mut rust_query = RustQuery::new();

            // Apply limit from parameter if provided (for backward compatibility)
            if let Some(l) = limit {
                rust_query = rust_query.limit(l);
            }

            // Parse query dict if provided
            if let Some(q) = query_json {
                rust_query = serde_json::from_value(q).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to parse query: {}", e))
                })?;
            }

            let results = match transaction_id {
                Some(tx) => client
                    .find_in_transaction(&collection, rust_query, &tx, bypass_ripple)
                    .await
                    .map_err(|e| map_client_err("Find failed", e))?,
                None => client
                    .find(&collection, rust_query, bypass_ripple)
                    .await
                    .map_err(|e| map_client_err("Find failed", e))?,
            };

            Python::attach(|py| {
                let list = PyList::empty(py);
                for record in results {
                    list.append(record_to_dict(py, &record)?)?;
                }
                Ok(list.into())
            })
        })
    }

    /// Update a document
    ///
    /// Args:
    ///     bypass_ripple: Optional flag to bypass ripple propagation
    ///     transaction_id: Optional transaction ID for atomic operations
    ///     bypass_cache: Optional flag to bypass cache
    ///     select_fields: Optional fields to include in the returned record
    ///     exclude_fields: Optional fields to omit from the returned record
    #[pyo3(signature = (collection, id, updates, bypass_ripple=None, transaction_id=None, bypass_cache=None, select_fields=None, exclude_fields=None))]
    fn update<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        updates: &Bound<'py, PyDict>,
        bypass_ripple: Option<bool>,
        transaction_id: Option<String>,
        bypass_cache: Option<bool>,
        select_fields: Option<Vec<String>>,
        exclude_fields: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let rust_updates = dict_to_record(updates)?;

        // Build UpdateOptions from Python parameters
        let options = if bypass_ripple.is_some()
            || transaction_id.is_some()
            || bypass_cache.is_some()
            || select_fields.is_some()
            || exclude_fields.is_some()
        {
            let mut opts = ekodb_client::options::UpdateOptions::new();
            if let Some(br) = bypass_ripple {
                opts = opts.bypass_ripple(br);
            }
            if let Some(tx) = transaction_id {
                opts = opts.transaction_id(tx);
            }
            if let Some(bc) = bypass_cache {
                opts = opts.bypass_cache(bc);
            }
            if let Some(fields) = select_fields {
                opts = opts.select_fields(fields);
            }
            if let Some(fields) = exclude_fields {
                opts = opts.exclude_fields(fields);
            }
            Some(opts)
        } else {
            None
        };

        let client = self.inner.clone();

        future_into_py(py, async move {
            let result = client
                .update(&collection, &id, rust_updates, options)
                .await
                .map_err(|e| map_client_err("Update failed", e))?;

            Python::attach(|py| record_to_dict(py, &result))
        })
    }

    /// Apply an atomic field action to a single field of a record.
    ///
    /// Use this instead of `update()` for safe concurrent modifications like
    /// incrementing counters, pushing to arrays, or arithmetic operations.
    ///
    /// Args:
    ///     collection: Collection name
    ///     id: Record ID
    ///     action: The atomic action (increment, decrement, multiply, divide, modulo,
    ///             push, pop, shift, unshift, remove, append, clear)
    ///     field: The field name to apply the action to
    ///     value: The value for the action (omit for pop/shift/clear)
    #[pyo3(signature = (collection, id, action, field, value=None))]
    fn update_with_action<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        action: String,
        field: String,
        value: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let field_value = match value {
            Some(v) => py_to_field_type(v)?,
            None => FieldType::Null,
        };
        let client = self.inner.clone();

        future_into_py(py, async move {
            let result = client
                .update_with_action(&collection, &id, &action, &field, field_value)
                .await
                .map_err(|e| map_client_err("Action failed", e))?;

            Python::attach(|py| record_to_dict(py, &result))
        })
    }

    /// Apply a sequence of atomic field actions to a record in a single request.
    ///
    /// All actions are applied atomically — the record is fetched once, all actions
    /// run in order, and the result is persisted in a single update.
    ///
    /// Args:
    ///     collection: Collection name
    ///     id: Record ID
    ///     actions: List of (action, field, value) tuples
    #[pyo3(signature = (collection, id, actions))]
    fn update_with_action_sequence<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        actions: Vec<(String, String, Bound<'py, PyAny>)>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let rust_actions: Vec<(String, String, FieldType)> = actions
            .iter()
            .map(|(action, field, value)| {
                let fv = py_to_field_type(value)?;
                Ok((action.clone(), field.clone(), fv))
            })
            .collect::<PyResult<Vec<_>>>()?;

        let client = self.inner.clone();

        future_into_py(py, async move {
            let result = client
                .update_with_action_sequence(&collection, &id, rust_actions)
                .await
                .map_err(|e| map_client_err("Action sequence failed", e))?;

            Python::attach(|py| record_to_dict(py, &result))
        })
    }

    /// Delete a document
    ///
    /// Args:
    ///     bypass_ripple: Optional flag to bypass ripple propagation
    ///     transaction_id: Optional transaction ID for atomic operations
    #[pyo3(signature = (collection, id, bypass_ripple=None, transaction_id=None))]
    fn delete<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        bypass_ripple: Option<bool>,
        transaction_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            match transaction_id {
                Some(tx) => {
                    let mut opts = ekodb_client::options::DeleteOptions::new().transaction_id(tx);
                    if let Some(b) = bypass_ripple {
                        opts = opts.bypass_ripple(b);
                    }
                    client
                        .delete_with_options(&collection, &id, opts)
                        .await
                        .map_err(|e| map_client_err("Delete failed", e))?;
                }
                None => {
                    client
                        .delete(&collection, &id, bypass_ripple)
                        .await
                        .map_err(|e| map_client_err("Delete failed", e))?;
                }
            }

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// List all collections
    fn list_collections<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let collections = client
                .list_collections()
                .await
                .map_err(|e| map_client_err("List collections failed", e))?;

            Python::attach(|py| {
                let list = PyList::empty(py);
                for name in collections {
                    list.append(name)?;
                }
                Ok(list.into())
            })
        })
    }

    /// List collections, excluding internal chat/system collections.
    fn list_user_collections<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let collections = client
                .list_user_collections()
                .await
                .map_err(|e| map_client_err("List user collections failed", e))?;

            Python::attach(|py| {
                let list = PyList::empty(py);
                for name in collections {
                    list.append(name)?;
                }
                Ok(list.into())
            })
        })
    }

    /// Batch insert multiple documents
    ///
    /// Args:
    ///     bypass_ripple: Optional flag to bypass ripple propagation
    ///     transaction_id: Optional transaction ID to stage the inserts into an
    ///         MVCC transaction instead of committing them immediately
    ///
    /// Returns:
    ///     dict: `{"successful": [id, ...], "failed": [{"id": id or None,
    ///     "error": reason}, ...]}`. Rows the server refused are listed in `failed`,
    ///     never dropped.
    #[pyo3(signature = (collection, records, bypass_ripple=None, transaction_id=None))]
    fn batch_insert<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        records: Vec<Bound<'py, PyDict>>,
        bypass_ripple: Option<bool>,
        transaction_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let rust_records: Result<Vec<RustRecord>, _> =
            records.iter().map(|d| dict_to_record(d)).collect();
        let rust_records = rust_records?;
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let results = match transaction_id {
                Some(tx) => {
                    let mut opts =
                        ekodb_client::options::BatchInsertOptions::new().transaction_id(tx);
                    if let Some(b) = bypass_ripple {
                        opts = opts.bypass_ripple(b);
                    }
                    client
                        .batch_insert_with_options(&collection, rust_records, opts)
                        .await
                        .map_err(|e| map_client_err("Batch insert failed", e))?
                }
                None => client
                    .batch_insert(&collection, rust_records, bypass_ripple)
                    .await
                    .map_err(|e| map_client_err("Batch insert failed", e))?,
            };

            Python::attach(|py| batch_result_to_dict(py, &results))
        })
    }

    /// Batch update multiple documents
    ///
    /// Args:
    ///     bypass_ripple: Optional flag to bypass ripple propagation
    ///     transaction_id: Optional transaction ID to stage the updates into an
    ///         MVCC transaction instead of committing them immediately
    ///
    /// Returns:
    ///     dict: `{"successful": [id, ...], "failed": [{"id": id or None,
    ///     "error": reason}, ...]}`. Rows the server refused are listed in `failed`,
    ///     never dropped.
    #[pyo3(signature = (collection, updates, bypass_ripple=None, transaction_id=None))]
    fn batch_update<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        updates: Vec<(String, Bound<'py, PyDict>)>, // Vec of (id, record) pairs
        bypass_ripple: Option<bool>,
        transaction_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let rust_updates: Result<Vec<(String, RustRecord)>, PyErr> = updates
            .iter()
            .map(|(id, d)| Ok((id.clone(), dict_to_record(d)?)))
            .collect();
        let rust_updates = rust_updates?;
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let results = match transaction_id {
                Some(tx) => {
                    let mut opts =
                        ekodb_client::options::BatchUpdateOptions::new().transaction_id(tx);
                    if let Some(b) = bypass_ripple {
                        opts = opts.bypass_ripple(b);
                    }
                    client
                        .batch_update_with_options(&collection, rust_updates, opts)
                        .await
                        .map_err(|e| map_client_err("Batch update failed", e))?
                }
                None => client
                    .batch_update(&collection, rust_updates, bypass_ripple)
                    .await
                    .map_err(|e| map_client_err("Batch update failed", e))?,
            };

            Python::attach(|py| batch_result_to_dict(py, &results))
        })
    }

    /// Batch delete multiple documents by IDs
    ///
    /// Args:
    ///     bypass_ripple: Optional flag to bypass ripple propagation
    ///     transaction_id: Optional transaction ID to stage the deletes into an
    ///         MVCC transaction instead of committing them immediately
    ///
    /// Returns:
    ///     dict: `{"successful": [id, ...], "failed": [{"id": id or None,
    ///     "error": reason}, ...]}`. Rows the server refused are listed in `failed`,
    ///     never dropped.
    #[pyo3(signature = (collection, ids, bypass_ripple=None, transaction_id=None))]
    fn batch_delete<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        ids: Vec<String>,
        bypass_ripple: Option<bool>,
        transaction_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let outcome = match transaction_id {
                Some(tx) => {
                    let mut opts =
                        ekodb_client::options::BatchDeleteOptions::new().transaction_id(tx);
                    if let Some(b) = bypass_ripple {
                        opts = opts.bypass_ripple(b);
                    }
                    client
                        .batch_delete_with_options(&collection, ids, opts)
                        .await
                        .map_err(|e| map_client_err("Batch delete failed", e))?
                }
                None => client
                    .batch_delete(&collection, ids, bypass_ripple)
                    .await
                    .map_err(|e| map_client_err("Batch delete failed", e))?,
            };

            Python::attach(|py| batch_result_to_dict(py, &outcome))
        })
    }

    /// Delete a collection
    fn delete_collection<'py>(
        &self,
        py: Python<'py>,
        collection: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .delete_collection(&collection)
                .await
                .map_err(|e| map_client_err("Delete collection failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Restore a deleted record from trash
    ///
    /// Args:
    ///     collection: Collection name
    ///     id: Record ID to restore
    ///
    /// Returns:
    ///     True if the record was restored, False if not found
    fn restore_deleted<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let restored = client
                .restore_deleted(&collection, &id)
                .await
                .map_err(|e| map_client_err("Restore deleted failed", e))?;

            Python::attach(|py| Ok(PyBool::new(py, restored).as_borrowed().to_owned().into()))
        })
    }

    // ========== Convenience Methods ==========

    /// Insert or update a record (upsert operation)
    ///
    /// Checks for the record and then updates or inserts it with the requested ID.
    /// This is a read followed by a write, not an atomic operation. The ID
    /// argument takes precedence over an ID in the record on insert.
    ///
    /// Args:
    ///     collection: Collection name
    ///     id: Record ID
    ///     record: Document data as a dict
    ///     bypass_ripple: Optional flag to bypass ripple effects
    ///
    /// Returns:
    ///     The inserted or updated record as a dict
    #[pyo3(signature = (collection, id, record, bypass_ripple=None))]
    fn upsert<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        record: &Bound<'py, PyDict>,
        bypass_ripple: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let rust_record = dict_to_record(record)?;
        let client = self.inner.clone();

        let options =
            bypass_ripple.map(|br| ekodb_client::options::UpsertOptions::new().bypass_ripple(br));

        future_into_py::<_, Py<PyAny>>(py, async move {
            let result = client
                .upsert(&collection, &id, rust_record, options)
                .await
                .map_err(|e| map_client_err("Upsert failed", e))?;
            Python::attach(|py| record_to_dict(py, &result))
        })
    }

    /// Find a single record by field value
    ///
    /// Convenience method for finding one record matching a specific field value.
    /// Returns None if no record matches, or the first matching record.
    ///
    /// Args:
    ///     collection: Collection name
    ///     field: Field name to search
    ///     value: Value to match (any JSON-serializable type)
    ///
    /// Returns:
    ///     The matching record as a dict, or None if not found
    fn find_one<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        field: String,
        value: Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        // Convert Python value to JSON
        let json_value = py_to_json(&value)?;

        future_into_py::<_, Py<PyAny>>(py, async move {
            // Build query with eq filter and limit 1
            let filter_json = serde_json::json!({
                "type": "Condition",
                "content": {
                    "field": field,
                    "operator": "Eq",
                    "value": json_value
                }
            });

            let mut query = RustQuery::new();
            query.filter = Some(filter_json);
            query.limit = Some(1);

            let results = client
                .find(&collection, query, None)
                .await
                .map_err(|e| map_client_err("Find one failed", e))?;

            Python::attach(|py| {
                if let Some(record) = results.first() {
                    record_to_dict(py, record)
                } else {
                    Ok(py.None())
                }
            })
        })
    }

    /// Check if a record exists by ID
    ///
    /// This is more efficient than fetching the record when you only need to check existence.
    ///
    /// Args:
    ///     collection: Collection name
    ///     id: Record ID to check
    ///
    /// Returns:
    ///     True if the record exists, False if it doesn't
    fn exists<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            match client.find_by_id(&collection, &id, None).await {
                Ok(_) => {
                    Python::attach(|py| Ok(PyBool::new(py, true).as_borrowed().to_owned().into()))
                }
                Err(e) => {
                    let error_msg = e.to_string().to_lowercase();
                    if error_msg.contains("not found") || error_msg.contains("404") {
                        Python::attach(|py| {
                            Ok(PyBool::new(py, false).as_borrowed().to_owned().into())
                        })
                    } else {
                        Err(map_client_err("Exists check failed", e))
                    }
                }
            }
        })
    }

    /// Paginate through records
    ///
    /// Convenience method for pagination with page numbers (1-indexed).
    ///
    /// Args:
    ///     collection: Collection name
    ///     page: Page number (1-indexed, i.e., first page is 1)
    ///     page_size: Number of records per page
    ///
    /// Returns:
    ///     List of records for the requested page
    fn paginate<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        page: usize,
        page_size: usize,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            // Page 1 = skip 0, Page 2 = skip page_size, etc.
            let skip = if page > 0 { (page - 1) * page_size } else { 0 };

            let mut query = RustQuery::new();
            query.limit = Some(page_size);
            query.skip = Some(skip);

            let results = client
                .find(&collection, query, None)
                .await
                .map_err(|e| map_client_err("Paginate failed", e))?;

            Python::attach(|py| {
                let list = PyList::empty(py);
                for record in results {
                    list.append(record_to_dict(py, &record)?)?;
                }
                Ok(list.into())
            })
        })
    }

    /// Restore all deleted records in a collection from trash
    ///
    /// Args:
    ///     collection: Collection name
    ///
    /// Returns:
    ///     The number of tombstones cleared (the server's `cleared_count`).
    ///     This is not the number of records recovered: a tombstone can be
    ///     cleared while the record's data is gone. Use
    ///     `restore_collection_counts` for both counts.
    fn restore_collection<'py>(
        &self,
        py: Python<'py>,
        collection: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let count = client
                .restore_collection(&collection)
                .await
                .map_err(|e| map_client_err("Restore collection failed", e))?;

            Python::attach(|py| Ok(PyInt::new(py, count as i64).into()))
        })
    }

    /// Restore all deleted records in a collection from trash, returning both
    /// counts the server reports.
    ///
    /// Args:
    ///     collection: Collection name
    ///
    /// Returns:
    ///     A dict with `cleared_count` (tombstones removed) and
    ///     `records_restored` (records whose data was recovered; `None` on
    ///     servers before 0.72.7, which report only the cleared count).
    fn restore_collection_counts<'py>(
        &self,
        py: Python<'py>,
        collection: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let result = client
                .restore_collection_counts(&collection)
                .await
                .map_err(|e| map_client_err("Restore collection failed", e))?;

            Python::attach(|py| {
                let dict = PyDict::new(py);
                dict.set_item("cleared_count", result.cleared_count)?;
                dict.set_item("records_restored", result.records_restored)?;
                Ok(dict.into_any().unbind())
            })
        })
    }

    /// Health check - reports whether the server is reachable (tolerates a
    /// `degraded` HTTP 200). Use `health_status()` for the ok/degraded distinction.
    ///
    /// Returns:
    ///     True if the server is reachable, False otherwise
    ///
    /// Raises:
    ///     ApiError: when the probe is answered with a redirect, which is not
    ///         followed. `status` is the redirect's status and the message
    ///         names the target.
    fn health<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let reachable = match client.health().await {
                Ok(()) => true,
                // The one API error a health probe reports: a refused redirect.
                Err(refused @ ekodb_client::Error::Api { .. }) => {
                    return Err(map_client_err("Health check failed", refused));
                }
                Err(_) => false,
            };

            Python::attach(|py| Ok(PyBool::new(py, reachable).as_borrowed().to_owned().into()))
        })
    }

    /// Structured, degraded-tolerant health.
    ///
    /// Returns:
    ///     A HealthStatus with .reachable, .status, .integrity_ok, and .detail.
    ///     A reachable server that reports "degraded" has reachable=True (it is
    ///     NOT treated as down); an unreachable server yields reachable=False,
    ///     status="unknown". Use .to_dict() for a safe summary that excludes the
    ///     internal .detail body. It never raises for such a server, a refused
    ///     redirect included; health() raises for a refused redirect.
    fn health_status<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let hs = client.health_status().await;
            Python::attach(|py| Ok(Py::new(py, PyHealthStatus::from_core(hs))?.into_any()))
        })
    }

    /// Create a collection with optional schema
    ///
    /// Args:
    ///     collection: Collection name
    ///     schema: Optional schema dict with field definitions. Each field's
    ///         field_type is sent in the server's exact case whatever case
    ///         the dict uses; an unknown name raises before any request.
    #[pyo3(signature = (collection, schema=None))]
    fn create_collection<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        schema: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let schema_config = if let Some(s) = schema {
            let schema_json = dict_to_json(s)?;
            serde_json::from_value(schema_json)
                .map_err(|e| PyValueError::new_err(format!("Failed to parse schema: {}", e)))?
        } else {
            ekodb_client::Schema::default()
        };

        future_into_py(py, async move {
            client
                .create_collection(&collection, schema_config)
                .await
                .map_err(|e| map_client_err("Create collection failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Get collection schema
    ///
    /// Args:
    ///     collection: Collection name
    fn get_schema<'py>(&self, py: Python<'py>, collection: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let schema = client
                .get_schema(&collection)
                .await
                .map_err(|e| map_client_err("Get schema failed", e))?;

            Python::attach(|py| {
                let schema_json = serde_json::to_value(&schema).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize schema: {}", e))
                })?;
                json_to_pydict(py, &schema_json)
            })
        })
    }

    /// Update the constraints of one or more existing fields.
    ///
    /// Args:
    ///     collection: Collection name
    ///     constraints: Dict of field name -> constraint-update dict.
    ///         Recognized attributes: field_type, default, unique, required,
    ///         enums, max, min, regex. Only the attributes present are sent.
    ///         Current servers replace a named field's constraints rather than
    ///         merging them: each update must carry unique, required and enums
    ///         (an update without one is refused), max, min and regex are
    ///         cleared when left out, and default and field_type change only
    ///         when present. An empty enums list clears the field's enums.
    fn update_schema_constraints<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        constraints: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let constraints_json = dict_to_json(constraints)?;
        let constraints: std::collections::HashMap<String, SchemaConstraintUpdate> =
            serde_json::from_value(constraints_json).map_err(|e| {
                PyValueError::new_err(format!("Failed to parse constraints: {}", e))
            })?;

        future_into_py(py, async move {
            client
                .update_schema_constraints(&collection, constraints)
                .await
                .map_err(|e| map_client_err("Update schema constraints failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Get collection metadata
    ///
    /// Args:
    ///     collection: Collection name
    fn get_collection<'py>(
        &self,
        py: Python<'py>,
        collection: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let metadata = client
                .get_collection(&collection)
                .await
                .map_err(|e| map_client_err("Get collection failed", e))?;

            Python::attach(|py| {
                let metadata_json = serde_json::to_value(&metadata).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize metadata: {}", e))
                })?;
                json_to_pydict(py, &metadata_json)
            })
        })
    }

    /// Search documents with full-text, vector, or hybrid search with all available parameters
    ///
    /// Args:
    ///     collection: Collection name
    ///     query: Search query text (required)
    ///     language: Language for stemming (optional)
    ///     case_sensitive: Case-sensitive search (optional)
    ///     fuzzy: Enable fuzzy matching (optional)
    ///     min_score: Minimum score threshold (optional)
    ///     fields: Fields to search in (optional)
    ///     weights: Field weights as string "field:weight,field2:weight2" (optional)
    ///     enable_stemming: Enable stemming (optional)
    ///     boost_exact: Boost exact matches (optional)
    ///     max_edit_distance: Maximum edit distance for fuzzy (optional)
    ///     vector: Query vector for semantic search (optional)
    ///     vector_field: Field containing vectors (optional)
    ///     vector_metric: Similarity metric (optional)
    ///     vector_k: Number of vector results (optional)
    ///     ef_search: HNSW search beam width, overriding the index setting (optional)
    ///     vector_threshold: Minimum similarity threshold (optional)
    ///     text_weight: Weight for text search in hybrid (optional)
    ///     vector_weight: Weight for vector search in hybrid (optional)
    ///     bypass_ripple: Bypass ripple cache (optional)
    ///     bypass_cache: Bypass cache (optional)
    ///     limit: Maximum number of results (optional)
    ///     select_fields: Fields to include in results (optional)
    ///     exclude_fields: Fields to exclude from results (optional)
    ///     filters: Metadata pre-filter for text/vector/hybrid search as a canonical
    ///         QueryExpression dict (same format as find()); only matching
    ///         records are candidates before ranking (optional)
    #[pyo3(signature = (collection, query, language=None, case_sensitive=None, fuzzy=None, min_score=None, fields=None, weights=None, enable_stemming=None, boost_exact=None, max_edit_distance=None, vector=None, vector_field=None, vector_metric=None, vector_k=None, vector_threshold=None, text_weight=None, vector_weight=None, bypass_ripple=None, bypass_cache=None, limit=None, select_fields=None, exclude_fields=None, filters=None, ef_search=None))]
    #[allow(clippy::too_many_arguments)]
    fn search<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        query: String,
        language: Option<String>,
        case_sensitive: Option<bool>,
        fuzzy: Option<bool>,
        min_score: Option<f64>,
        fields: Option<String>,
        weights: Option<String>,
        enable_stemming: Option<bool>,
        boost_exact: Option<bool>,
        max_edit_distance: Option<u32>,
        vector: Option<Vec<f64>>,
        vector_field: Option<String>,
        vector_metric: Option<String>,
        vector_k: Option<usize>,
        vector_threshold: Option<f64>,
        text_weight: Option<f64>,
        vector_weight: Option<f64>,
        bypass_ripple: Option<bool>,
        bypass_cache: Option<bool>,
        limit: Option<usize>,
        select_fields: Option<Vec<String>>,
        exclude_fields: Option<Vec<String>>,
        filters: Option<&Bound<'py, PyDict>>,
        ef_search: Option<usize>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        // Metadata pre-filter for text/vector/hybrid search: a canonical
        // QueryExpression dict (same format as find()/distinct_values()).
        let filters_json = if let Some(f) = filters {
            Some(dict_to_json(f)?)
        } else {
            None
        };

        // Build SearchQuery with all parameters
        let search_query = RustSearchQuery {
            query,
            language,
            case_sensitive,
            fuzzy,
            min_score,
            fields,
            weights,
            enable_stemming,
            boost_exact,
            max_edit_distance,
            bypass_ripple,
            bypass_cache,
            limit,
            vector,
            vector_field,
            vector_metric,
            vector_k,
            ef_search,
            vector_threshold,
            text_weight,
            vector_weight,
            select_fields,
            exclude_fields,
            filters: filters_json,
        };

        future_into_py(py, async move {
            let results = client
                .search(&collection, search_query)
                .await
                .map_err(|e| map_client_err("Search failed", e))?;

            Python::attach(|py| {
                let results_json = serde_json::to_value(&results).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize results: {}", e))
                })?;
                json_to_pydict(py, &results_json)
            })
        })
    }

    /// Get distinct (unique) values for a field across a collection.
    ///
    /// Returns a dict: { collection, field, values: [...], count: N }
    ///
    /// Args:
    ///     collection: Collection name
    ///     field: Field to get distinct values for
    ///     filter: Optional filter dict (same format as find())
    ///     bypass_ripple: Optional flag to bypass ripple propagation
    ///     bypass_cache: Optional flag to bypass cache
    #[pyo3(signature = (collection, field, filter=None, bypass_ripple=None, bypass_cache=None))]
    fn distinct_values<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        field: String,
        filter: Option<&Bound<'py, PyDict>>,
        bypass_ripple: Option<bool>,
        bypass_cache: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let filter_json = if let Some(f) = filter {
            Some(dict_to_json(f)?)
        } else {
            None
        };

        future_into_py(py, async move {
            let mut query = RustDistinctValuesQuery::new();
            if let Some(f) = filter_json {
                query = query.filter(f);
            }
            if let Some(br) = bypass_ripple {
                query = query.bypass_ripple(br);
            }
            if let Some(bc) = bypass_cache {
                query = query.bypass_cache(bc);
            }

            let resp = client
                .distinct_values(&collection, &field, query)
                .await
                .map_err(|e| map_client_err("distinct_values failed", e))?;

            Python::attach(|py| {
                let resp_json = serde_json::to_value(&resp).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize response: {}", e))
                })?;
                json_to_pydict(py, &resp_json)
            })
        })
    }

    /// Stateless raw LLM completion — no session, no history, no RAG.
    ///
    /// Sends a system prompt and user message directly to the LLM via ekoDB
    /// and returns the raw text response. Returns a dict: { content: "..." }
    ///
    /// Args:
    ///     system_prompt: System prompt passed verbatim to the LLM
    ///     message: User message passed verbatim to the LLM
    ///     provider: Optional LLM provider override
    ///     model: Optional model name override
    ///     max_tokens: Optional max tokens override
    #[pyo3(signature = (system_prompt, message, provider=None, model=None, max_tokens=None))]
    fn raw_completion<'py>(
        &self,
        py: Python<'py>,
        system_prompt: String,
        message: String,
        provider: Option<String>,
        model: Option<String>,
        max_tokens: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let request = RustRawCompletionRequest {
                system_prompt,
                message,
                provider,
                model,
                max_tokens,
            };

            let resp = client
                .raw_completion(request)
                .await
                .map_err(|e| map_client_err("raw_completion failed", e))?;

            Python::attach(|py| {
                let resp_json = serde_json::to_value(&resp).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize response: {}", e))
                })?;
                json_to_pydict(py, &resp_json)
            })
        })
    }

    /// Stateless raw LLM completion via SSE streaming.
    ///
    /// Same as raw_completion() but uses Server-Sent Events to keep the
    /// connection alive. Preferred for deployed instances where reverse proxies
    /// may kill idle HTTP connections before the LLM responds.
    ///
    /// Args:
    ///     system_prompt: System instructions for the LLM
    ///     message: User message to send
    ///     provider: LLM provider (optional, uses server default)
    ///     model: Model name (optional, uses server default)
    ///     max_tokens: Maximum tokens in response (optional)
    ///
    /// Returns:
    ///     dict with "content" key containing the LLM response text
    #[pyo3(signature = (system_prompt, message, provider=None, model=None, max_tokens=None))]
    fn raw_completion_stream<'py>(
        &self,
        py: Python<'py>,
        system_prompt: String,
        message: String,
        provider: Option<String>,
        model: Option<String>,
        max_tokens: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let request = RustRawCompletionRequest {
                system_prompt,
                message,
                provider,
                model,
                max_tokens,
            };

            let resp = client
                .raw_completion_stream(request)
                .await
                .map_err(|e| map_client_err("raw_completion_stream failed", e))?;

            Python::attach(|py| {
                let resp_json = serde_json::to_value(&resp).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize response: {}", e))
                })?;
                json_to_pydict(py, &resp_json)
            })
        })
    }

    /// Stateless raw LLM completion via SSE with per-token progress callback.
    ///
    /// Identical to `raw_completion_stream` but invokes `on_token` for each
    /// token received, enabling real-time progress display.
    ///
    /// Args:
    ///     system_prompt: System prompt
    ///     message: User message
    ///     on_token: Callable invoked with each token string
    ///     provider: Optional provider name
    ///     model: Optional model name
    ///     max_tokens: Optional max tokens
    #[pyo3(signature = (system_prompt, message, on_token, provider=None, model=None, max_tokens=None))]
    fn raw_completion_stream_with_progress<'py>(
        &self,
        py: Python<'py>,
        system_prompt: String,
        message: String,
        on_token: Py<PyAny>,
        provider: Option<String>,
        model: Option<String>,
        max_tokens: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let request = RustRawCompletionRequest {
                system_prompt,
                message,
                provider,
                model,
                max_tokens,
            };

            let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(64);

            let handle = tokio::spawn(async move {
                client
                    .raw_completion_stream_with_progress(request, tx)
                    .await
            });

            // Forward tokens to the Python callback
            while let Some(token) = rx.recv().await {
                Python::attach(|py| {
                    let _ = on_token.call1(py, (token,));
                });
            }

            let resp = handle
                .await
                .map_err(|e| PyRuntimeError::new_err(format!("Task join failed: {}", e)))?
                .map_err(|e| map_client_err("raw_completion_stream_with_progress failed", e))?;

            Python::attach(|py| {
                let resp_json = serde_json::to_value(&resp).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize response: {}", e))
                })?;
                json_to_pydict(py, &resp_json)
            })
        })
    }

    /// Text-only search (full-text search helper)
    ///
    /// Args:
    ///     collection: Collection name
    ///     query_text: Search query text
    ///     limit: Maximum number of results
    fn text_search<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        query_text: String,
        limit: usize,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let results = client
                .text_search(&collection, &query_text, limit)
                .await
                .map_err(|e| map_client_err("Text search failed", e))?;

            Python::attach(|py| {
                let results_json = serde_json::to_value(&results).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize results: {}", e))
                })?;
                json_to_pydict(py, &results_json)
            })
        })
    }

    /// Hybrid search (combines text + vector search)
    ///
    /// Args:
    ///     collection: Collection name
    ///     query_text: Search query text
    ///     query_vector: List of floats representing the query embedding
    ///     limit: Maximum number of results
    fn hybrid_search<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        query_text: String,
        query_vector: Vec<f64>,
        limit: usize,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let results = client
                .hybrid_search(&collection, &query_text, query_vector, limit)
                .await
                .map_err(|e| map_client_err("Hybrid search failed", e))?;

            Python::attach(|py| {
                let results_json = serde_json::to_value(&results).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize results: {}", e))
                })?;
                json_to_pydict(py, &results_json)
            })
        })
    }

    /// Find all records in a collection (with limit)
    ///
    /// Args:
    ///     collection: Collection name
    ///     limit: Maximum number of records to return
    fn find_all<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        limit: usize,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let results = client
                .find_all(&collection, limit)
                .await
                .map_err(|e| map_client_err("Find all failed", e))?;

            Python::attach(|py| {
                let results_json = serde_json::to_value(&results).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize results: {}", e))
                })?;
                json_to_pydict(py, &results_json)
            })
        })
    }

    /// Generate embeddings for text using AI
    ///
    /// Args:
    ///     text: The text to generate embeddings for
    ///     model: The embedding model to use (e.g., "text-embedding-3-small")
    fn embed<'py>(
        &self,
        py: Python<'py>,
        text: String,
        model: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let embedding = client
                .embed(&text, &model)
                .await
                .map_err(|e| map_client_err("Embed failed", e))?;

            Python::attach(|py| {
                let list = PyList::new(py, &embedding)?;
                Ok(list.into())
            })
        })
    }

    /// Generate embeddings for multiple texts in a single batch request
    ///
    /// Args:
    ///     texts: List of texts to generate embeddings for
    ///     model: The embedding model to use (e.g., "text-embedding-3-small")
    fn embed_batch<'py>(
        &self,
        py: Python<'py>,
        texts: Vec<String>,
        model: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let embeddings = client
                .embed_batch(texts, &model)
                .await
                .map_err(|e| map_client_err("Embed batch failed", e))?;

            Python::attach(|py| {
                let outer = PyList::empty(py);
                for embedding in &embeddings {
                    let inner = PyList::new(py, embedding)?;
                    outer.append(inner)?;
                }
                Ok(outer.into())
            })
        })
    }

    /// Set a key-value pair
    ///
    /// Args:
    ///     key: The key
    ///     value: The value as a dict
    ///     ttl: Optional TTL duration (e.g., "30s", "5m", "1h")
    #[pyo3(signature = (key, value, ttl=None))]
    fn kv_set<'py>(
        &self,
        py: Python<'py>,
        key: String,
        value: &Bound<'py, PyDict>,
        ttl: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        // Convert Python dict to JSON value
        let json_str = serde_json::to_string(&dict_to_json(value)?)
            .map_err(|e| PyRuntimeError::new_err(format!("JSON error: {}", e)))?;
        let json_value: serde_json::Value = serde_json::from_str(&json_str)
            .map_err(|e| PyRuntimeError::new_err(format!("JSON parse error: {}", e)))?;

        future_into_py(py, async move {
            client
                .kv_set(&key, json_value, ttl.as_deref())
                .await
                .map_err(|e| map_client_err("KV set failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Get a value by key
    fn kv_get<'py>(&self, py: Python<'py>, key: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let result = client
                .kv_get(&key)
                .await
                .map_err(|e| map_client_err("KV get failed", e))?;

            Python::attach(|py| {
                match result {
                    Some(value) => {
                        // Convert JSON value to Python dict
                        let json_str = serde_json::to_string(&value)
                            .map_err(|e| PyRuntimeError::new_err(format!("JSON error: {}", e)))?;
                        let dict = PyDict::new(py);
                        // Parse and set as string for now
                        dict.set_item("value", json_str)?;
                        Ok(dict.into())
                    }
                    None => Ok(py.None()),
                }
            })
        })
    }

    /// Delete a key
    fn kv_delete<'py>(&self, py: Python<'py>, key: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .kv_delete(&key)
                .await
                .map_err(|e| map_client_err("KV delete failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Clear the entire KV store (all keys in the namespace).
    fn kv_clear<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .kv_clear()
                .await
                .map_err(|e| map_client_err("KV clear failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Batch get multiple keys
    ///
    /// Args:
    ///     keys: List of keys to retrieve
    ///
    /// Returns:
    ///     List of records corresponding to the keys
    fn kv_batch_get<'py>(&self, py: Python<'py>, keys: Vec<String>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let results = client
                .kv_batch_get(keys)
                .await
                .map_err(|e| map_client_err("KV batch get failed", e))?;

            Python::attach(|py| {
                let list = PyList::empty(py);
                for record in results {
                    list.append(record_to_dict(py, &record)?)?;
                }
                Ok(list.into())
            })
        })
    }

    /// Batch set multiple key-value pairs.
    /// Note: TTL from the first entry with a valid TTL is applied to all entries (server limitation).
    ///
    /// Args:
    ///     entries: List of dicts with 'key', 'value', and optional 'ttl' fields
    ///              (ttl from first entry applies to all)
    ///
    /// Returns:
    ///     List of tuples [(key, was_set), ...]
    fn kv_batch_set<'py>(
        &self,
        py: Python<'py>,
        entries: Vec<Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        let mut keys = Vec::new();
        let mut values = Vec::new();
        let mut ttl = None;

        for entry in entries {
            let key: String = entry
                .get_item("key")?
                .ok_or_else(|| PyValueError::new_err("Entry missing 'key' field"))?
                .extract()?;
            let value_bound = entry
                .get_item("value")?
                .ok_or_else(|| PyValueError::new_err("Entry missing 'value' field"))?;

            // Convert value to Record
            let value_dict = value_bound
                .cast::<PyDict>()
                .map_err(|_| PyValueError::new_err("Entry 'value' must be a dict"))?;

            keys.push(key);
            values.push(dict_to_record(value_dict)?);

            // Server applies a single TTL to all entries - use first entry's TTL if provided
            if ttl.is_none() {
                if let Ok(Some(ttl_val)) = entry.get_item("ttl") {
                    ttl = Some(ttl_val.extract::<i64>()?);
                }
            }
        }

        future_into_py::<_, Py<PyAny>>(py, async move {
            let results = client
                .kv_batch_set(keys.clone(), values, ttl)
                .await
                .map_err(|e| map_client_err("KV batch set failed", e))?;

            Python::attach(|py| {
                let list = PyList::empty(py);
                for (key, was_set) in results {
                    let py_key = PyString::new(py, &key);
                    let py_bool = PyBool::new(py, was_set);
                    let tuple = PyTuple::new(py, &[py_key.as_any(), py_bool.as_any()])?;
                    list.append(tuple)?;
                }
                Ok(list.into())
            })
        })
    }

    /// Batch delete multiple keys
    ///
    /// Args:
    ///     keys: List of keys to delete
    ///
    /// Returns:
    ///     List of tuples [(key, was_deleted), ...]
    fn kv_batch_delete<'py>(
        &self,
        py: Python<'py>,
        keys: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let results = client
                .kv_batch_delete(keys.clone())
                .await
                .map_err(|e| map_client_err("KV batch delete failed", e))?;

            Python::attach(|py| {
                let list = PyList::empty(py);
                for (key, was_deleted) in results {
                    let py_key = PyString::new(py, &key);
                    let py_bool = PyBool::new(py, was_deleted);
                    let tuple = PyTuple::new(py, &[py_key.as_any(), py_bool.as_any()])?;
                    list.append(tuple)?;
                }
                Ok(list.into())
            })
        })
    }

    /// Check if a key exists
    fn kv_exists<'py>(&self, py: Python<'py>, key: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let exists = client
                .kv_exists(&key)
                .await
                .map_err(|e| map_client_err("KV exists failed", e))?;

            Python::attach(|py| Ok(PyBool::new(py, exists).as_borrowed().to_owned().into()))
        })
    }

    /// Query/find KV entries with pattern matching
    #[pyo3(signature = (pattern=None, include_expired=false))]
    fn kv_find<'py>(
        &self,
        py: Python<'py>,
        pattern: Option<String>,
        include_expired: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let result = client
                .kv_find(pattern.as_deref(), include_expired)
                .await
                .map_err(|e| map_client_err("KV find failed", e))?;

            Python::attach(|py| {
                let list = PyList::empty(py);
                for item in result {
                    let py_value = json_to_pydict(py, &item)?;
                    list.append(py_value)?;
                }
                Ok(list.into())
            })
        })
    }

    /// Query KV store with pattern (alias for kv_find)
    #[pyo3(signature = (pattern=None, include_expired=false))]
    fn kv_query<'py>(
        &self,
        py: Python<'py>,
        pattern: Option<String>,
        include_expired: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.kv_find(py, pattern, include_expired)
    }

    // ========== Transaction Methods ==========

    /// Begin a new transaction
    #[pyo3(signature = (isolation_level=None))]
    fn begin_transaction<'py>(
        &self,
        py: Python<'py>,
        isolation_level: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .begin_transaction(isolation_level.as_deref())
                .await
                .map_err(|e| map_client_err("Begin transaction failed", e))?;

            Ok(result)
        })
    }

    /// Get transaction status
    fn get_transaction_status<'py>(
        &self,
        py: Python<'py>,
        transaction_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let result = client
                .get_transaction_status(&transaction_id)
                .await
                .map_err(|e| map_client_err("Get transaction status failed", e))?;

            Python::attach(|py| {
                let dict = PyDict::new(py);
                if let Some(state) = result.get("state").and_then(|v| v.as_str()) {
                    dict.set_item("state", state)?;
                }
                if let Some(count) = result.get("operations_count").and_then(|v| v.as_i64()) {
                    dict.set_item("operations_count", count)?;
                }
                Ok(dict.into_any().unbind())
            })
        })
    }

    /// Commit a transaction
    fn commit_transaction<'py>(
        &self,
        py: Python<'py>,
        transaction_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .commit_transaction(&transaction_id)
                .await
                .map_err(|e| map_client_err("Commit transaction failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Rollback a transaction
    fn rollback_transaction<'py>(
        &self,
        py: Python<'py>,
        transaction_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .rollback_transaction(&transaction_id)
                .await
                .map_err(|e| map_client_err("Rollback transaction failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Create a savepoint within a transaction. A later rollback_to_savepoint
    /// discards everything staged after it.
    fn create_savepoint<'py>(
        &self,
        py: Python<'py>,
        transaction_id: String,
        name: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            client
                .create_savepoint(&transaction_id, &name)
                .await
                .map_err(|e| map_client_err("Create savepoint failed", e))?;
            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Roll a transaction back to a savepoint, discarding writes staged after it.
    fn rollback_to_savepoint<'py>(
        &self,
        py: Python<'py>,
        transaction_id: String,
        name: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            client
                .rollback_to_savepoint(&transaction_id, &name)
                .await
                .map_err(|e| map_client_err("Rollback to savepoint failed", e))?;
            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Release (forget) a savepoint. Staged work is unaffected.
    fn release_savepoint<'py>(
        &self,
        py: Python<'py>,
        transaction_id: String,
        name: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            client
                .release_savepoint(&transaction_id, &name)
                .await
                .map_err(|e| map_client_err("Release savepoint failed", e))?;
            Python::attach(|py| Ok(py.None()))
        })
    }

    // ========== Chat Methods ==========

    // Note: The chat() method has been removed. Use create_chat_session() and chat_message() instead.

    /// Execute a tool via ekoDB's server-side tool pipeline.
    ///
    /// Calls POST /api/chat/tools/execute which goes through the same
    /// execute_tool function as the LLM tool-calling loop — with all
    /// collection filtering, permission enforcement, and internal collection
    /// blocking. No LLM round-trip.
    ///
    /// Returns the tool result dict if executed, None if the server doesn't
    /// support the endpoint (older ekoDB versions).
    #[pyo3(signature = (tool_name, params, chat_id=None))]
    fn execute_tool<'py>(
        &self,
        py: Python<'py>,
        tool_name: String,
        params: Bound<'py, PyDict>,
        chat_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let params_json = dict_to_json(&params)?;

        future_into_py::<_, Py<PyAny>>(py, async move {
            match client
                .execute_tool(&tool_name, &params_json, chat_id.as_deref())
                .await
            {
                Some(Ok(result)) => Python::attach(|py| json_to_pydict(py, &result)),
                Some(Err(e)) => Err(PyRuntimeError::new_err(e.to_string())),
                None => Python::attach(|py| Ok(py.None().into())),
            }
        })
    }

    /// Create a new chat session
    #[pyo3(signature = (collections, llm_provider, llm_model=None, system_prompt=None, max_context_messages=None, bypass_ripple=None, max_tokens=None, temperature=None, agent_id=None))]
    fn create_chat_session<'py>(
        &self,
        py: Python<'py>,
        collections: Vec<(String, Vec<String>)>,
        llm_provider: String,
        llm_model: Option<String>,
        system_prompt: Option<String>,
        max_context_messages: Option<usize>,
        bypass_ripple: Option<bool>,
        max_tokens: Option<i32>,
        temperature: Option<f32>,
        agent_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let collection_configs: Vec<CollectionConfig> = collections
                .into_iter()
                .map(|(name, fields)| CollectionConfig {
                    collection_name: name,
                    // Carry the caller's per-collection field list through.
                    // This used to discard it (`_fields` + `vec![]`), so
                    // field-scoped retrieval silently never ran while the API
                    // still accepted the argument.
                    fields: fields
                        .into_iter()
                        .map(|field| FieldSearchOptions {
                            field,
                            search_options: None,
                        })
                        .collect(),
                    search_options: None,
                })
                .collect();

            let request = CreateChatSessionRequest {
                collections: collection_configs,
                llm_provider,
                llm_model,
                system_prompt,
                agent_id,
                bypass_ripple,
                parent_id: None,
                branch_point_idx: None,
                max_context_messages,
                max_tokens,
                temperature,
                tool_config: None,
            };

            let result = client
                .create_chat_session(request)
                .await
                .map_err(|e| map_client_err("Create session failed", e))?;

            Python::attach(|py| chat_response_to_dict(py, &result))
        })
    }

    /// Submit a client tool result for an in-flight SSE chat stream.
    #[pyo3(signature = (chat_id, call_id, success, result=None, error=None))]
    fn submit_chat_tool_result<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        call_id: String,
        success: bool,
        result: Option<Bound<'py, PyAny>>,
        error: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let result_json = result.map(|v| py_to_json(&v)).transpose()?;

        future_into_py(py, async move {
            client
                .submit_chat_tool_result(&chat_id, &call_id, success, result_json, error)
                .await
                .map_err(|e| map_client_err("Submit tool result failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Submit a client tool keepalive for an in-flight SSE chat stream.
    ///
    /// This is a liveness ping, NOT a result: it resets the server's
    /// per-tool wait deadline so a long-running client tool isn't timed
    /// out before it can submit its result.
    #[pyo3(signature = (chat_id, call_id))]
    fn submit_chat_tool_keepalive<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        call_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .submit_chat_tool_keepalive(&chat_id, &call_id)
                .await
                .map_err(|e| map_client_err("Submit tool keepalive failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Send a message in an existing chat session.
    ///
    /// `attachments` (optional) is a list of dicts of the shape
    /// `{"mime_type": "image/png", "data": "<base64>"}`, mirroring the
    /// `Attachment` struct on the Rust side. Under ~20 MB stays inline;
    /// larger files are routed through the provider's File API on the
    /// server side.
    #[pyo3(signature = (chat_id, message, bypass_ripple=None, max_iterations=None, attachments=None))]
    fn chat_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        message: String,
        bypass_ripple: Option<bool>,
        max_iterations: Option<u32>,
        attachments: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let attachments = py_to_attachments(attachments.as_ref())?;

        future_into_py(py, async move {
            let request = ChatMessageRequest {
                message,
                bypass_ripple,
                max_iterations,
                tool_config: None,
                llm_model: None,
                client_tools: None,
                confirm_tools: None,
                exclude_tools: None,
                attachments,
            };

            let result = client
                .chat_message(&chat_id, request)
                .await
                .map_err(|e| map_client_err("Chat message failed", e))?;

            Python::attach(|py| chat_response_to_dict(py, &result))
        })
    }

    /// Stream a chat message via SSE (Server-Sent Events).
    /// Returns a ChatStreamReceiver for receiving events incrementally.
    ///
    /// `attachments` accepts the same shape as `chat_message`.
    #[pyo3(signature = (chat_id, message, bypass_ripple=None, max_iterations=None, attachments=None))]
    fn chat_message_stream<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        message: String,
        bypass_ripple: Option<bool>,
        max_iterations: Option<u32>,
        attachments: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let attachments = py_to_attachments(attachments.as_ref())?;

        future_into_py::<_, Py<PyAny>>(py, async move {
            let request = ChatMessageRequest {
                message,
                bypass_ripple,
                max_iterations,
                tool_config: None,
                llm_model: None,
                client_tools: None,
                confirm_tools: None,
                exclude_tools: None,
                attachments,
            };

            let rx = client
                .chat_message_stream(&chat_id, request)
                .await
                .map_err(|e| map_client_err("Chat message stream failed", e))?;

            Python::attach(|py| {
                let receiver = ChatStreamReceiver {
                    inner: std::sync::Arc::new(tokio::sync::Mutex::new(rx)),
                };
                Ok(Py::new(py, receiver)?.into())
            })
        })
    }

    /// List all chat sessions
    #[pyo3(signature = (limit=None, skip=None, sort=None))]
    fn list_chat_sessions<'py>(
        &self,
        py: Python<'py>,
        limit: Option<usize>,
        skip: Option<usize>,
        sort: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let query = ListSessionsQuery { limit, skip, sort };

            let result = client
                .list_chat_sessions(query)
                .await
                .map_err(|e| map_client_err("List sessions failed", e))?;

            Python::attach(|py| list_sessions_response_to_dict(py, &result))
        })
    }

    /// Get messages from a chat session
    #[pyo3(signature = (chat_id, limit=None, skip=None, sort=None))]
    fn get_chat_session_messages<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        limit: Option<usize>,
        skip: Option<usize>,
        sort: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let query = GetMessagesQuery { limit, skip, sort };

            let result = client
                .get_chat_session_messages(&chat_id, query)
                .await
                .map_err(|e| map_client_err("Get messages failed", e))?;

            Python::attach(|py| get_messages_response_to_dict(py, &result))
        })
    }

    /// Get a chat session by ID
    fn get_chat_session<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let result = client
                .get_chat_session(&chat_id)
                .await
                .map_err(|e| map_client_err("Get session failed", e))?;

            Python::attach(|py| {
                let dict = PyDict::new(py);
                dict.set_item("session", record_to_dict(py, &result.session)?)?;
                dict.set_item("message_count", result.message_count)?;
                Ok(dict.into())
            })
        })
    }

    /// Update a chat session
    #[pyo3(signature = (chat_id, system_prompt=None, llm_model=None, title=None, max_context_messages=None, bypass_ripple=None))]
    fn update_chat_session<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        system_prompt: Option<String>,
        llm_model: Option<String>,
        title: Option<String>,
        max_context_messages: Option<usize>,
        bypass_ripple: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let request = UpdateSessionRequest {
                system_prompt,
                llm_model,
                collections: None,
                max_context_messages,
                bypass_ripple,
                title,
                memory: None,
            };

            let result = client
                .update_chat_session(&chat_id, request)
                .await
                .map_err(|e| map_client_err("Update session failed", e))?;

            Python::attach(|py| {
                let dict = PyDict::new(py);
                dict.set_item("session", record_to_dict(py, &result.session)?)?;
                dict.set_item("message_count", result.message_count)?;
                Ok(dict.into())
            })
        })
    }

    /// Branch a chat session, optionally bounding completion tokens.
    #[pyo3(signature = (parent_id, branch_point_idx, collections, llm_provider, llm_model=None, max_tokens=None))]
    fn branch_chat_session<'py>(
        &self,
        py: Python<'py>,
        parent_id: String,
        branch_point_idx: usize,
        collections: Vec<(String, Vec<String>)>,
        llm_provider: String,
        llm_model: Option<String>,
        max_tokens: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let collection_configs: Vec<CollectionConfig> = collections
                .into_iter()
                .map(|(name, fields)| CollectionConfig {
                    collection_name: name,
                    // Carry the caller's per-collection field list through.
                    // This used to discard it (`_fields` + `vec![]`), so
                    // field-scoped retrieval silently never ran while the API
                    // still accepted the argument.
                    fields: fields
                        .into_iter()
                        .map(|field| FieldSearchOptions {
                            field,
                            search_options: None,
                        })
                        .collect(),
                    search_options: None,
                })
                .collect();

            let request = CreateChatSessionRequest {
                collections: collection_configs,
                llm_provider,
                llm_model,
                system_prompt: None,
                agent_id: None,
                bypass_ripple: None,
                parent_id: Some(parent_id),
                branch_point_idx: Some(branch_point_idx),
                max_context_messages: None,
                max_tokens,
                temperature: None,
                tool_config: None,
            };

            let result = client
                .branch_chat_session(request)
                .await
                .map_err(|e| map_client_err("Branch session failed", e))?;

            Python::attach(|py| chat_response_to_dict(py, &result))
        })
    }

    /// Delete a chat session
    fn delete_chat_session<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .delete_chat_session(&chat_id)
                .await
                .map_err(|e| map_client_err("Delete session failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Regenerate an AI response message
    fn regenerate_chat_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        message_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let result = client
                .regenerate_chat_message(&chat_id, &message_id)
                .await
                .map_err(|e| map_client_err("Regenerate message failed", e))?;

            Python::attach(|py| chat_response_to_dict(py, &result))
        })
    }

    /// Update a specific message
    fn update_chat_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        message_id: String,
        content: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let request = ekodb_client::UpdateMessageRequest { content };

            client
                .update_chat_message(&chat_id, &message_id, request)
                .await
                .map_err(|e| map_client_err("Update message failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Delete a specific message
    fn delete_chat_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        message_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .delete_chat_message(&chat_id, &message_id)
                .await
                .map_err(|e| map_client_err("Delete message failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Toggle the "forgotten" status of a message
    fn toggle_forgotten_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        message_id: String,
        forgotten: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let request = ekodb_client::ToggleForgottenRequest { forgotten };

            client
                .toggle_forgotten_message(&chat_id, &message_id, request)
                .await
                .map_err(|e| map_client_err("Toggle forgotten failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Compact a chat session's history on demand.
    ///
    /// Folds older messages into a single summary message and marks the
    /// originals "forgotten" so they stop being replayed, reclaiming
    /// context-window budget while keeping a faithful summary in the prompt.
    ///
    /// Args:
    ///     chat_id: The chat session ID
    ///     keep_recent: How many most-recent messages to keep verbatim.
    ///         None uses the session's max_context_messages (or 50).
    ///         0 compacts the entire history.
    ///
    /// Returns:
    ///     A dict with keys: folded (int), kept_recent (int),
    ///     summary_chars (int), summary_message_id (str | None),
    ///     already_compact (bool).
    #[pyo3(signature = (chat_id, keep_recent=None))]
    fn compact_chat<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        keep_recent: Option<usize>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let result = client
                .compact_chat(&chat_id, keep_recent)
                .await
                .map_err(|e| map_client_err("Compact chat failed", e))?;

            Python::attach(|py| {
                let dict = PyDict::new(py);
                dict.set_item("folded", result.folded)?;
                dict.set_item("kept_recent", result.kept_recent)?;
                dict.set_item("summary_chars", result.summary_chars)?;
                dict.set_item("summary_message_id", result.summary_message_id)?;
                dict.set_item("already_compact", result.already_compact)?;
                Ok(dict.into())
            })
        })
    }

    /// Merge multiple chat sessions into one
    #[pyo3(signature = (source_chat_ids, target_chat_id, merge_strategy, bypass_ripple=None))]
    fn merge_chat_sessions<'py>(
        &self,
        py: Python<'py>,
        source_chat_ids: Vec<String>,
        target_chat_id: String,
        merge_strategy: String,
        bypass_ripple: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            use ekodb_client::MergeStrategy;

            let strategy = match merge_strategy.as_str() {
                "Chronological" => MergeStrategy::Chronological,
                "Summarized" => MergeStrategy::Summarized,
                "LatestOnly" => MergeStrategy::LatestOnly,
                "Interleaved" => MergeStrategy::Interleaved,
                _ => return Err(PyRuntimeError::new_err(format!("Invalid merge strategy: {}. Valid options: Chronological, Summarized, LatestOnly, Interleaved", merge_strategy))),
            };

            let request = ekodb_client::MergeSessionsRequest {
                source_chat_ids: source_chat_ids,
                target_chat_id: target_chat_id,
                merge_strategy: strategy,
                bypass_ripple,
            };

            let result = client
                .merge_chat_sessions(request)
                .await
                .map_err(|e| map_client_err("Merge sessions failed", e))?;

            Python::attach(|py| {
                let dict = PyDict::new(py);
                dict.set_item("session", record_to_dict(py, &result.session)?)?;
                dict.set_item("message_count", result.message_count)?;
                Ok(dict.into())
            })
        })
    }

    // ========================================================================
    // SCRIPTS API
    // ========================================================================

    /// Save a new script definition
    ///
    /// Args:
    ///     function: Function definition as a dict
    ///
    /// Returns:
    ///     Function ID string
    fn save_function<'py>(
        &self,
        py: Python<'py>,
        script: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        check_run_as(script)?;
        let client = self.inner.clone();
        let script_json = serde_json::to_string(&pydict_to_json(py, script)?)
            .map_err(|e| PyValueError::new_err(format!("Invalid script definition: {}", e)))?;

        future_into_py::<_, Py<PyAny>>(py, async move {
            let script: RustUserFunction = serde_json::from_str(&script_json)
                .map_err(|e| PyRuntimeError::new_err(format!("Failed to parse script: {}", e)))?;

            let id = client
                .save_function(script)
                .await
                .map_err(|e| map_client_err("Save script failed", e))?;

            Python::attach(|py| Ok(PyString::new(py, &id).into()))
        })
    }

    /// Get a script by ID
    ///
    /// Args:
    ///     id: Function ID
    ///
    /// Returns:
    ///     Function definition as a dict
    fn get_function<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let script = client
                .get_function(&id)
                .await
                .map_err(|e| map_client_err("Get script failed", e))?;

            let json = serde_json::to_value(&script)
                .map_err(|e| PyRuntimeError::new_err(format!("Serialization failed: {}", e)))?;

            Python::attach(|py| json_to_pydict(py, &json))
        })
    }

    /// List all scripts, optionally filtered by tags
    ///
    /// Args:
    ///     tags: Optional list of tags to filter by
    ///
    /// Returns:
    ///     List of script definitions
    fn list_functions<'py>(
        &self,
        py: Python<'py>,
        tags: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let scripts = client
                .list_functions(tags)
                .await
                .map_err(|e| map_client_err("List scripts failed", e))?;

            let json = serde_json::to_value(&scripts)
                .map_err(|e| PyRuntimeError::new_err(format!("Serialization failed: {}", e)))?;

            Python::attach(|py| json_to_pydict(py, &json))
        })
    }

    /// Update an existing script
    ///
    /// Args:
    ///     id: Function ID
    ///     script: Updated script definition as a dict
    fn update_function<'py>(
        &self,
        py: Python<'py>,
        script_id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        check_run_as(data)?;
        let client = self.inner.clone();
        let script_json = serde_json::to_string(&pydict_to_json(py, data)?)
            .map_err(|e| PyValueError::new_err(format!("Invalid script definition: {}", e)))?;

        future_into_py(py, async move {
            let script: RustUserFunction = serde_json::from_str(&script_json)
                .map_err(|e| PyRuntimeError::new_err(format!("Failed to parse script: {}", e)))?;

            client
                .update_function(&script_id, script)
                .await
                .map_err(|e| map_client_err("Update script failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Delete a script by ID
    ///
    /// Args:
    ///     id: Function ID
    fn delete_function<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .delete_function(&id)
                .await
                .map_err(|e| map_client_err("Delete script failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Call a saved script by ID or label
    ///
    /// Args:
    ///     script_id_or_label: Function ID or label name
    ///     params: Optional parameters as a dict
    ///
    /// Returns:
    ///     Function execution result with records and metadata
    #[pyo3(signature = (script_id_or_label, params=None))]
    fn call_function<'py>(
        &self,
        py: Python<'py>,
        script_id_or_label: String,
        params: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let params_map = if let Some(p) = params {
            Some(pydict_to_fieldtype_map(py, p)?)
        } else {
            None
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            let result = client
                .call_function(&script_id_or_label, params_map)
                .await
                .map_err(|e| map_client_err("Call script failed", e))?;

            Python::attach(|py| {
                let dict = PyDict::new(py);

                // Convert records
                let records_list = PyList::empty(py);
                for record in &result.records {
                    // Convert Record to serde_json::Value first
                    let record_value = serde_json::to_value(record).unwrap();
                    records_list.append(json_to_pydict(py, &record_value)?)?;
                }
                dict.set_item("records", records_list)?;

                // Convert stats (not metadata)
                let stats = json_to_pydict(py, &serde_json::to_value(&result.stats).unwrap())?;
                dict.set_item("stats", stats)?;

                Ok(dict.into())
            })
        })
    }

    // ========================================================================
    // CHAT MODELS API
    // ========================================================================

    /// Get all available chat models from all providers
    ///
    /// Returns:
    ///     Dict with provider names as keys and lists of model names as values
    /// Get all built-in server-side chat tool definitions.
    ///
    /// Returns a list of dicts with name, description, and parameters fields.
    /// Used by planning agents to discover available tools dynamically.
    fn get_chat_tools<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let tools = client
                .get_chat_tools()
                .await
                .map_err(|e| map_client_err("Get chat tools failed", e))?;

            Python::attach(|py| {
                let list = pyo3::types::PyList::empty(py);
                for tool in tools {
                    let json_str = serde_json::to_string(&tool)
                        .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
                    let obj: Py<PyAny> = py
                        .import("json")?
                        .call_method1("loads", (json_str,))?
                        .into();
                    list.append(obj)?;
                }
                Ok(list.into())
            })
        })
    }

    fn get_chat_models<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let models = client
                .get_chat_models()
                .await
                .map_err(|e| map_client_err("Get chat models failed", e))?;

            Python::attach(|py| {
                let dict = PyDict::new(py);
                dict.set_item("openai", models.openai)?;
                dict.set_item("anthropic", models.anthropic)?;
                dict.set_item("perplexity", models.perplexity)?;
                Ok(dict.into())
            })
        })
    }

    /// Get available models for a specific provider
    ///
    /// Args:
    ///     provider_name: Name of the provider (e.g., "openai", "anthropic")
    ///
    /// Returns:
    ///     List of model names for the specified provider
    fn get_chat_model<'py>(
        &self,
        py: Python<'py>,
        provider_name: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let models = client
                .get_chat_model(&provider_name)
                .await
                .map_err(|e| map_client_err("Get chat model failed", e))?;

            Python::attach(|py| {
                let list = PyList::new(py, &models)?;
                Ok(list.into())
            })
        })
    }

    /// Get a specific chat message by ID
    ///
    /// Args:
    ///     chat_id: Chat session ID
    ///     message_id: Message ID
    ///
    /// Returns:
    ///     Message record as a dict
    fn get_chat_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        message_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let message = client
                .get_chat_message(&chat_id, &message_id)
                .await
                .map_err(|e| map_client_err("Get chat message failed", e))?;

            Python::attach(|py| record_to_dict(py, &message))
        })
    }

    // ========================================================================
    // USER FUNCTIONS API
    // ========================================================================

    /// Save a new user function definition
    ///
    /// Args:
    ///     user_function: User function definition as a dict
    ///
    /// Returns:
    ///     User function ID string
    fn save_user_function<'py>(
        &self,
        py: Python<'py>,
        user_function: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        check_run_as(user_function)?;
        let client = self.inner.clone();
        let func_json =
            serde_json::to_string(&pydict_to_json(py, user_function)?).map_err(|e| {
                PyValueError::new_err(format!("Invalid user function definition: {}", e))
            })?;

        future_into_py::<_, Py<PyAny>>(py, async move {
            let user_func: RustUserFunction = serde_json::from_str(&func_json).map_err(|e| {
                PyRuntimeError::new_err(format!("Failed to parse user function: {}", e))
            })?;

            let id = client
                .save_user_function(user_func)
                .await
                .map_err(|e| map_client_err("Save user function failed", e))?;

            Python::attach(|py| Ok(PyString::new(py, &id).into()))
        })
    }

    /// Get a user function by label
    ///
    /// Args:
    ///     label: User function label (unique identifier)
    ///
    /// Returns:
    ///     User function definition as a dict
    fn get_user_function<'py>(
        &self,
        py: Python<'py>,
        label: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let user_func = client
                .get_user_function(&label)
                .await
                .map_err(|e| map_client_err("Get user function failed", e))?;

            let json = serde_json::to_value(&user_func)
                .map_err(|e| PyRuntimeError::new_err(format!("Serialization failed: {}", e)))?;

            Python::attach(|py| json_to_pydict(py, &json))
        })
    }

    /// List all user functions, optionally filtered by tags
    ///
    /// Args:
    ///     tags: Optional list of tags to filter by
    ///
    /// Returns:
    ///     List of user function definitions
    #[pyo3(signature = (tags=None))]
    fn list_user_functions<'py>(
        &self,
        py: Python<'py>,
        tags: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            let user_funcs = client
                .list_user_functions(tags)
                .await
                .map_err(|e| map_client_err("List user functions failed", e))?;

            let json = serde_json::to_value(&user_funcs)
                .map_err(|e| PyRuntimeError::new_err(format!("Serialization failed: {}", e)))?;

            Python::attach(|py| json_to_pydict(py, &json))
        })
    }

    /// Update an existing user function by label
    ///
    /// Args:
    ///     label: User function label (unique identifier)
    ///     user_function: Updated user function definition as a dict
    fn update_user_function<'py>(
        &self,
        py: Python<'py>,
        label: String,
        user_function: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        check_run_as(user_function)?;
        let client = self.inner.clone();
        let func_json =
            serde_json::to_string(&pydict_to_json(py, user_function)?).map_err(|e| {
                PyValueError::new_err(format!("Invalid user function definition: {}", e))
            })?;

        future_into_py(py, async move {
            let user_func: RustUserFunction = serde_json::from_str(&func_json).map_err(|e| {
                PyRuntimeError::new_err(format!("Failed to parse user function: {}", e))
            })?;

            client
                .update_user_function(&label, user_func)
                .await
                .map_err(|e| map_client_err("Update user function failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Delete a user function by label
    ///
    /// Args:
    ///     label: User function label (unique identifier)
    fn delete_user_function<'py>(
        &self,
        py: Python<'py>,
        label: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py(py, async move {
            client
                .delete_user_function(&label)
                .await
                .map_err(|e| map_client_err("Delete user function failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    // ========================================================================
    // COLLECTION UTILITIES
    // ========================================================================

    /// Check if a collection exists
    ///
    /// Args:
    ///     collection: Collection name
    ///
    /// Returns:
    ///     True if the collection exists, False otherwise
    fn collection_exists<'py>(
        &self,
        py: Python<'py>,
        collection: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let exists = client
                .collection_exists(&collection)
                .await
                .map_err(|e| map_client_err("Collection exists check failed", e))?;

            Python::attach(|py| Ok(PyBool::new(py, exists).as_borrowed().to_owned().into()))
        })
    }

    /// Count the documents in a collection exactly, optionally only those
    /// matching a filter.
    ///
    /// Sends `POST /api/count/{collection}`, so the server counts every match
    /// however many there are. Requires ekoDB server 0.84.0 or later; an older
    /// server raises `ApiError` with status 404.
    ///
    /// Args:
    ///     collection: Collection name
    ///     filter: Optional query expression dict, the same shape as the
    ///         `filter` of a `find` query (for example
    ///         `QueryBuilder.condition("status", "Eq", "active")`)
    ///
    /// Returns:
    ///     Number of matching documents
    #[pyo3(signature = (collection, filter=None))]
    fn count_documents<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        filter: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let filter_json = filter.map(dict_to_json).transpose()?;

        future_into_py::<_, Py<PyAny>>(py, async move {
            let count = match filter_json {
                Some(filter) => client.count_documents_where(&collection, filter).await,
                None => client.count_documents(&collection).await,
            }
            .map_err(|e| map_client_err("Count documents failed", e))?;

            Python::attach(|py| Ok(PyInt::new(py, count as i64).into()))
        })
    }

    /// Create a query index on a collection.
    ///
    /// `fields` with one name makes a single-field index; with several it makes a
    /// composite index over those fields, in order. `unique=True` refuses a write that
    /// repeats an existing combination of values, including one refused over data
    /// already stored. `sparse=True` leaves out records that lack a field.
    ///
    /// Requires a key with administrative rights on the server.
    ///
    /// Args:
    ///     collection: Collection to index
    ///     label: Name of the index
    ///     fields: Field names the index covers, in order
    ///     index_type: `"Hash"` (equality) or `"BTree"` (equality and range)
    ///     unique: Refuse duplicate combinations of values
    ///     sparse: Leave out records that lack one of the fields
    ///
    /// Returns:
    ///     The created index, as a dict (see `list_query_indexes`)
    ///
    /// Raises:
    ///     ApiError: The server refused the index. A 409 means the index already
    ///         exists, or stored records already share the values a unique index
    ///         would cover; the message names them.
    #[pyo3(signature = (collection, label, fields, index_type="Hash", unique=false, sparse=false))]
    fn create_query_index<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        label: String,
        fields: Vec<String>,
        index_type: &str,
        unique: bool,
        sparse: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let request = RustQueryIndexRequest {
            label,
            fields,
            index_type: parse_query_index_type(index_type)?,
            unique,
            sparse,
        };
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let index = client
                .create_query_index(&collection, &request)
                .await
                .map_err(|e| map_query_index_err("Create query index failed", e))?;

            Python::attach(|py| query_index_to_dict(py, &index))
        })
    }

    /// List the query indexes on a collection.
    ///
    /// Requires a key with administrative rights on the server.
    ///
    /// Returns:
    ///     A list of dicts with `label`, `collection`, `field` (None for a composite
    ///     index), `fields`, `index_type`, `unique` and `sparse`
    fn list_query_indexes<'py>(
        &self,
        py: Python<'py>,
        collection: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let indexes = client
                .list_query_indexes(&collection)
                .await
                .map_err(|e| map_client_err("List query indexes failed", e))?;

            Python::attach(|py| {
                let list = PyList::empty(py);
                for index in &indexes {
                    list.append(query_index_to_dict(py, index)?)?;
                }
                Ok(list.into())
            })
        })
    }

    /// Delete the query index covering `fields` on a collection.
    ///
    /// Pass the same field names, in the same order, that the index was created with.
    ///
    /// Requires a key with administrative rights on the server.
    fn delete_query_index<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        fields: Vec<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
            client
                .delete_query_index(&collection, &field_refs)
                .await
                .map_err(|e| map_query_index_err("Delete query index failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Subscribe to collection mutations via SSE (Server-Sent Events).
    /// Returns a receiver that yields mutation notification dicts.
    #[pyo3(signature = (collection, filter_field=None, filter_value=None))]
    fn subscribe_sse<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        filter_field: Option<String>,
        filter_value: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let rx = client
                .subscribe_sse(
                    &collection,
                    filter_field.as_deref(),
                    filter_value.as_deref(),
                )
                .await
                .map_err(|e| map_client_err("SSE subscribe failed", e))?;

            Python::attach(|py| Ok(Py::new(py, SubscriptionReceiver::new(rx))?.into()))
        })
    }

    /// Create a WebSocket connection
    fn websocket<'py>(&self, py: Python<'py>, ws_url: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let ws_client = client
                .websocket(&ws_url)
                .await
                .map_err(|e| map_client_err("WebSocket connection failed", e))?;

            // Share the client's schema cache with the WS so WS CRUD is
            // alias-aware and SchemaChanged events (delivered over WS)
            // invalidate the same cache. Harmless when the cache is disabled
            // (a no-op cache). Mirrors the other clients' set_schema_cache,
            // wired automatically here rather than exposing the opaque Arc.
            ws_client.set_schema_cache(client.schema_cache_arc()).await;

            Python::attach(|py| {
                // Return a WebSocketClient wrapper
                let ws_wrapper = WebSocketClient {
                    inner: Some(ws_client),
                };
                Ok(Py::new(py, ws_wrapper)?.into())
            })
        })
    }

    /// Refresh the authentication token (clears cache and fetches new JWT)
    fn refresh_token<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py::<_, Py<PyAny>>(py, async move {
            let token = client
                .refresh_token()
                .await
                .map_err(|e| map_client_err("Token refresh failed", e))?;
            Python::attach(|py| Ok(PyString::new(py, &token).into()))
        })
    }

    /// The cached authentication token, or None when there is none. It never
    /// contacts the server.
    ///
    /// The token is returned as cached, even when it is about to expire or has
    /// expired. There is none before the first exchange, after
    /// `clear_token_cache`, and after a failed `refresh_token`, which clears
    /// the cache before it asks and which a request also runs after a 401. A
    /// failed refresh of an expiring token leaves the old token cached.
    fn cached_token<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py::<_, Option<String>>(py, async move { Ok(client.cached_token().await) })
    }

    /// Clear the cached authentication token
    fn clear_token_cache<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py::<_, Py<PyAny>>(py, async move {
            client.clear_token_cache().await;
            Python::attach(|py| Ok(py.None()))
        })
    }

    // ── Goal CRUD ──────────────────────────────────────────────────────

    /// Create a new goal
    ///
    /// Args:
    ///     data: Goal definition as a dict
    ///
    /// Returns:
    ///     The created goal as a dict
    fn goal_create<'py>(
        &self,
        py: Python<'py>,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .goal_create(json_value)
                .await
                .map_err(|e| map_client_err("goal_create failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// List all goals
    ///
    /// Returns:
    ///     A dict containing the list of goals
    fn goal_list<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .goal_list()
                .await
                .map_err(|e| map_client_err("goal_list failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Get a goal by ID
    ///
    /// Args:
    ///     id: Goal ID
    ///
    /// Returns:
    ///     The goal as a dict
    fn goal_get<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .goal_get(&id)
                .await
                .map_err(|e| map_client_err("goal_get failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Update an existing goal
    ///
    /// Args:
    ///     id: Goal ID
    ///     data: Updated goal fields as a dict
    ///
    /// Returns:
    ///     The updated goal as a dict
    fn goal_update<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .goal_update(&id, json_value)
                .await
                .map_err(|e| map_client_err("goal_update failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Delete a goal by ID
    ///
    /// Args:
    ///     id: Goal ID
    fn goal_delete<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            client
                .goal_delete(&id)
                .await
                .map_err(|e| map_client_err("goal_delete failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Search goals by query string
    ///
    /// Args:
    ///     query: Search query
    ///
    /// Returns:
    ///     A dict containing matching goals
    fn goal_search<'py>(&self, py: Python<'py>, query: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .goal_search(&query)
                .await
                .map_err(|e| map_client_err("goal_search failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    // ── Goal Lifecycle ─────────────────────────────────────────────────

    /// Mark a goal as complete
    ///
    /// Args:
    ///     id: Goal ID
    ///     data: Completion data as a dict
    ///
    /// Returns:
    ///     The completed goal as a dict
    fn goal_complete<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .goal_complete(&id, json_value)
                .await
                .map_err(|e| map_client_err("goal_complete failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Approve a goal
    ///
    /// Args:
    ///     id: Goal ID
    ///
    /// Returns:
    ///     The approved goal as a dict
    fn goal_approve<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .goal_approve(&id)
                .await
                .map_err(|e| map_client_err("goal_approve failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Reject a goal
    ///
    /// Args:
    ///     id: Goal ID
    ///     data: Rejection reason/data as a dict
    ///
    /// Returns:
    ///     The rejected goal as a dict
    fn goal_reject<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .goal_reject(&id, json_value)
                .await
                .map_err(|e| map_client_err("goal_reject failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    // ── Goal Step Lifecycle ────────────────────────────────────────────

    /// Start a goal step
    ///
    /// Args:
    ///     id: Goal ID
    ///     step_index: Index of the step to start
    ///
    /// Returns:
    ///     The updated goal as a dict
    fn goal_step_start<'py>(
        &self,
        py: Python<'py>,
        id: String,
        step_index: usize,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .goal_step_start(&id, step_index)
                .await
                .map_err(|e| map_client_err("goal_step_start failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Complete a goal step
    ///
    /// Args:
    ///     id: Goal ID
    ///     step_index: Index of the step to complete
    ///     data: Step completion data as a dict
    ///
    /// Returns:
    ///     The updated goal as a dict
    fn goal_step_complete<'py>(
        &self,
        py: Python<'py>,
        id: String,
        step_index: usize,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .goal_step_complete(&id, step_index, json_value)
                .await
                .map_err(|e| map_client_err("goal_step_complete failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Fail a goal step
    ///
    /// Args:
    ///     id: Goal ID
    ///     step_index: Index of the step that failed
    ///     data: Failure data as a dict
    ///
    /// Returns:
    ///     The updated goal as a dict
    fn goal_step_fail<'py>(
        &self,
        py: Python<'py>,
        id: String,
        step_index: usize,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .goal_step_fail(&id, step_index, json_value)
                .await
                .map_err(|e| map_client_err("goal_step_fail failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    // ── Goal Template CRUD ──────────────────────────────────────────────

    /// Create a new goal template
    ///
    /// Args:
    ///     data: Goal template definition as a dict
    ///
    /// Returns:
    ///     The created goal template as a dict
    fn goal_template_create<'py>(
        &self,
        py: Python<'py>,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .goal_template_create(json_value)
                .await
                .map_err(|e| map_client_err("goal_template_create failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// List all goal templates
    ///
    /// Returns:
    ///     A dict containing the list of goal templates
    fn goal_template_list<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .goal_template_list()
                .await
                .map_err(|e| map_client_err("goal_template_list failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Get a goal template by ID
    ///
    /// Args:
    ///     id: Goal template ID
    ///
    /// Returns:
    ///     The goal template as a dict
    fn goal_template_get<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .goal_template_get(&id)
                .await
                .map_err(|e| map_client_err("goal_template_get failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Update an existing goal template
    ///
    /// Args:
    ///     id: Goal template ID
    ///     data: Updated goal template fields as a dict
    ///
    /// Returns:
    ///     The updated goal template as a dict
    fn goal_template_update<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .goal_template_update(&id, json_value)
                .await
                .map_err(|e| map_client_err("goal_template_update failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Delete a goal template by ID
    ///
    /// Args:
    ///     id: Goal template ID
    fn goal_template_delete<'py>(
        &self,
        py: Python<'py>,
        id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            client
                .goal_template_delete(&id)
                .await
                .map_err(|e| map_client_err("goal_template_delete failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    // ── Task CRUD ──────────────────────────────────────────────────────

    /// Create a new scheduled task
    ///
    /// Args:
    ///     data: Task definition as a dict
    ///
    /// Returns:
    ///     The created task as a dict
    fn task_create<'py>(
        &self,
        py: Python<'py>,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .task_create(json_value)
                .await
                .map_err(|e| map_client_err("task_create failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// List all scheduled tasks
    ///
    /// Returns:
    ///     A dict containing the list of tasks
    fn task_list<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .task_list()
                .await
                .map_err(|e| map_client_err("task_list failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Get a task by ID
    ///
    /// Args:
    ///     id: Task ID
    ///
    /// Returns:
    ///     The task as a dict
    fn task_get<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .task_get(&id)
                .await
                .map_err(|e| map_client_err("task_get failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Update an existing task
    ///
    /// Args:
    ///     id: Task ID
    ///     data: Updated task fields as a dict
    ///
    /// Returns:
    ///     The updated task as a dict
    fn task_update<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .task_update(&id, json_value)
                .await
                .map_err(|e| map_client_err("task_update failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Delete a task by ID
    ///
    /// Args:
    ///     id: Task ID
    fn task_delete<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            client
                .task_delete(&id)
                .await
                .map_err(|e| map_client_err("task_delete failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Get tasks that are due at the given time
    ///
    /// Args:
    ///     now: ISO 8601 timestamp string
    ///
    /// Returns:
    ///     A dict containing due tasks
    fn task_due<'py>(&self, py: Python<'py>, now: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .task_due(&now)
                .await
                .map_err(|e| map_client_err("task_due failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    // ── Task Lifecycle ─────────────────────────────────────────────────

    /// Start a task
    ///
    /// Args:
    ///     id: Task ID
    ///
    /// Returns:
    ///     The started task as a dict
    fn task_start<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .task_start(&id)
                .await
                .map_err(|e| map_client_err("task_start failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Mark a task as succeeded
    ///
    /// Args:
    ///     id: Task ID
    ///     data: Success data as a dict
    ///
    /// Returns:
    ///     The succeeded task as a dict
    fn task_succeed<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .task_succeed(&id, json_value)
                .await
                .map_err(|e| map_client_err("task_succeed failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Mark a task as failed
    ///
    /// Args:
    ///     id: Task ID
    ///     data: Failure data as a dict
    ///
    /// Returns:
    ///     The failed task as a dict
    fn task_fail<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .task_fail(&id, json_value)
                .await
                .map_err(|e| map_client_err("task_fail failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Pause a task
    ///
    /// Args:
    ///     id: Task ID
    ///
    /// Returns:
    ///     The paused task as a dict
    fn task_pause<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .task_pause(&id)
                .await
                .map_err(|e| map_client_err("task_pause failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Resume a paused task
    ///
    /// Args:
    ///     id: Task ID
    ///     data: Resume data as a dict
    ///
    /// Returns:
    ///     The resumed task as a dict
    fn task_resume<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .task_resume(&id, json_value)
                .await
                .map_err(|e| map_client_err("task_resume failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    // ── Agent CRUD ─────────────────────────────────────────────────────

    /// Create a new agent
    ///
    /// Args:
    ///     data: Agent definition as a dict
    ///
    /// Returns:
    ///     The created agent as a dict
    fn agent_create<'py>(
        &self,
        py: Python<'py>,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .agent_create(json_value)
                .await
                .map_err(|e| map_client_err("agent_create failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// List all agents
    ///
    /// Returns:
    ///     A dict containing the list of agents
    fn agent_list<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .agent_list()
                .await
                .map_err(|e| map_client_err("agent_list failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Get an agent by ID
    ///
    /// Args:
    ///     id: Agent ID
    ///
    /// Returns:
    ///     The agent as a dict
    fn agent_get<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .agent_get(&id)
                .await
                .map_err(|e| map_client_err("agent_get failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Get an agent by name
    ///
    /// Args:
    ///     name: Agent name
    ///
    /// Returns:
    ///     The agent as a dict
    fn agent_get_by_name<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .agent_get_by_name(&name)
                .await
                .map_err(|e| map_client_err("agent_get_by_name failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Update an existing agent
    ///
    /// Args:
    ///     id: Agent ID
    ///     data: Updated agent fields as a dict
    ///
    /// Returns:
    ///     The updated agent as a dict
    fn agent_update<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let json_value = py_to_json(data.as_any())?;

        future_into_py(py, async move {
            let result = client
                .agent_update(&id, json_value)
                .await
                .map_err(|e| map_client_err("agent_update failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Delete an agent by ID
    ///
    /// Args:
    ///     id: Agent ID
    fn agent_delete<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            client
                .agent_delete(&id)
                .await
                .map_err(|e| map_client_err("agent_delete failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Get agents by deployment ID
    ///
    /// Args:
    ///     deployment_id: Deployment ID
    ///
    /// Returns:
    ///     A dict containing agents for the deployment
    fn agents_by_deployment<'py>(
        &self,
        py: Python<'py>,
        deployment_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .agents_by_deployment(&deployment_id)
                .await
                .map_err(|e| map_client_err("agents_by_deployment failed", e))?;

            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    // ── KV Document Linking ──────────────────────────────────────────────────

    /// Get documents linked to a KV key
    ///
    /// Args:
    ///     key: The KV key to get links for
    fn kv_get_links<'py>(&self, py: Python<'py>, key: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .kv_get_links(&key)
                .await
                .map_err(|e| map_client_err("kv_get_links failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Link a document to a KV key
    ///
    /// Args:
    ///     key: The KV key
    ///     collection: Collection containing the document
    ///     document_id: ID of the document to link
    fn kv_link<'py>(
        &self,
        py: Python<'py>,
        key: String,
        collection: String,
        document_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .kv_link(&key, &collection, &document_id)
                .await
                .map_err(|e| map_client_err("kv_link failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Unlink a document from a KV key
    ///
    /// Args:
    ///     key: The KV key
    ///     collection: Collection containing the document
    ///     document_id: ID of the document to unlink
    fn kv_unlink<'py>(
        &self,
        py: Python<'py>,
        key: String,
        collection: String,
        document_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .kv_unlink(&key, &collection, &document_id)
                .await
                .map_err(|e| map_client_err("kv_unlink failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    // ── Schedule Management ──────────────────────────────────────────────────

    /// Create a new schedule
    ///
    /// Args:
    ///     data: Dict with schedule configuration
    fn create_schedule<'py>(
        &self,
        py: Python<'py>,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let data_json = py_to_json(data.as_any())?;
        future_into_py(py, async move {
            let result = client
                .create_schedule(data_json)
                .await
                .map_err(|e| map_client_err("create_schedule failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// List all schedules
    fn list_schedules<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .list_schedules()
                .await
                .map_err(|e| map_client_err("list_schedules failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Get a schedule by ID
    ///
    /// Args:
    ///     id: Schedule ID
    fn get_schedule<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .get_schedule(&id)
                .await
                .map_err(|e| map_client_err("get_schedule failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Update a schedule by ID
    ///
    /// Args:
    ///     id: Schedule ID
    ///     data: Dict with updated schedule data
    fn update_schedule<'py>(
        &self,
        py: Python<'py>,
        id: String,
        data: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        let data_json = py_to_json(data.as_any())?;
        future_into_py(py, async move {
            let result = client
                .update_schedule(&id, data_json)
                .await
                .map_err(|e| map_client_err("update_schedule failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Delete a schedule by ID
    ///
    /// Args:
    ///     id: Schedule ID
    fn delete_schedule<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            client
                .delete_schedule(&id)
                .await
                .map_err(|e| map_client_err("delete_schedule failed", e))?;
            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Pause a schedule
    ///
    /// Args:
    ///     id: Schedule ID
    fn pause_schedule<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .pause_schedule(&id)
                .await
                .map_err(|e| map_client_err("pause_schedule failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Resume a schedule
    ///
    /// Args:
    ///     id: Schedule ID
    fn resume_schedule<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .resume_schedule(&id)
                .await
                .map_err(|e| map_client_err("resume_schedule failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// Trigger a schedule immediately
    ///
    /// Args:
    ///     id: Schedule ID
    fn trigger_schedule<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py(py, async move {
            let result = client
                .trigger_schedule(&id)
                .await
                .map_err(|e| map_client_err("trigger_schedule failed", e))?;
            Python::attach(|py| json_to_pydict(py, &result))
        })
    }

    /// The server's schedule summary (`GET /api/schedules/stats`). Needs an
    /// admin key, like the other schedule calls.
    ///
    /// Returns:
    ///     A dict with `active_schedules`, the number of schedules the server
    ///     is running.
    fn get_schedule_stats<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.inner.clone();
        future_into_py::<_, Py<PyAny>>(py, async move {
            let stats = client
                .get_schedule_stats()
                .await
                .map_err(|e| map_client_err("get_schedule_stats failed", e))?;
            Python::attach(|py| {
                let dict = PyDict::new(py);
                dict.set_item("active_schedules", stats.active_schedules)?;
                Ok(dict.into_any().unbind())
            })
        })
    }
}

/// Python wrapper for WebSocket Client
#[pyclass]
struct WebSocketClient {
    inner: Option<RustWebSocketClient>,
}

type MutationReceiver =
    tokio::sync::mpsc::Receiver<ekodb_client::websocket::MutationNotificationPayload>;

/// Python wrapper for subscription receiver
#[pyclass]
struct SubscriptionReceiver {
    inner: std::sync::Arc<tokio::sync::Mutex<MutationReceiver>>,
    /// Set by `close()`. Each pending `recv()` watches it, so closing ends a
    /// receive that is waiting on an idle stream. Dropping the wrapper drops
    /// the sender, which ends a pending `recv()` the same way.
    closed: tokio::sync::watch::Sender<bool>,
}

impl SubscriptionReceiver {
    fn new(rx: MutationReceiver) -> Self {
        Self {
            inner: std::sync::Arc::new(tokio::sync::Mutex::new(rx)),
            closed: tokio::sync::watch::Sender::new(false),
        }
    }
}

/// Python wrapper for chat stream receiver
#[pyclass]
struct ChatStreamReceiver {
    inner: std::sync::Arc<
        tokio::sync::Mutex<tokio::sync::mpsc::Receiver<ekodb_client::websocket::ChatStreamEvent>>,
    >,
}

#[pymethods]
impl SubscriptionReceiver {
    /// Receive the next mutation notification. Returns None when the
    /// subscription ends, including when `close()` is called while this
    /// receive is waiting.
    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let rx = self.inner.clone();
        let mut closed = self.closed.subscribe();

        future_into_py::<_, Py<PyAny>>(py, async move {
            // `closed` wins over a waiting receive. Its error (the wrapper was
            // dropped) ends the receive too.
            let next = tokio::select! {
                biased;
                _ = closed.wait_for(|closed| *closed) => None,
                next = async { rx.lock().await.recv().await } => next,
            };
            match next {
                Some(notification) => Python::attach(|py| {
                    let dict = PyDict::new(py);
                    dict.set_item("collection", &notification.collection)?;
                    dict.set_item("event", &notification.event)?;
                    let ids = PyList::empty(py);
                    for id in &notification.record_ids {
                        ids.append(id)?;
                    }
                    dict.set_item("record_ids", ids)?;
                    dict.set_item("timestamp", &notification.timestamp)?;
                    if let Some(ref records) = notification.records {
                        dict.set_item("records", json_to_pydict(py, records)?)?;
                    }
                    Ok(dict.into())
                }),
                None => Python::attach(|py| Ok(py.None())),
            }
        })
    }

    /// Stop the subscription. Safe to call more than once.
    ///
    /// A `recv()` that is waiting returns None at once, and every later
    /// `recv()` returns None, so events not yet received are discarded. For an SSE subscription the HTTP stream is
    /// closed without waiting for the server to send anything. For a
    /// WebSocket subscription this stops local delivery only; call
    /// `ws_unsubscribe(collection)` to tell the server too.
    fn close(&self) {
        if self.closed.send_replace(true) {
            return;
        }
        // Closing the channel is what ends the SSE transport task. A waiting
        // `recv()` holds the lock until it sees `closed`, so when the lock is
        // busy the channel is closed from the runtime as soon as it frees.
        match self.inner.try_lock() {
            Ok(mut rx) => rx.close(),
            Err(_) => {
                let inner = self.inner.clone();
                pyo3_async_runtimes::tokio::get_runtime().spawn(async move {
                    inner.lock().await.close();
                });
            }
        }
    }

    /// Whether `close()` has been called.
    #[getter]
    fn closed(&self) -> bool {
        *self.closed.borrow()
    }

    /// `async with` support: the subscription is closed when the block exits.
    fn __aenter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let this = slf.unbind();
        future_into_py::<_, Py<PyAny>>(py, async move { Ok(this.into_any()) })
    }

    #[pyo3(signature = (_exc_type=None, _exc=None, _tb=None))]
    fn __aexit__<'py>(
        &self,
        py: Python<'py>,
        _exc_type: Option<Py<PyAny>>,
        _exc: Option<Py<PyAny>>,
        _tb: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.close();
        future_into_py::<_, Py<PyAny>>(py, async move { Python::attach(|py| Ok(py.None())) })
    }
}

#[pymethods]
impl ChatStreamReceiver {
    /// Receive the next chat stream event. Returns None when the stream ends.
    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let rx = self.inner.clone();

        future_into_py::<_, Py<PyAny>>(py, async move {
            let mut guard = rx.lock().await;
            match guard.recv().await {
                Some(event) => Python::attach(|py| {
                    let dict = PyDict::new(py);
                    match &event {
                        ekodb_client::websocket::ChatStreamEvent::Chunk(content) => {
                            dict.set_item("type", "chunk")?;
                            dict.set_item("content", content)?;
                        }
                        ekodb_client::websocket::ChatStreamEvent::End {
                            message_id,
                            token_usage,
                            tool_call_history,
                            execution_time_ms,
                            context_window,
                        } => {
                            dict.set_item("type", "end")?;
                            dict.set_item("message_id", message_id)?;
                            dict.set_item("execution_time_ms", *execution_time_ms)?;
                            if let Some(ref tu) = token_usage {
                                dict.set_item("token_usage", json_to_pydict(py, tu)?)?;
                            }
                            if let Some(ref tch) = tool_call_history {
                                dict.set_item("tool_call_history", json_to_pydict(py, tch)?)?;
                            }
                            if let Some(cw) = context_window {
                                dict.set_item("context_window", *cw)?;
                            }
                        }
                        ekodb_client::websocket::ChatStreamEvent::ToolCall {
                            call_id,
                            tool_name,
                            arguments,
                        } => {
                            dict.set_item("type", "tool_call")?;
                            dict.set_item("call_id", call_id)?;
                            dict.set_item("tool_name", tool_name)?;
                            dict.set_item("arguments", json_to_pydict(py, arguments)?)?;
                        }
                        ekodb_client::websocket::ChatStreamEvent::Error(error) => {
                            dict.set_item("type", "error")?;
                            dict.set_item("error", &error.message)?;
                            // The provider-failure classification, when the
                            // server sent one; absent keys mean a plain error.
                            if let Some(kind) = &error.error_kind {
                                dict.set_item("error_kind", kind)?;
                            }
                            if let Some(provider) = &error.provider {
                                dict.set_item("provider", provider)?;
                            }
                            if let Some(status) = error.provider_status {
                                dict.set_item("provider_status", status)?;
                            }
                            if let Some(secs) = error.retry_after_secs {
                                dict.set_item("retry_after_secs", secs)?;
                            }
                        }
                    }
                    Ok(dict.into())
                }),
                None => Python::attach(|py| Ok(py.None())),
            }
        })
    }
}

#[pymethods]
impl WebSocketClient {
    /// Find all records in a collection via WebSocket
    fn find_all<'py>(&self, py: Python<'py>, collection: String) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            let records = ws_client
                .find_all(&collection)
                .await
                .map_err(|e| map_client_err("WebSocket find_all failed", e))?;

            Python::attach(|py| {
                let list = PyList::empty(py);
                for record in records {
                    list.append(record_to_dict(py, &record)?)?;
                }
                Ok(list.into())
            })
        })
    }

    /// Subscribe to mutation notifications on a collection.
    /// Returns a SubscriptionReceiver for receiving events.
    #[pyo3(signature = (collection, filter_field=None, filter_value=None))]
    fn subscribe<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        filter_field: Option<String>,
        filter_value: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            let rx = ws_client
                .subscribe(
                    &collection,
                    filter_field.as_deref(),
                    filter_value.as_deref(),
                )
                .await
                .map_err(|e| map_client_err("Subscribe failed", e))?;

            Python::attach(|py| Ok(Py::new(py, SubscriptionReceiver::new(rx))?.into()))
        })
    }

    /// Stop receiving mutation notifications for a collection.
    ///
    /// Intentional teardown: drops the local subscription (so a held
    /// SubscriptionReceiver stops being fed) and sends a best-effort
    /// `Unsubscribe` frame to the server so it stops streaming this collection
    /// on this connection. Safe to call for a collection that is not currently
    /// subscribed (no-op).
    fn ws_unsubscribe<'py>(
        &self,
        py: Python<'py>,
        collection: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            ws_client
                .unsubscribe(&collection)
                .await
                .map_err(|e| map_client_err("Unsubscribe failed", e))?;
            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Send a chat message and receive streaming responses.
    /// Returns a ChatStreamReceiver for receiving events.
    #[pyo3(signature = (chat_id, message, client_tools=None, max_iterations=None, confirm_tools=None, exclude_tools=None))]
    fn chat_send<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        message: String,
        client_tools: Option<Vec<(String, String, Py<PyAny>)>>,
        max_iterations: Option<u32>,
        confirm_tools: Option<Vec<String>>,
        exclude_tools: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        // Convert client tools from Python tuples to Rust structs
        let rust_tools: Option<Vec<ekodb_client::websocket::ClientToolDefinition>> =
            match client_tools {
                Some(tools) => {
                    let mut converted = Vec::with_capacity(tools.len());
                    for (name, description, params) in tools {
                        let parameters = Python::attach(|py| {
                            let params_bound = params.bind(py);
                            py_to_json(params_bound)
                        })
                        .map_err(|e| {
                            PyRuntimeError::new_err(format!(
                                "Failed to convert tool parameters for '{}': {}",
                                name, e
                            ))
                        })?;
                        converted.push(ekodb_client::websocket::ClientToolDefinition {
                            name,
                            description,
                            parameters,
                        });
                    }
                    Some(converted)
                }
                None => None,
            };

        future_into_py::<_, Py<PyAny>>(py, async move {
            let rx = ws_client
                .chat_send_with_tools(
                    &chat_id,
                    &message,
                    rust_tools,
                    max_iterations,
                    confirm_tools,
                    exclude_tools,
                )
                .await
                .map_err(|e| map_client_err("Chat send failed", e))?;

            Python::attach(|py| {
                let receiver = ChatStreamReceiver {
                    inner: std::sync::Arc::new(tokio::sync::Mutex::new(rx)),
                };
                Ok(Py::new(py, receiver)?.into())
            })
        })
    }

    /// Register client-side tools for a chat session.
    fn register_client_tools<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        tools: Vec<(String, String, Py<PyAny>)>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        let mut rust_tools: Vec<ekodb_client::websocket::ClientToolDefinition> =
            Vec::with_capacity(tools.len());
        for (name, description, params) in tools {
            let parameters = Python::attach(|py| {
                let params_bound = params.bind(py);
                py_to_json(params_bound)
            })
            .map_err(|e| {
                PyRuntimeError::new_err(format!(
                    "Failed to convert tool parameters for '{}': {}",
                    name, e
                ))
            })?;
            rust_tools.push(ekodb_client::websocket::ClientToolDefinition {
                name,
                description,
                parameters,
            });
        }

        future_into_py::<_, Py<PyAny>>(py, async move {
            ws_client
                .register_client_tools(&chat_id, rust_tools)
                .await
                .map_err(|e| map_client_err("Register tools failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Send a tool result back to the server during a chat stream.
    #[pyo3(signature = (chat_id, call_id, success, result=None, error=None))]
    fn send_tool_result<'py>(
        &self,
        py: Python<'py>,
        chat_id: String,
        call_id: String,
        success: bool,
        result: Option<Py<PyAny>>,
        error: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        let json_result: Option<serde_json::Value> = match result {
            Some(r) => {
                let val = Python::attach(|py| {
                    let r_bound = r.bind(py);
                    py_to_json(r_bound)
                })
                .map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to convert tool result: {}", e))
                })?;
                Some(val)
            }
            None => None,
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            ws_client
                .send_tool_result(&chat_id, &call_id, success, json_result, error)
                .await
                .map_err(|e| map_client_err("Send tool result failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Cancel an in-flight streaming chat (fire-and-forget).
    ///
    /// Args:
    ///     chat_id: The chat whose generation should be cancelled.
    fn cancel_chat<'py>(&self, py: Python<'py>, chat_id: String) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            ws_client
                .cancel_chat(&chat_id)
                .await
                .map_err(|e| map_client_err("Cancel chat failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Close the WebSocket connection and stop the dispatcher.
    ///
    /// Rejects any in-flight requests and tears down the socket so long-lived
    /// apps can release it deterministically rather than waiting for GC. After
    /// close() the client must not be reused. Mirrors the close()/Close()
    /// exposed by the other WebSocket clients.
    fn close<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            ws_client
                .close()
                .await
                .map_err(|e| map_client_err("WebSocket close failed", e))?;

            Python::attach(|py| Ok(py.None()))
        })
    }

    /// Stateless raw LLM completion via WebSocket.
    ///
    /// Sends a RawComplete message over the persistent WSS connection.
    /// Preferred over HTTP: the persistent WSS connection is already
    /// authenticated and won't be killed by reverse proxy timeouts.
    ///
    /// Args:
    ///     system_prompt: System instructions for the LLM
    ///     message: User message to send
    ///     provider: LLM provider (optional)
    ///     model: Model name (optional)
    ///     max_tokens: Maximum tokens (optional)
    ///
    /// Returns:
    ///     dict with "content" key containing the LLM response text
    #[pyo3(signature = (system_prompt, message, provider=None, model=None, max_tokens=None))]
    fn raw_completion<'py>(
        &self,
        py: Python<'py>,
        system_prompt: String,
        message: String,
        provider: Option<String>,
        model: Option<String>,
        max_tokens: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            let request = RustRawCompletionRequest {
                system_prompt,
                message,
                provider,
                model,
                max_tokens,
            };

            let resp = ws_client
                .raw_completion(&request)
                .await
                .map_err(|e| map_client_err("WebSocket raw_completion failed", e))?;

            Python::attach(|py| {
                let resp_json = serde_json::to_value(&resp).map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to serialize response: {}", e))
                })?;
                json_to_pydict(py, &resp_json)
            })
        })
    }

    // =========================================================================
    // WS CRUD Methods — Full Parity with Server
    // =========================================================================

    /// Insert a single record via WebSocket.
    #[pyo3(signature = (collection, record, bypass_ripple=None))]
    fn ws_insert<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        record: Py<PyAny>,
        bypass_ripple: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let record_json = Python::attach(|py| {
            let dict = record.bind(py).cast::<PyDict>()?;
            pydict_to_json(py, dict)
        })?;
        let mut payload = serde_json::json!({"collection": collection, "record": record_json});
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud(py, "Insert", payload)
    }

    /// Query records via WebSocket.
    ///
    /// `sort` is a dict of field to direction (`"asc"`, `"desc"` or a bool for ascending), in
    /// order, or a list of `{"field": str, "ascending": bool}` dicts or `(field, direction)`
    /// pairs. Any other shape raises `TypeError`, an `ascending` that is not a bool included, and an
    /// unrecognised direction (an unknown string, or a value that is neither a string nor a bool)
    /// raises `ValueError`.
    #[pyo3(signature = (collection, filter=None, sort=None, limit=None, skip=None))]
    fn ws_query<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        filter: Option<Py<PyAny>>,
        sort: Option<Py<PyAny>>,
        limit: Option<u64>,
        skip: Option<u64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut payload = serde_json::json!({"collection": collection});
        if let Some(f) = filter {
            payload["filter"] =
                Python::attach(|py| pydict_to_json(py, f.bind(py).cast::<PyDict>()?))?;
        }
        if let Some(s) = sort {
            payload["sort"] = Python::attach(|py| ws_query_sort(s.bind(py)))?;
        }
        if let Some(l) = limit {
            payload["limit"] = serde_json::json!(l);
        }
        if let Some(s) = skip {
            payload["skip"] = serde_json::json!(s);
        }
        self.send_crud(py, "Query", payload)
    }

    /// Find a record by ID via WebSocket.
    fn ws_find_by_id<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.send_crud(
            py,
            "FindById",
            serde_json::json!({"collection": collection, "id": id}),
        )
    }

    /// Update a record by ID via WebSocket.
    #[pyo3(signature = (collection, id, record, bypass_ripple=None))]
    fn ws_update<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        record: Py<PyAny>,
        bypass_ripple: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let record_json =
            Python::attach(|py| pydict_to_json(py, record.bind(py).cast::<PyDict>()?))?;
        let mut payload =
            serde_json::json!({"collection": collection, "id": id, "record": record_json});
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud(py, "Update", payload)
    }

    /// Delete a record by ID via WebSocket.
    #[pyo3(signature = (collection, id, bypass_ripple=None))]
    fn ws_delete<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        bypass_ripple: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut payload = serde_json::json!({"collection": collection, "id": id});
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud(py, "Delete", payload)
    }

    /// Batch insert records via WebSocket.
    #[pyo3(signature = (collection, records, bypass_ripple=None))]
    fn ws_batch_insert<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        records: Py<PyAny>,
        bypass_ripple: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let records_json = Python::attach(|py| {
            let list = records.bind(py).cast::<PyList>()?;
            let mut arr = Vec::new();
            for item in list.iter() {
                arr.push(pydict_to_json(py, item.cast::<PyDict>()?)?);
            }
            Ok::<_, PyErr>(serde_json::Value::Array(arr))
        })?;
        let mut payload = serde_json::json!({"collection": collection, "records": records_json});
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud(py, "BatchInsert", payload)
    }

    /// Batch delete records by IDs via WebSocket.
    #[pyo3(signature = (collection, ids, bypass_ripple=None))]
    fn ws_batch_delete<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        ids: Vec<String>,
        bypass_ripple: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut payload = serde_json::json!({"collection": collection, "ids": ids});
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud(py, "BatchDelete", payload)
    }

    /// Batch update records (list of (id, record) pairs) via WebSocket.
    #[pyo3(signature = (collection, updates, bypass_ripple=None))]
    fn ws_batch_update<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        updates: Vec<(String, Bound<'py, PyDict>)>,
        bypass_ripple: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut arr = Vec::new();
        for (id, d) in &updates {
            let data = pydict_to_json(py, d)?;
            arr.push(serde_json::json!([id, data]));
        }
        let mut payload = serde_json::json!({
            "collection": collection,
            "updates": serde_json::Value::Array(arr),
        });
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud(py, "BatchUpdate", payload)
    }

    /// Full-text search via WebSocket.
    #[pyo3(signature = (collection, query, fields=None, limit=None))]
    fn ws_text_search<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        query: String,
        fields: Option<Vec<String>>,
        limit: Option<u64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let payload = ws_text_search_payload(&collection, &query, fields, limit);
        self.send_crud(py, "TextSearch", payload)
    }

    /// Get distinct values for a field via WebSocket.
    #[pyo3(signature = (collection, field, filter=None))]
    fn ws_distinct_values<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        field: String,
        filter: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut payload = serde_json::json!({"collection": collection, "field": field});
        if let Some(f) = filter {
            payload["filter"] =
                Python::attach(|py| pydict_to_json(py, f.bind(py).cast::<PyDict>()?))?;
        }
        self.send_crud(py, "DistinctValues", payload)
    }

    /// Apply atomic field action via WebSocket.
    #[pyo3(signature = (collection, id, action, field, value=None))]
    fn ws_update_with_action<'py>(
        &self,
        py: Python<'py>,
        collection: String,
        id: String,
        action: String,
        field: String,
        value: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut payload = serde_json::json!({
            "collection": collection, "id": id, "action": action, "field": field
        });
        if let Some(v) = value {
            payload["value"] = Python::attach(|py| -> PyResult<serde_json::Value> {
                let val = v.bind(py);
                py_to_json(&val)
            })?;
        }
        self.send_crud(py, "UpdateWithAction", payload)
    }

    /// Create a collection via WebSocket.
    #[pyo3(signature = (name, schema=None))]
    fn ws_create_collection<'py>(
        &self,
        py: Python<'py>,
        name: String,
        schema: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let schema_json = match schema {
            Some(s) => Some(Python::attach(|py| {
                pydict_to_json(py, s.bind(py).cast::<PyDict>()?)
            })?),
            None => None,
        };
        // An unknown field type raises here, before anything is sent.
        let payload = ws_create_collection_payload(&name, schema_json)
            .map_err(|e| map_client_err("WS CreateCollection failed", e))?;
        self.send_crud(py, "CreateCollection", payload)
    }

    /// List all collections via WebSocket.
    fn ws_list_collections<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.send_crud(py, "GetCollections", serde_json::json!({}))
    }

    /// Delete a collection via WebSocket.
    fn ws_delete_collection<'py>(
        &self,
        py: Python<'py>,
        name: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.send_crud(py, "DeleteCollection", serde_json::json!({"name": name}))
    }
}

// Private helpers for WebSocketClient (not exposed to Python)
impl WebSocketClient {
    fn send_crud<'py>(
        &self,
        py: Python<'py>,
        msg_type: &'static str,
        payload: serde_json::Value,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ws_client = match &self.inner {
            Some(client) => client.clone(),
            None => return Err(PyRuntimeError::new_err("WebSocket client not initialized")),
        };

        future_into_py::<_, Py<PyAny>>(py, async move {
            let data = ws_client
                .send_crud(msg_type, payload)
                .await
                .map_err(|e| map_client_err(&format!("WS {} failed", msg_type), e))?;
            Python::attach(|py| json_to_pydict(py, &data))
        })
    }
}

/// Convert a Python `Optional[List[Dict[str, str]]]` of `{mime_type, data}`
/// into the Rust `Option<Vec<Attachment>>` shape that
/// `ChatMessageRequest.attachments` expects. Each dict must carry the
/// two string fields; anything else is a TypeError.
fn py_to_attachments(value: Option<&Bound<'_, PyAny>>) -> PyResult<Option<Vec<Attachment>>> {
    let Some(obj) = value else {
        return Ok(None);
    };
    if obj.is_none() {
        return Ok(None);
    }
    let list = obj
        .cast::<PyList>()
        .map_err(|_| PyValueError::new_err("attachments must be a list of dicts"))?;
    let mut out: Vec<Attachment> = Vec::with_capacity(list.len());
    for item in list.iter() {
        let dict = item
            .cast::<PyDict>()
            .map_err(|_| PyValueError::new_err("each attachment must be a dict"))?;
        let mime_type: String = dict
            .get_item("mime_type")?
            .ok_or_else(|| PyValueError::new_err("attachment missing 'mime_type'"))?
            .extract()?;
        let data: String = dict
            .get_item("data")?
            .ok_or_else(|| PyValueError::new_err("attachment missing 'data'"))?
            .extract()?;
        out.push(Attachment { mime_type, data });
    }
    Ok(Some(out))
}

/// Convert ChatResponse to Python dict
fn chat_response_to_dict(py: Python, response: &ChatResponse) -> PyResult<Py<PyAny>> {
    let dict = PyDict::new(py);
    dict.set_item("chat_id", &response.chat_id)?;
    dict.set_item("message_id", &response.message_id)?;

    let responses_list = PyList::empty(py);
    for r in &response.responses {
        responses_list.append(r)?;
    }
    dict.set_item("responses", responses_list)?;

    dict.set_item("execution_time_ms", response.execution_time_ms)?;

    if let Some(ref token_usage) = response.token_usage {
        let token_dict = PyDict::new(py);
        token_dict.set_item("prompt_tokens", token_usage.prompt_tokens)?;
        token_dict.set_item("completion_tokens", token_usage.completion_tokens)?;
        token_dict.set_item("total_tokens", token_usage.total_tokens)?;
        dict.set_item("token_usage", token_dict)?;
    }

    Ok(dict.into())
}

/// Convert ListSessionsResponse to Python dict
fn list_sessions_response_to_dict(
    py: Python,
    response: &ListSessionsResponse,
) -> PyResult<Py<PyAny>> {
    let dict = PyDict::new(py);

    let sessions_list = PyList::empty(py);
    for session in &response.sessions {
        let session_dict = PyDict::new(py);
        session_dict.set_item("chat_id", &session.chat_id)?;
        session_dict.set_item("created_at", &session.created_at)?;
        session_dict.set_item("updated_at", &session.updated_at)?;
        session_dict.set_item("llm_provider", &session.llm_provider)?;
        session_dict.set_item("llm_model", &session.llm_model)?;
        session_dict.set_item("message_count", session.message_count)?;
        if let Some(ref title) = session.title {
            session_dict.set_item("title", title)?;
        }
        if let Some(ref system_prompt) = session.system_prompt {
            session_dict.set_item("system_prompt", system_prompt)?;
        }
        sessions_list.append(session_dict)?;
    }

    dict.set_item("sessions", sessions_list)?;
    dict.set_item("total", response.total)?;
    dict.set_item("returned", response.returned)?;

    Ok(dict.into())
}

/// Convert GetMessagesResponse to Python dict
fn get_messages_response_to_dict(
    py: Python,
    response: &GetMessagesResponse,
) -> PyResult<Py<PyAny>> {
    let dict = PyDict::new(py);

    let messages_list = PyList::empty(py);
    for message in &response.messages {
        messages_list.append(record_to_dict(py, message)?)?;
    }

    dict.set_item("messages", messages_list)?;
    dict.set_item("total", response.total)?;
    dict.set_item("skip", response.skip)?;
    dict.set_item("returned", response.returned)?;
    if let Some(limit) = response.limit {
        dict.set_item("limit", limit)?;
    }

    Ok(dict.into())
}

/// Resolve a record's id, trying custom aliases first, then "id", then "_id".
///
/// Mirrors ``ekodb_client::extract_record_id`` (and the other clients'
/// ``extract_record_id``) so Python callers never hardcode "id"/"_id" — a
/// collection's schema may rename the primary key via ``primary_key_alias``.
/// Handles both raw and typed-wrapper (``{"type":"String","value":...}``) id
/// fields.
///
/// Args:
///     record: the record dict (as returned by a query/find)
///     extra_candidates: optional alias names to try before "id"/"_id"
///
/// Returns:
///     the id string, or None if no id-like field is present
#[pyfunction]
#[pyo3(signature = (record, extra_candidates=None))]
fn extract_record_id(
    record: &Bound<'_, PyAny>,
    extra_candidates: Option<Vec<String>>,
) -> PyResult<Option<String>> {
    let value = py_to_json(record)?;
    let extras = extra_candidates.unwrap_or_default();
    let extra_refs: Vec<&str> = extras.iter().map(String::as_str).collect();
    Ok(ekodb_client::extract_record_id(&value, &extra_refs))
}

/// The language a WebSocket text search sends with its options: the server requires the field
/// and uses this value when it is left unset.
const TEXT_SEARCH_LANGUAGE: &str = "english";

/// The payload of a WebSocket `TextSearch`. The server names the field list `search_fields`
/// (#414), and its options require `language`, so it is sent with the server's own default.
fn ws_text_search_payload(
    collection: &str,
    query: &str,
    fields: Option<Vec<String>>,
    limit: Option<u64>,
) -> serde_json::Value {
    let mut payload = serde_json::json!({"collection": collection, "query": query});
    let mut opts = serde_json::Map::new();
    if let Some(f) = fields {
        opts.insert("search_fields".to_string(), serde_json::json!(f));
    }
    if let Some(l) = limit {
        opts.insert("limit".to_string(), serde_json::json!(l));
    }
    if !opts.is_empty() {
        opts.insert(
            "language".to_string(),
            serde_json::json!(TEXT_SEARCH_LANGUAGE),
        );
        payload["options"] = serde_json::Value::Object(opts);
    }
    payload
}

/// The payload of a WebSocket `CreateCollection`. With no schema, an empty one: a schema always
/// has a `fields` object (#415). Each field's `field_type` is put in the server's exact case; an
/// unknown name is an error, so nothing is sent.
fn ws_create_collection_payload(
    name: &str,
    schema: Option<serde_json::Value>,
) -> Result<serde_json::Value, ekodb_client::Error> {
    let schema = match schema {
        Some(schema) => ekodb_client::canonical_schema_value(&schema)?,
        None => serde_json::json!({"fields": {}}),
    };
    Ok(serde_json::json!({
        "name": name,
        "schema": schema,
    }))
}

/// The `sort` of a WebSocket `Query`, which the server takes as a list of
/// `{"field": ..., "ascending": ...}` (#416). A dict maps each field, in its order, to its
/// direction: `"asc"` or `"desc"` (any case), or a bool for ascending. A list (or tuple) holds
/// entries in the server's shape or `(field, direction)` pairs; each is checked: a structural
/// problem, a wrong-typed field included (an `ascending` that is not a bool), is a `TypeError`
/// naming the entry, and an unrecognised direction (an unknown string, or a value that is neither
/// a string nor a bool) is a `ValueError`.
fn ws_query_sort(sort: &Bound<'_, PyAny>) -> PyResult<serde_json::Value> {
    if let Ok(dict) = sort.cast::<PyDict>() {
        let mut pairs = Vec::with_capacity(dict.len());
        for (key, value) in dict.iter() {
            let field: String = key.extract().map_err(|_| {
                pyo3::exceptions::PyTypeError::new_err("sort: each key must be a field name")
            })?;
            pairs.push((field, sort_direction(&value)));
        }
        return sort_pairs_to_list(pairs).map_err(pyo3::exceptions::PyValueError::new_err);
    }
    let items: Vec<Bound<'_, PyAny>> = if let Ok(list) = sort.cast::<PyList>() {
        list.iter().collect()
    } else if let Ok(tuple) = sort.cast::<PyTuple>() {
        tuple.iter().collect()
    } else {
        return Err(pyo3::exceptions::PyTypeError::new_err(
            "sort must be a dict of field to direction, or a list of {\"field\": str, \"ascending\": bool} or (field, direction) pairs",
        ));
    };
    let mut pairs = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let pair = sort_entry_pair(item).map_err(|reason| {
            pyo3::exceptions::PyTypeError::new_err(format!("sort[{index}]: {reason}"))
        })?;
        pairs.push(pair);
    }
    sort_pairs_to_list(pairs).map_err(pyo3::exceptions::PyValueError::new_err)
}

/// One entry of a list `sort` as a `(field, direction)` pair: a dict holding exactly a str
/// `field` and a bool `ascending`, or a two-item list or tuple of a field name and a direction.
/// Anything else is refused, never sent as something the server cannot read.
fn sort_entry_pair(entry: &Bound<'_, PyAny>) -> Result<(String, serde_json::Value), String> {
    const SHAPE: &str =
        "each entry must be {\"field\": str, \"ascending\": bool} or a (field, direction) pair";
    if let Ok(dict) = entry.cast::<PyDict>() {
        let field = dict.get_item("field").map_err(|e| e.to_string())?;
        let ascending = dict.get_item("ascending").map_err(|e| e.to_string())?;
        let (Some(field), Some(ascending), 2) = (field, ascending, dict.len()) else {
            return Err(SHAPE.to_string());
        };
        let field: String = field.extract().map_err(|_| SHAPE.to_string())?;
        let ascending: bool = ascending
            .cast::<PyBool>()
            .map_err(|_| SHAPE.to_string())?
            .is_true();
        return Ok((field, serde_json::Value::Bool(ascending)));
    }
    let items: Vec<Bound<'_, PyAny>> = if let Ok(list) = entry.cast::<PyList>() {
        list.iter().collect()
    } else if let Ok(tuple) = entry.cast::<PyTuple>() {
        tuple.iter().collect()
    } else {
        return Err(SHAPE.to_string());
    };
    let [field, direction] = items.as_slice() else {
        return Err(SHAPE.to_string());
    };
    let field: String = field.extract().map_err(|_| SHAPE.to_string())?;
    let direction = sort_direction(direction);
    Ok((field, direction))
}

/// A sort direction as JSON. A value that cannot be converted (a dict with a non-string key) is as
/// unrecognised as one of another type, so it becomes null and `sort_pairs_to_list` refuses it.
fn sort_direction(value: &Bound<'_, PyAny>) -> serde_json::Value {
    py_to_json(value).unwrap_or(serde_json::Value::Null)
}

/// `(field, direction)` pairs as the server's sort list. A direction is `"asc"`, `"desc"` (any
/// case) or a bool for ascending.
fn sort_pairs_to_list(
    pairs: Vec<(String, serde_json::Value)>,
) -> Result<serde_json::Value, String> {
    let mut list = Vec::with_capacity(pairs.len());
    for (field, direction) in pairs {
        let ascending = match &direction {
            serde_json::Value::Bool(b) => *b,
            serde_json::Value::String(s) if s.eq_ignore_ascii_case("asc") => true,
            serde_json::Value::String(s) if s.eq_ignore_ascii_case("desc") => false,
            other => {
                return Err(format!(
                    "sort: the direction of '{field}' must be \"asc\", \"desc\" or a bool, got {other}"
                ));
            }
        };
        list.push(serde_json::json!({"field": field, "ascending": ascending}));
    }
    Ok(serde_json::Value::Array(list))
}

/// Convert Python value to JSON recursively
fn py_to_json(value: &Bound<'_, PyAny>) -> PyResult<serde_json::Value> {
    use serde_json::json;

    // Check bool BEFORE int (Python bool is subclass of int)
    if let Ok(b) = value.extract::<bool>() {
        Ok(json!(b))
    } else if let Ok(s) = value.extract::<String>() {
        Ok(json!(s))
    } else if let Ok(i) = value.extract::<i64>() {
        Ok(json!(i))
    } else if let Ok(f) = value.extract::<f64>() {
        Ok(json!(f))
    } else if value.is_none() {
        Ok(serde_json::Value::Null)
    } else if let Ok(list) = value.cast::<PyList>() {
        let mut arr = Vec::new();
        for item in list.iter() {
            arr.push(py_to_json(&item)?);
        }
        Ok(serde_json::Value::Array(arr))
    } else if let Ok(dict) = value.cast::<PyDict>() {
        dict_to_json(dict)
    } else {
        Ok(serde_json::Value::Null)
    }
}

/// Convert Python dict to JSON value
fn dict_to_json(dict: &Bound<'_, PyDict>) -> PyResult<serde_json::Value> {
    let mut map = serde_json::Map::new();

    for (key, value) in dict.iter() {
        let key_str: String = key.extract()?;
        map.insert(key_str, py_to_json(&value)?);
    }

    Ok(serde_json::Value::Object(map))
}

/// Convert Python value to FieldType recursively
fn py_to_field_type(value: &Bound<'_, PyAny>) -> PyResult<FieldType> {
    use std::str::FromStr;

    // Check bool BEFORE int (Python bool is subclass of int)
    if let Ok(b) = value.extract::<bool>() {
        Ok(FieldType::Boolean(b))
    } else if is_instance_of(value, "decimal", "Decimal") {
        // Must run BEFORE the f64 extract: decimal.Decimal defines __float__,
        // so `extract::<f64>()` would otherwise lossily capture it as a Float.
        let s: String = value.str()?.extract()?;
        let d = rust_decimal::Decimal::from_str(&s)
            .map_err(|e| PyValueError::new_err(format!("Failed to parse Decimal '{s}': {e}")))?;
        Ok(FieldType::Decimal(d))
    } else if let Ok(s) = value.extract::<String>() {
        Ok(FieldType::String(s))
    } else if let Ok(i) = value.extract::<i64>() {
        Ok(FieldType::Integer(i))
    } else if let Ok(f) = value.extract::<f64>() {
        Ok(FieldType::Float(f))
    } else if value.is_none() {
        Ok(FieldType::Null)
    } else if let Ok(bytes) = value.cast::<PyBytes>() {
        // Python bytes -> Binary
        Ok(FieldType::Binary(bytes.as_bytes().to_vec()))
    } else if let Ok(ba) = value.cast::<pyo3::types::PyByteArray>() {
        // Python bytearray -> Binary
        Ok(FieldType::Binary(ba.to_vec()))
    } else if is_instance_of(value, "datetime", "datetime") {
        // Python datetime.datetime -> DateTime (UTC). Use isoformat() and parse
        // into chrono. Naive datetimes are interpreted as UTC.
        let iso: String = value.call_method0("isoformat")?.extract()?;
        let dt = chrono::DateTime::parse_from_rfc3339(&iso)
            .map(|d| d.with_timezone(&chrono::Utc))
            .or_else(|_| {
                // Naive (no tz offset): parse without offset, assume UTC.
                chrono::NaiveDateTime::parse_from_str(&iso, "%Y-%m-%dT%H:%M:%S%.f").map(|ndt| {
                    chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(ndt, chrono::Utc)
                })
            })
            .map_err(|e| PyValueError::new_err(format!("Failed to parse datetime '{iso}': {e}")))?;
        Ok(FieldType::DateTime(dt))
    } else if is_instance_of(value, "uuid", "UUID") {
        let s: String = value.str()?.extract()?;
        let u = uuid::Uuid::parse_str(&s)
            .map_err(|e| PyValueError::new_err(format!("Failed to parse UUID '{s}': {e}")))?;
        Ok(FieldType::UUID(u))
    } else if let Ok(set) = value.cast::<pyo3::types::PySet>() {
        let mut items = Vec::new();
        for item in set.iter() {
            items.push(py_to_field_type(&item)?);
        }
        Ok(FieldType::Set(items))
    } else if let Ok(fset) = value.cast::<pyo3::types::PyFrozenSet>() {
        let mut items = Vec::new();
        for item in fset.iter() {
            items.push(py_to_field_type(&item)?);
        }
        Ok(FieldType::Set(items))
    } else if let Ok(list) = value.cast::<PyList>() {
        let mut arr = Vec::new();
        for item in list.iter() {
            arr.push(py_to_field_type(&item)?);
        }
        Ok(FieldType::Array(arr))
    } else if let Ok(dict) = value.cast::<PyDict>() {
        let mut map = std::collections::HashMap::new();
        for (k, v) in dict.iter() {
            let key_str: String = k.extract()?;
            map.insert(key_str, py_to_field_type(&v)?);
        }
        Ok(FieldType::Object(map))
    } else {
        Err(PyValueError::new_err(format!(
            "Unsupported Python type: {:?}",
            value.get_type().name()
        )))
    }
}

/// Returns true if `value` is an instance of `module.class_name`.
///
/// Imports the module and checks via `isinstance`. Used to detect stdlib types
/// (datetime, uuid.UUID, decimal.Decimal) without pulling in their C extensions
/// at the Rust level. Any import/lookup failure is treated as "not an instance".
fn is_instance_of(value: &Bound<'_, PyAny>, module: &str, class_name: &str) -> bool {
    let py = value.py();
    let Ok(m) = py.import(module) else {
        return false;
    };
    let Ok(cls) = m.getattr(class_name) else {
        return false;
    };
    value.is_instance(&cls).unwrap_or(false)
}

/// Convert Python dict to Rust Record
fn dict_to_record(dict: &Bound<'_, PyDict>) -> PyResult<RustRecord> {
    let mut record = RustRecord::default();

    for (key, value) in dict.iter() {
        let key_str: String = key.extract()?;
        let field_value = py_to_field_type(&value)?;
        record.insert(key_str, field_value);
    }

    Ok(record)
}

/// Convert FieldType to Python object recursively
fn field_type_to_py(py: Python, value: &FieldType) -> PyResult<Py<PyAny>> {
    match value {
        FieldType::String(s) => Ok(PyString::new(py, s).into()),
        FieldType::Integer(i) => Ok(PyInt::new(py, *i).into()),
        FieldType::Float(f) => Ok(PyFloat::new(py, *f).into()),
        FieldType::Boolean(b) => Ok(PyBool::new(py, *b).as_borrowed().to_owned().into()),
        FieldType::Null => Ok(py.None()),
        FieldType::Array(arr) => {
            let list = PyList::empty(py);
            for item in arr {
                list.append(field_type_to_py(py, item)?)?;
            }
            Ok(list.into())
        }
        FieldType::Object(obj) => {
            let dict = PyDict::new(py);
            for (k, v) in obj {
                dict.set_item(k, field_type_to_py(py, v)?)?;
            }
            Ok(dict.into())
        }
        FieldType::Number(n) => match n {
            ekodb_client::NumberValue::Integer(i) => Ok(PyInt::new(py, *i).into()),
            ekodb_client::NumberValue::Float(f) => Ok(PyFloat::new(py, *f).into()),
            ekodb_client::NumberValue::Decimal(d) => decimal_to_py(py, &d.to_string()),
        },
        FieldType::Decimal(d) => decimal_to_py(py, &d.to_string()),
        FieldType::Binary(v) | FieldType::Bytes(v) => Ok(PyBytes::new(py, v).into()),
        FieldType::DateTime(dt) => {
            // Build a timezone-aware UTC datetime. fromtimestamp(..., tz=utc) is
            // robust across Python versions (unlike fromisoformat offset parsing
            // pre-3.11). Pass fractional seconds so sub-second precision survives.
            let datetime_mod = py.import("datetime")?;
            let utc = datetime_mod.getattr("timezone")?.getattr("utc")?;
            // total seconds as float, including the sub-second component
            let secs =
                dt.timestamp() as f64 + (dt.timestamp_subsec_nanos() as f64 / 1_000_000_000.0);
            let parsed = datetime_mod
                .getattr("datetime")?
                .call_method1("fromtimestamp", (secs, utc))?;
            Ok(parsed.into())
        }
        FieldType::UUID(u) => {
            let uuid_mod = py.import("uuid")?;
            let py_uuid = uuid_mod.getattr("UUID")?.call1((u.to_string(),))?;
            Ok(py_uuid.into())
        }
        FieldType::Duration(d) => {
            // std::time::Duration -> datetime.timedelta via total seconds (f64
            // preserves sub-second precision).
            let datetime_mod = py.import("datetime")?;
            let kwargs = PyDict::new(py);
            kwargs.set_item("seconds", d.as_secs_f64())?;
            let td = datetime_mod.getattr("timedelta")?.call((), Some(&kwargs))?;
            Ok(td.into())
        }
        FieldType::Set(items) => {
            // Try to build a Python set; fall back to a list if any item is unhashable.
            let py_items = PyList::empty(py);
            for item in items {
                py_items.append(field_type_to_py(py, item)?)?;
            }
            match pyo3::types::PySet::new(py, py_items.iter()) {
                Ok(set) => Ok(set.into()),
                Err(_) => Ok(py_items.into()),
            }
        }
        FieldType::Vector(items) => {
            let list = PyList::empty(py);
            for item in items {
                list.append(field_type_to_py(py, item)?)?;
            }
            Ok(list.into())
        }
    }
}

/// Build a Python `decimal.Decimal` from a decimal string, preserving precision.
fn decimal_to_py(py: Python, s: &str) -> PyResult<Py<PyAny>> {
    let decimal_mod = py.import("decimal")?;
    let dec = decimal_mod.getattr("Decimal")?.call1((s,))?;
    Ok(dec.into())
}

/// The dict every batch write returns: `successful` holds the IDs the server
/// wrote, and `failed` holds each refused row as `{"id": <str or None>,
/// "error": <str>}`. This matches the TypeScript client's `BatchOperationResult`,
/// so a refused row is never mistaken for a written one.
fn batch_result_to_dict(py: Python, result: &RustBatchResult) -> PyResult<Py<PyAny>> {
    let dict = PyDict::new(py);
    dict.set_item("successful", PyList::new(py, &result.successful)?)?;
    let failed = PyList::empty(py);
    for failure in &result.failed {
        let entry = PyDict::new(py);
        entry.set_item("id", failure.id.as_deref())?;
        entry.set_item("error", failure.error.as_str())?;
        failed.append(entry)?;
    }
    dict.set_item("failed", failed)?;
    Ok(dict.into())
}

/// Convert Rust Record to Python dict
fn record_to_dict(py: Python, record: &RustRecord) -> PyResult<Py<PyAny>> {
    let dict = PyDict::new(py);

    for (key, value) in record.iter() {
        dict.set_item(key, field_type_to_py(py, value)?)?;
    }

    Ok(dict.into())
}

/// Convert JSON value to Python dict
fn json_to_pydict(py: Python, value: &serde_json::Value) -> PyResult<Py<PyAny>> {
    match value {
        serde_json::Value::Null => Ok(py.None()),
        serde_json::Value::Bool(b) => Ok(PyBool::new(py, *b).as_borrowed().to_owned().into()),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(PyInt::new(py, i).into())
            } else if let Some(f) = n.as_f64() {
                Ok(PyFloat::new(py, f).into())
            } else {
                Ok(py.None())
            }
        }
        serde_json::Value::String(s) => Ok(PyString::new(py, s).into()),
        serde_json::Value::Array(arr) => {
            let list = PyList::empty(py);
            for item in arr {
                list.append(json_to_pydict(py, item)?)?;
            }
            Ok(list.into())
        }
        serde_json::Value::Object(obj) => {
            let dict = PyDict::new(py);
            for (k, v) in obj {
                dict.set_item(k, json_to_pydict(py, v)?)?;
            }
            Ok(dict.into())
        }
    }
}

/// A function definition's `run_as` is absent, `None`, `"caller"` or `"author"`. Anything else is
/// refused here, because [`pydict_to_json`] writes a value JSON cannot hold as null, which would
/// read as unset and run the function under the server's default.
fn check_run_as(definition: &Bound<'_, PyDict>) -> PyResult<()> {
    let Some(value) = definition.get_item("run_as")? else {
        return Ok(());
    };
    if value.is_none() {
        return Ok(());
    }
    match value.extract::<String>().as_deref() {
        Ok("caller") | Ok("author") => Ok(()),
        _ => Err(PyValueError::new_err(
            "run_as must be \"caller\" or \"author\"",
        )),
    }
}

/// Convert Python dict to JSON value
fn pydict_to_json(py: Python, dict: &Bound<'_, PyDict>) -> PyResult<serde_json::Value> {
    use pyo3::types::{PyBool, PyFloat, PyInt, PyString};

    let mut map = serde_json::Map::new();
    for (key, value) in dict.iter() {
        let key_str: String = key.extract()?;
        let json_value = if value.is_none() {
            serde_json::Value::Null
        } else if let Ok(b) = value.cast::<PyBool>() {
            serde_json::Value::Bool(b.is_true())
        } else if let Ok(i) = value.cast::<PyInt>() {
            serde_json::Value::Number(serde_json::Number::from(i.extract::<i64>()?))
        } else if let Ok(f) = value.cast::<PyFloat>() {
            serde_json::Number::from_f64(f.value())
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null)
        } else if let Ok(s) = value.cast::<PyString>() {
            serde_json::Value::String(s.extract()?)
        } else if let Ok(list) = value.cast::<PyList>() {
            let mut arr = Vec::new();
            for item in list {
                if let Ok(d) = item.cast::<PyDict>() {
                    arr.push(pydict_to_json(py, d)?);
                } else {
                    // Try to extract as primitive
                    arr.push(if item.is_none() {
                        serde_json::Value::Null
                    } else if let Ok(s) = item.extract::<String>() {
                        serde_json::Value::String(s)
                    } else if let Ok(i) = item.extract::<i64>() {
                        serde_json::Value::Number(serde_json::Number::from(i))
                    } else if let Ok(f) = item.extract::<f64>() {
                        serde_json::Number::from_f64(f)
                            .map(serde_json::Value::Number)
                            .unwrap_or(serde_json::Value::Null)
                    } else if let Ok(b) = item.extract::<bool>() {
                        serde_json::Value::Bool(b)
                    } else {
                        serde_json::Value::Null
                    });
                }
            }
            serde_json::Value::Array(arr)
        } else if let Ok(d) = value.cast::<PyDict>() {
            pydict_to_json(py, d)?
        } else {
            serde_json::Value::Null
        };
        map.insert(key_str, json_value);
    }
    Ok(serde_json::Value::Object(map))
}

/// Convert Python dict to FieldType map
fn pydict_to_fieldtype_map(
    py: Python,
    dict: &Bound<'_, PyDict>,
) -> PyResult<std::collections::HashMap<String, FieldType>> {
    let json = pydict_to_json(py, dict)?;
    serde_json::from_value(json)
        .map_err(|e| PyValueError::new_err(format!("Failed to convert to FieldType map: {}", e)))
}

/// A snapshot of an ekoDB /api/health probe (mirrors the other clients).
///
/// Degraded-tolerant: a reachable server that reports "degraded" has
/// reachable=True; an unreachable/unparseable probe yields reachable=False,
/// status="unknown". A non-empty string status is preserved verbatim; a
/// missing/odd status on a reachable body fails safe to "degraded".
#[pyclass(name = "HealthStatus", skip_from_py_object)]
#[derive(Clone)]
struct PyHealthStatus {
    reachable: bool,
    status: String,
    integrity_ok: bool,
    detail: Option<serde_json::Value>,
}

impl PyHealthStatus {
    fn from_core(hs: ekodb_client::HealthStatus) -> Self {
        PyHealthStatus {
            reachable: hs.reachable,
            status: hs.status,
            integrity_ok: hs.integrity_ok,
            detail: hs.detail,
        }
    }
}

#[pymethods]
impl PyHealthStatus {
    #[getter]
    fn reachable(&self) -> bool {
        self.reachable
    }

    #[getter]
    fn status(&self) -> String {
        self.status.clone()
    }

    #[getter]
    fn integrity_ok(&self) -> bool {
        self.integrity_ok
    }

    /// The full parsed /api/health body, or None. Not included in `to_dict()`
    /// (it can carry internal metrics / collection names); read it directly when
    /// you need the raw body.
    #[getter]
    fn detail(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        match &self.detail {
            Some(v) => json_to_pydict(py, v),
            None => Ok(py.None()),
        }
    }

    /// A safe summary dict `{reachable, status, integrity_ok}` that excludes
    /// `detail`, matching the serialized form of the other clients.
    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        d.set_item("reachable", self.reachable)?;
        d.set_item("status", &self.status)?;
        d.set_item("integrity_ok", self.integrity_ok)?;
        Ok(d)
    }

    fn __repr__(&self) -> String {
        format!(
            "HealthStatus(reachable={}, status='{}', integrity_ok={})",
            self.reachable, self.status, self.integrity_ok
        )
    }
}

/// Interpret a parsed /api/health body per the shared health contract.
///
/// Args:
///     body: The /api/health response as a dict.
/// Returns:
///     A HealthStatus snapshot.
#[pyfunction]
fn parse_health_status(py: Python<'_>, body: &Bound<'_, PyDict>) -> PyResult<PyHealthStatus> {
    let value = pydict_to_json(py, body)?;
    Ok(PyHealthStatus::from_core(
        ekodb_client::parse_health_status(&value),
    ))
}

/// ekoDB Python module
#[pymodule]
fn _ekodb_client(m: &Bound<'_, PyModule>) -> PyResult<()> {
    admin::register(m)?;
    m.add_class::<Client>()?;
    m.add_class::<WebSocketClient>()?;
    m.add_class::<SubscriptionReceiver>()?;
    m.add_class::<ChatStreamReceiver>()?;
    m.add_class::<RateLimitInfo>()?;
    m.add_class::<SerializationFormat>()?;
    m.add_class::<PyHealthStatus>()?;
    m.add("RateLimitError", m.py().get_type::<RateLimitError>())?;
    m.add("ApiError", m.py().get_type::<ApiError>())?;
    m.add_function(wrap_pyfunction!(extract_record_id, m)?)?;
    m.add_function(wrap_pyfunction!(parse_health_status, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    // These tests require a real Python interpreter. Run with:
    //   cargo test --no-default-features --features rustls,test-support
    // (test-support enables pyo3/auto-initialize; default-off extension-module
    //  is skipped so libpython is linked.)

    /// Helper: assert a Python value round-trips py -> FieldType -> py unchanged,
    /// returning the FieldType for variant assertions.
    fn to_field(py: Python, code: &str) -> FieldType {
        let val = py
            .eval(&std::ffi::CString::new(code).unwrap(), None, None)
            .unwrap_or_else(|e| panic!("eval {code} failed: {e}"));
        py_to_field_type(&val).unwrap_or_else(|e| panic!("py_to_field_type({code}) failed: {e}"))
    }

    /// Name of a `FieldType` variant for assertion messages. Only the variant is
    /// reported, never its payload: a mismatch needs to say which type came back,
    /// and a value that is a credential or an id does not belong in test output.
    fn variant_name(ft: &FieldType) -> &'static str {
        match ft {
            FieldType::String(_) => "String",
            FieldType::Integer(_) => "Integer",
            FieldType::Float(_) => "Float",
            FieldType::Number(_) => "Number",
            FieldType::Boolean(_) => "Boolean",
            FieldType::Object(_) => "Object",
            FieldType::Array(_) => "Array",
            FieldType::Set(_) => "Set",
            FieldType::Vector(_) => "Vector",
            FieldType::DateTime(_) => "DateTime",
            FieldType::UUID(_) => "UUID",
            FieldType::Decimal(_) => "Decimal",
            FieldType::Duration(_) => "Duration",
            FieldType::Binary(_) => "Binary",
            FieldType::Bytes(_) => "Bytes",
            FieldType::Null => "Null",
        }
    }

    /// #414: a WebSocket text search sends its field list as `search_fields`, and options always
    /// carry `language`, which the server's options type requires.
    #[test]
    fn ws_text_search_sends_search_fields() {
        let payload = ws_text_search_payload("docs", "alpha", Some(vec!["title".into()]), Some(5));
        assert_eq!(
            payload,
            serde_json::json!({
                "collection": "docs",
                "query": "alpha",
                "options": {"search_fields": ["title"], "limit": 5, "language": "english"},
            })
        );
        assert_eq!(
            ws_text_search_payload("docs", "alpha", None, Some(3))["options"],
            serde_json::json!({"limit": 3, "language": "english"}),
            "a limit alone still carries language"
        );
        assert_eq!(
            ws_text_search_payload("docs", "alpha", None, None),
            serde_json::json!({"collection": "docs", "query": "alpha"}),
            "no options when none are given"
        );
    }

    /// #415: with no schema, a WebSocket create sends one with an empty `fields`. Control: a
    /// given schema is sent as given.
    #[test]
    fn ws_create_collection_without_a_schema_sends_empty_fields() {
        assert_eq!(
            ws_create_collection_payload("c", None).unwrap(),
            serde_json::json!({"name": "c", "schema": {"fields": {}}})
        );
        let schema = serde_json::json!({"fields": {"a": {"field_type": "String"}}});
        assert_eq!(
            ws_create_collection_payload("c", Some(schema.clone())).unwrap(),
            serde_json::json!({"name": "c", "schema": schema})
        );
    }

    /// #416: a dict sort becomes the server's list, in the dict's order, with each direction
    /// mapped. A direction that is not one is refused.
    #[test]
    fn a_dict_sort_becomes_the_servers_list() {
        let list = sort_pairs_to_list(vec![
            ("b".into(), serde_json::json!("desc")),
            ("a".into(), serde_json::json!("ASC")),
            ("c".into(), serde_json::json!(false)),
        ])
        .expect("a valid sort");
        assert_eq!(
            list,
            serde_json::json!([
                {"field": "b", "ascending": false},
                {"field": "a", "ascending": true},
                {"field": "c", "ascending": false},
            ])
        );
        assert!(sort_pairs_to_list(vec![("a".into(), serde_json::json!("up"))]).is_err());
    }

    /// #416, through the Python-facing conversion: a dict, a list of the server's entries, and a
    /// list or tuple of `(field, direction)` pairs all become the server's list, in order.
    #[test]
    fn a_python_sort_becomes_the_servers_list() {
        Python::attach(|py| {
            let expected = serde_json::json!([
                {"field": "b", "ascending": false},
                {"field": "a", "ascending": true},
            ]);
            let dict = PyDict::new(py);
            dict.set_item("b", "desc").unwrap();
            dict.set_item("a", true).unwrap();
            assert_eq!(ws_query_sort(dict.as_any()).unwrap(), expected, "a dict");

            let entries = PyList::empty(py);
            for (field, ascending) in [("b", false), ("a", true)] {
                let entry = PyDict::new(py);
                entry.set_item("field", field).unwrap();
                entry.set_item("ascending", ascending).unwrap();
                entries.append(entry).unwrap();
            }
            assert_eq!(
                ws_query_sort(entries.as_any()).unwrap(),
                expected,
                "server entries"
            );

            let pairs = PyList::empty(py);
            pairs
                .append(PyTuple::new(py, ["b", "desc"]).unwrap())
                .unwrap();
            pairs
                .append(("a", true).into_pyobject(py).unwrap())
                .unwrap();
            assert_eq!(ws_query_sort(pairs.as_any()).unwrap(), expected, "pairs");
            let tuple = PyTuple::new(
                py,
                [
                    PyTuple::new(py, ["b", "desc"]).unwrap(),
                    PyTuple::new(py, ["a", "asc"]).unwrap(),
                ],
            )
            .unwrap();
            assert_eq!(
                ws_query_sort(tuple.as_any()).unwrap(),
                expected,
                "a tuple of pairs"
            );
        });
    }

    /// #416: a sort the server cannot read is refused with a message naming the entry, never sent
    /// with a null or a bare string in it.
    #[test]
    fn a_python_sort_of_another_shape_is_refused() {
        Python::attach(|py| {
            let refused = |sort: &Bound<'_, PyAny>, needle: &str| {
                let err = ws_query_sort(sort).expect_err("refused");
                let text = err.to_string();
                assert!(
                    text.contains(needle),
                    "{text:?} does not contain {needle:?}"
                );
            };
            let bare = PyList::empty(py);
            bare.append("name").unwrap();
            refused(bare.as_any(), "sort[0]");
            let triple = PyList::empty(py);
            triple
                .append(PyTuple::new(py, ["a", "asc", "x"]).unwrap())
                .unwrap();
            refused(triple.as_any(), "sort[0]");
            let extra = PyDict::new(py);
            extra.set_item("field", "a").unwrap();
            extra.set_item("ascending", true).unwrap();
            extra.set_item("nulls", "last").unwrap();
            let with_extra = PyList::empty(py);
            with_extra.append(extra).unwrap();
            refused(with_extra.as_any(), "sort[0]");
            let not_bool = PyDict::new(py);
            not_bool.set_item("field", "a").unwrap();
            not_bool.set_item("ascending", "yes").unwrap();
            let with_not_bool = PyList::empty(py);
            with_not_bool.append(not_bool).unwrap();
            refused(with_not_bool.as_any(), "sort[0]");
            let unknown = PyDict::new(py);
            unknown.set_item("a", "up").unwrap();
            refused(unknown.as_any(), "must be");
            refused(PyString::new(py, "name").as_any(), "sort must be");
            // The exception type is part of the contract: a structural problem is a TypeError and an
            // unknown direction a ValueError.
            let error_of = |sort: &Bound<'_, PyAny>| ws_query_sort(sort).expect_err("refused");
            assert!(error_of(bare.as_any()).is_instance_of::<pyo3::exceptions::PyTypeError>(py));
            // Every other structural shape is a TypeError too: a three-item pair, an entry with an
            // extra key, a top-level string, and a mapping keyed by something that is not a field name.
            assert!(error_of(triple.as_any()).is_instance_of::<pyo3::exceptions::PyTypeError>(py));
            assert!(
                error_of(with_extra.as_any()).is_instance_of::<pyo3::exceptions::PyTypeError>(py)
            );
            assert!(error_of(PyString::new(py, "name").as_any())
                .is_instance_of::<pyo3::exceptions::PyTypeError>(py));
            let int_key = PyDict::new(py);
            int_key.set_item(1, "asc").unwrap();
            assert!(error_of(int_key.as_any()).is_instance_of::<pyo3::exceptions::PyTypeError>(py));
            // A wrong-typed `ascending` in an entry is a structural problem, so a TypeError.
            assert!(error_of(with_not_bool.as_any())
                .is_instance_of::<pyo3::exceptions::PyTypeError>(py));
            assert!(error_of(unknown.as_any()).is_instance_of::<pyo3::exceptions::PyValueError>(py));
            // The list form takes the same ValueError for an unknown direction.
            let unknown_pair = PyList::empty(py);
            unknown_pair
                .append(PyTuple::new(py, ["a", "up"]).unwrap())
                .unwrap();
            refused(unknown_pair.as_any(), "must be");
            assert!(error_of(unknown_pair.as_any())
                .is_instance_of::<pyo3::exceptions::PyValueError>(py));
            // A direction that is neither a string nor a bool is unrecognised: a ValueError in both forms.
            let int_direction = PyDict::new(py);
            int_direction.set_item("a", 1).unwrap();
            refused(int_direction.as_any(), "must be");
            assert!(error_of(int_direction.as_any())
                .is_instance_of::<pyo3::exceptions::PyValueError>(py));
            let int_pair = PyList::empty(py);
            int_pair
                .append(
                    PyTuple::new(
                        py,
                        [
                            PyString::new(py, "a").into_any(),
                            1_i64.into_pyobject(py).unwrap().into_any(),
                        ],
                    )
                    .unwrap(),
                )
                .unwrap();
            refused(int_pair.as_any(), "must be");
            assert!(
                error_of(int_pair.as_any()).is_instance_of::<pyo3::exceptions::PyValueError>(py)
            );
            // A direction that cannot be converted (a dict with a non-string key) is a ValueError too.
            let odd_direction = PyDict::new(py);
            odd_direction.set_item(1, "x").unwrap();
            let odd_dict = PyDict::new(py);
            odd_dict.set_item("a", &odd_direction).unwrap();
            assert!(
                error_of(odd_dict.as_any()).is_instance_of::<pyo3::exceptions::PyValueError>(py)
            );
            let odd_pair = PyList::empty(py);
            odd_pair
                .append(
                    PyTuple::new(
                        py,
                        [
                            PyString::new(py, "a").into_any(),
                            odd_direction.clone().into_any(),
                        ],
                    )
                    .unwrap(),
                )
                .unwrap();
            assert!(
                error_of(odd_pair.as_any()).is_instance_of::<pyo3::exceptions::PyValueError>(py)
            );
        });
    }

    #[test]
    fn test_bytes_roundtrip() {
        Python::attach(|py| {
            let ft = to_field(py, "b'\\x00\\x01\\xff'");
            assert!(matches!(ft, FieldType::Binary(ref v) if v == &vec![0u8, 1, 255]));
            let back = field_type_to_py(py, &ft).unwrap();
            let bound = back.bind(py);
            assert!(bound.is_instance_of::<PyBytes>());
            let bytes = bound.cast::<PyBytes>().unwrap();
            assert_eq!(bytes.as_bytes(), &[0u8, 1, 255]);
        });
    }

    #[test]
    fn test_bytearray_to_binary() {
        Python::attach(|py| {
            let ft = to_field(py, "bytearray(b'abc')");
            assert!(matches!(ft, FieldType::Binary(ref v) if v == &b"abc".to_vec()));
        });
    }

    #[test]
    fn test_datetime_roundtrip() {
        Python::attach(|py| {
            let code = "__import__('datetime').datetime(2024, 1, 2, 3, 4, 5, \
                        123456, tzinfo=__import__('datetime').timezone.utc)";
            let ft = to_field(py, code);
            let dt = match ft {
                FieldType::DateTime(d) => d,
                other => panic!("expected DateTime, got {}", variant_name(&other)),
            };
            assert_eq!(dt.to_rfc3339(), "2024-01-02T03:04:05.123456+00:00");

            // Round-trip back to Python and compare the timestamp.
            let back = field_type_to_py(py, &FieldType::DateTime(dt)).unwrap();
            let bound = back.bind(py);
            let dt_mod = py.import("datetime").unwrap();
            let dt_cls = dt_mod.getattr("datetime").unwrap();
            assert!(bound.is_instance(&dt_cls).unwrap());
            let ts: f64 = bound.call_method0("timestamp").unwrap().extract().unwrap();
            assert!((ts - dt.timestamp() as f64 - 0.123456).abs() < 1e-3);
            // tzinfo must be set (timezone-aware)
            assert!(!bound.getattr("tzinfo").unwrap().is_none());
        });
    }

    #[test]
    fn test_naive_datetime_treated_as_utc() {
        Python::attach(|py| {
            let code = "__import__('datetime').datetime(2024, 1, 2, 3, 4, 5)";
            let ft = to_field(py, code);
            match ft {
                FieldType::DateTime(d) => {
                    assert_eq!(d.to_rfc3339(), "2024-01-02T03:04:05+00:00")
                }
                other => panic!("expected DateTime, got {}", variant_name(&other)),
            }
        });
    }

    #[test]
    fn test_uuid_roundtrip() {
        Python::attach(|py| {
            let code = "__import__('uuid').UUID('12345678-1234-5678-1234-567812345678')";
            let ft = to_field(py, code);
            let u = match ft {
                FieldType::UUID(u) => u,
                other => panic!("expected UUID, got {}", variant_name(&other)),
            };
            assert_eq!(u.to_string(), "12345678-1234-5678-1234-567812345678");

            let back = field_type_to_py(py, &FieldType::UUID(u)).unwrap();
            let bound = back.bind(py);
            let uuid_cls = py.import("uuid").unwrap().getattr("UUID").unwrap();
            assert!(bound.is_instance(&uuid_cls).unwrap());
            let s: String = bound.str().unwrap().extract().unwrap();
            assert_eq!(s, "12345678-1234-5678-1234-567812345678");
        });
    }

    #[test]
    fn test_decimal_roundtrip_preserves_precision() {
        Python::attach(|py| {
            let code = "__import__('decimal').Decimal('123.456000789')";
            let ft = to_field(py, code);
            let d = match ft {
                FieldType::Decimal(d) => d,
                other => panic!("expected Decimal, got {}", variant_name(&other)),
            };
            assert_eq!(d, rust_decimal::Decimal::from_str("123.456000789").unwrap());

            let back = field_type_to_py(py, &FieldType::Decimal(d)).unwrap();
            let bound = back.bind(py);
            let dec_cls = py.import("decimal").unwrap().getattr("Decimal").unwrap();
            assert!(bound.is_instance(&dec_cls).unwrap());
            let s: String = bound.str().unwrap().extract().unwrap();
            assert_eq!(s, "123.456000789");
        });
    }

    #[test]
    fn test_number_decimal_read_path() {
        Python::attach(|py| {
            // FieldType::Number(Decimal) should also surface as a Python Decimal.
            let d = rust_decimal::Decimal::from_str("9.99").unwrap();
            let back = field_type_to_py(
                py,
                &FieldType::Number(ekodb_client::NumberValue::Decimal(d)),
            )
            .unwrap();
            let bound = back.bind(py);
            let dec_cls = py.import("decimal").unwrap().getattr("Decimal").unwrap();
            assert!(bound.is_instance(&dec_cls).unwrap());
            let s: String = bound.str().unwrap().extract().unwrap();
            assert_eq!(s, "9.99");
        });
    }

    #[test]
    fn test_number_int_and_float_read_path() {
        Python::attach(|py| {
            let i = field_type_to_py(
                py,
                &FieldType::Number(ekodb_client::NumberValue::Integer(7)),
            )
            .unwrap();
            assert_eq!(i.bind(py).extract::<i64>().unwrap(), 7);
            let f = field_type_to_py(
                py,
                &FieldType::Number(ekodb_client::NumberValue::Float(1.5)),
            )
            .unwrap();
            assert_eq!(f.bind(py).extract::<f64>().unwrap(), 1.5);
        });
    }

    #[test]
    fn test_duration_read_path() {
        Python::attach(|py| {
            let d = std::time::Duration::from_millis(1500);
            let back = field_type_to_py(py, &FieldType::Duration(d)).unwrap();
            let bound = back.bind(py);
            let td_cls = py.import("datetime").unwrap().getattr("timedelta").unwrap();
            assert!(bound.is_instance(&td_cls).unwrap());
            let secs: f64 = bound
                .call_method0("total_seconds")
                .unwrap()
                .extract()
                .unwrap();
            assert!((secs - 1.5).abs() < 1e-9);
        });
    }

    #[test]
    fn test_set_roundtrip() {
        Python::attach(|py| {
            let ft = to_field(py, "{1, 2, 3}");
            let items = match &ft {
                FieldType::Set(items) => items,
                other => panic!("expected Set, got {}", variant_name(other)),
            };
            assert_eq!(items.len(), 3);

            let back = field_type_to_py(py, &ft).unwrap();
            let bound = back.bind(py);
            assert!(bound.is_instance_of::<pyo3::types::PySet>());
            assert_eq!(bound.len().unwrap(), 3);
        });
    }

    #[test]
    fn test_frozenset_to_set() {
        Python::attach(|py| {
            let ft = to_field(py, "frozenset({'a', 'b'})");
            assert!(matches!(ft, FieldType::Set(ref items) if items.len() == 2));
        });
    }

    #[test]
    fn test_set_with_unhashable_falls_back_to_list() {
        Python::attach(|py| {
            // A Set whose converted items are unhashable (dicts) must become a list.
            let mut obj = std::collections::HashMap::new();
            obj.insert("k".to_string(), FieldType::Integer(1));
            let ft = FieldType::Set(vec![FieldType::Object(obj)]);
            let back = field_type_to_py(py, &ft).unwrap();
            let bound = back.bind(py);
            assert!(bound.is_instance_of::<PyList>());
            assert_eq!(bound.len().unwrap(), 1);
        });
    }

    #[test]
    fn test_vector_read_path() {
        Python::attach(|py| {
            let ft = FieldType::Vector(vec![
                FieldType::Float(1.0),
                FieldType::Float(2.0),
                FieldType::Float(3.0),
            ]);
            let back = field_type_to_py(py, &ft).unwrap();
            let bound = back.bind(py);
            assert!(bound.is_instance_of::<PyList>());
            assert_eq!(bound.len().unwrap(), 3);
            let first: f64 = bound.get_item(0).unwrap().extract().unwrap();
            assert_eq!(first, 1.0);
        });
    }

    #[test]
    fn test_scalars_still_work() {
        Python::attach(|py| {
            assert!(matches!(to_field(py, "True"), FieldType::Boolean(true)));
            assert!(matches!(to_field(py, "42"), FieldType::Integer(42)));
            assert!(matches!(to_field(py, "'hi'"), FieldType::String(ref s) if s == "hi"));
            assert!(matches!(to_field(py, "None"), FieldType::Null));
            assert!(matches!(to_field(py, "[1, 2]"), FieldType::Array(_)));
            assert!(matches!(to_field(py, "{'a': 1}"), FieldType::Object(_)));
        });
    }

    // ---- Ticket #123: map_client_err ----

    #[test]
    fn test_map_client_err_ratelimit_maps_to_ratelimit_error() {
        Python::attach(|py| {
            let err = map_client_err(
                "Insert failed",
                ekodb_client::Error::RateLimit {
                    retry_after_secs: 42,
                },
            );
            // It must be a RateLimitError, not a generic RuntimeError.
            assert!(err.is_instance_of::<RateLimitError>(py));
            assert!(!err.is_instance_of::<PyRuntimeError>(py));
            // And it must carry retry_after as the first arg.
            let value = err.value(py);
            let args = value.getattr("args").unwrap();
            let retry: u64 = args.get_item(0).unwrap().extract().unwrap();
            assert_eq!(retry, 42);
            // The named attribute carries the same value (#395).
            let named: u64 = value
                .getattr("retry_after_secs")
                .unwrap()
                .extract()
                .unwrap();
            assert_eq!(named, 42);
            let status: u16 = value.getattr("status").unwrap().extract().unwrap();
            assert_eq!(status, 429);
        });
    }

    #[test]
    fn test_map_client_err_http_statuses_map_to_api_error() {
        Python::attach(|py| {
            let cases = [
                (
                    ekodb_client::Error::api(409, "conflict"),
                    409u16,
                    "conflict",
                ),
                (ekodb_client::Error::api(500, "boom"), 500, "boom"),
                (ekodb_client::Error::NotFound, 404, "Record not found"),
                (
                    ekodb_client::Error::ServiceUnavailable("busy".to_string()),
                    503,
                    "busy",
                ),
                (
                    ekodb_client::Error::TokenExpired,
                    401,
                    "Token expired, please refresh",
                ),
            ];
            for (error, want_status, want_message) in cases {
                let err = map_client_err("Find failed", error);
                assert!(err.is_instance_of::<ApiError>(py));
                // Still a RuntimeError, so existing handlers keep catching it.
                assert!(err.is_instance_of::<PyRuntimeError>(py));
                assert!(!err.is_instance_of::<RateLimitError>(py));
                let value = err.value(py);
                let status: u16 = value.getattr("status").unwrap().extract().unwrap();
                assert_eq!(status, want_status);
                let message: String = value.getattr("message").unwrap().extract().unwrap();
                assert_eq!(message, want_message);
                let text = value.str().unwrap().to_string();
                assert!(text.starts_with("Find failed: "), "text was: {text}");
            }
        });
    }

    #[test]
    fn test_map_client_err_transaction_error_carries_the_server_flag() {
        Python::attach(|py| {
            let cases = [
                (409u16, "write conflict", true),
                (400, "unique constraint violated", false),
            ];
            for (status, message, retryable) in cases {
                let err = map_client_err(
                    "Commit transaction failed",
                    ekodb_client::Error::Transaction {
                        code: status,
                        message: message.to_string(),
                        retryable,
                    },
                );
                assert!(err.is_instance_of::<ApiError>(py));
                assert!(err.is_instance_of::<PyRuntimeError>(py));
                let value = err.value(py);
                let got_status: u16 = value.getattr("status").unwrap().extract().unwrap();
                assert_eq!(got_status, status);
                let got_message: String = value.getattr("message").unwrap().extract().unwrap();
                assert_eq!(got_message, message);
                let got_retryable: bool = value.getattr("retryable").unwrap().extract().unwrap();
                assert_eq!(got_retryable, retryable);
            }
        });
    }

    #[test]
    fn test_map_client_err_retryable_follows_the_rust_error() {
        Python::attach(|py| {
            let busy = map_client_err(
                "Find failed",
                ekodb_client::Error::ServiceUnavailable("busy".to_string()),
            );
            let retryable: bool = busy
                .value(py)
                .getattr("retryable")
                .unwrap()
                .extract()
                .unwrap();
            assert!(retryable);
            let conflict = map_client_err("Find failed", ekodb_client::Error::api(409, "conflict"));
            let retryable: bool = conflict
                .value(py)
                .getattr("retryable")
                .unwrap()
                .extract()
                .unwrap();
            assert!(!retryable);
        });
    }

    #[test]
    fn test_with_attrs_raises_a_failed_setattr_instead_of_dropping_it() {
        Python::attach(|py| {
            let err = with_attrs(ApiError::new_err("boom"), |_| {
                Err(PyValueError::new_err("setattr failed"))
            });
            // The setattr failure replaces the exception; it is not swallowed.
            assert!(err.is_instance_of::<PyValueError>(py));
            assert!(!err.is_instance_of::<ApiError>(py));
            let text = err.value(py).str().unwrap().to_string();
            assert_eq!(text, "setattr failed");
        });
    }

    #[test]
    fn test_map_client_err_other_maps_to_runtime_error() {
        Python::attach(|py| {
            let err = map_client_err(
                "Find failed",
                ekodb_client::Error::Validation("boom".to_string()),
            );
            assert!(err.is_instance_of::<PyRuntimeError>(py));
            assert!(!err.is_instance_of::<RateLimitError>(py));
            // No HTTP status behind a validation error, so not an ApiError.
            assert!(!err.is_instance_of::<ApiError>(py));
            let msg = err.value(py).str().unwrap().to_string();
            assert!(msg.contains("Find failed"), "msg was: {msg}");
            assert!(msg.contains("boom"), "msg was: {msg}");
        });
    }
}
