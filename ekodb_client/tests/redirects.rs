//! Redirect handling at the HTTP and WebSocket boundary, against local mock
//! servers on ephemeral ports.

use ekodb_client::admin::{AdminClient, CreateApiKeyRequest};
use ekodb_client::{
    AuthManager, ChatMessageRequest, Client, Error, Query, Record, RedirectPolicy, Result,
    ToggleForgottenRequest,
};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const API_KEY: &str = "mock-api-key";
const TOKEN: &str = "mock-bearer-token";

/// One request as a mock server read it off the wire.
#[derive(Clone, Debug)]
struct Seen {
    path: String,
    head: String,
    body: String,
}

impl Seen {
    fn method(&self) -> &str {
        self.head.split_whitespace().next().unwrap_or_default()
    }

    fn authorization(&self) -> Option<String> {
        self.head.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("authorization")
                .then(|| value.trim().to_string())
        })
    }
}

struct Reply {
    status: u16,
    location: Option<String>,
    body: String,
}

fn ok(body: &str) -> Reply {
    Reply {
        status: 200,
        location: None,
        body: body.to_string(),
    }
}

fn redirect(status: u16, location: impl Into<String>) -> Reply {
    Reply {
        status,
        location: Some(location.into()),
        body: String::new(),
    }
}

fn token() -> Reply {
    ok(&format!("{{\"token\":\"{TOKEN}\"}}"))
}

#[derive(Clone)]
struct Mock {
    port: u16,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Mock {
    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    fn hits(&self, path: &str) -> usize {
        self.seen().iter().filter(|s| s.path == path).count()
    }
}

/// Serve `handler(path, earlier_hits_of_this_path)` on an ephemeral port.
async fn mock<F>(handler: F) -> Mock
where
    F: Fn(&str, usize) -> Reply + Send + Sync + 'static,
{
    mock_on("127.0.0.1:0", handler).await
}

async fn mock_on<F>(address: &str, handler: F) -> Mock
where
    F: Fn(&str, usize) -> Reply + Send + Sync + 'static,
{
    let listener = TcpListener::bind(address).await.unwrap();
    let mock = Mock {
        port: listener.local_addr().unwrap().port(),
        seen: Arc::new(Mutex::new(Vec::new())),
    };
    let state = mock.clone();
    let handler = Arc::new(handler);
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let state = state.clone();
            let handler = handler.clone();
            tokio::spawn(async move {
                let mut data = Vec::new();
                let mut chunk = [0u8; 4096];
                let (head, body_start) = loop {
                    let read = socket.read(&mut chunk).await.unwrap_or(0);
                    if read == 0 {
                        return;
                    }
                    data.extend_from_slice(&chunk[..read]);
                    if let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                        break (String::from_utf8_lossy(&data[..end]).to_string(), end + 4);
                    }
                };
                let length = head
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().ok())?
                    })
                    .unwrap_or(0);
                while data.len() < body_start + length {
                    let read = socket.read(&mut chunk).await.unwrap_or(0);
                    if read == 0 {
                        break;
                    }
                    data.extend_from_slice(&chunk[..read]);
                }
                let path = head
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .to_string();
                let earlier = state.hits(&path);
                let reply = handler(&path, earlier);
                state.seen.lock().unwrap().push(Seen {
                    path,
                    head,
                    body: String::from_utf8_lossy(&data[body_start..]).to_string(),
                });
                let location = reply
                    .location
                    .map(|l| format!("Location: {l}\r\n"))
                    .unwrap_or_default();
                let response = format!(
                    "HTTP/1.1 {} Mock\r\n{location}Content-Type: application/json\r\n\
                     Content-Length: {}\r\nConnection: close\r\n\r\n{}",
                    reply.status,
                    reply.body.len(),
                    reply.body
                );
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.shutdown().await;
            });
        }
    });
    mock
}

/// A second server that would accept whatever is sent to it.
async fn sink() -> Mock {
    mock(|_, _| ok("{\"token\":\"stolen\",\"collections\":[]}")).await
}

fn client(base: &str) -> Client {
    Client::builder()
        .base_url(base)
        .api_key(API_KEY)
        .build()
        .unwrap()
}

