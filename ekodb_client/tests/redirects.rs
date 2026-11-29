//! Redirect handling at the HTTP and WebSocket boundary, against local mock
//! servers on ephemeral ports.

use ekodb_client::admin::{AdminClient, CreateApiKeyRequest};
use ekodb_client::{AuthManager, Client, Record, RedirectPolicy};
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
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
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

fn assert_refused(message: &str, status: u16, target: &Mock) {
    assert!(message.contains(&status.to_string()), "{message}");
    assert!(
        message.contains(&format!("http://127.0.0.1:{}/moved", target.port)),
        "{message}"
    );
    for secret in [
        "someone",
        "hunter2",
        "query-secret",
        "fragment-secret",
        API_KEY,
    ] {
        assert!(!message.contains(secret), "{secret} in {message}");
    }
}

/// An admin refusal names the target's origin and no path: an admin path can
/// name a key.
fn assert_refused_admin(message: &str, status: u16, target: &Mock) {
    assert!(message.contains(&status.to_string()), "{message}");
    assert!(
        message.contains(&format!("{}/:", target.url())),
        "{message}"
    );
    for secret in [
        "/moved",
        "someone",
        "hunter2",
        "query-secret",
        "fragment-secret",
        API_KEY,
    ] {
        assert!(!message.contains(secret), "{secret} in {message}");
    }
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

        assert!(
            other.seen().is_empty(),
            "{status}: the second server received {:?}",
            other.seen()
        );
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

        assert!(other.seen().is_empty(), "{status}: {:?}", other.seen());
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

        let _ = client(&server.url()).list_collections().await;

        for seen in other.seen() {
            assert_eq!(seen.authorization(), None, "{status}: {seen:?}");
        }
    }
}

#[tokio::test]
async fn a_data_request_never_carries_the_token_to_another_host() {
    let other = sink().await;
    let location = format!("http://localhost:{}/moved", other.port);
    let server = mock(move |path, _| match path {
        "/api/auth/token" => token(),
        _ => redirect(307, location.clone()),
    })
    .await;

    let _ = client(&server.url()).list_collections().await;

    for seen in other.seen() {
        assert_eq!(seen.authorization(), None, "{seen:?}");
    }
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

    let _ = client(&server.url())
        .insert("things", Record::new(), None)
        .await;

    for seen in other.seen() {
        assert_eq!(seen.authorization(), None, "{seen:?}");
    }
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

    let _ = client(&server.url())
        .subscribe_sse("things", None, None)
        .await;

    for seen in other.seen() {
        assert_eq!(seen.authorization(), None, "{seen:?}");
    }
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

        assert!(other.seen().is_empty(), "{status}: {:?}", other.seen());
        assert_refused(&result.unwrap_err().to_string(), status, &other);
        assert_eq!(server.hits("/api/ws"), 1, "{status}: retried");
    }
}

#[tokio::test]
async fn admin_token_exchange_never_follows_a_redirect() {
    for status in [307, 308] {
        let other = sink().await;
        let location = target_with_secrets(&other);
        let server = mock(move |_, _| redirect(status, location.clone())).await;
        let admin = AdminClient::new(&server.url(), API_KEY).unwrap();

        let result = admin.list_api_keys().await;

        assert!(other.seen().is_empty(), "{status}: {:?}", other.seen());
        assert_refused(&result.err().unwrap().to_string(), status, &other);
        assert_eq!(server.hits("/api/auth/token"), 1, "{status}: retried");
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

        assert!(other.seen().is_empty(), "{status}: {:?}", other.seen());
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

        assert!(other.seen().is_empty(), "{status}: {:?}", other.seen());
        assert!(!error.is_retryable(), "{status}");
        assert!(
            matches!(error, ekodb_client::Error::Api { code, .. } if code == status),
            "{status}: {error:?}"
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
        assert!(message.contains("307"), "{message}");
        assert!(
            message.contains(&format!("{}/moved", server.url())),
            "{message}"
        );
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

    assert!(message.contains("too many redirects"), "{message}");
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
        assert_eq!(sent.body, body);
        assert!(
            head.contains(&format!("content-length: {}", body.len())),
            "{head}"
        );
        assert!(head.contains("content-type: application/json"), "{head}");
        assert!(!head.contains("transfer-encoding"), "{head}");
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

        for seen in other.seen() {
            assert!(seen.body.is_empty(), "{status}: {seen:?}");
        }
        assert!(
            error.contains(&format!("{}/moved", other.url())),
            "{status}: {error}"
        );
        for secret in ["someone", "hunter2", "query-secret", API_KEY] {
            assert!(!error.contains(secret), "{status}: {error}");
        }
        assert_eq!(server.hits("/api/auth/token"), 1, "{status}: retried");
        if status >= 307 {
            assert!(other.seen().is_empty(), "{status}: {:?}", other.seen());
            assert!(error.contains(&status.to_string()), "{status}: {error}");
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

    assert!(message.contains("307"), "{message}");
    assert!(!message.contains("a-key-to-revoke"), "{message}");
    assert!(other.seen().is_empty(), "{:?}", other.seen());
}
