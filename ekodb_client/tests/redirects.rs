//! No request follows a redirect: each request path of the public clients,
//! against local mock servers on ephemeral ports.

use ekodb_client::admin::{
    AdminClient, CreateApiKeyRequest, PatchApiKeyKvPermissionsRequest,
    UpdateApiKeyKvPermissionsRequest,
};
use ekodb_client::{
    AuthManager, ChatMessageRequest, Client, Error, Query, RawCompletionRequest, Record, Result,
    ToggleForgottenRequest,
};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const API_KEY: &str = "mock-api-key";
const TOKEN: &str = "mock-bearer-token";
const STATUSES: [u16; 5] = [301, 302, 303, 307, 308];
/// Why every redirect is refused.
const REASON: &str =
    "redirects are not followed; use an address the server answers without a redirect";
/// The answer to the permission route discovery of an admin client.
const PERMISSIONS: &str = "{\"admin\":true,\"collections\":{},\"kv\":[]}";

/// One request as a mock server read it off the wire.
#[derive(Clone, Debug)]
struct Seen {
    path: String,
}

#[derive(Clone)]
struct Reply {
    status: u16,
    location: Option<String>,
    body: String,
}

fn answer(status: u16) -> Reply {
    Reply {
        status,
        location: None,
        body: String::new(),
    }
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

struct Mock {
    port: u16,
    seen: Arc<Mutex<Vec<Seen>>>,
    accept_task: tokio::task::JoinHandle<()>,
}

impl Drop for Mock {
    fn drop(&mut self) {
        self.accept_task.abort();
    }
}

impl Mock {
    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn paths(&self) -> Vec<String> {
        self.seen
            .lock()
            .unwrap()
            .iter()
            .map(|s| s.path.clone())
            .collect()
    }

    fn requests(&self) -> usize {
        self.seen.lock().unwrap().len()
    }

    fn hits(&self, path: &str) -> usize {
        self.paths().iter().filter(|p| *p == path).count()
    }
}

/// Serve `handler(path, earlier_hits_of_this_path, own_port)` on an ephemeral
/// port.
async fn mock<F>(handler: F) -> Mock
where
    F: Fn(&str, usize, u16) -> Reply + Send + Sync + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::<Seen>::new()));
    let seen_for_task = Arc::clone(&seen);
    let handler = Arc::new(handler);
    let accept_task = tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let seen = Arc::clone(&seen_for_task);
            let handler = Arc::clone(&handler);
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
                    .split('?')
                    .next()
                    .unwrap_or_default()
                    .to_string();
                let earlier = seen
                    .lock()
                    .unwrap()
                    .iter()
                    .filter(|s| s.path == path)
                    .count();
                let reply = handler(&path, earlier, port);
                seen.lock().unwrap().push(Seen { path });
                let mut location = reply
                    .location
                    .map(|l| format!("Location: {l}\r\n"))
                    .unwrap_or_default();
                // A throttled request is sent again at once.
                if reply.status == 429 {
                    location.push_str("Retry-After: 0\r\n");
                }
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
    Mock {
        port,
        seen,
        accept_task,
    }
}

/// Where a redirect points.
#[derive(Clone, Copy, Debug)]
enum To {
    SameOrigin,
    OtherOrigin,
}

const TARGETS: [To; 2] = [To::SameOrigin, To::OtherOrigin];

/// Which request of a call is answered with the redirect.
#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// The token exchange.
    TokenExchange,
    /// The token exchange a 401 causes.
    Refresh,
    /// The first request after the token exchange.
    Request,
    /// The request that follows the permission route discovery of an admin
    /// client.
    AfterDiscovery,
    /// The request sent again after a 401 and a new token.
    Resent,
    /// The request sent again after a 429.
    Retried,
}

impl At {
    /// How many requests the server receives when the redirect ends the call.
    fn requests(self) -> usize {
        match self {
            At::TokenExchange => 1,
            At::Request => 2,
            At::Refresh | At::AfterDiscovery | At::Retried => 3,
            At::Resent => 4,
        }
    }

