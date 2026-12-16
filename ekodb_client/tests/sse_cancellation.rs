//! Ending an SSE subscription releases its HTTP response.
//!
//! `Client::subscribe_sse` hands back an `mpsc::Receiver` while a background
//! task reads the response. Dropping or closing that receiver must end the task
//! and close the connection, even when the server is sending nothing (or only
//! events the receiver never sees). Every test serves a synthetic event stream
//! from a local TCP listener and reads, on the server side, whether the client
//! closed the connection.

use ekodb_client::Client;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// How long the server waits for the client to close the connection. The
/// subscriptions are idle, so the only thing that can close it in this window
/// is the client noticing that its receiver went away.
const TEARDOWN: Duration = Duration::from_secs(3);

const STREAM_HEADERS: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nCache-Control: no-cache\r\n\r\n";

/// One HTTP/1.1 chunk carrying `text`.
fn chunk(text: &str) -> Vec<u8> {
    format!("{:x}\r\n{text}\r\n", text.len()).into_bytes()
}

fn client(base_url: &str) -> Client {
    Client::builder()
        .base_url(base_url)
        .should_retry(false)
        .token_source(|| async { Ok::<_, std::io::Error>("synthetic-token".to_string()) })
        .build()
        .expect("a client with a token source builds")
}

/// Accept one connection, read its request head, and answer with the event
/// stream's headers and a `subscribed` event.
async fn accept_subscription(listener: &TcpListener) -> TcpStream {
    let (mut socket, _) = listener.accept().await.unwrap();
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        assert_eq!(socket.read(&mut byte).await.unwrap(), 1, "request head");
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).unwrap();
    assert!(head.starts_with("GET /api/subscribe/orders"), "{head}");
    socket.write_all(STREAM_HEADERS.as_bytes()).await.unwrap();
    socket
        .write_all(&chunk("event: subscribed\ndata: {}\n\n"))
        .await
        .unwrap();
    socket
}

/// Whether the peer closed `socket` within `TEARDOWN`, writing `keepalive`
/// (when given) every 50 ms meanwhile.
async fn closed_by_client(mut socket: TcpStream, keepalive: Option<&str>) -> bool {
    let mut buf = [0u8; 256];
    let mut tick = tokio::time::interval(Duration::from_millis(50));
    let deadline = tokio::time::sleep(TEARDOWN);
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            () = &mut deadline => return false,
            read = socket.read(&mut buf) => match read {
                Ok(0) | Err(_) => return true,
                Ok(_) => {}
            },
            _ = tick.tick(), if keepalive.is_some() => {
                if socket.write_all(&chunk(keepalive.unwrap())).await.is_err() {
                    return true;
                }
            }
        }
    }
}

async fn listener() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    (listener, url)
}

/// The reported defect: nothing arrives after the receiver is dropped, so the
/// task used to wait on the stream forever and the connection stayed open.
#[tokio::test]
async fn dropping_an_idle_receiver_closes_the_connection() {
    let (listener, url) = listener().await;
    let server = tokio::spawn(async move {
        let socket = accept_subscription(&listener).await;
        closed_by_client(socket, None).await
    });

    let rx = client(&url)
        .subscribe_sse("orders", None, None)
        .await
        .unwrap();
    drop(rx);

    assert!(
        server.await.unwrap(),
        "the connection was still open {TEARDOWN:?} after the receiver was dropped"
    );
}

/// `Receiver::close` without dropping the receiver ends the subscription too,
/// and a later `recv` reports the end instead of waiting.
#[tokio::test]
async fn closing_an_idle_receiver_closes_the_connection() {
    let (listener, url) = listener().await;
    let server = tokio::spawn(async move {
        let socket = accept_subscription(&listener).await;
        closed_by_client(socket, None).await
    });

    let mut rx = client(&url)
        .subscribe_sse("orders", None, None)
        .await
        .unwrap();
    rx.close();

    assert!(
        server.await.unwrap(),
        "the connection was still open {TEARDOWN:?} after the receiver was closed"
    );
    let end = tokio::time::timeout(Duration::from_secs(1), rx.recv())
        .await
        .expect("recv on a closed subscription returns at once");
    assert!(end.is_none());
}

