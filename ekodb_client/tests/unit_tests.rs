//! Comprehensive unit tests for ekoDB client
//!
//! These tests use mockito to mock HTTP responses and test the client
//! without requiring a running ekoDB server.
//!
//! Run with: `cargo test -p ekodb_client --test unit_tests`

use ekodb_client::{
    Client, Error, FieldType, Query, QueryBuilder, QueryIndexRequest, QueryIndexType, Record,
    Schema, SchemaConstraintUpdate, SearchQuery,
};
use mockito::{Matcher, Server};
use serde_json::json;

// ============================================================================
// Test Helpers
// ============================================================================

/// Create a test client pointing to mock server
async fn create_test_client(server: &Server) -> Client {
    Client::builder()
        .base_url(server.url())
        .api_key("test-api-key")
        .should_retry(false) // Disable retries for predictable tests
        .serialization_format(ekodb_client::SerializationFormat::Json) // Use JSON for mock tests
        .build()
        .expect("Failed to create test client")
}

#[tokio::test]
async fn test_trigger_schedule_posts_to_trigger_endpoint() {
    let mut server = Server::new_async().await;
    let token_mock = mock_token_endpoint(&mut server);
    let trigger_mock = server
        .mock("POST", "/api/schedules/nightly%2Fbackup/trigger")
        .match_header("authorization", "Bearer test-jwt-token")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"status": "triggered", "schedule_id": "nightly/backup"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .trigger_schedule("nightly/backup")
        .await
        .expect("schedule should trigger");

    assert_eq!(result["status"], "triggered");
    token_mock.assert_async().await;
    trigger_mock.assert_async().await;
}

#[tokio::test]
async fn test_save_function_empty_success_body_is_validation_not_api() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    // A 200 with no body is a malformed answer, not an HTTP error: it must not
    // surface as an Api error carrying status 200.
    let _save_mock = server
        .mock("POST", "/api/functions")
        .with_status(200)
        .with_body("")
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    match client
        .save_function(ekodb_client::UserFunction::new("noop", "No-op"))
        .await
    {
        Err(Error::Validation(message)) => assert!(message.contains("Empty response")),
        other => panic!("expected Error::Validation, got {other:?}"),
    }
}

#[tokio::test]
async fn test_api_error_code_is_the_http_status_not_the_body_code() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    // The body carries its own `code`; the error's code must be the answer's
    // HTTP status, so every SDK reports the same status for the same answer.
    let _restore_mock = server
        .mock("POST", "/api/trash/users")
        .with_status(409)
        .with_header("content-type", "application/json")
        .with_body(json!({"code": 400, "message": "conflict"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    match client.restore_collection("users").await {
        Err(Error::Api { code, message }) => {
            assert_eq!(code, 409);
            assert_eq!(message, "conflict");
        }
        other => panic!("expected Error::Api with 409, got {other:?}"),
    }
}

#[tokio::test]
async fn test_embed_without_an_embedding_is_validation_not_api() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    // A 200 whose embeddings list is empty is a malformed answer, not an error
    // status the server sent: it must not surface as Error::Api.
    let _embed_mock = server
        .mock("POST", "/api/embed")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"embeddings": [], "model": "m", "dimensions": 0}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    match client.embed("hello", "m").await {
        Err(Error::Validation(message)) => assert!(message.contains("No embedding")),
        other => panic!("expected Error::Validation, got {other:?}"),
    }
}

#[tokio::test]
async fn test_raw_completion_stream_without_done_is_connection_not_api() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    // The stream closes before its done event: a connection-level failure.
    let _stream_mock = server
        .mock("POST", "/api/chat/complete/stream")
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_body("")
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let request = ekodb_client::RawCompletionRequest {
        system_prompt: "s".to_string(),
        message: "m".to_string(),
        provider: None,
        model: None,
        max_tokens: None,
    };
    match client.raw_completion_stream(request).await {
        Err(Error::Connection(message)) => assert!(message.contains("done event")),
        other => panic!("expected Error::Connection, got {other:?}"),
    }
}

#[tokio::test]
async fn test_raw_completion_stream_error_event_is_api_500() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    // A failure the server reports inside a 200 stream carries no status of
    // its own and is surfaced as Error::Api with code 500.
    let _stream_mock = server
        .mock("POST", "/api/chat/complete/stream")
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_body("data: {\"error\": \"provider unavailable\"}\n\n")
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let request = ekodb_client::RawCompletionRequest {
        system_prompt: "s".to_string(),
        message: "m".to_string(),
        provider: None,
        model: None,
        max_tokens: None,
    };
    match client.raw_completion_stream(request).await {
        Err(Error::Api { code, message }) => {
            assert_eq!(code, 500);
            assert_eq!(message, "provider unavailable");
        }
        other => panic!("expected Error::Api 500, got {other:?}"),
    }
}

#[tokio::test]
async fn test_websocket_dropped_connection_is_a_connection_error() {
    use futures_util::StreamExt;

    // A server that completes the handshake, reads the client's Hello and its
    // request, then drops the socket without answering.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        let _hello = ws.next().await;
        let _request = ws.next().await;
        drop(ws);
    });

    let client =
        ekodb_client::WebSocketClient::new(format!("ws://127.0.0.1:{port}/api/ws"), "token")
            .unwrap();
    let result = tokio::time::timeout(std::time::Duration::from_secs(15), client.find_all("users"))
        .await
        .expect("find_all should end when the socket drops");

    // The pending request is failed by the client itself, not answered with a
    // status by the server: it must not surface as Error::Api.
    match result {
        Err(Error::Connection(message)) => assert!(message.contains("Connection closed")),
        other => panic!("expected Error::Connection, got {other:?}"),
    }
    server.await.unwrap();
}

#[tokio::test]
async fn test_raw_completion_stream_content_then_close_returns_the_content() {
    // A stream that sent tokens and then closed before its done event returns
    // the text it got, not an error: only an empty stream is a Connection error.
    let body = "data: {\"token\": \"Hel\"}\n\ndata: {\"token\": \"lo\"}\n\n";
    let request = || ekodb_client::RawCompletionRequest {
        system_prompt: "s".to_string(),
        message: "m".to_string(),
        provider: None,
        model: None,
        max_tokens: None,
    };

    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _stream_mock = server
        .mock("POST", "/api/chat/complete/stream")
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_body(body)
        .expect(2)
        .create_async()
        .await;
    let client = create_test_client(&server).await;

    let plain = client
        .raw_completion_stream(request())
        .await
        .expect("partial content is returned");
    assert_eq!(plain.content, "Hello");

    let (progress_tx, mut progress_rx) = tokio::sync::mpsc::channel(8);
    let with_progress = client
        .raw_completion_stream_with_progress(request(), progress_tx)
        .await
        .expect("partial content is returned");
    assert_eq!(with_progress.content, "Hello");
    let mut tokens = Vec::new();
    while let Ok(token) = progress_rx.try_recv() {
        tokens.push(token);
    }
    assert_eq!(tokens.concat(), "Hello");
}

#[tokio::test]
async fn test_get_schedule_stats_reads_active_schedules() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let stats_mock = server
        .mock("GET", "/api/schedules/stats")
        .match_header("authorization", "Bearer test-jwt-token")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"active_schedules": 3}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let stats = client
        .get_schedule_stats()
        .await
        .expect("stats should load");

    assert_eq!(
        stats,
        ekodb_client::ScheduleStats {
            active_schedules: 3
        }
    );
    stats_mock.assert_async().await;
}

#[tokio::test]
async fn test_get_schedule_stats_forbidden_is_an_api_error() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _stats_mock = server
        .mock("GET", "/api/schedules/stats")
        .with_status(403)
        .with_header("content-type", "application/json")
        .with_body(json!({"error": "admin required"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    match client.get_schedule_stats().await {
        Err(Error::Api { code, .. }) => assert_eq!(code, 403),
        other => panic!("expected Error::Api with 403, got {other:?}"),
    }
}

/// Setup mock for token endpoint
fn mock_token_endpoint(server: &mut Server) -> mockito::Mock {
    server
        .mock("POST", "/api/auth/token")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"token": "test-jwt-token"}).to_string())
        .create()
}

// ============================================================================
// Client Builder Tests
// ============================================================================

#[test]
fn test_client_builder_requires_base_url() {
    let result = Client::builder().api_key("test-key").build();

    assert!(result.is_err());
    match result {
        Err(Error::InvalidConfig(msg)) => {
            assert!(msg.contains("base_url"), "Error should mention base_url");
        }
        _ => panic!("Expected InvalidConfig error"),
    }
}

#[test]
fn test_client_builder_requires_api_key() {
    let result = Client::builder().base_url("http://localhost:8080").build();

    assert!(result.is_err());
    match result {
        Err(Error::InvalidConfig(msg)) => {
            assert!(msg.contains("api_key"), "Error should mention api_key");
        }
        _ => panic!("Expected InvalidConfig error"),
    }
}

#[test]
fn test_client_builder_validates_url() {
    let result = Client::builder()
        .base_url("not-a-valid-url")
        .api_key("test-key")
        .build();

    assert!(result.is_err());
}

#[test]
fn test_client_builder_accepts_valid_config() {
    let result = Client::builder()
        .base_url("http://localhost:8080")
        .api_key("test-key")
        .build();

    assert!(result.is_ok());
}

#[test]
fn test_client_builder_accepts_all_options() {
    let result = Client::builder()
        .base_url("http://localhost:8080")
        .api_key("test-key")
        .timeout(std::time::Duration::from_secs(60))
        .max_retries(5)
        .should_retry(true)
        .serialization_format(ekodb_client::SerializationFormat::Json)
        .build();

    assert!(result.is_ok());
}

// ============================================================================
// Health Check Tests
// ============================================================================

#[tokio::test]
async fn test_health_success() {
    let mut server = Server::new_async().await;

    let _m = server
        .mock("GET", "/api/health")
        .with_status(200)
        .with_body(json!({"status": "healthy"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.health().await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_health_failure() {
    let mut server = Server::new_async().await;

    let _m = server
        .mock("GET", "/api/health")
        .with_status(503)
        .with_body("Service Unavailable")
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.health().await;

    assert!(result.is_err());
}

#[tokio::test]
async fn test_health_status_degraded_is_reachable() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/api/health")
        .with_status(200)
        .with_body(json!({"status": "degraded", "integrity_ok": false}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let hs = client.health_status().await;

    assert!(hs.reachable);
    assert_eq!(hs.status.as_str(), ekodb_client::HEALTH_DEGRADED);
    assert!(!hs.integrity_ok);
}

#[tokio::test]
async fn test_health_status_unreachable_is_unknown() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/api/health")
        .with_status(503)
        .with_body("Service Unavailable")
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let hs = client.health_status().await;

    assert!(!hs.reachable);
    assert_eq!(hs.status.as_str(), ekodb_client::HEALTH_UNKNOWN);
}

#[tokio::test]
async fn test_health_status_admin_integrity_shape() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/api/health")
        .with_status(200)
        .with_body(
            json!({"status": "ok", "integrity": {"healthy": true, "manifest_load_failed": []}})
                .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let hs = client.health_status().await;

    assert_eq!(hs.status.as_str(), ekodb_client::HEALTH_OK);
    assert!(hs.integrity_ok);
}

#[tokio::test]
async fn test_health_and_health_status_agree_on_unparseable_body() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/api/health")
        .with_status(200)
        .with_body("not json")
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    // health() is derived from health_status(): a 2xx with an unparseable body
    // is NOT reachable, and health() must agree (matches the Go client).
    assert!(!client.health_status().await.reachable);
    assert!(client.health().await.is_err());
}

// ============================================================================
// Insert Tests
// ============================================================================

#[tokio::test]
async fn test_insert_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _insert_mock = server
        .mock("POST", "/api/insert/users")
        .match_header("Authorization", "Bearer test-jwt-token")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "id": "user_123",
                "name": "John Doe",
                "age": 30
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let mut record = Record::new();
    record.insert("name", "John Doe");
    record.insert("age", 30i64);

    let result = client.insert("users", record, None).await;

    assert!(result.is_ok());
    let inserted = result.unwrap();
    assert!(inserted.get("id").is_some());
}

#[tokio::test]
async fn test_insert_with_bypass_ripple() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _insert_mock = server
        .mock("POST", "/api/insert/users")
        .match_query(Matcher::UrlEncoded("bypass_ripple".into(), "true".into()))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user_123"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let mut record = Record::new();
    record.insert("name", "Test");

    let options = ekodb_client::options::InsertOptions::new().bypass_ripple(true);
    let result = client.insert("users", record, Some(options)).await;
    assert!(result.is_ok());
}

// ============================================================================
// Find Tests
// ============================================================================

#[tokio::test]
async fn test_find_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("POST", "/api/find/users")
        .match_header("Authorization", "Bearer test-jwt-token")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!([
                {"id": "user_1", "name": "Alice", "age": 25},
                {"id": "user_2", "name": "Bob", "age": 30}
            ])
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let query = Query::new().limit(10);
    let result = client.find("users", query, None).await;

    assert!(result.is_ok());
    let records = result.unwrap();
    assert_eq!(records.len(), 2);
}

#[tokio::test]
async fn test_find_empty_result() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("POST", "/api/find/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body("[]")
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let query = Query::new();
    let result = client.find("users", query, None).await;

    assert!(result.is_ok());
    let records = result.unwrap();
    assert!(records.is_empty());
}

// ============================================================================
// Find By ID Tests
// ============================================================================

#[tokio::test]
async fn test_find_by_id_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("GET", "/api/find/users/user_123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user_123", "name": "Alice"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.find_by_id("users", "user_123", None).await;

    assert!(result.is_ok());
    let record = result.unwrap();
    assert!(record.get("id").is_some());
}