    fn reply(self, path: &str, earlier: usize, moved: Reply) -> Reply {
        let exchange = path == "/api/auth/token";
        match self {
            At::TokenExchange => moved,
            At::Refresh if exchange && earlier == 0 => token(),
            At::Refresh if exchange => moved,
            At::Refresh => answer(401),
            _ if exchange => token(),
            At::Request => moved,
            At::AfterDiscovery if path == "/api/auth/keys/me/permissions" => ok(PERMISSIONS),
            At::AfterDiscovery => moved,
            At::Resent if earlier == 0 => answer(401),
            At::Retried if earlier == 0 => answer(429),
            At::Resent | At::Retried => moved,
        }
    }
}

/// A server that redirects the request `at` names, and the server of another
/// origin, which would accept whatever is sent to it.
async fn redirecting(status: u16, to: To, at: At) -> (Mock, Mock) {
    let other = mock(|_, _, _| ok("{\"token\":\"stolen\",\"collections\":[]}")).await;
    let elsewhere = other.port;
    let server = mock(move |path, earlier, own| {
        // The target of a redirect accepts whatever reaches it.
        if path == "/moved" {
            return ok("{\"token\":\"stolen\",\"collections\":[]}");
        }
        let port = match to {
            To::SameOrigin => own,
            To::OtherOrigin => elsewhere,
        };
        let location =
            format!("http://someone:hunter2@127.0.0.1:{port}/moved?q=query-secret#fragment-secret");
        at.reply(path, earlier, redirect(status, location))
    })
    .await;
    (server, other)
}

/// Fails when a message holds a secret, naming its kind only: neither the
/// secret nor the message is printed.
fn assert_no_leak(message: &str, case: &str) {
    for (secret, kind) in [
        ("someone", "the user name"),
        ("hunter2", "the user information"),
        ("query-secret", "the query"),
        ("fragment-secret", "the fragment"),
        (API_KEY, "the API key"),
    ] {
        assert!(
            !message.contains(secret),
            "{case}: the refusal leaked {kind}"
        );
    }
}

/// The caller got the refusal of a redirect to `target`, as an error that is
/// never retried.
fn assert_refusal(result: Result<()>, status: u16, target: &str, case: &str) {
    let Err(error) = result else {
        panic!("{case}: the redirected call succeeded");
    };
    assert!(!error.is_retryable(), "{case}: retryable");
    let Error::Api { code, message } = error else {
        panic!("{case}: not an API error");
    };
    assert_eq!(code, status, "{case}");
    assert_eq!(
        message,
        format!("Refused to follow a redirect (HTTP {status}) to {target}: {REASON}"),
        "{case}"
    );
    assert_no_leak(&message, case);
}

/// The target a refusal names: the origin and path, or for an admin client the
/// origin alone.
fn named(server: &Mock, other: &Mock, to: To, admin: bool) -> String {
    let port = match to {
        To::SameOrigin => server.port,
        To::OtherOrigin => other.port,
    };
    let path = if admin { "/" } else { "/moved" };
    format!("http://127.0.0.1:{port}{path}")
}

/// The target received nothing, and the call stopped at the redirect.
fn assert_not_followed(server: &Mock, other: &Mock, at: At, case: &str) {
    assert_eq!(server.hits("/moved"), 0, "{case}: the target was asked");
    assert_eq!(other.requests(), 0, "{case}: the other origin was asked");
    assert_eq!(server.requests(), at.requests(), "{case}: sent again");
}

fn client(base: &str) -> Client {
    Client::builder()
        .base_url(base)
        .api_key(API_KEY)
        .build()
        .unwrap()
}

/// A request path of the data client.
#[derive(Clone, Copy, Debug)]
enum Call {
    Get,
    PostFind,
    PostInsert,
    Put,
    Patch,
    Delete,
    ChatStream,
    CompletionStream,
    CompletionStreamWithProgress,
    Subscribe,
}

