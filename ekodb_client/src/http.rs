//! HTTP client implementation for ekoDB API

use crate::chat::{
    ChatMessageRequest, ChatResponse, ChatSessionResponse, CompactChatRequest, CompactChatResponse,
    CreateChatSessionRequest, EmbedRequest, EmbedResponse, GetMessagesQuery, ListSessionsQuery,
    ListSessionsResponse, MergeSessionsRequest, Models, RawCompletionRequest,
    RawCompletionResponse, ToggleForgottenRequest, UpdateMessageRequest, UpdateSessionRequest,
};
use crate::client::RateLimitInfo;
use crate::error::{Error, Result};
use crate::health::{HealthStatus, parse_health_status};
use crate::redirect;
use crate::retry::RetryPolicy;
use crate::schema::{CollectionMetadata, Schema, SchemaConstraintUpdate};
use crate::search::{DistinctValuesQuery, DistinctValuesResponse, SearchQuery, SearchResponse};
use crate::types::{
    FieldType, Query, QueryIndex, QueryIndexRequest, Record, RestoreCollectionResult,
    ScheduleStats, SerializationFormat,
};
use reqwest::{Response, StatusCode};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use url::Url;

/// The message of the error `count` returns when the server has no
/// `POST /api/count` route: an ekoDB server older than 0.84.0.
pub(crate) const COUNT_UNSUPPORTED_MESSAGE: &str =
    "count requires ekoDB server 0.84.0 or later (POST /api/count is not available on this server)";

/// Body for the single-field atomic action endpoint.
#[derive(Serialize, Deserialize, Clone)]
struct UpdateWithActionBody {
    field: String,
    value: FieldType,
}

/// HTTP client for making requests to ekoDB API
pub struct HttpClient {
    client: redirect::Client,
    base_url: Url,
    retry_policy: RetryPolicy,
    should_retry: bool,
    format: SerializationFormat,
}

impl HttpClient {
    /// Create a new HTTP client with specific serialization format
    pub fn new(
        base_url: &str,
        timeout: Duration,
        max_retries: u32,
        should_retry: bool,
        format: SerializationFormat,
    ) -> Result<Self> {
        // Use connect_timeout (not timeout) so streaming responses (SSE, WebSocket)
        // aren't killed mid-stream. The overall timeout would kill the entire request
        // including incremental streaming — connect_timeout only limits the initial
        // TCP connection phase.
        let client = crate::tls::http_client_builder()
            .connect_timeout(timeout)
            .gzip(true); // Enable automatic gzip decompression
        let client =
            redirect::Client::new(client, false).map_err(|e| Error::Connection(e.to_string()))?;

        let base_url = Url::parse(base_url)?;
        let retry_policy = RetryPolicy::new(max_retries);

        Ok(Self {
            client,
            base_url,
            retry_policy,
            should_retry,
            format,
        })
    }

    /// Structured, degraded-tolerant health snapshot. It never fails: an
    /// unreachable or unparseable probe, a refused redirect included, yields
    /// `{ reachable: false, status: Unknown }`.
    pub async fn health_status(&self) -> HealthStatus {
        self.probe_health()
            .await
            .unwrap_or_else(|_| HealthStatus::unreachable())
    }

    /// One health probe. Of its failures only a refused redirect is an error.
    pub(crate) async fn probe_health(&self) -> Result<HealthStatus> {
        let url = match self.base_url.join("/api/health") {
            Ok(u) => u,
            Err(_) => return Ok(HealthStatus::unreachable()),
        };
        let response = match self.client.get(url).send().await {
            Ok(r) => r,
            // The one API error a send reports: a refused redirect.
            Err(refused @ Error::Api { .. }) => return Err(refused),
            Err(_) => return Ok(HealthStatus::unreachable()),
        };
        if !response.status().is_success() {
            return Ok(HealthStatus::unreachable());
        }
        Ok(match response.json::<serde_json::Value>().await {
            Ok(body) => parse_health_status(&body),
            Err(_) => HealthStatus::unreachable(),
        })
    }

    /// Check if a path should use JSON instead of MessagePack
    /// Only CRUD operations (insert/update/delete/batch) support MessagePack
    /// Everything else (search, collections, kv, auth, chat) uses JSON
    fn should_use_json(path: &str) -> bool {
        // The action-sequence endpoint accepts JSON even though it lives under
        // the otherwise MessagePack-capable /api/update namespace.
        if path.starts_with("/api/update/sequence/") {
            return true;
        }

        // ONLY these operations support MessagePack
        let msgpack_paths = [
            "/api/insert/",
            "/api/batch/insert/",
            "/api/update/",
            "/api/batch/update/",
            "/api/delete/",
            "/api/batch/delete/",
        ];

        // Check if path starts with any MessagePack-supported operation
        for prefix in &msgpack_paths {
            if path.starts_with(prefix) {
                return false; // Use MessagePack
            }
        }

        // Everything else uses JSON
        true
    }

    /// Serialize data based on the client's format and path
    /// Only CRUD operations use MessagePack, everything else uses JSON
    fn serialize<T: Serialize>(&self, path: &str, data: &T) -> Result<Vec<u8>> {
        let use_json = Self::should_use_json(path) || self.format == SerializationFormat::Json;

        if use_json {
            serde_json::to_vec(data).map_err(Error::Serialization)
        } else {
            rmp_serde::to_vec(data)
                .map_err(|e| Error::Validation(format!("MessagePack serialization error: {}", e)))
        }
    }

    /// Deserialize data based on the client's format and path
    /// Only CRUD operations use MessagePack, everything else uses JSON
    fn deserialize<'a, T: Deserialize<'a>>(&self, path: &str, data: &'a [u8]) -> Result<T> {
        let use_json = Self::should_use_json(path) || self.format == SerializationFormat::Json;

        if use_json {
            serde_json::from_slice(data).map_err(Error::Serialization)
        } else {
            rmp_serde::from_slice(data)
                .map_err(|e| Error::Validation(format!("MessagePack deserialization error: {}", e)))
        }
    }

    /// Get content-type header for the current format and path
    fn content_type(&self, path: &str) -> &'static str {
        let use_json = Self::should_use_json(path) || self.format == SerializationFormat::Json;