#[tokio::test]
async fn test_find_by_id_with_projection_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("GET", "/api/find/users/user_123")
        .match_query(Matcher::UrlEncoded("select_fields".into(), "name".into()))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user_123", "name": "Alice"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .find_by_id_with_projection("users", "user_123", Some(vec!["name".to_string()]), None)
        .await;

    assert!(result.is_ok());
    let record = result.unwrap();
    assert!(record.get("name").is_some());
}

#[tokio::test]
async fn test_find_by_id_with_projection_encodes_reserved_chars() {
    // Field names with reserved characters (spaces, commas) must be
    // percent-encoded on the wire and decode back to the exact comma-joined
    // value. Matcher::UrlEncoded decodes the query before matching, so this
    // asserts the round-trip the server relies on.
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("GET", "/api/find/users/user_123")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("select_fields".into(), "first name,email".into()),
            Matcher::UrlEncoded("exclude_fields".into(), "secret&token".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user_123", "first name": "Alice"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .find_by_id_with_projection(
            "users",
            "user_123",
            Some(vec!["first name".to_string(), "email".to_string()]),
            Some(vec!["secret&token".to_string()]),
        )
        .await;

    assert!(result.is_ok(), "projection request failed: {:?}", result);
    let record = result.unwrap();
    assert!(record.get("first name").is_some());
}

#[tokio::test]
async fn test_list_user_functions_encodes_reserved_chars_in_tags() {
    // A tag containing query-reserved characters must be percent-encoded and
    // decode back to separate repeated `tag` values, never split into extra
    // query params. The live API uses singular `tag`, not `tags`.
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    let _list_mock = server
        .mock("GET", "/api/functions")
        .match_query(Matcher::Exact("tag=a%26injected%3D1&tag=b".to_string()))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .list_user_functions(Some(vec!["a&injected=1".to_string(), "b".to_string()]))
        .await;

    assert!(result.is_ok(), "list_user_functions failed: {:?}", result);
}

// ============================================================================
// Update Tests
// ============================================================================

#[tokio::test]
async fn test_update_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _update_mock = server
        .mock("PUT", "/api/update/users/user_123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "id": "user_123",
                "name": "Alice Updated",
                "age": 26
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let mut record = Record::new();
    record.insert("name", "Alice Updated");
    record.insert("age", 26i64);

    let result = client.update("users", "user_123", record, None).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn update_sends_projection_options_as_query_parameters() {
    let mut server = Server::new_async().await;
    let token_mock = mock_token_endpoint(&mut server);
    let update_mock = server
        .mock("PUT", "/api/update/users/user_123")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("bypass_cache".into(), "false".into()),
            Matcher::UrlEncoded("select_fields".into(), "first name,email".into()),
            Matcher::UrlEncoded("exclude_fields".into(), "secret&token".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id":"user_123","first name":"Alice"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let mut record = Record::new();
    record.insert("first name", "Alice");
    let options = ekodb_client::options::UpdateOptions::new()
        .bypass_cache(false)
        .select_fields(vec!["first name".into(), "email".into()])
        .exclude_fields(vec!["secret&token".into()]);
    client
        .update("users", "user_123", record, Some(options))
        .await
        .expect("update should send projection query parameters");

    token_mock.assert_async().await;
    update_mock.assert_async().await;
}

// ============================================================================
// Delete Tests
// ============================================================================

#[tokio::test]
async fn test_delete_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _delete_mock = server
        .mock("DELETE", "/api/delete/users/user_123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user_123", "deleted": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.delete("users", "user_123", None).await;

    assert!(result.is_ok());
}

// ============================================================================
// Batch Operations Tests
// ============================================================================

#[tokio::test]
async fn test_batch_insert_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _batch_mock = server
        .mock("POST", "/api/batch/insert/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "successful": ["id_1", "id_2", "id_3"],
                "failed": []
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let records: Vec<Record> = (0..3)
        .map(|i| {
            let mut r = Record::new();
            r.insert("name", format!("User {}", i));
            r
        })
        .collect();

    let result = client
        .batch_insert("users", records, None)
        .await
        .expect("batch insert should succeed");

    assert_eq!(result.successful, vec!["id_1", "id_2", "id_3"]);
    assert!(result.failed.is_empty());
}

#[tokio::test]
async fn test_batch_insert_returns_refused_rows_with_reason() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _batch_mock = server
        .mock("POST", "/api/batch/insert/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "successful": ["id_1", "id_3"],
                "failed": [{"id": "id_2", "error": "role: invalid enum value"}]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let records: Vec<Record> = (0..3)
        .map(|i| {
            let mut r = Record::new();
            r.insert("name", format!("User {}", i));
            r
        })
        .collect();

    let result = client
        .batch_insert("users", records, None)
        .await
        .expect("a partly refused batch is still a successful call");

    assert_eq!(result.successful, vec!["id_1", "id_3"]);
    assert_eq!(result.failed.len(), 1);
    assert_eq!(result.failed[0].id.as_deref(), Some("id_2"));
    assert_eq!(result.failed[0].error, "role: invalid enum value");
}

#[tokio::test]
async fn test_batch_insert_keeps_refused_row_without_id() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _batch_mock = server
        .mock("POST", "/api/batch/insert/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "successful": [],
                "failed": [{"error": "missing required field: name"}]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let mut r = Record::new();
    r.insert("role", "admin");

    let result = client
        .batch_insert("users", vec![r], None)
        .await
        .expect("batch insert should succeed");

    assert!(result.successful.is_empty());
    assert_eq!(result.failed.len(), 1);
    assert_eq!(result.failed[0].id, None);
    assert_eq!(result.failed[0].error, "missing required field: name");
}

#[tokio::test]
async fn test_batch_update_returns_refused_rows_with_reason() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _batch_mock = server
        .mock("PUT", "/api/batch/update/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "successful": ["id_1"],
                "failed": [{"id": "id_2", "error": "not found"}]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let mut r = Record::new();
    r.insert("name", "Renamed");
    let updates = vec![("id_1".to_string(), r.clone()), ("id_2".to_string(), r)];

    let result = client
        .batch_update("users", updates, None)
        .await
        .expect("a partly refused batch is still a successful call");

    assert_eq!(result.successful, vec!["id_1"]);
    assert_eq!(result.failed.len(), 1);
    assert_eq!(result.failed[0].id.as_deref(), Some("id_2"));
    assert_eq!(result.failed[0].error, "not found");
}

#[tokio::test]
async fn test_batch_delete_returns_refused_rows_with_reason() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _batch_mock = server
        .mock("DELETE", "/api/batch/delete/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "successful": ["id_1"],
                "failed": [{"id": "id_2", "error": "record is referenced"}]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let ids = vec!["id_1".to_string(), "id_2".to_string()];

    let result = client
        .batch_delete("users", ids, None)
        .await
        .expect("a partly refused batch is still a successful call");

    assert_eq!(result.successful, vec!["id_1"]);
    assert_eq!(result.failed.len(), 1);
    assert_eq!(result.failed[0].id.as_deref(), Some("id_2"));
    assert_eq!(result.failed[0].error, "record is referenced");
}

#[tokio::test]
async fn test_batch_insert_with_transaction_id_returns_refused_rows() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _batch_mock = server
        .mock("POST", "/api/batch/insert/users")
        .match_query(Matcher::UrlEncoded(
            "transaction_id".into(),
            "tx_123".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "successful": ["id_1"],
                "failed": [{"id": "id_2", "error": "role: invalid enum value"}]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let mut r = Record::new();
    r.insert("name", "Alice");
    let opts = ekodb_client::options::BatchInsertOptions::new().transaction_id("tx_123");

    let result = client
        .batch_insert_with_options("users", vec![r], opts)
        .await
        .expect("a partly refused staged batch is still a successful call");

    assert_eq!(result.successful, vec!["id_1"]);
    assert_eq!(result.failed.len(), 1);
    assert_eq!(result.failed[0].error, "role: invalid enum value");
}

#[tokio::test]
async fn test_batch_delete_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _batch_mock = server
        .mock("DELETE", "/api/batch/delete/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "successful": ["id_1", "id_2"],
                "failed": []
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let ids = vec!["id_1".to_string(), "id_2".to_string()];
    let result = client
        .batch_delete("users", ids, None)
        .await
        .expect("batch delete should succeed");

    assert_eq!(result.successful, vec!["id_1", "id_2"]);
    assert!(result.failed.is_empty());
}

// ============================================================================
// Collection existence (#491)
// ============================================================================

#[tokio::test]
async fn test_collection_exists_true_when_listed() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _list_mock = server
        .mock("GET", "/api/collections")
        .match_query(Matcher::Any)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"collections": ["users", "orders"]}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    assert!(client.collection_exists("users").await.unwrap());
}

#[tokio::test]
async fn test_collection_exists_false_when_server_answers_without_it() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _list_mock = server
        .mock("GET", "/api/collections")
        .match_query(Matcher::Any)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"collections": ["orders"]}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    assert!(!client.collection_exists("users").await.unwrap());
}

#[tokio::test]
async fn test_collection_exists_propagates_server_error_not_false() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _list_mock = server
        .mock("GET", "/api/collections")
        .match_query(Matcher::Any)
        .with_status(500)
        .with_header("content-type", "application/json")
        .with_body(json!({"error": "internal failure"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    assert!(
        client.collection_exists("users").await.is_err(),
        "a 5xx must surface as an error, never as an absent collection"
    );
}

#[tokio::test]
async fn test_batch_insert_with_transaction_id_sends_query_param() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // The mock only matches when `transaction_id=tx_123` is present in the
    // query string; if the client failed to forward it, the request would
    // 501-not-matched and the call would error.
    let _batch_mock = server
        .mock("POST", "/api/batch/insert/users")
        .match_query(Matcher::UrlEncoded(
            "transaction_id".into(),
            "tx_123".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({ "successful": ["id_1"], "failed": [] }).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let mut r = Record::new();
    r.insert("name", "Alice");
    let opts = ekodb_client::options::BatchInsertOptions::new().transaction_id("tx_123");
    let result = client
        .batch_insert_with_options("users", vec![r], opts)
        .await;

    assert!(
        result.is_ok(),
        "batch_insert_with_options failed: {result:?}"
    );
}

#[tokio::test]
async fn test_batch_update_with_transaction_id_sends_query_param() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _batch_mock = server
        .mock("PUT", "/api/batch/update/users")
        .match_query(Matcher::UrlEncoded(
            "transaction_id".into(),
            "tx_123".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({ "successful": ["id_1"], "failed": [] }).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let mut r = Record::new();
    r.insert("name", "Bob");
    let opts = ekodb_client::options::BatchUpdateOptions::new().transaction_id("tx_123");
    let result = client
        .batch_update_with_options("users", vec![("id_1".to_string(), r)], opts)
        .await;

    assert!(
        result.is_ok(),
        "batch_update_with_options failed: {result:?}"
    );
}

#[tokio::test]
async fn test_batch_delete_with_transaction_id_sends_query_param() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _batch_mock = server
        .mock("DELETE", "/api/batch/delete/users")
        .match_query(Matcher::UrlEncoded(
            "transaction_id".into(),
            "tx_123".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({ "successful": ["id_1", "id_2"], "failed": [] }).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let ids = vec!["id_1".to_string(), "id_2".to_string()];
    let opts = ekodb_client::options::BatchDeleteOptions::new().transaction_id("tx_123");
    let result = client.batch_delete_with_options("users", ids, opts).await;

    assert!(
        result.is_ok(),
        "batch_delete_with_options failed: {result:?}"
    );
    let outcome = result.unwrap();
    assert_eq!(outcome.successful, vec!["id_1", "id_2"]);
    assert!(outcome.failed.is_empty());
}

// ============================================================================
// Collections Tests
// ============================================================================

#[tokio::test]
async fn test_list_collections_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _collections_mock = server
        .mock("GET", "/api/collections")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "collections": ["users", "posts", "comments"]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.list_collections().await;

    assert!(result.is_ok());
    let collections = result.unwrap();
    assert_eq!(collections.len(), 3);
    assert!(collections.contains(&"users".to_string()));
}

// ============================================================================
// KV Store Tests
// ============================================================================

#[tokio::test]
async fn test_kv_set_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("POST", "/api/kv/set/my_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"success": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .kv_set("my_key", json!({"data": "value"}), None)
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_kv_get_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("GET", "/api/kv/get/my_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"value": {"data": "stored_value"}}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.kv_get("my_key").await;

    assert!(result.is_ok());
    let value = result.unwrap();
    assert!(value.is_some());
}

#[tokio::test]
async fn test_kv_delete_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("DELETE", "/api/kv/delete/my_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"deleted": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.kv_delete("my_key").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_kv_clear_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("DELETE", "/api/kv/clear")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"message": "success"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.kv_clear().await;

    assert!(result.is_ok());
}

// ============================================================================
// KV Batch Operations Tests
// ============================================================================

#[tokio::test]
async fn test_kv_batch_get_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("POST", "/api/kv/batch/get")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!([
                {"data": "value1"},
                {"data": "value2"},
                {"data": "value3"}
            ])
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let keys = vec!["key1".to_string(), "key2".to_string(), "key3".to_string()];
    let result = client.kv_batch_get(keys).await;

    assert!(result.is_ok());
    let values = result.unwrap();
    assert_eq!(values.len(), 3);
}

#[tokio::test]
async fn test_kv_batch_set_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("POST", "/api/kv/batch/set")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([["key1", true], ["key2", true], ["key3", true]]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let keys = vec!["key1".to_string(), "key2".to_string(), "key3".to_string()];
    let mut values = Vec::new();
    for i in 1..=3 {
        let mut record = Record::new();
        record.insert("data".to_string(), FieldType::String(format!("value{}", i)));
        values.push(record);
    }

    let result = client.kv_batch_set(keys, values, None).await;

    assert!(result.is_ok());
    let results = result.unwrap();
    assert_eq!(results.len(), 3);
    assert!(results[0].1);
    assert!(results[1].1);
    assert!(results[2].1);
}

#[tokio::test]
async fn test_kv_batch_set_with_ttl() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("POST", "/api/kv/batch/set")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([["key1", true], ["key2", true]]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let keys = vec!["key1".to_string(), "key2".to_string()];
    let mut values = Vec::new();
    for i in 1..=2 {
        let mut record = Record::new();
        record.insert("data".to_string(), FieldType::String(format!("value{}", i)));
        values.push(record);
    }

    let result = client.kv_batch_set(keys, values, Some(3600)).await;

    assert!(result.is_ok());
    let results = result.unwrap();
    assert_eq!(results.len(), 2);
}

#[tokio::test]
async fn test_kv_batch_delete_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("DELETE", "/api/kv/batch/delete")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([["key1", true], ["key2", true], ["key3", false]]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let keys = vec!["key1".to_string(), "key2".to_string(), "key3".to_string()];
    let result = client.kv_batch_delete(keys).await;

    assert!(result.is_ok());
    let results = result.unwrap();
    assert_eq!(results.len(), 3);
    assert!(results[0].1); // key1 deleted
    assert!(results[1].1); // key2 deleted
    assert!(!results[2].1); // key3 not found
}

#[tokio::test]
async fn test_kv_batch_get_empty() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("POST", "/api/kv/batch/get")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.kv_batch_get(vec![]).await;

    assert!(result.is_ok());
    let values = result.unwrap();
    assert_eq!(values.len(), 0);
}

#[tokio::test]
async fn test_kv_batch_set_partial_failure() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("POST", "/api/kv/batch/set")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([["key1", true], ["key2", false], ["key3", true]]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let keys = vec!["key1".to_string(), "key2".to_string(), "key3".to_string()];
    let mut values = Vec::new();
    for i in 1..=3 {
        let mut record = Record::new();
        record.insert("data".to_string(), FieldType::String(format!("value{}", i)));
        values.push(record);
    }

    let result = client.kv_batch_set(keys, values, None).await;

    assert!(result.is_ok());
    let results = result.unwrap();
    assert!(results[0].1); // key1 succeeded
    assert!(!results[1].1); // key2 failed
    assert!(results[2].1); // key3 succeeded
}

// ============================================================================
// Transaction Tests
// ============================================================================

#[tokio::test]
async fn test_begin_transaction_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _tx_mock = server
        .mock("POST", "/api/transactions")
        .match_body(Matcher::Json(json!({"isolation_level": "ReadCommitted"})))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"transaction_id": "tx_123456"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.begin_transaction(Some("ReadCommitted")).await;

    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "tx_123456");
}

#[tokio::test]
async fn test_begin_transaction_omits_isolation_for_server_default() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let tx_mock = server
        .mock("POST", "/api/transactions")
        .match_body(Matcher::Json(json!({})))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"transaction_id": "tx_default"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.begin_transaction(None).await;

    assert_eq!(result.unwrap(), "tx_default");
    tx_mock.assert_async().await;
}