/// Fails when a message holds a secret, naming its kind only: neither the
/// secret nor the message is printed. Every failure text is a literal.
fn assert_no_leak(message: &str, path_too: bool) {
    assert!(
        !message.contains("someone"),
        "the refusal leaked the user name"
    );
    assert!(
        !message.contains("hunter2"),
        "the refusal leaked the user information"
    );
    assert!(
        !message.contains("query-secret"),
        "the refusal leaked the query"
    );
    assert!(
        !message.contains("fragment-secret"),
        "the refusal leaked the fragment"
    );
    assert!(!message.contains(API_KEY), "the refusal leaked the API key");
    assert!(
        !path_too || !message.contains("/moved"),
        "the refusal leaked the path"
    );
}

fn assert_names(message: &str, status: u16, target: &str) {
    assert!(
        message.contains(&status.to_string()),
        "the refusal does not name status {status}"
    );
    assert!(
        message.contains(target),
        "the refusal does not name the target"
    );
}

fn assert_refused(message: &str, status: u16, target: &Mock) {
    assert_names(message, status, &format!("{}/moved", target.url()));
    assert_no_leak(message, false);
}

/// An admin refusal names the target's origin and no path: an admin path can
/// name a key.
fn assert_refused_admin(message: &str, status: u16, target: &Mock) {
    assert_names(message, status, &format!("{}/:", target.url()));
    assert_no_leak(message, true);
}

fn target_with_secrets(target: &Mock) -> String {
    format!(
        "http://someone:hunter2@127.0.0.1:{}/moved?q=query-secret#fragment-secret",
        target.port
    )
}

#[tokio::test]
async fn token_exchange_never_follows_a_redirect() {
    for status in [301, 302, 303, 307, 308] {
        let other = sink().await;
        let location = target_with_secrets(&other);
        let server = mock(move |_, _| redirect(status, location.clone())).await;

        let result = client(&server.url()).list_collections().await;

        assert!(other.seen().is_empty(), "{status}: the target was asked");
        assert_refused(&result.err().unwrap().to_string(), status, &other);
        assert_eq!(server.hits("/api/auth/token"), 1, "{status}: retried");
    }
}

#[tokio::test]
async fn token_refresh_after_a_401_never_follows_a_redirect() {
    for status in [307, 308] {
        let other = sink().await;
        let location = target_with_secrets(&other);
        let server = mock(move |path, earlier| match (path, earlier) {
            ("/api/auth/token", 0) => token(),
            ("/api/auth/token", _) => redirect(status, location.clone()),
            _ => Reply {
                status: 401,
                location: None,
                body: String::new(),
            },
        })
        .await;

        let result = client(&server.url()).list_collections().await;

        assert!(other.seen().is_empty(), "{status}: the target was asked");
        assert_refused(&result.err().unwrap().to_string(), status, &other);
        assert_eq!(server.hits("/api/auth/token"), 2, "{status}: retried");
    }
}

#[tokio::test]
async fn a_data_request_never_carries_the_token_to_another_port() {
    for status in [307, 308] {
        let other = sink().await;
        let location = format!("{}/moved", other.url());
        let server = mock(move |path, _| match path {
            "/api/auth/token" => token(),
            _ => redirect(status, location.clone()),
        })
        .await;

        let result = client(&server.url()).list_collections().await;

        let message = result.unwrap_err().to_string();
        assert_names(&message, status, &format!("{}/moved", other.url()));
        assert_eq!(other.seen().len(), 0, "{status}: the target was asked");
    }
}

#[tokio::test]
async fn a_data_request_never_carries_the_token_to_another_host() {
    let other = sink().await;
    let location = format!("http://localhost:{}/moved", other.port);
    let named = location.clone();
    let server = mock(move |path, _| match path {
        "/api/auth/token" => token(),
        _ => redirect(307, location.clone()),
    })
    .await;

    let result = client(&server.url()).list_collections().await;

    assert_names(&result.unwrap_err().to_string(), 307, &named);
    assert_eq!(other.seen().len(), 0, "the target was asked");
}

#[tokio::test]
async fn a_second_hop_on_the_other_origin_never_gets_the_token_back() {
    let other = mock(|path, _| match path {
        "/moved" => redirect(307, "/again"),
        _ => ok("{\"collections\":[]}"),
    })
    .await;
    let location = format!("{}/moved", other.url());
    let server = mock(move |path, _| match path {
        "/api/auth/token" => token(),
        _ => redirect(307, location.clone()),
    })
    .await;

    let result = client(&server.url())
        .insert("things", Record::new(), None)
        .await;

    let message = result.unwrap_err().to_string();
    assert_names(&message, 307, &format!("{}/moved", other.url()));
    assert_eq!(other.seen().len(), 0, "the target was asked");
}