        if use_json {
            "application/json"
        } else {
            "application/msgpack"
        }
    }

    /// Build an absolute API URL from already-decoded path segments, percent-encoding
    /// each segment for safe inclusion in the URL path.
    ///
    /// Transaction ids and savepoint names are caller-supplied and may contain
    /// characters that are reserved in a URL path (`/`, space, `?`, `#`, ...). Pushing
    /// them through `Url::path_segments_mut()` encodes each segment correctly for the
    /// path component (space becomes `%20`, not `+` as a query encoder would produce,
    /// and `/` becomes `%2F` so it can't be misread as a path separator).
    fn api_path_url(&self, segments: &[&str]) -> Result<Url> {
        let mut url = self.base_url.clone();
        {
            let mut path = url
                .path_segments_mut()
                .map_err(|_| Error::Connection("base URL cannot be a base".to_string()))?;
            // Reset to the origin so the api segments form an absolute path, matching
            // the behavior of `base_url.join("/api/...")` used elsewhere.
            path.clear();
            path.push("api");
            for seg in segments {
                path.push(seg);
            }
        }
        Ok(url)
    }

    /// Add format headers (Content-Type and Accept) to a request builder.
    /// Note: reqwest automatically handles gzip compression with the gzip feature enabled.
    fn add_format_headers(&self, path: &str, builder: redirect::Request) -> redirect::Request {
        let content_type = self.content_type(path);
        builder
            .header("Content-Type", content_type)
            .header("Accept", content_type)
        // Accept-Encoding is automatically handled by reqwest when gzip feature is enabled
    }

    /// Execute a request with optional retry logic
    async fn execute_with_retry<F, Fut, T>(&self, mut f: F) -> Result<T>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        if self.should_retry {
            self.retry_policy.execute(f).await
        } else {
            f().await
        }
    }

    /// Insert a record
    pub async fn insert(
        &self,
        collection: &str,
        mut record: Record,
        options: Option<crate::options::InsertOptions>,
        token: &str,
    ) -> Result<Record> {
        // Add TTL to record if specified
        if let Some(ref opts) = options {
            if let Some(ref ttl) = opts.ttl {
                record.insert("ttl".to_string(), serde_json::Value::String(ttl.clone()));
            }
        }

        // Path used only for content-type/format detection (matches the
        // `/api/insert/` prefix); query params are appended to the parsed URL
        // via `query_pairs_mut()` so reserved characters are encoded correctly.
        let url_path = "/api/insert/";
        let mut url = self.api_path_url(&["insert", collection])?;

        if let Some(ref opts) = options {
            let mut params = url.query_pairs_mut();
            if let Some(bypass) = opts.bypass_ripple {
                params.append_pair("bypass_ripple", &bypass.to_string());
            }
            if let Some(ref tx_id) = opts.transaction_id {
                params.append_pair("transaction_id", tx_id);
            }
            if let Some(bypass_cache) = opts.bypass_cache {
                params.append_pair("bypass_cache", &bypass_cache.to_string());
            }
        }

        let body = self.serialize(url_path, &record)?;

        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .post(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .body(body.clone())
                .send()
                .await?;

            self.handle_response(url_path, response).await
        })
        .await
    }

    /// Find records
    pub async fn find(
        &self,
        collection: &str,
        query: Query,
        token: &str,
        bypass_ripple: Option<bool>,
    ) -> Result<Vec<Record>> {
        let url_path = "/api/find/";
        let mut url = self.api_path_url(&["find", collection])?;
        if let Some(bypass) = bypass_ripple {
            url.query_pairs_mut()
                .append_pair("bypass_ripple", &bypass.to_string());
        }
        let body = self.serialize(url_path, &query)?;

        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .post(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .body(body.clone())
                .send()
                .await?;

            self.handle_response(url_path, response).await
        })
        .await
    }

    /// Find a record by ID
    pub async fn find_by_id(
        &self,
        collection: &str,
        id: &str,
        token: &str,
        bypass_ripple: Option<bool>,
    ) -> Result<Record> {
        let url_path = "/api/find/";
        let mut url = self.api_path_url(&["find", collection, id])?;
        if let Some(bypass) = bypass_ripple {
            url.query_pairs_mut()
                .append_pair("bypass_ripple", &bypass.to_string());
        }

        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .get(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .send()
                .await?;

            self.handle_response(url_path, response).await
        })
        .await
    }

    /// Find a record by ID returning only a projection of its fields.
    /// `select_fields` / `exclude_fields` are comma-joined into the
    /// `select_fields` / `exclude_fields` query params.
    pub async fn find_by_id_with_projection(
        &self,
        collection: &str,
        id: &str,
        select_fields: Option<&[String]>,
        exclude_fields: Option<&[String]>,
        token: &str,
    ) -> Result<Record> {
        let url_path = "/api/find/";
        let mut url = self.api_path_url(&["find", collection, id])?;
        // Build the query with proper percent-encoding so field names containing
        // reserved characters (',', '&', '=', spaces, …) round-trip correctly,
        // matching the URLSearchParams-based encoding the other clients use. The
        // comma-joined value is the wire format the server expects; the comma is
        // percent-encoded here and decoded server-side before the split.
        {
            let mut pairs = url.query_pairs_mut();
            if let Some(sel) = select_fields {
                if !sel.is_empty() {
                    pairs.append_pair("select_fields", &sel.join(","));
                }
            }
            if let Some(exc) = exclude_fields {
                if !exc.is_empty() {
                    pairs.append_pair("exclude_fields", &exc.join(","));
                }
            }
        }

        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .get(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .send()
                .await?;

            self.handle_response(url_path, response).await
        })
        .await
    }

    /// Update a record
    pub async fn update(
        &self,
        collection: &str,
        id: &str,
        record: Record,
        options: Option<crate::options::UpdateOptions>,
        token: &str,
    ) -> Result<Record> {
        // Path used only for content-type/format detection (matches the
        // `/api/update/` prefix); query params are appended to the parsed URL
        // via `query_pairs_mut()` so reserved characters are encoded correctly.
        let url_path = "/api/update/";
        let mut url = self.api_path_url(&["update", collection, id])?;

        if let Some(ref opts) = options {
            let mut params = url.query_pairs_mut();
            if let Some(bypass) = opts.bypass_ripple {
                params.append_pair("bypass_ripple", &bypass.to_string());
            }
            if let Some(ref tx_id) = opts.transaction_id {
                params.append_pair("transaction_id", tx_id);
            }
            if let Some(bypass_cache) = opts.bypass_cache {
                params.append_pair("bypass_cache", &bypass_cache.to_string());
            }
            if let Some(ref fields) = opts.select_fields {
                if !fields.is_empty() {
                    params.append_pair("select_fields", &fields.join(","));
                }
            }
            if let Some(ref fields) = opts.exclude_fields {
                if !fields.is_empty() {
                    params.append_pair("exclude_fields", &fields.join(","));
                }
            }
        }

        let body = self.serialize(url_path, &record)?;

        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .put(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .body(body.clone())
                .send()
                .await?;

            self.handle_response(url_path, response).await
        })
        .await
    }

    /// Apply an atomic field action to a single field of a record.
    ///
    /// Actions: increment, decrement, multiply, divide, modulo, push, pop,
    /// shift, unshift, remove, append, clear.
    pub async fn update_with_action(
        &self,
        collection: &str,
        id: &str,
        action: &str,
        field: &str,
        value: FieldType,
        token: &str,
    ) -> Result<Record> {
        let url_path = "/api/update/";
        let url = self.api_path_url(&["update", collection, id, "action", action])?;
        let body = self.serialize(
            url_path,
            &UpdateWithActionBody {
                field: field.to_string(),
                value,
            },
        )?;

        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .put(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .body(body.clone())
                .send()
                .await?;

            self.handle_response(url_path, response).await
        })
        .await
    }

    /// Apply a sequence of atomic field actions to a record in a single request.
    ///
    /// Each action is a tuple of (action_name, field_name, value).
    pub async fn update_with_action_sequence(
        &self,
        collection: &str,
        id: &str,
        actions: Vec<(String, String, FieldType)>,
        token: &str,
    ) -> Result<Record> {
        let url_path = "/api/update/sequence/";
        let url = self.api_path_url(&["update", "sequence", collection, id])?;
        let body = self.serialize(url_path, &actions)?;

        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .put(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .body(body.clone())
                .send()
                .await?;

            self.handle_response(url_path, response).await
        })
        .await
    }

    /// Delete a record
    pub async fn delete(
        &self,
        collection: &str,
        id: &str,
        token: &str,
        bypass_ripple: Option<bool>,
    ) -> Result<()> {
        let url_path = "/api/delete/";
        let mut url = self.api_path_url(&["delete", collection, id])?;
        if let Some(bypass) = bypass_ripple {
            url.query_pairs_mut()
                .append_pair("bypass_ripple", &bypass.to_string());
        }

        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .delete(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .send()
                .await?;

            // Server returns the deleted record; we validate the response
            // shape but discard the value.
            let _: Record = self.handle_response(url_path, response).await?;
            Ok(())
        })
        .await
    }

    /// Delete a record with options (bypass_ripple and/or a transaction_id for a
    /// staged, buffered transactional delete).
    pub async fn delete_with_options(
        &self,
        collection: &str,
        id: &str,
        token: &str,
        opts: &crate::options::DeleteOptions,
    ) -> Result<()> {
        // url_path is used only for content-type/format detection (it matches on the
        // `/api/delete/` prefix), so it carries the path without the query string. The
        // query parameters are appended to the parsed URL via `query_pairs_mut()` so
        // that values such as `transaction_id` are correctly percent-encoded (a value
        // containing `&`, space, or `=` would otherwise corrupt the query string).
        let url_path = "/api/delete/";
        let mut url = self.api_path_url(&["delete", collection, id])?;
        {
            let mut query = url.query_pairs_mut();
            if let Some(bypass) = opts.bypass_ripple {
                query.append_pair("bypass_ripple", &bypass.to_string());
            }
            if let Some(ref tx) = opts.transaction_id {
                query.append_pair("transaction_id", tx);
            }
        }

        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .delete(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .send()
                .await?;
            let _: Record = self.handle_response(url_path, response).await?;
            Ok(())
        })
        .await
    }

    /// Restore a deleted record from trash
    pub async fn restore_deleted(&self, collection: &str, id: &str, token: &str) -> Result<bool> {
        let url_path = "/api/trash/";
        let url = self.api_path_url(&["trash", collection, id])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .send()
                .await?;

            let result: serde_json::Value = self.handle_response(url_path, response).await?;
            Ok(result
                .get("restored")
                .and_then(|v| v.as_bool())
                .unwrap_or(false))
        })
        .await
    }

    /// Restore all deleted records in a collection from trash, returning both
    /// counts the server reports.
    pub async fn restore_collection(
        &self,
        collection: &str,
        token: &str,
    ) -> Result<RestoreCollectionResult> {
        let url_path = "/api/trash/";
        let url = self.api_path_url(&["trash", collection])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .send()
                .await?;

            let result: serde_json::Value = self.handle_response(url_path, response).await?;
            Ok(RestoreCollectionResult {
                cleared_count: result
                    .get("cleared_count")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize,
                records_restored: result
                    .get("records_restored")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as usize),
            })
        })
        .await
    }

    /// Batch insert records
    pub async fn batch_insert(
        &self,
        collection: &str,
        records: Vec<Record>,
        token: &str,
        bypass_ripple: Option<bool>,
        transaction_id: Option<&str>,
    ) -> Result<Vec<Record>> {
        let url_path = "/api/batch/insert/";
        let mut url = self.api_path_url(&["batch", "insert", collection])?;

        // `transaction_id` is a query param — the same way the single-record
        // insert carries it — appended via `query_pairs_mut()` so the value is
        // correctly percent-encoded. When set, the batch is staged into the
        // named MVCC transaction instead of committed immediately.
        if let Some(tx_id) = transaction_id {
            url.query_pairs_mut().append_pair("transaction_id", tx_id);
        }

        // Convert to the format the server expects
        #[derive(Serialize)]
        struct BatchInsertItem {
            data: Record,
            bypass_ripple: Option<bool>,
        }

        #[derive(Serialize)]
        struct BatchInsertQuery {
            inserts: Vec<BatchInsertItem>,
        }

        let batch_data = BatchInsertQuery {
            inserts: records
                .into_iter()
                .map(|r| BatchInsertItem {
                    data: r,
                    bypass_ripple,
                })
                .collect(),
        };

        #[derive(Deserialize)]
        struct BatchOperationResult {
            successful: Vec<String>,
            #[allow(dead_code)]
            failed: Vec<serde_json::Value>,
        }

        let body = self.serialize(url_path, &batch_data)?;

        let result: BatchOperationResult = self
            .execute_with_retry(|| async {
                let response = self
                    .add_format_headers(
                        url_path,
                        self.client
                            .post(url.clone())
                            .header("Authorization", format!("Bearer {}", token)),
                    )
                    .body(body.clone())
                    .send()
                    .await?;

                self.handle_response(url_path, response).await
            })
            .await?;

        // Convert IDs to Record objects with just the ID field
        Ok(result
            .successful
            .into_iter()
            .map(|id| {
                let mut record = Record::new();
                record.insert("id".to_string(), FieldType::String(id));
                record
            })
            .collect())
    }

    /// Batch update records
    pub async fn batch_update(
        &self,
        collection: &str,
        updates: Vec<(String, Record)>, // Vec of (id, record) pairs
        token: &str,
        bypass_ripple: Option<bool>,
        transaction_id: Option<&str>,
    ) -> Result<Vec<Record>> {
        let url_path = "/api/batch/update/";
        let mut url = self.api_path_url(&["batch", "update", collection])?;

        // `transaction_id` is a query param — mirrors single-record update.
        if let Some(tx_id) = transaction_id {
            url.query_pairs_mut().append_pair("transaction_id", tx_id);
        }

        // Convert to the format the server expects
        #[derive(Serialize)]
        struct BatchUpdateItem {
            #[serde(rename = "id")]
            id: String,
            data: Record,
            bypass_ripple: Option<bool>,
        }

        #[derive(Serialize)]
        struct BatchUpdateQuery {
            updates: Vec<BatchUpdateItem>,
        }

        let batch_data = BatchUpdateQuery {
            updates: updates
                .into_iter()
                .map(|(id, data)| BatchUpdateItem {
                    id,
                    data,
                    bypass_ripple,
                })
                .collect(),
        };

        #[derive(Deserialize)]
        struct BatchOperationResult {
            successful: Vec<String>,
            #[allow(dead_code)]
            failed: Vec<serde_json::Value>,
        }

        let body = self.serialize(url_path, &batch_data)?;

        let result: BatchOperationResult = self
            .execute_with_retry(|| async {
                let response = self
                    .add_format_headers(
                        url_path,
                        self.client
                            .put(url.clone())
                            .header("Authorization", format!("Bearer {}", token)),
                    )
                    .body(body.clone())
                    .send()
                    .await?;

                self.handle_response(url_path, response).await
            })
            .await?;

        // Convert IDs to Record objects with just the ID field
        Ok(result
            .successful
            .into_iter()
            .map(|id| {
                let mut record = Record::new();
                record.insert("id".to_string(), FieldType::String(id));
                record
            })
            .collect())
    }

    /// Batch delete records by IDs
    pub async fn batch_delete(
        &self,
        collection: &str,
        ids: Vec<String>,
        token: &str,
        bypass_ripple: Option<bool>,
        transaction_id: Option<&str>,
    ) -> Result<u64> {
        let url_path = "/api/batch/delete/";
        let mut url = self.api_path_url(&["batch", "delete", collection])?;

        // `transaction_id` is a query param — mirrors single-record delete.
        if let Some(tx_id) = transaction_id {
            url.query_pairs_mut().append_pair("transaction_id", tx_id);
        }

        // Convert to the format the server expects
        #[derive(Serialize)]
        struct BatchDeleteItem {
            #[serde(rename = "id")]
            id: String,
            bypass_ripple: Option<bool>,
        }

        #[derive(Serialize)]
        struct BatchDeleteQuery {
            deletes: Vec<BatchDeleteItem>,
        }

        let batch_data = BatchDeleteQuery {
            deletes: ids
                .into_iter()
                .map(|id| BatchDeleteItem { id, bypass_ripple })
                .collect(),
        };

        #[derive(Deserialize)]
        struct BatchOperationResult {
            successful: Vec<String>,
            #[allow(dead_code)]
            failed: Vec<serde_json::Value>,
        }

        let body = self.serialize(url_path, &batch_data)?;

        let result: BatchOperationResult = self
            .execute_with_retry(|| async {
                let response = self
                    .add_format_headers(
                        url_path,
                        self.client
                            .delete(url.clone())
                            .header("Authorization", format!("Bearer {}", token)),
                    )
                    .body(body.clone())
                    .send()
                    .await?;

                self.handle_response(url_path, response).await
            })
            .await?;

        Ok(result.successful.len() as u64)
    }

    /// List all collections
    pub async fn list_collections(&self, token: &str) -> Result<Vec<String>> {
        self.list_collections_inner(token, false).await
    }

    /// List collections, optionally excluding internal chat/system collections.
    pub async fn list_collections_filtered(
        &self,
        token: &str,
        exclude_internal: bool,
    ) -> Result<Vec<String>> {
        self.list_collections_inner(token, exclude_internal).await
    }

    /// Shared implementation for listing collections.
    async fn list_collections_inner(
        &self,
        token: &str,
        exclude_internal: bool,
    ) -> Result<Vec<String>> {
        let mut url = self.base_url.join("/api/collections")?;
        if exclude_internal {
            url.set_query(Some("exclude_internal=true"));
        }

        #[derive(Deserialize)]
        struct CollectionsResponse {
            collections: Vec<String>,
        }

        let response: CollectionsResponse = self
            .execute_with_retry(|| async {
                let response = self
                    .client
                    .get(url.clone())
                    .header("Authorization", format!("Bearer {}", token))
                    .header("Accept", "application/json")
                    .send()
                    .await?;

                Self::json_body(response).await
            })
            .await?;

        Ok(response.collections)
    }

    /// Delete a collection
    pub async fn delete_collection(&self, collection: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["collections", collection])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .delete(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            // Force JSON for metadata operations
            let _: serde_json::Value = Self::json_body(response).await?;
            Ok(())
        })
        .await
    }

    /// Create a query index with `POST /api/indexes/query/{collection}`.
    ///
    /// The server answers 201 with the index. A 409 means either the index already
    /// exists, or stored records already break a unique index (the message names the
    /// shared values); both surface as [`Error::Api`] with status 409 and the server's
    /// message. A duplicate-key refusal on insert is a 400 and is not retried.
    ///
    /// The create is sent once, outside the retry policy, as `commit_transaction` is:
    /// a create whose response is lost may already have built the index, and a re-sent
    /// create would answer 409 for an index that exists.
    pub async fn create_query_index(
        &self,
        collection: &str,
        request: &QueryIndexRequest,
        token: &str,
    ) -> Result<QueryIndex> {
        #[derive(Deserialize)]
        struct IndexResponse {
            index: QueryIndex,
        }

        let url = self.api_path_url(&["indexes", "query", collection])?;
        let body = serde_json::to_vec(request)?;

        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .body(body)
            .send()
            .await?;
        let answer: IndexResponse = Self::json_body(response).await?;

        Ok(answer.index)
    }

    /// List the query indexes on a collection with `GET /api/indexes/query/{collection}`.
    pub async fn list_query_indexes(
        &self,
        collection: &str,
        token: &str,
    ) -> Result<Vec<QueryIndex>> {
        #[derive(Deserialize)]
        struct ListResponse {
            indexes: Vec<QueryIndex>,
        }

        let url = self.api_path_url(&["indexes", "query", collection])?;

        let answer: ListResponse = self
            .execute_with_retry(|| async {
                let response = self
                    .client
                    .get(url.clone())
                    .header("Authorization", format!("Bearer {}", token))
                    .header("Accept", "application/json")
                    .send()
                    .await?;
                Self::json_body(response).await
            })
            .await?;

        Ok(answer.indexes)
    }

    /// Delete the query index covering `index_key` with
    /// `DELETE /api/indexes/query/{collection}/{index_key}`.
    ///
    /// The key is the index's fields joined with `+` (the field itself for a
    /// single-field index), which is how the server names an index.
    pub async fn delete_query_index(
        &self,
        collection: &str,
        index_key: &str,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["indexes", "query", collection, index_key])?;

        let _: serde_json::Value = self
            .execute_with_retry(|| async {
                let response = self
                    .client
                    .delete(url.clone())
                    .header("Authorization", format!("Bearer {}", token))
                    .header("Accept", "application/json")
                    .send()
                    .await?;
                Self::json_body(response).await
            })
            .await?;

        Ok(())
    }

    /// Count the records in a collection that match `filter` (every record
    /// when `filter` is `None`), with `POST /api/count/{collection}`.
    ///
    /// The server counts every match, so the answer is exact however many
    /// records match. The route is new in ekoDB server 0.84.0; an older server
    /// answers 404 for the unknown path, which becomes `Error::Api` with status
    /// 404 and [`COUNT_UNSUPPORTED_MESSAGE`]. The route itself has no 404
    /// answer, so every 404 here is that case. Every other failure maps as in
    /// `json_body`.
    pub async fn count(
        &self,
        collection: &str,
        filter: Option<&serde_json::Value>,
        token: &str,
    ) -> Result<usize> {
        #[derive(Serialize)]
        struct CountRequest<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            filter: Option<&'a serde_json::Value>,
        }

        #[derive(Deserialize)]
        struct CountResponse {
            count: usize,
        }

        let url = self.api_path_url(&["count", collection])?;
        let body = serde_json::to_vec(&CountRequest { filter })?;

        let answer: CountResponse = self
            .execute_with_retry(|| async {
                let response = self
                    .client
                    .post(url.clone())
                    .header("Authorization", format!("Bearer {}", token))
                    .header("Content-Type", "application/json")
                    .header("Accept", "application/json")
                    .body(body.clone())
                    .send()
                    .await?;

                if response.status() == StatusCode::NOT_FOUND {
                    return Err(Error::api(404, COUNT_UNSUPPORTED_MESSAGE));
                }
                // Force JSON for metadata operations
                Self::json_body(response).await
            })
            .await?;

        Ok(answer.count)
    }

    /// Set a key-value pair
    pub async fn kv_set(
        &self,
        key: &str,
        value: serde_json::Value,
        ttl: Option<&str>,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["kv", "set", key])?;

        #[derive(Serialize)]
        struct KvSetRequest {
            value: serde_json::Value,
            #[serde(skip_serializing_if = "Option::is_none")]
            ttl: Option<String>,
        }

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json") // KV uses JSON values
                .json(&KvSetRequest {
                    value: value.clone(),
                    ttl: ttl.map(|t| t.to_string()),
                })
                .send()
                .await?;

            // Force JSON for KV operations (stores serde_json::Value)
            let _: serde_json::Value = Self::json_body(response).await?;
            Ok(())
        })
        .await
    }

    /// Get a key-value pair
    pub async fn kv_get(&self, key: &str, token: &str) -> Result<Option<serde_json::Value>> {
        let url = self.api_path_url(&["kv", "get", key])?;

        #[derive(Deserialize)]
        struct KvGetResponse {
            value: Option<serde_json::Value>,
        }

        match self
            .execute_with_retry(|| async {
                let response = self
                    .client
                    .get(url.clone())
                    .header("Authorization", format!("Bearer {}", token))
                    .header("Accept", "application/json") // KV uses JSON values
                    .send()
                    .await?;

                // Force JSON for KV operations (stores serde_json::Value)
                Self::json_body::<KvGetResponse>(response).await
            })
            .await
        {
            Ok(response) => Ok(response.value),
            Err(Error::NotFound) => Ok(None), // Key doesn't exist, return None
            Err(e) => Err(e),
        }
    }

    /// Delete a key-value pair
    pub async fn kv_delete(&self, key: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["kv", "delete", key])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .delete(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json") // KV uses JSON values
                .send()
                .await?;

            // Force JSON for KV operations
            let _: serde_json::Value = Self::json_body(response).await?;
            Ok(())
        })
        .await
    }

    /// Clear the entire KV store (all keys in the namespace).
    pub async fn kv_clear(&self, token: &str) -> Result<()> {
        let url = self.base_url.join("/api/kv/clear")?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .delete(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            let _: serde_json::Value = Self::json_body(response).await?;
            Ok(())
        })
        .await
    }

    /// Check if a key exists in the KV store
    pub async fn kv_exists(&self, key: &str, token: &str) -> Result<bool> {
        match self.kv_get(key, token).await {
            Ok(Some(_)) => Ok(true),
            Ok(None) => Ok(false),
            Err(Error::NotFound) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Batch get multiple keys
    pub async fn kv_batch_get(&self, keys: Vec<String>, token: &str) -> Result<Vec<Record>> {
        let url = self.base_url.join("/api/kv/batch/get")?;

        #[derive(Serialize)]
        struct BatchGetRequest {
            keys: Vec<String>,
        }

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&BatchGetRequest { keys: keys.clone() })
                .send()
                .await?;

            let results: Vec<Record> = Self::json_body(response).await?;
            Ok(results)
        })
        .await
    }

    /// Batch set multiple key-value pairs
    pub async fn kv_batch_set(
        &self,
        keys: Vec<String>,
        values: Vec<Record>,
        ttl: Option<i64>,
        token: &str,
    ) -> Result<Vec<(String, bool)>> {
        let url = self.base_url.join("/api/kv/batch/set")?;

        #[derive(Serialize)]
        struct BatchSetRequest {
            keys: Vec<String>,
            values: Vec<Record>,
            #[serde(skip_serializing_if = "Option::is_none")]
            ttl: Option<i64>,
        }

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&BatchSetRequest {
                    keys: keys.clone(),
                    values: values.clone(),
                    ttl,
                })
                .send()
                .await?;

            let results: Vec<(String, bool)> = Self::json_body(response).await?;
            Ok(results)
        })
        .await
    }

    /// Batch delete multiple keys
    pub async fn kv_batch_delete(
        &self,
        keys: Vec<String>,
        token: &str,
    ) -> Result<Vec<(String, bool)>> {
        let url = self.base_url.join("/api/kv/batch/delete")?;

        #[derive(Serialize)]
        struct BatchDeleteRequest {
            keys: Vec<String>,
        }

        self.execute_with_retry(|| async {
            let response = self
                .client
                .delete(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&BatchDeleteRequest { keys: keys.clone() })
                .send()
                .await?;

            let results: Vec<(String, bool)> = Self::json_body(response).await?;
            Ok(results)
        })
        .await
    }

    /// Query/find KV entries with pattern matching
    pub async fn kv_find(
        &self,
        pattern: Option<&str>,
        include_expired: bool,
        token: &str,
    ) -> Result<Vec<serde_json::Value>> {
        let url = self.base_url.join("/api/kv/find")?;

        #[derive(Serialize)]
        struct KvFindRequest<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            pattern: Option<&'a str>,
            include_expired: bool,
        }

        let request = KvFindRequest {
            pattern,
            include_expired,
        };

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            let result: Vec<serde_json::Value> = Self::json_body(response).await?;
            Ok(result)
        })
        .await
    }

    // ========== Transaction Methods ==========
    //
    // Begin and status go through the normal retry policy and error mapping:
    // a refused begin never started a transaction and a status read changes
    // nothing, so sending either again is safe.
    //
    // The calls that act on an existing transaction (commit, rollback, and the
    // three savepoint calls) are different. Their routes answer a failure with
    // `{"error": "...", "transaction_id": "...", "retryable": <bool>}`, which
    // `transaction_ok` turns into `Error::Transaction`, and they are sent
    // exactly once, outside the retry policy. A failed commit has already
    // discarded its transaction when the server answers, so a re-sent call can
    // only come back 404 and hide the real cause. `retryable: true` tells the
    // caller to begin a new transaction and run the work again; it is never a
    // reason for the client to re-send the call. A 401 is still
    // `TokenExpired`, which the client layer refreshes and sends once more:
    // that request never reached the transaction.

    /// Begin a new transaction
    pub async fn begin_transaction(
        &self,
        isolation_level: Option<&str>,
        token: &str,
    ) -> Result<String> {
        let url = self.base_url.join("/api/transactions")?;

        #[derive(Serialize)]
        struct BeginTransactionRequest<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            isolation_level: Option<&'a str>,
        }

        let request = BeginTransactionRequest { isolation_level };

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            let result: serde_json::Value = Self::json_body(response).await?;

            result["transaction_id"]
                .as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| {
                    Error::Serialization(serde::de::Error::custom("No transaction_id in response"))
                })
        })
        .await
    }

    /// Get transaction status
    pub async fn get_transaction_status(
        &self,
        transaction_id: &str,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["transactions", transaction_id])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            let result: serde_json::Value = Self::json_body(response).await?;
            Ok(result)
        })
        .await
    }

    /// Commit a transaction
    pub async fn commit_transaction(&self, transaction_id: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["transactions", transaction_id, "commit"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        Self::transaction_ok(response).await
    }

    /// Rollback a transaction
    pub async fn rollback_transaction(&self, transaction_id: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["transactions", transaction_id, "rollback"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        Self::transaction_ok(response).await
    }

    /// Create a savepoint within a transaction.
    pub async fn create_savepoint(
        &self,
        transaction_id: &str,
        name: &str,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["transactions", transaction_id, "savepoints"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&serde_json::json!({ "name": name }))
            .send()
            .await?;
        Self::transaction_ok(response).await
    }

    /// Roll a transaction back to a savepoint, discarding writes staged after it.
    pub async fn rollback_to_savepoint(
        &self,
        transaction_id: &str,
        name: &str,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&[
            "transactions",
            transaction_id,
            "savepoints",
            name,
            "rollback",
        ])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        Self::transaction_ok(response).await
    }

    /// Release (forget) a savepoint. Staged work is unaffected.
    pub async fn release_savepoint(
        &self,
        transaction_id: &str,
        name: &str,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["transactions", transaction_id, "savepoints", name])?;
        let response = self
            .client
            .delete(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        Self::transaction_ok(response).await
    }

    /// Find a record by ID within a transaction (read-your-writes): served from
    /// the transaction's own view and recorded in its read set.
    pub async fn find_by_id_in_transaction(
        &self,
        collection: &str,
        id: &str,
        transaction_id: &str,
        token: &str,
        bypass_ripple: Option<bool>,
    ) -> Result<Record> {
        let url_path = "/api/find/";
        let mut url = self.api_path_url(&["find", collection, id])?;
        url.query_pairs_mut()
            .append_pair("transaction_id", transaction_id);
        if let Some(bypass) = bypass_ripple {
            url.query_pairs_mut()
                .append_pair("bypass_ripple", &bypass.to_string());
        }
        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .get(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .send()
                .await?;
            self.handle_response(url_path, response).await
        })
        .await
    }

    /// Find records within a transaction (read-your-writes for the matched ids).
    pub async fn find_in_transaction(
        &self,
        collection: &str,
        query: Query,
        transaction_id: &str,
        token: &str,
        bypass_ripple: Option<bool>,
    ) -> Result<Vec<Record>> {
        let url_path = "/api/find/";
        let mut url = self.api_path_url(&["find", collection])?;
        url.query_pairs_mut()
            .append_pair("transaction_id", transaction_id);
        if let Some(bypass) = bypass_ripple {
            url.query_pairs_mut()
                .append_pair("bypass_ripple", &bypass.to_string());
        }
        let body = self.serialize(url_path, &query)?;
        self.execute_with_retry(|| async {
            let response = self
                .add_format_headers(
                    url_path,
                    self.client
                        .post(url.clone())
                        .header("Authorization", format!("Bearer {}", token)),
                )
                .body(body.clone())
                .send()
                .await?;
            self.handle_response(url_path, response).await
        })
        .await
    }

    /// Perform a full-text search
    pub async fn search(
        &self,
        collection: &str,
        search_query: SearchQuery,
        token: &str,
    ) -> Result<SearchResponse> {
        let url = self.api_path_url(&["search", collection])?;

        // Temporarily use JSON for search until MessagePack issue is resolved
        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&search_query)
                .send()
                .await?;

            // Force JSON for search operations
            Self::json_body(response).await
        })
        .await
    }

    /// Get distinct (unique) values for a field in a collection.
    ///
    /// Calls `POST /api/distinct/{collection}/{field}` with an optional filter body.
    pub async fn distinct_values(
        &self,
        collection: &str,
        field: &str,
        query: DistinctValuesQuery,
        token: &str,
    ) -> Result<DistinctValuesResponse> {
        let url = self.api_path_url(&["distinct", collection, field])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&query)
                .send()
                .await?;

            self.handle_response("/api/distinct/", response).await
        })
        .await
    }

    /// Create a collection with schema
    pub async fn create_collection(
        &self,
        collection: &str,
        schema: Schema,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["collections", collection])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&schema)
                .send()
                .await?;

            // Force JSON for metadata operations
            let _: serde_json::Value = Self::json_body(response).await?;
            Ok(())
        })
        .await
    }

    /// Get collection metadata and schema
    pub async fn get_collection(
        &self,
        collection: &str,
        token: &str,
    ) -> Result<CollectionMetadata> {
        let url = self.api_path_url(&["collections", collection])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            // Force JSON for metadata operations
            Self::json_body(response).await
        })
        .await
    }

    /// Get collection schema
    pub async fn get_schema(&self, collection: &str, token: &str) -> Result<Schema> {
        let url = self.api_path_url(&["schemas", collection])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            // Force JSON for metadata operations
            Self::json_body(response).await
        })
        .await
    }

    /// Update the constraints of one or more existing fields.
    ///
    /// Current servers replace a named field's constraints rather than merging
    /// them: each update must set `unique`, `required` and `enums`, and `max`,
    /// `min` and `regex` are cleared when left unset.
    ///
    /// Sends `PUT /api/schemas/{collection}` with a body of
    /// `{"constraints": { <field>: <SchemaConstraintUpdate>, ... }}`, matching
    /// the server's `SchemaConstraintsUpdate` exactly.
    pub async fn update_schema_constraints(
        &self,
        collection: &str,
        constraints: &std::collections::HashMap<String, SchemaConstraintUpdate>,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["schemas", collection])?;

        #[derive(Serialize)]
        struct UpdateSchemaConstraintsBody<'a> {
            constraints: &'a std::collections::HashMap<String, SchemaConstraintUpdate>,
        }

        let body = UpdateSchemaConstraintsBody { constraints };

        self.execute_with_retry(|| async {
            let response = self
                .client
                .put(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&body)
                .send()
                .await?;

            // Force JSON for metadata operations
            let _: serde_json::Value = Self::json_body(response).await?;
            Ok(())
        })
        .await
    }

    /// Check response status and deserialize JSON body.
    /// Returns typed errors for non-success status codes, consistent with `handle_response`:
    /// - 401 → `Error::TokenExpired`
    /// - 404 → `Error::NotFound`
    /// - 429 → `Error::RateLimit` (retryable)
    /// - 503 → `Error::ServiceUnavailable` (retryable)
    /// - Other non-success → `Error::Api { code, message }`
    async fn json_body<T: for<'de> serde::Deserialize<'de>>(response: Response) -> Result<T> {
        let status = response.status();
        if !status.is_success() {
            return Err(match status {
                StatusCode::UNAUTHORIZED => Error::TokenExpired,
                StatusCode::NOT_FOUND => Error::NotFound,
                StatusCode::TOO_MANY_REQUESTS => Error::RateLimit {
                    retry_after_secs: retry_after_secs(response.headers()),
                },
                StatusCode::SERVICE_UNAVAILABLE => {
                    let body = response
                        .text()
                        .await
                        .unwrap_or_else(|_| "Service unavailable".to_string());
                    Error::ServiceUnavailable(extract_error_message(&body))
                }
                _ => {
                    let body = response
                        .text()
                        .await
                        .unwrap_or_else(|_| "unknown error".to_string());
                    Error::Api {
                        code: status.as_u16(),
                        message: extract_error_message(&body),
                    }
                }
            });
        }
        let bytes = response.bytes().await.map_err(Error::Http)?;
        serde_json::from_slice(&bytes).map_err(Error::Serialization)
    }

    /// Succeed on a 2xx answer from a route that acts on an existing
    /// transaction; turn any other answer into the typed transaction error.
    async fn transaction_ok(response: Response) -> Result<()> {
        if response.status().is_success() {
            Ok(())
        } else {
            Err(transaction_error_from_response(response).await)
        }
    }

    /// Extract rate limit information from response headers
    fn extract_rate_limit_info(&self, response: &Response) -> Option<RateLimitInfo> {
        let headers = response.headers();

        let limit = headers
            .get("x-ratelimit-limit")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<usize>().ok())?;

        let remaining = headers
            .get("x-ratelimit-remaining")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<usize>().ok())?;

        let reset = headers
            .get("x-ratelimit-reset")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<i64>().ok())?;

        Some(RateLimitInfo {
            limit,
            remaining,
            reset,
        })
    }

    /// Handle HTTP response and convert to Result
    async fn handle_response<T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        response: Response,
    ) -> Result<T> {
        let status = response.status();

        match status {
            StatusCode::OK | StatusCode::CREATED => {
                // Extract and log rate limit info before consuming the response
                if let Some(rate_limit_info) = self.extract_rate_limit_info(&response) {
                    log::debug!(
                        "Rate limit: {}/{} remaining, resets at {}",
                        rate_limit_info.remaining,
                        rate_limit_info.limit,
                        rate_limit_info.reset
                    );

                    if rate_limit_info.is_near_limit() {
                        log::warn!(
                            "Approaching rate limit: only {} requests remaining ({:.1}%)",
                            rate_limit_info.remaining,
                            rate_limit_info.remaining_percentage()
                        );
                    }
                }

                // Check if response is gzip compressed by looking at Content-Encoding header
                let is_gzipped = response
                    .headers()
                    .get("content-encoding")
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.contains("gzip"))
                    .unwrap_or(false);

                let bytes = if is_gzipped {
                    // Use async decompression for gzipped responses
                    use async_compression::tokio::bufread::GzipDecoder;
                    use futures_util::StreamExt;
                    use tokio::io::AsyncReadExt;
                    use tokio_util::io::StreamReader;

                    let byte_stream = response.bytes_stream();
                    let stream_reader = StreamReader::new(
                        byte_stream.map(|result| result.map_err(std::io::Error::other)),
                    );
                    let mut decompressed_reader = GzipDecoder::new(stream_reader);

                    let mut decompressed = Vec::new();
                    decompressed_reader
                        .read_to_end(&mut decompressed)
                        .await
                        .map_err(|e| {
                            Error::Validation(format!("Gzip decompression failed: {}", e))
                        })?;
                    decompressed.into()
                } else {
                    // No compression - read bytes directly
                    response.bytes().await?
                };

                self.deserialize(path, &bytes).map_err(|e| {
                    Error::Validation(format!(
                        "Failed to parse response: {}. First 200 bytes: {:?}",
                        e,
                        bytes.iter().take(200).collect::<Vec<_>>()
                    ))
                })
            }
            StatusCode::UNAUTHORIZED => {
                // Return TokenExpired so client layer can refresh token and retry
                Err(Error::TokenExpired)
            }
            StatusCode::NOT_FOUND => Err(Error::NotFound),
            StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimit {
                retry_after_secs: retry_after_secs(response.headers()),
            }),
            StatusCode::SERVICE_UNAVAILABLE => {
                let error_body: ErrorResponse =
                    response.json().await.unwrap_or_else(|_| ErrorResponse {
                        code: 503,
                        message: "Service unavailable".to_string(),
                    });
                Err(Error::ServiceUnavailable(error_body.message))
            }
            _ => {
                // Read the body as bytes, not text: a MessagePack route can
                // answer its error in MessagePack, which `error_body_text`
                // decodes. Fall back to the status when the body cannot be read.
                let error_text = match response.bytes().await {
                    Ok(bytes) => error_body_text(&bytes),
                    Err(_) => format!("HTTP {} error", status.as_u16()),
                };

                // Try to parse as ErrorResponse, otherwise use the text
                // The status is always the HTTP status: a body's own `code`
                // is not the answer's status and can disagree with it.
                if let Ok(error_body) = serde_json::from_str::<ErrorResponse>(&error_text) {
                    Err(Error::api(status.as_u16(), error_body.message))
                } else {
                    Err(Error::api(status.as_u16(), error_text))
                }
            }
        }
    }

    // ========================================================================
    // Chat Operations
    // ========================================================================

    /// Get all available chat models
    pub async fn get_chat_models(&self, token: &str) -> Result<Models> {
        let url = self.base_url.join("/api/chat_models")?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Get all built-in server-side chat tool definitions
    pub async fn get_chat_tools(&self, token: &str) -> Result<Vec<serde_json::Value>> {
        let url = self.base_url.join("/api/chat/tools")?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            self.handle_response("/api/chat/tools", response).await
        })
        .await
    }

    /// Execute a single tool server-side via POST /api/chat/tools/execute.
    /// Goes through ekoDB's tool pipeline with all filtering and permissions.
    pub async fn execute_tool_remote(
        &self,
        tool: &str,
        params: &serde_json::Value,
        chat_id: Option<&str>,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/tools/execute")?;
        let mut body = serde_json::json!({
            "tool": tool,
            "params": params,
        });
        if let Some(cid) = chat_id {
            body["chat_id"] = serde_json::json!(cid);
        }

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Content-Type", "application/json")
                .header("Accept", "application/json")
                .json(&body)
                .send()
                .await?;

            self.handle_response("/api/chat/tools/execute", response)
                .await
        })
        .await
    }

    /// Get specific chat model info
    pub async fn get_chat_model(&self, model_name: &str, token: &str) -> Result<Vec<String>> {
        let url = self.api_path_url(&["chat_models", model_name])?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Generate embeddings for text(s)
    pub async fn embed(&self, request: EmbedRequest, token: &str) -> Result<EmbedResponse> {
        let url = self.base_url.join("/api/embed")?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            let status = response.status();
            let bytes = response.bytes().await.map_err(Error::Http)?;

            if !status.is_success() {
                let message = String::from_utf8_lossy(&bytes).to_string();
                return Err(Error::Api {
                    code: status.as_u16(),
                    message,
                });
            }

            serde_json::from_slice(&bytes).map_err(Error::Serialization)
        })
        .await
    }

    /// Stateless raw LLM completion — no session, no history, no RAG.
    /// Calls POST /api/chat/complete and returns the LLM's raw text response.
    pub async fn raw_completion(
        &self,
        request: RawCompletionRequest,
        token: &str,
    ) -> Result<RawCompletionResponse> {
        let url = self.base_url.join("/api/chat/complete")?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            self.handle_response("/api/chat/complete", response).await
        })
        .await
    }

    /// Stateless raw LLM completion via SSE streaming.
    /// Calls POST /api/chat/complete/stream and collects the full response from SSE events.
    /// Keeps the connection alive with SSE heartbeats so reverse proxies don't kill it.
    pub async fn raw_completion_stream(
        &self,
        request: RawCompletionRequest,
        token: &str,
    ) -> Result<RawCompletionResponse> {
        let url = self.base_url.join("/api/chat/complete/stream")?;

        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .header("Accept", "text/event-stream")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let code = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Error::Api {
                code,
                message: body,
            });
        }

        // Parse SSE events: collect tokens, return content from "done" event
        let body = response.text().await?;
        let mut content = String::new();
        let mut got_done = false;
        let mut last_error: Option<String> = None;

        for line in body.lines() {
            if let Some(data_str) = line.strip_prefix("data:") {
                let data_str = data_str.trim();
                if data_str.is_empty() {
                    continue;
                }
                if let Ok(event_data) = serde_json::from_str::<serde_json::Value>(data_str) {
                    if let Some(token_text) = event_data.get("token").and_then(|v| v.as_str()) {
                        content.push_str(token_text);
                    }
                    if let Some(done_content) = event_data.get("content").and_then(|v| v.as_str()) {
                        content = done_content.to_string();
                        got_done = true;
                    }
                    if let Some(err) = event_data.get("error").and_then(|v| v.as_str()) {
                        last_error = Some(err.to_string());
                    }
                }
            }
        }

        if let Some(err) = last_error {
            // The server reported a failure inside a successful (200) stream.
            // It carries no status of its own, so it is surfaced as a 500.
            return Err(Error::Api {
                code: 500,
                message: err,
            });
        }

        if !got_done && content.is_empty() {
            // The stream closed with neither content nor its done event: a
            // connection-level failure, not an error status the server
            // answered with. A stream that sent tokens and then closed returns
            // the partial text, as before.
            return Err(Error::Connection(
                "SSE stream ended without a done event".to_string(),
            ));
        }

        Ok(RawCompletionResponse { content })
    }

    /// Stateless raw LLM completion via SSE with incremental token progress.
    ///
    /// Same as `raw_completion_stream()` but sends each token through the provided
    /// channel as it arrives, allowing callers to show real-time progress.
    /// Returns the final complete response.
    pub async fn raw_completion_stream_with_progress(
        &self,
        request: RawCompletionRequest,
        token: &str,
        progress_tx: tokio::sync::mpsc::Sender<String>,
    ) -> Result<RawCompletionResponse> {
        use futures_util::StreamExt;

        let url = self.base_url.join("/api/chat/complete/stream")?;

        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .header("Accept", "text/event-stream")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let code = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Error::Api {
                code,
                message: body,
            });
        }

        // Stream SSE events incrementally using bytes_stream instead of buffering
        let mut stream = response.bytes_stream();
        let mut buf = String::new();
        let mut content = String::new();
        let mut got_done = false;
        let mut last_error: Option<String> = None;

        while let Some(chunk_result) = stream.next().await {
            let chunk = chunk_result?;
            buf.push_str(&String::from_utf8_lossy(&chunk));

            // Process complete lines from the buffer
            while let Some(newline_pos) = buf.find('\n') {
                let line = buf[..newline_pos].to_string();
                buf = buf[newline_pos + 1..].to_string();

                if let Some(data_str) = line.strip_prefix("data:") {
                    let data_str = data_str.trim();
                    if data_str.is_empty() {
                        continue;
                    }
                    if let Ok(event_data) = serde_json::from_str::<serde_json::Value>(data_str) {
                        if let Some(token_text) = event_data.get("token").and_then(|v| v.as_str()) {
                            content.push_str(token_text);
                            let _ = progress_tx.send(token_text.to_string()).await;
                        }
                        if let Some(done_content) =
                            event_data.get("content").and_then(|v| v.as_str())
                        {
                            content = done_content.to_string();
                            got_done = true;
                        }
                        if let Some(err) = event_data.get("error").and_then(|v| v.as_str()) {
                            last_error = Some(err.to_string());
                        }
                    }
                }
            }
        }

        if let Some(err) = last_error {
            // The server reported a failure inside a successful (200) stream.
            // It carries no status of its own, so it is surfaced as a 500.
            return Err(Error::Api {
                code: 500,
                message: err,
            });
        }

        if !got_done && content.is_empty() {
            // The stream closed with neither content nor its done event: a
            // connection-level failure, not an error status the server
            // answered with. A stream that sent tokens and then closed returns
            // the partial text, as before.
            return Err(Error::Connection(
                "SSE stream ended without a done event".to_string(),
            ));
        }

        Ok(RawCompletionResponse { content })
    }

    /// Stream a chat message via SSE (Server-Sent Events).
    ///
    /// Calls `POST /api/chat/{chat_id}/messages/stream` and yields
    /// `ChatStreamEvent` items through the returned channel as they arrive.
    /// Server-side tools execute normally; client-side tools are not supported.
    pub async fn chat_message_stream(
        &self,
        chat_id: &str,
        request: ChatMessageRequest,
        token: &str,
    ) -> Result<tokio::sync::mpsc::Receiver<crate::websocket::ChatStreamEvent>> {
        use crate::websocket::ChatStreamEvent;
        use futures_util::StreamExt;

        let url = self.api_path_url(&["chat", chat_id, "messages", "stream"])?;

        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .header("Accept", "text/event-stream")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let code = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Error::Api {
                code,
                message: body,
            });
        }

        let (tx, rx) = tokio::sync::mpsc::channel::<ChatStreamEvent>(128);

        // Spawn a task to parse SSE events and forward as ChatStreamEvent
        tokio::spawn(async move {
            let mut stream = response.bytes_stream();
            let mut buf = String::new();
            let mut event_name: Option<String> = None;

            while let Some(chunk_result) = stream.next().await {
                let chunk = match chunk_result {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = tx.send(ChatStreamEvent::Error(e.to_string().into())).await;
                        return;
                    }
                };
                buf.push_str(&String::from_utf8_lossy(&chunk));

                // Process complete lines
                while let Some(newline_pos) = buf.find('\n') {
                    let line = buf[..newline_pos].to_string();
                    buf = buf[newline_pos + 1..].to_string();

                    // The `event:` name applies to the data lines that
                    // follow it, until the blank line that ends the frame.
                    if let Some(name) = line.strip_prefix("event:") {
                        event_name = Some(name.trim().to_string());
                        continue;
                    }
                    if line.trim().is_empty() {
                        event_name = None;
                        continue;
                    }
                    if let Some(data_str) = line.strip_prefix("data:") {
                        let data_str = data_str.trim();
                        if data_str.is_empty() {
                            continue;
                        }
                        if let Ok(event_data) = serde_json::from_str::<serde_json::Value>(data_str)
                        {
                            // A frame the server names `error` is an error
                            // whatever its payload calls the message.
                            if event_name.as_deref() == Some("error") {
                                let _ = tx
                                    .send(ChatStreamEvent::Error(
                                        crate::websocket::ChatStreamError::from_error_event(
                                            &event_data,
                                        ),
                                    ))
                                    .await;
                                return;
                            }
                            // Token chunk
                            if let Some(token_text) =
                                event_data.get("token").and_then(|v| v.as_str())
                            {
                                if tx
                                    .send(ChatStreamEvent::Chunk(token_text.to_string()))
                                    .await
                                    .is_err()
                                {
                                    return; // receiver dropped
                                }
                            }
                            // Done event
                            if event_data.get("content").is_some() {
                                let message_id = event_data
                                    .get("message_id")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let exec_ms = event_data
                                    .get("execution_time_ms")
                                    .and_then(|v| v.as_u64())
                                    .unwrap_or(0);
                                let context_window = event_data
                                    .get("context_window")
                                    .and_then(|v| v.as_u64())
                                    .map(|v| v as u32);
                                let token_usage = event_data.get("token_usage").cloned();
                                let tool_call_history =
                                    event_data.get("tool_call_history").cloned();

                                let _ = tx
                                    .send(ChatStreamEvent::End {
                                        message_id,
                                        token_usage,
                                        tool_call_history,
                                        execution_time_ms: exec_ms,
                                        context_window,
                                    })
                                    .await;
                                return;
                            }
                            // Tool-progress event (server emits when a
                            // server-side tool dispatch starts or
                            // finishes — frames carry an `"event":
                            // "tool_call"` or `"tool_result"` discriminator).
                            // We surface tool_call as ChatStreamEvent::ToolCall
                            // so the GUI can render mid-stream "searching X…"
                            // pills. tool_result is dropped here today: the
                            // existing GUI tool-status display already
                            // updates from the tool_call_history arriving
                            // in the End frame, so re-emitting result
                            // events would just duplicate.
                            if let Some(evt_name) = event_data.get("event").and_then(|v| v.as_str())
                                && evt_name == "tool_call"
                            {
                                // Both `tool` and `call_id` must be present
                                // and non-empty — emitting a ToolCall with
                                // empty identifiers makes downstream handling
                                // ambiguous (e.g. submit_chat_tool_result
                                // would land under the wrong call_id). Skip
                                // malformed frames rather than synthesizing
                                // an empty-string ID.
                                let tool_name =
                                    match event_data.get("tool").and_then(|v| v.as_str()) {
                                        Some(s) if !s.is_empty() => s.to_string(),
                                        _ => continue,
                                    };
                                let call_id =
                                    match event_data.get("call_id").and_then(|v| v.as_str()) {
                                        Some(s) if !s.is_empty() => s.to_string(),
                                        _ => continue,
                                    };
                                let arguments = event_data
                                    .get("args")
                                    .cloned()
                                    .unwrap_or(serde_json::Value::Null);
                                // Match the chunk branch's behavior: a
                                // failed send means the receiver dropped, so
                                // exit the read loop instead of spinning.
                                if tx
                                    .send(ChatStreamEvent::ToolCall {
                                        call_id,
                                        tool_name,
                                        arguments,
                                    })
                                    .await
                                    .is_err()
                                {
                                    return;
                                }
                                continue;
                            }
                            // Error event, with the server's provider-failure
                            // classification when it sent one.
                            if let Some(err) =
                                crate::websocket::ChatStreamError::from_event(&event_data)
                            {
                                let _ = tx.send(ChatStreamEvent::Error(err)).await;
                                return;
                            }
                        }
                    }
                }
            }
        });

        Ok(rx)
    }

    /// Create a new chat session
    pub async fn create_chat_session(
        &self,
        request: CreateChatSessionRequest,
        token: &str,
    ) -> Result<ChatResponse> {
        let url = self.base_url.join("/api/chat")?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Get a chat session by ID
    pub async fn get_chat_session(
        &self,
        chat_id: &str,
        token: &str,
    ) -> Result<ChatSessionResponse> {
        let url = self.api_path_url(&["chat", chat_id])?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Submit a client tool result for an in-flight SSE chat stream.
    /// This unblocks ekoDB's tool loop so it can feed the result to the LLM.
    pub async fn submit_chat_tool_result(
        &self,
        chat_id: &str,
        call_id: &str,
        success: bool,
        result: Option<serde_json::Value>,
        error: Option<String>,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["chat", chat_id, "tool-result"])?;

        #[derive(serde::Serialize)]
        struct ToolResultBody {
            call_id: String,
            success: bool,
            #[serde(skip_serializing_if = "Option::is_none")]
            result: Option<serde_json::Value>,
            #[serde(skip_serializing_if = "Option::is_none")]
            error: Option<String>,
        }

        let body = ToolResultBody {
            call_id: call_id.to_string(),
            success,
            result,
            error,
        };

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await?;

            let status = response.status();
            if status == reqwest::StatusCode::UNAUTHORIZED {
                return Err(crate::error::Error::TokenExpired);
            }
            if !status.is_success() {
                let mut text = response.text().await.unwrap_or_default();
                text.truncate(512);
                return Err(crate::error::Error::Api {
                    code: status.as_u16(),
                    message: format!("tool-result submit failed: {text}"),
                });
            }
            Ok(())
        })
        .await
    }

    /// Send a liveness keepalive for a pending client tool to the chat
    /// stream's tool-result endpoint. This is NOT a result — it tells the
    /// server "the client is alive and still working on this tool" (a pending
    /// human confirmation, or a long-running client tool) so the server resets
    /// its per-tool wait deadline instead of timing the turn out mid-response.
    /// Call periodically (well under the server's `client_tool_timeout_secs`,
    /// default 60s) while a confirmation prompt is shown or a tool is running.
    pub async fn submit_chat_tool_keepalive(
        &self,
        chat_id: &str,
        call_id: &str,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["chat", chat_id, "tool-result"])?;

        #[derive(serde::Serialize)]
        struct KeepaliveBody {
            call_id: String,
            keepalive: bool,
        }

        let body = KeepaliveBody {
            call_id: call_id.to_string(),
            keepalive: true,
        };

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await?;

            let status = response.status();
            if status == reqwest::StatusCode::UNAUTHORIZED {
                return Err(crate::error::Error::TokenExpired);
            }
            if !status.is_success() {
                let mut text = response.text().await.unwrap_or_default();
                text.truncate(512);
                return Err(crate::error::Error::Api {
                    code: status.as_u16(),
                    message: format!("tool keepalive failed: {text}"),
                });
            }
            Ok(())
        })
        .await
    }

    /// List all chat sessions
    pub async fn list_chat_sessions(
        &self,
        query: ListSessionsQuery,
        token: &str,
    ) -> Result<ListSessionsResponse> {
        let mut url = self.base_url.join("/api/chat")?;

        // Add query parameters
        {
            let mut query_pairs = url.query_pairs_mut();
            if let Some(limit) = query.limit {
                query_pairs.append_pair("limit", &limit.to_string());
            }
            if let Some(skip) = query.skip {
                query_pairs.append_pair("skip", &skip.to_string());
            }
            if let Some(sort) = &query.sort {
                query_pairs.append_pair("sort", sort);
            }
        }

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Update chat session metadata
    pub async fn update_chat_session(
        &self,
        chat_id: &str,
        request: UpdateSessionRequest,
        token: &str,
    ) -> Result<ChatSessionResponse> {
        let url = self.api_path_url(&["chat", chat_id])?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .put(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Delete a chat session
    pub async fn delete_chat_session(&self, chat_id: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["chat", chat_id])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .delete(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .send()
                .await?;

            if response.status().is_success() {
                Ok(())
            } else {
                Err(error_from_response(response).await)
            }
        })
        .await
    }

    /// Branch a chat session from an existing one
    pub async fn branch_chat_session(
        &self,
        request: CreateChatSessionRequest,
        token: &str,
    ) -> Result<ChatResponse> {
        let url = self.base_url.join("/api/chat/branch")?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Merge multiple chat sessions
    pub async fn merge_chat_sessions(
        &self,
        request: MergeSessionsRequest,
        token: &str,
    ) -> Result<ChatSessionResponse> {
        let url = self.base_url.join("/api/chat/merge")?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Send a message in an existing chat session
    pub async fn chat_message(
        &self,
        chat_id: &str,
        request: ChatMessageRequest,
        token: &str,
    ) -> Result<ChatResponse> {
        let url = self.api_path_url(&["chat", chat_id, "messages"])?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            let status = response.status();
            let bytes = response.bytes().await.map_err(Error::Http)?;
            if !status.is_success() {
                // Try to extract error message from response body
                if let Ok(err_obj) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                    let msg = err_obj["error"].as_str().unwrap_or("unknown error");
                    return Err(Error::Api {
                        code: status.as_u16(),
                        message: msg.to_string(),
                    });
                }
                return Err(Error::Api {
                    code: status.as_u16(),
                    message: format!("chat message failed ({})", status),
                });
            }
            serde_json::from_slice(&bytes).map_err(Error::Serialization)
        })
        .await
    }

    /// Get messages from a chat session
    pub async fn get_chat_session_messages(
        &self,
        chat_id: &str,
        query: GetMessagesQuery,
        token: &str,
    ) -> Result<crate::chat::GetMessagesResponse> {
        let mut url = self.api_path_url(&["chat", chat_id, "messages"])?;

        // Add query parameters
        {
            let mut query_pairs = url.query_pairs_mut();
            if let Some(limit) = query.limit {
                query_pairs.append_pair("limit", &limit.to_string());
            }
            if let Some(skip) = query.skip {
                query_pairs.append_pair("skip", &skip.to_string());
            }
            if let Some(sort) = &query.sort {
                query_pairs.append_pair("sort", sort);
            }
        }

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Get a specific message by ID
    pub async fn get_chat_message(
        &self,
        chat_id: &str,
        message_id: &str,
        token: &str,
    ) -> Result<Record> {
        let url = self.api_path_url(&["chat", chat_id, "messages", message_id])?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Update a chat message
    pub async fn update_chat_message(
        &self,
        chat_id: &str,
        message_id: &str,
        request: UpdateMessageRequest,
        token: &str,
    ) -> Result<Record> {
        let url = self.api_path_url(&["chat", chat_id, "messages", message_id])?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .put(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Delete a chat message
    pub async fn delete_chat_message(
        &self,
        chat_id: &str,
        message_id: &str,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["chat", chat_id, "messages", message_id])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .delete(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .send()
                .await?;

            if response.status().is_success() {
                Ok(())
            } else {
                Err(error_from_response(response).await)
            }
        })
        .await
    }

    /// Toggle message forgotten status
    pub async fn toggle_forgotten_message(
        &self,
        chat_id: &str,
        message_id: &str,
        request: ToggleForgottenRequest,
        token: &str,
    ) -> Result<Record> {
        let url = self.api_path_url(&["chat", chat_id, "messages", message_id, "forgotten"])?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .patch(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Compact a chat session's history on demand (POST /api/chat/{id}/compact)
    pub async fn compact_chat_session(
        &self,
        chat_id: &str,
        request: CompactChatRequest,
        token: &str,
    ) -> Result<CompactChatResponse> {
        let url = self.api_path_url(&["chat", chat_id, "compact"])?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .json(&request)
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Regenerate a chat message
    pub async fn regenerate_chat_message(
        &self,
        chat_id: &str,
        message_id: &str,
        token: &str,
    ) -> Result<ChatResponse> {
        let url = self.api_path_url(&["chat", chat_id, "messages", message_id, "regenerate"])?;

        // Force JSON for chat operations
        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    // ========================================================================
    // FUNCTIONS API
    // ========================================================================

    /// Save a UserFunction definition
    pub async fn save_function(
        &self,
        function: crate::functions::UserFunction,
        token: &str,
    ) -> Result<String> {
        let url = self.base_url.join("/api/functions")?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Content-Type", "application/json")
                .header("Accept", "application/json")
                .json(&function)
                .send()
                .await?;

            let status = response.status();
            let bytes = response.bytes().await.map_err(Error::Http)?;

            if !status.is_success() {
                let error_msg = String::from_utf8_lossy(&bytes);
                return Err(Error::api(
                    status.as_u16(),
                    format!("Server error: {}", error_msg),
                ));
            }

            if bytes.is_empty() {
                // A successful status with no body is a malformed answer, not
                // an HTTP error: report it as `Validation`, as
                // `handle_response` reports an unparseable body.
                return Err(Error::Validation("Empty response from server".to_string()));
            }

            #[derive(Deserialize)]
            struct FunctionResponse {
                status: String,
                id: String,
            }

            let result: FunctionResponse = serde_json::from_slice(&bytes).map_err(|e| {
                Error::Validation(format!(
                    "Failed to parse response: {} (body: {})",
                    e,
                    String::from_utf8_lossy(&bytes)
                ))
            })?;

            if result.status != "success" {
                return Err(Error::Validation(format!(
                    "Failed to save script: status={}",
                    result.status
                )));
            }

            Ok(result.id)
        })
        .await
    }

    /// Get a UserFunction by ID
    pub async fn get_function(
        &self,
        id: &str,
        token: &str,
    ) -> Result<crate::functions::UserFunction> {
        let url = self.api_path_url(&["functions", id])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// List all functions (optionally filtered by tags)
    pub async fn list_functions(
        &self,
        tags: Option<Vec<String>>,
        token: &str,
    ) -> Result<Vec<crate::functions::UserFunction>> {
        let mut url = self.base_url.join("/api/functions")?;

        if let Some(tags) = tags {
            // The API accepts one singular `tag` parameter per filter.
            let mut query = url.query_pairs_mut();
            for tag in tags {
                query.append_pair("tag", &tag);
            }
        }

        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Update an existing UserFunction by ID
    pub async fn update_function(
        &self,
        id: &str,
        function: crate::functions::UserFunction,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["functions", id])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .put(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Content-Type", "application/json")
                .header("Accept", "application/json")
                .json(&function)
                .send()
                .await?;

            if response.status().is_success() {
                Ok(())
            } else {
                let status = response.status().as_u16();
                let bytes = response.bytes().await.map_err(Error::Http)?;
                let error_msg = String::from_utf8_lossy(&bytes);
                Err(Error::api(status, error_msg.to_string()))
            }
        })
        .await
    }

    /// Delete a UserFunction by ID
    pub async fn delete_function(&self, id: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["functions", id])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .delete(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            if response.status().is_success() {
                Ok(())
            } else {
                let status = response.status().as_u16();
                let bytes = response.bytes().await.map_err(Error::Http)?;
                let error_msg = String::from_utf8_lossy(&bytes);
                Err(Error::api(status, error_msg.to_string()))
            }
        })
        .await
    }

    /// Call a saved UserFunction by ID or label
    pub async fn call_function(
        &self,
        function_id_or_label: &str,
        params: Option<std::collections::HashMap<String, crate::types::FieldType>>,
        token: &str,
    ) -> Result<crate::functions::FunctionResult> {
        let url = self.api_path_url(&["functions", function_id_or_label])?;

        let body = params.unwrap_or_default();

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Content-Type", "application/json")
                .header("Accept", "application/json")
                .json(&body)
                .send()
                .await?;

            let status = response.status();
            let bytes = response.bytes().await.map_err(Error::Http)?;

            if !status.is_success() {
                let error_msg = String::from_utf8_lossy(&bytes);
                return Err(Error::api(
                    status.as_u16(),
                    format!("Server error: {}", error_msg),
                ));
            }

            if bytes.is_empty() {
                // A successful status with no body is a malformed answer, not
                // an HTTP error: report it as `Validation`, as
                // `handle_response` reports an unparseable body.
                return Err(Error::Validation("Empty response from server".to_string()));
            }

            serde_json::from_slice(&bytes).map_err(|e| {
                Error::Validation(format!(
                    "Failed to parse response: {} (body: {})",
                    e,
                    String::from_utf8_lossy(&bytes)
                ))
            })
        })
        .await
    }

    // ========================================================================
    // USER FUNCTIONS API
    // ========================================================================

    /// Save a UserFunction definition
    pub async fn save_user_function(
        &self,
        user_function: crate::functions::UserFunction,
        token: &str,
    ) -> Result<String> {
        let url = self.base_url.join("/api/functions")?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .post(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Content-Type", "application/json")
                .header("Accept", "application/json")
                .json(&user_function)
                .send()
                .await?;

            let status = response.status();
            let bytes = response.bytes().await.map_err(Error::Http)?;

            if !status.is_success() {
                let error_msg = String::from_utf8_lossy(&bytes);
                return Err(Error::api(
                    status.as_u16(),
                    format!("Server error: {}", error_msg),
                ));
            }

            if bytes.is_empty() {
                // A successful status with no body is a malformed answer, not
                // an HTTP error: report it as `Validation`, as
                // `handle_response` reports an unparseable body.
                return Err(Error::Validation("Empty response from server".to_string()));
            }

            #[derive(Deserialize)]
            struct FunctionResponse {
                status: String,
                id: String,
            }

            let result: FunctionResponse = serde_json::from_slice(&bytes).map_err(|e| {
                Error::Validation(format!(
                    "Failed to parse response: {} (body: {})",
                    e,
                    String::from_utf8_lossy(&bytes)
                ))
            })?;

            if result.status != "success" {
                return Err(Error::Validation(format!(
                    "Failed to save user function: status={}",
                    result.status
                )));
            }

            Ok(result.id)
        })
        .await
    }

    /// Get a UserFunction by label
    pub async fn get_user_function(
        &self,
        label: &str,
        token: &str,
    ) -> Result<crate::functions::UserFunction> {
        let url = self.api_path_url(&["functions", label])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// List all UserFunctions (optionally filtered by tags)
    pub async fn list_user_functions(
        &self,
        tags: Option<Vec<String>>,
        token: &str,
    ) -> Result<Vec<crate::functions::UserFunction>> {
        let mut url = self.base_url.join("/api/functions")?;

        if let Some(tags) = tags {
            // The API accepts one singular `tag` parameter per filter.
            let mut query = url.query_pairs_mut();
            for tag in tags {
                query.append_pair("tag", &tag);
            }
        }

        self.execute_with_retry(|| async {
            let response = self
                .client
                .get(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            Self::json_body(response).await
        })
        .await
    }

    /// Update an existing UserFunction
    pub async fn update_user_function(
        &self,
        label: &str,
        user_function: crate::functions::UserFunction,
        token: &str,
    ) -> Result<()> {
        let url = self.api_path_url(&["functions", label])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .put(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Content-Type", "application/json")
                .header("Accept", "application/json")
                .json(&user_function)
                .send()
                .await?;

            if response.status().is_success() {
                Ok(())
            } else {
                let status = response.status().as_u16();
                let bytes = response.bytes().await.map_err(Error::Http)?;
                let error_msg = String::from_utf8_lossy(&bytes);
                Err(Error::api(status, error_msg.to_string()))
            }
        })
        .await
    }

    /// Delete a UserFunction by label
    pub async fn delete_user_function(&self, label: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["functions", label])?;

        self.execute_with_retry(|| async {
            let response = self
                .client
                .delete(url.clone())
                .header("Authorization", format!("Bearer {}", token))
                .header("Accept", "application/json")
                .send()
                .await?;

            if response.status().is_success() {
                Ok(())
            } else {
                let status = response.status().as_u16();
                let bytes = response.bytes().await.map_err(Error::Http)?;
                let error_msg = String::from_utf8_lossy(&bytes);
                Err(Error::api(status, error_msg.to_string()))
            }
        })
        .await
    }
    // ── Goal CRUD ────────────────────────────────────────────────────────────

    pub async fn goal_create(
        &self,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/goals")?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/goals", response).await
    }

    pub async fn goal_list(&self, token: &str) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/goals")?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/goals", response).await
    }

    pub async fn goal_get(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "goals", id])?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/goals/{id}", response).await
    }

    pub async fn goal_update(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "goals", id])?;
        let response = self
            .client
            .put(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/goals/{id}", response).await
    }

    pub async fn goal_delete(&self, id: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["chat", "goals", id])?;
        let response = self
            .client
            .delete(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response::<serde_json::Value>("/api/chat/goals/{id}", response)
            .await?;
        Ok(())
    }

    pub async fn goal_search(&self, query: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/goals/search")?;
        let response = self
            .client
            .get(url)
            .query(&[("q", query)])
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/goals/search", response)
            .await
    }

    // ── Goal lifecycle ─────────────────────────────────────────────────────

    pub async fn goal_complete(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "goals", id, "complete"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/goals/{id}/complete", response)
            .await
    }

    pub async fn goal_approve(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "goals", id, "approve"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/goals/{id}/approve", response)
            .await
    }

    pub async fn goal_reject(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "goals", id, "reject"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/goals/{id}/reject", response)
            .await
    }

    // ── Goal step lifecycle ──────────────────────────────────────────────────

    pub async fn goal_step_start(
        &self,
        id: &str,
        step_index: usize,
        token: &str,
    ) -> Result<serde_json::Value> {
        let step_index_str = step_index.to_string();
        let url = self.api_path_url(&["chat", "goals", id, "steps", &step_index_str, "start"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/goals/{id}/steps/{index}/start", response)
            .await
    }

    pub async fn goal_step_complete(
        &self,
        id: &str,
        step_index: usize,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let step_index_str = step_index.to_string();
        let url =
            self.api_path_url(&["chat", "goals", id, "steps", &step_index_str, "complete"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/goals/{id}/steps/{index}/complete", response)
            .await
    }

    pub async fn goal_step_fail(
        &self,
        id: &str,
        step_index: usize,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let step_index_str = step_index.to_string();
        let url = self.api_path_url(&["chat", "goals", id, "steps", &step_index_str, "fail"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/goals/{id}/steps/{index}/fail", response)
            .await
    }

    // ── Task CRUD ────────────────────────────────────────────────────────────

    pub async fn task_create(
        &self,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/tasks")?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/tasks", response).await
    }

    pub async fn task_list(&self, token: &str) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/tasks")?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/tasks", response).await
    }

    pub async fn task_get(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "tasks", id])?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/tasks/{id}", response).await
    }

    pub async fn task_update(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "tasks", id])?;
        let response = self
            .client
            .put(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/tasks/{id}", response).await
    }

    pub async fn task_delete(&self, id: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["chat", "tasks", id])?;
        let response = self
            .client
            .delete(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response::<serde_json::Value>("/api/chat/tasks/{id}", response)
            .await?;
        Ok(())
    }

    pub async fn task_due(&self, now: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/tasks/due")?;
        let response = self
            .client
            .get(url)
            .query(&[("now", now)])
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/tasks/due", response).await
    }

    // ── Task lifecycle ─────────────────────────────────────────────────────

    pub async fn task_start(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "tasks", id, "start"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/tasks/{id}/start", response)
            .await
    }

    pub async fn task_succeed(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "tasks", id, "succeed"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/tasks/{id}/succeed", response)
            .await
    }

    pub async fn task_fail(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "tasks", id, "fail"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/tasks/{id}/fail", response)
            .await
    }

    pub async fn task_pause(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "tasks", id, "pause"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/tasks/{id}/pause", response)
            .await
    }

    pub async fn task_resume(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "tasks", id, "resume"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/tasks/{id}/resume", response)
            .await
    }

    // ── Agent CRUD ───────────────────────────────────────────────────────────

    pub async fn agent_create(
        &self,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/agents")?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/agents", response).await
    }

    pub async fn agent_list(&self, token: &str) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/agents")?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/agents", response).await
    }

    pub async fn agent_get(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "agents", id])?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/agents/{id}", response)
            .await
    }

    pub async fn agent_get_by_name(&self, name: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "agents", "by-name", name])?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/agents/by-name/{name}", response)
            .await
    }

    pub async fn agent_update(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "agents", id])?;
        let response = self
            .client
            .put(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/agents/{id}", response)
            .await
    }

    pub async fn agent_delete(&self, id: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["chat", "agents", id])?;
        let response = self
            .client
            .delete(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response::<serde_json::Value>("/api/chat/agents/{id}", response)
            .await?;
        Ok(())
    }

    pub async fn agents_by_deployment(
        &self,
        deployment_id: &str,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "agents", "by-deployment", deployment_id])?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/agents/by-deployment/{id}", response)
            .await
    }

    // ── Goal Template CRUD ─────────────────────────────────────────────────

    pub async fn goal_template_create(
        &self,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/goal-templates")?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/goal-templates", response)
            .await
    }

    pub async fn goal_template_list(&self, token: &str) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/chat/goal-templates")?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/goal-templates", response)
            .await
    }

    pub async fn goal_template_get(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "goal-templates", id])?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/chat/goal-templates/{id}", response)
            .await
    }

    pub async fn goal_template_update(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["chat", "goal-templates", id])?;
        let response = self
            .client
            .put(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/chat/goal-templates/{id}", response)
            .await
    }

    pub async fn goal_template_delete(&self, id: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["chat", "goal-templates", id])?;
        let response = self
            .client
            .delete(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response::<serde_json::Value>("/api/chat/goal-templates/{id}", response)
            .await?;
        Ok(())
    }

    // ── KV Document Linking ─────────────────────────────────────────────────

    pub async fn kv_get_links(&self, key: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["kv", key, "links"])?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/kv/{key}/links", response).await
    }

    pub async fn kv_link(
        &self,
        key: &str,
        collection: &str,
        document_id: &str,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["kv", key, "links", collection, document_id])?;
        // The identifying triple lives in the PATH. The body carries the
        // optional link payload (`keys`, `field_path`, `metadata`); an empty
        // object is valid and means "no extra link data".
        let body = serde_json::json!({});
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&body)
            .send()
            .await?;
        self.handle_response("/api/kv/{key}/links/{collection}/{document_id}", response)
            .await
    }

    pub async fn kv_unlink(
        &self,
        key: &str,
        collection: &str,
        document_id: &str,
        token: &str,
    ) -> Result<serde_json::Value> {
        // DELETE, not POST, and the triple is in the path with no body.
        let url = self.api_path_url(&["kv", key, "links", collection, document_id])?;
        let response = self
            .client
            .delete(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/kv/{key}/links/{collection}/{document_id}", response)
            .await
    }

    // ── Schedule Management ─────────────────────────────────────────────────

    pub async fn create_schedule(
        &self,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/schedules")?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/schedules", response).await
    }

    pub async fn list_schedules(&self, token: &str) -> Result<serde_json::Value> {
        let url = self.base_url.join("/api/schedules")?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/schedules", response).await
    }

    /// The server's schedule summary. Needs an admin key.
    pub async fn get_schedule_stats(&self, token: &str) -> Result<ScheduleStats> {
        let url = self.api_path_url(&["schedules", "stats"])?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/schedules/stats", response).await
    }

    pub async fn get_schedule(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["schedules", id])?;
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/schedules/{id}", response).await
    }

    pub async fn update_schedule(
        &self,
        id: &str,
        data: serde_json::Value,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["schedules", id])?;
        let response = self
            .client
            .put(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&data)
            .send()
            .await?;
        self.handle_response("/api/schedules/{id}", response).await
    }

    pub async fn delete_schedule(&self, id: &str, token: &str) -> Result<()> {
        let url = self.api_path_url(&["schedules", id])?;
        let response = self
            .client
            .delete(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response::<serde_json::Value>("/api/schedules/{id}", response)
            .await?;
        Ok(())
    }

    /// Pause a schedule.
    ///
    /// There is no `/pause` endpoint — pausing is expressed by updating the
    /// schedule's `enabled` flag. This previously POSTed to
    /// `/api/schedules/{id}/pause`, which has never existed and always 404'd.
    pub async fn pause_schedule(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        self.set_schedule_enabled(id, false, token).await
    }

    /// Resume a paused schedule. See [`Self::pause_schedule`] for why this is
    /// an update rather than its own endpoint.
    pub async fn resume_schedule(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        self.set_schedule_enabled(id, true, token).await
    }

    /// Trigger a schedule immediately.
    pub async fn trigger_schedule(&self, id: &str, token: &str) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["schedules", id, "trigger"])?;
        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        self.handle_response("/api/schedules/{id}/trigger", response)
            .await
    }

    /// Shared implementation for pause/resume: a partial update carrying only
    /// `enabled`. The server recomputes `next_execution` when `enabled`
    /// changes, so no other field needs sending.
    async fn set_schedule_enabled(
        &self,
        id: &str,
        enabled: bool,
        token: &str,
    ) -> Result<serde_json::Value> {
        let url = self.api_path_url(&["schedules", id])?;
        let response = self
            .client
            .put(url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&serde_json::json!({ "enabled": enabled }))
            .send()
            .await?;
        self.handle_response("/api/schedules/{id}", response).await
    }
}