#[tokio::test]
async fn test_commit_transaction_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _tx_mock = server
        .mock("POST", "/api/transactions/tx_123/commit")
        .with_status(200)
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.commit_transaction("tx_123").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_rollback_transaction_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _tx_mock = server
        .mock("POST", "/api/transactions/tx_123/rollback")
        .with_status(200)
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.rollback_transaction("tx_123").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_create_savepoint_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // POST /api/transactions/{tx}/savepoints with {"name": <savepoint>} body.
    let _sp_mock = server
        .mock("POST", "/api/transactions/tx_123/savepoints")
        .match_body(Matcher::Json(json!({ "name": "sp1" })))
        .with_status(200)
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.create_savepoint("tx_123", "sp1").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_rollback_to_savepoint_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // POST /api/transactions/{tx}/savepoints/{name}/rollback — savepoint in URL.
    let _sp_mock = server
        .mock("POST", "/api/transactions/tx_123/savepoints/sp1/rollback")
        .with_status(200)
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.rollback_to_savepoint("tx_123", "sp1").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_release_savepoint_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // DELETE /api/transactions/{tx}/savepoints/{name} — release forgets it.
    let _sp_mock = server
        .mock("DELETE", "/api/transactions/tx_123/savepoints/sp1")
        .with_status(200)
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.release_savepoint("tx_123", "sp1").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_find_in_transaction_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // POST /api/find/{collection}?transaction_id=<tx> — read-your-writes find.
    let _find_mock = server
        .mock("POST", "/api/find/users")
        .match_query(Matcher::UrlEncoded(
            "transaction_id".into(),
            "tx_123".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([{"id": "user_1", "name": "Alice"}]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let query = Query::new();
    let result = client
        .find_in_transaction("users", query, "tx_123", None)
        .await;

    assert!(result.is_ok());
    assert_eq!(result.unwrap().len(), 1);
}

#[tokio::test]
async fn test_find_in_transaction_with_bypass_ripple() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // POST /api/find/{collection}?transaction_id=<tx>&bypass_ripple=true —
    // both query params must ride together on the transactional read.
    let _find_mock = server
        .mock("POST", "/api/find/users")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("transaction_id".into(), "tx_123".into()),
            Matcher::UrlEncoded("bypass_ripple".into(), "true".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([{"id": "user_1", "name": "Alice"}]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let query = Query::new();
    let result = client
        .find_in_transaction("users", query, "tx_123", Some(true))
        .await;

    assert!(result.is_ok());
    assert_eq!(result.unwrap().len(), 1);
}

#[tokio::test]
async fn test_find_by_id_in_transaction_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // GET /api/find/{collection}/{id}?transaction_id=<tx> — read-your-writes by id.
    let _find_mock = server
        .mock("GET", "/api/find/users/user_123")
        .match_query(Matcher::UrlEncoded(
            "transaction_id".into(),
            "tx_123".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user_123", "name": "Alice"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .find_by_id_in_transaction("users", "user_123", "tx_123", None)
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_find_by_id_in_transaction_with_bypass_ripple() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // GET /api/find/{collection}/{id}?transaction_id=<tx>&bypass_ripple=true —
    // both query params must ride together on the transactional by-id read.
    let _find_mock = server
        .mock("GET", "/api/find/users/user_123")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("transaction_id".into(), "tx_123".into()),
            Matcher::UrlEncoded("bypass_ripple".into(), "true".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user_123", "name": "Alice"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .find_by_id_in_transaction("users", "user_123", "tx_123", Some(true))
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_delete_with_options_transactional() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // DELETE /api/delete/{collection}/{id}?transaction_id=<tx> — staged delete.
    let _delete_mock = server
        .mock("DELETE", "/api/delete/users/user_123")
        .match_query(Matcher::UrlEncoded(
            "transaction_id".into(),
            "tx_123".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user_123", "deleted": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let options = ekodb_client::options::DeleteOptions::new().transaction_id("tx_123");
    let result = client
        .delete_with_options("users", "user_123", options)
        .await;

    assert!(result.is_ok());
}

// ============================================================================
// Authentication Tests
// ============================================================================

#[tokio::test]
async fn test_token_refresh() {
    let mut server = Server::new_async().await;

    // First token request
    let _token_mock = server
        .mock("POST", "/api/auth/token")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"token": "new-jwt-token"}).to_string())
        .expect(2) // Expect 2 calls - initial + refresh
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    // Clear cache and refresh
    client.clear_token_cache().await;
    let result = client.refresh_token().await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_authentication_failure() {
    let mut server = Server::new_async().await;

    let _token_mock = server
        .mock("POST", "/api/auth/token")
        .with_status(401)
        .with_body("Invalid API key")
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    // Try an operation that requires authentication
    let result = client.list_collections().await;

    assert!(result.is_err());
}

// ============================================================================
// Error Handling Tests
// ============================================================================

#[tokio::test]
async fn test_server_error_handling() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _error_mock = server
        .mock("POST", "/api/insert/users")
        .with_status(500)
        .with_body("Internal Server Error")
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let mut record = Record::new();
    record.insert("name", "Test");

    let result = client.insert("users", record, None).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn test_not_found_error() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _error_mock = server
        .mock("GET", "/api/find/users/nonexistent")
        .with_status(404)
        .with_body(json!({"error": "Not found"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.find_by_id("users", "nonexistent", None).await;

    assert!(result.is_err());
}

// ============================================================================
// Record Tests
// ============================================================================

#[test]
fn test_record_new_is_empty() {
    let record = Record::new();
    assert!(record.is_empty());
    assert_eq!(record.len(), 0);
}

#[test]
fn test_record_insert_and_get() {
    let mut record = Record::new();
    record.insert("name", "John");
    record.insert("age", 30i64);

    assert_eq!(record.len(), 2);
    assert!(record.contains_key("name"));
    assert!(record.contains_key("age"));
    assert!(!record.contains_key("email"));
}

#[test]
fn test_record_remove() {
    let mut record = Record::new();
    record.insert("name", "John");

    let removed = record.remove("name");
    assert!(removed.is_some());
    assert!(!record.contains_key("name"));
}

#[test]
fn test_record_with_ttl() {
    let record = Record::new().with_ttl("30m");
    assert!(record.contains_key("ttl"));
}

#[test]
fn test_record_with_ttl_update_on_access() {
    let record = Record::new().with_ttl_update_on_access("1h", true);
    assert!(record.contains_key("ttl"));
    assert!(record.contains_key("ttl_update_on_access"));
}

// ============================================================================
// FieldType Tests
// ============================================================================

#[test]
fn test_field_type_string() {
    let field: FieldType = "hello".into();
    match field {
        FieldType::String(s) => assert_eq!(s, "hello"),
        _ => panic!("Expected String"),
    }
}

#[test]
fn test_field_type_integer() {
    let field: FieldType = 42i64.into();
    match field {
        FieldType::Integer(i) => assert_eq!(i, 42),
        _ => panic!("Expected Integer"),
    }
}

#[test]
fn test_field_type_i32() {
    let field: FieldType = 42i32.into();
    match field {
        FieldType::Integer(i) => assert_eq!(i, 42),
        _ => panic!("Expected Integer"),
    }
}

#[test]
fn test_field_type_float() {
    let field: FieldType = 3.15f64.into();
    match field {
        FieldType::Float(f) => assert!((f - 3.15).abs() < f64::EPSILON),
        _ => panic!("Expected Float"),
    }
}

#[test]
fn test_field_type_boolean() {
    let field: FieldType = true.into();
    match field {
        FieldType::Boolean(b) => assert!(b),
        _ => panic!("Expected Boolean"),
    }
}

#[test]
fn test_field_type_factory_methods() {
    let s = FieldType::string("test");
    assert!(matches!(s, FieldType::String(_)));

    let i = FieldType::integer(42);
    assert!(matches!(i, FieldType::Integer(42)));

    let f = FieldType::float(3.15);
    assert!(matches!(f, FieldType::Float(_)));

    let b = FieldType::boolean(true);
    assert!(matches!(b, FieldType::Boolean(true)));

    let n = FieldType::null();
    assert!(matches!(n, FieldType::Null));
}

#[test]
fn test_field_type_vector() {
    let vec = FieldType::vector(vec![0.1, 0.2, 0.3]);
    match vec {
        FieldType::Vector(v) => assert_eq!(v.len(), 3),
        _ => panic!("Expected Vector"),
    }
}

// ============================================================================
// Query Tests
// ============================================================================

#[test]
fn test_query_default() {
    let query = Query::new();
    assert!(query.filter.is_none());
    assert!(query.sort.is_none());
    assert!(query.limit.is_none());
    assert!(query.skip.is_none());
}

#[test]
fn test_query_with_all_options() {
    let query = Query::new()
        .filter(json!({"status": "active"}))
        .sort(json!([{"field": "created_at", "ascending": false}]))
        .limit(10)
        .skip(20)
        .bypass_cache(true)
        .bypass_ripple(false);

    assert!(query.filter.is_some());
    assert!(query.sort.is_some());
    assert_eq!(query.limit, Some(10));
    assert_eq!(query.skip, Some(20));
    assert_eq!(query.bypass_cache, Some(true));
    assert_eq!(query.bypass_ripple, Some(false));
}

// ============================================================================
// QueryBuilder Tests
// ============================================================================

#[test]
fn test_query_builder_eq() {
    let query = QueryBuilder::new().eq("status", "active").build();

    assert!(query.filter.is_some());
    let filter = query.filter.unwrap();
    assert_eq!(filter["type"], "Condition");
    assert_eq!(filter["content"]["operator"], "Eq");
}

#[test]
fn test_query_builder_comparison_operators() {
    let query = QueryBuilder::new()
        .gt("age", 18)
        .lt("age", 65)
        .gte("score", 80)
        .lte("score", 100)
        .build();

    assert!(query.filter.is_some());
    let filter = query.filter.unwrap();
    // Multiple filters are combined with AND
    assert_eq!(filter["type"], "Logical");
    assert_eq!(filter["content"]["operator"], "And");
}

#[test]
fn test_query_builder_in_array() {
    let query = QueryBuilder::new()
        .in_array("status", vec![json!("active"), json!("pending")])
        .build();

    assert!(query.filter.is_some());
}

#[test]
fn test_query_builder_string_operators() {
    let query = QueryBuilder::new()
        .contains("email", "@example.com")
        .starts_with("name", "John")
        .ends_with("domain", ".com")
        .build();

    assert!(query.filter.is_some());
}

#[test]
fn test_query_builder_logical_operators() {
    let query = QueryBuilder::new()
        .or(vec![
            json!({"type": "Condition", "content": {"field": "status", "operator": "Eq", "value": "active"}}),
            json!({"type": "Condition", "content": {"field": "status", "operator": "Eq", "value": "pending"}}),
        ])
        .build();

    assert!(query.filter.is_some());
    let filter = query.filter.unwrap();
    assert_eq!(filter["type"], "Logical");
    assert_eq!(filter["content"]["operator"], "Or");
}

#[test]
fn test_query_builder_sorting() {
    let query = QueryBuilder::new()
        .sort_desc("created_at")
        .sort_asc("name")
        .build();

    assert!(query.sort.is_some());
    let sort = query.sort.unwrap();
    let sort_arr = sort.as_array().unwrap();
    assert_eq!(sort_arr.len(), 2);
}

#[test]
fn test_query_builder_pagination() {
    let query = QueryBuilder::new().page(2, 20).build();

    assert_eq!(query.limit, Some(20));
    assert_eq!(query.skip, Some(40)); // page 2 * 20 items = skip 40
}

#[test]
fn test_query_builder_flags() {
    let query = QueryBuilder::new()
        .bypass_cache(true)
        .bypass_ripple(true)
        .build();

    assert_eq!(query.bypass_cache, Some(true));
    assert_eq!(query.bypass_ripple, Some(true));
}

// ============================================================================
// SearchQuery Tests
// ============================================================================

#[test]
fn test_search_query_builder() {
    let query = SearchQuery::new("rust programming")
        .language("english")
        .fuzzy(true)
        .min_score(0.5)
        .limit(10);

    assert_eq!(query.query, "rust programming");
    assert_eq!(query.language, Some("english".to_string()));
    assert_eq!(query.fuzzy, Some(true));
    assert_eq!(query.min_score, Some(0.5));
    assert_eq!(query.limit, Some(10));
}

#[test]
fn test_search_query_vector_params() {
    let query = SearchQuery::new("test")
        .vector(vec![0.1, 0.2, 0.3])
        .vector_field("embedding")
        .vector_metric("cosine")
        .vector_k(5)
        .vector_threshold(0.8);

    assert_eq!(query.vector, Some(vec![0.1, 0.2, 0.3]));
    assert_eq!(query.vector_field, Some("embedding".to_string()));
    assert_eq!(query.vector_metric, Some("cosine".to_string()));
    assert_eq!(query.vector_k, Some(5));
    assert_eq!(query.vector_threshold, Some(0.8));
}

#[test]
fn test_search_query_hybrid() {
    let query = SearchQuery::new("test").text_weight(0.7).vector_weight(0.3);

    assert_eq!(query.text_weight, Some(0.7));
    assert_eq!(query.vector_weight, Some(0.3));
}

#[test]
fn test_search_query_text_options() {
    let query = SearchQuery::new("test")
        .fields("name,description")
        .weights("name:2.0,description:1.0")
        .enable_stemming(true)
        .boost_exact(true)
        .case_sensitive(false)
        .max_edit_distance(2);

    assert_eq!(query.fields, Some("name,description".to_string()));
    assert_eq!(query.weights, Some("name:2.0,description:1.0".to_string()));
    assert_eq!(query.enable_stemming, Some(true));
    assert_eq!(query.boost_exact, Some(true));
    assert_eq!(query.case_sensitive, Some(false));
    assert_eq!(query.max_edit_distance, Some(2));
}

// ============================================================================
// Error Type Tests
// ============================================================================

#[test]
fn test_error_is_retryable() {
    assert!(Error::Timeout.is_retryable());
    assert!(Error::Connection("test".to_string()).is_retryable());
    assert!(Error::ServiceUnavailable("test".to_string()).is_retryable());
    assert!(
        Error::RateLimit {
            retry_after_secs: 30
        }
        .is_retryable()
    );

    assert!(!Error::NotFound.is_retryable());
    assert!(!Error::api(401, "unauthorized").is_retryable());
    assert!(!Error::Validation("test".to_string()).is_retryable());
}

#[test]
fn test_error_retry_delay() {
    assert_eq!(
        Error::RateLimit {
            retry_after_secs: 60
        }
        .retry_delay_secs(),
        Some(60)
    );
    assert_eq!(
        Error::ServiceUnavailable("test".to_string()).retry_delay_secs(),
        Some(10)
    );
    assert_eq!(Error::Timeout.retry_delay_secs(), Some(5));
    assert_eq!(
        Error::Connection("test".to_string()).retry_delay_secs(),
        Some(3)
    );
    assert_eq!(Error::NotFound.retry_delay_secs(), None);
}

#[test]
fn test_error_display() {
    let err = Error::api(404, "Resource not found");
    assert_eq!(format!("{}", err), "API error (404): Resource not found");

    let err = Error::Timeout;
    assert_eq!(format!("{}", err), "Operation timed out");

    let err = Error::NotFound;
    assert_eq!(format!("{}", err), "Record not found");
}

// ============================================================================
// Restore Operations Tests
// ============================================================================

#[tokio::test]
async fn test_restore_deleted_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _restore_mock = server
        .mock("POST", "/api/trash/users/record_123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"status": "success", "restored": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.restore_deleted("users", "record_123").await;
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[tokio::test]
async fn test_restore_deleted_returns_false_when_not_restored() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _restore_mock = server
        .mock("POST", "/api/trash/users/missing")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"status": "success", "restored": false}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    assert!(!client.restore_deleted("users", "missing").await.unwrap());
}

#[tokio::test]
async fn test_restore_collection_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _restore_mock = server
        .mock("POST", "/api/trash/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"status": "success", "cleared_count": 5}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.restore_collection("users").await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 5);
}

#[tokio::test]
async fn test_restore_collection_counts_reports_both_counts() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // A tombstone can be cleared while its record's data is gone, so the two
    // counts differ; each must come from its own server field.
    let _restore_mock = server
        .mock("POST", "/api/trash/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({"status": "success", "cleared_count": 5, "records_restored": 3}).to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.restore_collection_counts("users").await.unwrap();
    assert_eq!(
        result,
        ekodb_client::RestoreCollectionResult {
            cleared_count: 5,
            records_restored: Some(3),
        }
    );
    // The plain method still returns the cleared count, not the recovered one.
    assert_eq!(client.restore_collection("users").await.unwrap(), 5);
}

#[tokio::test]
async fn test_restore_collection_counts_without_records_restored_is_none() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // Servers before 0.72.7 send only cleared_count: absent must stay absent,
    // never be guessed from cleared_count.
    let _restore_mock = server
        .mock("POST", "/api/trash/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"status": "success", "cleared_count": 5}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.restore_collection_counts("users").await.unwrap();
    assert_eq!(result.cleared_count, 5);
    assert_eq!(result.records_restored, None);
}

// ============================================================================
// KV Advanced Tests
// ============================================================================

#[tokio::test]
async fn test_kv_exists_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _kv_mock = server
        .mock("GET", "/api/kv/get/test_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"value": "exists"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.kv_exists("test_key").await;
    assert!(result.is_ok());
    assert!(result.unwrap());
}

// Note: kv_exists_not_found requires specific error handling - covered by integration tests

// ============================================================================
// Batch Update Test
// ============================================================================

// Note: batch_update and find_all require complex types - covered by integration tests

// ============================================================================
// Transaction Status Test
// ============================================================================

#[tokio::test]
async fn test_get_transaction_status_success() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _tx_mock = server
        .mock("GET", "/api/transactions/tx_123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"state": "Active", "operations_count": 2}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .get_transaction_status("tx_123")
        .await
        .expect("transaction status request should succeed");
    assert_eq!(result["state"], "Active");
    assert_eq!(result["operations_count"], 2);
}

// Note: Functions, Chat, Search tests require complex mock setup
// These are covered by integration tests

// ============================================================================
// Convenience Methods Tests
// ============================================================================

#[tokio::test]
async fn test_upsert_inserts_when_not_found() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // Missing IDs must be detected before update because a successful-looking
    // missing update is not proof that a record was persisted.
    let _find_mock = server
        .mock("GET", "/api/find/users/user123")
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body(json!({"error": "Not found"}).to_string())
        .create_async()
        .await;

    // Mock insert endpoint succeeding
    let _insert_mock = server
        .mock("POST", "/api/insert/users")
        .match_body(Matcher::Json(json!({"id": "user123", "name": "John Doe"})))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user123", "name": "John Doe"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let record = Record::new()
        .field("id", "different-id")
        .field("name", "John Doe");
    let result = client.upsert("users", "user123", record, None).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_upsert_updates_when_exists() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("GET", "/api/find/users/user123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user123", "name": "John Doe"}).to_string())
        .create_async()
        .await;

    // Mock update endpoint succeeding
    let _update_mock = server
        .mock("PUT", "/api/update/users/user123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user123", "name": "John Doe Updated"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let record = Record::new().field("name", "John Doe Updated");
    let result = client.upsert("users", "user123", record, None).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_find_one_returns_some_when_found() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("POST", "/api/find/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([{"id": "user123", "email": "test@example.com"}]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.find_one("users", "email", "test@example.com").await;

    assert!(result.is_ok());
    let record = result.unwrap();
    assert!(record.is_some());
}

#[tokio::test]
async fn test_find_one_returns_none_when_not_found() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("POST", "/api/find/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .find_one("users", "email", "notfound@example.com")
        .await;

    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[tokio::test]
async fn test_exists_returns_true_when_found() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("GET", "/api/find/users/user123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user123", "name": "John"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.exists("users", "user123").await;

    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[tokio::test]
async fn test_exists_returns_false_when_not_found() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _find_mock = server
        .mock("GET", "/api/find/users/user123")
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body(json!({"error": "Not found"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.exists("users", "user123").await;

    assert!(result.is_ok());
    assert!(!result.unwrap());
}

#[tokio::test]
async fn test_paginate_calculates_skip_correctly() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // Page 2 with page_size 10 should skip 10 records
    let _find_mock = server
        .mock("POST", "/api/find/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([{"id": "user11", "name": "User 11"}]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.paginate("users", 2, 10).await;

    assert!(result.is_ok());
    assert_eq!(result.unwrap().len(), 1);
}

#[tokio::test]
async fn test_paginate_first_page_skips_zero() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    // Page 1 with page_size 10 should skip 0 records
    let _find_mock = server
        .mock("POST", "/api/find/users")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!([{"id": "user1", "name": "User 1"}]).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client.paginate("users", 1, 10).await;

    assert!(result.is_ok());
    assert_eq!(result.unwrap().len(), 1);
}

#[test]
fn test_record_field_builder() {
    let record = Record::new()
        .field("name", "John Doe")
        .field("age", 30)
        .field("active", true);

    assert_eq!(record.len(), 3);
    assert!(record.contains_key("name"));
    assert!(record.contains_key("age"));
    assert!(record.contains_key("active"));
}

#[test]
fn test_record_field_builder_chaining() {
    let record = Record::new()
        .field("field1", "value1")
        .field("field2", 42)
        .field("field3", true)
        .field("field4", "value4");

    assert_eq!(record.len(), 4);
}

#[test]
fn test_record_field_builder_empty() {
    let record = Record::new();
    assert!(record.is_empty());
    assert_eq!(record.len(), 0);
}

// ============================================================================
// SWR Function Tests
// ============================================================================

#[test]
fn test_swr_function_serialization() {
    use ekodb_client::Function;
    use std::collections::HashMap;

    let swr = Function::SWR {
        cache_key: "user:{{user_id}}".to_string(),
        ttl: json!("15m"),
        url: "https://api.example.com/users/{{user_id}}".to_string(),
        method: "GET".to_string(),
        headers: Some(HashMap::from([(
            "User-Agent".to_string(),
            "ekoDB-Client".to_string(),
        )])),
        body: None,
        timeout_seconds: Some(30),
        output_field: Some("user_data".to_string()),
        collection: None,
    };

    let serialized = serde_json::to_value(&swr).expect("Should serialize");

    assert_eq!(serialized["cache_key"], "user:{{user_id}}");
    assert_eq!(serialized["ttl"], "15m");
    assert_eq!(
        serialized["url"],
        "https://api.example.com/users/{{user_id}}"
    );
    assert_eq!(serialized["method"], "GET");
    assert_eq!(serialized["timeout_seconds"], 30);
    assert_eq!(serialized["output_field"], "user_data");
}

#[test]
fn test_swr_function_with_audit_collection() {
    use ekodb_client::Function;

    let swr = Function::SWR {
        cache_key: "product:{{id}}".to_string(),
        ttl: json!("1h"),
        url: "https://api.example.com/products/{{id}}".to_string(),
        method: "GET".to_string(),
        headers: None,
        body: None,
        timeout_seconds: None,
        output_field: Some("product".to_string()),
        collection: Some("swr_audit_trail".to_string()),
    };

    let serialized = serde_json::to_value(&swr).expect("Should serialize");

    assert_eq!(serialized["collection"], "swr_audit_trail");
}

#[test]
fn test_swr_function_with_post_body() {
    use ekodb_client::Function;

    let swr = Function::SWR {
        cache_key: "api:{{resource}}".to_string(),
        ttl: json!(900), // Integer seconds
        url: "https://api.example.com/resource".to_string(),
        method: "POST".to_string(),
        headers: None,
        body: Some(json!({"query": "{{query}}"})),
        timeout_seconds: Some(60),
        output_field: None,
        collection: None,
    };

    let serialized = serde_json::to_value(&swr).expect("Should serialize");

    assert_eq!(serialized["method"], "POST");
    assert_eq!(serialized["body"]["query"], "{{query}}");
    assert_eq!(serialized["ttl"], 900);
}

#[test]
fn test_swr_function_ttl_formats() {
    use ekodb_client::Function;

    // Duration string
    let swr1 = Function::SWR {
        cache_key: "test".to_string(),
        ttl: json!("30m"),
        url: "https://example.com".to_string(),
        method: "GET".to_string(),
        headers: None,
        body: None,
        timeout_seconds: None,
        output_field: None,
        collection: None,
    };
    let ser1 = serde_json::to_value(&swr1).unwrap();
    assert_eq!(ser1["ttl"], "30m");

    // Integer seconds
    let swr2 = Function::SWR {
        cache_key: "test".to_string(),
        ttl: json!(1800),
        url: "https://example.com".to_string(),
        method: "GET".to_string(),
        headers: None,
        body: None,
        timeout_seconds: None,
        output_field: None,
        collection: None,
    };
    let ser2 = serde_json::to_value(&swr2).unwrap();
    assert_eq!(ser2["ttl"], 1800);

    // ISO timestamp
    let swr3 = Function::SWR {
        cache_key: "test".to_string(),
        ttl: json!("2024-12-31T23:59:59Z"),
        url: "https://example.com".to_string(),
        method: "GET".to_string(),
        headers: None,
        body: None,
        timeout_seconds: None,
        output_field: None,
        collection: None,
    };
    let ser3 = serde_json::to_value(&swr3).unwrap();
    assert_eq!(ser3["ttl"], "2024-12-31T23:59:59Z");
}

#[test]
fn test_swr_function_deserialization() {
    use ekodb_client::Function;

    let json_data = json!({
        "type": "SWR",
        "cache_key": "user:123",
        "ttl": "15m",
        "url": "https://api.example.com/users/123",
        "method": "GET",
        "output_field": "user_data"
    });

    let function: Function = serde_json::from_value(json_data).expect("Should deserialize");

    match function {
        Function::SWR {
            cache_key,
            ttl,
            url,
            method,
            output_field,
            ..
        } => {
            assert_eq!(cache_key, "user:123");
            assert_eq!(ttl, json!("15m"));
            assert_eq!(url, "https://api.example.com/users/123");
            assert_eq!(method, "GET");
            assert_eq!(output_field, Some("user_data".to_string()));
        }
        _ => panic!("Expected SWR function"),
    }
}

// ============================================================================
// Atomic Field Action Tests
// ============================================================================

#[tokio::test]
async fn test_update_with_action_increment() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _action_mock = server
        .mock("PUT", "/api/update/counters/rec_1/action/increment")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "id": "rec_1",
                "views": 42
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .update_with_action(
            "counters",
            "rec_1",
            "increment",
            "views",
            FieldType::Number(ekodb_client::NumberValue::Integer(1)),
        )
        .await;

    assert!(result.is_ok());
    let record = result.unwrap();
    assert_eq!(record.get_string("id").unwrap(), "rec_1");
}

#[tokio::test]
async fn test_update_with_action_push() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _action_mock = server
        .mock("PUT", "/api/update/lists/rec_2/action/push")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "id": "rec_2",
                "tags": ["rust", "new-tag"]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .update_with_action(
            "lists",
            "rec_2",
            "push",
            "tags",
            FieldType::String("new-tag".into()),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_update_with_action_clear() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _action_mock = server
        .mock("PUT", "/api/update/data/rec_3/action/clear")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "rec_3", "temp": 0}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .update_with_action("data", "rec_3", "clear", "temp", FieldType::Null)
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_update_with_action_not_found() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _action_mock = server
        .mock("PUT", "/api/update/counters/missing/action/increment")
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body(json!({"error": "Record not found"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let result = client
        .update_with_action(
            "counters",
            "missing",
            "increment",
            "views",
            FieldType::Number(ekodb_client::NumberValue::Integer(1)),
        )
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn test_update_with_action_sequence() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _seq_mock = server
        .mock("PUT", "/api/update/sequence/game/player_1")
        .match_header("content-type", "application/json")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "id": "player_1",
                "score": 110,
                "lives": 2,
                "log": ["hit"]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = Client::builder()
        .base_url(server.url())
        .api_key("test-api-key")
        .should_retry(false)
        .serialization_format(ekodb_client::SerializationFormat::MessagePack)
        .build()
        .expect("Failed to create test client");

    let actions = vec![
        (
            "increment".to_string(),
            "score".to_string(),
            FieldType::Number(ekodb_client::NumberValue::Integer(10)),
        ),
        (
            "decrement".to_string(),
            "lives".to_string(),
            FieldType::Number(ekodb_client::NumberValue::Integer(1)),
        ),
        (
            "push".to_string(),
            "log".to_string(),
            FieldType::String("hit".into()),
        ),
    ];

    let result = client
        .update_with_action_sequence("game", "player_1", actions)
        .await;

    assert!(result.is_ok());
    let record = result.unwrap();
    assert_eq!(record.get_string("id").unwrap(), "player_1");
}

#[tokio::test]
async fn test_update_with_action_sequence_error() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _seq_mock = server
        .mock("PUT", "/api/update/sequence/data/rec_x")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(
            json!({"error": "Failed to apply action 'increment': field not numeric"}).to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let actions = vec![(
        "increment".to_string(),
        "name".to_string(),
        FieldType::Number(ekodb_client::NumberValue::Integer(1)),
    )];

    let result = client
        .update_with_action_sequence("data", "rec_x", actions)
        .await;

    assert!(result.is_err());
}

// ============================================================================
// Goal CRUD Tests
// ============================================================================

#[tokio::test]
async fn test_goal_create() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/goals")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "goal_1", "title": "Test Goal", "status": "active"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.goal_create(json!({"title": "Test Goal"})).await;
    assert!(result.is_ok());
    let goal = result.unwrap();
    assert_eq!(goal["id"], "goal_1");
    assert_eq!(goal["title"], "Test Goal");
}

#[tokio::test]
async fn test_goal_list() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/goals")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"goals": [{"id": "goal_1"}, {"id": "goal_2"}]}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.goal_list().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_goal_get() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/goals/goal_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "goal_1", "title": "Test Goal"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.goal_get("goal_1").await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["id"], "goal_1");
}

#[tokio::test]
async fn test_goal_update() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("PUT", "/api/chat/goals/goal_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "goal_1", "title": "Updated"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .goal_update("goal_1", json!({"title": "Updated"}))
        .await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["title"], "Updated");
}

#[tokio::test]
async fn test_goal_delete() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("DELETE", "/api/chat/goals/goal_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"ok": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.goal_delete("goal_1").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_goal_search() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock(
            "GET",
            Matcher::Regex(r"/api/chat/goals/search\?q=.*".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"goals": [{"id": "goal_1"}]}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.goal_search("test query").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_goal_complete() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/goals/goal_1/complete")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "goal_1", "status": "pending_review"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .goal_complete("goal_1", json!({"summary": "Done"}))
        .await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["status"], "pending_review");
}

#[tokio::test]
async fn test_goal_approve() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/goals/goal_1/approve")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "goal_1", "status": "in_progress"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.goal_approve("goal_1").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_goal_reject() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/goals/goal_1/reject")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "goal_1", "status": "failed"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .goal_reject("goal_1", json!({"reason": "Bad plan"}))
        .await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["status"], "failed");
}

#[tokio::test]
async fn test_goal_step_start() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/goals/goal_1/steps/0/start")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "goal_1"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.goal_step_start("goal_1", 0).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_goal_step_complete() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/goals/goal_1/steps/0/complete")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "goal_1"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .goal_step_complete("goal_1", 0, json!({"result": "Step done"}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_goal_step_fail() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/goals/goal_1/steps/0/fail")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "goal_1"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .goal_step_fail("goal_1", 0, json!({"error": "Step failed"}))
        .await;
    assert!(result.is_ok());
}

// ============================================================================
// Task CRUD Tests
// ============================================================================

#[tokio::test]
async fn test_task_create() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/tasks")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "task_1", "name": "Test Task", "status": "active"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .task_create(json!({"name": "Test Task", "cron": "0 * * * *"}))
        .await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["id"], "task_1");
}