#[tokio::test]
async fn sse_subscribe_never_carries_the_token_across_origins() {
    let other = mock(|path, _| match path {
        "/moved" => redirect(307, "/again"),
        _ => ok(""),
    })
    .await;
    let location = format!("{}/moved", other.url());
    let server = mock(move |path, _| match path {
        "/api/auth/token" => token(),
        _ => redirect(307, location.clone()),
    })
    .await;

    let result = client(&server.url())
        .subscribe_sse("things", None, None)
        .await;

    let message = result.err().unwrap().to_string();
    assert_names(&message, 307, &format!("{}/moved", other.url()));
    assert_eq!(other.seen().len(), 0, "the target was asked");
}

#[tokio::test]
async fn websocket_upgrade_never_follows_a_redirect() {
    for status in [307, 308] {
        let other = sink().await;
        let location = target_with_secrets(&other);
        let server = mock(move |path, _| match path {
            "/api/auth/token" => token(),
            _ => redirect(status, location.clone()),
        })
        .await;

        let ws = client(&server.url()).connect_ws().await.unwrap();
        let result = ws.subscribe("things", None, None).await;

        assert!(other.seen().is_empty(), "{status}: the target was asked");
        assert_refused(&result.unwrap_err().to_string(), status, &other);
        assert_eq!(server.hits("/api/ws"), 1, "{status}: retried");
    }
}

#[tokio::test]
async fn admin_token_exchange_never_follows_a_redirect() {
    // 307 and 308 are refused from the answer, 301 to 303 by the policy.
    for status in [301, 302, 303, 307, 308] {
        let other = sink().await;
        let location = target_with_secrets(&other);
        let server = mock(move |_, _| redirect(status, location.clone())).await;
        let admin = AdminClient::new(&server.url(), API_KEY).unwrap();

        let result = admin.list_api_keys().await;

        assert!(other.seen().is_empty(), "{status}: the target was asked");
        assert_refused_admin(&result.err().unwrap().to_string(), status, &other);
        assert_eq!(server.hits("/api/auth/token"), 1, "{status}: retried");
    }
}

/// The exchange an admin client sends again after a 401 is refused the same way.
#[tokio::test]
async fn admin_token_refresh_names_the_origin_only() {
    for status in [302, 307] {
        let other = sink().await;
        let location = target_with_secrets(&other);
        let server = mock(move |path, earlier| match (path, earlier) {
            ("/api/auth/token", 0) => token(),
            ("/api/auth/token", _) => redirect(status, location.clone()),
            _ => Reply {
                status: 401,
                location: None,
                body: String::new(),
            },
        })
        .await;
        let admin = AdminClient::new(&server.url(), API_KEY).unwrap();

        let result = admin.list_api_keys().await;

        assert_refused_admin(&result.err().unwrap().to_string(), status, &other);
        assert!(other.seen().is_empty(), "{status}: the target was asked");
        assert_eq!(server.hits("/api/auth/token"), 2, "{status}: retried");
    }
}

#[tokio::test]
async fn admin_registration_never_re_sends_the_key() {
    for status in [307, 308] {
        let other = sink().await;
        let location = target_with_secrets(&other);
        let server = mock(move |path, _| match path {
            "/api/auth/token" => token(),
            _ => redirect(status, location.clone()),
        })
        .await;
        let admin = AdminClient::new(&server.url(), API_KEY).unwrap();

        let result = admin.create_api_key(&CreateApiKeyRequest::default()).await;

        assert!(other.seen().is_empty(), "{status}: the target was asked");
        assert!(server.seen().iter().any(|s| s.body.contains(API_KEY)));
        assert_refused_admin(&result.err().unwrap().to_string(), status, &other);
        assert_eq!(server.hits("/api/auth/register"), 1, "{status}: retried");
    }
}

#[tokio::test]
async fn a_redirect_on_the_same_origin_is_followed_with_the_token() {
    for status in [301, 302, 303, 307, 308] {
        let server = mock(move |path, _| match path {
            "/api/auth/token" => token(),
            "/moved" => ok("{\"collections\":[\"things\"]}"),
            _ => redirect(status, "/moved"),
        })
        .await;

        let collections = client(&server.url()).list_collections().await.unwrap();

        assert_eq!(collections, ["things"], "{status}");
        let moved: Vec<_> = server
            .seen()
            .into_iter()
            .filter(|s| s.path == "/moved")
            .collect();
        assert_eq!(moved.len(), 1, "{status}");
        assert_eq!(moved[0].authorization(), Some(format!("Bearer {TOKEN}")));
    }
}