const CALLS: [Call; 10] = [
    Call::Get,
    Call::PostFind,
    Call::PostInsert,
    Call::Put,
    Call::Patch,
    Call::Delete,
    Call::ChatStream,
    Call::CompletionStream,
    Call::CompletionStreamWithProgress,
    Call::Subscribe,
];

fn completion() -> RawCompletionRequest {
    RawCompletionRequest {
        system_prompt: "system".to_string(),
        message: "hi".to_string(),
        provider: None,
        model: None,
        max_tokens: None,
    }
}

async fn make(sdk: &Client, call: Call) -> Result<()> {
    match call {
        Call::Get => sdk.list_collections().await.map(drop),
        Call::PostFind => sdk.find("things", Query::new(), None).await.map(drop),
        Call::PostInsert => sdk.insert("things", Record::new(), None).await.map(drop),
        Call::Put => sdk
            .update("things", "one", Record::new(), None)
            .await
            .map(drop),
        Call::Patch => sdk
            .toggle_forgotten_message(
                "chat",
                "message",
                ToggleForgottenRequest { forgotten: true },
            )
            .await
            .map(drop),
        Call::Delete => sdk.delete("things", "one", None).await,
        Call::ChatStream => sdk
            .chat_message_stream("chat", ChatMessageRequest::new("hi"))
            .await
            .map(drop),
        Call::CompletionStream => sdk.raw_completion_stream(completion()).await.map(drop),
        Call::CompletionStreamWithProgress => {
            let (progress, _received) = tokio::sync::mpsc::channel(1);
            sdk.raw_completion_stream_with_progress(completion(), progress)
                .await
                .map(drop)
        }
        Call::Subscribe => sdk.subscribe_sse("things", None, None).await.map(drop),
    }
}

#[tokio::test]
async fn no_data_request_follows_a_redirect() {
    for status in STATUSES {
        for to in TARGETS {
            for call in CALLS {
                let case = format!("{status} {to:?} {call:?}");
                let (server, other) = redirecting(status, to, At::Request).await;

                let result = make(&client(&server.url()), call).await;

                let target = named(&server, &other, to, false);
                assert_refusal(result, status, &target, &case);
                assert_not_followed(&server, &other, At::Request, &case);
            }
        }
    }
}

#[tokio::test]
async fn no_token_exchange_resend_or_retry_follows_a_redirect() {
    for status in STATUSES {
        for to in TARGETS {
            for (at, call) in [
                (At::TokenExchange, Call::Get),
                (At::TokenExchange, Call::PostInsert),
                (At::TokenExchange, Call::Subscribe),
                (At::Refresh, Call::Get),
                (At::Refresh, Call::PostInsert),
                (At::Resent, Call::Get),
                (At::Resent, Call::PostInsert),
                (At::Retried, Call::Get),
                (At::Retried, Call::PostInsert),
            ] {
                let case = format!("{status} {to:?} {at:?} {call:?}");
                let (server, other) = redirecting(status, to, at).await;

                let result = make(&client(&server.url()), call).await;

                let target = named(&server, &other, to, false);
                assert_refusal(result, status, &target, &case);
                assert_not_followed(&server, &other, at, &case);
            }
        }
    }
}

/// A request path of the admin client.
#[derive(Clone, Copy, Debug)]
enum AdminCall {
    Get,
    Post,
    Delete,
    Put,
    Patch,
}

async fn make_admin(admin: &AdminClient, call: AdminCall) -> Result<()> {
    match call {
        AdminCall::Get => admin.list_api_keys().await.map(drop),
        AdminCall::Post => admin
            .create_api_key(&CreateApiKeyRequest::default())
            .await
            .map(drop),
        AdminCall::Delete => admin.revoke_api_key("a-key-to-revoke").await,
        AdminCall::Put => admin
            .put_api_key_kv_permissions(&UpdateApiKeyKvPermissionsRequest {
                key_id: "me".to_string(),
                prefix: "session:".to_string(),
                read: true,
                write: false,
            })
            .await
            .map(drop),
        AdminCall::Patch => admin
            .patch_api_key_kv_permissions(&PatchApiKeyKvPermissionsRequest {
                key_id: "me".to_string(),
                prefix: "session:".to_string(),
                read: Some(true),
                ..Default::default()
            })
            .await
            .map(drop),
    }
}

