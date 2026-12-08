//! Read-only discovery views omit `functions`; full definitions include it.
//! Exercises the public `Client` entry points over HTTP against the shared
//! contract fixture (`test-fixtures/user-function-view-contract.json`).
use ekodb_client::{Client, UserFunction};
use mockito::{Matcher, Mock, Server, ServerGuard};
use serde_json::{Value, json};

const API_KEY: &str = "synthetic-api-key-0123456789-abcdef";

fn fixture() -> Value {
    serde_json::from_str(include_str!(
        "../../test-fixtures/user-function-view-contract.json"
    ))
    .unwrap()
}

async fn authed_server() -> ServerGuard {
    let mut server = Server::new_async().await;
    server
        .mock("POST", "/api/auth/token")
        .with_body(r#"{"token":"jwt-synthetic"}"#)
        .create_async()
        .await;
    server
}

fn client(server: &ServerGuard) -> Client {
    Client::builder()
        .base_url(server.url())
        .api_key(API_KEY)
        .should_retry(false)
        .build()
        .unwrap()
}

#[tokio::test]
async fn list_accepts_discovery_view_without_functions() {
    let fixture = fixture();
    let mut server = authed_server().await;
    server
        .mock("GET", "/api/functions")
        .with_body(json!([fixture["discovery_view"]]).to_string())
        .create_async()
        .await;

    let listed = client(&server).list_user_functions(None).await.unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].label, "orders_lookup");
    assert!(
        listed[0].functions.is_none(),
        "an omitted stage list must stay distinct from an empty one"
    );
}

#[tokio::test]
async fn get_accepts_discovery_view_without_functions() {
    let fixture = fixture();
    let mut server = authed_server().await;
    server
        .mock("GET", "/api/functions/orders_lookup")
        .with_body(fixture["discovery_view"].to_string())
        .create_async()
        .await;

    let function = client(&server)
        .get_user_function("orders_lookup")
        .await
        .unwrap();

    assert_eq!(function.http_path.as_deref(), Some("/orders/:id"));
    assert!(function.functions.is_none());
}

#[tokio::test]
async fn get_keeps_full_definition_stages() {
    let fixture = fixture();
    let mut server = authed_server().await;
    server
        .mock("GET", "/api/functions/orders_lookup")
        .with_body(fixture["full_definition"].to_string())
        .create_async()
        .await;

    let function = client(&server)
        .get_user_function("orders_lookup")
        .await
        .unwrap();

    assert_eq!(function.functions.as_ref().map(Vec::len), Some(1));
}

#[tokio::test]
async fn get_keeps_empty_stage_list_distinct_from_omitted() {
    let fixture = fixture();
    let mut server = authed_server().await;
    server
        .mock("GET", "/api/functions/orders_noop")
        .with_body(fixture["empty_stage_list"].to_string())
        .create_async()
        .await;

    let function = client(&server)
        .get_user_function("orders_noop")
        .await
        .unwrap();

    assert_eq!(function.functions.as_ref().map(Vec::len), Some(0));
}

fn discovery_view() -> UserFunction {
    serde_json::from_value(fixture()["discovery_view"].clone()).unwrap()
}

/// Mocks every route a write could reach, each expecting zero hits. A write refused
/// before it is sent leaves all of them untouched, including the token route.
async fn silent_server() -> (ServerGuard, Vec<Mock>) {
    let mut server = Server::new_async().await;
    let routes = vec![
        server
            .mock("POST", Matcher::Any)
            .expect(0)
            .create_async()
            .await,
        server
            .mock("PUT", Matcher::Any)
            .expect(0)
            .create_async()
            .await,
    ];
    (server, routes)
}

#[tokio::test]
async fn save_function_refuses_an_unset_stage_list_before_sending() {
    let (server, routes) = silent_server().await;
    let err = client(&server)
        .save_function(discovery_view())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("no stage list"), "{err}");
    for route in routes {
        route.assert_async().await;
    }
}

#[tokio::test]
async fn update_function_refuses_an_unset_stage_list_before_sending() {
    let (server, routes) = silent_server().await;
    let err = client(&server)
        .update_function("view-id", discovery_view())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("no stage list"), "{err}");
    for route in routes {
        route.assert_async().await;
    }
}

#[tokio::test]
async fn save_user_function_refuses_an_unset_stage_list_before_sending() {
    let (server, routes) = silent_server().await;
    let err = client(&server)
        .save_user_function(discovery_view())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("no stage list"), "{err}");
    for route in routes {
        route.assert_async().await;
    }
}

#[tokio::test]
async fn update_user_function_refuses_an_unset_stage_list_before_sending() {
    let (server, routes) = silent_server().await;
    let err = client(&server)
        .update_user_function("orders_lookup", discovery_view())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("no stage list"), "{err}");
    for route in routes {
        route.assert_async().await;
    }
}

#[test]
fn omitted_stage_list_is_not_serialized() {
    let function: UserFunction =
        serde_json::from_value(fixture()["discovery_view"].clone()).unwrap();
    let wire = serde_json::to_value(&function).unwrap();
    assert!(wire.get("functions").is_none());
}

#[test]
fn new_function_still_sends_an_empty_stage_list() {
    let function = UserFunction::new("noop", "No-op");
    let wire = serde_json::to_value(&function).unwrap();
    assert_eq!(wire["functions"], json!([]));
}

#[test]
fn with_function_on_a_view_without_stages_starts_a_one_element_list() {
    let stage: ekodb_client::Function =
        serde_json::from_value(json!({"type": "FindAll", "collection": "orders"})).unwrap();
    let view = discovery_view().with_function(stage);
    assert_eq!(view.functions.as_ref().map(Vec::len), Some(1));
}