#[tokio::test]
async fn test_task_list() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/tasks")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"tasks": []}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.task_list().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_task_get() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/tasks/task_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "task_1", "name": "Test Task"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.task_get("task_1").await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["id"], "task_1");
}

#[tokio::test]
async fn test_task_update() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("PUT", "/api/chat/tasks/task_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "task_1", "name": "Updated"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .task_update("task_1", json!({"name": "Updated"}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_task_delete() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("DELETE", "/api/chat/tasks/task_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"ok": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.task_delete("task_1").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_task_due() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock(
            "GET",
            Matcher::Regex(r"/api/chat/tasks/due\?now=.*".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"tasks": []}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.task_due("2026-03-20T00:00:00Z").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_task_start() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/tasks/task_1/start")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "task_1", "status": "running"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.task_start("task_1").await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["status"], "running");
}

#[tokio::test]
async fn test_task_succeed() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/tasks/task_1/succeed")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "task_1", "status": "active"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .task_succeed("task_1", json!({"output": "Success"}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_task_fail() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/tasks/task_1/fail")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "task_1", "status": "active"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .task_fail("task_1", json!({"error": "Timeout"}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_task_pause() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/tasks/task_1/pause")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "task_1", "status": "paused"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.task_pause("task_1").await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["status"], "paused");
}

#[tokio::test]
async fn test_task_resume() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/tasks/task_1/resume")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "task_1", "status": "active"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .task_resume("task_1", json!({"next_run": "2026-03-21T00:00:00Z"}))
        .await;
    assert!(result.is_ok());
}