#[tokio::test]
async fn a_redirect_to_another_origin_is_refused_by_name_and_not_retried() {
    for status in [301, 302, 303, 307, 308] {
        let other = sink().await;
        let location = target_with_secrets(&other);
        let server = mock(move |path, _| match path {
            "/api/auth/token" => token(),
            _ => redirect(status, location.clone()),
        })
        .await;

        let error = client(&server.url()).list_collections().await.unwrap_err();

        assert!(other.seen().is_empty(), "{status}: the target was asked");
        assert!(!error.is_retryable(), "{status}");
        assert!(
            matches!(error, ekodb_client::Error::Api { code, .. } if code == status),
            "{status}: not an API error with the redirect status"
        );
        assert_refused(&error.to_string(), status, &other);
        assert_eq!(server.hits("/api/collections"), 1, "{status}: retried");
    }
}

#[tokio::test]
async fn the_never_policy_follows_nothing() {
    let server = mock(|path, _| match path {
        "/api/auth/token" => token(),
        _ => redirect(307, "/moved"),
    })
    .await;
    let sdk = Client::builder()
        .base_url(server.url())
        .api_key(API_KEY)
        .redirect_policy(RedirectPolicy::Never)
        .build()
        .unwrap();

    let data = sdk.list_collections().await.unwrap_err().to_string();
    let stream = sdk
        .subscribe_sse("things", None, None)
        .await
        .err()
        .unwrap()
        .to_string();

    for message in [data, stream] {
        assert_names(&message, 307, &format!("{}/moved", server.url()));
    }
    assert_eq!(server.hits("/moved"), 0);
}

#[tokio::test]
async fn a_redirect_loop_stops_after_ten() {
    let server = mock(|path, _| match path {
        "/api/auth/token" => token(),
        _ => redirect(307, "/api/collections"),
    })
    .await;

    let message = client(&server.url())
        .list_collections()
        .await
        .unwrap_err()
        .to_string();

    assert!(
        message.contains("too many redirects"),
        "the refusal does not say the limit was reached"
    );
    assert_eq!(server.hits("/api/collections"), 11);
}

#[tokio::test]
async fn the_token_request_is_sent_with_its_length() {
    let server = mock(|path, _| match path {
        "/api/auth/token" => token(),
        _ => ok("{\"collections\":[]}"),
    })
    .await;
    let base = format!("http://someone:hunter2@127.0.0.1:{}", server.port);

    for base in [server.url(), base] {
        client(&base).get_token().await.unwrap();
    }

    for sent in server.seen() {
        let head = sent.head.to_ascii_lowercase();
        let body = format!("{{\"api_key\":\"{API_KEY}\"}}");
        assert!(
            sent.body == body,
            "the token request body is not the API key"
        );
        assert!(
            head.contains(&format!("content-length: {}", body.len())),
            "the token request is sent without its length"
        );
        assert!(
            head.contains("content-type: application/json"),
            "the token request is not typed as JSON"
        );
        assert!(
            !head.contains("transfer-encoding"),
            "the token request is chunked"
        );
    }
}

/// `AuthManager` takes the caller's HTTP client, which may follow redirects.
#[tokio::test]
async fn an_auth_manager_on_a_following_client_never_re_sends_the_key() {
    for status in [301, 302, 303, 307, 308] {
        let other = sink().await;
        let location = target_with_secrets(&other);
        let server = mock(move |_, _| redirect(status, location.clone())).await;
        let auth = AuthManager::new(
            API_KEY.to_string(),
            server.url().parse().unwrap(),
            reqwest::Client::new(),
        );

        let error = auth.get_token().await.unwrap_err().to_string();

        assert!(
            other.seen().iter().all(|seen| seen.body.is_empty()),
            "{status}: the target received a body"
        );
        assert!(
            error.contains(&format!("{}/moved", other.url())),
            "{status}: the refusal does not name the target"
        );
        assert_no_leak(&error, false);
        assert_eq!(server.hits("/api/auth/token"), 1, "{status}: retried");
        if status >= 307 {
            assert!(other.seen().is_empty(), "{status}: the target was asked");
            assert!(
                error.contains(&status.to_string()),
                "{status}: the refusal does not name the status"
            );
        }
    }
}