#[tokio::test]
async fn no_admin_request_follows_a_redirect() {
    for status in STATUSES {
        for to in TARGETS {
            for (at, call) in [
                (At::TokenExchange, AdminCall::Get),
                (At::Refresh, AdminCall::Get),
                (At::Request, AdminCall::Get),
                (At::Request, AdminCall::Post),
                (At::Request, AdminCall::Delete),
                // The permission route discovery itself.
                (At::Request, AdminCall::Put),
                (At::AfterDiscovery, AdminCall::Put),
                (At::AfterDiscovery, AdminCall::Patch),
                (At::Resent, AdminCall::Get),
            ] {
                let case = format!("{status} {to:?} {at:?} {call:?}");
                let (server, other) = redirecting(status, to, at).await;
                let admin = AdminClient::new(&server.url(), API_KEY).unwrap();

                let result = make_admin(&admin, call).await;

                let target = named(&server, &other, to, true);
                assert_refusal(result, status, &target, &case);
                assert_not_followed(&server, &other, at, &case);
            }
        }
    }
}

/// `AuthManager` takes the caller's client builder, which may say to follow.
#[tokio::test]
async fn an_auth_manager_follows_no_redirect_whatever_its_builder_says() {
    for status in STATUSES {
        for to in TARGETS {
            let case = format!("{status} {to:?}");
            let (server, other) = redirecting(status, to, At::TokenExchange).await;
            let following =
                reqwest::Client::builder().redirect(reqwest::redirect::Policy::limited(10));
            let auth = AuthManager::new(
                API_KEY.to_string(),
                server.url().parse().unwrap(),
                following,
            )
            .unwrap();

            let result = auth.get_token().await.map(drop);

            let target = named(&server, &other, to, false);
            assert_refusal(result, status, &target, &case);
            assert_not_followed(&server, &other, At::TokenExchange, &case);
        }
    }
}

#[tokio::test]
async fn a_health_probe_follows_no_redirect() {
    for status in STATUSES {
        for to in TARGETS {
            let case = format!("{status} {to:?}");
            let (server, other) = redirecting(status, to, At::TokenExchange).await;
            let sdk = client(&server.url());

            let result = sdk.health().await;
            let snapshot = sdk.health_status().await;

            let target = named(&server, &other, to, false);
            assert_refusal(result, status, &target, &case);
            assert!(!snapshot.reachable, "{case}");
            assert_eq!(server.hits("/moved"), 0, "{case}");
            assert_eq!(other.requests(), 0, "{case}");
            // One probe each.
            assert_eq!(server.requests(), 2, "{case}: sent again");
        }
    }
}

#[tokio::test]
async fn a_failed_health_probe_is_not_a_refusal() {
    let server = mock(|_, _, _| answer(500)).await;
    let sdk = client(&server.url());

    assert!(matches!(sdk.health().await, Err(Error::Connection(_))));
    assert!(!sdk.health_status().await.reachable);
}

#[tokio::test]
async fn a_websocket_upgrade_follows_no_redirect() {
    for status in STATUSES {
        for to in TARGETS {
            let case = format!("{status} {to:?}");
            let (server, other) = redirecting(status, to, At::Request).await;

            let ws = client(&server.url()).connect_ws().await.unwrap();
            let result = ws.subscribe("things", None, None).await.map(drop);

            let target = named(&server, &other, to, false);
            assert_refusal(result, status, &target, &case);
            assert_not_followed(&server, &other, At::Request, &case);
        }
    }
}

/// An `http` address is not a WebSocket address: no upgrade is sent to it, so
/// there is no redirect to follow.
#[tokio::test]
async fn a_websocket_opened_with_an_http_address_sends_nothing() {
    for status in STATUSES {
        let (server, other) = redirecting(status, To::SameOrigin, At::Request).await;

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
        assert_eq!(server.paths(), ["/api/auth/token"], "{status}");
        assert_eq!(other.requests(), 0, "{status}");
    }
}