// ============================================================================
// Agent CRUD Tests
// ============================================================================

#[tokio::test]
async fn test_agent_create() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("POST", "/api/chat/agents")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "agent_1", "name": "TestAgent"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .agent_create(json!({"name": "TestAgent", "system_prompt": "You help."}))
        .await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["name"], "TestAgent");
}

#[tokio::test]
async fn test_agent_list() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/agents")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"agents": []}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.agent_list().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_agent_get() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/agents/agent_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "agent_1", "name": "TestAgent"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.agent_get("agent_1").await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["id"], "agent_1");
}

#[tokio::test]
async fn test_agent_get_by_name() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/agents/by-name/TestAgent")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "agent_1", "name": "TestAgent"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.agent_get_by_name("TestAgent").await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["name"], "TestAgent");
}

#[tokio::test]
async fn test_agent_update() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("PUT", "/api/chat/agents/agent_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "agent_1", "name": "Updated"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client
        .agent_update("agent_1", json!({"name": "Updated"}))
        .await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap()["name"], "Updated");
}

#[tokio::test]
async fn test_agent_delete() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("DELETE", "/api/chat/agents/agent_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"ok": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.agent_delete("agent_1").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_agents_by_deployment() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/agents/by-deployment/deploy_1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"agents": [{"id": "agent_1"}]}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.agents_by_deployment("deploy_1").await;
    assert!(result.is_ok());
}

// ============================================================================
// Goal/Task/Agent Error Tests
// ============================================================================

#[tokio::test]
async fn test_goal_get_not_found() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/goals/nonexistent")
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body("Not Found")
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.goal_get("nonexistent").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_task_get_not_found() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/tasks/nonexistent")
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body("Not Found")
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.task_get("nonexistent").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_agent_get_not_found() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);
    let _mock = server
        .mock("GET", "/api/chat/agents/nonexistent")
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body("Not Found")
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.agent_get("nonexistent").await;
    assert!(result.is_err());
}

// ============================================================================
// parameter_ref helper — structural placeholders across mutation stages
// ============================================================================
//
// Feature parity with Stage.param (TS), Parameter (Go), parameter_ref
// (Python), and Parameter (Kotlin). Verifies the JSON shape + that
// Function::Insert, UpdateById, Update, and BatchInsert accept a structural
// parameter placeholder in their record/updates/filter fields.
// Requires ekoDB >= 0.41.0 for the server to actually resolve these.

#[test]
fn test_parameter_ref_shape() {
    use ekodb_client::parameter_ref;
    let v = parameter_ref("record");
    assert_eq!(v["type"], "Parameter");
    assert_eq!(v["name"], "record");
}

#[test]
fn test_parameter_ref_arbitrary_name() {
    use ekodb_client::parameter_ref;
    assert_eq!(parameter_ref("user_id")["name"], "user_id");
    assert_eq!(parameter_ref("updates")["name"], "updates");
}

#[test]
fn test_insert_function_accepts_structural_parameter() {
    use ekodb_client::{Function, parameter_ref};
    let stage = Function::Insert {
        collection: "users".to_string(),
        record: parameter_ref("record"),
        bypass_ripple: None,
        ttl: None,
    };

    let json = serde_json::to_value(&stage).expect("serialize");
    assert_eq!(json["type"], "Insert");
    assert_eq!(json["collection"], "users");
    assert_eq!(json["record"]["type"], "Parameter");
    assert_eq!(json["record"]["name"], "record");
}

#[test]
fn test_insert_function_accepts_per_field_placeholders() {
    use ekodb_client::{Function, parameter_ref};
    let stage = Function::Insert {
        collection: "items".to_string(),
        record: serde_json::json!({
            "label": "{{label}}",
            "parent_id": parameter_ref("parent_id"),
            "kind": "item",
            "tags": parameter_ref("tags"),
        }),
        bypass_ripple: None,
        ttl: None,
    };

    let json = serde_json::to_value(&stage).expect("serialize");
    let record = &json["record"];
    assert_eq!(record["label"], "{{label}}");
    assert_eq!(record["kind"], "item");
    assert_eq!(record["parent_id"]["type"], "Parameter");
    assert_eq!(record["parent_id"]["name"], "parent_id");
    assert_eq!(record["tags"]["type"], "Parameter");
    assert_eq!(record["tags"]["name"], "tags");
}