/// Extract the `"message"` or `"error"` field from a JSON error body,
/// falling back to the raw string if parsing fails.
fn extract_error_message(body: &str) -> String {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            v.get("message")
                .or_else(|| v.get("error"))
                .and_then(|m| m.as_str())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| body.to_string())
}

/// Decode a MessagePack error body. Only a map is accepted: a MessagePack
/// decoder reads the first byte of plain text as a small integer, so any other
/// decoded value means the body was not MessagePack.
fn decode_msgpack_error_body(bytes: &[u8]) -> Option<serde_json::Value> {
    match rmp_serde::from_slice::<serde_json::Value>(bytes) {
        Ok(value @ serde_json::Value::Object(_)) => Some(value),
        _ => None,
    }
}

/// The text of a failed answer's body.
///
/// A body that is JSON, or not valid in either format, is its text as sent. A
/// body that is not JSON but decodes as a MessagePack map is rendered as JSON,
/// so a MessagePack route's error reads the same as the JSON answer for the
/// same failure instead of as undecodable bytes.
fn error_body_text(bytes: &[u8]) -> String {
    if serde_json::from_slice::<serde::de::IgnoredAny>(bytes).is_ok() {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    match decode_msgpack_error_body(bytes) {
        Some(value) => value.to_string(),
        None => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Turn a failed answer from a route that acts on an existing transaction
/// (commit, rollback, or a savepoint call) into an [`Error`].
///
/// A 401 stays `TokenExpired`, so the token-refresh layer can re-authenticate:
/// the request was refused before it reached the transaction. Every other
/// status becomes `Error::Transaction`, carrying the server's `error` text
/// (the body's `message` when it has no `error` string, the raw body when the
/// body is not JSON, the status when it is empty) and its `retryable` flag
/// (false when absent or not a boolean), which tells the caller whether to
/// begin a new transaction and run the work again.
async fn transaction_error_from_response(response: Response) -> Error {
    let status = response.status();
    if status == StatusCode::UNAUTHORIZED {
        return Error::TokenExpired;
    }
    match response.bytes().await {
        Ok(bytes) => transaction_error(status, &bytes),
        Err(read_error) => Error::Transaction {
            code: status.as_u16(),
            message: format!("{status}: response body could not be read: {read_error}"),
            retryable: false,
        },
    }
}

/// Build `Error::Transaction` from a failed answer's status and body.
///
/// The transaction routes put their text in `error`, so `error` is read
/// before the generic `message`-first extraction other routes use.
fn transaction_error(status: StatusCode, body: &[u8]) -> Error {
    let text = error_body_text(body);
    let parsed = serde_json::from_str::<serde_json::Value>(&text).ok();
    let retryable = parsed
        .as_ref()
        .and_then(|value| value.get("retryable"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let message = parsed
        .as_ref()
        .and_then(|value| value.get("error"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| extract_error_message(text.trim()));
    let message = if message.trim().is_empty() {
        status.to_string()
    } else {
        message
    };
    Error::Transaction {
        code: status.as_u16(),
        message,
        retryable,
    }
}

#[derive(Deserialize, Serialize)]
struct ErrorResponse {
    code: u16,
    message: String,
}

/// Seconds to wait before retrying a 429, from the server's `Retry-After`
/// header, defaulting to 60 when the header is absent or not a number.
fn retry_after_secs(headers: &reqwest::header::HeaderMap) -> u64 {
    headers
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok())
        .unwrap_or(60)
}

/// Turn a non-success response into an [`Error`] without assuming the body is
/// JSON.
///
/// The typed statuses map to the same variants `json_body` and
/// `handle_response` produce — 401 → `TokenExpired`, 404 → `NotFound`, 429 →
/// `RateLimit`, 503 → `ServiceUnavailable` — so a caller wrapped in
/// `execute_with_retry` still retries a throttled or drained server, and
/// `NotFound` is still matchable. Everything else becomes `Error::Api`.
/// (Only the 503 message differs in how it is read: `handle_response` decodes
/// an `ErrorResponse` envelope first, this function takes the text.)
///
/// Not every error carries a JSON envelope: warp renders some rejections with
/// an empty body, and a proxy in front of the server may return HTML or
/// nothing at all. Calling `response.json()` on those produced "EOF while
/// parsing a value at line 1 column 0" — a parse error masquerading as the
/// real failure, which hid the actual status from the caller. Fall back to the
/// HTTP status and whatever text arrived.
async fn error_from_response(response: reqwest::Response) -> Error {
    let status = response.status();
    match status {
        StatusCode::UNAUTHORIZED => return Error::TokenExpired,
        StatusCode::NOT_FOUND => return Error::NotFound,
        StatusCode::TOO_MANY_REQUESTS => {
            return Error::RateLimit {
                retry_after_secs: retry_after_secs(response.headers()),
            };
        }
        _ => {}
    }
    let body = response.text().await.unwrap_or_default();
    if status == StatusCode::SERVICE_UNAVAILABLE {
        let message = body.trim();
        return Error::ServiceUnavailable(if message.is_empty() {
            "Service unavailable".to_string()
        } else {
            extract_error_message(message)
        });
    }
    match serde_json::from_str::<ErrorResponse>(&body) {
        // The HTTP status, not the body's `code`, as in `handle_response`.
        Ok(parsed) => Error::api(status.as_u16(), parsed.message),
        Err(_) => {
            let detail = body.trim();
            if detail.is_empty() {
                Error::api(status.as_u16(), status.to_string())
            } else {
                Error::api(status.as_u16(), detail.to_string())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn test_client(should_retry: bool, max_retries: u32) -> HttpClient {
        HttpClient::new(
            "http://localhost:9",
            Duration::from_millis(50),
            max_retries,
            should_retry,
            SerializationFormat::Json,
        )
        .expect("client builds")
    }

    #[test]
    fn update_sequence_is_json_only() {
        assert!(HttpClient::should_use_json("/api/update/sequence/users/id"));
        assert!(!HttpClient::should_use_json("/api/update/users/id"));
    }

    /// A chat delete that fails with an empty-bodied 429 must surface the typed
    /// `RateLimit` error, carrying the server's `Retry-After`, so the retry
    /// policy retries it — the same mapping `json_body` and `handle_response`
    /// apply. Collapsing it into `Error::Api` made the delete non-retryable.
    #[tokio::test]
    async fn chat_delete_maps_an_empty_bodied_429_to_rate_limit_and_retries() {
        let mut server = mockito::Server::new_async().await;
        let throttled = server
            .mock("DELETE", "/api/chat/chat-1")
            .with_status(429)
            .with_header("retry-after", "0")
            .expect(2)
            .create_async()
            .await;
        let client = HttpClient::new(
            &server.url(),
            Duration::from_secs(5),
            1,
            true,
            SerializationFormat::Json,
        )
        .expect("client builds");

        let err = client
            .delete_chat_session("chat-1", "token")
            .await
            .expect_err("a 429 is an error");

        assert!(
            matches!(
                err,
                Error::RateLimit {
                    retry_after_secs: 0
                }
            ),
            "expected RateLimit {{ retry_after_secs: 0 }}, got {err:?}"
        );
        // The original call plus one retry: the error was retryable.
        throttled.assert_async().await;
    }

    /// The other typed statuses map the same way as `json_body`, and a JSON
    /// error envelope on any other status still becomes `Error::Api` with the
    /// envelope's own code and message.
    #[tokio::test]
    async fn chat_delete_maps_typed_statuses_and_keeps_the_envelope_fallback() {
        let mut server = mockito::Server::new_async().await;
        let mocks = [
            server.mock("DELETE", "/api/chat/missing").with_status(404),
            server
                .mock("DELETE", "/api/chat/down")
                .with_status(503)
                .with_body("upstream drained"),
            server.mock("DELETE", "/api/chat/expired").with_status(401),
            server
                .mock("DELETE", "/api/chat/boom")
                .with_status(500)
                .with_header("content-type", "application/json")
                .with_body(r#"{"code":500,"message":"boom"}"#),
        ];
        let mut created = Vec::with_capacity(mocks.len());
        for mock in mocks {
            created.push(mock.create_async().await);
        }
        let client = HttpClient::new(
            &server.url(),
            Duration::from_secs(5),
            0,
            false,
            SerializationFormat::Json,
        )
        .expect("client builds");

        let missing = client.delete_chat_session("missing", "token").await;
        assert!(matches!(missing, Err(Error::NotFound)), "got {missing:?}");

        match client.delete_chat_session("down", "token").await {
            Err(Error::ServiceUnavailable(message)) => assert_eq!(message, "upstream drained"),
            other => panic!("expected ServiceUnavailable, got {other:?}"),
        }

        let expired = client.delete_chat_session("expired", "token").await;
        assert!(
            matches!(expired, Err(Error::TokenExpired)),
            "got {expired:?}"
        );

        match client.delete_chat_session("boom", "token").await {
            Err(Error::Api { code, message }) => {
                assert_eq!(code, 500);
                assert_eq!(message, "boom");
            }
            other => panic!("expected Api {{ 500, boom }}, got {other:?}"),
        }
        for mock in created {
            mock.assert_async().await;
        }
    }

    // ── Transaction errors (#406) ──
    //
    // A route that acts on an existing transaction (commit, rollback, the
    // savepoint calls) answers a failure with
    // `{"error", "transaction_id", "retryable"}`. A failed commit has already
    // discarded its transaction, so the client never re-sends those calls,
    // even with retries enabled: the caller gets the server's message and
    // flag at once, and a retryable failure means a new transaction. Begin and
    // status keep the normal retry policy and error mapping.

    /// A client with retries enabled, so a mock that records exactly one call
    /// proves the client chose not to re-send.
    fn transaction_client(server: &mockito::Server) -> HttpClient {
        HttpClient::new(
            &server.url(),
            Duration::from_secs(5),
            3,
            true,
            SerializationFormat::Json,
        )
        .expect("client builds")
    }

    /// A 409 conflict is `Error::Transaction` with the server's message and
    /// `retryable: true`, and the commit is sent exactly once.
    #[tokio::test]
    async fn commit_conflict_is_a_retryable_transaction_error_sent_once() {
        let mut server = mockito::Server::new_async().await;
        let conflict = server
            .mock("POST", "/api/transactions/tx-1/commit")
            .with_status(409)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"error":"write conflict on users/1","transaction_id":"tx-1","retryable":true}"#,
            )
            .expect(1)
            .create_async()
            .await;
        let client = transaction_client(&server);

        let err = client
            .commit_transaction("tx-1", "token")
            .await
            .expect_err("a 409 is an error");

        match err {
            Error::Transaction {
                code,
                ref message,
                retryable,
            } => {
                assert_eq!(code, 409);
                assert_eq!(message, "write conflict on users/1");
                assert!(retryable);
            }
            ref other => panic!("expected Transaction, got {other:?}"),
        }
        // The flag is for the caller; the retry policy does not re-send it.
        assert!(!err.is_retryable());
        conflict.assert_async().await;
    }

    /// A 400 constraint failure is `retryable: false` and is sent once, even
    /// with retries enabled.
    #[tokio::test]
    async fn commit_constraint_failure_is_not_retried() {
        let mut server = mockito::Server::new_async().await;
        let refused = server
            .mock("POST", "/api/transactions/tx-2/commit")
            .with_status(400)
            .with_header("content-type", "application/json")
            .with_body(r#"{"error":"unique constraint violated: email","transaction_id":"tx-2","retryable":false}"#)
            .expect(1)
            .create_async()
            .await;
        let client = transaction_client(&server);

        let err = client
            .commit_transaction("tx-2", "token")
            .await
            .expect_err("a 400 is an error");

        match err {
            Error::Transaction {
                code,
                message,
                retryable,
            } => {
                assert_eq!(code, 400);
                assert_eq!(message, "unique constraint violated: email");
                assert!(!retryable);
            }
            other => panic!("expected Transaction, got {other:?}"),
        }
        refused.assert_async().await;
    }

    /// Neither 503 is re-sent, unlike a 503 on another route: shutting down
    /// carries `retryable: true` and at capacity `retryable: false`, and both
    /// reach the caller after one send.
    #[tokio::test]
    async fn commit_503_is_sent_once_and_carries_the_server_flag() {
        let mut server = mockito::Server::new_async().await;
        let shutting_down = server
            .mock("POST", "/api/transactions/draining/commit")
            .with_status(503)
            .with_header("content-type", "application/json")
            .with_body(r#"{"error":"shutting down","transaction_id":"draining","retryable":true}"#)
            .expect(1)
            .create_async()
            .await;
        let at_capacity = server
            .mock("POST", "/api/transactions/full/commit")
            .with_status(503)
            .with_header("content-type", "application/json")
            .with_body(r#"{"error":"at capacity","transaction_id":"full","retryable":false}"#)
            .expect(1)
            .create_async()
            .await;
        let client = transaction_client(&server);

        let draining = client.commit_transaction("draining", "token").await;
        assert!(
            matches!(
                draining,
                Err(Error::Transaction {
                    code: 503,
                    retryable: true,
                    ..
                })
            ),
            "got {draining:?}"
        );
        let full = client.commit_transaction("full", "token").await;
        assert!(
            matches!(
                full,
                Err(Error::Transaction {
                    code: 503,
                    retryable: false,
                    ..
                })
            ),
            "got {full:?}"
        );
        shutting_down.assert_async().await;
        at_capacity.assert_async().await;
    }

    /// A body that is not the JSON envelope (a proxy's text) is kept as the
    /// message, and with no flag the error is not retryable. An empty body
    /// falls back to the status.
    #[tokio::test]
    async fn commit_non_json_error_body_falls_back_to_the_raw_text() {
        let mut server = mockito::Server::new_async().await;
        let proxied = server
            .mock("POST", "/api/transactions/tx-3/commit")
            .with_status(502)
            .with_header("content-type", "text/plain")
            .with_body("upstream connect error")
            .expect(1)
            .create_async()
            .await;
        let empty = server
            .mock("POST", "/api/transactions/tx-4/commit")
            .with_status(500)
            .expect(1)
            .create_async()
            .await;
        let client = transaction_client(&server);

        match client.commit_transaction("tx-3", "token").await {
            Err(Error::Transaction {
                code,
                message,
                retryable,
            }) => {
                assert_eq!(code, 502);
                assert_eq!(message, "upstream connect error");
                assert!(!retryable);
            }
            other => panic!("expected Transaction, got {other:?}"),
        }
        match client.commit_transaction("tx-4", "token").await {
            Err(Error::Transaction {
                code, ref message, ..
            }) => {
                assert_eq!(code, 500);
                assert_eq!(message, "500 Internal Server Error");
            }
            other => panic!("expected Transaction, got {other:?}"),
        }
        proxied.assert_async().await;
        empty.assert_async().await;
    }

    /// Every call on an existing transaction maps its failure the same way and
    /// sends it once: a 503 the server marks retryable is `Error::Transaction`
    /// with the server's message, not the generic `ServiceUnavailable` the
    /// retry policy would re-send.
    #[tokio::test]
    async fn every_call_on_an_existing_transaction_returns_the_typed_error_once() {
        let mut server = mockito::Server::new_async().await;
        let draining = r#"{"error":"shutting down","transaction_id":"tx-9","retryable":true}"#;
        let routes = [
            ("POST", "/api/transactions/tx-9/rollback"),
            ("POST", "/api/transactions/tx-9/savepoints"),
            ("POST", "/api/transactions/tx-9/savepoints/sp1/rollback"),
            ("DELETE", "/api/transactions/tx-9/savepoints/sp1"),
        ];
        let mut mocks = Vec::with_capacity(routes.len());
        for (method, path) in routes {
            mocks.push(
                server
                    .mock(method, path)
                    .with_status(503)
                    .with_header("content-type", "application/json")
                    .with_body(draining)
                    .expect(1)
                    .create_async()
                    .await,
            );
        }
        let client = transaction_client(&server);

        let results = [
            client.rollback_transaction("tx-9", "token").await,
            client.create_savepoint("tx-9", "sp1", "token").await,
            client.rollback_to_savepoint("tx-9", "sp1", "token").await,
            client.release_savepoint("tx-9", "sp1", "token").await,
        ];
        for result in results {
            match result {
                Err(Error::Transaction {
                    code,
                    message,
                    retryable,
                }) => {
                    assert_eq!(code, 503);
                    assert_eq!(message, "shutting down");
                    assert!(retryable);
                }
                other => panic!("expected Transaction, got {other:?}"),
            }
        }
        for mock in mocks {
            mock.assert_async().await;
        }
    }

    /// A commit answered 429 is sent once and returns `Error::Transaction`,
    /// not the `RateLimit` the retry policy would re-send.
    #[tokio::test]
    async fn commit_429_is_sent_once_as_a_transaction_error() {
        let mut server = mockito::Server::new_async().await;
        let throttled = server
            .mock("POST", "/api/transactions/tx-7/commit")
            .with_status(429)
            .with_header("retry-after", "0")
            .with_header("content-type", "application/json")
            .with_body(r#"{"error":"too many requests","transaction_id":"tx-7","retryable":true}"#)
            .expect(1)
            .create_async()
            .await;
        let client = transaction_client(&server);

        match client.commit_transaction("tx-7", "token").await {
            Err(Error::Transaction {
                code,
                message,
                retryable,
            }) => {
                assert_eq!(code, 429);
                assert_eq!(message, "too many requests");
                assert!(retryable);
            }
            other => panic!("expected Transaction, got {other:?}"),
        }
        throttled.assert_async().await;
    }

    /// Begin keeps the normal retry policy: a begin refused with 429 started
    /// no transaction, so it is sent again and the second answer succeeds.
    #[tokio::test]
    async fn begin_429_is_retried_and_succeeds() {
        let mut server = mockito::Server::new_async().await;
        let throttled = server
            .mock("POST", "/api/transactions")
            .with_status(429)
            .with_header("retry-after", "0")
            .expect(1)
            .create_async()
            .await;
        let begun = server
            .mock("POST", "/api/transactions")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"transaction_id":"tx-new"}"#)
            .expect(1)
            .create_async()
            .await;
        let client = transaction_client(&server);

        let transaction_id = client
            .begin_transaction(None, "token")
            .await
            .expect("the retried begin succeeds");

        assert_eq!(transaction_id, "tx-new");
        throttled.assert_async().await;
        begun.assert_async().await;
    }

    /// A begin still throttled after every retry returns the normal
    /// `RateLimit` error, not `Error::Transaction`.
    #[tokio::test]
    async fn begin_429_after_retries_is_a_rate_limit_error() {
        let mut server = mockito::Server::new_async().await;
        // The first send plus the client's three retries.
        let throttled = server
            .mock("POST", "/api/transactions")
            .with_status(429)
            .with_header("retry-after", "0")
            .expect(4)
            .create_async()
            .await;
        let client = transaction_client(&server);

        let result = client.begin_transaction(None, "token").await;

        assert!(
            matches!(
                result,
                Err(Error::RateLimit {
                    retry_after_secs: 0
                })
            ),
            "got {result:?}"
        );
        throttled.assert_async().await;
    }

    /// Status is a read, so it keeps the normal retry policy: a 429 is sent
    /// again and the second answer succeeds.
    #[tokio::test]
    async fn status_429_is_retried_and_succeeds() {
        let mut server = mockito::Server::new_async().await;
        let throttled = server
            .mock("GET", "/api/transactions/tx-8")
            .with_status(429)
            .with_header("retry-after", "0")
            .expect(1)
            .create_async()
            .await;
        let read = server
            .mock("GET", "/api/transactions/tx-8")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"transaction_id":"tx-8","state":"Active"}"#)
            .expect(1)
            .create_async()
            .await;
        let client = transaction_client(&server);

        let status = client
            .get_transaction_status("tx-8", "token")
            .await
            .expect("the retried status read succeeds");

        assert_eq!(status["state"], "Active");
        throttled.assert_async().await;
        read.assert_async().await;
    }

    /// The transaction routes put their text in `error`, so a body carrying
    /// both `message` and `error` yields `error`; a body with only `message`
    /// still yields it.
    #[test]
    fn transaction_error_reads_error_before_message() {
        match transaction_error(StatusCode::CONFLICT, br#"{"message":"a","error":"b"}"#) {
            Error::Transaction { message, .. } => assert_eq!(message, "b"),
            other => panic!("expected Transaction, got {other:?}"),
        }
        match transaction_error(StatusCode::CONFLICT, br#"{"message":"a"}"#) {
            Error::Transaction { message, .. } => assert_eq!(message, "a"),
            other => panic!("expected Transaction, got {other:?}"),
        }
    }

    /// Only a JSON boolean `true` makes the error retryable: a string, a
    /// number or a null flag reads as `false`.
    #[test]
    fn transaction_error_reads_a_non_boolean_retryable_as_false() {
        let bodies: [&[u8]; 3] = [
            br#"{"error":"x","retryable":"true"}"#,
            br#"{"error":"x","retryable":1}"#,
            br#"{"error":"x","retryable":null}"#,
        ];
        for body in bodies {
            match transaction_error(StatusCode::CONFLICT, body) {
                Error::Transaction { retryable, .. } => assert!(
                    !retryable,
                    "{} read as retryable",
                    String::from_utf8_lossy(body)
                ),
                other => panic!("expected Transaction, got {other:?}"),
            }
        }
    }

    /// A 401 on a transaction route stays `TokenExpired`, so the client layer
    /// refreshes the token instead of surfacing an authentication refusal as a
    /// transaction failure.
    #[tokio::test]
    async fn transaction_401_stays_token_expired() {
        let mut server = mockito::Server::new_async().await;
        let expired = server
            .mock("POST", "/api/transactions/tx-5/commit")
            .with_status(401)
            .expect(1)
            .create_async()
            .await;
        let client = transaction_client(&server);

        let result = client.commit_transaction("tx-5", "token").await;
        assert!(matches!(result, Err(Error::TokenExpired)), "got {result:?}");
        expired.assert_async().await;
    }

    /// A transaction error body sent as MessagePack is decoded, so its message
    /// and flag are read the same as from JSON.
    #[tokio::test]
    async fn transaction_error_body_in_messagepack_is_decoded() {
        let mut server = mockito::Server::new_async().await;
        let body = rmp_serde::to_vec(&serde_json::json!({
            "error": "write conflict",
            "transaction_id": "tx-6",
            "retryable": false,
        }))
        .expect("encodes");
        let refused = server
            .mock("POST", "/api/transactions/tx-6/commit")
            .with_status(409)
            .with_header("content-type", "application/msgpack")
            .with_body(body)
            .expect(1)
            .create_async()
            .await;
        let client = transaction_client(&server);

        match client.commit_transaction("tx-6", "token").await {
            Err(Error::Transaction {
                code,
                message,
                retryable,
            }) => {
                assert_eq!(code, 409);
                assert_eq!(message, "write conflict");
                assert!(!retryable);
            }
            other => panic!("expected Transaction, got {other:?}"),
        }
        refused.assert_async().await;
    }

    /// A MessagePack route that answers its error in MessagePack yields a
    /// readable message: the envelope's `message` when it carries one, and the
    /// decoded body rendered as JSON otherwise. Before, the bytes were read as
    /// text and the message was unreadable.
    #[tokio::test]
    async fn messagepack_route_error_body_is_decoded() {
        let mut server = mockito::Server::new_async().await;
        let envelope = rmp_serde::to_vec(&serde_json::json!({
            "code": 422,
            "message": "field age must be an integer",
        }))
        .expect("encodes");
        let other =
            rmp_serde::to_vec(&serde_json::json!({ "error": "bad record" })).expect("encodes");
        let mocks = [
            server
                .mock("POST", "/api/insert/typed")
                .with_status(422)
                .with_header("content-type", "application/msgpack")
                .with_body(envelope),
            server
                .mock("POST", "/api/insert/untyped")
                .with_status(400)
                .with_header("content-type", "application/msgpack")
                .with_body(other),
        ];
        let mut created = Vec::with_capacity(mocks.len());
        for mock in mocks {
            created.push(mock.create_async().await);
        }
        let client = HttpClient::new(
            &server.url(),
            Duration::from_secs(5),
            0,
            false,
            SerializationFormat::MessagePack,
        )
        .expect("client builds");

        match client.insert("typed", Record::new(), None, "token").await {
            Err(Error::Api { code, message }) => {
                assert_eq!(code, 422);
                assert_eq!(message, "field age must be an integer");
            }
            other => panic!("expected Api, got {other:?}"),
        }
        match client.insert("untyped", Record::new(), None, "token").await {
            Err(Error::Api { code, message }) => {
                assert_eq!(code, 400);
                assert_eq!(message, r#"{"error":"bad record"}"#);
            }
            other => panic!("expected Api, got {other:?}"),
        }
        for mock in created {
            mock.assert_async().await;
        }
    }

    /// Plain text is never mistaken for MessagePack: its first byte decodes as
    /// a MessagePack integer, which is not an error map.
    #[test]
    fn error_body_text_keeps_plain_text() {
        assert_eq!(error_body_text(b"Not Found"), "Not Found");
        assert_eq!(error_body_text(br#"{"error":"x"}"#), r#"{"error":"x"}"#);
        assert_eq!(error_body_text(b""), "");
    }

    /// With `should_retry(false)`, `execute_with_retry` must invoke the
    /// operation exactly once even when the error is retryable — the
    /// retry policy is bypassed entirely.
    #[tokio::test]
    async fn test_execute_with_retry_disabled_does_not_retry() {
        let client = test_client(false, 5);
        let calls = Arc::new(AtomicU32::new(0));
        let calls_clone = calls.clone();

        let result: Result<()> = client
            .execute_with_retry(move || {
                let calls = calls_clone.clone();
                async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    // Timeout is retryable; if the gate were ignored this
                    // would be retried up to max_retries times.
                    Err(Error::Timeout)
                }
            })
            .await;

        assert!(matches!(result, Err(Error::Timeout)));
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "should_retry(false) must not retry a retryable error"
        );
    }

    /// With `should_retry(true)`, a retryable error is retried and the
    /// operation eventually succeeds — the closure runs more than once.
    #[tokio::test]
    async fn test_execute_with_retry_enabled_retries_until_success() {
        let client = test_client(true, 5);
        let calls = Arc::new(AtomicU32::new(0));
        let calls_clone = calls.clone();

        let result: Result<u32> = client
            .execute_with_retry(move || {
                let calls = calls_clone.clone();
                async move {
                    let n = calls.fetch_add(1, Ordering::SeqCst) + 1;
                    if n < 2 {
                        // Connection error is retryable.
                        Err(Error::Connection("transient".to_string()))
                    } else {
                        Ok(n)
                    }
                }
            })
            .await;

        assert_eq!(result.expect("eventually succeeds"), 2);
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "should_retry(true) must retry the retryable error once before succeeding"
        );
    }

    /// With `should_retry(true)`, a non-retryable error surfaces immediately
    /// without extra attempts.
    #[tokio::test]
    async fn test_execute_with_retry_enabled_passes_through_non_retryable() {
        let client = test_client(true, 5);
        let calls = Arc::new(AtomicU32::new(0));
        let calls_clone = calls.clone();

        let result: Result<()> = client
            .execute_with_retry(move || {
                let calls = calls_clone.clone();
                async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Err(Error::NotFound)
                }
            })
            .await;

        assert!(matches!(result, Err(Error::NotFound)));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    // ── URL path-segment encoding (regression for the raw-format! path bug) ──
    //
    // Before the fix, `format!("/api/kv/get/{}", key)` spliced caller-supplied
    // segments straight into the path, so a KV key like `session/abc` became two
    // path segments (`/api/kv/get/session/abc`) and 404'd on the server. Routing
    // every segment through `api_path_url` percent-encodes each one, so a `/`
    // inside a single logical segment becomes `%2F` and stays one segment.

    #[test]
    fn test_api_path_url_encodes_slash_in_kv_key() {
        let client = test_client(false, 0);
        let url = client
            .api_path_url(&["kv", "get", "session/abc"])
            .expect("builds url");
        // The `/` in the key must be percent-encoded so it is a single segment,
        // NOT split into `/session/abc`.
        assert_eq!(url.path(), "/api/kv/get/session%2Fabc");
        assert_ne!(url.path(), "/api/kv/get/session/abc");
    }

    #[test]
    fn test_api_path_url_encodes_space_in_collection() {
        let client = test_client(false, 0);
        let url = client
            .api_path_url(&["find", "my collection"])
            .expect("builds url");
        // A space in a path segment encodes to `%20` (path encoding), not `+`
        // (which is what a query-string encoder would produce).
        assert_eq!(url.path(), "/api/find/my%20collection");
        assert!(!url.path().contains('+'));
    }

    #[test]
    fn test_api_path_url_normal_segments_unchanged() {
        let client = test_client(false, 0);
        // Normal segments (no reserved characters) must produce the exact same
        // URL the old `base_url.join("/api/find/users/123")` produced.
        let url = client
            .api_path_url(&["find", "users", "123"])
            .expect("builds url");
        assert_eq!(url.path(), "/api/find/users/123");
        assert_eq!(url.as_str(), "http://localhost:9/api/find/users/123");

        let joined = client
            .base_url
            .join("/api/find/users/123")
            .expect("join works");
        assert_eq!(url, joined);
    }

    #[test]
    fn test_api_path_url_encodes_multiple_reserved_chars() {
        let client = test_client(false, 0);
        // KV keys are fully arbitrary: `/`, `?`, `#`, and space must all be
        // encoded so they cannot be misread as path separators or the start of
        // a query/fragment.
        let url = client
            .api_path_url(&["kv", "set", "a/b?c#d e"])
            .expect("builds url");
        assert_eq!(url.path(), "/api/kv/set/a%2Fb%3Fc%23d%20e");
        // No query or fragment leaked out of the key.
        assert!(url.query().is_none());
        assert!(url.fragment().is_none());
    }

    #[test]
    fn test_api_path_url_encodes_slash_in_function_label() {
        let client = test_client(false, 0);
        // Function labels are caller-supplied and may contain `/`; it must be
        // percent-encoded so the label stays a single path segment instead of
        // splitting `/api/functions/my/label` into two.
        let url = client
            .api_path_url(&["functions", "my/label"])
            .expect("builds url");
        assert_eq!(url.path(), "/api/functions/my%2Flabel");
        assert_ne!(url.path(), "/api/functions/my/label");
    }

    #[test]
    fn test_api_path_url_encodes_slash_in_chat_model_name() {
        let client = test_client(false, 0);
        // Chat model names like `anthropic/claude` contain a `/` that must be
        // encoded so the model stays one segment under `/api/chat_models/`.
        let url = client
            .api_path_url(&["chat_models", "anthropic/claude"])
            .expect("builds url");
        assert_eq!(url.path(), "/api/chat_models/anthropic%2Fclaude");
        assert_ne!(url.path(), "/api/chat_models/anthropic/claude");
    }
}