/// Traffic the receiver never sees (schema changes, heartbeats) does not keep
/// a dropped subscription alive.
#[tokio::test]
async fn traffic_the_receiver_never_sees_does_not_keep_it_alive() {
    let (listener, url) = listener().await;
    let server = tokio::spawn(async move {
        let socket = accept_subscription(&listener).await;
        closed_by_client(
            socket,
            Some(
                "event: schema_changed\ndata: {\"collection\":\"orders\",\"version\":2,\"primary_key_alias\":\"id\"}\n\n: keep-alive\n\n",
            ),
        )
        .await
    });

    let rx = client(&url)
        .subscribe_sse("orders", None, None)
        .await
        .unwrap();
    drop(rx);

    assert!(
        server.await.unwrap(),
        "schema-only traffic kept the connection open after the receiver was dropped"
    );
}

/// The receive path is unchanged: mutations still arrive, and dropping the
/// receiver afterwards still ends the subscription.
#[tokio::test]
async fn mutations_arrive_until_the_receiver_is_dropped() {
    let (listener, url) = listener().await;
    let server = tokio::spawn(async move {
        let mut socket = accept_subscription(&listener).await;
        socket
            .write_all(&chunk(
                "event: mutation\ndata: {\"collection\":\"orders\",\"event\":\"insert\",\"record_ids\":[\"a\"],\"timestamp\":\"2026-01-01T00:00:00Z\"}\n\n",
            ))
            .await
            .unwrap();
        closed_by_client(socket, None).await
    });

    let mut rx = client(&url)
        .subscribe_sse("orders", None, None)
        .await
        .unwrap();
    let event = tokio::time::timeout(Duration::from_secs(3), rx.recv())
        .await
        .expect("the mutation arrives")
        .expect("the subscription is open");
    assert_eq!(event.collection, "orders");
    assert_eq!(event.record_ids, vec!["a".to_string()]);
    drop(rx);

    assert!(server.await.unwrap());
}

/// `Receiver::close` keeps what was already delivered into the channel: it is
/// still returned, then `recv` reports the end.
#[tokio::test]
async fn events_buffered_before_close_are_still_received() {
    let event = |id: &str| {
        format!(
            "event: mutation\ndata: {{\"collection\":\"orders\",\"event\":\"insert\",\"record_ids\":[\"{id}\"],\"timestamp\":\"2026-01-01T00:00:00Z\"}}\n\n"
        )
    };
    let both = format!("{}{}", event("a"), event("b"));
    let (listener, url) = listener().await;
    let server = tokio::spawn(async move {
        let mut socket = accept_subscription(&listener).await;
        socket.write_all(&chunk(&both)).await.unwrap();
        closed_by_client(socket, None).await
    });

    let mut rx = client(&url)
        .subscribe_sse("orders", None, None)
        .await
        .unwrap();
    let first = tokio::time::timeout(Duration::from_secs(3), rx.recv())
        .await
        .expect("the first mutation arrives")
        .expect("the subscription is open");
    assert_eq!(first.record_ids, vec!["a".to_string()]);
    // Close only once the second event is in the channel.
    tokio::time::timeout(Duration::from_secs(3), async {
        while rx.is_empty() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the second mutation is buffered");
    rx.close();

    assert!(
        server.await.unwrap(),
        "the connection was still open {TEARDOWN:?} after the receiver was closed"
    );
    let buffered = rx.recv().await.expect("the buffered mutation is kept");
    assert_eq!(buffered.record_ids, vec!["b".to_string()]);
    assert!(rx.recv().await.is_none());
}

/// Cancelling during connection setup is dropping the `subscribe_sse` future:
/// the request in flight is abandoned and its connection closed.
#[tokio::test]
async fn dropping_the_subscribe_future_during_setup_closes_the_connection() {
    let (listener, url) = listener().await;
    let server = tokio::spawn(async move {
        // Accept, read the request, and never answer it.
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut head = Vec::new();
        let mut byte = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            assert_eq!(socket.read(&mut byte).await.unwrap(), 1);
            head.push(byte[0]);
        }
        closed_by_client(socket, None).await
    });

    let client = client(&url);
    let setup = tokio::time::timeout(
        Duration::from_millis(200),
        client.subscribe_sse("orders", None, None),
    )
    .await;
    assert!(
        setup.is_err(),
        "the server never answers, so setup cannot finish"
    );

    assert!(server.await.unwrap());
}