#[test]
fn test_update_by_id_accepts_structural_parameter() {
    use ekodb_client::{Function, parameter_ref};
    let stage = Function::UpdateById {
        collection: "items".to_string(),
        record_id: "{{id}}".to_string(),
        updates: parameter_ref("updates"),
        bypass_ripple: None,
        ttl: None,
    };

    let json = serde_json::to_value(&stage).expect("serialize");
    assert_eq!(json["type"], "UpdateById");
    assert_eq!(json["record_id"], "{{id}}");
    assert_eq!(json["updates"]["type"], "Parameter");
    assert_eq!(json["updates"]["name"], "updates");
}

#[test]
fn test_update_with_structural_filter_and_updates() {
    use ekodb_client::{Function, QueryExpression, parameter_ref};
    let filter = serde_json::json!({
        "type": "Condition",
        "content": {
            "field": "id",
            "operator": "Eq",
            "value": parameter_ref("id"),
        }
    });
    let stage = Function::Update {
        collection: "items".to_string(),
        filter: QueryExpression::try_from(filter).expect("valid query expression"),
        updates: parameter_ref("updates"),
        bypass_ripple: None,
        ttl: None,
    };

    let json = serde_json::to_value(&stage).expect("serialize");
    let filter_value = &json["filter"]["content"]["value"];
    assert_eq!(filter_value["type"], "Parameter");
    assert_eq!(filter_value["name"], "id");
    assert_eq!(json["updates"]["type"], "Parameter");
    assert_eq!(json["updates"]["name"], "updates");
}

#[test]
fn test_batch_insert_accepts_per_record_structural_parameters() {
    use ekodb_client::{Function, parameter_ref};
    let stage = Function::BatchInsert {
        collection: "audit_log".to_string(),
        records: serde_json::json!([
            {
                "actor": parameter_ref("user_id"),
                "at": "{{now}}",
                "message": "created"
            },
            {
                "actor": parameter_ref("user_id"),
                "at": "{{now}}",
                "message": "initialized"
            },
        ]),
        bypass_ripple: None,
    };

    let json = serde_json::to_value(&stage).expect("serialize");
    assert_eq!(json["type"], "BatchInsert");
    let records = json["records"].as_array().expect("records is array");
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["actor"]["name"], "user_id");
    assert_eq!(records[0]["at"], "{{now}}");
    assert_eq!(records[1]["message"], "initialized");
}

// ============================================================================
// Crypto primitives: BcryptHash, BcryptVerify, RandomToken (ekoDB >= 0.41.0)
// ============================================================================
//
// Serialization-shape tests only — runtime behavior is covered by the
// server-side integration tests.