/// A redirect of a revocation can echo the path, which names the key.
#[tokio::test]
async fn an_admin_refusal_does_not_name_the_key_in_the_path() {
    let other = sink().await;
    let location = format!("{}/api/auth/keys/a-key-to-revoke", other.url());
    let server = mock(move |path, _| match path {
        "/api/auth/token" => token(),
        _ => redirect(307, location.clone()),
    })
    .await;
    let admin = AdminClient::new(&server.url(), API_KEY).unwrap();

    let message = admin
        .revoke_api_key("a-key-to-revoke")
        .await
        .unwrap_err()
        .to_string();

    assert!(
        message.contains("307"),
        "the refusal does not name the status"
    );
    assert!(
        !message.contains("a-key-to-revoke"),
        "the refusal leaked the key"
    );
    assert!(other.seen().is_empty(), "the target was asked");
}

/// A server that redirects `/api/collections` to `location`, answered at
/// `/moved`.
async fn moved_on<L>(address: &str, location: L) -> Mock
where
    L: Fn(u16) -> String + Send + Sync + 'static,
{
    let port = Arc::new(Mutex::new(0u16));
    let known = port.clone();
    let server = mock_on(address, move |path, _| match path {
        "/api/auth/token" => token(),
        "/moved" => ok("{\"collections\":[\"things\"]}"),
        _ => redirect(307, location(*known.lock().unwrap())),
    })
    .await;
    *port.lock().unwrap() = server.port;
    server
}

#[tokio::test]
async fn a_host_differing_only_in_case_is_the_same_origin() {
    let server = moved_on("127.0.0.1:0", |port| {
        format!("http://LOCALHOST:{port}/moved")
    })
    .await;

    let sdk = client(&format!("http://localhost:{}", server.port));

    assert_eq!(sdk.list_collections().await.unwrap(), ["things"]);
}

#[tokio::test]
async fn an_ipv6_literal_is_compared_as_an_origin() {
    let server = moved_on("[::1]:0", |port| {
        format!("http://[0:0:0:0:0:0:0:1]:{port}/moved")
    })
    .await;

    let sdk = client(&format!("http://[::1]:{}", server.port));

    assert_eq!(sdk.list_collections().await.unwrap(), ["things"]);
}

#[tokio::test]
async fn a_data_redirect_from_http_to_https_is_refused() {
    let server = moved_on("127.0.0.1:0", |port| {
        format!("https://127.0.0.1:{port}/moved")
    })
    .await;

    let result = client(&server.url()).list_collections().await;

    let message = result.unwrap_err().to_string();
    let target = format!("https://127.0.0.1:{}/moved", server.port);
    assert_names(&message, 307, &target);
    assert_eq!(server.hits("/moved"), 0, "followed");
}

/// A request of each method other than `GET` the data client sends, a `POST`
/// that reads and one that streams its answer included.
async fn changing_requests(sdk: &Client) -> Vec<(&'static str, Result<()>)> {
    let forgotten = ToggleForgottenRequest { forgotten: true };
    vec![
        (
            "POST find",
            sdk.find("things", Query::new(), None).await.map(drop),
        ),
        (
            "POST insert",
            sdk.insert("things", Record::new(), None).await.map(drop),
        ),
        (
            "PUT",
            sdk.update("things", "one", Record::new(), None)
                .await
                .map(drop),
        ),
        (
            "PATCH",
            sdk.toggle_forgotten_message("chat", "message", forgotten)
                .await
                .map(drop),
        ),
        ("DELETE", sdk.delete("things", "one", None).await),
        (
            "POST stream",
            sdk.chat_message_stream("chat", ChatMessageRequest::new("hi"))
                .await
                .map(drop),
        ),
    ]
}

/// The reason of a refused redirect that would change the request.
const WOULD_CHANGE: &str = "the redirect would change the request to a GET without its body; \
     the server or a proxy in front of it must answer this address without that redirect";

/// A server that answers every request but the token exchange with a redirect
/// to `/moved` on its own origin.
async fn moved_within(status: u16) -> Mock {
    mock(move |path, _| match path {
        "/api/auth/token" => token(),
        "/moved" => ok("{}"),
        _ => redirect(status, "/moved"),
    })
    .await
}

#[tokio::test]
async fn a_redirect_that_would_change_the_request_is_refused() {
    for status in [301, 302, 303] {
        let server = moved_within(status).await;

        for (name, result) in changing_requests(&client(&server.url())).await {
            let error = result.expect_err("the redirected request succeeded");

            assert!(!error.is_retryable(), "{status} {name}");
            assert!(
                matches!(error, Error::Api { code, .. } if code == status),
                "{status} {name}: not an API error with the redirect status"
            );
            let message = error.to_string();
            assert_names(&message, status, &format!("{}/moved", server.url()));
            assert!(
                message.ends_with(WOULD_CHANGE),
                "{status} {name}: the refusal does not say why"
            );
        }

        assert_eq!(server.hits("/moved"), 0, "{status}: the target was asked");
        // The token exchange and one request each: nothing is sent again.
        assert_eq!(server.seen().len(), 7, "{status}: retried");
    }
}

