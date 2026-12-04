//! A caller-supplied token source as the client's only credential.
//!
//! Every test drives the public client against a local HTTP or WebSocket
//! server and reads what reached that server: which token was sent, how often
//! the source was asked, and that the API-key exchange was never requested.

use ekodb_client::{Client, Error, TokenSource};
use futures_util::{SinkExt, StreamExt};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::handshake::server::{
    Callback, ErrorResponse, Request, Response,
};

const FAR: u64 = 3600;
/// Inside the 60-second margin, so the next call asks the source again.
const EXPIRING: u64 = 30;

/// A JWT-shaped token that expires `expires_in` seconds from now. `label` makes
/// each one distinct and easy to find in an error message.
fn jwt(label: &str, expires_in: u64) -> String {
    use base64::Engine;
    let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let exp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + expires_in;
    let header = engine.encode(br#"{"typ":"JWT","alg":"HS256"}"#);
    let payload = engine.encode(serde_json::json!({ "exp": exp, "sub": label }).to_string());
    format!("{header}.{payload}.signature-of-{label}")
}

/// A source that hands out `tokens` in order, repeating the last one, and
/// counts how often it was asked.
struct Source {
    tokens: Arc<Vec<String>>,
    asked: Arc<AtomicUsize>,
}

impl Source {
    fn new(tokens: &[&String]) -> Self {
        Self {
            tokens: Arc::new(tokens.iter().map(|token| (*token).clone()).collect()),
            asked: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }

    fn client(&self, base_url: &str) -> Client {
        let tokens = self.tokens.clone();
        let asked = self.asked.clone();
        Client::builder()
            .base_url(base_url)
            .should_retry(false)
            .token_source(move || {
                let index = asked.fetch_add(1, Ordering::SeqCst);
                let token = tokens[index.min(tokens.len() - 1)].clone();
                async move { Ok::<_, std::io::Error>(token) }
            })
            .build()
            .expect("a client with a token source builds")
    }
}

/// A mock that fails the test if the API-key exchange is ever requested.
async fn no_exchange(server: &mut mockito::ServerGuard) -> mockito::Mock {
    server
        .mock("POST", "/api/auth/token")
        .with_status(500)
        .expect(0)
        .create_async()
        .await
}

async fn find_answers(
    server: &mut mockito::ServerGuard,
    token: &str,
    status: usize,
    hits: usize,
) -> mockito::Mock {
    let body = if status == 200 {
        r#"{"id":"u1","name":"Alice"}"#
    } else {
        r#"{"code":401,"message":"token expired"}"#
    };
    server
        .mock("GET", "/api/find/users/u1")
        .match_header("authorization", format!("Bearer {token}").as_str())
        .with_status(status)
        .with_header("content-type", "application/json")
        .with_body(body)
        .expect(hits)
        .create_async()
        .await
}

#[tokio::test]
async fn the_sources_token_is_sent_and_the_exchange_is_never_requested() {
    let mut server = mockito::Server::new_async().await;
    let token = jwt("first", FAR);
    let exchange = no_exchange(&mut server).await;
    let found = find_answers(&mut server, &token, 200, 2).await;
    let source = Source::new(&[&token]);
    let client = source.client(&server.url());

    client.find_by_id("users", "u1", None).await.unwrap();
    client.find_by_id("users", "u1", None).await.unwrap();

    found.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(source.asked(), 1, "a token with time left is kept");
}

#[tokio::test]
async fn a_401_asks_the_source_once_and_sends_the_request_once_more() {
    let mut server = mockito::Server::new_async().await;
    let (first, second) = (jwt("first", FAR), jwt("second", FAR));
    let exchange = no_exchange(&mut server).await;
    let rejected = find_answers(&mut server, &first, 401, 1).await;
    let accepted = find_answers(&mut server, &second, 200, 1).await;
    let source = Source::new(&[&first, &second]);
    let client = source.client(&server.url());

    client.find_by_id("users", "u1", None).await.unwrap();

    rejected.assert_async().await;
    accepted.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(source.asked(), 2);
}

#[tokio::test]
async fn a_second_401_is_returned_after_exactly_two_sends() {
    let mut server = mockito::Server::new_async().await;
    let (first, second) = (jwt("first", FAR), jwt("second", FAR));
    let exchange = no_exchange(&mut server).await;
    let rejected_first = find_answers(&mut server, &first, 401, 1).await;
    let rejected_second = find_answers(&mut server, &second, 401, 1).await;
    let source = Source::new(&[&first, &second, &jwt("third", FAR)]);
    let client = source.client(&server.url());

    let result = client.find_by_id("users", "u1", None).await;

    assert!(matches!(result, Err(Error::TokenExpired)), "got {result:?}");
    rejected_first.assert_async().await;
    rejected_second.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(source.asked(), 2, "one refresh, never a loop");
    let debug = format!("{result:?}");
    let shown = format!("{debug} {}", result.unwrap_err());
    assert!(
        !shown.contains(&first) && !shown.contains(&second),
        "{shown}"
    );
}

#[tokio::test]
async fn requests_rejected_together_share_one_refresh() {
    let mut server = mockito::Server::new_async().await;
    let (first, second) = (jwt("first", FAR), jwt("second", FAR));
    let exchange = no_exchange(&mut server).await;
    let rejected = find_answers(&mut server, &first, 401, 8).await;
    let accepted = find_answers(&mut server, &second, 200, 8).await;
    let source = Source::new(&[&first, &second]);
    let client = source.client(&server.url());
    // Every request below starts with the first token already cached.
    assert_eq!(client.get_token().await.unwrap(), first);

    let calls = (0..8).map(|_| {
        let client = client.clone();
        tokio::spawn(async move { client.find_by_id("users", "u1", None).await })
    });
    for call in calls.collect::<Vec<_>>() {
        call.await.unwrap().unwrap();
    }

    rejected.assert_async().await;
    accepted.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(
        source.asked(),
        2,
        "eight rejections, one call to the source"
    );
}

#[tokio::test]
async fn a_source_that_repeats_a_rejected_token_is_asked_once_by_each_rejected_request() {
    let mut server = mockito::Server::new_async().await;
    let only = jwt("only", FAR);
    let exchange = no_exchange(&mut server).await;
    let rejected = find_answers(&mut server, &only, 401, 16).await;
    let source = Source::new(&[&only]);
    let client = source.client(&server.url());
    assert_eq!(client.get_token().await.unwrap(), only);

    let calls = (0..8).map(|_| {
        let client = client.clone();
        tokio::spawn(async move { client.find_by_id("users", "u1", None).await })
    });
    for call in calls.collect::<Vec<_>>() {
        let result = call.await.unwrap();
        assert!(matches!(result, Err(Error::TokenExpired)), "got {result:?}");
    }

    // The cached token never differs from the rejected one, so no request can
    // take a replacement from the cache: each asks once and is sent once more.
    rejected.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(source.asked(), 9, "the first token, then one ask each");
}

#[tokio::test]
async fn callers_that_find_no_token_together_share_one_call_to_the_source() {
    let mut server = mockito::Server::new_async().await;
    let only = jwt("only", FAR);
    let exchange = no_exchange(&mut server).await;
    let found = find_answers(&mut server, &only, 200, 8).await;
    let asked = Arc::new(AtomicUsize::new(0));
    let client = Client::builder()
        .base_url(server.url())
        .should_retry(false)
        .token_source({
            let (asked, only) = (asked.clone(), only.clone());
            move || {
                asked.fetch_add(1, Ordering::SeqCst);
                let only = only.clone();
                // Slow enough that every caller below is waiting when it answers.
                async move {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    Ok::<_, std::io::Error>(only)
                }
            }
        })
        .build()
        .expect("a client with a token source builds");

    let calls = (0..8).map(|_| {
        let client = client.clone();
        tokio::spawn(async move { client.find_by_id("users", "u1", None).await })
    });
    for call in calls.collect::<Vec<_>>() {
        call.await.unwrap().unwrap();
    }

    found.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(asked.load(Ordering::SeqCst), 1, "eight callers, one ask");
}

#[tokio::test]
async fn an_expiring_token_is_replaced_before_the_next_request() {
    let mut server = mockito::Server::new_async().await;
    let (expiring, fresh) = (jwt("expiring", EXPIRING), jwt("fresh", FAR));
    let exchange = no_exchange(&mut server).await;
    let with_expiring = find_answers(&mut server, &expiring, 200, 1).await;
    let with_fresh = find_answers(&mut server, &fresh, 200, 2).await;
    let source = Source::new(&[&expiring, &fresh]);
    let client = source.client(&server.url());

    for _ in 0..3 {
        client.find_by_id("users", "u1", None).await.unwrap();
    }

    with_expiring.assert_async().await;
    with_fresh.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(source.asked(), 2);
}

#[tokio::test]
async fn a_token_with_no_expiry_claim_is_kept() {
    let mut server = mockito::Server::new_async().await;
    let opaque = "an-opaque-token".to_string();
    let found = find_answers(&mut server, &opaque, 200, 2).await;
    let source = Source::new(&[&opaque]);
    let client = source.client(&server.url());

    client.find_by_id("users", "u1", None).await.unwrap();
    client.find_by_id("users", "u1", None).await.unwrap();

    found.assert_async().await;
    assert_eq!(source.asked(), 1);
}

/// A server that fails the test on any request at all.
async fn untouched(server: &mut mockito::ServerGuard) -> mockito::Mock {
    server
        .mock("ANY", mockito::Matcher::Any)
        .with_status(500)
        .expect(0)
        .create_async()
        .await
}

#[tokio::test]
async fn a_source_error_fails_the_call_and_sends_nothing() {
    let mut server = mockito::Server::new_async().await;
    let nothing = untouched(&mut server).await;
    let asked = Arc::new(AtomicUsize::new(0));
    let counter = asked.clone();
    let client = Client::builder()
        .base_url(server.url())
        .token_source(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            async { Err::<String, _>(std::io::Error::other("the issuer is unreachable")) }
        })
        .build()
        .unwrap();

    let result = client.find_by_id("users", "u1", None).await;

    match &result {
        Err(Error::Authentication(message)) => {
            assert!(message.contains("token source failed"), "{message}");
            assert!(message.contains("the issuer is unreachable"), "{message}");
        }
        other => panic!("expected Error::Authentication, got {other:?}"),
    }
    nothing.assert_async().await;
    assert_eq!(
        asked.load(Ordering::SeqCst),
        1,
        "no second try, no fallback"
    );
}

#[tokio::test]
async fn an_empty_token_fails_the_call_and_sends_nothing() {
    for empty in ["", "  \n"] {
        let mut server = mockito::Server::new_async().await;
        let nothing = untouched(&mut server).await;
        let client = Client::builder()
            .base_url(server.url())
            .token_source(move || async move { Ok::<_, std::io::Error>(empty.to_string()) })
            .build()
            .unwrap();

        let result = client.find_by_id("users", "u1", None).await;

        assert!(
            matches!(&result, Err(Error::Authentication(message)) if message.contains("empty token")),
            "got {result:?}"
        );
        nothing.assert_async().await;
    }
}

#[tokio::test]
async fn a_source_that_fails_after_a_401_fails_the_call() {
    let mut server = mockito::Server::new_async().await;
    let first = jwt("first", FAR);
    let exchange = no_exchange(&mut server).await;
    let rejected = find_answers(&mut server, &first, 401, 1).await;
    let asked = Arc::new(AtomicUsize::new(0));
    let (counter, token) = (asked.clone(), first.clone());
    let client = Client::builder()
        .base_url(server.url())
        .token_source(move || {
            let call = counter.fetch_add(1, Ordering::SeqCst);
            let token = token.clone();
            async move {
                if call == 0 {
                    Ok(token)
                } else {
                    Err(std::io::Error::other("the issuer is unreachable"))
                }
            }
        })
        .build()
        .unwrap();

    let result = client.find_by_id("users", "u1", None).await;

    assert!(
        matches!(&result, Err(Error::Authentication(message)) if message.contains("token source failed")),
        "got {result:?}"
    );
    rejected.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(asked.load(Ordering::SeqCst), 2);
    // The rejected token is not kept for the next call.
    assert_eq!(client.cached_token().await, None);
}

#[test]
fn a_client_takes_exactly_one_credential() {
    let both = Client::builder()
        .base_url("http://localhost:8080")
        .api_key("a-key")
        .token_source(|| async { Ok::<_, std::io::Error>("a-token".to_string()) })
        .build();
    match both {
        Err(Error::InvalidConfig(message)) => {
            assert!(message.contains("api_key and token_source"), "{message}");
            assert!(!message.contains("a-key"), "{message}");
        }
        Err(other) => panic!("expected Error::InvalidConfig, got {other:?}"),
        Ok(_) => panic!("a builder with both credentials built a client"),
    }

    let neither = Client::builder().base_url("http://localhost:8080").build();
    match neither {
        Err(Error::InvalidConfig(message)) => {
            assert!(message.contains("api_key or token_source"), "{message}");
        }
        Err(other) => panic!("expected Error::InvalidConfig, got {other:?}"),
        Ok(_) => panic!("a builder with no credential built a client"),
    }
}

#[tokio::test]
async fn the_token_is_absent_from_errors_and_debug_output() {
    let token = jwt("secret", FAR);
    let source = Source::new(&[&token]);

    let held = token.clone();
    let shown = format!(
        "{:?}",
        TokenSource::new(move || {
            let held = held.clone();
            async move { Ok::<_, std::io::Error>(held) }
        })
    );
    assert_eq!(shown, "TokenSource(..)");

    // A server that is not there: the request fails after the token was read.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let client = source.client(&format!("http://127.0.0.1:{port}"));
    let error = client.find_by_id("users", "u1", None).await.unwrap_err();
    let shown = format!("{error:?} {error}");
    assert!(!shown.contains(&token), "{shown}");
    assert_eq!(source.asked(), 1);

    // A server that answers 500 with the request echoed is the caller's server
    // text, not the client's; what the client adds must not carry the token.
    let mut server = mockito::Server::new_async().await;
    let failing = server
        .mock("GET", "/api/find/users/u1")
        .with_status(500)
        .with_body(r#"{"code":500,"message":"boom"}"#)
        .create_async()
        .await;
    let client = Source::new(&[&token]).client(&server.url());
    let error = client.find_by_id("users", "u1", None).await.unwrap_err();
    let shown = format!("{error:?} {error}");
    assert!(!shown.contains(&token), "{shown}");
    failing.assert_async().await;
}

#[tokio::test]
async fn a_stream_takes_its_token_from_the_source_and_retries_a_401_once() {
    let mut server = mockito::Server::new_async().await;
    let (first, second) = (jwt("first", FAR), jwt("second", FAR));
    let exchange = no_exchange(&mut server).await;
    let rejected = server
        .mock("POST", "/api/chat/complete/stream")
        .match_header("authorization", format!("Bearer {first}").as_str())
        .with_status(401)
        .expect(2)
        .create_async()
        .await;
    let accepted = server
        .mock("POST", "/api/chat/complete/stream")
        .match_header("authorization", format!("Bearer {second}").as_str())
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_body("data: {\"token\": \"Hel\"}\n\ndata: {\"token\": \"lo\"}\n\n")
        .expect(2)
        .create_async()
        .await;
    let request = || ekodb_client::RawCompletionRequest {
        system_prompt: "s".to_string(),
        message: "m".to_string(),
        provider: None,
        model: None,
        max_tokens: None,
    };

    // Each client starts on the first token, is answered 401, and asks once.
    let source = Source::new(&[&first, &second]);
    let plain = source.client(&server.url());
    let response = plain.raw_completion_stream(request()).await.unwrap();
    assert_eq!(response.content, "Hello");
    assert_eq!(source.asked(), 2);

    let source = Source::new(&[&first, &second]);
    let with_progress = source.client(&server.url());
    let (progress, mut seen) = tokio::sync::mpsc::channel(8);
    let response = with_progress
        .raw_completion_stream_with_progress(request(), progress)
        .await
        .unwrap();
    assert_eq!(response.content, "Hello");
    assert_eq!(source.asked(), 2);
    assert!(
        seen.recv().await.is_some(),
        "progress came from the retried stream"
    );

    rejected.assert_async().await;
    accepted.assert_async().await;
    exchange.assert_async().await;
}

#[tokio::test]
async fn a_chat_stream_takes_its_token_from_the_source_and_retries_a_401_once() {
    let mut server = mockito::Server::new_async().await;
    let (first, second) = (jwt("first", FAR), jwt("second", FAR));
    let exchange = no_exchange(&mut server).await;
    let rejected = server
        .mock("POST", "/api/chat/c1/messages/stream")
        .match_header("authorization", format!("Bearer {first}").as_str())
        .with_status(401)
        .expect(1)
        .create_async()
        .await;
    let accepted = server
        .mock("POST", "/api/chat/c1/messages/stream")
        .match_header("authorization", format!("Bearer {second}").as_str())
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_body("data: {\"token\": \"Hello\"}\n\n")
        .expect(1)
        .create_async()
        .await;
    let source = Source::new(&[&first, &second]);
    let client = source.client(&server.url());

    let mut events = client
        .chat_message_stream("c1", ekodb_client::ChatMessageRequest::new("hi"))
        .await
        .unwrap();

    assert!(
        events.recv().await.is_some(),
        "the retried stream delivered"
    );
    rejected.assert_async().await;
    accepted.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(source.asked(), 2);
}

/// The subscription path. The client builds its URL through a query
/// serializer, so the request line ends in `?` when no filter is given.
fn subscribe_path() -> mockito::Matcher {
    mockito::Matcher::Regex(r"^/api/subscribe/users\??$".to_string())
}

#[tokio::test]
async fn a_subscription_takes_its_token_from_the_source_and_retries_a_401_once() {
    let mut server = mockito::Server::new_async().await;
    let (first, second) = (jwt("first", FAR), jwt("second", FAR));
    let exchange = no_exchange(&mut server).await;
    let rejected = server
        .mock("GET", subscribe_path())
        .match_header("authorization", format!("Bearer {first}").as_str())
        .with_status(401)
        .expect(1)
        .create_async()
        .await;
    let accepted = server
        .mock("GET", subscribe_path())
        .match_header("authorization", format!("Bearer {second}").as_str())
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_body("")
        .expect(1)
        .create_async()
        .await;
    let source = Source::new(&[&first, &second]);
    let client = source.client(&server.url());

    client.subscribe_sse("users", None, None).await.unwrap();

    rejected.assert_async().await;
    accepted.assert_async().await;
    exchange.assert_async().await;
    assert_eq!(source.asked(), 2);

    // Rejected twice, the subscription is refused with the 401.
    let mut server = mockito::Server::new_async().await;
    let always = server
        .mock("GET", subscribe_path())
        .with_status(401)
        .expect(2)
        .create_async()
        .await;
    let source = Source::new(&[&first, &second]);
    let result = source
        .client(&server.url())
        .subscribe_sse("users", None, None)
        .await;
    assert!(
        matches!(result, Err(Error::Api { code: 401, .. })),
        "got {:?}",
        result.err()
    );
    always.assert_async().await;
    assert_eq!(source.asked(), 2);
}

/// A client with an API key is not changed by the token source: a 401 to a
/// stream open is returned at once, though a second exchange would be accepted.
#[tokio::test]
async fn an_api_key_client_still_returns_a_stream_401_at_once() {
    let mut server = mockito::Server::new_async().await;
    let exchange = server
        .mock("POST", "/api/auth/token")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(serde_json::json!({ "token": jwt("exchanged", FAR) }).to_string())
        .expect(1)
        .create_async()
        .await;
    let completion = server
        .mock("POST", "/api/chat/complete/stream")
        .with_status(401)
        .expect(2)
        .create_async()
        .await;
    let chat = server
        .mock("POST", "/api/chat/c1/messages/stream")
        .with_status(401)
        .expect(1)
        .create_async()
        .await;
    let subscription = server
        .mock("GET", subscribe_path())
        .with_status(401)
        .expect(1)
        .create_async()
        .await;
    let client = Client::builder()
        .base_url(server.url())
        .api_key("a-key")
        .build()
        .unwrap();
    let request = || ekodb_client::RawCompletionRequest {
        system_prompt: "s".to_string(),
        message: "m".to_string(),
        provider: None,
        model: None,
        max_tokens: None,
    };
    let refused = |error: Option<Error>| matches!(error, Some(Error::Api { code: 401, .. }));

    assert!(refused(client.raw_completion_stream(request()).await.err()));
    let (progress, _seen) = tokio::sync::mpsc::channel(8);
    assert!(refused(
        client
            .raw_completion_stream_with_progress(request(), progress)
            .await
            .err()
    ));
    let message = ekodb_client::ChatMessageRequest::new("hi");
    assert!(refused(
        client.chat_message_stream("c1", message).await.err()
    ));
    // The subscription's error is the one it always gave, text included.
    let refused_subscription = client.subscribe_sse("users", None, None).await.err();
    assert!(
        matches!(
            &refused_subscription,
            Some(Error::Api { code: 401, message }) if message == "SSE subscribe failed: 401 Unauthorized"
        ),
        "got {refused_subscription:?}"
    );

    completion.assert_async().await;
    chat.assert_async().await;
    subscription.assert_async().await;
    exchange.assert_async().await;
}

/// Records the `Authorization` header of a WebSocket handshake, then accepts
/// it or refuses it with a 401.
struct Handshake {
    recorded: Arc<Mutex<Vec<String>>>,
    refuse: bool,
}

impl Callback for Handshake {
    fn on_request(self, request: &Request, response: Response) -> Result<Response, ErrorResponse> {
        let sent = request
            .headers()
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_string();
        self.recorded.lock().unwrap().push(sent);
        if self.refuse {
            let mut refusal = ErrorResponse::new(None);
            *refusal.status_mut() = tokio_tungstenite::tungstenite::http::StatusCode::UNAUTHORIZED;
            return Err(refusal);
        }
        Ok(response)
    }
}

/// A WebSocket server that records the `Authorization` header of every
/// handshake. `reject[n]` answers the nth handshake 401; an accepted one is
/// told to stay on JSON, reads one request and drops the connection.
async fn websocket_server(
    reject: Vec<bool>,
) -> (u16, Arc<Mutex<Vec<String>>>, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorded = seen.clone();
    let server = tokio::spawn(async move {
        for refuse in reject {
            let (stream, _) = listener.accept().await.unwrap();
            let handshake = Handshake {
                recorded: recorded.clone(),
                refuse,
            };
            let Ok(mut socket) = tokio_tungstenite::accept_hdr_async(stream, handshake).await
            else {
                continue;
            };
            let _hello = socket.next().await;
            // Not a Welcome: the client stays on JSON without waiting.
            let _ = socket
                .send(Message::Text(r#"{"type":"Error"}"#.into()))
                .await;
            let _request = socket.next().await;
            drop(socket);
        }
    });
    (port, seen, server)
}

async fn find_all_ends(
    socket: &ekodb_client::WebSocketClient,
) -> ekodb_client::Result<Vec<ekodb_client::Record>> {
    tokio::time::timeout(std::time::Duration::from_secs(15), socket.find_all("users"))
        .await
        .expect("find_all should end when the server drops the connection")
}

#[tokio::test]
async fn a_websocket_handshake_carries_the_sources_token() {
    let (port, seen, server) = websocket_server(vec![false]).await;
    let token = jwt("first", FAR);
    let source = Source::new(&[&token]);
    let client = source.client(&format!("http://127.0.0.1:{port}"));

    let socket = client.connect_ws().await.unwrap();
    let dropped = find_all_ends(&socket).await;

    assert!(
        matches!(dropped, Err(Error::Connection(_))),
        "got {dropped:?}"
    );
    server.await.unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![format!("Bearer {token}")]);
    assert_eq!(source.asked(), 1);
}

#[tokio::test]
async fn a_rejected_websocket_handshake_asks_the_source_once_and_connects() {
    let (port, seen, server) = websocket_server(vec![true, false]).await;
    let (first, second) = (jwt("first", FAR), jwt("second", FAR));
    let source = Source::new(&[&first, &second]);
    let client = source.client(&format!("http://127.0.0.1:{port}"));

    let socket = client
        .websocket(&format!("ws://127.0.0.1:{port}/api/ws"))
        .await
        .unwrap();
    let dropped = find_all_ends(&socket).await;

    assert!(
        matches!(dropped, Err(Error::Connection(_))),
        "got {dropped:?}"
    );
    server.await.unwrap();
    assert_eq!(
        *seen.lock().unwrap(),
        vec![format!("Bearer {first}"), format!("Bearer {second}")]
    );
    assert_eq!(source.asked(), 2);
}

#[tokio::test]
async fn a_websocket_handshake_rejected_twice_is_returned() {
    let (port, seen, server) = websocket_server(vec![true, true]).await;
    let (first, second) = (jwt("first", FAR), jwt("second", FAR));
    let source = Source::new(&[&first, &second, &jwt("third", FAR)]);
    let client = source.client(&format!("http://127.0.0.1:{port}"));

    let socket = client.connect_ws().await.unwrap();
    let refused = find_all_ends(&socket).await;

    let error = refused.expect_err("two rejected handshakes are an error");
    assert!(matches!(error, Error::WebSocket(_)), "got {error:?}");
    let shown = format!("{error:?} {error}");
    assert!(
        !shown.contains(&first) && !shown.contains(&second),
        "{shown}"
    );
    server.await.unwrap();
    assert_eq!(seen.lock().unwrap().len(), 2, "one retry, never a loop");
    assert_eq!(source.asked(), 2);
}

#[tokio::test]
async fn a_websocket_reconnect_asks_the_source_again() {
    let (port, seen, server) = websocket_server(vec![false, false]).await;
    // Each token is inside the margin, so every connect asks for the next one.
    let tokens = [
        jwt("first", EXPIRING),
        jwt("second", EXPIRING),
        jwt("third", EXPIRING),
    ];
    let source = Source::new(&[&tokens[0], &tokens[1], &tokens[2]]);
    let client = source.client(&format!("http://127.0.0.1:{port}"));

    let socket = client.connect_ws().await.unwrap();
    let first_drop = find_all_ends(&socket).await;
    let second_drop = find_all_ends(&socket).await;

    assert!(
        matches!(first_drop, Err(Error::Connection(_))),
        "got {first_drop:?}"
    );
    assert!(
        matches!(second_drop, Err(Error::Connection(_))),
        "got {second_drop:?}"
    );
    server.await.unwrap();
    assert_eq!(
        *seen.lock().unwrap(),
        vec![
            format!("Bearer {}", tokens[1]),
            format!("Bearer {}", tokens[2])
        ],
        "the reconnect carried a token the source gave after the first connect"
    );
    assert_eq!(source.asked(), 3);
}

#[tokio::test]
async fn an_api_key_client_still_exchanges_its_key_and_returns_a_handshake_401_at_once() {
    let mut server = mockito::Server::new_async().await;
    let token = jwt("exchanged", FAR);
    let exchange = server
        .mock("POST", "/api/auth/token")
        .match_body(mockito::Matcher::Json(
            serde_json::json!({ "api_key": "a-key" }),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(serde_json::json!({ "token": token }).to_string())
        .expect(1)
        .create_async()
        .await;
    let found = find_answers(&mut server, &token, 200, 1).await;
    // A second handshake would be accepted, and is never sent.
    let (port, seen, websocket) = websocket_server(vec![true, false]).await;
    let client = Client::builder()
        .base_url(server.url())
        .api_key("a-key")
        .build()
        .unwrap();

    client.find_by_id("users", "u1", None).await.unwrap();
    let socket = client
        .websocket(&format!("ws://127.0.0.1:{port}/api/ws"))
        .await
        .unwrap();
    let refused = find_all_ends(&socket).await;

    let error = refused.expect_err("a rejected handshake is an error");
    assert!(matches!(error, Error::WebSocket(_)), "got {error:?}");
    websocket.abort();
    assert_eq!(*seen.lock().unwrap(), vec![format!("Bearer {token}")]);
    exchange.assert_async().await;
    found.assert_async().await;
}