#[test]
fn test_bcrypt_hash_stage_serializes_with_text_placeholder() {
    use ekodb_client::Function;
    let stage = Function::BcryptHash {
        plain: "{{password}}".to_string(),
        cost: Some(12),
        output_field: "password_hash".to_string(),
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    assert_eq!(json["type"], "BcryptHash");
    assert_eq!(json["plain"], "{{password}}");
    assert_eq!(json["cost"], 12);
    assert_eq!(json["output_field"], "password_hash");
}

#[test]
fn test_bcrypt_hash_stage_omits_cost_when_none() {
    use ekodb_client::Function;
    let stage = Function::BcryptHash {
        plain: "{{password}}".to_string(),
        cost: None,
        output_field: "pw_hash".to_string(),
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    assert!(
        json.get("cost").is_none(),
        "cost must be absent (not even serialized as null) when None, got {:?}",
        json.get("cost")
    );
}

#[test]
fn test_bcrypt_verify_stage_serializes() {
    use ekodb_client::Function;
    let stage = Function::BcryptVerify {
        plain: "{{password}}".to_string(),
        hash_field: "password_hash".to_string(),
        output_field: "valid".to_string(),
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    assert_eq!(json["type"], "BcryptVerify");
    assert_eq!(json["plain"], "{{password}}");
    assert_eq!(json["hash_field"], "password_hash");
    assert_eq!(json["output_field"], "valid");
}

#[test]
fn test_random_token_stage_serializes_with_hex_default() {
    use ekodb_client::Function;
    let stage = Function::RandomToken {
        bytes: 32,
        encoding: Some("hex".to_string()),
        output_field: "session_token".to_string(),
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    assert_eq!(json["type"], "RandomToken");
    assert_eq!(json["bytes"], 32);
    assert_eq!(json["encoding"], "hex");
    assert_eq!(json["output_field"], "session_token");
}

#[test]
fn test_random_token_stage_omits_encoding_when_none() {
    use ekodb_client::Function;
    let stage = Function::RandomToken {
        bytes: 16,
        encoding: None,
        output_field: "token".to_string(),
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    assert!(
        json.get("encoding").is_none(),
        "encoding must be absent (not even serialized as null) when None",
    );
}

#[test]
fn test_crypto_stages_roundtrip_through_serde() {
    use ekodb_client::Function;
    let stages = [
        Function::BcryptHash {
            plain: "{{password}}".to_string(),
            cost: Some(12),
            output_field: "password_hash".to_string(),
        },
        Function::BcryptVerify {
            plain: "{{password}}".to_string(),
            hash_field: "password_hash".to_string(),
            output_field: "valid".to_string(),
        },
        Function::RandomToken {
            bytes: 32,
            encoding: Some("base64url".to_string()),
            output_field: "token".to_string(),
        },
    ];

    for stage in stages {
        let json = serde_json::to_value(&stage).expect("serialize");
        let back: Function = serde_json::from_value(json.clone()).expect("deserialize");
        let json2 = serde_json::to_value(&back).expect("re-serialize");
        assert_eq!(
            json, json2,
            "crypto stage must round-trip through serde unchanged"
        );
    }
}

// ============================================================================
// JWT primitives: JwtSign, JwtVerify (ekoDB >= 0.42.0)
// ============================================================================
//
// Serialization-shape tests only — runtime behavior is covered by the
// server-side integration tests.

#[test]
fn test_jwt_sign_stage_serializes_with_text_placeholders() {
    use ekodb_client::Function;
    let mut claims = std::collections::HashMap::new();
    claims.insert(
        "sub".to_string(),
        serde_json::Value::String("{{user_id}}".to_string()),
    );
    let stage = Function::JwtSign {
        claims,
        secret: "{{env.JWT_SECRET}}".to_string(),
        algorithm: Some("HS256".to_string()),
        expires_in_secs: Some(3600),
        output_field: "token".to_string(),
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    assert_eq!(json["type"], "JwtSign");
    assert_eq!(json["claims"]["sub"], "{{user_id}}");
    assert_eq!(json["secret"], "{{env.JWT_SECRET}}");
    assert_eq!(json["algorithm"], "HS256");
    assert_eq!(json["expires_in_secs"], 3600);
    assert_eq!(json["output_field"], "token");
}

#[test]
fn test_jwt_sign_stage_omits_optional_fields_when_none() {
    use ekodb_client::Function;
    let stage = Function::JwtSign {
        claims: std::collections::HashMap::new(),
        secret: "x".to_string(),
        algorithm: None,
        expires_in_secs: None,
        output_field: "t".to_string(),
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    // Strict absence — `#[serde(skip_serializing_if = "Option::is_none")]`
    // means a `None` field should not appear in the JSON at all. An
    // explicit `null` would be a regression.
    assert!(
        json.get("algorithm").is_none(),
        "algorithm must be absent when None"
    );
    assert!(
        json.get("expires_in_secs").is_none(),
        "expires_in_secs must be absent when None"
    );
}

#[test]
fn test_jwt_verify_stage_serializes() {
    use ekodb_client::Function;
    let stage = Function::JwtVerify {
        token_field: "auth_token".to_string(),
        secret: "{{env.JWT_SECRET}}".to_string(),
        algorithm: Some("HS512".to_string()),
        output_field: "claims".to_string(),
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    assert_eq!(json["type"], "JwtVerify");
    assert_eq!(json["token_field"], "auth_token");
    assert_eq!(json["secret"], "{{env.JWT_SECRET}}");
    assert_eq!(json["algorithm"], "HS512");
    assert_eq!(json["output_field"], "claims");
}

#[test]
fn test_jwt_stages_roundtrip_through_serde() {
    use ekodb_client::Function;
    let mut claims = std::collections::HashMap::new();
    claims.insert(
        "sub".to_string(),
        serde_json::Value::String("u-1".to_string()),
    );
    claims.insert(
        "role".to_string(),
        serde_json::Value::String("admin".to_string()),
    );
    let stages = [
        Function::JwtSign {
            claims,
            secret: "{{env.JWT_SECRET}}".to_string(),
            algorithm: Some("HS256".to_string()),
            expires_in_secs: Some(900),
            output_field: "token".to_string(),
        },
        Function::JwtVerify {
            token_field: "token".to_string(),
            secret: "{{env.JWT_SECRET}}".to_string(),
            algorithm: None,
            output_field: "claims".to_string(),
        },
    ];

    for stage in stages {
        let json = serde_json::to_value(&stage).expect("serialize");
        let back: Function = serde_json::from_value(json.clone()).expect("deserialize");
        let json2 = serde_json::to_value(&back).expect("re-serialize");
        assert_eq!(
            json, json2,
            "JWT stage must round-trip through serde unchanged"
        );
    }
}

// ============================================================================
// EmailSend (ekoDB >= 0.42.0)
// ============================================================================

#[test]
fn test_email_send_stage_serializes_with_full_payload() {
    use ekodb_client::Function;
    let stage = Function::EmailSend {
        to: "alice@example.com".to_string(),
        subject: "Welcome".to_string(),
        body: "Hi Alice".to_string(),
        from: "bot@example.com".to_string(),
        reply_to: Some("support@example.com".to_string()),
        api_key: "{{env.SENDGRID_API_KEY}}".to_string(),
        provider: Some("sendgrid".to_string()),
        html: Some(true),
        output_field: Some("send_result".to_string()),
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    assert_eq!(json["type"], "EmailSend");
    assert_eq!(json["to"], "alice@example.com");
    assert_eq!(json["subject"], "Welcome");
    assert_eq!(json["from"], "bot@example.com");
    assert_eq!(json["reply_to"], "support@example.com");
    assert_eq!(json["api_key"], "{{env.SENDGRID_API_KEY}}");
    assert_eq!(json["provider"], "sendgrid");
    assert_eq!(json["html"], true);
    assert_eq!(json["output_field"], "send_result");
}

#[test]
fn test_email_send_stage_omits_optional_fields_when_none() {
    use ekodb_client::Function;
    let stage = Function::EmailSend {
        to: "x@example.com".to_string(),
        subject: "s".to_string(),
        body: "b".to_string(),
        from: "f@example.com".to_string(),
        reply_to: None,
        api_key: "x".to_string(),
        provider: None,
        html: None,
        output_field: None,
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    // Strict absence — these fields use `#[serde(skip_serializing_if =
    // "Option::is_none")]`, so an explicit `null` would be a regression.
    for k in &["reply_to", "provider", "html", "output_field"] {
        assert!(
            json.get(*k).is_none(),
            "{k} must be absent (not even serialized as null) when None"
        );
    }
}

#[test]
fn test_email_send_stage_roundtrips_through_serde() {
    use ekodb_client::Function;
    let stage = Function::EmailSend {
        to: "u@example.com".to_string(),
        subject: "Hi".to_string(),
        body: "<p>Hi</p>".to_string(),
        from: "f@example.com".to_string(),
        reply_to: None,
        api_key: "{{env.SENDGRID_API_KEY}}".to_string(),
        provider: Some("sendgrid".to_string()),
        html: Some(true),
        output_field: None,
    };
    let json = serde_json::to_value(&stage).expect("serialize");
    let back: Function = serde_json::from_value(json.clone()).expect("deserialize");
    let json2 = serde_json::to_value(&back).expect("re-serialize");
    assert_eq!(json, json2);
}

// ===== Crypto + concurrency stages =====

#[test]
fn test_hmac_stages_serialize_and_round_trip() {
    use ekodb_client::Function;
    let sign = Function::HmacSign {
        input: "{{payload}}".to_string(),
        secret: "{{env.SIGNING_KEY}}".to_string(),
        algorithm: Some("sha256".to_string()),
        output_field: "mac".to_string(),
        encoding: Some("hex".to_string()),
    };
    let json = serde_json::to_value(&sign).unwrap();
    assert_eq!(json["type"], "HmacSign");
    assert_eq!(json["algorithm"], "sha256");
    let back: Function = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&back).unwrap(), json);

    let verify = Function::HmacVerify {
        input: "{{payload}}".to_string(),
        provided_mac: "{{mac}}".to_string(),
        secret: "{{env.SIGNING_KEY}}".to_string(),
        algorithm: None,
        encoding: None,
        output_field: "ok".to_string(),
    };
    let json = serde_json::to_value(&verify).unwrap();
    assert_eq!(json["type"], "HmacVerify");
    // optional algorithm + encoding omitted when None
    assert!(json.get("algorithm").is_none() || json["algorithm"].is_null());
}

#[test]
fn test_aes_uuid_totp_stages_serialize() {
    use ekodb_client::Function;
    let enc = Function::AesEncrypt {
        plaintext: "{{secret_payload}}".to_string(),
        key: "{{env.DATA_KEY}}".to_string(),
        key_encoding: Some("hex".to_string()),
        output_field: "envelope".to_string(),
    };
    assert_eq!(serde_json::to_value(&enc).unwrap()["type"], "AesEncrypt");

    let dec = Function::AesDecrypt {
        ciphertext_field: "envelope".to_string(),
        key: "{{env.DATA_KEY}}".to_string(),
        key_encoding: None,
        output_field: "plain".to_string(),
    };
    assert_eq!(serde_json::to_value(&dec).unwrap()["type"], "AesDecrypt");

    let uid = Function::UuidGenerate {
        output_field: "id".to_string(),
    };
    assert_eq!(serde_json::to_value(&uid).unwrap()["type"], "UuidGenerate");

    let totp = Function::TotpGenerate {
        secret: "{{env.TOTP_SECRET}}".to_string(),
        digits: Some(6),
        period: Some(30),
        algorithm: Some("sha1".to_string()),
        output_field: "code".to_string(),
    };
    assert_eq!(serde_json::to_value(&totp).unwrap()["type"], "TotpGenerate");
}

#[test]
fn test_base64_hex_slugify_stages_serialize() {
    use ekodb_client::Function;
    let b = Function::Base64Encode {
        input: "{{txt}}".to_string(),
        url_safe: Some(true),
        output_field: "b64".to_string(),
    };
    let j = serde_json::to_value(&b).unwrap();
    assert_eq!(j["type"], "Base64Encode");
    assert_eq!(j["url_safe"], true);

    let h = Function::HexEncode {
        input: "{{txt}}".to_string(),
        output_field: "hex".to_string(),
    };
    assert_eq!(serde_json::to_value(&h).unwrap()["type"], "HexEncode");

    let s = Function::Slugify {
        input: "{{title}}".to_string(),
        output_field: "slug".to_string(),
    };
    assert_eq!(serde_json::to_value(&s).unwrap()["type"], "Slugify");
}

#[test]
fn test_idempotency_rate_limit_lock_stages_serialize() {
    use ekodb_client::Function;
    let idem = Function::IdempotencyClaim {
        key: "{{idempotency_key}}".to_string(),
        ttl_secs: 3600,
        output_field: "claim".to_string(),
    };
    let j = serde_json::to_value(&idem).unwrap();
    assert_eq!(j["type"], "IdempotencyClaim");
    assert_eq!(j["ttl_secs"], 3600);

    let rl = Function::RateLimit {
        key: "user-{{user_id}}".to_string(),
        limit: 100,
        window_secs: 60,
        on_exceed: Some("skip".to_string()),
        output_field: "rl".to_string(),
    };
    let j = serde_json::to_value(&rl).unwrap();
    assert_eq!(j["type"], "RateLimit");
    assert_eq!(j["on_exceed"], "skip");

    let acq = Function::LockAcquire {
        key: "{{resource_id}}".to_string(),
        ttl_secs: 30,
        output_field: "lock".to_string(),
    };
    assert_eq!(serde_json::to_value(&acq).unwrap()["type"], "LockAcquire");

    let rel = Function::LockRelease {
        key: "{{resource_id}}".to_string(),
        token: "{{lock.token}}".to_string(),
        output_field: "rel".to_string(),
    };
    assert_eq!(serde_json::to_value(&rel).unwrap()["type"], "LockRelease");
}

// ============================================================================
// Chat Compaction Tests (POST /api/chat/{id}/compact)
// ============================================================================

#[tokio::test]
async fn test_compact_chat_success() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    // Verifies method, path, that `keep_recent` is sent in the JSON body, and
    // that the full response shape decodes into `CompactChatResponse`.
    let compact_mock = server
        .mock("POST", "/api/chat/chat_123/compact")
        .match_header("authorization", "Bearer test-jwt-token")
        .match_body(Matcher::Json(json!({ "keep_recent": 10 })))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "folded": 7,
                "kept_recent": 10,
                "summary_chars": 512,
                "summary_message_id": "msg_summary_1",
                "already_compact": false
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.compact_chat("chat_123", Some(10)).await;

    compact_mock.assert_async().await;
    let resp = result.expect("compact_chat should succeed");
    assert_eq!(resp.folded, 7);
    assert_eq!(resp.kept_recent, 10);
    assert_eq!(resp.summary_chars, 512);
    assert_eq!(resp.summary_message_id.as_deref(), Some("msg_summary_1"));
    assert!(!resp.already_compact);
}

#[tokio::test]
async fn test_compact_chat_already_compact_omits_keep_recent() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    // `None` keep_recent must be omitted from the body (serde skips it), and the
    // "nothing to fold" response decodes with a null summary_message_id.
    let compact_mock = server
        .mock("POST", "/api/chat/chat_abc/compact")
        .match_body(Matcher::Json(json!({})))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "folded": 0,
                "kept_recent": 3,
                "summary_chars": 0,
                "summary_message_id": null,
                "already_compact": true
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.compact_chat("chat_abc", None).await;

    compact_mock.assert_async().await;
    let resp = result.expect("compact_chat should succeed");
    assert_eq!(resp.folded, 0);
    assert!(resp.already_compact);
    assert!(resp.summary_message_id.is_none());
}

// ============================================================================
// Transaction path-encoding Tests
// ============================================================================

#[tokio::test]
async fn test_create_savepoint_encodes_reserved_chars_in_path() {
    // The transaction id and savepoint name are caller-supplied. A name with a
    // space or a `/` must be percent-encoded into the path (space -> %20, `/` ->
    // %2F), never as `+` (which a query encoder would produce) and never raw
    // (which would corrupt the path structure). The transaction id only appears
    // in the path; the name is carried in the JSON body for create.
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    // mockito matches the raw (percent-encoded) request path.
    let sp_mock = server
        .mock("POST", "/api/transactions/tx%20a%2Fb/savepoints")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"ok": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.create_savepoint("tx a/b", "sp 1/x").await;

    sp_mock.assert_async().await;
    assert!(result.is_ok(), "create_savepoint failed: {:?}", result);
}

#[tokio::test]
async fn test_rollback_to_savepoint_encodes_reserved_chars_in_path() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    // Space -> %20 (NOT +), `/` -> %2F, for both the transaction id and the
    // user-supplied savepoint name.
    let sp_mock = server
        .mock(
            "POST",
            "/api/transactions/tx%20a%2Fb/savepoints/sp%201%2Fx/rollback",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"ok": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.rollback_to_savepoint("tx a/b", "sp 1/x").await;

    sp_mock.assert_async().await;
    assert!(result.is_ok(), "rollback_to_savepoint failed: {:?}", result);
}

#[tokio::test]
async fn test_release_savepoint_encodes_reserved_chars_in_path() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    let sp_mock = server
        .mock(
            "DELETE",
            "/api/transactions/tx%20a%2Fb/savepoints/sp%201%2Fx",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"ok": true}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let result = client.release_savepoint("tx a/b", "sp 1/x").await;

    sp_mock.assert_async().await;
    assert!(result.is_ok(), "release_savepoint failed: {:?}", result);
}

#[tokio::test]
async fn test_delete_with_options_encodes_transaction_id_in_query() {
    // A transaction id containing reserved query chars (`&`, space) must be
    // percent-encoded into the query string. Matcher::UrlEncoded decodes the
    // query before matching, so this asserts the value round-trips exactly.
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    let delete_mock = server
        .mock("DELETE", "/api/delete/users/user_123")
        .match_query(Matcher::UrlEncoded(
            "transaction_id".into(),
            "tx a&b".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({"id": "user_123"}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let opts = ekodb_client::options::DeleteOptions::new().transaction_id("tx a&b");
    let result = client.delete_with_options("users", "user_123", opts).await;

    delete_mock.assert_async().await;
    assert!(result.is_ok(), "delete_with_options failed: {:?}", result);
}

// ============================================================================
// SSE chat stream: error frames
// ============================================================================

// A frame the server names `error` is an error whatever its payload calls the
// message — a `message`-only payload is an `Error` event, not a frame to skip.
#[tokio::test]
async fn test_sse_frame_named_error_is_an_error_whatever_its_payload_calls_the_message() {
    use ekodb_client::websocket::ChatStreamEvent;
    let mut server = Server::new_async().await;
    let _token = mock_token_endpoint(&mut server);
    let _stream = server
        .mock("POST", "/api/chat/c1/messages/stream")
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_body("event: token\ndata: {\"token\":\"Hel\"}\n\nevent: error\ndata: {\"message\":\"boom\"}\n\n")
        .create();
    let client = create_test_client(&server).await;

    let mut rx = client
        .chat_message_stream("c1", ekodb_client::ChatMessageRequest::new("hi"))
        .await
        .expect("stream opens");
    let mut events = Vec::new();
    while let Some(event) = rx.recv().await {
        events.push(event);
    }

    assert_eq!(events.len(), 2, "{events:?}");
    assert!(
        matches!(&events[0], ChatStreamEvent::Chunk(content) if content == "Hel"),
        "{events:?}"
    );
    match &events[1] {
        ChatStreamEvent::Error(err) => {
            assert_eq!(err.message, "boom");
            assert!(!err.is_provider_failure());
        }
        other => panic!("expected an error event, got {other:?}"),
    }
}

// ============================================================================
// Schema Constraints Tests
// ============================================================================

// The server's schema-constraints-update request body has exactly one
// top-level field: `constraints`. Pin the outgoing wire shape
// with an exact-match body so a regression back to a `fields` envelope (as
// docs.ekodb.io mistakenly described for the never-implemented
// `update_schema`) fails this test rather than shipping silently.
#[tokio::test]
async fn test_update_schema_constraints_sends_constraints_envelope() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _mock = server
        .mock("PUT", "/api/schemas/users")
        .match_body(Matcher::Json(json!({
            "constraints": {
                "email": {
                    "required": true,
                    "unique": true
                }
            }
        })))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let mut constraints = std::collections::HashMap::new();
    constraints.insert(
        "email".to_string(),
        SchemaConstraintUpdate {
            required: Some(true),
            unique: Some(true),
            ..Default::default()
        },
    );

    let result = client.update_schema_constraints("users", constraints).await;

    _mock.assert_async().await;
    assert!(
        result.is_ok(),
        "update_schema_constraints failed: {:?}",
        result
    );
}

// A `SchemaConstraintUpdate` with only one field set must serialize with only
// that field present — proving `skip_serializing_if` actually keeps a partial
// update partial instead of sending nulls for every other attribute.
#[tokio::test]
async fn test_update_schema_constraints_omits_unset_fields() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _mock = server
        .mock("PUT", "/api/schemas/products")
        .match_body(Matcher::Json(json!({
            "constraints": {
                "price": {
                    "max": 9999.99
                }
            }
        })))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let mut constraints = std::collections::HashMap::new();
    constraints.insert(
        "price".to_string(),
        SchemaConstraintUpdate {
            max: Some(9999.99),
            ..Default::default()
        },
    );

    let result = client
        .update_schema_constraints("products", constraints)
        .await;

    _mock.assert_async().await;
    assert!(
        result.is_ok(),
        "update_schema_constraints failed: {:?}",
        result
    );
}

// The server compares a constraint update's `field_type` in exact case, so the
// client must put `"String"` on the wire even when the caller wrote `"string"`.
#[tokio::test]
async fn test_update_schema_constraints_sends_field_type_in_exact_case() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _mock = server
        .mock("PUT", "/api/schemas/users")
        .match_body(Matcher::Json(json!({
            "constraints": { "name": { "field_type": "String", "required": true } }
        })))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let constraints = std::collections::HashMap::from([(
        "name".to_string(),
        SchemaConstraintUpdate {
            field_type: Some("string".to_string()),
            required: Some(true),
            ..Default::default()
        },
    )]);

    let result = client.update_schema_constraints("users", constraints).await;

    _mock.assert_async().await;
    assert!(
        result.is_ok(),
        "update_schema_constraints failed: {result:?}"
    );
}

// An unknown field type is refused before any PUT is sent.
#[tokio::test]
async fn test_update_schema_constraints_rejects_unknown_field_type_before_request() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let put = server
        .mock("PUT", "/api/schemas/users")
        .with_status(200)
        .expect(0)
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let constraints = std::collections::HashMap::from([(
        "name".to_string(),
        SchemaConstraintUpdate {
            field_type: Some("Text".to_string()),
            ..Default::default()
        },
    )]);

    let err = client
        .update_schema_constraints("users", constraints)
        .await
        .expect_err("an unknown field type must be refused");

    put.assert_async().await;
    let message = err.to_string();
    assert!(
        message.contains("\"name\"") && message.contains("Unknown field type"),
        "{message}"
    );
}

// A schema that bypasses the builders (deserialized from JSON, as the Python
// binding does with a dict) still reaches the wire in exact case.
#[tokio::test]
async fn test_create_collection_sends_raw_schema_field_types_in_exact_case() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let _mock = server
        .mock("POST", "/api/collections/users")
        .match_body(Matcher::PartialJson(json!({
            "fields": {
                "name": { "field_type": "String" },
                "id": { "field_type": "UUID" },
                "at": { "field_type": "DateTime" }
            }
        })))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({}).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let schema: Schema = serde_json::from_value(json!({
        "fields": {
            "name": { "field_type": "string" },
            "id": { "field_type": "uuid" },
            "at": { "field_type": "DATETIME" }
        }
    }))
    .expect("schema JSON");

    let result = client.create_collection("users", schema).await;

    _mock.assert_async().await;
    assert!(result.is_ok(), "create_collection failed: {result:?}");
}

// An unknown field type in a schema is refused before any POST is sent.
#[tokio::test]
async fn test_create_collection_rejects_unknown_field_type_before_request() {
    let mut server = Server::new_async().await;

    let _token_mock = mock_token_endpoint(&mut server);

    let post = server
        .mock("POST", "/api/collections/users")
        .with_status(200)
        .expect(0)
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let schema: Schema = serde_json::from_value(json!({
        "fields": { "name": { "field_type": "Text" } }
    }))
    .expect("schema JSON");

    let err = client
        .create_collection("users", schema)
        .await
        .expect_err("an unknown field type must be refused");

    post.assert_async().await;
    let message = err.to_string();
    assert!(
        message.contains("\"name\"") && message.contains("Unknown field type"),
        "{message}"
    );
}

/// A WebSocket server for one request: it reads the client's Hello (if any) and its request,
/// answers the request with `reply(&request)`, and returns the request for the test to inspect.
async fn ws_answer_one(
    reply: impl FnOnce(&serde_json::Value) -> serde_json::Value + Send + 'static,
) -> (u16, tokio::task::JoinHandle<serde_json::Value>) {
    use futures_util::{SinkExt, StreamExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        loop {
            let message = ws.next().await.expect("a frame").expect("a readable frame");
            let text = match message {
                tokio_tungstenite::tungstenite::Message::Text(text) => text.to_string(),
                _ => continue,
            };
            let request: serde_json::Value = serde_json::from_str(&text).unwrap();
            if request["type"] == "Hello" {
                continue;
            }
            let answer = reply(&request);
            ws.send(tokio_tungstenite::tungstenite::Message::Text(
                answer.to_string().into(),
            ))
            .await
            .unwrap();
            return request;
        }
    });
    (port, server)
}

fn ws_client(port: u16) -> ekodb_client::WebSocketClient {
    ekodb_client::WebSocketClient::new(format!("ws://127.0.0.1:{port}/api/ws"), "token").unwrap()
}

/// #413: a WebSocket raw completion sends its fields in `payload`, with a `messageId`, so the
/// server can read it and the answer reaches the caller. Before, the fields went at the top level
/// with no id, and the call waited until the connection closed.
#[tokio::test]
async fn test_ws_raw_completion_sends_a_payload_and_gets_its_answer() {
    let (port, server) = ws_answer_one(|request| {
        json!({
            "type": "Success",
            "messageId": request["messageId"],
            "payload": {"data": {"content": "hi"}},
        })
    })
    .await;
    let request = ekodb_client::RawCompletionRequest {
        system_prompt: "s".to_string(),
        message: "m".to_string(),
        provider: None,
        model: Some("small".to_string()),
        max_tokens: None,
    };
    let answer = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        ws_client(port).raw_completion(&request),
    )
    .await
    .expect("the answer reaches the caller")
    .expect("a completion");
    assert_eq!(answer.content, "hi");

    let sent = server.await.unwrap();
    assert_eq!(sent["type"], "RawComplete");
    assert!(
        sent["messageId"].as_str().is_some_and(|id| !id.is_empty()),
        "{sent}"
    );
    assert_eq!(
        sent["payload"],
        json!({"system_prompt": "s", "message": "m", "model": "small"})
    );
    assert!(
        sent.get("system_prompt").is_none(),
        "no field at the top level: {sent}"
    );
}

/// #414: a WebSocket text search sends its field list as `search_fields`, with the `language`
/// the server's options type requires.
#[tokio::test]
async fn test_ws_text_search_sends_search_fields() {
    let (port, server) = ws_answer_one(|request| {
        json!({"type": "Success", "messageId": request["messageId"], "payload": {"data": []}})
    })
    .await;
    let hits = ws_client(port)
        .text_search("docs", "alpha", Some(vec!["title".to_string()]), Some(5))
        .await
        .expect("a search");
    assert!(hits.is_empty());
    let sent = server.await.unwrap();
    assert_eq!(sent["type"], "TextSearch");
    assert_eq!(
        sent["payload"]["options"],
        json!({"search_fields": ["title"], "limit": 5, "language": "english"})
    );
}

/// #415: a WebSocket create with no schema sends one with an empty `fields`.
#[tokio::test]
async fn test_ws_create_collection_without_a_schema_sends_empty_fields() {
    let (port, server) = ws_answer_one(|request| {
        json!({"type": "Success", "messageId": request["messageId"], "payload": {"data": null}})
    })
    .await;
    ws_client(port)
        .create_collection("things", None)
        .await
        .expect("a create");
    let sent = server.await.unwrap();
    assert_eq!(sent["type"], "CreateCollection");
    assert_eq!(
        sent["payload"],
        json!({"name": "things", "schema": {"fields": {}}})
    );
}

/// A WebSocket create sends a JSON schema's field types in the server's exact case.
#[tokio::test]
async fn test_ws_create_collection_sends_field_types_in_exact_case() {
    let (port, server) = ws_answer_one(|request| {
        json!({"type": "Success", "messageId": request["messageId"], "payload": {"data": null}})
    })
    .await;
    let schema = json!({"fields": {
        "name": {"field_type": "string", "required": true},
        "id": {"field_type": "UUID"},
        "at": {"field_type": "DATETIME"}
    }});
    ws_client(port)
        .create_collection("things", Some(schema.clone()))
        .await
        .expect("a create");
    let sent = server.await.unwrap();
    assert_eq!(sent["type"], "CreateCollection");
    assert_eq!(
        sent["payload"],
        json!({"name": "things", "schema": {"fields": {
            "name": {"field_type": "String", "required": true},
            "id": {"field_type": "UUID"},
            "at": {"field_type": "DateTime"}
        }}})
    );
    assert_eq!(
        schema["fields"]["name"]["field_type"], "string",
        "the caller's schema is not modified"
    );
}

/// A WebSocket create with an unknown field type is refused before anything is sent.
#[tokio::test]
async fn test_ws_create_collection_rejects_unknown_field_type_before_request() {
    let (port, server) = ws_answer_one(|request| {
        json!({"type": "Success", "messageId": request["messageId"], "payload": {"data": null}})
    })
    .await;
    for bad in [json!("Text"), json!(""), json!(7)] {
        let err = ws_client(port)
            .create_collection(
                "things",
                Some(json!({"fields": {"bad": {"field_type": bad}}})),
            )
            .await
            .expect_err("an unknown field type must be refused");
        let message = err.to_string();
        assert!(
            message.contains("\"bad\"") && message.contains("Unknown field type"),
            "{message}"
        );
    }
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(300), server)
            .await
            .is_err(),
        "no CreateCollection request may reach the server"
    );
}

