use ekodb_client::admin::{AdminClient, CreateApiKeyRequest};
use mockito::Matcher;
use serde_json::json;

const BOOTSTRAP_KEY: &str = "bootstrap-test-key-0001";

fn first_key_request() -> CreateApiKeyRequest {
    serde_json::from_value(json!({
        "label": "first",
        "is_admin": false,
        "collection_permissions": {"users": ["read", "write"]},
        "function_permissions": {"report_*": ["call"]}
    }))
    .unwrap()
}

#[tokio::test]
async fn bootstrap_registration_posts_body_key_with_no_token_and_no_bearer() {
    let mut server = mockito::Server::new_async().await;
    let no_token = server
        .mock("POST", "/api/auth/token")
        .expect(0)
        .create_async()
        .await;
    let register = server
        .mock("POST", "/api/auth/register")
        .match_header("authorization", Matcher::Missing)
        .match_body(Matcher::Json(json!({
            "api_key": BOOTSTRAP_KEY,
            "label": "first",
            "is_admin": false,
            "collection_permissions": {"users": ["read", "write"]},
            "function_permissions": {"report_*": ["call"]}
        })))
        .with_body(
            json!({
                "id": "0123456789abcdef0123456789abcdef",
                "key": "registered-test-key-0001",
                "is_admin": false,
                "collection_permissions": {"users": {"read": true, "write": true}}
            })
            .to_string(),
        )
        .expect(1)
        .create_async()
        .await;

    let created =
        AdminClient::register_bootstrap_api_key(&server.url(), BOOTSTRAP_KEY, &first_key_request())
            .await
            .unwrap();

    assert_eq!(created.key, "registered-test-key-0001");
    assert!(created.collection_permissions["users"].read);
    no_token.assert_async().await;
    register.assert_async().await;
}

#[tokio::test]
async fn bootstrap_registration_error_never_echoes_either_key() {
    let mut server = mockito::Server::new_async().await;
    let _register = server
        .mock("POST", "/api/auth/register")
        .with_status(409)
        .with_body(r#"{"error":"This key is already registered"}"#)
        .create_async()
        .await;

    // `ApiKey` has no Debug (it holds a secret), so match rather than unwrap_err.
    let Err(error) =
        AdminClient::register_bootstrap_api_key(&server.url(), BOOTSTRAP_KEY, &first_key_request())
            .await
    else {
        panic!("a refused registration must not return a key");
    };

    assert!(!error.to_string().contains(BOOTSTRAP_KEY));
    assert!(!format!("{error:?}").contains(BOOTSTRAP_KEY));
    assert!(!error.to_string().contains("already registered"));
}

#[tokio::test]
async fn bootstrap_registration_is_sent_once_when_the_server_is_unavailable() {
    let mut server = mockito::Server::new_async().await;
    let register = server
        .mock("POST", "/api/auth/register")
        .with_status(503)
        .with_body(r#"{"error":"unavailable"}"#)
        .expect(1)
        .create_async()
        .await;

    let Err(error) =
        AdminClient::register_bootstrap_api_key(&server.url(), BOOTSTRAP_KEY, &first_key_request())
            .await
    else {
        panic!("a 503 must not return a key");
    };

    assert!(!error.to_string().contains(BOOTSTRAP_KEY));
    register.assert_async().await;
}

#[tokio::test]
async fn bootstrap_registration_unauthorized_is_sent_once_and_never_refreshed() {
    let mut server = mockito::Server::new_async().await;
    let no_token = server
        .mock("POST", "/api/auth/token")
        .expect(0)
        .create_async()
        .await;
    let register = server
        .mock("POST", "/api/auth/register")
        .with_status(401)
        .with_body(r#"{"error":"invalid admin credentials"}"#)
        .expect(1)
        .create_async()
        .await;

    let Err(error) =
        AdminClient::register_bootstrap_api_key(&server.url(), BOOTSTRAP_KEY, &first_key_request())
            .await
    else {
        panic!("a 401 must not return a key");
    };

    assert!(!error.to_string().contains(BOOTSTRAP_KEY));
    register.assert_async().await;
    no_token.assert_async().await;
}

#[tokio::test]
async fn bootstrap_registration_refuses_a_redirect_without_following_it() {
    let mut server = mockito::Server::new_async().await;
    let elsewhere = server
        .mock("POST", "/elsewhere/register")
        .expect(0)
        .create_async()
        .await;
    let register = server
        .mock("POST", "/api/auth/register")
        .with_status(307)
        .with_header("location", "/elsewhere/register")
        .expect(1)
        .create_async()
        .await;

    let Err(error) =
        AdminClient::register_bootstrap_api_key(&server.url(), BOOTSTRAP_KEY, &first_key_request())
            .await
    else {
        panic!("a redirect must not return a key");
    };

    assert!(!error.to_string().contains(BOOTSTRAP_KEY));
    register.assert_async().await;
    elsewhere.assert_async().await;
}

#[tokio::test]
async fn bootstrap_registration_rejects_blank_key_and_bad_pattern_before_any_request() {
    let mut server = mockito::Server::new_async().await;
    let no_request = server
        .mock("POST", "/api/auth/register")
        .expect(0)
        .create_async()
        .await;

    assert!(
        AdminClient::register_bootstrap_api_key(
            &server.url(),
            "   ",
            &CreateApiKeyRequest::default(),
        )
        .await
        .is_err()
    );

    let bad_pattern: CreateApiKeyRequest = serde_json::from_value(json!({
        "function_permissions": {"": ["call"]}
    }))
    .unwrap();
    assert!(
        AdminClient::register_bootstrap_api_key(&server.url(), BOOTSTRAP_KEY, &bad_pattern)
            .await
            .is_err()
    );
    no_request.assert_async().await;
}