/// Every 3xx is refused, one without a target included, by each kind of client.
#[tokio::test]
async fn any_3xx_is_refused() {
    for status in [300, 301, 304, 308] {
        let server = mock(move |path, _, _| match path {
            "/api/auth/token" => token(),
            _ => answer(status),
        })
        .await;
        let sdk = client(&server.url());
        let ws = sdk.connect_ws().await.unwrap();

        let results = [
            ("data", sdk.list_collections().await.map(drop)),
            ("stream", make(&sdk, Call::Subscribe).await),
            (
                "websocket",
                ws.subscribe("things", None, None).await.map(drop),
            ),
            (
                "admin",
                AdminClient::new(&server.url(), API_KEY)
                    .unwrap()
                    .list_api_keys()
                    .await
                    .map(drop),
            ),
        ];

        for (name, result) in results {
            let case = format!("{status} {name}");
            assert_refusal(result, status, "an unreadable address", &case);
        }
        // Two token exchanges and one request for each of the four.
        assert_eq!(server.requests(), 6, "{status}: sent again");
    }
}

#[tokio::test]
async fn a_target_that_cannot_be_read_is_not_quoted() {
    // The user information of this address must not reach the message.
    let server = mock(|path, _, _| match path {
        "/api/auth/token" => token(),
        _ => redirect(307, "http://someone:hunter2@[::1"),
    })
    .await;

    let result = client(&server.url()).list_collections().await.map(drop);

    assert_refusal(result, 307, "an unreadable address", "unreadable");
}

/// A JWT whose `exp` claim is one second after the epoch, so it has expired.
const EXPIRED_TOKEN: &str = "mock.eyJleHAiOjF9.signature";

#[tokio::test]
async fn the_cached_token_is_read_without_a_request() {
    let server = mock(|_, earlier, _| match earlier {
        0 => ok(&format!("{{\"token\":\"{EXPIRED_TOKEN}\"}}")),
        _ => answer(500),
    })
    .await;
    let sdk = client(&server.url());

    assert_eq!(sdk.cached_token().await, None);
    assert_eq!(server.requests(), 0, "asked before any exchange");

    sdk.get_token().await.unwrap();
    // Returned as cached, although it has expired.
    assert_eq!(sdk.cached_token().await.as_deref(), Some(EXPIRED_TOKEN));
    assert_eq!(server.requests(), 1, "asked to read the token");

    // A refresh that fails inside get_token() leaves the cache as it was.
    assert!(sdk.get_token().await.is_err());
    assert_eq!(sdk.cached_token().await.as_deref(), Some(EXPIRED_TOKEN));
    assert_eq!(server.requests(), 2, "asked to read the token");

    // refresh_token() clears the cache before it asks.
    assert!(sdk.refresh_token().await.is_err());
    assert_eq!(sdk.cached_token().await, None);
    assert_eq!(server.requests(), 3, "asked after a failed refresh");
}

#[tokio::test]
async fn an_auth_manager_reads_its_cached_token_without_a_request() {
    let server = mock(|_, _, _| token()).await;
    let auth = AuthManager::new(
        API_KEY.to_string(),
        server.url().parse().unwrap(),
        reqwest::Client::builder(),
    )
    .unwrap();

    assert_eq!(auth.cached_token().await, None);
    assert_eq!(server.requests(), 0, "asked before any exchange");

    auth.get_token().await.unwrap();
    assert_eq!(auth.cached_token().await.as_deref(), Some(TOKEN));
    auth.clear_cache().await;
    assert_eq!(auth.cached_token().await, None);
    assert_eq!(server.requests(), 1, "asked to read the token");
}

#[tokio::test]
async fn dropping_a_mock_closes_its_listener() {
    let server = mock(|_, _, _| answer(200)).await;
    let port = server.port;
    drop(server);

    let mut closed = false;
    for _ in 0..50 {
        tokio::task::yield_now().await;
        if tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_err()
        {
            closed = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    assert!(closed, "dropped mock server still accepted connections");
}