fn composite_unique_request() -> QueryIndexRequest {
    QueryIndexRequest {
        label: "one_membership_per_person".into(),
        fields: vec!["person_id".into(), "club_id".into()],
        index_type: QueryIndexType::Hash,
        unique: true,
        sparse: false,
    }
}

#[tokio::test]
async fn test_create_query_index_posts_the_composite_unique_definition() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    let create_mock = server
        .mock("POST", "/api/indexes/query/memberships")
        .match_header("authorization", "Bearer test-jwt-token")
        .match_body(Matcher::Json(json!({
            "label": "one_membership_per_person",
            "fields": ["person_id", "club_id"],
            "index_type": "Hash",
            "unique": true,
            "sparse": false
        })))
        .with_status(201)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "status": "success",
                "message": "Index 'one_membership_per_person' created successfully",
                "index": {
                    "label": "one_membership_per_person",
                    "collection": "memberships",
                    "fields": ["person_id", "club_id"],
                    "index_type": "Hash",
                    "unique": true,
                    "sparse": false
                }
            })
            .to_string(),
        )
        .expect(1)
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let index = client
        .create_query_index("memberships", &composite_unique_request())
        .await
        .unwrap();

    create_mock.assert_async().await;
    assert_eq!(index.label, "one_membership_per_person");
    assert_eq!(index.collection, "memberships");
    assert_eq!(index.field, None);
    assert_eq!(index.fields, ["person_id", "club_id"]);
    assert_eq!(index.index_type, QueryIndexType::Hash);
    assert!(index.unique);
    assert!(!index.sparse);
}

#[tokio::test]
async fn test_create_query_index_over_duplicates_is_409_naming_the_values() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    // The server refuses a unique index over stored duplicates with 409 and names the
    // shared values in its message; the client keeps that message on the error.
    let message = "cannot create a unique index on [person_id, club_id] in collection \
                   'memberships': stored records already share person_id=7, club_id=3";
    let _create_mock = server
        .mock("POST", "/api/indexes/query/memberships")
        .with_status(409)
        .with_header("content-type", "application/json")
        .with_body(json!({ "error": message }).to_string())
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let err = client
        .create_query_index("memberships", &composite_unique_request())
        .await
        .unwrap_err();

    match err {
        Error::Api {
            code,
            message: text,
        } => {
            assert_eq!(code, 409);
            assert!(
                text.contains("person_id=7, club_id=3"),
                "message was: {text}"
            );
        }
        other => panic!("expected Error::Api with status 409, got {other:?}"),
    }
}

#[tokio::test]
async fn test_create_query_index_that_already_exists_is_409() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    let _create_mock = server
        .mock("POST", "/api/indexes/query/memberships")
        .with_status(409)
        .with_header("content-type", "application/json")
        .with_body(
            json!({ "error": "An index on fields [person_id, club_id] already exists" })
                .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let err = client
        .create_query_index("memberships", &composite_unique_request())
        .await
        .unwrap_err();

    assert!(
        matches!(&err, Error::Api { code: 409, message } if message.contains("already exists")),
        "expected 409 Api naming the existing index, got {err:?}"
    );
}

#[tokio::test]
async fn test_create_query_index_is_sent_once_even_when_retries_are_enabled() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    // A 429 is retryable, so a retrying client would re-send the create. A create is not
    // idempotent (a lost response may already have built the index, and a re-sent create
    // answers 409), so it goes out once and the throttle reaches the caller.
    let create_mock = server
        .mock("POST", "/api/indexes/query/memberships")
        .with_status(429)
        .with_header("retry-after", "0")
        .expect(1)
        .create_async()
        .await;

    let client = Client::builder()
        .base_url(server.url())
        .api_key("test-api-key")
        .should_retry(true)
        .serialization_format(ekodb_client::SerializationFormat::Json)
        .build()
        .expect("Failed to create test client");
    let err = client
        .create_query_index("memberships", &composite_unique_request())
        .await
        .unwrap_err();

    create_mock.assert_async().await;
    assert!(
        matches!(&err, Error::RateLimit { .. }),
        "expected RateLimit after one send, got {err:?}"
    );
}

#[tokio::test]
async fn test_duplicate_insert_on_unique_index_is_400_and_not_retried() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    // Refused on a unique index: a 400 that repeats on every attempt, so it must reach the
    // caller after one request.
    let insert_mock = server
        .mock("POST", "/api/insert/memberships")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(json!({ "error": "unique index refused the write" }).to_string())
        .expect(1)
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let mut record = Record::new();
    record.insert("person_id", 7i64);
    record.insert("club_id", 3i64);

    let err = client
        .insert("memberships", record, None)
        .await
        .unwrap_err();

    insert_mock.assert_async().await;
    assert!(
        matches!(&err, Error::Api { code: 400, .. }),
        "expected 400 Api, got {err:?}"
    );
}

#[tokio::test]
async fn test_list_query_indexes_reads_single_and_composite_indexes() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    let _list_mock = server
        .mock("GET", "/api/indexes/query/memberships")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "collection": "memberships",
                "count": 2,
                "indexes": [
                    {
                        "label": "by_club",
                        "collection": "memberships",
                        "field": "club_id",
                        "fields": ["club_id"],
                        "index_type": "BTree",
                        "unique": false,
                        "sparse": false
                    },
                    {
                        "label": "one_membership_per_person",
                        "collection": "memberships",
                        "fields": ["person_id", "club_id"],
                        "index_type": "Hash",
                        "unique": true,
                        "sparse": true
                    }
                ]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    let indexes = client.list_query_indexes("memberships").await.unwrap();

    assert_eq!(indexes.len(), 2);
    assert_eq!(indexes[0].field.as_deref(), Some("club_id"));
    assert_eq!(indexes[0].index_type, QueryIndexType::BTree);
    assert_eq!(indexes[1].field, None);
    assert_eq!(indexes[1].fields, ["person_id", "club_id"]);
    assert!(indexes[1].unique);
    assert!(indexes[1].sparse);
}

#[tokio::test]
async fn test_delete_query_index_names_a_composite_index_by_its_joined_fields() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    let delete_mock = server
        .mock("DELETE", "/api/indexes/query/memberships/person_id+club_id")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({ "status": "success", "message": "Index deleted" }).to_string())
        .expect(1)
        .create_async()
        .await;

    let client = create_test_client(&server).await;
    client
        .delete_query_index("memberships", &["person_id", "club_id"])
        .await
        .unwrap();

    delete_mock.assert_async().await;
}

#[tokio::test]
async fn test_query_index_validation_refuses_before_any_request() {
    let mut server = Server::new_async().await;
    let _token_mock = mock_token_endpoint(&mut server);

    // None of these may reach the query-index routes.
    let no_create = server
        .mock("POST", "/api/indexes/query/memberships")
        .expect(0)
        .create_async()
        .await;
    let no_delete = server
        .mock(
            "DELETE",
            mockito::Matcher::Regex(r"^/api/indexes/query/memberships/".into()),
        )
        .expect(0)
        .create_async()
        .await;

    let client = create_test_client(&server).await;

    let mut empty_fields = composite_unique_request();
    empty_fields.fields.clear();
    assert!(matches!(
        client
            .create_query_index("memberships", &empty_fields)
            .await,
        Err(Error::Validation(_))
    ));

    let mut blank_label = composite_unique_request();
    blank_label.label = "  ".into();
    assert!(matches!(
        client.create_query_index("memberships", &blank_label).await,
        Err(Error::Validation(_))
    ));

    let mut plus_in_field = composite_unique_request();
    plus_in_field.fields = vec!["person+id".into()];
    assert!(matches!(
        client
            .create_query_index("memberships", &plus_in_field)
            .await,
        Err(Error::Validation(_))
    ));

    assert!(matches!(
        client.delete_query_index("memberships", &[]).await,
        Err(Error::Validation(_))
    ));
    assert!(matches!(
        client.delete_query_index("memberships", &["a+b"]).await,
        Err(Error::Validation(_))
    ));

    no_create.assert_async().await;
    no_delete.assert_async().await;
}