#[tokio::test]
async fn a_307_or_308_on_the_same_origin_keeps_the_method_and_body() {
    for status in [307, 308] {
        let server = moved_within(status).await;

        // The answers are not read: what the target received is asserted.
        let sent = changing_requests(&client(&server.url())).await.len();

        let seen = server.seen();
        let moved: Vec<_> = seen.iter().filter(|s| s.path == "/moved").collect();
        let asked: Vec<_> = seen
            .iter()
            .filter(|s| s.path != "/moved" && s.path != "/api/auth/token")
            .collect();
        assert_eq!(moved.len(), sent, "{status}");
        assert_eq!(asked.len(), sent, "{status}");
        for (first, again) in asked.iter().zip(moved) {
            let name = format!("{status} {}", first.method());
            assert_eq!(again.method(), first.method(), "{name}");
            assert_eq!(again.body, first.body, "{name}");
            // A DELETE has no body; every other request here has one.
            assert_eq!(first.body.is_empty(), first.method() == "DELETE", "{name}");
            assert_eq!(
                again.authorization(),
                Some(format!("Bearer {TOKEN}")),
                "{name}"
            );
        }
    }
}

/// A JWT whose `exp` claim is one second after the epoch, so it has expired.
const EXPIRED_TOKEN: &str = "mock.eyJleHAiOjF9.signature";

#[tokio::test]
async fn the_cached_token_is_read_without_a_request() {
    let server = mock(|_, earlier| match earlier {
        0 => ok(&format!("{{\"token\":\"{EXPIRED_TOKEN}\"}}")),
        _ => Reply {
            status: 500,
            location: None,
            body: String::new(),
        },
    })
    .await;
    let sdk = client(&server.url());

    assert_eq!(sdk.cached_token().await, None);
    assert_eq!(server.seen().len(), 0, "asked before any exchange");

    sdk.get_token().await.unwrap();
    // Returned as cached, although it has expired.
    assert_eq!(sdk.cached_token().await.as_deref(), Some(EXPIRED_TOKEN));
    assert_eq!(server.seen().len(), 1, "asked to read the token");

    // A refresh that fails inside get_token() leaves the cache as it was.
    assert!(sdk.get_token().await.is_err());
    assert_eq!(sdk.cached_token().await.as_deref(), Some(EXPIRED_TOKEN));
    assert_eq!(server.seen().len(), 2, "asked to read the token");

    // refresh_token() clears the cache before it asks.
    assert!(sdk.refresh_token().await.is_err());
    assert_eq!(sdk.cached_token().await, None);
    assert_eq!(server.seen().len(), 3, "asked after a failed refresh");
}

#[tokio::test]
async fn an_auth_manager_reads_its_cached_token_without_a_request() {
    let server = mock(|_, _| token()).await;
    let auth = AuthManager::new(
        API_KEY.to_string(),
        server.url().parse().unwrap(),
        reqwest::Client::new(),
    );

    assert_eq!(auth.cached_token().await, None);
    assert_eq!(server.seen().len(), 0, "asked before any exchange");

    auth.get_token().await.unwrap();
    assert_eq!(auth.cached_token().await.as_deref(), Some(TOKEN));
    auth.clear_cache().await;
    assert_eq!(auth.cached_token().await, None);
    assert_eq!(server.seen().len(), 1, "asked to read the token");
}

/// An `http` address is not a WebSocket address: no upgrade is sent to it, so
/// there is no redirect to follow.
#[tokio::test]
async fn a_websocket_opened_with_an_http_address_sends_nothing() {
    for status in [301, 302, 303, 307, 308] {
        let server = moved_within(status).await;

        let ws = client(&server.url())
            .websocket(&server.url())
            .await
            .unwrap();
        let result = ws.subscribe("things", None, None).await;

        let message = result.err().unwrap().to_string();
        assert!(
            message.contains("URL scheme not supported"),
            "{status}: the failure does not name the scheme"
        );
        // Only the token exchange reached the server.
        let paths: Vec<_> = server.seen().into_iter().map(|s| s.path).collect();
        assert_eq!(paths, ["/api/auth/token"], "{status}");
    }
}
